//! 顶层 UI 状态，仅组合各功能域自行维护的局部状态。

use super::connection::{HomeUiState, JoinRoomUiState};
use super::{AchievementsUiState, ProfileUiState, SettingsUiState, ShopUiState, SocialUiState};
use bevy::prelude::*;
use leocard_protocol::RequestId;

#[derive(Resource, Default)]
pub(crate) struct UiState {
    pub home: HomeUiState,
    pub achievements: AchievementsUiState,
    pub rooms: JoinRoomUiState,
    pub shop: ShopUiState,
    pub profile: ProfileUiState,
    pub settings: SettingsUiState,
    pub social: SocialUiState,
    pub leaving_room: bool,
    pub quit_request: Option<RequestId>,
    pub dirty: bool,
}
