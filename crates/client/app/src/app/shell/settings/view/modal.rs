//! 全局设置窗口与页签组合。

use super::super::{SelectedSettingsTab, SettingsMotion, SettingsTabButton};
use super::about::AboutSettings;
#[cfg(not(target_arch = "wasm32"))]
use super::ai::AiSettings;
use super::appearance::TableAppearanceSettings;
use super::controls::render_control_settings;
#[cfg(not(feature = "web"))]
use super::network::render_network_settings;
use super::notifications::render_notification_settings;
use super::room::render_room_settings;
use super::sound::render_sound_settings;
use crate::app::presentation::{
    PAGE_FRAME_TITLE, TEXT, add_text, add_title, card_background_image, page_frame_skin,
};
#[cfg(not(target_arch = "wasm32"))]
use crate::app::runtime::AiModels;
use crate::app::runtime::{AppearancePreferences, UiAssets};
#[cfg(not(feature = "web"))]
use crate::app::shell::UpdateManager;
use crate::app::shell::{
    CozyModalKind, CozyModalPanel, NavigationUiAction, SettingsTab, SettingsUiAction,
    SettingsUiState, ShellOverlayLayer, UiAction, add_centered_modal, add_configuration_scroll,
    add_cozy_close_button, cozy_panel_transform,
};
use bevy::prelude::*;
use bevy::ui_widgets::Button;
use leocard_client::ClientModel;
use leocard_ui::{PageFrame, UiComposer, decorate_panel, sliced_image, spawn_node};

pub(crate) struct SettingsModal<'a> {
    #[cfg(not(target_arch = "wasm32"))]
    ai: &'a AiModels,
    form: &'a AppearancePreferences,
    #[cfg(not(feature = "web"))]
    updater: &'a UpdateManager,
    assets: &'a UiAssets,
    client: Option<&'a ClientModel>,
}

impl<'a> SettingsModal<'a> {
    pub(crate) fn new(
        #[cfg(not(target_arch = "wasm32"))] ai: &'a AiModels,
        form: &'a AppearancePreferences,
        #[cfg(not(feature = "web"))] updater: &'a UpdateManager,
        assets: &'a UiAssets,
        client: Option<&'a ClientModel>,
    ) -> Self {
        Self {
            #[cfg(not(target_arch = "wasm32"))]
            ai,
            form,
            #[cfg(not(feature = "web"))]
            updater,
            assets,
            client,
        }
    }

