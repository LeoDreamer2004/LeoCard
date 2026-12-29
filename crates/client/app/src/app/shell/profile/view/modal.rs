//! 玩家档案弹窗、游戏标签和互动统计视图。

use super::super::super::{
    CozyModalKind, CozyModalPanel, NavigationUiAction, ShellOverlayLayer, UiAction,
    add_centered_modal, add_cozy_close_button, cozy_panel_transform,
};
use super::super::{ProfileGameTab, ProfileMotion, ProfileUiState};
use super::archive::ProfileArchive;
use super::identity::ProfileIdentity;
use crate::app::presentation::{PAGE_FRAME_TITLE, add_title, page_frame_skin};
use crate::app::runtime::{AvatarImages, ClientResource, ConnectionDraft, UiAssets};
use bevy::prelude::*;
use leocard_client::LocalPlayerProfile;
use leocard_protocol::{PlayerStats, PublicProfile};
use leocard_ui::{PageFrame, UiComposer, spawn_node};

pub(crate) struct ProfileModal<'a> {
    player_name: &'a str,
    stats: Option<&'a PlayerStats>,
    avatar: Option<&'a Handle<Image>>,
    reference_points: i32,
    completed_games: u32,
    public_profile: PublicProfile,
    selected_game: ProfileGameTab,
    assets: &'a UiAssets,
}

impl<'a> ProfileModal<'a> {
    pub(crate) fn for_selection(
        selection: &'a ProfileUiState,
        client: Option<&'a ClientResource>,
        connection: &'a ConnectionDraft,
        avatars: &'a AvatarImages,
        profile: &'a LocalPlayerProfile,
        assets: &'a UiAssets,
    ) -> Self {
        let model = client.map(|client| client.0.model());
        if let Some(player) = &selection.player
            && model.and_then(|m| m.you()) != Some(player.id)
        {
            return Self {
                player_name: &player.name,
                avatar: model
                    .and_then(|m| m.player_avatar(player.id))
                    .and_then(|id| avatars.remote.get(&id))
                    .or(player.avatar.as_ref()),
                reference_points: player.reference_points,
                completed_games: player.completed_games,
                public_profile: model
                    .and_then(|m| m.player_public_profile(player.id))
                    .copied()
                    .unwrap_or(player.public_profile),
                stats: model.and_then(|m| m.player_stats(player.id)),
                selected_game: selection.game_tab,
                assets,
            };
        }
        Self {
            player_name: &connection.player_name,
            avatar: avatars.local.as_ref(),
            reference_points: profile.reference_points(),
            completed_games: profile.completed_games(),
            public_profile: PublicProfile {
                gender: connection.gender,
                ..profile.public_profile
            },
            stats: Some(&profile.stats),
            selected_game: selection.game_tab,
            assets,
        }
    }

    pub(crate) fn render(self, commands: &mut UiComposer, root: Entity, motion: &ProfileMotion) {
        let Self {
            player_name,
            stats,
            avatar,
            reference_points,
            completed_games,
            public_profile,
            selected_game,
            assets,
        } = self;
        let progress = motion.progress;
        let close = UiAction::Navigation(NavigationUiAction::ToggleProfile);
        let overlay = add_centered_modal(
            commands,
            root,
            ShellOverlayLayer::Dialog,
            CozyModalKind::Profile,
            progress,
            motion.target_open.then(|| close.clone()),
        );

        let mut frame = PageFrame::new(page_frame_skin(assets));
        frame.node.width = px(820);
        frame.node.max_width = percent(90);
        frame.node.max_height = percent(92);
        frame.heading.height = px(48);
        frame.content.row_gap = px(10);
        let frame = frame.mount(commands, overlay);
        commands.entity(frame.panel).insert((
            CozyModalPanel(CozyModalKind::Profile),
            cozy_panel_transform(progress),
        ));
        let heading = frame.heading;
        add_title(
            commands,
            heading,
            "个人资料",
            28.0,
            PAGE_FRAME_TITLE,
            assets,
        );
        add_cozy_close_button(commands, heading, close, assets);
        let content = frame.content;
        ProfileIdentity::new(
            player_name,
            stats.and_then(|s| s.interactions),
            avatar,
            reference_points,
            completed_games,
            public_profile,
            assets,
        )
        .render(commands, content);
        spawn_node(
            commands,
            content,
            Node {
                width: percent(100),
                height: px(1),
                ..default()
            },
            Some(Color::srgba(0.70, 0.68, 0.78, 0.36)),
        );
        let empty = default();
        ProfileArchive::new(
            stats.map(|s| &s.games).unwrap_or(&empty),
            selected_game,
            assets,
        )
        .render(commands, content);
    }
}
