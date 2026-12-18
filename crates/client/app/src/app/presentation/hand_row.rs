//! 横排扑克牌。槽位负责命中，牌面只负责显示，选牌和出牌规则留在各游戏。

use super::{
    CardAnimationState, CardSize, HandCardHighlight, HandCardLayout, HandCardSelectionOverlay,
    SilentButton, advance_towards, hand_card_pose_for_layout, update_drag_selection,
};
use crate::app::runtime::{CardFace, UiAssets};
use bevy::ecs::system::SystemParam;
use bevy::picking::Pickable;
use bevy::picking::hover::PickingInteraction;
use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;
use bevy::ui_widgets::Button;
use leocard_ui::{CardDragSelection, CustomButtonMotion, UiComposer};
use std::collections::{HashMap, HashSet};
use std::fmt::Debug;
use std::hash::Hash;

pub(crate) trait RowCard:
    Copy + Eq + Hash + Debug + Into<CardFace> + Send + Sync + 'static
{
}

impl<T: Copy + Eq + Hash + Debug + Into<CardFace> + Send + Sync + 'static> RowCard for T {}

#[derive(Component)]
#[require(Button, RelativeCursorPosition, CustomButtonMotion, SilentButton)]
struct Slot<C: RowCard> {
    card: C,
    index: usize,
    interactive: bool,
}

#[derive(Component)]
struct Face<C: RowCard> {
    card: C,
    slot: Entity,
    layout: HandCardLayout,
    hover_reveal: f32,
}

pub(crate) struct HandRow<'a, C: RowCard> {
    pub cards: &'a [C],
    pub selected: &'a HashSet<C>,
    pub animations: &'a HashMap<C, CardAnimationState>,
    pub size: CardSize,
    pub reveal: f32,
    pub hover_reveal: f32,
    pub interactive: bool,
}

impl<C: RowCard> HandRow<'_, C> {
    pub fn render(&self, commands: &mut UiComposer, parent: Entity, assets: &UiAssets) {
        let (width, height) = self.size.dimensions();
        for (index, &card) in self.cards.iter().enumerate() {
            let layout = HandCardLayout {
                index,
                hand_len: self.cards.len(),
                card_width: width,
                reveal: self.reveal,
            };
            let animation = self.animations.get(&card).copied().unwrap_or_default();
            let slot =
                commands.keyed_child(
                    parent,
                    format!("hand:{card:?}"),
                    (
                        Slot {
                            card,
                            index,
                            interactive: self.interactive,
                        },
                        if self.interactive {
                            Pickable::default()
                        } else {
                            Pickable::IGNORE
                        },
                        Node {
                            width: px(
                                layout.slot_width(self.hover_reveal, animation.slot_hover_amount)
                            ),
                            height: px(height + 24.0),
                            flex_shrink: 0.0,
                            ..default()
                        },
                    ),
                );
            let highlight = HandCardHighlight::new(
                animation.face_hover_amount,
                animation.selected_amount,
                self.selected.contains(&card),
                0.72,
            );
            let pose = hand_card_pose_for_layout(layout, animation);
            let face = commands.child(
                slot,
                (
                    Node {
                        position_type: PositionType::Absolute,
                        width: px(width),
                        height: px(height),
                        bottom: px(0),
                        border: UiRect::all(px(2)),
                        border_radius: BorderRadius::all(px(6)),
                        ..default()
                    },
                    ImageNode::new(assets.playing_cards.face(card)).with_color(highlight.tint()),
                    BorderColor::all(highlight.border()),
                    Face {
                        card,
                        slot,
                        layout,
                        hover_reveal: self.hover_reveal,
                    },
                    UiTransform {
                        translation: pose.translation,
                        rotation: pose.rotation,
                        ..default()
                    },
                    deal_visibility(animation),
                    highlight.outline(),
                    highlight.shadow(),
                    ZIndex(index as i32),
                    Pickable::IGNORE,
                ),
            );
            commands.child(
                face,
                (
                    HandCardSelectionOverlay { index },
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(0),
                        top: px(0),
                        width: percent(100),
                        height: percent(100),
                        border_radius: BorderRadius::all(px(5)),
                        ..default()
                    },
                    BackgroundColor(Color::NONE),
                    Pickable::IGNORE,
                ),
            );
        }
    }
}

impl HandCardLayout {
    fn slot_width(self, hover_reveal: f32, amount: f32) -> f32 {
        if self.index + 1 == self.hand_len {
            self.card_width
        } else {
            self.reveal + (hover_reveal - self.reveal).max(0.0) * amount
        }
    }
}

