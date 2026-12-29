use super::BlackjackTable;
use super::screen::BlackjackScreen;
use crate::app::games::GameSummary;
use crate::app::presentation::{
    PlayerMenuProfile, RankedSummary, SummaryDescriptor, SummaryPlayer, SummaryRows,
    add_ranked_summary,
};
use crate::app::shell::{SummaryActions, add_summary_actions};
use bevy::prelude::*;
use leocard_blackjack::BlackjackPhase;
use leocard_protocol::PlayerScore;
use leocard_ui::UiComposer;

impl BlackjackTable<'_> {
    pub(super) fn summary(&self, commands: &mut UiComposer, table: Entity) {
        if !self.game.match_complete || self.playback.busy() {
            return;
        }
        let scores: Vec<_> = self
            .game
            .players
            .iter()
            .map(|player| PlayerScore {
                player: player.player.id,
                score: player.stack,
            })
            .collect();
        let actions = add_ranked_summary(
            commands,
            table,
            &RankedSummary {
                players: self
                    .game
                    .players
                    .iter()
                    .map(|view| SummaryPlayer {
                        id: view.player.id,
                        profile: PlayerMenuProfile {
                            name: &view.player.name,
                            avatar: view
                                .player
                                .avatar
                                .and_then(|id| self.avatars.remote.get(&id)),
                            reference_points: view.player.reference_points,
                            completed_games: view.player.completed_games,
                            public_profile: &view.player.public_profile,
                        },
                        ready: view.ready,
                    })
                    .collect(),
                rows: SummaryRows::Scores(scores.into_iter().map(Into::into).collect(), "筹码"),
                reference_changes: &self.game.reference_changes,
                title: "整场结算",
                caption: &format!("21 点 · 共 {} 局", self.game.round),
            },
            self.assets,
            self.summary,
        );
        add_summary_actions(
            commands,
            actions,
            SummaryActions {
                is_host: self.game.you == self.game.host,
                ready: self
                    .game
                    .players
                    .iter()
                    .find(|view| view.player.id == self.game.you)
                    .map(|view| view.ready),
                again: "开始下一场",
            },
            self.assets,
        );
    }
}

impl GameSummary for BlackjackScreen<'_> {
    fn summary_descriptor(&self, game: &Self::Snapshot) -> Option<SummaryDescriptor> {
        (game.phase == BlackjackPhase::Complete).then(|| SummaryDescriptor {
            match_id: game.match_id,
            settlement_index: Some(u32::from(game.round)),
            entry_count: game.players.len(),
            nonnegative_outcome: game
                .players
                .iter()
                .find(|player| player.player.id == game.you)
                .is_none_or(|player| player.stack >= player.round_start_stack),
            reveal_duration: 1.2,
        })
    }

    fn summary_pause(&self, _game: &Self::Snapshot) -> Option<f32> {
        self.playback.busy().then_some(-0.01)
    }
}
