//! 席位、准备、开局与离开房间动作。

use super::super::{
    ConfirmationDialog, CozyButtonVariant, DomainUiAction, PageMotion, PressedUiAction, UiAction,
    UiActionHandler, UiState, dispatch_domain_actions,
};
use crate::app::games::uno::UnoUiState;
#[cfg(not(target_arch = "wasm32"))]
use crate::app::runtime::AiModels;
#[cfg(not(target_arch = "wasm32"))]
use crate::app::runtime::AppearancePreferences;
use crate::app::runtime::{ClientResource, PageErrorState};
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use leocard_client::ClientModel;
#[cfg(not(target_arch = "wasm32"))]
use leocard_client::ClientPhaseRef;
use leocard_game_common::PlayerId;
use leocard_protocol::{ClientCommand, Revision, SeatId};

#[derive(Clone)]
pub(crate) enum LobbyUiAction {
    SelectSeat(SeatId),
    ToggleReady,
    StartGame,
    ReturnToLobby,
    PlayAgain,
    LeaveRoom { quit: bool },
    RequestLeaveRoom,
    RequestLeaveVote { quit: bool },
    VoteLeave { vote: Revision, agree: bool },
    KickPlayer(PlayerId),
}

impl DomainUiAction for LobbyUiAction {
    fn extract(action: &UiAction) -> Option<&Self> {
        let UiAction::Lobby(action) = action else {
            return None;
        };
        Some(action)
    }
}

#[derive(SystemParam)]
pub(crate) struct LobbyActionContext<'w, 's> {
    #[cfg(not(target_arch = "wasm32"))]
    ai: Res<'w, AiModels>,
    #[cfg(not(target_arch = "wasm32"))]
    appearance: Res<'w, AppearancePreferences>,
    client: Option<ResMut<'w, ClientResource>>,
    ui: ResMut<'w, UiState>,
    uno_ui: ResMut<'w, UnoUiState>,
    page_error: ResMut<'w, PageErrorState>,
    page_motion: ResMut<'w, PageMotion>,
    confirmation: ResMut<'w, ConfirmationDialog>,
    commands: Commands<'w, 's>,
}

pub(crate) fn dispatch_lobby_actions(
    mut actions: MessageReader<PressedUiAction>,
    mut context: LobbyActionContext,
) {
    dispatch_domain_actions::<LobbyUiAction, _>(&mut actions, &mut context);
}

impl UiActionHandler<LobbyActionContext<'_, '_>> for LobbyUiAction {
    fn handle(&self, context: &mut LobbyActionContext<'_, '_>) {
        let client = &mut context.client;
        let ui = &mut context.ui;
        match self {
            LobbyUiAction::SelectSeat(seat) => {
                if let Some(client) = client.as_deref_mut() {
                    client.0.send(ClientCommand::SelectSeat { seat: *seat });
                }
            }
            LobbyUiAction::ToggleReady => toggle_ready(client),
            LobbyUiAction::StartGame => {
                context.uno_ui.expansion_settings_open = false;
                #[cfg(not(target_arch = "wasm32"))]
                if let Some(client) = client.as_deref_mut()
                    && client.0.model().is_host()
                    && let Some(rules) = client.0.model().game_rules()
                {
                    let count = match client.0.model().phase() {
                        ClientPhaseRef::Lobby(lobby) => lobby.players.len(),
                        _ => 0,
                    };
                    let model = context
                        .ai
                        .configured_model(&context.appearance.ai, rules, count);
                    client.0.send(ClientCommand::ConfigureBotAi {
                        model,
                        device: context.appearance.ai.device,
                    });
                }
                send(client, ClientCommand::StartGame);
            }
            LobbyUiAction::ReturnToLobby => send(client, ClientCommand::ReturnToLobby),
            LobbyUiAction::PlayAgain => send(client, ClientCommand::PlayAgain),
            LobbyUiAction::KickPlayer(player) => {
                send(client, ClientCommand::KickPlayer { player: *player })
            }
            LobbyUiAction::RequestLeaveRoom => {
                if let Some(client) = client.as_deref()
                    && !ui.leaving_room
                {
                    show_leave_dialog(client.0.model(), &mut context.confirmation, false);
                    ui.dirty = true;
                }
            }
            LobbyUiAction::RequestLeaveVote { quit } => {
                if let Some(client) = client.as_deref_mut()
                    && let Some(request) = client.0.send_tracked(ClientCommand::RequestLeaveVote)
                {
                    ui.quit_request = quit.then_some(request);
                }
            }
            LobbyUiAction::VoteLeave { vote, agree } => send(
                client,
                ClientCommand::VoteLeave {
                    vote: *vote,
                    agree: *agree,
                },
            ),
            LobbyUiAction::LeaveRoom { quit } => {
                context.uno_ui.expansion_settings_open = false;
                if let Some(client) = client.as_deref_mut() {
                    let request = client.0.send_tracked(ClientCommand::LeaveRoom);
                    ui.leaving_room = request.is_some();
                    ui.quit_request = request.filter(|_| *quit);
                    if *quit && !ui.leaving_room {
                        context.page_error.error =
                            Some("未能发送退出请求，请稍后再试。".to_owned());
                        ui.dirty = true;
                    } else if !ui.leaving_room {
                        ui.rooms.set_open(!client.0.model().is_host());
                        if client.0.model().active_game_meta().is_some() {
                            context.page_motion.begin_return();
                        } else if client.0.model().lobby().is_some() {
                            context.page_motion.begin();
                        }
                        context.page_error.error = None;
                        ui.dirty = true;
                        context.commands.remove_resource::<ClientResource>();
                    }
                }
            }
        }
    }
}

pub(in crate::app::shell) fn playing_seat(model: &ClientModel) -> bool {
    model
        .game_snapshot()
        .is_some_and(|game| game.settlement().is_none())
        && !model.is_spectating()
}

pub(in crate::app::shell) fn show_leave_dialog(
    model: &ClientModel,
    dialog: &mut ConfirmationDialog,
    quit: bool,
) {
    let title = if quit { "关闭游戏" } else { "退出房间" };
    let leave = UiAction::Lobby(LobbyUiAction::LeaveRoom { quit });
    if model.is_host() {
        dialog.show_actions(
            title,
            "解散后所有玩家将退出房间，不计逃跑。",
            ("我要解散", CozyButtonVariant::Danger, leave),
            None,
        );
    } else if playing_seat(model) {
        dialog.show_actions(
            title,
            "超过半数玩家同意即可退出，强退将视为逃跑。",
            (
                "协商退出",
                CozyButtonVariant::Cool,
                UiAction::Lobby(LobbyUiAction::RequestLeaveVote { quit }),
            ),
            Some(("我要强退！", "确定要强退吗？", leave)),
        );
    } else {
        dialog.show_with_button(
            title.to_owned(),
            "确定退出当前房间吗？".to_owned(),
            leave,
            "确定退出",
            CozyButtonVariant::Danger,
        );
    }
}

fn send(client: &mut Option<ResMut<ClientResource>>, command: ClientCommand) {
    if let Some(client) = client.as_deref_mut() {
        client.0.send(command);
    }
}

fn toggle_ready(client: &mut Option<ResMut<ClientResource>>) {
    let Some(client) = client.as_deref_mut() else {
        return;
    };
    let ready = client
        .0
        .model()
        .lobby()
        .and_then(|lobby| {
            let you = client.0.model().you()?;
            lobby.players.iter().find(|player| player.player.id == you)
        })
        .is_some_and(|player| player.ready);
    client.0.send(ClientCommand::SetReady { ready: !ready });
}
