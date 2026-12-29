//! 网络快照轮询与客户端状态同步。

use super::{GameStateMessage, HostRulePreferences, PageErrorState, save_host_rule_preferences};
use crate::app::shell::NetworkUiContext;
use bevy::prelude::*;
use leocard_client::{ClientModel, GameClient, LocalPlayerProfile};
use leocard_game_common::PlayerId;
use leocard_protocol::{GameEventContext, ServerEvent};

/// Accepted transient server events; independent readers may consume them.
#[derive(Message)]
pub(crate) struct ServerNotification {
    pub player: Option<PlayerId>,
    pub event: ServerEvent,
    pub game_context: Option<GameEventContext>,
}

#[derive(Resource)]
pub(crate) struct ClientResource(pub GameClient);

pub(super) fn poll_network(
    mut client: Option<ResMut<ClientResource>>,
    mut host_rules: ResMut<HostRulePreferences>,
    mut page_error: ResMut<PageErrorState>,
    mut profile: ResMut<LocalPlayerProfile>,
    mut ui: NetworkUiContext,
    mut notifications: MessageWriter<ServerNotification>,
    mut updates: MessageWriter<GameStateMessage>,
) {
    let Some(client) = client.as_deref_mut() else {
        return;
    };
    let before = ui.before_poll(&client.0);
    let mut escape_applied = false;
    let mut exit_reply = None;
    let mut stats_changed = false;
    let visible = client.0.poll_with_events(|player, message| {
        if !message.stats.is_empty() {
            stats_changed = true;
            ui.refresh_open_profile();
        }
        let event = &message.event;
        if matches!(event, ServerEvent::LeftRoom | ServerEvent::RoomClosed) {
            exit_reply = message.in_reply_to;
        }
        if let ServerEvent::EscapeSettlement(receipt) = event {
            escape_applied |= profile.apply_escape_settlement(receipt);
        }
        if matches!(
            event,
            ServerEvent::GameSnapshot(_)
                | ServerEvent::GameEvent(_)
                | ServerEvent::LobbySnapshot(_)
                | ServerEvent::LeftRoom
                | ServerEvent::KickedFromRoom
                | ServerEvent::RoomClosed
        ) {
            updates.write(GameStateMessage(event.clone()));
        }
        if !matches!(
            event,
            ServerEvent::GameSnapshot(_)
                | ServerEvent::LobbySnapshot(_)
                | ServerEvent::RulesSnapshot(_)
                | ServerEvent::RoomModerationSnapshot(_)
                | ServerEvent::EconomyChanged { .. }
                | ServerEvent::AvatarData { .. }
                | ServerEvent::Heartbeat
        ) {
            notifications.write(ServerNotification {
                player,
                event: event.clone(),
                game_context: message.game_context,
            });
        }
    });
    if !visible && !stats_changed {
        return;
    }
    sync_local_profile(
        client.0.model(),
        &mut profile,
        &mut page_error,
        escape_applied,
    );
    if !visible {
        return;
    }
    sync_host_rule_preferences(client.0.model(), &mut host_rules, &mut page_error);
    ui.after_poll(&client.0, before, &mut page_error, exit_reply);
}

fn sync_local_profile(
    model: &ClientModel,
    profile: &mut LocalPlayerProfile,
    page_error: &mut PageErrorState,
    mut changed: bool,
) {
    changed |= model
        .last_finished_match()
        .is_some_and(|(match_id, changes)| profile.apply_finished_match(match_id, changes));
    if let Some(stats) = model.local_stats() {
        changed |= profile.sync_stats(stats);
    }
    if changed && let Err(error) = profile.save() {
        page_error.error = Some(error);
    }
}

fn sync_host_rule_preferences(
    model: &ClientModel,
    host_rules: &mut HostRulePreferences,
    page_error: &mut PageErrorState,
) {
    let accepted_rules = model
        .lobby()
        .zip(model.you())
        .filter(|(lobby, you)| lobby.host == Some(*you))
        .map(|(lobby, _)| &lobby.rules);
    if let Some(rules) = accepted_rules
        && host_rules.accept_game_rules(rules)
        && let Err(error) = save_host_rule_preferences(host_rules)
    {
        page_error.error = Some(error);
    }
}
