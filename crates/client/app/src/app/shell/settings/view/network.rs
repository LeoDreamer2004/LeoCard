use super::section::{add_settings_help, settings_row};
use crate::app::presentation::{TEXT, add_text, add_title};
use crate::app::runtime::{AppearancePreferences, UiAssets};
use crate::app::shell::settings::input::DownloadProxyPortInput;
use bevy::prelude::*;
use leocard_ui::{TextInput, UiComposer, spawn_node};

pub(super) fn render_network_settings(
    commands: &mut UiComposer,
    parent: Entity,
    form: &AppearancePreferences,
    assets: &UiAssets,
) {
    add_title(commands, parent, "下载代理", 20.0, TEXT, assets);
    let row = settings_row(commands, parent);
    let label = spawn_node(
        commands,
        row,
        Node {
            align_items: AlignItems::Center,
            column_gap: px(6),
            ..default()
        },
        None,
    );
    add_text(commands, label, "本地代理端口", 16.0, TEXT, assets);
    add_settings_help(
        commands,
        label,
        "模型下载和自动更新共用此代理。填写本机 HTTP 或混合代理端口（1 到 65535），留空使用环境代理。",
        assets,
    );
    let mut input = TextInput::new(
        "settings.network.download-proxy-port",
        &form.download_proxy_port,
    );
    input.placeholder = "留空使用环境代理";
    input.max_characters = 5;
    input.filter = |character| character.is_ascii_digit();
    let editor = input.spawn(
        commands,
        row,
        Node {
            width: px(190),
            height: px(40),
            padding: UiRect::axes(px(13), px(8)),
            ..default()
        },
        assets.text_input_style(),
    );
    commands.entity(editor).insert(DownloadProxyPortInput);
}
