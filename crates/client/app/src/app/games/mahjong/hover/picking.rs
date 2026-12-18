use super::super::{MahjongHandTile, MahjongTileMaterial, MahjongTileSurface};
use bevy::camera::RenderTarget;
use bevy::picking::backend::prelude::{HitData, Pickable, PointerHits, PointerId, PointerLocation};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

type SpreadHandFilter = (With<MahjongHandTile>, Without<Pickable>);

pub(in super::super) fn pick_spread_hands(
    pointers: Query<(&PointerId, &PointerLocation)>,
    cameras: Query<(Entity, &Camera, &RenderTarget), With<Camera2d>>,
    primary: Query<Entity, With<PrimaryWindow>>,
    hands: Query<(Entity, &MahjongTileSurface, &InheritedVisibility), SpreadHandFilter>,
    materials: Res<Assets<MahjongTileMaterial>>,
    mut hits: MessageWriter<PointerHits>,
) {
    if hands.is_empty() {
        return;
    }
    let Ok((camera_entity, camera, target)) = cameras.single() else {
        return;
    };
    let Some(viewport) = camera.physical_viewport_rect() else {
        return;
    };
    for (id, pointer) in &pointers {
        let Some(location) = pointer
            .location()
            .filter(|p| p.is_in_viewport(camera, target, &primary))
        else {
            continue;
        };
        let point = location.position * camera.target_scaling_factor().unwrap_or(1.0)
            - viewport.min.as_vec2();
        let front = hands
            .iter()
            .filter_map(|(entity, surface, visible)| {
                let tile = materials.get(&surface.0)?;
                (visible.get() && tile.params.z > 0.98 && tile.contains_projected_point(point))
                    .then_some((entity, tile.paint_order))
            })
            .max_by_key(|&(_, order)| order);
        if let Some((entity, _)) = front {
            // 普通 UI 的拾取层级更高，抽屉和弹窗仍能遮挡手牌。
            let hit = HitData::new(camera_entity, 0.0, None, None);
            hits.write(PointerHits::new(
                *id,
                vec![(entity, hit)],
                camera.order as f32,
            ));
        }
    }
}
