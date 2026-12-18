//! 桌面窗口关闭请求与房间退出确认。

use crate::app::runtime::ClientResource;
use crate::app::shell::{ConfirmationDialog, UiState, playing_seat, show_leave_dialog};
use bevy::prelude::*;
use bevy::window::{ClosingWindow, PrimaryWindow, WindowCloseRequested};
use leocard_client::NetworkState;

pub(super) fn handle_window_close(
    mut commands: Commands,
    mut requests: MessageReader<WindowCloseRequested>,
    primary: Query<(), With<PrimaryWindow>>,
    closing: Query<Entity, With<ClosingWindow>>,
    client: Option<Res<ClientResource>>,
    mut dialog: ResMut<ConfirmationDialog>,
    mut ui: ResMut<UiState>,
) {
    // 保留 Bevy 的两帧关窗流程，让渲染端先释放窗口。
    for window in &closing {
        commands.entity(window).despawn();
    }
    for request in requests.read() {
        if primary.contains(request.window)
            && let Some(client) = client.as_deref()
            && matches!(client.0.state(), NetworkState::Connected(_))
            && playing_seat(client.0.model())
        {
            if !ui.leaving_room && !dialog.is_busy() {
                show_leave_dialog(client.0.model(), &mut dialog, true);
                ui.dirty = true;
            }
        } else {
            commands.entity(request.window).try_insert(ClosingWindow);
        }
    }
}
