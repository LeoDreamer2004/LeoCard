use super::HeiwuSession;
use crate::features::GameCommandHandler;
use crate::lifecycle::HostedGameLifecycle;
use crate::{ConnectionId, Delivery};
use leocard_game_common::PlayerId;
use leocard_heiwu::{HeiwuAction, HeiwuError, HeiwuRuleSet};
use leocard_protocol::{
    GameCommand, GameKind, GameViolation, HeiwuCommand, HeiwuEvent, RejectReason, RequestId,
    RoomViolation,
};

impl HeiwuSession {
    pub(super) fn apply_action(
        &mut self,
        player: PlayerId,
        action: HeiwuAction,
    ) -> Result<Vec<Delivery>, RejectReason> {
        let game = self
            .game
            .as_mut()
            .ok_or(RejectReason::Game(GameViolation::GameNotStarted))?;
        let seat = self
            .order
            .iter()
            .position(|id| *id == player)
            .ok_or(RejectReason::Game(GameViolation::Heiwu(
                HeiwuError::NotYourTurn,
            )))?;
        game.act(seat, action.clone())
            .map_err(|error| RejectReason::Game(GameViolation::Heiwu(error)))?;
        if game.result().is_some() {
            self.room.prepare_rematch();
            if let Some(host) = self
                .room
                .players
                .iter_mut()
                .find(|participant| Some(participant.connection) == self.room.host_connection)
            {
                host.ready = false;
            }
        }
        let event = HeiwuEvent { player, action };
        self.reset_automation();
        self.room.bump_revision();
        Ok(self
            .room
            .broadcast_game_events([event], self.match_id.map(|id| (id, None))))
    }

    fn apply_command(
        &mut self,
        connection: ConnectionId,
        command: HeiwuCommand,
    ) -> Result<Vec<Delivery>, RejectReason> {
        let player = self.require_player(connection)?;
        match command {
            HeiwuCommand::Act(action) => self.apply_action(player, action),
            HeiwuCommand::UpdateRules(rules) => self.update_rules(connection, rules),
            HeiwuCommand::SetAutoPlay { enabled } => {
                let game = self
                    .game
                    .as_ref()
                    .ok_or(RejectReason::Game(GameViolation::GameNotStarted))?;
                let participant = self
                    .room
                    .players
                    .iter_mut()
                    .find(|participant| participant.id == player)
                    .expect("joined player");
                participant.auto_play = enabled;
                if game.result().is_some() && self.room.host_connection != Some(connection) {
                    participant.ready = enabled;
                }
                self.room.bump_revision();
                Ok(Vec::new())
            }
        }
    }
    fn update_rules(
        &mut self,
        connection: ConnectionId,
        rules: HeiwuRuleSet,
    ) -> Result<Vec<Delivery>, RejectReason> {
        if self.room.host_connection != Some(connection) {
            return Err(RejectReason::Room(RoomViolation::OnlyHostCanConfigure));
        }
        if self.game.is_some() {
            return Err(RejectReason::Game(GameViolation::GameAlreadyStarted));
        }
        if rules != self.rules {
            self.room.resize_seats(rules.players())?;
            self.rules = rules;
            self.room.reset_ready_after_rules_change();
            self.room.bump_revision();
        }
        Ok(Vec::new())
    }
}

impl GameCommandHandler for HeiwuSession {
    type Command = HeiwuCommand;

    fn parse_command(command: GameCommand) -> Result<Self::Command, GameKind> {
        match command {
            GameCommand::Heiwu(command) => Ok(command),
            other => Err(other.kind()),
        }
    }

    fn handle_command(
        &mut self,
        connection: ConnectionId,
        request: RequestId,
        command: Self::Command,
    ) -> Vec<Delivery> {
        match self.apply_command(connection, command) {
            Ok(mut deliveries) => {
                let origin = Some((connection, request));
                deliveries.extend(if self.game_started() {
                    self.broadcast_game(origin)
                } else {
                    self.broadcast_lobby(origin)
                });
                deliveries
            }
            Err(reason) => self.room.reject(connection, request, reason),
        }
    }
}
