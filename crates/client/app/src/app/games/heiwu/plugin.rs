use super::state::HeiwuUiState;
use super::{actions, cards, counter, feedback};
use crate::app::presentation::{start_game_intro_finished, sync_card_voices};
use crate::app::runtime::{ClientUpdateSet, GameProjectionPlugin};
use crate::app::shell::UiActionSet;
use bevy::prelude::*;
use leocard_ui::drag_draggable_window;

pub(crate) struct HeiwuPlugin;

impl Plugin for HeiwuPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(GameProjectionPlugin::<HeiwuUiState>::default())
            .add_systems(
                Update,
                (drag_draggable_window::<HeiwuUiState>, cards::drag_selection)
                    .chain()
                    .in_set(ClientUpdateSet::Input)
                    .before(UiActionSet),
            )
            .add_systems(Update, actions::dispatch_actions.in_set(UiActionSet))
            .add_systems(
                Update,
                (
                    counter::sync_counter,
                    feedback::play_feedback.after(sync_card_voices),
                    cards::queue_deal.run_if(start_game_intro_finished),
                )
                    .in_set(ClientUpdateSet::Sync),
            )
            .add_systems(
                Update,
                cards::animate
                    .run_if(start_game_intro_finished)
                    .in_set(ClientUpdateSet::Animate),
            );
    }
}
