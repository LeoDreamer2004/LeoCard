//! 设置页的外观滑块、下拉菜单与代理端口输入。

#[cfg(not(target_arch = "wasm32"))]
use super::SettingsTab;
use crate::app::presentation::{
    MAX_TABLE_BRIGHTNESS, MIN_TABLE_BRIGHTNESS, TableAppearanceIndicator, TableAppearanceLabel,
    TableAppearanceSetting, TableAppearanceSlider, TableBackground, TableBackgroundMaterial,
};
use crate::app::runtime::{
    AppearancePreferences, normalize_table_brightness, save_appearance_preferences,
};
#[cfg(not(target_arch = "wasm32"))]
use crate::app::shell::UiState;
use bevy::audio::Volume;
use bevy::log::warn;
use bevy::picking::hover::PickingInteraction;
use bevy::prelude::*;
#[cfg(not(target_arch = "wasm32"))]
use bevy::text::EditableText;
use bevy::ui::RelativeCursorPosition;

pub(crate) fn table_brightness_fraction(brightness: f32) -> f32 {
    ((normalize_table_brightness(brightness) - MIN_TABLE_BRIGHTNESS)
        / (MAX_TABLE_BRIGHTNESS - MIN_TABLE_BRIGHTNESS))
        .clamp(0.0, 1.0)
}

pub(crate) fn slider_fraction_from_relative_x(relative_x: f32) -> f32 {
    (relative_x + 0.5).clamp(0.0, 1.0)
}

pub(crate) fn table_appearance_fraction(
    setting: TableAppearanceSetting,
    form: &AppearancePreferences,
) -> f32 {
    match setting {
        TableAppearanceSetting::Brightness(kind) => {
            table_brightness_fraction(form.brightness(kind))
        }
        TableAppearanceSetting::Volume => form.audio_volume,
    }
}

pub(crate) fn table_appearance_label(
    setting: TableAppearanceSetting,
    form: &AppearancePreferences,
) -> String {
    match setting {
        TableAppearanceSetting::Brightness(kind) => {
            format!("亮度  {:.0}%", form.brightness(kind) * 100.0)
        }
        TableAppearanceSetting::Volume => {
            format!("游戏音量  {:.0}%", form.audio_volume * 100.0)
        }
    }
}

fn set_table_appearance_from_fraction(
    setting: TableAppearanceSetting,
    fraction: f32,
    form: &mut AppearancePreferences,
) {
    match setting {
        TableAppearanceSetting::Brightness(kind) => {
            form.set_brightness(
                kind,
                MIN_TABLE_BRIGHTNESS + fraction * (MAX_TABLE_BRIGHTNESS - MIN_TABLE_BRIGHTNESS),
            );
        }
        TableAppearanceSetting::Volume => form.audio_volume = fraction,
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "Bevy injects independent pointer state and appearance resources"
)]
pub(crate) fn handle_table_appearance_sliders(
    mouse: Res<ButtonInput<MouseButton>>,
    sliders: Query<(
        &PickingInteraction,
        &RelativeCursorPosition,
        &TableAppearanceSlider,
    )>,
    mut indicators: Query<(&TableAppearanceIndicator, &mut Node)>,
    mut labels: Query<(&TableAppearanceLabel, &mut Text)>,
    backgrounds: Query<&MaterialNode<TableBackgroundMaterial>, With<TableBackground>>,
    mut materials: ResMut<Assets<TableBackgroundMaterial>>,
    mut global_volume: ResMut<GlobalVolume>,
    mut form: ResMut<AppearancePreferences>,
    mut dragging: Local<Option<TableAppearanceSetting>>,
) {
    if mouse.just_pressed(MouseButton::Left) {
        *dragging = sliders.iter().find_map(|(interaction, _, slider)| {
            (*interaction == PickingInteraction::Pressed).then_some(slider.0)
        });
    }

    if let Some(setting) = *dragging
        && mouse.pressed(MouseButton::Left)
        && let Some(position) = sliders
            .iter()
            .find(|(_, _, slider)| slider.0 == setting)
            .and_then(|(_, cursor, _)| cursor.normalized.map(|position| position.x))
    {
        let fraction = slider_fraction_from_relative_x(position);
        let before = table_appearance_fraction(setting, &form);
        if (before - fraction).abs() > 0.001 {
            set_table_appearance_from_fraction(setting, fraction, &mut form);
            for (indicator, mut node) in &mut indicators {
                if indicator.0 != setting {
                    continue;
                }
                node.left = percent(fraction * 100.0);
            }
            for (label, mut text) in &mut labels {
                if label.0 == setting {
                    text.0 = table_appearance_label(setting, &form);
                }
            }
            for background in &backgrounds {
                if let Some(mut material) = materials.get_mut(background) {
                    material.params.x = if material.params.y == 0.0 {
                        form.table_brightness
                    } else {
                        form.mahjong_table_brightness
                    };
                }
            }
            global_volume.volume = Volume::Linear(form.audio_volume);
        }
    }

    if dragging.is_some() && mouse.just_released(MouseButton::Left) {
        *dragging = None;
        if let Err(error) = save_appearance_preferences(&form) {
            warn!("{error}");
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[derive(Component)]
pub(super) struct DownloadProxyPortInput;

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn sync_settings_inputs(
    inputs: Query<&EditableText, With<DownloadProxyPortInput>>,
    mut preferences: ResMut<AppearancePreferences>,
    mut ui: ResMut<UiState>,
) {
    if ui.settings.ai_device_menu_open && (!ui.settings.open || ui.settings.tab != SettingsTab::Ai)
    {
        ui.settings.ai_device_menu_open = false;
    }
    let Ok(input) = inputs.single() else {
        return;
    };
    if input.value() != preferences.download_proxy_port.as_str() {
        preferences.download_proxy_port = input.value().to_string();
        if let Err(error) = save_appearance_preferences(&preferences) {
            warn!("{error}");
        }
    }
}
