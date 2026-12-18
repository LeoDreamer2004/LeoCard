use super::super::{MahjongHandTile, MahjongTileMaterial, MahjongTileSurface, MahjongWinTileShake};
use bevy::picking::hover::PickingInteraction;
use bevy::prelude::*;
use bevy::ui::InteractionDisabled;
use leocard_mahjong::MahjongTileKind;

#[derive(Component)]
pub(in super::super) struct MahjongMatchingTileKind(pub MahjongTileKind);

#[derive(Component)]
pub(in super::super) struct MahjongWaitPopupLink(pub Entity);

#[derive(Component)]
pub(in super::super) struct MahjongReadyHint;

pub(in super::super) fn sync_mahjong_hover_hints(
    hands: Query<(&PickingInteraction, &MahjongHandTile), Without<InteractionDisabled>>,
    popups: Query<(
        &PickingInteraction,
        &MahjongWaitPopupLink,
        Has<InteractionDisabled>,
    )>,
    matching_tiles: Query<(
        &MahjongMatchingTileKind,
        &MahjongTileSurface,
        Has<MahjongWinTileShake>,
    )>,
    mut materials: ResMut<Assets<MahjongTileMaterial>>,
    mut visibility: Query<&mut Visibility>,
) {
    let hovered_kind = hands
        .iter()
        .find_map(|(interaction, hand)| hovered(interaction).then(|| hand.tile.kind()));
    for (interaction, popup, disabled) in &popups {
        if let Ok(mut visible) = visibility.get_mut(popup.0) {
            let next = if !disabled && hovered(interaction) {
                Visibility::Visible
            } else {
                Visibility::Hidden
            };
            if *visible != next {
                *visible = next;
            }
        }
    }
    for (kind, material_node, winning) in &matching_tiles {
        let Some(material) = materials.get(&material_node.0) else {
            continue;
        };
        // 同牌提示可以覆盖听牌高亮，和牌演出的红色仍然优先。
        let strength = f32::from(
            material.params.z > 0.98
                && hovered_kind == Some(kind.0)
                && (!winning || material.highlight.w == 0.0),
        );
        if material.lighting.z != strength
            && let Some(mut material) = materials.get_mut(&material_node.0)
        {
            material.lighting.z = strength;
        }
    }
}

fn hovered(interaction: &PickingInteraction) -> bool {
    matches!(
        interaction,
        PickingInteraction::Hovered | PickingInteraction::Pressed
    )
}
