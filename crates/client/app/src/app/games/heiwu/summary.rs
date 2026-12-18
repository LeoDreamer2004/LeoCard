use super::players::profile;
use super::screen::HeiwuScreen;
use super::state::can_control;
use crate::app::games::{GameSummary, GameTableContext};
use crate::app::presentation::{
    RankedSummary, SummaryDescriptor, SummaryPlayer, SummaryRows, add_ranked_summary,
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
    let can_control = can_control(context.client, game);
    let name = |id| {
        game.players
            .iter()
            .find(|view| view.player.id == id)
            .map_or("", |view| view.player.name.as_str())
    };
    let title = match result.outcome {
        HeiwuOutcome::RedDealer => "红庄  独庄获胜",
        HeiwuOutcome::BlackDealer => "黑庄  闲家获胜",
        HeiwuOutcome::DealerTeamWins => "庄家阵营获胜",
        HeiwuOutcome::OtherTeamWins => "闲家阵营获胜",
        HeiwuOutcome::Draw => "平局",
    };
    let roles = if game.dealer == result.black_five {
        format!("独庄 {}", name(game.dealer))
    } else {
        format!(
            "庄家 {}    黑五 {}",
            name(game.dealer),
            name(result.black_five)
        )
    };
    let caption = if result.next_dealer == game.dealer {
        format!("{roles}    庄家连庄")
    } else {
        format!("{roles}    下局庄家 {}", name(result.next_dealer))
    };
    let actions = add_ranked_summary(
        commands,
        table,
        &RankedSummary {
            players: game
                .players
                .iter()
                .map(|view| SummaryPlayer {
                    id: view.player.id,
                    profile: profile(view, context),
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
            title,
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
            reveal_duration: 0.4,
        })
    }

    fn summary_pause(&self, _game: &Self::Snapshot) -> Option<f32> {
        None
    }
}