    pub(crate) fn render(
        &self,
        commands: &mut UiComposer,
        root: Entity,
        motion: &SettingsMotion,
        settings: &SettingsUiState,
    ) {
        let selected_tab = settings.tab;
        let selected_tab = if selected_tab == SettingsTab::Room
            && self.client.and_then(ClientModel::room_moderation).is_none()
        {
            SettingsTab::Appearance
        } else {
            selected_tab
        };
        let form = self.form;
        #[cfg(not(feature = "web"))]
        let updater = self.updater;
        let assets = self.assets;
        let progress = motion.progress;
        let close = UiAction::Navigation(NavigationUiAction::ToggleSettings);
        let overlay = add_centered_modal(
            commands,
            root,
            ShellOverlayLayer::Dialog,
            CozyModalKind::Settings,
            progress,
            motion.target_open.then(|| close.clone()),
        );
        let mut frame = PageFrame::new(page_frame_skin(assets));
        frame.node.width = px(680);
        frame.node.height = px(520);
        frame.node.max_width = percent(92);
        frame.node.max_height = percent(92);
        frame.heading.height = px(48);
        let frame = frame.mount(commands, overlay);
        commands.entity(frame.panel).insert((
            CozyModalPanel(CozyModalKind::Settings),
            cozy_panel_transform(progress),
        ));
        let heading = frame.heading;
        add_title(
            commands,
            heading,
            "游戏设置",
            28.0,
            PAGE_FRAME_TITLE,
            assets,
        );
        add_cozy_close_button(commands, heading, close, assets);
        let tabbed = spawn_node(
            commands,
            frame.content,
            Node {
                width: percent(100),
                min_height: px(0),
                flex_grow: 1.0,
                flex_basis: px(0),
                flex_direction: FlexDirection::Row,
                column_gap: px(14),
                ..default()
            },
            None,
        );
        let tabs = spawn_node(
            commands,
            tabbed,
            Node {
                width: px(100),
                min_width: px(100),
                min_height: px(0),
                overflow: Overflow::scroll_y(),
                padding: UiRect::top(px(18)),
                flex_direction: FlexDirection::Column,
                row_gap: px(6),
                ..default()
            },
            None,
        );
        for (tab, label) in [
            (SettingsTab::Appearance, "外观"),
            (SettingsTab::Sound, "声音"),
            (SettingsTab::Notifications, "通知"),
            (SettingsTab::Controls, "控制"),
            #[cfg(not(target_arch = "wasm32"))]
            (SettingsTab::Ai, "AI"),
            #[cfg(not(feature = "web"))]
            (SettingsTab::Network, "网络"),
            (SettingsTab::Room, "房间"),
            (SettingsTab::About, "关于"),
        ] {
            if tab == SettingsTab::Room
                && self.client.and_then(ClientModel::room_moderation).is_none()
            {
                continue;
            }
            add_settings_tab(commands, tabs, tab, label, selected_tab, assets);
        }
        let content = spawn_node(
            commands,
            tabbed,
            Node {
                min_width: px(0),
                min_height: px(0),
                flex_basis: px(0),
                flex_grow: 1.0,
                padding: UiRect::all(px(28)),
                flex_direction: FlexDirection::Column,
                row_gap: px(12),
                ..default()
            },
            None,
        );
        decorate_panel(
            commands,
            content,
            sliced_image(assets.home.settings_page.clone(), 20.0, 1.0)
                .with_color(Color::srgb(0.55, 0.54, 0.63)),
        );
        // About owns a full-height column so its update controls remain at the bottom.
        // Configuration lists scroll only when necessary and do not draw a scrollbar.
        let content = if selected_tab == SettingsTab::About {
            content
        } else {
            add_configuration_scroll(
                commands,
                content,
                format!("settings:{selected_tab:?}"),
                12.0,
            )
        };
        match selected_tab {
            SettingsTab::Appearance => {
                TableAppearanceSettings::new(form, assets).render(commands, content);
            }
            SettingsTab::Sound => {
                render_sound_settings(commands, content, form, assets);
            }
            SettingsTab::Notifications => {
                render_notification_settings(commands, content, form, assets);
            }
            SettingsTab::Controls => {
                render_control_settings(commands, content, form, assets);
            }
            #[cfg(not(target_arch = "wasm32"))]
            SettingsTab::Ai => AiSettings::new(form, self.ai, settings.ai_device_menu_open, assets)
                .render(commands, overlay, content),
            #[cfg(not(feature = "web"))]
            SettingsTab::Network => render_network_settings(commands, content, form, assets),
            SettingsTab::Room => render_room_settings(commands, content, self.client, assets),
            SettingsTab::About => {
                AboutSettings::new(
                    #[cfg(not(feature = "web"))]
                    updater,
                    assets,
                )
                .render(commands, content);
            }
        }
    }
}

fn add_settings_tab(
    commands: &mut UiComposer,
    parent: Entity,
    tab: SettingsTab,
    label: &str,
    selected_tab: SettingsTab,
    assets: &UiAssets,
) {
    let selected = tab == selected_tab;
    let tab_image = card_background_image(
        if selected {
            assets.home.game_card_hover.clone()
        } else {
            assets.home.game_card.clone()
        },
        1.0,
    );
    let button = commands.child(
        parent,
        (
            Button,
            UiAction::Settings(SettingsUiAction::SelectTab(tab)),
            Node {
                width: percent(100),
                height: px(48),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            tab_image,
        ),
    );
    if selected {
        commands.entity(button).insert(SelectedSettingsTab);
    }
    let text = add_text(
        commands,
        button,
        label,
        17.0,
        if selected {
            Color::srgb(0.85, 0.82, 1.0)
        } else {
            TEXT
        },
        assets,
    );
    commands
        .entity(button)
        .insert(SettingsTabButton { label: text });
}
