use super::state::{HeiwuUiState, can_act, can_control, can_select, leading};
use crate::app::presentation::{
    CardAnimationState, CardSize, HandRow, HandRowInput, HandRowMotion, PendingDealSound,
    game_side_control_scale, qigui_hand_card_reveal,
};
use crate::app::runtime::{CardFace, ClientResource, UiAssets};
use crate::app::shell::{ModalInputScope, UiState};
use bevy::prelude::*;
use leocard_doudizhu::{DoudizhuCard, DoudizhuPlayKind};
use leocard_heiwu::{HeiwuCard, build_deck, can_play, classify_pattern, hint_options};
use leocard_protocol::{GameSnapshot, HeiwuSnapshot};
use leocard_ui::UiComposer;
use std::cmp::Reverse;
use std::collections::HashSet;

impl From<HeiwuCard> for CardFace {
    fn from(card: HeiwuCard) -> Self {
        DoudizhuCard(card.0).into()
    }
}

/// 大厅和记牌器共用规则中的点数顺序，每个点数用黑桃代表。
pub(super) fn rank_examples() -> Vec<HeiwuCard> {
    let mut deck = build_deck();
    deck.sort_unstable_by_key(|card| Reverse((card.strength(), card.0)));
    deck.dedup_by_key(|card| card.rank());
    deck
}

pub(super) fn render_hand(
    commands: &mut UiComposer,
    row: Entity,
    game: &HeiwuSnapshot,
    state: &HeiwuUiState,
    interactive: bool,
    assets: &UiAssets,
) {
    let cards: Vec<_> = game.hand.iter().rev().copied().collect();
    HandRow {
        cards: &cards,
        selected: &state.selected,
        animations: &state.animations,
        size: CardSize::QiGuiHand,
        reveal: qigui_hand_card_reveal(cards.len()),
        hover_reveal: 44.0 * game_side_control_scale(),
        interactive,
    }
    .render(commands, row, assets);
}

pub(super) fn queue_deal(
    mut commands: Commands,
    client: Option<Res<ClientResource>>,
    assets: Res<UiAssets>,
    mut state: ResMut<HeiwuUiState>,
    mut ui: ResMut<UiState>,
) {
    if !state.pending_deal {
        return;
    }
    state.pending_deal = false;
    let Some(client) = client.as_deref() else {
        return;
    };
    let Some(game) = client
        .0
        .model()
        .game_snapshot()
        .and_then(GameSnapshot::heiwu)
    else {
        return;
    };
    if !can_control(client, game) || !game.played.is_empty() {
        return;
    }
    for (index, &card) in game.hand.iter().rev().enumerate() {
        let delay = index as f32 * 0.035;
        state.animations.insert(
            card,
            CardAnimationState {
                dealing: true,
                deal_elapsed: -delay,
                ..default()
            },
        );
        if !assets.audio.deal_sounds.is_empty() {
            commands.spawn(PendingDealSound {
                remaining: delay,
                variant: fastrand::usize(..assets.audio.deal_sounds.len()),
            });
        }
    }
    ui.dirty = true;
}

pub(super) fn animate(
    time: Res<Time>,
    mut motion: HandRowMotion<HeiwuCard>,
    mut state: ResMut<HeiwuUiState>,
    mut ui: ResMut<UiState>,
) {
    let state = &mut *state;
    let dealing = state.dealing();
    motion.animate(&state.selected, &mut state.animations);
    if state.history.advance(time.delta_secs()) || (dealing && !state.dealing()) {
        ui.dirty = true;
    }
}

pub(super) fn drag_selection(
    client: Option<Res<ClientResource>>,
    mut input: HandRowInput<HeiwuCard>,
    mouse: Res<ButtonInput<MouseButton>>,
    modal: ModalInputScope,
    mut state: ResMut<HeiwuUiState>,
    mut ui: ResMut<UiState>,
) {
    let Some(client) = client.as_deref() else {
        return;
    };
    let Some(game) = client
        .0
        .model()
        .game_snapshot()
        .and_then(GameSnapshot::heiwu)
    else {
        return;
    };
    if !can_control(client, game)
        || !can_select(game)
        || state.dealing()
        || ui.leaving_room
        || ui.settings.open
        || modal.top().is_some()
        || state.counter.drag.grab.is_some()
    {
        input.cancel();
        return;
    }
    let changed = if mouse.just_pressed(MouseButton::Right) {
        input.cancel();
        let changed = !state.selected.is_empty() || state.history.showing();
        state.selected.clear();
        changed
    } else {
        let target = if can_act(game) { leading(game) } else { None };
        input.select(&mut state.selected, |selection| {
            refine_drag(selection, target)
        })
    };
    if changed {
        state.history.hide();
        ui.dirty = true;
    }
}

fn refine_drag(selection: &mut HashSet<HeiwuCard>, target: Option<&[HeiwuCard]>) {
    let cards: Vec<_> = selection.iter().copied().collect();
    if can_play(&cards, target) {
        return;
    }
    // 在滑过的牌中优先保留最长的合法顺子或连对，不替玩家额外选中黑桃 5。
    if let Some(run) = hint_options(&cards, target).into_iter().find(|run| {
        classify_pattern(run).is_some_and(|play| {
            matches!(
                play.kind,
                DoudizhuPlayKind::Straight | DoudizhuPlayKind::Pairs
            )
        })
    }) {
        *selection = run.into_iter().collect();
    }
}
