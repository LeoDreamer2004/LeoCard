use super::ClientModel;
use super::core::RoomExitReason;
use crate::player::{PlayerEconomy, PropId};
use leocard_game_common::PlayerId;
use leocard_protocol::{
    ActionTimingSnapshot, AvatarId, ChatMessage, GameCommand, GameKind, GameRules, GameSnapshot,
    LobbySnapshot, MatchId, PlayerInteraction, PlayerPublicInfo, PlayerReferenceChange,
    PlayerStats, PublicProfile, RejectReason, Revision, RoomId, RoomModerationSnapshot,
    UnoPhaseView,
};
use std::collections::HashMap;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ActiveGameMeta {
    pub kind: GameKind,
    pub match_id: MatchId,
    pub you: PlayerId,
    pub host: PlayerId,
    pub players: Vec<PlayerId>,
}

#[derive(Clone, Copy, Debug)]
pub enum ClientPhaseRef<'a> {
    Idle,
    Lobby(&'a LobbySnapshot),
    Playing(&'a GameSnapshot),
    Closed,
}

impl ActiveGameMeta {
    pub fn is_spectating(&self) -> bool {
        !self.players.contains(&self.you)
    }

    pub fn is_host(&self) -> bool {
        self.you == self.host
    }
}

impl ClientModel {
    pub fn room_moderation(&self) -> Option<&RoomModerationSnapshot> {
        self.moderation.as_ref()
    }

    pub fn is_host(&self) -> bool {
        self.you.is_some() && self.you == self.moderation.as_ref().and_then(|room| room.host)
    }

    /// 房主独自对战机器人时，当前游戏的专用道具视为已购买，消耗品仍按库存使用。
    pub(crate) fn game_prop_active(&self, prop: PropId, economy: &PlayerEconomy) -> bool {
        let ClientPhaseRef::Playing(game) = self.phase() else {
            return false;
        };
        if prop.is_consumable() || !prop.definition().games.contains(&game.kind()) {
            return false;
        }
        economy.active(prop) || self.is_solo_host(game)
    }

    fn is_solo_host(&self, game: &GameSnapshot) -> bool {
        let Some(room) = self.room_moderation() else {
            return false;
        };
        let host = game.host();
        if self.you != Some(host) || room.host != Some(host) || game.player(host).is_none() {
            return false;
        }
        // 只核对参赛座位。断线、托管或已离房的真人都不能算作机器人。
        game.players().len() > 1
            && game
                .players()
                .filter(|player| player.id != host)
                .all(|player| {
                    room.participants.iter().any(|participant| {
                        participant.player.id == player.id
                            && participant.is_bot
                            && !participant.spectating
                    })
                })
    }

    pub fn can_send_interactions(&self) -> bool {
        !(self.is_spectating()
            && self
                .moderation
                .as_ref()
                .is_some_and(|room| room.spectator_interactions_blocked))
    }

    pub fn can_change_spectator_view(&self) -> bool {
        self.is_spectating()
            || matches!(self.game_snapshot(), Some(GameSnapshot::Uno(game))
                if game.rules.is_no_mercy()
                    && matches!(game.phase, UnoPhaseView::Playing)
                    && game.players.iter().any(|player| Some(player.player.id) == self.you()
                        && player.eliminated))
    }

    pub fn is_spectating(&self) -> bool {
        self.active_game_meta()
            .is_some_and(|game| game.is_spectating())
            || self
                .lobby
                .as_ref()
                .zip(self.you)
                .is_some_and(|(lobby, you)| {
                    !lobby.players.iter().any(|player| player.player.id == you)
                })
    }

    pub fn phase(&self) -> ClientPhaseRef<'_> {
        if self.room_exit.is_some() {
            ClientPhaseRef::Closed
        } else if let Some(lobby) = self.lobby.as_ref() {
            ClientPhaseRef::Lobby(lobby)
        } else if let Some(game) = self.game.as_ref() {
            ClientPhaseRef::Playing(game)
        } else {
            ClientPhaseRef::Idle
        }
    }

    pub fn room_id(&self) -> RoomId {
        self.room_id
    }

    pub fn host_port(&self) -> Option<u16> {
        self.host_port
    }

    pub fn latest_revision(&self) -> Revision {
        self.latest_revision
    }

    pub fn you(&self) -> Option<PlayerId> {
        self.you
    }

    pub fn lobby(&self) -> Option<&LobbySnapshot> {
        self.lobby.as_ref()
    }

    pub fn game_snapshot(&self) -> Option<&GameSnapshot> {
        self.game.as_ref()
    }

    pub fn action_timing(&self) -> Option<&ActionTimingSnapshot> {
        self.action_timing.as_ref()
    }

    /// Receipt sequence, including same-revision authoritative heartbeats.
    pub fn action_timing_serial(&self) -> u64 {
        self.action_timing_serial
    }

    pub fn active_game_meta(&self) -> Option<ActiveGameMeta> {
        let game = self.game.as_ref()?;
        Some(ActiveGameMeta {
            kind: game.kind(),
            match_id: game.match_id(),
            you: self.you.unwrap_or(game.you()),
            host: game.host(),
            players: game.players().map(|player| player.id).collect(),
        })
    }

    pub fn player(&self, id: PlayerId) -> Option<&PlayerPublicInfo> {
        let player = match self.phase() {
            ClientPhaseRef::Lobby(lobby) => lobby
                .players
                .iter()
                .map(|view| &view.player)
                .find(|player| player.id == id),
            ClientPhaseRef::Playing(game) => game.player(id),
            ClientPhaseRef::Idle | ClientPhaseRef::Closed => return None,
        };
        player.or_else(|| {
            self.room_moderation()?
                .online_spectators()
                .find(|player| player.id == id)
        })
    }

    pub fn player_name(&self, id: PlayerId) -> Option<&str> {
        Some(&self.player(id)?.name)
    }

    pub fn has_player(&self, id: PlayerId) -> bool {
        self.player_name(id).is_some()
    }

    pub fn player_avatar(&self, id: PlayerId) -> Option<AvatarId> {
        self.player(id)?.avatar
    }

    pub fn player_public_profile(&self, id: PlayerId) -> Option<&PublicProfile> {
        Some(&self.player(id)?.public_profile)
    }

    pub fn local_public_profile(&self) -> Option<&PublicProfile> {
        self.player_public_profile(self.you()?)
    }

    pub fn player_stats(&self, id: PlayerId) -> Option<&PlayerStats> {
        self.stats.get(&id)
    }

    pub fn local_stats(&self) -> Option<&PlayerStats> {
        self.player_stats(self.you()?)
    }

    pub fn game_rules(&self) -> Option<&GameRules> {
        self.rules.as_ref()
    }

    pub fn toggle_auto_play_command(&self) -> Option<GameCommand> {
        self.game.as_ref()?.toggle_auto_play_command()
    }

    pub fn avatars(&self) -> &HashMap<AvatarId, Vec<u8>> {
        &self.avatars
    }

    pub fn room_closed(&self) -> bool {
        self.room_exit == Some(RoomExitReason::Closed)
    }

    pub fn left_room(&self) -> bool {
        matches!(
            self.room_exit,
            Some(RoomExitReason::Left | RoomExitReason::Kicked)
        )
    }

    pub fn kicked_from_room(&self) -> bool {
        self.room_exit == Some(RoomExitReason::Kicked)
    }

    pub fn last_notice(&self) -> Option<&str> {
        self.notice.value.as_deref()
    }

    pub fn notice_serial(&self) -> u64 {
        self.notice.serial
    }

    pub fn take_player_interactions(&mut self) -> Vec<PlayerInteraction> {
        self.pending.player_interactions.take()
    }

    pub fn take_chat_messages(&mut self) -> Vec<ChatMessage> {
        self.pending.chat_messages.take()
    }

    pub fn last_finished_match(&self) -> Option<(MatchId, &[PlayerReferenceChange])> {
        self.last_finished_match
            .as_ref()
            .map(|(match_id, changes)| (*match_id, changes.as_slice()))
    }

    pub fn last_rejection(&self) -> Option<&RejectReason> {
        self.rejection.value.as_ref()
    }

    /// 每收到一次拒绝消息便递增，即使相邻两次拒绝的内容完全相同。
    pub fn rejection_serial(&self) -> u64 {
        self.rejection.serial
    }
}
