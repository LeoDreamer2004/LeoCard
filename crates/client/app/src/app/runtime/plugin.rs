use super::display::DisplayPlugin;
use super::{
    AvatarImages, AvatarPicker, PageErrorState, PreferenceResources, TableAppearance,
    TableFeltPicker, asset_file_path, configure_runtime_asset_source, load_ui_assets, poll_network,
    set_app_window_icon, setup_camera,
};
use crate::app::presentation::{DESIGN_HEIGHT, DESIGN_WIDTH, TABLE_BG};
use bevy::asset::{AssetMetaCheck, AssetPlugin};
use bevy::audio::{GlobalVolume, Volume};
use bevy::log::{DEFAULT_FILTER, LogPlugin};
use bevy::prelude::*;
use bevy::window::WindowResizeConstraints;
use leocard_client::{LocalPlayerProfile, PlayerEconomy, PlayerIdentity, PlayerRatingProfile};
use leocard_protocol::PlayerGameProfiles;
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, SystemSet)]
pub(crate) enum ClientUpdateSet {
    Input,
    Network,
    Project,
    Sync,
    Compose,
    Animate,
}

pub(super) struct RuntimePlugin;

impl Plugin for RuntimePlugin {
    fn build(&self, app: &mut App) {
        #[cfg(feature = "web")]
        app.add_plugins(super::web::WebRuntimePlugin);
        #[cfg(feature = "android")]
        app.add_systems(
            Update,
            super::android::sync_audio_focus.in_set(ClientUpdateSet::Sync),
        );
        #[cfg(feature = "android")]
        app.add_systems(PreUpdate, super::native_text::edit_native_text);
        let preferences = PreferenceResources::load();
        let mut page_error = PageErrorState::default();
        let mut profile = LocalPlayerProfile::load_or_create().unwrap_or_else(|error| {
            page_error.error = Some(error);
            LocalPlayerProfile {
                identity: PlayerIdentity::generate()
                    .expect("the operating system provides entropy"),
                rating: PlayerRatingProfile {
                    reference_points: 0,
                    completed_games: 0,
                    applied_matches: HashSet::new(),
                    last_change: None,
                },
                game_profiles: PlayerGameProfiles::default(),
            }
        });
        let audio_volume = preferences.appearance.audio_volume;
        let present_mode = preferences.appearance.present_mode();
        let profile_id = profile.identity.profile_id();
        let economy = PlayerEconomy::load(profile_id, &preferences.connection.player_name)
            .unwrap_or_else(|error| {
                page_error.error = Some(error.clone());
                PlayerEconomy::unavailable(profile_id, error)
            });
        profile.game_profiles.coins = economy.coins();
        profile.game_profiles.avatar_frame = economy.equipped_frame();

        let plugins = DefaultPlugins;
        #[cfg(feature = "android")]
        let plugins = plugins.set(super::android::render_plugin());

        configure_runtime_asset_source(app);
        app.add_message::<super::ServerNotification>()
            .add_message::<super::GameStateMessage>()
            .add_message::<super::GameNotice>()
            .insert_resource(ClearColor(TABLE_BG))
            .insert_resource(preferences.connection)
            .insert_resource(preferences.appearance)
            .insert_resource(preferences.host_rules)
            .insert_resource(page_error)
            .insert_resource(GlobalVolume::new(Volume::Linear(audio_volume)))
            .insert_resource(profile)
            .insert_resource(economy)
            .insert_resource(AvatarImages::default())
            .insert_resource(AvatarPicker::default())
            .insert_resource(TableFeltPicker::default())
            .insert_resource(TableAppearance::default())
            .add_plugins(
                plugins
                    .set(LogPlugin {
                        filter: format!("{DEFAULT_FILTER}icu_provider::error=error"),
                        ..default()
                    })
                    .set(AssetPlugin {
                        file_path: asset_file_path(),
                        meta_check: if cfg!(feature = "web") {
                            AssetMetaCheck::Never
                        } else {
                            default()
                        },
                        ..default()
                    })
                    .set(WindowPlugin {
                        close_when_requested: !cfg!(feature = "desktop"),
                        primary_window: Some(Window {
                            title: "LeoCard".to_owned(),
                            present_mode,
                            resolution: (DESIGN_WIDTH as u32, DESIGN_HEIGHT as u32).into(),
                            resize_constraints: WindowResizeConstraints {
                                min_width: if cfg!(feature = "web") { 1.0 } else { 640.0 },
                                min_height: if cfg!(feature = "web") { 1.0 } else { 400.0 },
                                ..default()
                            },
                            resizable: true,
                            canvas: cfg!(feature = "web").then(|| "#leocard".to_owned()),
                            fit_canvas_to_parent: cfg!(feature = "web"),
                            ..default()
                        }),
                        ..default()
                    }),
            )
            .configure_sets(
                Update,
                (
                    ClientUpdateSet::Input,
                    ClientUpdateSet::Network,
                    ClientUpdateSet::Project,
                    ClientUpdateSet::Sync,
                    ClientUpdateSet::Compose,
                    ClientUpdateSet::Animate,
                )
                    .chain(),
            )
            .add_plugins(DisplayPlugin)
            .add_systems(Startup, (setup_camera, load_ui_assets))
            .add_systems(Update, set_app_window_icon)
            .add_systems(Update, poll_network.in_set(ClientUpdateSet::Network));

        #[cfg(feature = "desktop")]
        app.add_plugins(super::cursor::CursorPlugin);
        app.add_plugins(super::notifications::TurnNotificationPlugin);
    }
}
