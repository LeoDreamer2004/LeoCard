use super::state::{HeiwuUiState, can_act, can_control, leading};
use crate::app::games::HandSelection;
use crate::app::runtime::ClientResource;
use crate::app::shell::{
    DomainUiAction, PressedUiAction, UiAction, UiActionHandler, dispatch_domain_actions,
    game_command, send_game_command,
};
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use leocard_heiwu::{HeiwuAction, HeiwuRuleSet, can_play};
use leocard_protocol::{GameSnapshot, HeiwuCommand};

#[derive(Clone)]
pub(crate) enum HeiwuUiAction {
    ToggleModeMenu,
    CloseModeMenu,
    SelectMode(HeiwuRuleSet),
    ToggleCounterDrawer,
    ToggleCounter,
    ShowPreviousTrick,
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
        let Some(client) = context.client.as_deref_mut() else {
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
        if matches!(self, Self::ShowPreviousTrick) && game.result.is_none() {
            context.ui.history.toggle();
            return;
        }
        if !can_control(client, game) || !can_act(game) || context.ui.dealing() {
            return;
        }
        let action = match self {
            Self::Hint => {
                context.ui.history.hide();
                context.ui.next_hint();
                return;
            }
            Self::Pass if game.leading.is_some() => HeiwuAction::Pass,
            Self::Play => {
                let cards = context.ui.selection(game);
                if !can_play(&cards, leading(game)) {
                    return;
                }
                HeiwuAction::Play(cards)
            }
            _ => return,
        };
        if client.0.send(game_command(HeiwuCommand::Act(action))) {
            context.ui.history.hide();
            context.ui.clear_selection();
        }
    }
}
