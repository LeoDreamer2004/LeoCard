//! Bevy 场景基础节点与静态资源的统一加载。

use super::quick_voices::QuickVoiceAssets;
use super::{
    AchievementAssets, AvatarFrameAssets, CHAT_EMOJI_ASSET_PATHS, CasinoButtonAssets,
    ColorCardButtonAssets, CommonAudioAssets, ControlAssets, HomeAssets, PaperCardButtonAssets,
    PlayingCardAssets, PokerChipAssets, PropAssets, ShopAssets, SocialAssets, TITLE_FONT_ASSET,
    TableAssets, TabletopAssets, UI_FONT_ASSET, UiAssets, interaction_cooldown_mask_image,
};
use crate::app::presentation::mahjong::MahjongWinSkinAssets;
use crate::app::shell::{INTERACTION_COOLDOWN_MASK_FRAMES, PlayerInteractionLayer};
use bevy::image::{ImageLoaderSettings, ImageSampler};
use bevy::picking::Pickable;
use bevy::prelude::*;
use leocard_protocol::PlayerInteractionKind;
use std::collections::HashMap;

pub(crate) fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
    commands.spawn((
        PlayerInteractionLayer,
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            right: px(0),
            top: px(0),
            bottom: px(0),
            ..default()
        },
        GlobalZIndex(1450),
        Pickable::IGNORE,
    ));
}

