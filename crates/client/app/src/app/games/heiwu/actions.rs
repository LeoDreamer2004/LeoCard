use super::screen::{HeiwuUiState, can_act};
use crate::app::games::HandSelection;
use crate::app::runtime::ClientResource;
use crate::app::shell::{
    DomainUiAction, PressedUiAction, UiAction, UiActionHandler, dispatch_domain_actions,
    send_game_command,
};
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use leocard_heiwu::{HeiwuAction, HeiwuRuleSet, can_play, suggest_action};
use leocard_protocol::{GameSnapshot, HeiwuCommand};

#[derive(Clone)]
pub(crate) enum HeiwuUiAction {
    ToggleModeMenu,
    CloseModeMenu,
    SelectMode(HeiwuRuleSet),
    ToggleCounterDrawer,
    ToggleCounter,
    Card,
    Play,
    Pass,
    Hint,
}

impl DomainUiAction for HeiwuUiAction {
    fn extract(action: &UiAction) -> Option<&Self> {
        if let UiAction::Heiwu(action) = action {
            Some(action)
        } else {
            None
        }
    }

    fn rebuilds_ui(&self) -> bool {
        matches!(
            self,
            Self::Hint
                | Self::ToggleModeMenu
                | Self::CloseModeMenu
                | Self::SelectMode(_)
                | Self::ToggleCounterDrawer
                | Self::ToggleCounter
        )
    }
}

#[derive(SystemParam)]
pub(super) struct ActionContext<'w> {
    client: Option<ResMut<'w, ClientResource>>,
    ui: ResMut<'w, HeiwuUiState>,
}

pub(super) fn dispatch_actions(
    mut actions: MessageReader<PressedUiAction>,
    mut context: ActionContext,
) {
    dispatch_domain_actions::<HeiwuUiAction, _>(&mut actions, &mut context);
}

impl UiActionHandler<ActionContext<'_>> for HeiwuUiAction {
    fn handle(&self, context: &mut ActionContext<'_>) {
        match self {
            Self::ToggleCounterDrawer => {
                if context.ui.counter.active {
                    context.ui.counter.drawer_open = !context.ui.counter.drawer_open;
                }
                return;
            }
            Self::ToggleCounter => {
                if context.ui.counter.active {
                    context.ui.counter.enabled = !context.ui.counter.enabled;
                }
                return;
            }
            Self::ToggleModeMenu => {
                context.ui.mode_menu_open = !context.ui.mode_menu_open;
                return;
            }
            Self::CloseModeMenu => {
                context.ui.mode_menu_open = false;
                return;
            }
            Self::SelectMode(rules) => {
                context.ui.mode_menu_open = false;
                send_game_command(&mut context.client, HeiwuCommand::UpdateRules(*rules));
                return;
            }
            _ => {}
        }
        let Some(game) = context
            .client
            .as_deref()
            .filter(|client| !client.0.model().is_spectating())
            .and_then(|client| client.0.model().game_snapshot())
            .and_then(GameSnapshot::heiwu)
        else {
            return;
        };
        if !can_act(game) {
            return;
        }
        let leading = game.leading.as_ref().map(|(_, cards)| cards.as_slice());
        let action = match self {
            Self::Card
            | Self::ToggleModeMenu
            | Self::CloseModeMenu
            | Self::SelectMode(_)
            | Self::ToggleCounterDrawer
            | Self::ToggleCounter => return,
            Self::Pass => {
                if leading.is_none() {
                    return;
                }
                HeiwuAction::Pass
            }
            Self::Play => {
                let cards: Vec<_> = game
                    .hand
                    .iter()
                    .copied()
                    .filter(|card| context.ui.selected_cards().contains(card))
                    .collect();
                if !can_play(&cards, leading) {
                    return;
                }
                HeiwuAction::Play(cards)
            }
            Self::Hint => {
                if let HeiwuAction::Play(cards) = suggest_action(&game.hand, leading) {
                    context.ui.replace_selection(cards);
                }
                return;
            }
        };
        send_game_command(&mut context.client, HeiwuCommand::Act(action));
    }
}
