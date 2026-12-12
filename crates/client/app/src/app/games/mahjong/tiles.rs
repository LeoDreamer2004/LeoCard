use super::layout::MahjongLayout as Layout;
use super::{
    MahjongAssets, MahjongDealSpec, MahjongDealTile, MahjongDiscardHandShift, MahjongHandTile,
    MahjongHoverHandKind, MahjongTileHighlight, MahjongTileMaterial, MahjongTileSurface,
    MahjongUiState, attach_mahjong_tile_surface, mahjong_local_light,
};
use crate::app::presentation::ease_out_cubic;
use crate::app::shell::UiAction;
use bevy::picking::hover::PickingInteraction;
use bevy::prelude::*;
use bevy::ui::InteractionDisabled;
use bevy::ui_widgets::Button;
use leocard_mahjong::MahjongTile;
use leocard_platform::is_mobile;
use leocard_ui::UiComposer;
use std::f32::consts;

pub(super) struct MahjongHandTileInteraction {
    pub action: Option<UiAction>,
    pub dimmed: bool,
    pub highlight: MahjongTileHighlight,
}

pub(super) fn mahjong_deal_spec(
    relative: u8,
    tile_index: usize,
    tile_count: usize,
    advance: f32,
) -> MahjongDealSpec {
    let final_x = (tile_index as f32 - (tile_count.saturating_sub(1)) as f32 * 0.5) * advance;
    let toward_wall = match relative {
        0 => -235.0,
        1 | 3 => 205.0,
        2 => -180.0,
        _ => -180.0,
    };
    MahjongDealSpec {
        start_offset: Vec2::new(-final_x, toward_wall),
        start_rotation: match relative {
            1 => -0.12,
            3 => 0.12,
            _ => ((tile_index * 19 % 5) as f32 - 2.0) * 0.025,
        },
        falling: false,
    }
}

pub(super) fn mahjong_draw_spec(relative: u8) -> MahjongDealSpec {
    let start_offset = match relative {
        0 => Vec2::new(0.0, -92.0),
        1 => Vec2::new(92.0, 0.0),
        2 => Vec2::new(0.0, 92.0),
        _ => Vec2::new(-92.0, 0.0),
    };
    MahjongDealSpec {
        start_offset,
        start_rotation: 0.0,
        falling: true,
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "the tile builder keeps its material and animation inputs explicit"
)]
pub(super) fn add_mahjong_hand_tile(
    commands: &mut UiComposer,
    parent: Entity,
    tile: MahjongTile,
    interaction: MahjongHandTileInteraction,
    index: usize,
    deal: Option<MahjongDealSpec>,
    game_assets: &MahjongAssets,
    materials: &mut Assets<MahjongTileMaterial>,
) -> Entity {
    let kind = tile.kind();
    let glyph = game_assets
        .visuals
        .tiles
        .get(&kind)
        .cloned()
        .expect("所有麻将牌面都应预加载");
    let height = game_assets
        .visuals
        .tile_heights
        .get(&kind)
        .cloned()
        .expect("所有麻将凹刻高度图都应预加载");
    let base_rotation = 0.0;
    let entity = commands.keyed_child(
        parent,
        format!("tile:{tile:?}"),
        (
            Button,
            MahjongHoverHandKind(kind),
            Node {
                width: px(Layout::own_width()),
                height: px(Layout::own_height()),
                min_width: px(Layout::own_width()),
                margin: UiRect::right(px(Layout::own_step() - Layout::own_width())),
                overflow: Overflow::visible(),
                ..default()
            },
            ZIndex(index as i32),
            UiTransform::from_rotation(Rot2::radians(base_rotation)),
        ),
    );

    let material = commands.material(
        entity,
        materials,
        MahjongTileMaterial {
            table_projection: false,
            overlay_projection: false,
            params: Vec4::new(0.0, 0.0, if deal.is_some() { 0.0 } else { 1.0 }, -6.0),
            lighting: mahjong_local_light(0),
            highlight: if interaction.dimmed {
                MahjongTileHighlight::Disabled.overlay()
            } else {
                interaction.highlight.overlay()
            },
            elevation: 0.0,
            glyph,
            height,
            ..default()
        },
    );
    attach_mahjong_tile_surface(commands, entity, material, false);
    commands
        .entity(entity)
        .entry::<MahjongHandTile>()
        .or_insert(MahjongHandTile {
            tile,
            lift: 0.0,
            base_rotation,
            index: index as i32,
        });
    commands
        .entity(entity)
        .entry::<MahjongHandTile>()
        .and_modify(move |mut visual| {
            visual.index = index as i32;
            visual.base_rotation = base_rotation;
        });
    if let Some(action) = interaction.action {
        commands.entity(entity).insert(action);
    } else {
        commands.entity(entity).remove::<UiAction>();
    }
    // 无出牌动作时仍保留悬停反馈，仅在选牌受限时禁用交互。
    if interaction.dimmed {
        commands.entity(entity).insert(InteractionDisabled);
    } else {
        commands.entity(entity).remove::<InteractionDisabled>();
    }
    if let Some(deal) = deal {
        commands.entity(entity).init(MahjongDealTile {
            elapsed: 0.0,
            falling: deal.falling,
            start_offset: deal.start_offset,
            start_rotation: deal.start_rotation,
            final_offset: Vec2::ZERO,
            final_rotation: base_rotation,
        });
    }
    entity
}

