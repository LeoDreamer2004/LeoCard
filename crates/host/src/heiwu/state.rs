use crate::lifecycle::{HostedGameLifecycle, dispatch_client_command};
use crate::{AUTOMATIC_ACTION_DELAY, ConnectionId, Delivery, HostError, RoomSession, new_match_id};
use leocard_game_common::PlayerId;
use leocard_game_common::validate_deck;
use leocard_heiwu::{HeiwuCard, HeiwuGame, HeiwuRuleSet, build_deck, suggest_action};
use leocard_protocol::{
    ClientMessage, GameViolation, MatchId, PlayerViolation, RejectReason, Revision, RoomId,
    ServerEvent,
};
use std::time::Duration;

#[derive(Clone, Debug)]
pub struct HeiwuSession {
    pub(super) room: RoomSession,
    pub(super) rules: HeiwuRuleSet,
    pub(super) game: Option<HeiwuGame>,
    pub(super) match_id: Option<MatchId>,
    pub(super) order: Vec<PlayerId>,
    initial_deck: Option<Vec<HeiwuCard>>,
    elapsed: Duration,
}

impl HeiwuSession {
    pub fn new(
        room_id: RoomId,
        host_port: u16,
        rules: HeiwuRuleSet,
        deck: Vec<HeiwuCard>,
    ) -> Result<Self, HostError> {
        validate_deck(&deck, &build_deck()).map_err(HostError::Heiwu)?;
        Ok(Self {
            room: RoomSession::new(room_id, host_port, rules.players()),
            rules,
            game: None,
            match_id: None,
            order: Vec::new(),
            initial_deck: Some(deck),
            elapsed: Duration::ZERO,
        })
    }

    pub fn room_id(&self) -> RoomId {
        self.room.room_id
    }
    pub fn revision(&self) -> Revision {
        self.room.revision
    }
    pub fn is_closed(&self) -> bool {
        self.room.closed
    }
    pub fn is_current_connection(&self, connection: ConnectionId) -> bool {
        self.room.player_id(connection).is_some()
    }
    pub fn heartbeat(&self) -> Vec<Delivery> {
        self.room.heartbeat()
    }

    pub fn handle(&mut self, connection: ConnectionId, message: ClientMessage) -> Vec<Delivery> {
        dispatch_client_command(self, connection, message)
    }

    pub(super) fn require_player(
        &self,
        connection: ConnectionId,
    ) -> Result<PlayerId, RejectReason> {
        self.room
            .players
            .iter()
            .find(|player| player.connection == connection && player.connected && !player.left)
            .map(|player| player.id)
            .ok_or(RejectReason::Player(PlayerViolation::NotJoined))
    }

    pub(super) fn require_finished(
        &self,
        connection: ConnectionId,
    ) -> Result<PlayerId, RejectReason> {
        let player = self.require_player(connection)?;
        let game = self
            .game
            .as_ref()
            .ok_or(RejectReason::Game(GameViolation::GameNotStarted))?;
        if game.result().is_none() {
            return Err(RejectReason::Game(GameViolation::GameNotFinished));
        }
        Ok(player)
    }

    pub(super) fn begin_round(&mut self, dealer: Option<usize>) {
        if dealer.is_none() {
            self.room.remove_departed_players();
            self.order = self.room.players.iter().map(|player| player.id).collect();
            self.order[1..].reverse();
        }
        let deck = self.initial_deck.take().unwrap_or_else(|| {
            let mut deck = build_deck();
            fastrand::shuffle(&mut deck);
            deck
        });
        self.game =
            Some(HeiwuGame::new(deck, dealer.unwrap_or(0), self.rules).expect("validated deck"));
        self.match_id = Some(new_match_id());
        self.reset_automation();
        for player in &mut self.room.players {
            player.ready = false;
        }
        self.room.bump_revision();
    }

    pub(super) fn reset_automation(&mut self) {
        self.elapsed = Duration::ZERO;
    }

    pub fn advance_time(&mut self, elapsed: Duration) -> Vec<Delivery> {
        if self.room.closed || elapsed.is_zero() {
            return Vec::new();
        }
        let Some(game) = &self.game else {
            return Vec::new();
        };
        let Some(seat) = game.current() else {
            return Vec::new();
        };
        let id = self.order[seat];
        let player = self
            .room
            .players
            .iter()
            .find(|player| player.id == id)
            .expect("round participant");
        if player.connected && !player.auto_play && !player.is_bot {
            self.reset_automation();
            return Vec::new();
        }
        self.elapsed = self.elapsed.saturating_add(elapsed);
        if self.elapsed < AUTOMATIC_ACTION_DELAY {
            return Vec::new();
        }
        let action = suggest_action(game.hand(seat), game.leading().map(|(_, cards)| cards));
        let mut deliveries = self
            .apply_action(id, action)
            .expect("legal automated action");
        deliveries.extend(self.broadcast_game(None));
        deliveries
    }

    pub fn disconnect(&mut self, connection: ConnectionId) -> Vec<Delivery> {
        if self.room.disconnect_spectator(connection) {
            return self.room.broadcast_moderation(None);
        }
        let Some(player) = self
            .room
            .players
            .iter_mut()
            .find(|player| player.connection == connection && !player.left)
        else {
            return Vec::new();
        };
        player.connected = false;
        player.ready = false;
        if self.game.is_none() {
            player.left = true;
            player.seat = None;
        }
        self.room.bump_revision();
        if self.room.host_connection == Some(connection) {
            self.room.closed = true;
            return self.room.broadcast_event(None, ServerEvent::RoomClosed);
        }
        if self.game.is_some() {
            self.broadcast_game(None)
        } else {
            self.broadcast_lobby(None)
        }
    }
}
