use super::actions::HeiwuUiAction;
use super::state::{HeiwuUiState, can_control};
use crate::app::games::{CardCounter, CounterRows};
use crate::app::presentation::{
    ACCENT, CardCounterCell, CardCounterWindowState, TEXT, add_card_counter_window,
    add_switch_drawer,
};
use crate::app::runtime::{ClientResource, UiAssets};
use crate::app::shell::{UiAction, UiState};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use leocard_client::{PlayerEconomy, PropId};
use leocard_heiwu::{HeiwuCard, build_deck};
use leocard_protocol::{GameSnapshot, HeiwuSnapshot};
use leocard_ui::{DrawerSwitch, SwitchDrawer, UiComposer};
use std::array;
use std::cmp::Reverse;

pub(super) fn sync_counter(
    client: Option<Res<ClientResource>>,
    economy: Res<PlayerEconomy>,
    windows: Query<&Window, With<PrimaryWindow>>,
    scale: Res<UiScale>,
    mut state: ResMut<HeiwuUiState>,
    mut ui: ResMut<UiState>,
) {
    let active = client.as_deref().is_some_and(|client| {
        let model = client.0.model();
        model
            .game_snapshot()
            .and_then(GameSnapshot::heiwu)
            .is_some_and(|game| game.result.is_none() && can_control(client, game))
            && model.game_prop_active(PropId::CardCounter, &economy)
    });
    if active && let Ok(window) = windows.single() {
        let counter = &mut state.counter;
        let right = (window.width() / scale.0 - counter.width() - 12.0).max(0.0);
        if !counter.active || counter.drag.position.x > right + 12.0 {
            counter.drag.position.x = right;
            ui.dirty = true;
        }
    }
    if state.counter.active != active {
        state.counter.active = active;
        state.counter.drag.grab = None;
        ui.dirty = true;
    }
}

pub(super) fn render(
    commands: &mut UiComposer,
    viewport: Entity,
    game: &HeiwuSnapshot,
    ui: &HeiwuUiState,
    assets: &UiAssets,
) {
    if !ui.counter.active || game.result.is_some() {
        return;
    }
    let drawer = add_switch_drawer(
        commands,
        viewport,
        SwitchDrawer {
            expanded: ui.counter.drawer_open,
            toggle_action: UiAction::Heiwu(HeiwuUiAction::ToggleCounterDrawer),
            switches: &[DrawerSwitch {
                short: "牌",
                label: "记牌器",
                enabled: ui.counter.enabled,
                action: UiAction::Heiwu(HeiwuUiAction::ToggleCounter),
            }],
        },
        assets,
    );
    commands
        .entity(drawer)
        .entry::<Node>()
        .and_modify(|mut node| {
            node.bottom = px(150);
        });
    if ui.counter.enabled {
        add_card_counter_window::<HeiwuUiState>(
            commands,
            viewport,
            ui.counter_window(),
            ui.counter_rows(game),
            assets,
        );
    }
}

impl CardCounter for HeiwuUiState {
    type Context = HeiwuSnapshot;

    fn counter_window(&self) -> &CardCounterWindowState {
        &self.counter
    }

    fn counter_rows(&self, game: &Self::Context) -> CounterRows {
        let remaining = remaining_cards(&game.hand, &game.played);
        let mut ranks = build_deck();
        ranks.sort_unstable_by_key(|card| Reverse((card.strength(), card.0)));
        ranks.dedup_by_key(|card| card.rank());
        [3, 2, 1, 0].map(|suit| {
            array::from_fn(|column| {
                // 大小王在 5 后面共用一列。
                let card = if column == 1 {
                    match suit {
                        3 => ranks[1],
                        1 => ranks[2],
                        _ => return None,
                    }
                } else {
                    let rank = ranks[column + usize::from(column > 1)].rank();
                    HeiwuCard(rank * 4 + suit)
                };
                Some(CardCounterCell {
                    face: card.into(),
                    remaining: remaining[usize::from(card.0)],
                    color: if card == HeiwuCard::SPADE_FIVE {
                        ACCENT
                    } else {
                        TEXT
                    },
                })
            })
        })
    }
}

fn remaining_cards(hand: &[HeiwuCard], played: &[HeiwuCard]) -> [u8; 54] {
    let mut remaining = [1; 54];
    for card in hand.iter().chain(played) {
        if let Some(count) = remaining.get_mut(usize::from(card.0)) {
            *count = 0;
        }
    }
    remaining
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn excludes_only_visible_cards_by_physical_identity() {
        let remaining = remaining_cards(
            &[HeiwuCard(8), HeiwuCard(52)],
            &[HeiwuCard(9), HeiwuCard(53)],
        );
        assert_eq!(&remaining[8..12], &[0, 0, 1, 1]);
        assert_eq!(&remaining[52..], &[0, 0]);
        assert_eq!(remaining.into_iter().sum::<u8>(), 50);
    }
}
