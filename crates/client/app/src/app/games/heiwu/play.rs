use super::table::HeiwuTable;
use crate::app::presentation::{
    MUTED, PlayEffectKind, SeatSide, TrickCardLayout, TrickCardRows, add_card_stars, add_text,
    game_side_control_scale, spawn_trick_play_area,
};
use bevy::picking::Pickable;
use bevy::prelude::*;
use leocard_heiwu::{HeiwuAction, HeiwuCard};
use leocard_protocol::HeiwuPlayerView;
use leocard_ui::{UiComposer, spawn_node};
use std::cmp::Reverse;

// 1280 宽下，左右头像和出牌区之间还要给上下两家的出牌留出中列。
pub(super) const SIDE_WIDTH: f32 = 228.0;
const CENTER_WIDTH: f32 = 356.0;

impl HeiwuTable<'_> {
    pub fn local_play_area(&self, commands: &mut UiComposer, table: Entity) -> Entity {
        let hint = self.no_response() && !self.state.history.showing();
        let parent = spawn_node(
            commands,
            table,
            Node {
                position_type: PositionType::Absolute,
                bottom: px(if hint { 50 } else { 10 }),
                left: px(0),
                right: px(0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            None,
        );
        commands.entity(parent).insert(Pickable::IGNORE);
        parent
    }

    pub fn play_area(
        &self,
        commands: &mut UiComposer,
        parent: Entity,
        view: &HeiwuPlayerView,
        side: SeatSide,
    ) {
        let player = view.player.id;
        let previous = self.state.history.showing();
        let action = if previous {
            self.state.history.action(player)
        } else {
            view.trick_action.as_ref()
        };
        let width = if matches!(side, SeatSide::Top) {
            CENTER_WIDTH
        } else {
            SIDE_WIDTH
        };
        let area = spawn_trick_play_area(commands, parent, side);
        commands
            .entity(area)
            .insert(Pickable::IGNORE)
            .entry::<Node>()
            .and_modify(move |mut node| {
                node.width = px(width);
                node.min_width = node.width;
            });
        let assets = self.context.assets;
        match action {
            Some(HeiwuAction::Play(cards)) => {
                let winning = !previous
                    && self
                        .game
                        .leading
                        .as_ref()
                        .is_some_and(|(id, _)| *id == player);
                let effect = self
                    .effects
                    .active
                    .as_ref()
                    .filter(|effect| {
                        winning
                            && effect.match_id == self.game.match_id
                            && effect.player == player
                            && effect.card_count == cards.len()
                            && effect.kind.is_sequence()
                    })
                    .map(|effect| effect.kind);
                let mut cards = cards.clone();
                cards.sort_unstable_by_key(|card| Reverse((card.rank(), card.0)));
                let mut rows = play_rows(cards.len(), side, width, effect);
                if !winning && !previous {
                    rows.tint = Color::srgb(0.77, 0.79, 0.80);
                }
                rows.render(
                    commands,
                    area,
                    side,
                    &cards,
                    assets,
                    |commands, image, card| {
                        if card == HeiwuCard::SPADE_FIVE {
                            add_card_stars(commands, image, 1, 14.0, 4.0, assets);
                        }
                    },
                );
            }
            Some(HeiwuAction::Pass) => {
                add_text(
                    commands,
                    area,
                    "不出",
                    23.0 * game_side_control_scale(),
                    MUTED,
                    assets,
                );
            }
            None => {}
        }
    }
}

fn play_rows(
    count: usize,
    side: SeatSide,
    width: f32,
    effect: Option<PlayEffectKind>,
) -> TrickCardRows {
    // 两侧长牌分为相近的两行，露出上排的点数与花色。上下两家始终横排。
    let per_row = if !matches!(side, SeatSide::Top) && count > 8 {
        count.div_ceil(2)
    } else {
        count.max(1)
    };
    let mut layout = TrickCardLayout::default();
    let gaps = per_row.saturating_sub(1) as f32;
    let card_width = (width / (1.0 + 0.32 * gaps)).min(80.0).min(layout.width);
    layout.height *= card_width / layout.width;
    layout.width = card_width;
    layout.reveal = (card_width * 0.39).min((width - card_width) / gaps.max(1.0));
    TrickCardRows {
        row_gap: -layout.height * 0.54,
        layout,
        per_row,
        tint: Color::WHITE,
        effect,
    }
}
