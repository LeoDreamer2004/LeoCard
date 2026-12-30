use super::DoudizhuUiState;
use super::actions::dispatch_actions;
use super::dealing::queue_deal_animations;
use super::feedback::{DoudizhuFeedback, play_feedback};
use super::hand_interaction::{animate_hand_cards, handle_card_drag_selection};
use super::history::advance_previous_trick;
use super::voices::sync_doudizhu_voices;
use crate::app::presentation::{start_game_intro_finished, sync_card_voices};
use crate::app::runtime::{ClientResource, ClientUpdateSet};
use crate::app::shell::{UiActionSet, UiState};
use bevy::prelude::*;
use leocard_client::{PlayerEconomy, PropId};
use leocard_doudizhu::DoudizhuPhase;
use leocard_protocol::GameSnapshot;
use leocard_ui::drag_draggable_window;

pub(crate) struct DoudizhuPlugin;

impl Plugin for DoudizhuPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<DoudizhuUiState>()
            .init_resource::<DoudizhuFeedback>()
            .add_systems(Update, dispatch_actions.in_set(UiActionSet))
            .add_systems(Update, sync.in_set(ClientUpdateSet::Sync))
            .add_systems(Update, play_feedback.in_set(ClientUpdateSet::Sync))
            .add_systems(
                Update,
                advance_previous_trick.in_set(ClientUpdateSet::Animate),
            )
            .add_systems(
                Update,
                sync_doudizhu_voices
                    .after(sync_card_voices)
                    .in_set(ClientUpdateSet::Sync),
            )
            .add_systems(
                Update,
                queue_deal_animations
                    .after(play_feedback)
                    .run_if(start_game_intro_finished)
                    .in_set(ClientUpdateSet::Sync),
            )
            .add_systems(
                Update,
                (
                    drag_draggable_window::<DoudizhuUiState>,
                    handle_card_drag_selection,
                )
                    .chain()
                    .in_set(ClientUpdateSet::Input),
            )
            .add_systems(
                Update,
                animate_hand_cards
                    .run_if(start_game_intro_finished)
                    .in_set(ClientUpdateSet::Animate),
            );
    }
}

fn sync(
    client: Option<Res<ClientResource>>,
    economy: Res<PlayerEconomy>,
    mut state: ResMut<DoudizhuUiState>,
    mut ui: ResMut<UiState>,
) {
    let active = client.as_deref().is_some_and(|client| {
        let model = client.0.model();
        model
            .game_snapshot()
            .and_then(GameSnapshot::doudizhu)
            .is_some_and(|game| game.phase == DoudizhuPhase::Playing && !game.your_hand.is_empty())
            && model.game_prop_active(PropId::CardCounter, &economy)
    });
    if state.counter.active != active {
        state.counter.active = active;
        state.counter.drag.grab = None;
        ui.dirty = true;
    }
}
