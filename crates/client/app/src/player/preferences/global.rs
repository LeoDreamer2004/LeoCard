#[cfg(not(target_arch = "wasm32"))]
use super::AiPreferences;
use super::ControlPreferences;
use leocard_protocol::PlayerGender;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Deserialize, Serialize)]
#[serde(default)]
pub struct GlobalPreferences {
    #[cfg(not(target_arch = "wasm32"))]
    pub ai: AiPreferences,
    pub controls: ControlPreferences,
    pub player_name: String,
    pub avatar_png: Option<Vec<u8>>,
    pub host_port: String,
    pub join_address: String,
    pub table_felt_path: Option<PathBuf>,
    pub table_brightness: f32,
    pub table_vignette: f32,
    pub mahjong_table_felt_path: Option<PathBuf>,
    pub mahjong_table_brightness: f32,
    pub audio_volume: f32,
    pub turn_notifications: bool,
    pub own_achievement_notifications: bool,
    pub other_achievement_notifications: bool,
    pub vsync: bool,
    pub power_saving: bool,
    pub gender: PlayerGender,
    pub mahjong_action_voices: bool,
    pub mahjong_fan_voices: bool,
    pub mahjong_tile_voices: bool,
    pub texas_action_voices: bool,
    pub qigui_action_voices: bool,
    pub doudizhu_action_voices: bool,
    pub guandan_action_voices: bool,
    pub heiwu_action_voices: bool,
}

impl Default for GlobalPreferences {
    fn default() -> Self {
        Self {
            #[cfg(not(target_arch = "wasm32"))]
            ai: AiPreferences::default(),
            controls: ControlPreferences::default(),
            player_name: String::new(),
            avatar_png: None,
            host_port: String::new(),
            join_address: String::new(),
            table_felt_path: None,
            table_brightness: 0.4,
            table_vignette: 0.8,
            mahjong_table_felt_path: None,
            mahjong_table_brightness: 0.4,
            audio_volume: 0.38,
            turn_notifications: true,
            own_achievement_notifications: true,
            other_achievement_notifications: true,
            vsync: true,
            power_saving: false,
            gender: PlayerGender::Male,
            mahjong_action_voices: true,
            mahjong_fan_voices: true,
            mahjong_tile_voices: true,
            texas_action_voices: true,
            qigui_action_voices: true,
            doudizhu_action_voices: true,
            guandan_action_voices: true,
            heiwu_action_voices: true,
        }
    }
}
