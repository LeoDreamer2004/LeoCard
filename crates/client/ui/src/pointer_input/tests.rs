use super::targets::{TouchTarget, TouchTargets};
use super::{SecondaryPressTarget, TouchDragTarget};
use bevy::ecs::system::SystemState;
use bevy::picking::Pickable;
use bevy::prelude::*;
use bevy::ui::ComputedStackIndex;

fn node(world: &mut World, order: u32, scroll: bool) -> Entity {
    world
        .spawn((
            Node {
                overflow: if scroll {
                    Overflow::scroll_y()
                } else {
                    Overflow::visible()
                },
                ..default()
            },
            ComputedNode {
                size: Vec2::splat(200.0),
                content_size: Vec2::new(200.0, 600.0),
                ..default()
            },
            UiGlobalTransform::default(),
            ComputedStackIndex(order),
            InheritedVisibility::VISIBLE,
        ))
        .id()
}

fn target(world: &mut World) -> TouchTarget {
    SystemState::<TouchTargets>::new(world)
        .get(world)
        .unwrap()
        .at(Vec2::ZERO)
}

#[test]
fn touch_scroll_uses_the_front_viewport_and_ignores_hidden_or_clipped_regions() {
    let mut world = World::new();
    let background = node(&mut world, 1, true);
    world.entity_mut(background).insert(TouchDragTarget);
    let overlay = node(&mut world, 10, false);
    world.entity_mut(overlay).insert(Pickable::default());
    let scroll = node(&mut world, 20, true);
    world.entity_mut(scroll).insert(ChildOf(overlay));
    let button = node(&mut world, 30, false);
    world
        .entity_mut(button)
        .insert((ChildOf(scroll), Pickable::default()));
    let hidden = node(&mut world, 40, true);
    world.entity_mut(hidden).insert(InheritedVisibility::HIDDEN);
    let clipped = node(&mut world, 50, true);
    world
        .entity_mut(clipped)
        .insert(CalculatedClip::FullyClipped);

    assert_eq!(target(&mut world).scroll, Some(scroll));
    world.entity_mut(button).despawn();
    assert_eq!(target(&mut world).scroll, Some(scroll));
}

#[test]
fn modal_and_fitted_viewports_do_not_pass_scroll_gestures_to_the_background() {
    let mut world = World::new();
    node(&mut world, 1, true);
    let overlay = node(&mut world, 10, false);
    world.entity_mut(overlay).insert(Pickable::default());
    assert_eq!(target(&mut world).scroll, None);

    let scroll = node(&mut world, 20, true);
    world.entity_mut(scroll).insert(ChildOf(overlay));
    world.get_mut::<ComputedNode>(scroll).unwrap().content_size = Vec2::splat(200.0);
    assert_eq!(target(&mut world).scroll, Some(scroll));
}

#[test]
fn frontmost_drag_controls_keep_their_gestures_without_background_long_presses() {
    let mut world = World::new();
    let avatar = node(&mut world, 1, false);
    world.entity_mut(avatar).insert(SecondaryPressTarget);
    assert!(target(&mut world).secondary);

    let scroll = node(&mut world, 10, true);
    let slider = node(&mut world, 20, false);
    world
        .entity_mut(slider)
        .insert((ChildOf(scroll), TouchDragTarget));
    let thumb = node(&mut world, 30, false);
    world
        .entity_mut(thumb)
        .insert((ChildOf(slider), Pickable::default()));
    let selected = target(&mut world);
    assert_eq!(selected.scroll, None);
    assert!(!selected.secondary);
}
