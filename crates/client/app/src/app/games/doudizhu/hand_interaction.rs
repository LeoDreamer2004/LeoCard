use super::DoudizhuUiState;
use crate::app::presentation::{HandRowInput, HandRowMotion};
use crate::app::runtime::ClientResource;
use crate::app::shell::UiState;
use bevy::prelude::*;
use leocard_doudizhu::{DoudizhuCard, DoudizhuRuleSet, classify};
use leocard_protocol::GameSnapshot;
use std::collections::HashSet;

pub(super) fn handle_card_drag_selection(
    client: Option<Res<ClientResource>>,
    mut input: HandRowInput<DoudizhuCard>,
    mut game_ui: ResMut<DoudizhuUiState>,
    mut ui: ResMut<UiState>,
) {
    let Some(game) = client
        .as_deref()
        .and_then(|c| c.0.model().game_snapshot().and_then(GameSnapshot::doudizhu))
    else {
        return;
    };
    if game.result.is_some()
        || game_ui.kitty_open
        || game
            .players
            .iter()
            .any(|p| p.player.id == game.you && p.auto_play)
    {
        input.cancel();
        return;
    }
    ui.dirty |= input.select(&mut game_ui.selected, |cards| {
        refine_drag_selection(cards, game.rules)
    });
}

pub(super) fn refine_drag_selection(selected: &mut HashSet<DoudizhuCard>, rules: DoudizhuRuleSet) {
    let cards: Vec<_> = selected.iter().copied().collect();
    if classify(&cards, rules).is_some() {
        return;
    }
    retain_largest_straight(selected);
}

pub(super) fn retain_largest_straight(selected: &mut HashSet<DoudizhuCard>) {
    let mut by_rank: [Option<DoudizhuCard>; 12] = [None; 12];
    for &card in selected.iter() {
        let rank = usize::from(card.rank());
        if rank < by_rank.len() {
            by_rank[rank] = Some(by_rank[rank].map_or(card, |current| current.min(card)));
        }
    }

    let mut best = None;
    let mut start = 0;
    while start < by_rank.len() {
        if by_rank[start].is_none() {
            start += 1;
            continue;
        }
        let mut end = start + 1;
        while end < by_rank.len() && by_rank[end].is_some() {
            end += 1;
        }
        if end - start >= 5
            && best.is_none_or(|(best_start, best_end)| {
                (end - start, end) > (best_end - best_start, best_end)
            })
        {
            best = Some((start, end));
        }
        start = end;
    }

    let Some((start, end)) = best else {
        return;
    };
    selected.retain(|card| {
        let rank = usize::from(card.rank());
        (start..end).contains(&rank) && by_rank[rank] == Some(*card)
    });
}

pub(super) fn animate_hand_cards(
    mut motion: HandRowMotion<DoudizhuCard>,
    mut ui: ResMut<DoudizhuUiState>,
) {
    let ui = &mut *ui;
    motion.animate(&ui.selected, &mut ui.card_animations);
}
