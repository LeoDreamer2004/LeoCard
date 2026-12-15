use super::HeiwuSession;
use crate::lifecycle::HostedGameLifecycle;
use crate::{ConnectionId, Delivery, RoomSession};
use leocard_protocol::{GameKind, GameRules, RejectReason, RequestId, RoomViolation, ServerEvent};

impl HostedGameLifecycle for HeiwuSession {
    const KIND: GameKind = GameKind::Heiwu;

    fn room(&self) -> &RoomSession {
        &self.room
    }
    fn room_mut(&mut self) -> &mut RoomSession {
        &mut self.room
    }
    fn game_started(&self) -> bool {
        self.game.is_some()
    }
    fn capacity(&self) -> u8 {
        self.rules.players()
    }
    fn game_rules(&self) -> GameRules {
        self.rules.into()
    }

    fn start_game(&mut self, connection: ConnectionId, request: RequestId) -> Vec<Delivery> {
        if let Err(reason) =
            self.room
                .validate_start(connection, self.capacity(), self.game.is_some())
        {
            return self.room.reject(connection, request, reason);
        }
        self.begin_round(None);
        self.broadcast_game(Some((connection, request)))
    }

    fn return_to_lobby(&mut self, connection: ConnectionId, request: RequestId) -> Vec<Delivery> {
        if let Err(reason) = self.require_finished(connection) {
            return self.room.reject(connection, request, reason);
        }
        if self.room.host_connection != Some(connection) {
            return self.room.reject(
                connection,
                request,
                RejectReason::Room(RoomViolation::OnlyHostCanReturnToLobby),
            );
        }
        self.game = None;
        self.match_id = None;
        self.order.clear();
        self.room.prepare_lobby();
        self.room.bump_revision();
        self.broadcast_lobby(Some((connection, request)))
    }

    fn rematches_keep_roster_with_spectators(&self) -> bool {
        self.room
            .players
            .iter()
            .all(|player| !player.left && (player.connected || player.is_bot))
    }

    fn play_again(&mut self, connection: ConnectionId, request: RequestId) -> Vec<Delivery> {
        let player = match self.require_finished(connection) {
            Ok(player) => player,
            Err(reason) => return self.room.reject(connection, request, reason),
        };
        self.room
            .players
            .iter_mut()
            .find(|participant| participant.id == player)
            .expect("joined player")
            .ready = true;
        if self.room.players.iter().all(|participant| {
            !participant.left && participant.ready && (participant.connected || participant.is_bot)
        }) {
            let dealer = self
                .game
                .as_ref()
                .and_then(|game| game.next_dealer())
                .expect("finished round");
            self.begin_round(Some(dealer));
        } else {
            self.room.bump_revision();
        }
        self.broadcast_game(Some((connection, request)))
    }

    fn leave_room(&mut self, connection: ConnectionId, request: RequestId) -> Vec<Delivery> {
        let player = match self.require_player(connection) {
            Ok(player) => player,
            Err(reason) => return self.room.reject(connection, request, reason),
        };
        if self.room.host_connection == Some(connection) {
            return self.close_room(connection, request);
        }
        let participant = self
            .room
            .players
            .iter_mut()
            .find(|participant| participant.id == player)
            .expect("joined player");
        let name = participant.name.clone();
        participant.left = true;
        participant.connected = false;
        participant.ready = false;
        if self.game.is_none() {
            participant.seat = None;
        }
        self.room.bump_revision();
        let mut deliveries =
            vec![
                self.room
                    .delivery(connection, Some(request), ServerEvent::LeftRoom),
            ];
        deliveries.extend(
            self.room
                .broadcast_event(None, ServerEvent::PlayerLeft { name }),
        );
        deliveries.extend(if self.game.is_some() {
            self.broadcast_game(None)
        } else {
            self.broadcast_lobby(None)
        });
        deliveries
    }
}