fn deal_visibility(animation: CardAnimationState) -> Visibility {
    if animation.dealing && animation.deal_elapsed < 0.0 {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    }
}

#[derive(SystemParam)]
pub(crate) struct HandRowInput<'w, 's, C: RowCard> {
    mouse: Res<'w, ButtonInput<MouseButton>>,
    drag: ResMut<'w, CardDragSelection>,
    slots: Query<
        'w,
        's,
        (
            &'static PickingInteraction,
            &'static RelativeCursorPosition,
            &'static Slot<C>,
        ),
    >,
}

impl<C: RowCard> HandRowInput<'_, '_, C> {
    pub fn cancel(&mut self) {
        self.drag.active = false;
    }

    pub fn select(
        &mut self,
        selected: &mut HashSet<C>,
        refine: impl FnOnce(&mut HashSet<C>),
    ) -> bool {
        let pressed = self
            .slots
            .iter()
            .find(|(interaction, _, slot)| {
                slot.interactive && **interaction == PickingInteraction::Pressed
            })
            .map(|(_, _, slot)| (slot.index, slot.card));
        let hovered = self
            .slots
            .iter()
            .filter(|(_, cursor, slot)| slot.interactive && cursor.cursor_over())
            .map(|(_, _, slot)| slot.index)
            .max();
        let adding_range =
            self.drag.active && self.drag.select && self.drag.anchor != self.drag.current;
        let changed = update_drag_selection(
            &self.mouse,
            &mut self.drag,
            selected,
            pressed,
            hovered,
            self.slots
                .iter()
                .filter(|(_, _, slot)| slot.interactive)
                .map(|(_, _, slot)| (slot.index, slot.card)),
        );
        if changed && adding_range {
            refine(selected);
        }
        changed
    }
}

type AnimatedFace<C> = (
    &'static Face<C>,
    &'static mut UiTransform,
    &'static mut BorderColor,
    &'static mut Outline,
    &'static mut Visibility,
    &'static mut BoxShadow,
    &'static mut ImageNode,
);

#[derive(SystemParam)]
pub(crate) struct HandRowMotion<'w, 's, C: RowCard> {
    time: Res<'w, Time>,
    drag: Res<'w, CardDragSelection>,
    slots: Query<
        'w,
        's,
        (
            &'static Slot<C>,
            &'static PickingInteraction,
            &'static mut Node,
        ),
    >,
    faces: Query<'w, 's, AnimatedFace<C>>,
}

impl<C: RowCard> HandRowMotion<'_, '_, C> {
    pub fn animate(
        &mut self,
        selection: &HashSet<C>,
        animations: &mut HashMap<C, CardAnimationState>,
    ) {
        let response = 1.0 - (-14.0 * self.time.delta_secs()).exp();
        let pulse = 0.72 + 0.28 * (self.time.elapsed_secs() * 7.0).sin();
        for (face, mut transform, mut border, mut outline, mut visibility, mut shadow, mut image) in
            &mut self.faces
        {
            let Ok((slot, interaction, mut node)) = self.slots.get_mut(face.slot) else {
                continue;
            };
            let hovered = slot.interactive
                && if self.drag.active {
                    slot.index == self.drag.current
                } else {
                    *interaction != PickingInteraction::None
                };
            let selected = selection.contains(&face.card);
            let animation = animations.entry(face.card).or_default();
            if !hovered
                && !selected
                && !animation.dealing
                && animation.face_hover_amount == 0.0
                && animation.selected_amount == 0.0
            {
                continue;
            }
            animation.face_hover_amount =
                advance_towards(animation.face_hover_amount, f32::from(hovered), response);
            animation.selected_amount =
                advance_towards(animation.selected_amount, f32::from(selected), response);
            if face.hover_reveal > face.layout.reveal {
                animation.slot_hover_amount = animation.face_hover_amount;
                node.width = px(face
                    .layout
                    .slot_width(face.hover_reveal, animation.slot_hover_amount));
            }
            if animation.dealing {
                animation.deal_elapsed += self.time.delta_secs();
                animation.dealing = animation.deal_elapsed < 0.20;
                *visibility = deal_visibility(*animation);
            }
            let pose = hand_card_pose_for_layout(face.layout, *animation);
            transform.translation = pose.translation;
            transform.rotation = pose.rotation;
            HandCardHighlight::new(
                animation.face_hover_amount,
                animation.selected_amount,
                selected,
                pulse,
            )
            .apply(&mut image, &mut border, &mut outline, &mut shadow);
        }
    }
}
