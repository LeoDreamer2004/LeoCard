use super::{Participant, RoomSession};
use crate::{ConnectionId, Delivery};
use leocard_game_common::PlayerId;
use leocard_protocol::{
    AvatarId, JoinRequest, MAX_PLAYER_NAME_CHARS, PlayerViolation, RejectReason, RequestId,
    RoomViolation, SeatId, ServerEvent,
};

impl RoomSession {
    pub(crate) fn join(
        &mut self,
        connection: ConnectionId,
        request_id: RequestId,
        request: JoinRequest,
        game_started: bool,
        capacity: u8,
    ) -> Result<Vec<Delivery>, RejectReason> {
        if self.player_id(connection).is_some() {
            return Err(RejectReason::Player(PlayerViolation::AlreadyJoined));
        }
        let normalized_name = request.name.trim();
        if normalized_name.is_empty() {
            return Err(RejectReason::Player(PlayerViolation::NameEmpty));
        }
        if normalized_name.chars().count() > MAX_PLAYER_NAME_CHARS {
            return Err(RejectReason::Player(PlayerViolation::NameTooLong {
                max_chars: MAX_PLAYER_NAME_CHARS as u16,
            }));
        }
        if !crate::valid_identity_proof(self.room_id, &request) {
            return Err(RejectReason::Player(PlayerViolation::InvalidIdentityProof));
        }
        if request
            .avatar_png
            .as_ref()
            .is_some_and(|png| !crate::valid_avatar_png(png))
        {
            return Err(RejectReason::Player(PlayerViolation::InvalidAvatar));
        }
        let profile_id = request.profile_id;
        let reconnect_token = request.reconnect_token;
        if let Some(index) = self
            .players
            .iter()
            .position(|player| player.reconnect_token == reconnect_token && !player.left)
        {
            if self.players[index].name != normalized_name
                || self.players[index].profile_id != profile_id
            {
                return Err(RejectReason::Player(PlayerViolation::AlreadyJoined));
            }
            return Ok(self.reconnect(index, connection, request_id, game_started));
        }
        if let Some(index) = self
            .players
            .iter()
            .position(|player| player.profile_id == profile_id && !player.left)
        {
            if self.players[index].connected {
                return Err(RejectReason::Player(PlayerViolation::AlreadyJoined));
            }
            self.players[index].reconnect_token = reconnect_token;
            return Ok(self.reconnect(index, connection, request_id, game_started));
        }
        if let Some(index) = self
            .spectators
            .iter()
            .position(|player| player.profile_id == profile_id && !player.left)
        {
            let previous = &mut self.spectators[index];
            if previous.reconnect_token != reconnect_token && previous.connected {
                return Err(RejectReason::Player(PlayerViolation::AlreadyJoined));
            }
            let old_connection = previous.connection;
            previous.connection = connection;
            previous.reconnect_token = reconnect_token;
            previous.connected = true;
            let player = previous.id;
            self.last_requests.remove(&old_connection);
            self.bump_revision();
            return Ok(self.join_deliveries(connection, request_id, player));
        }
        if game_started {
            return self.join_spectator(connection, request_id, request);
        }
        if self.players.iter().filter(|player| !player.left).count() >= usize::from(capacity) {
            return Err(RejectReason::Room(RoomViolation::RoomFull));
        }

        let vacant = self.players.iter().position(|player| player.left);
        let player = PlayerId(
            vacant
                .unwrap_or(self.players.len())
                .try_into()
                .expect("a room contains at most six active player slots"),
        );
        let joining_as_host = self.host_connection.is_none();
        if joining_as_host {
            self.host_connection = Some(connection);
        }
        let seat = self
            .random_available_seat()
            .expect("a non-full room always has an available seat");
        let participant = self.new_participant(connection, player, Some(seat), request);
        if let Some(index) = vacant {
            self.players[index] = participant;
        } else {
            self.players.push(participant);
        }
        self.bump_revision();
        self.welcome_new_player(player);
        Ok(self.new_join_deliveries(connection, request_id, player))
    }

    pub(super) fn new_participant(
        &mut self,
        connection: ConnectionId,
        id: PlayerId,
        seat: Option<SeatId>,
        request: JoinRequest,
    ) -> Participant {
        let avatar = request.avatar_png.as_ref().map(|_| {
            let id = AvatarId(self.next_avatar_id);
            self.next_avatar_id += 1;
            id
        });
        Participant {
            id,
            profile_id: request.profile_id,
            connection,
            name: request.name.trim().to_owned(),
            avatar,
            avatar_png: request.avatar_png,
            reconnect_token: request.reconnect_token,
            seat,
            ready: self.host_connection == Some(connection),
            connected: true,
            auto_play: false,
            is_bot: false,
            left: false,
            reference_points: request.reference_points,
            completed_games: request.completed_games,
            public_profile: request.profile.public,
            stats: request.profile.stats,
            published_stats: None,
        }
    }

    fn reconnect(
        &mut self,
        index: usize,
        connection: ConnectionId,
        request_id: RequestId,
        game_started: bool,
    ) -> Vec<Delivery> {
        let previous_connection = self.players[index].connection;
        let player = self.players[index].id;
        self.cancel_entrance_for(player);
        let reassigned_seat = (!game_started && self.players[index].seat.is_none())
            .then(|| self.random_available_seat())
            .flatten();
        self.players[index].connection = connection;
        self.players[index].connected = true;
        if let Some(seat) = reassigned_seat {
            self.players[index].seat = Some(seat);
        }
        if self.host_connection == Some(previous_connection) {
            self.host_connection = Some(connection);
        }
        // 请求编号只在同一连接内递增，网页刷新后的客户端会重新从 1 开始。
        // 保留 begin_request 已记录的新连接编号，不继承旧连接的编号。
        self.last_requests.remove(&previous_connection);
        self.bump_revision();
        self.join_deliveries(connection, request_id, player)
    }

    pub(super) fn new_join_deliveries(
        &self,
        connection: ConnectionId,
        request_id: RequestId,
        player: PlayerId,
    ) -> Vec<Delivery> {
        let mut deliveries = self.join_deliveries(connection, request_id, player);
        if let Some(participant) = self
            .participants()
            .find(|participant| participant.id == player)
            && let (Some(id), Some(png)) = (participant.avatar, participant.avatar_png.as_ref())
        {
            deliveries.extend(
                self.broadcast_event(
                    None,
                    ServerEvent::AvatarData {
                        id,
                        png: png.clone(),
                    },
                )
                .into_iter()
                .filter(|delivery| delivery.recipient != connection),
            );
        }
        deliveries
    }

    pub(super) fn join_deliveries(
        &self,
        connection: ConnectionId,
        request_id: RequestId,
        player: PlayerId,
    ) -> Vec<Delivery> {
        let mut deliveries = vec![self.delivery(
            connection,
            Some(request_id),
            ServerEvent::Joined { you: player },
        )];
        if let Some(participant) = self.participants().find(|p| p.id == player) {
            for receipt in &self.escape_settlements {
                if receipt
                    .changes
                    .iter()
                    .any(|change| change.profile_id == participant.profile_id)
                {
                    deliveries.push(self.delivery(
                        connection,
                        None,
                        ServerEvent::EscapeSettlement(receipt.clone()),
                    ));
                }
            }
        }
        deliveries.extend(
            self.participants()
                .filter(|player| !player.left)
                .filter_map(|participant| {
                    Some(self.delivery(
                        connection,
                        None,
                        ServerEvent::AvatarData {
                            id: participant.avatar?,
                            png: participant.avatar_png.clone()?,
                        },
                    ))
                }),
        );
        deliveries
    }
}
