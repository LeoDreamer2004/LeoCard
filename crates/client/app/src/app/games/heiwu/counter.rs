use super::actions::HeiwuUiAction;
use super::screen::HeiwuUiState;
use crate::app::games::{CardCounter, CounterRows};
use crate::app::presentation::{
    ACCENT, CardCounterCell, CardCounterWindowState, TEXT, add_card_counter_window,
    add_switch_drawer,
};
use crate::app::runtime::{ClientResource, UiAssets};
use crate::app::shell::{UiAction, UiState};
use bevy::prelude::*;
use leocard_client::{PlayerEconomy, PropId};
use leocard_doudizhu::DoudizhuCard;
use leocard_heiwu::HeiwuCard;
use leocard_platform::is_mobile;
use leocard_protocol::{GameSnapshot, HeiwuSnapshot};
use leocard_ui::{DrawerSwitch, SwitchDrawer, UiComposer};
use std::array;

const DISPLAY_RANKS: [u8; 13] = [2, 0, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 1];

pub(super) fn sync_counter(
    client: Option<Res<ClientResource>>,
    economy: Res<PlayerEconomy>,
    mut state: ResMut<HeiwuUiState>,
    mut ui: ResMut<UiState>,
) {
    let active = client.as_deref().is_some_and(|client| {
        let model = client.0.model();
        !model.is_spectating()
            && model
                .game_snapshot()
                .and_then(GameSnapshot::heiwu)
                .is_some_and(|game| game.result.is_none() && model.you() == Some(game.you))
    }) && economy.active(PropId::CardCounter);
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
            node.bottom = px(if is_mobile() { 340 } else { 264 });
        });
    if ui.counter.enabled {
        add_card_counter_window::<HeiwuUiState>(
            commands,
            viewport,
            ui.counter_window(),
            ui.counter_rows(game, assets),
            assets,
        );
    }
}

impl CardCounter for HeiwuUiState {
    type Context = HeiwuSnapshot;

    fn counter_window(&self) -> &CardCounterWindowState {
        &self.counter
    }

    fn counter_rows(&self, game: &Self::Context, assets: &UiAssets) -> CounterRows {
        let remaining = remaining_cards(&game.hand, &game.played);
        [3, 2, 1, 0].map(|suit| {
            array::from_fn(|column| {
                let card = if column == 1 {
                    match suit {
                        3 => 53,
                        1 => 52,
                        _ => return None,
                    }
                } else {
                    let rank_index = column - usize::from(column > 1);
                    DISPLAY_RANKS[rank_index] * 4 + suit
                };
                Some(CardCounterCell {
                    image: assets.playing_cards.face(DoudizhuCard(card)),
                    remaining: remaining[usize::from(card)],
                    color: if card == HeiwuCard::SPADE_FIVE.0 {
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
