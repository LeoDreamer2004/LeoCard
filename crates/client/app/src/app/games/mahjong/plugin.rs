use super::dice::MahjongDicePlugin;
use super::hover::{pick_spread_hands, sync_fan_calculator};
use super::input::handle_right_click_draw_discard;
use super::{
    MahjongClaimPresentationState, MahjongFanCalculator, MahjongFanGuideScroll,
    MahjongFanVoicePlayback, MahjongMajorFanAssets, MahjongPromptPlayback, MahjongShowcasePlayback,
    MahjongTurnLightMaterial, MahjongUiState, MahjongWinArtMaterial, MahjongWinInkMaterial,
    MahjongWindLabelMaterial, actions, advance_mahjong_claim_presentation, advance_mahjong_modal,
    animate_mahjong_claim_presentation, animate_mahjong_deal_tiles,
    animate_mahjong_fan_guide_tiles, animate_mahjong_final_summary,
    animate_mahjong_flower_presentations, animate_mahjong_major_showcases,
    animate_mahjong_response_indicators, animate_mahjong_settlement,
    animate_mahjong_showcase_tiles, animate_mahjong_turn_sector, animate_mahjong_win_effects,
    animate_mahjong_win_showcases, animate_mahjong_win_skins, animate_mahjong_win_tile_shakes,
    animate_mahjong_winning_hands, animate_own_discard, animate_remote_discard,
    apply_automatic_mahjong_action, assets, capture_remote_discard_source,
    play_mahjong_action_prompt, play_mahjong_fan_voices, play_mahjong_hand_selection_sounds,
    play_mahjong_showcase_sounds, play_mahjong_tile_sounds, sync_mahjong_claim_presentation,
    sync_mahjong_fan_guide, sync_mahjong_hand_tile_materials, sync_mahjong_hover_hints,
    sync_mahjong_ready_hand_peek,
};
use crate::app::presentation::mahjong::MahjongAssetsSet;
use crate::app::presentation::start_game_intro_finished;
use crate::app::runtime::{ClientUpdateSet, GameEventSource, GameEvents, GameProjectionPlugin};
use crate::app::shell::{
    ModalAnimationSet, UiActionSet, animate_cozy_modals, scroll_modal_content,
};
use bevy::picking::PickingSystems;
use bevy::prelude::*;
use bevy::ui::UiSystems;
use leocard_protocol::{GameEvent, GameKind, MahjongEvent};

pub(crate) struct MahjongPlugin;

impl Plugin for MahjongPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(GameProjectionPlugin::<GameEvents<MahjongEvent>>::default())
            .add_plugins(MahjongDicePlugin)
            .add_plugins(UiMaterialPlugin::<MahjongTurnLightMaterial>::default())
            .add_plugins(UiMaterialPlugin::<MahjongWindLabelMaterial>::default())
            .add_plugins(UiMaterialPlugin::<MahjongWinInkMaterial>::default())
            .add_plugins(UiMaterialPlugin::<MahjongWinArtMaterial>::default())
            .insert_resource(MahjongClaimPresentationState::default())
            .init_resource::<MahjongFanVoicePlayback>()
            .init_resource::<MahjongUiState>()
            .init_resource::<MahjongFanCalculator>()
            .init_resource::<MahjongPromptPlayback>()
            .init_resource::<MahjongMajorFanAssets>()
            .init_resource::<MahjongShowcasePlayback>()
            .add_systems(
                Update,
                advance_mahjong_modal.in_set(ModalAnimationSet::Progress),
            )
            .add_systems(Startup, assets::load_mahjong_assets.after(MahjongAssetsSet))
            .add_systems(PreUpdate, pick_spread_hands.in_set(PickingSystems::Backend))
            .add_systems(
                PostUpdate,
                capture_remote_discard_source
                    .after(UiSystems::Layout)
                    .before(UiSystems::PostLayout),
            )
            .add_systems(
                Update,
                actions::dispatch_mahjong_actions.in_set(UiActionSet),
            )
            .add_systems(
                Update,
                handle_right_click_draw_discard
                    .in_set(ClientUpdateSet::Input)
                    .before(UiActionSet)
                    .run_if(start_game_intro_finished),
            )
            .add_systems(
                Update,
                play_mahjong_hand_selection_sounds
                    .in_set(ClientUpdateSet::Input)
                    .before(UiActionSet)
                    .run_if(start_game_intro_finished),
            )
            .add_systems(
                Update,
                (
                    sync_mahjong_fan_guide,
                    scroll_modal_content::<MahjongFanGuideScroll>,
                )
                    .chain()
                    .before(animate_cozy_modals)
                    .in_set(ClientUpdateSet::Animate),
            )
            .add_systems(
                Update,
                animate_mahjong_fan_guide_tiles
                    .after(animate_cozy_modals)
                    .in_set(ClientUpdateSet::Animate),
            )
            .add_systems(
                Update,
                (
                    sync_mahjong_hand_tile_materials,
                    sync_mahjong_hover_hints,
                    sync_fan_calculator,
                    apply_automatic_mahjong_action
                        .after(actions::dispatch_mahjong_actions)
                        .run_if(start_game_intro_finished),
                )
                    .in_set(ClientUpdateSet::Sync),
            )
            .add_systems(
                Update,
                sync_mahjong_ready_hand_peek.in_set(ClientUpdateSet::Animate),
            )
            .add_systems(
                Update,
                (
                    play_mahjong_action_prompt,
                    play_mahjong_tile_sounds,
                    animate_mahjong_response_indicators,
                    animate_mahjong_deal_tiles,
                    animate_own_discard,
                    animate_remote_discard.before(animate_mahjong_win_tile_shakes),
                    animate_mahjong_turn_sector,
                    animate_mahjong_winning_hands,
                )
                    .chain()
                    .run_if(start_game_intro_finished)
                    .in_set(ClientUpdateSet::Animate),
            )
            .add_systems(
                Update,
                (
                    sync_mahjong_claim_presentation,
                    advance_mahjong_claim_presentation,
                )
                    .chain()
                    .run_if(start_game_intro_finished)
                    .in_set(ClientUpdateSet::Sync),
            )
            .add_systems(
                Update,
                (
                    play_mahjong_fan_voices,
                    animate_mahjong_settlement,
                    animate_mahjong_final_summary,
                    animate_mahjong_claim_presentation,
                    animate_mahjong_flower_presentations,
                    animate_mahjong_win_effects,
                    animate_mahjong_win_skins,
                    animate_mahjong_win_showcases,
                    animate_mahjong_major_showcases,
                    animate_mahjong_showcase_tiles,
                    animate_mahjong_win_tile_shakes,
                )
                    .chain()
                    .run_if(start_game_intro_finished)
                    .in_set(ClientUpdateSet::Animate),
            )
            .add_systems(
                Update,
                play_mahjong_showcase_sounds
                    .after(animate_mahjong_showcase_tiles)
                    .in_set(ClientUpdateSet::Animate),
            );
    }
}

impl GameEventSource for MahjongEvent {
    const KIND: GameKind = GameKind::Mahjong;
    fn select(event: &GameEvent) -> Option<&Self> {
        match event {
            GameEvent::Mahjong(event) => Some(event),
            _ => None,
        }
    }
}
