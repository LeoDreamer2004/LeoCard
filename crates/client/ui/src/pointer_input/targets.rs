use super::{SecondaryPressTarget, TouchDragTarget};
use bevy::ecs::query::QueryData;
use bevy::ecs::system::SystemParam;
use bevy::picking::Pickable;
use bevy::prelude::*;
use bevy::ui::ComputedStackIndex;
use std::iter;

#[derive(QueryData)]
struct TouchNode {
    entity: Entity,
    style: &'static Node,
    node: &'static ComputedNode,
    transform: &'static UiGlobalTransform,
    order: &'static ComputedStackIndex,
    visibility: &'static InheritedVisibility,
    clip: Option<&'static CalculatedClip>,
    pickable: Option<&'static Pickable>,
    drag: Has<TouchDragTarget>,
    secondary: Has<SecondaryPressTarget>,
}

#[derive(Default)]
pub(super) struct TouchTarget {
    pub scroll: Option<Entity>,
    pub secondary: bool,
}

#[derive(SystemParam)]
pub(super) struct TouchTargets<'w, 's> {
    nodes: Query<'w, 's, TouchNode>,
    parents: Query<'w, 's, &'static ChildOf>,
}

impl TouchTargets<'_, '_> {
    pub fn at(&self, position: Vec2) -> TouchTarget {
        let hit = self
            .nodes
            .iter()
            .filter(|node| {
                node.visibility.get()
                    && !node.node.is_empty()
                    && node.node.contains_point(*node.transform, position)
                    && node.clip.is_none_or(|clip| clip.contains_point(position))
                    && (node.style.overflow.y == OverflowAxis::Scroll
                        || node.drag
                        || node.secondary
                        || node
                            .pickable
                            .is_some_and(|pickable| pickable.should_block_lower))
            })
            .max_by_key(|node| node.order.0);
        let Some(hit) = hit else {
            return TouchTarget::default();
        };
        // Resolve gestures from the frontmost hit and its ancestors. A modal backdrop
        // therefore blocks background scrolling even when its own content fits.
        let secondary = iter::once(hit.entity)
            .chain(self.parents.iter_ancestors(hit.entity))
            .any(|entity| self.nodes.get(entity).is_ok_and(|node| node.secondary));
        let scroll = iter::once(hit.entity)
            .chain(self.parents.iter_ancestors(hit.entity))
            .find_map(|entity| {
                let node = self.nodes.get(entity).ok()?;
                if node.drag {
                    Some(None)
                } else if node.style.overflow.y == OverflowAxis::Scroll {
                    Some(Some(entity))
                } else {
                    None
                }
            })
            .flatten();
        TouchTarget { scroll, secondary }
    }
}
