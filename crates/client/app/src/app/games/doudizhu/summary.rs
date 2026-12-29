use super::screen::DoudizhuScreen;
use crate::app::games::GameSummary;
use crate::app::presentation::{
    GameSummaryAnimation, PlayerMenuProfile, RankedSummary, SummaryDescriptor, SummaryPlayer,
    SummaryRows, SummaryScore, add_ranked_summary,
};
use crate::app::runtime::{AvatarImages, UiAssets};
use crate::app::shell::{
    CozyButtonVariant, LobbyUiAction, SummaryActions, UiAction, add_cozy_button_variant,
    add_cozy_disabled_button, add_summary_actions,
};
use bevy::prelude::*;
use leocard_protocol::DoudizhuSnapshot;
use leocard_ui::UiComposer;

pub(super) fn render(
    commands: &mut UiComposer,
    parent: Entity,
    game: &DoudizhuSnapshot,
    avatars: &AvatarImages,
    animation: &GameSummaryAnimation,
    assets: &UiAssets,
) {
    let Some(result) = &game.result else {
        return;
    };
    let landlord = game
        .players
        .iter()
        .find(|player| Some(player.player.id) == game.landlord)
        .map_or("玩家", |player| player.player.name.as_str());
    let caption = if game.match_complete {
        format!(
            "{} 轮 共 {} 局 按累计得分排名",
            game.rules.rounds,
            game.progress.total_hands()
        )
    } else {
        format!(
            "第 {}/{} 轮 第 {}/{} 局 地主 {landlord} 底分 {} 倍数 ×{}{}",
            game.progress.round(),
            game.rules.rounds,
            game.progress.hand_in_round(),
            game.rules.mode.players(),
            game.highest_bid,
            game.multiplier,
            if result.spring { " 春天" } else { "" },
        )
    };
    let scores = if game.match_complete {
        &game.scores
    } else {
        &result.scores
    };
    let actions = add_ranked_summary(
        commands,
        parent,
        &RankedSummary {
            players: game
                .players
                .iter()
                .map(|player| SummaryPlayer {
                    id: player.player.id,
                    profile: PlayerMenuProfile {
                        name: &player.player.name,
                        avatar: player.player.avatar.and_then(|id| avatars.remote.get(&id)),
                        reference_points: player.player.reference_points,
                        completed_games: player.player.completed_games,
                        public_profile: &player.player.public_profile,
                    },
                    ready: player.ready,
                })
                .collect(),
            rows: SummaryRows::Scores(
                game.players
                    .iter()
                    .map(|player| {
                        SummaryScore::signed(
                            player.player.id,
                            scores[usize::from(player.player.id.0)],
                        )
                    })
                    .collect(),
                "分",
            ),
            reference_changes: &game.reference_changes,
            title: if game.match_complete {
                "整场结算"
            } else if result.landlord_won {
                "地主获胜"
            } else {
                "农民获胜"
            },
            caption: &caption,
        },
        assets,
        animation,
    );
    let ready = game
        .players
        .iter()
        .find(|player| player.player.id == game.you)
        .map(|player| player.ready);
    if game.match_complete {
        add_summary_actions(
            commands,
            actions,
            SummaryActions {
                is_host: game.you == game.host,
                ready,
                again: "开始下一场",
            },
            assets,
        );
    } else {
        commands
            .entity(actions)
            .entry::<Node>()
            .and_modify(|mut node| node.justify_content = JustifyContent::Center);
        match ready {
            Some(false) => {
                add_cozy_button_variant(
                    commands,
                    actions,
                    "准备下一局",
                    UiAction::Lobby(LobbyUiAction::PlayAgain),
                    assets,
                    px(150),
                    48.0,
                    CozyButtonVariant::Cool,
                );
            }
            Some(true) => {
                add_cozy_disabled_button(commands, actions, "已准备", assets, px(150), 48.0);
            }
            None => {
                add_cozy_disabled_button(commands, actions, "观战中", assets, px(150), 48.0);
            }
        }
    }
}

impl GameSummary for DoudizhuScreen<'_> {
    fn summary_descriptor(&self, game: &Self::Snapshot) -> Option<SummaryDescriptor> {
        let result = game.result.as_ref()?;
        Some(SummaryDescriptor {
            match_id: game.match_id,
            settlement_index: Some(u32::from(game.progress.hand_number)),
            entry_count: game.players.len(),
            nonnegative_outcome: if game.match_complete {
                game.scores
                    .get(usize::from(game.you.0))
                    .is_none_or(|score| *score >= 0)
            } else {
                result
                    .scores
                    .get(usize::from(game.you.0))
                    .is_none_or(|score| *score >= 0)
            },
            reveal_duration: 0.4,
        })
    }

    fn summary_pause(&self, _game: &Self::Snapshot) -> Option<f32> {
        None
    }
}
