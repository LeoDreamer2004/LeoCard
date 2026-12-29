use super::ShopUiAction;
use super::skin::{add_price, add_product_card, add_product_preview};
use crate::app::presentation::{MUTED, TEXT, add_text, add_title};
use crate::app::runtime::UiAssets;
use crate::app::shell::{
    CozyButtonVariant, UiAction, add_cozy_button_variant, add_cozy_disabled_button,
};
use bevy::picking::Pickable;
use bevy::prelude::*;
use leocard_client::{PlayerEconomy, ShopAvatarFrame, ShopWinSkin};
use leocard_protocol::{AvatarFrameId, MahjongWinSkinId};
use leocard_ui::UiComposer;

#[derive(Clone, Copy)]
pub(crate) enum Cosmetic {
    Frame(AvatarFrameId),
    WinSkin(MahjongWinSkinId),
}

impl Cosmetic {
    pub(super) fn purchase_message(self) -> String {
        let (price, name, note) = match self {
            Self::Frame(id) => {
                let item = ShopAvatarFrame::definition(id);
                (item.price, item.name, "")
            }
            Self::WinSkin(id) => {
                let item = ShopWinSkin::definition(id);
                (item.price, item.name, "，不影响麻将计分")
            }
        };
        format!("花费 {price} 金币购买「{name}」？\n购买后永久拥有，可随时选用{note}。")
    }

    pub(super) fn render(
        self,
        commands: &mut UiComposer,
        parent: Entity,
        economy: &PlayerEconomy,
        assets: &UiAssets,
    ) {
        let card = add_product_card(commands, parent, assets);
        let (price, owned, equipped, exclusive) = match self {
            Self::Frame(id) => {
                let frame = ShopAvatarFrame::definition(id);
                add_title(commands, card, frame.name, 21.0, TEXT, assets);
                let preview = add_product_preview(commands, card, assets, frame.rarity);
                assets
                    .avatar_frames
                    .frame(id, 120.0)
                    .mount_preview(commands, preview);
                (
                    frame.price,
                    economy.owns_frame(id),
                    economy.equipped_frame() == id,
                    economy.is_exclusive_frame(id),
                )
            }
            Self::WinSkin(id) => {
                let skin = ShopWinSkin::definition(id);
                add_title(commands, card, skin.name, 21.0, TEXT, assets);
                let preview = add_product_preview(commands, card, assets, skin.rarity);
                preview_win_skin(commands, preview, skin, assets);
                add_text(commands, card, skin.description, 14.0, MUTED, assets);
                (
                    skin.price,
                    economy.owns_win_skin(id),
                    economy.equipped_win_skin() == id,
                    false,
                )
            }
        };
        let (label, action) = if exclusive {
            (
                "免费使用",
                (!equipped).then_some(ShopUiAction::EquipCosmetic(self)),
            )
        } else if equipped {
            ("使用中", None)
        } else if economy.error().is_some() {
            ("钱包暂不可用", None)
        } else if owned {
            ("使用", Some(ShopUiAction::EquipCosmetic(self)))
        } else if economy.coins() < price {
            ("金币不足", None)
        } else {
            ("购买", Some(ShopUiAction::BuyCosmetic(self)))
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
        if !owned && !exclusive {
            add_price(commands, button, price, assets);
        }
    }
}

fn preview_win_skin(
    commands: &mut UiComposer,
    preview: Entity,
    skin: ShopWinSkin,
    assets: &UiAssets,
) {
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