pub(crate) fn load_ui_assets(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
) {
    // Native advancement tabs have light RGB in transparent texels; filtering bleeds it outside.
    let load_shop_tab = |name| {
        asset_server
            .load_builder()
            .with_settings(|settings: &mut ImageLoaderSettings| {
                settings.sampler = ImageSampler::nearest();
            })
            .load(format!("ui/shop/tab-{name}.png"))
    };
    let mut interaction_images = HashMap::new();
    let mut interaction_sounds = HashMap::new();
    for (kind, name) in [
        (PlayerInteractionKind::Flower, "flower"),
        (PlayerInteractionKind::Egg, "egg"),
        (PlayerInteractionKind::Wine, "wine"),
        (PlayerInteractionKind::Shoe, "shoe"),
    ] {
        for state in 1u8..=2 {
            interaction_images.insert(
                (kind, state == 2),
                asset_server.load(format!("vendor/noname/interactions/{name}{state}.png")),
            );
            interaction_sounds.insert(
                (kind, state - 1),
                asset_server.load(format!(
                    "vendor/noname/interactions/throw_{name}{state}.mp3"
                )),
            );
        }
    }
    let interaction_cooldown_masks = (0..=INTERACTION_COOLDOWN_MASK_FRAMES)
        .map(|frame| {
            let fraction = frame as f32 / INTERACTION_COOLDOWN_MASK_FRAMES as f32;
            images.add(interaction_cooldown_mask_image(72, 62, fraction))
        })
        .collect();
    let deal_sounds = (1..=8)
        .map(|index| {
            asset_server.load(format!(
                "vendor/kenney/casino-audio/Audio/card-slide-{index}.ogg"
            ))
        })
        .collect();
    let place_sounds = (1..=4)
        .map(|index| {
            asset_server.load(format!(
                "vendor/kenney/casino-audio/Audio/card-place-{index}.ogg"
            ))
        })
        .collect();
    let shove_sounds = vec![asset_server.load("vendor/noname/audio/effect/flappybird_start.ogg")];
    let button_click_sounds = ["click-a.ogg", "click-b.ogg"]
        .map(|name| asset_server.load(format!("vendor/kenney/ui/Sounds/{name}")))
        .to_vec();
    commands.insert_resource(UiAssets {
        font: asset_server.load(UI_FONT_ASSET),
        title_font: asset_server.load(TITLE_FONT_ASSET),
        avatar_frames: AvatarFrameAssets::load(&asset_server),
        playing_cards: PlayingCardAssets::load(&asset_server),
        poker_chips: PokerChipAssets::load(&asset_server),
        controls: ControlAssets {
            ginkgo_button: asset_server.load("ui/game-buttons/ginkgo.png"),
            ginkgo_font: asset_server.load("fonts/LeoCardTableBrush-Bold.ttf"),
            casino_buttons: CasinoButtonAssets {
                charcoal: asset_server.load("ui/game-buttons/casino/charcoal.png"),
                petrol: asset_server.load("ui/game-buttons/casino/petrol.png"),
                bronze: asset_server.load("ui/game-buttons/casino/bronze.png"),
                oxblood: asset_server.load("ui/game-buttons/casino/oxblood.png"),
            },
            color_card_buttons: ColorCardButtonAssets {
                red: asset_server.load("ui/game-buttons/color-card/red.png"),
                blue: asset_server.load("ui/game-buttons/color-card/blue.png"),
                yellow: asset_server.load("ui/game-buttons/color-card/yellow.png"),
                teal: asset_server.load("ui/game-buttons/color-card/teal.png"),
                orange: asset_server.load("ui/game-buttons/color-card/orange.png"),
                gray: asset_server.load("ui/game-buttons/color-card/gray.png"),
                font: asset_server.load("fonts/ZCOOLKuaiLe-Regular.ttf"),
            },
            paper_card_buttons: PaperCardButtonAssets {
                rust: asset_server.load("ui/game-buttons/paper-card/rust.png"),
                stone: asset_server.load("ui/game-buttons/paper-card/stone.png"),
                jade: asset_server.load("ui/game-buttons/paper-card/jade.png"),
                indigo: asset_server.load("ui/game-buttons/paper-card/indigo.png"),
                pine: asset_server.load("ui/game-buttons/paper-card/pine.png"),
                amber: asset_server.load("ui/game-buttons/paper-card/amber.png"),
                font: asset_server.load("fonts/ZCOOLKuaiLe-Regular.ttf"),
            },
            game_play_button: asset_server.load("ui/game-buttons/play-normal.png"),
            game_play_button_hover: asset_server.load("ui/game-buttons/play-hover.png"),
            game_pass_button: asset_server.load("ui/game-buttons/pass-normal.png"),
            game_pass_button_hover: asset_server.load("ui/game-buttons/pass-hover.png"),
            game_hint_button: asset_server.load("ui/game-buttons/hint-normal.png"),
            game_hint_button_hover: asset_server.load("ui/game-buttons/hint-hover.png"),
            robot_icon: asset_server.load("icons/robot-2-fill.png"),
            host_crown: asset_server.load("ui/home/cozy-host-crown.png"),
            github_mark: asset_server.load("icons/github-mark.png"),
            #[cfg(not(target_arch = "wasm32"))]
            hugging_face_mark: asset_server.load("icons/hugging-face.png"),
        },
        home: HomeAssets {
            join_room: asset_server.load("ui/home/join-room.png"),
            play_table: asset_server.load("ui/home/play-table.png"),
            recent_cards: ["clouds", "suits", "ribbons"]
                .map(|surface| asset_server.load(format!("ui/home/recent-{surface}-luma.png"))),
            settings_page: asset_server.load("ui/home/cozy-settings-page.png"),
            about_mascot: asset_server.load("ui/home/about-mascot.png"),
            page_frame: asset_server.load("ui/home/page-shell.png"),
            page_inset: asset_server.load("ui/home/page-inset.png"),
            panel: asset_server.load("ui/home/cozy-panel.png"),
            game_card: asset_server.load("ui/home/cozy-game-card.png"),
            game_card_hover: asset_server.load("ui/home/cozy-game-card-hover.png"),
            warning_toast: asset_server.load("ui/home/cozy-toasts-atlas.png"),
            rule_left: asset_server.load("ui/home/rule-left.png"),
            rule_left_highlighted: asset_server.load("ui/home/rule-left-highlighted.png"),
            rule_right: asset_server.load("ui/home/rule-right.png"),
            rule_right_highlighted: asset_server.load("ui/home/rule-right-highlighted.png"),
            help_question: asset_server.load("ui/home/cozy-help-question.png"),
            checkbox: asset_server.load("ui/home/cozy-checkbox.png"),
            checkbox_highlighted: asset_server.load("ui/home/cozy-checkbox-highlighted.png"),
            checkbox_selected: asset_server.load("ui/home/cozy-checkbox-selected.png"),
            checkbox_selected_highlighted: asset_server
                .load("ui/home/cozy-checkbox-selected-highlighted.png"),
            button: asset_server.load("ui/home/cozy-button-compact.png"),
            danger_button: asset_server.load("ui/home/cozy-button-danger-compact.png"),
            danger_button_hover: asset_server.load("ui/home/cozy-button-danger-hover-compact.png"),
            cool_button: asset_server.load("ui/home/cozy-button-cool-compact.png"),
            cool_button_hover: asset_server.load("ui/home/cozy-button-cool-hover-compact.png"),
            purple_button: asset_server.load("ui/home/cozy-button-purple-plain.png"),
            purple_button_compact: asset_server.load("ui/home/cozy-button-purple-compact.png"),
            button_arrows: asset_server.load("ui/home/cozy-button-arrows.png"),
            close_button: asset_server.load("ui/home/cross_button.png"),
            close_button_highlighted: asset_server.load("ui/home/cross_button_highlighted.png"),
            #[cfg(feature = "desktop")]
            network_icon: asset_server.load("icons/network.png"),
            settings_icon: asset_server.load("icons/settings.png"),
            exit_icon: asset_server.load("icons/exit-room.png"),
            slider: asset_server.load("ui/home/slider.png"),
            slider_highlighted: asset_server.load("ui/home/slider_highlighted.png"),
            slider_handle: asset_server.load("ui/home/slider_handle.png"),
            slider_handle_highlighted: asset_server.load("ui/home/slider_handle_highlighted.png"),
            input: asset_server.load("ui/home/cozy-input-compact.png"),
            focused_input: asset_server.load("ui/home/cozy-input-focused-compact.png"),
            // 与 profile::rating::REFERENCE_LEVEL_NAMES 的顺序一致。
            reference_level_icons: [
                asset_server.load("ui/profile/netherite.png"),
                asset_server.load("ui/profile/diamond.png"),
                asset_server.load("ui/profile/gold.png"),
                asset_server.load("ui/profile/redstone.png"),
                asset_server.load("ui/profile/iron.png"),
                asset_server.load("ui/profile/copper.png"),
                asset_server.load("ui/profile/cobblestone.png"),
                asset_server.load("ui/profile/oak_log.png"),
                asset_server.load("ui/profile/dirt.png"),
                asset_server.load("ui/profile/composter.png"),
                asset_server.load("ui/profile/cocoa_beans.png"),
                asset_server.load("ui/profile/brown_dye.png"),
                asset_server.load("ui/profile/silverfish.png"),
            ],
        },
        shop: ShopAssets {
            product_card: asset_server.load("ui/shop/item-frame.png"),
            product_preview_common: asset_server.load("ui/shop/product-preview-common.png"),
            product_preview_fine: asset_server.load("ui/shop/product-preview-fine.png"),
            product_preview_epic: asset_server.load("ui/shop/product-preview-epic.png"),
            tab_unselected: load_shop_tab("bottom"),
            tab_selected: load_shop_tab("middle-selected"),
            coin: asset_server.load("ui/shop/coin.png"),
            icon: asset_server.load("ui/shop/shop.png"),
            default_win_glyph: asset_server
                .load_builder()
                .with_settings(|settings: &mut ImageLoaderSettings| {
                    settings.sampler = ImageSampler::linear();
                })
                .load("ui/mahjong/calligraphy/win.png"),
        },
        mahjong_win_skins: MahjongWinSkinAssets::load(&asset_server),
        props: PropAssets {
            observation_lens: asset_server.load("ui/props/observation-lens.png"),
            card_counter: asset_server.load("ui/props/card-counter.png"),
            missing_suit_card: asset_server.load("ui/props/missing-suit-card.png"),
            uno_jump_in_device: asset_server.load("ui/props/uno-jump-in-device.png"),
            mahjong_fan_calculator: asset_server.load("ui/props/mahjong-fan-calculator.png"),
        },
        achievements: AchievementAssets {
            icon: asset_server.load("icons/achievement-trophy.png"),
            emblems: [
                asset_server.load("ui/achievements/emblem-mahjong.png"),
                asset_server.load("ui/achievements/emblem-qigui.png"),
                asset_server.load("ui/achievements/emblem-texas.png"),
                asset_server.load("ui/achievements/emblem-shengji.png"),
                asset_server.load("ui/achievements/emblem-uno.png"),
                asset_server.load("ui/achievements/emblem-minecraft.png"),
                asset_server.load("ui/achievements/emblem-doudizhu.png"),
                asset_server.load("ui/achievements/emblem-personal.png"),
            ],
            medals: [
                asset_server.load("ui/achievements/medal-gold.png"),
                asset_server.load("ui/achievements/medal-silver.png"),
                asset_server.load("ui/achievements/medal-bronze.png"),
            ],
            scroll_arrow: asset_server.load("ui/achievements/scroll-chevron.png"),
            toast: asset_server.load("ui/achievements/toast-normal.png"),
            toast_gold: asset_server.load("ui/achievements/toast-gold.png"),
            sound: asset_server.load("vendor/kenney/interface-sounds/Audio/confirmation_001.ogg"),
            gold_sound: asset_server
                .load("vendor/kenney/interface-sounds/Audio/confirmation_004.ogg"),
        },
        social: SocialAssets {
            interaction_images,
            interaction_cooldown_masks,
            emoji_font: asset_server.load("fonts/Twemoji.Mozilla.ttf"),
            chat_emojis: CHAT_EMOJI_ASSET_PATHS
                .iter()
                .map(|path| asset_server.load(*path))
                .collect(),
            chat_emoji_icon: asset_server.load("icons/chat-emoji-white.png"),
            quick_voice_icon: asset_server.load("icons/list-menu.png"),
        },
        audio: CommonAudioAssets {
            interaction_sounds,
            deal_sounds,
            place_sounds,
            shove_sounds,
            button_click_sounds,
            error_popup_sound: asset_server
                .load("vendor/kenney/interface-sounds/Audio/error_007.ogg"),
            bomb_explosion_sound: asset_server.load("vendor/noname/damage_fire2.mp3"),
            summary_score_sound: asset_server
                .load("vendor/noname/audio/effect/flappybird_score.ogg"),
            summary_die_sound: asset_server.load("vendor/noname/audio/effect/flappybird_die.ogg"),
            quick_voices: QuickVoiceAssets::load(&asset_server),
        },
        tables: TableAssets::load(&asset_server),
        tabletop: TabletopAssets::load(&asset_server),
    });
}
