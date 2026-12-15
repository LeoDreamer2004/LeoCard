use super::screen::HeiwuScreen;
use crate::app::games::{GameSummary, GameTableContext};
use crate::app::presentation::{
    PlayerMenuProfile, RankedSummary, SummaryDescriptor, SummaryPlayer, SummaryRows,
    add_ranked_summary,
};
use crate::app::shell::{SummaryActions, add_summary_actions};
use bevy::prelude::*;
use leocard_heiwu::HeiwuOutcome;
use leocard_protocol::HeiwuSnapshot;
use leocard_ui::UiComposer;

pub(super) fn render(
    commands: &mut UiComposer,
    table: Entity,
    game: &HeiwuSnapshot,
    context: &GameTableContext<'_>,
) {
    let Some(result) = &game.result else {
        return;
    };
    let own = context.client.0.model().you();
    let can_control = own == Some(game.you) && !context.client.0.model().is_spectating();
    let next_dealer = game
        .players
        .iter()
        .find(|view| view.player.id == result.next_dealer)
        .expect("next dealer is seated");
    let outcome = match result.outcome {
        HeiwuOutcome::RedDealer => "红庄 独庄获胜",
        HeiwuOutcome::BlackDealer => "黑庄 闲家获胜",
        HeiwuOutcome::DealerTeamWins => "庄家阵营获胜",
        HeiwuOutcome::OtherTeamWins => "闲家阵营获胜",
        HeiwuOutcome::Draw => "平局",
    };
    let black_five = game
        .players
        .iter()
        .find(|view| view.player.id == result.black_five)
        .expect("black five is seated");
    let caption = format!(
        "{outcome}  黑五 {}  下局庄家 {}",
        black_five.player.name, next_dealer.player.name
    );
    let actions = add_ranked_summary(
        commands,
        table,
        &RankedSummary {
            players: game
                .players
                .iter()
                .map(|view| SummaryPlayer {
                    id: view.player.id,
                    profile: PlayerMenuProfile {
                        name: &view.player.name,
                        avatar: if own == Some(view.player.id) {
                            context.avatars.local.as_ref()
                        } else {
                            view.player
                                .avatar
                                .and_then(|id| context.avatars.remote.get(&id))
                        },
                        reference_points: view.player.reference_points,
                        completed_games: view.player.completed_games,
                        game_profiles: &view.player.game_profiles,
                    },
                    ready: view.ready,
                })
                .collect(),
            rows: SummaryRows::Placements(
                result
                    .finish_order
                    .iter()
                    .enumerate()
                    .map(|(index, &player)| {
                        let place = ["第一", "第二", "第三", "第四"][index];
                        (player, Some(place))
                    })
                    .collect(),
            ),
            reference_changes: &[],
            title: "本局结算",
            caption: &caption,
        },
        context.assets,
        context.game_summary,
    );
    add_summary_actions(
        commands,
        actions,
        SummaryActions {
            is_host: can_control && game.you == game.host,
            ready: game
                .players
                .iter()
                .find(|view| can_control && view.player.id == game.you)
                .map(|view| view.ready),
            again: "准备下一局",
        },
        context.assets,
    );
}

impl GameSummary for HeiwuScreen<'_> {
    fn summary_descriptor(&self, game: &Self::Snapshot) -> Option<SummaryDescriptor> {
        let result = game.result.as_ref()?;
        let dealer_side = game.you == game.dealer || game.you == result.black_five;
        let nonnegative_outcome = match result.outcome {
            HeiwuOutcome::RedDealer | HeiwuOutcome::DealerTeamWins => dealer_side,
            HeiwuOutcome::BlackDealer | HeiwuOutcome::OtherTeamWins => !dealer_side,
            HeiwuOutcome::Draw => true,
        };
        Some(SummaryDescriptor {
            match_id: game.match_id,
            settlement_index: None,
            entry_count: game.players.len(),
            nonnegative_outcome,
            reveal_duration: 1.2,
        })
    }

    fn summary_pause(&self, _game: &Self::Snapshot) -> Option<f32> {
        None
    }
}
