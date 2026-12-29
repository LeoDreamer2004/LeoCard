use super::ShopUiAction;
use super::skin::{add_price, add_product_card, add_product_preview};
use crate::app::presentation::{MUTED, TEXT, add_text, add_title};
use crate::app::runtime::UiAssets;
use crate::app::shell::{
    CozyButtonVariant, UiAction, add_cozy_button_variant, add_cozy_disabled_button,
};
use bevy::picking::Pickable;
use bevy::prelude::*;
use leocard_client::{PlayerEconomy, ShopWinSkin};
use leocard_ui::UiComposer;

pub(super) fn render_win_skin(
    commands: &mut UiComposer,
    parent: Entity,
    skin: ShopWinSkin,
    economy: &PlayerEconomy,
    assets: &UiAssets,
) {
    let card = add_product_card(commands, parent, assets);
    add_title(commands, card, skin.name, 21.0, TEXT, assets);
    let preview = add_product_preview(commands, card, assets, skin.rarity);
    if let Some(art) = assets.mahjong_win_skins.get(skin.id) {
        add_art(
            commands,
            preview,
            art.field.clone(),
            Vec2::new(136.0, 47.2),
            1,
        );
        add_art(
            commands,
            preview,
            art.particles.clone(),
            Vec2::new(136.0, 47.2),
            2,
        );
        add_art(commands, preview, art.win.clone(), Vec2::splat(72.0), 3);
    } else {
        add_art(
            commands,
            preview,
            assets.shop.default_win_glyph.clone(),
            Vec2::splat(99.0),
            1,
        );
    }
    add_text(commands, card, skin.description, 14.0, MUTED, assets);

    let owned = economy.owns_win_skin(skin.id);
    let (label, action) = if economy.equipped_win_skin() == skin.id {
        ("使用中", None)
    } else if economy.error().is_some() {
        ("钱包暂不可用", None)
    } else if owned {
        ("使用", Some(ShopUiAction::EquipWinSkin(skin.id)))
    } else if economy.coins() < skin.price {
        ("金币不足", None)
    } else {
        ("购买", Some(ShopUiAction::BuyWinSkin(skin.id)))
    };
    let button = match action {
        Some(action) => add_cozy_button_variant(
            commands,
            card,
            label,
            UiAction::Shop(action),
            assets,
            percent(100),
            44.0,
            CozyButtonVariant::Cool,
        ),
        None => add_cozy_disabled_button(commands, card, label, assets, percent(100), 44.0),
    };
    if !owned {
        add_price(commands, button, skin.price, assets);
    }
}

fn add_art(
    commands: &mut UiComposer,
    parent: Entity,
    image: Handle<Image>,
    size: Vec2,
    depth: i32,
) {
    commands.child(
        parent,
        (
            Node {
                position_type: PositionType::Absolute,
                left: px((144.0 - size.x) * 0.5),
                top: px((144.0 - size.y) * 0.5),
                width: px(size.x),
                height: px(size.y),
                ..default()
            },
            ImageNode::new(image),
            ZIndex(depth),
            Pickable::IGNORE,
        ),
    );
}
