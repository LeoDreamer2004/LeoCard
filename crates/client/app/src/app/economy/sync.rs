use crate::app::achievements::LocalAchievementTrigger;
use crate::app::runtime::ClientResource;
use crate::app::shell::UiState;
use bevy::prelude::*;
use leocard_achievements::{AchievementTrigger, PersonalEvent};
use leocard_client::{LocalPlayerProfile, PlayerEconomy};
use leocard_protocol::ClientCommand;

/// 钱包提供余额和已选外观，公开档案用于展示。
pub(super) fn sync_economy(
    economy: Res<PlayerEconomy>,
    mut profile: ResMut<LocalPlayerProfile>,
    mut ui: ResMut<UiState>,
    mut observed: Local<Option<u32>>,
    mut achievements: MessageWriter<LocalAchievementTrigger>,
) {
    let coins = economy.coins();
    if *observed != Some(coins) {
        *observed = Some(coins);
        achievements.write(LocalAchievementTrigger(AchievementTrigger::Personal(
            PersonalEvent::CoinBalance { coins },
        )));
    }
    let current = economy.public_economy();
    if profile.public_profile.economy != current {
        profile.public_profile.economy = current;
        ui.dirty = true;
    }
}

pub(super) fn publish_economy(
    economy: Res<PlayerEconomy>,
    mut client: Option<ResMut<ClientResource>>,
    time: Res<Time>,
    mut since_send: Local<f32>,
) {
    *since_send += time.delta_secs();
    let Some(client) = client.as_deref_mut() else {
        return;
    };
    let Some(profiles) = client.0.model().local_public_profile() else {
        return;
    };
    let current = economy.public_economy();
    if profiles.economy != current
        && *since_send >= 0.5
        && client.0.send(ClientCommand::PublishEconomy(current))
    {
        *since_send = 0.0;
    }
}
