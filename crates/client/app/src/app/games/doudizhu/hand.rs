use super::DoudizhuUiState;
use crate::app::presentation::{CardSize, HandRow, game_side_control_scale};
use crate::app::runtime::UiAssets;
use bevy::prelude::*;
use leocard_doudizhu::DoudizhuCard;
use leocard_ui::UiComposer;
use std::cmp::Reverse;

pub(super) fn render_hand(
    commands: &mut UiComposer,
    parent: Entity,
    cards: &[DoudizhuCard],
    ui: &DoudizhuUiState,
    assets: &UiAssets,
) {
    let mut cards = cards.to_vec();
    cards.sort_by_key(|c| Reverse((c.rank(), c.0)));
    // 四人局地主最多 33 张，保留原有扇面宽度。
    let reveal = (760.0 / cards.len().max(1) as f32).clamp(18.0, 30.0 * game_side_control_scale());
    HandRow {
        cards: &cards,
        selected: &ui.selected,
        animations: &ui.card_animations,
        size: CardSize::ShengjiHand,
        reveal,
        hover_reveal: reveal,
        interactive: true,
    }
    .render(commands, parent, assets);
}