#[expect(
    clippy::type_complexity,
    reason = "the Bevy query expresses the exact hand-tile material inputs"
)]
pub(super) fn sync_mahjong_hand_tile_materials(
    time: Res<Time>,
    ui: Res<MahjongUiState>,
    mut materials: ResMut<Assets<MahjongTileMaterial>>,
    mut tiles: Query<
        (
            &mut MahjongHandTile,
            Option<&PickingInteraction>,
            &MahjongTileSurface,
            &mut UiTransform,
            &mut ZIndex,
            Has<InteractionDisabled>,
        ),
        (Without<MahjongDealTile>, Without<MahjongDiscardHandShift>),
    >,
) {
    let smoothing = 1.0 - (-18.0 * time.delta_secs()).exp();
    for (mut tile, interaction, material_node, mut transform, mut z_index, disabled) in &mut tiles {
        let interaction = if disabled {
            PickingInteraction::None
        } else if is_mobile() {
            if ui.selected_discard == Some(tile.tile) {
                PickingInteraction::Hovered
            } else {
                PickingInteraction::None
            }
        } else {
            interaction.copied().unwrap_or(PickingInteraction::None)
        };
        let target = match interaction {
            PickingInteraction::None => 0.0,
            PickingInteraction::Hovered => 1.0,
            PickingInteraction::Pressed => 0.62,
        };
        tile.lift += (target - tile.lift) * smoothing;
        transform.translation = Val2::px(0.0, -11.0 * tile.lift);
        transform.scale = Vec2::splat(1.0 + 0.025 * tile.lift);
        transform.rotation = Rot2::radians(tile.base_rotation * (1.0 - tile.lift));
        *z_index = ZIndex(if tile.lift > 0.05 {
            100 + tile.index
        } else {
            tile.index
        });
        let Some(mut material) = materials.get_mut(&material_node.0) else {
            continue;
        };
        material.elevation = tile.lift * 8.0;
        material.params.x = match interaction {
            PickingInteraction::None => 0.0,
            PickingInteraction::Hovered => 1.0,
            PickingInteraction::Pressed => 2.0,
        };
    }
}

pub(super) fn animate_mahjong_deal_tiles(
    mut commands: UiComposer,
    time: Res<Time>,
    mut materials: ResMut<Assets<MahjongTileMaterial>>,
    mut tiles: Query<(
        Entity,
        &mut MahjongDealTile,
        &MahjongTileSurface,
        &mut UiTransform,
    )>,
) {
    for (entity, mut deal, material_node, mut transform) in &mut tiles {
        deal.elapsed += time.delta_secs();
        let duration = if deal.falling { 0.42 } else { 0.28 };
        let raw = (deal.elapsed / duration).clamp(0.0, 1.0);
        let movement = ease_out_cubic(raw);
        let lift = if deal.falling {
            0.0
        } else {
            (raw * consts::PI).sin() * 12.0
        };
        let offset = deal.final_offset + deal.start_offset * (1.0 - movement);
        transform.translation = Val2::px(offset.x, offset.y - lift);
        transform.rotation =
            Rot2::radians(deal.final_rotation + deal.start_rotation * (1.0 - movement));
        transform.scale = Vec2::splat(if deal.falling {
            0.94 + movement * 0.06
        } else {
            0.82 + movement * 0.18
        });
        if let Some(mut material) = materials.get_mut(&material_node.0) {
            material.params.z = (raw * 4.0).min(1.0);
            material.elevation = lift;
        }
        if raw >= 1.0 {
            commands.entity(entity).remove::<MahjongDealTile>();
        }
    }
}
