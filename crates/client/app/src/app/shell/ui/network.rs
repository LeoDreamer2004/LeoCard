//! 网络会话变化驱动的页面、弹窗和开局演出协调。

use super::super::{
    ConfirmationDialog, ConnectionEndFeedback, LobbyGameMotion, LobbyUiAction, PageMotion,
    ProfileMotion, SettingsMotion, UiAction, UiState,
};
use crate::app::games::ScreenChangeCapture;
use crate::app::presentation::{
    LobbySeatTransitionSnapshot, LobbySeatTransitionSource, StartGameSeatTransition,
};
use crate::app::runtime::{ClientResource, PageErrorState};
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use leocard_client::{ClientModel, ClientPhaseRef, GameClient, NetworkState};
use leocard_protocol::{LobbySnapshot, RequestId, RoomModerationSnapshot};

pub(crate) struct NetworkUiSnapshot {
    previous_state: NetworkState,
    reconnect_notice: bool,
    previous_lobby: Option<LobbySnapshot>,
    previous_moderation: Option<RoomModerationSnapshot>,
    was_home: bool,
    was_game: bool,
    was_host: bool,
    lobby_seat_snapshots: Vec<LobbySeatTransitionSnapshot>,
    game_change: ScreenChangeCapture,
}
#[derive(SystemParam)]
pub(crate) struct NetworkUiContext<'w, 's> {
    ui: ResMut<'w, UiState>,
    confirmation: ResMut<'w, ConfirmationDialog>,
    page_motion: ResMut<'w, PageMotion>,
    lobby_game_motion: ResMut<'w, LobbyGameMotion>,
    settings_motion: ResMut<'w, SettingsMotion>,
    profile_motion: ResMut<'w, ProfileMotion>,
    seat_transition: ResMut<'w, StartGameSeatTransition>,
    lobby_seats: Query<
        'w,
        's,
        (
            &'static LobbySeatTransitionSource,
            &'static ComputedNode,
            &'static UiGlobalTransform,
        ),
    >,
    commands: Commands<'w, 's>,
}
impl NetworkUiContext<'_, '_> {
    pub(crate) fn refresh_open_profile(&mut self) {
        if self.ui.profile.open {
            self.ui.dirty = true;
        }
    }

    pub(crate) fn before_poll(&self, client: &GameClient) -> NetworkUiSnapshot {
        NetworkUiSnapshot {
            previous_state: client.state().clone(),
            reconnect_notice: client.reconnecting_message().is_some(),
            previous_lobby: client.model().lobby().cloned(),
            previous_moderation: client.model().room_moderation().cloned(),
            was_home: matches!(
                client.model().phase(),
                ClientPhaseRef::Idle | ClientPhaseRef::Closed
            ),
            was_host: client.model().is_host(),
            was_game: client.model().active_game_meta().is_some(),
            lobby_seat_snapshots: collect_lobby_seats(client.model().lobby(), &self.lobby_seats),
            game_change: ScreenChangeCapture::capture(client.model().game_snapshot()),
        }
    }

    pub(crate) fn after_poll(
        &mut self,
        client: &GameClient,
        before: NetworkUiSnapshot,
        page_error: &mut PageErrorState,
        exit_reply: Option<RequestId>,
    ) {
        let NetworkUiSnapshot {
            previous_state,
            reconnect_notice,
            previous_lobby,
            previous_moderation,
            was_home,
            was_game,
            was_host,
            lobby_seat_snapshots,
            game_change,
        } = before;
        let connection_end = ConnectionEndFeedback {
            client,
            was_host,
            leaving_room: self.ui.leaving_room,
        }
        .message();
        if was_game && (client.model().active_game_meta().is_none() || connection_end.is_some()) {
            self.lobby_game_motion.cancel();
            self.page_motion.begin_return();
            self.ui.achievements.open = false;
            self.ui.shop.open = false;
            self.close_modals();
        }
        if was_home && client.model().lobby().is_some() {
            self.ui.achievements.open = false;
            self.ui.shop.open = false;
            self.page_motion.begin();
        }
        if previous_lobby.is_some()
            && client.model().active_game_meta().is_none()
            && (client.model().left_room()
                || client.model().room_closed()
                || matches!(client.state(), NetworkState::Failed(_)))
        {
            self.page_motion.begin();
        }
        if previous_lobby.is_some() && client.model().active_game_meta().is_some() {
            self.page_motion.cancel();
            self.lobby_game_motion.begin();
            self.close_modals();
        }
        sync_start_game_transition(
            client.model(),
            previous_lobby.is_some(),
            lobby_seat_snapshots,
            &mut self.seat_transition,
        );

        if let Some(error) = connection_end {
            // 只有这次关闭窗口发起的离场得到确认才退出，断线和他人解散均不触发。
            if let Some(request) = self.ui.quit_request.take()
                && exit_reply == Some(request)
            {
                self.commands.write_message(AppExit::Success);
            }
            if !was_home {
                self.ui.rooms.set_open(!was_host);
                self.ui.achievements.open = false;
                self.ui.shop.open = false;
                self.close_modals();
            }
            self.ui.rooms.connecting = false;
            page_error.error = error;
            self.ui.leaving_room = false;
            self.ui.dirty = true;
            self.commands.remove_resource::<ClientResource>();
        }
        if previous_moderation.as_ref() != client.model().room_moderation()
            || reconnect_notice != client.reconnecting_message().is_some()
            || previous_state != *client.state()
            || !game_change.is_transient(client.model().game_snapshot())
        {
            self.ui.dirty = true;
        }
    }

    fn close_modals(&mut self) {
        self.confirmation.dismiss_if(|action| {
            matches!(
                action,
                UiAction::Lobby(
                    LobbyUiAction::RequestLeaveVote { .. } | LobbyUiAction::LeaveRoom { .. }
                )
            )
        });
        self.ui.settings.open = false;
        self.ui.profile.open = false;
        self.ui.profile.player = None;
        self.settings_motion.target_open = false;
        self.settings_motion.progress = 0.0;
        self.profile_motion.target_open = false;
        self.profile_motion.progress = 0.0;
    }
}

fn collect_lobby_seats(
    lobby: Option<&LobbySnapshot>,
    seats: &Query<(
        &LobbySeatTransitionSource,
        &ComputedNode,
        &UiGlobalTransform,
    )>,
) -> Vec<LobbySeatTransitionSnapshot> {
    let Some(lobby) = lobby else {
        return Vec::new();
    };
    seats
        .iter()
        .filter_map(|(source, node, transform)| {
            let player = lobby
                .players
                .iter()
                .find(|player| player.player.id == source.0)?;
            let size = node.size() * node.inverse_scale_factor();
            (size.min_element() > 1.0).then(|| LobbySeatTransitionSnapshot {
                player: player.player.id,
                center_global: transform.to_scale_angle_translation().2,
                size,
            })
        })
        .collect()
}

fn sync_start_game_transition(
    model: &ClientModel,
    had_lobby: bool,
    mut seats: Vec<LobbySeatTransitionSnapshot>,
    transition: &mut StartGameSeatTransition,
) {
    let active_game = model.active_game_meta();
    if had_lobby {
        if let Some(game) = active_game {
            seats.retain(|seat| game.players.contains(&seat.player));
            transition.begin(game.match_id, seats);
        } else {
            transition.clear();
        }
    } else if model.lobby().is_some() || active_game.is_none() {
        transition.clear();
    }
}
