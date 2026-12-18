use super::{Participant, RoomSession};
use crate::{Delivery, new_match_id};
use leocard_game_common::PlayerId;
use leocard_protocol::{EscapeSettlement, GameSnapshot, PlayerReferenceChange, ServerEvent};

impl RoomSession {
    /// 开发者模式始终记录，其他构建仅在机器人不足未离开玩家的三分之一时记录。
    pub(crate) fn records_game_progress(&self) -> bool {
        if cfg!(feature = "developer") {
            return true;
        }

        let (players, bots) = self
            .players
            .iter()
            .filter(|player| !player.left)
            .fold((0, 0), |(players, bots), player| {
                (players + 1, bots + usize::from(player.is_bot))
            });
        bots * 3 < players
    }

    pub(crate) fn settle_escape(
        &mut self,
        game: &GameSnapshot,
        escaped: PlayerId,
    ) -> Vec<Delivery> {
        if !self.records_game_progress() || game.settlement().is_some() {
            return Vec::new();
        }
        // 之前已离场的托管席位不再分走补偿，暂时断线的玩家重连后补发。
        let Some(changes) = game.escape_reference_changes(escaped, |id| {
            self.players
                .iter()
                .any(|player| player.id == id && !player.left)
        }) else {
            return Vec::new();
        };
        for change in &changes {
            let player = self
                .players
                .iter_mut()
                .find(|p| p.id == change.player)
                .unwrap();
            if player.id == escaped {
                player.completed_games = player.completed_games.saturating_add(1);
            }
            player.reference_points = player
                .reference_points
                .saturating_add(i32::from(change.delta));
        }
        let receipt = EscapeSettlement {
            id: new_match_id(),
            escaped,
            changes,
        };
        self.escape_settlements.push(receipt.clone());
        self.broadcast_event(None, ServerEvent::EscapeSettlement(receipt))
    }

    pub(crate) fn settle_completed_match_profiles_once<I, F>(
        &mut self,
        finished: &mut Option<Vec<PlayerReferenceChange>>,
        settlements: I,
        mut record_game_profile: F,
    ) -> bool
    where
        I: IntoIterator<Item = (PlayerId, i16)>,
        F: FnMut(&mut Participant, i16),
    {
        if finished.is_some() {
            return false;
        }
        // 空结算同样标记本局已结束，客户端不会累计积分、局数或结算游戏金币。
        if !self.records_game_progress() {
            *finished = Some(Vec::new());
            return true;
        }
        let settlements = settlements.into_iter();
        let mut changes = Vec::with_capacity(settlements.size_hint().0);
        for (player, delta) in settlements {
            // 强退时已经计过本局，托管打完后不再为该席位结算。
            if self
                .escape_settlements
                .iter()
                .any(|receipt| receipt.escaped == player)
            {
                continue;
            }
            let participant = self
                .players
                .iter_mut()
                .find(|participant| participant.id == player)
                .expect("a finished game participant belongs to its room");
            participant.reference_points = participant
                .reference_points
                .saturating_add(i32::from(delta));
            participant.completed_games = participant.completed_games.saturating_add(1);
            record_game_profile(participant, delta);
            changes.push(PlayerReferenceChange {
                player,
                profile_id: participant.profile_id,
                delta,
            });
        }
        *finished = Some(changes);
        true
    }
}
