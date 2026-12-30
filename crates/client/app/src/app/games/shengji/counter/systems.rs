use super::super::ShengjiUiState;
use crate::app::runtime::ClientResource;
use crate::app::shell::UiState;
use bevy::prelude::*;
use leocard_client::{PlayerEconomy, PropId};
use leocard_protocol::{GameSnapshot, ShengjiPhaseView};

pub(in super::super) fn sync_counter(
    client: Option<Res<ClientResource>>,
    economy: Res<PlayerEconomy>,
    mut game_ui: ResMut<ShengjiUiState>,
    mut ui: ResMut<UiState>,
) {
    let state = &mut game_ui.counter;
    let model = client.as_deref().map(|client| client.0.model());
    let game = model.and_then(|model| model.game_snapshot().and_then(GameSnapshot::shengji));
    let active = game.is_some_and(|game| {
        matches!(game.phase, ShengjiPhaseView::Playing)
            && game.players.iter().any(|player| player.hand_len > 0)
    }) && model
        .is_some_and(|model| model.game_prop_active(PropId::CardCounter, &economy));
    if state.window.active != active {
        state.window.active = active;
        state.window.drag.grab = None;
        ui.dirty = true;
    }
    if let Some(game) = game {
        state.counts.update(game);
    }
}
