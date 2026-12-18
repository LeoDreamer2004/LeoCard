//! 设置页共用的表单行、分隔线和问号提示。
use crate::app::presentation::rule_help_style;
use crate::app::runtime::UiAssets;
use crate::app::shell::ShellOverlayLayer;
use bevy::prelude::*;
use leocard_ui::{UiComposer, add_help_tooltip, spawn_node};

pub(super) fn add_settings_help(
    commands: &mut UiComposer,
    parent: Entity,
    text: &str,
    assets: &UiAssets,
) {
    let tooltip = add_help_tooltip(commands, parent, text, rule_help_style(assets));
    commands
        .entity(tooltip)
        .insert(GlobalZIndex(ShellOverlayLayer::Dialog.z_index().0 + 1));
}

pub(super) fn add_settings_separator(commands: &mut UiComposer, parent: Entity) {
    spawn_node(
        commands,
        parent,
        Node {
            width: percent(100),
            height: px(1),
            flex_shrink: 0.0,
            margin: UiRect::vertical(px(8)),
            ..default()
        },
        Some(Color::srgba(0.70, 0.68, 0.78, 0.36)),
    );
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn settings_row(commands: &mut UiComposer, parent: Entity) -> Entity {
    spawn_node(
        commands,
        parent,
        Node {
            width: percent(100),
            min_height: px(40),
            flex_shrink: 0.0,
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            column_gap: px(12),
            row_gap: px(6),
            ..default()
        },
        None,
    )
}
