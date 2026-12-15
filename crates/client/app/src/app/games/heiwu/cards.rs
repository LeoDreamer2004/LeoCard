use super::actions::HeiwuUiAction;
use super::screen::{HeiwuUiState, can_select};
use crate::app::presentation::{
    HandCardHighlight, TrickCardLayout, advance_towards, game_side_control_scale,
    update_drag_selection,
};
use crate::app::runtime::{ClientResource, UiAssets};
use crate::app::shell::{UiAction, UiState};
use bevy::ecs::query::QueryData;
use bevy::picking::Pickable;
use bevy::picking::hover::PickingInteraction;
use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;
use bevy::ui_widgets::Button;
use leocard_doudizhu::DoudizhuCard;
use leocard_heiwu::HeiwuCard;
use leocard_protocol::{GameSnapshot, HeiwuSnapshot};
use leocard_ui::{CardDragSelection, UiComposer};

#[derive(Component)]
pub(super) struct HandSlot {
    index: usize,
    card: HeiwuCard,
}

#[derive(Component)]
pub(super) struct HandFace {
    index: usize,
    slot: Entity,
    selected: bool,
}

pub(super) fn render_hand(
    commands: &mut UiComposer,
    row: Entity,
    game: &HeiwuSnapshot,
    state: &HeiwuUiState,
    interactive: bool,
    assets: &UiAssets,
) {
    let layout = TrickCardLayout::default();
    let reveal = 29.0 * game_side_control_scale();
    for (index, &card) in game.hand.iter().rev().enumerate() {
        let slot = commands.keyed_child(
            row,
            format!("card:{}", card.0),
            (Node {
                width: px(if index + 1 == game.hand.len() {
                    layout.width
                } else {
                    reveal
                }),
                height: px(layout.height + 20.0 * game_side_control_scale()),
                flex_shrink: 0.0,
                ..default()
            },),
        );
        if interactive {
            commands.entity(slot).insert((
                Button,
                RelativeCursorPosition::default(),
                HandSlot { index, card },
                UiAction::Heiwu(HeiwuUiAction::Card),
            ));
        }
        let initial_highlight = HandCardHighlight::new(0.0, 0.0, false, 0.0);
        commands.keyed_child(
            slot,
            "face",
            (
                Node {
                    position_type: PositionType::Absolute,
                    bottom: px(0),
                    width: px(layout.width),
                    height: px(layout.height),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(4)),
                    ..default()
                },
                BorderColor::default(),
                initial_highlight.outline(),
                initial_highlight.shadow(),
                ImageNode::new(assets.playing_cards.face(DoudizhuCard(card.0))),
                Pickable::IGNORE,
                ZIndex(index as i32),
                HandFace {
                    index,
                    slot,
                    selected: interactive && state.selected.contains(&card),
                },
            ),
        );
    }
}

pub(super) fn render_play(
    commands: &mut UiComposer,
    row: Entity,
    cards: &[HeiwuCard],
    available_width: f32,
    assets: &UiAssets,
) {
    let layout = TrickCardLayout::default();
    let width = layout.width * 0.76;
    let height = layout.height * 0.76;
    let reveal = layout
        .reveal
        .min((available_width - width) / cards.len().saturating_sub(1).max(1) as f32);
    let mut sorted = cards.to_vec();
    sorted.sort_unstable_by_key(|card| (card.strength(), *card));
    for (index, card) in sorted.into_iter().rev().enumerate() {
        commands.child(
            row,
            (
                Node {
                    width: px(width),
                    height: px(height),
                    flex_shrink: 0.0,
                    margin: UiRect::right(px(if index + 1 < cards.len() {
                        reveal - width
                    } else {
                        0.0
                    })),
                    border_radius: BorderRadius::all(px(4)),
                    ..default()
                },
                ImageNode::new(assets.playing_cards.face(DoudizhuCard(card.0))),
                Pickable::IGNORE,
                ZIndex(index as i32),
            ),
        );
    }
}

pub(super) fn drag_selection(
    mouse: Res<ButtonInput<MouseButton>>,
    client: Option<Res<ClientResource>>,
    mut drag: ResMut<CardDragSelection>,
    mut state: ResMut<HeiwuUiState>,
    mut ui: ResMut<UiState>,
    slots: Query<(&PickingInteraction, &RelativeCursorPosition, &HandSlot)>,
) {
    let Some(client) = client else {
        return;
    };
    let Some(game) = client
        .0
        .model()
        .game_snapshot()
        .and_then(GameSnapshot::heiwu)
    else {
        return;
    };
    if client.0.model().is_spectating() || !can_select(game) {
        drag.active = false;
        return;
    }
    let pressed = slots
        .iter()
        .filter(|(interaction, _, _)| **interaction == PickingInteraction::Pressed)
        .max_by_key(|(_, _, slot)| slot.index)
        .map(|(_, _, slot)| (slot.index, slot.card));
    let hovered = slots
        .iter()
        .filter(|(_, cursor, _)| cursor.cursor_over())
        .map(|(_, _, slot)| slot.index)
        .max();
    ui.dirty |= update_drag_selection(
        &mouse,
        &mut drag,
        &mut state.selected,
        pressed,
        hovered,
        slots.iter().map(|(_, _, slot)| (slot.index, slot.card)),
    );
}

#[derive(QueryData)]
#[query_data(mutable)]
pub(super) struct HandFaceStyle {
    face: &'static HandFace,
    transform: &'static mut UiTransform,
    image: &'static mut ImageNode,
    border: &'static mut BorderColor,
    outline: &'static mut Outline,
    shadow: &'static mut BoxShadow,
}

pub(super) fn animate_selection(
    time: Res<Time>,
    drag: Res<CardDragSelection>,
    slots: Query<&PickingInteraction, With<HandSlot>>,
    mut faces: Query<HandFaceStyle>,
) {
    let pulse = 0.62 + 0.38 * (time.elapsed_secs() * 3.3).sin();
    for mut style in &mut faces {
        let hovered = slots
            .get(style.face.slot)
            .is_ok_and(|interaction| *interaction != PickingInteraction::None);
        let preview = drag.contains(style.face.index);
        let selected = if preview {
            drag.select
        } else {
            style.face.selected
        };
        let lift = if style.face.selected {
            -19.0
        } else if hovered {
            -5.0
        } else {
            0.0
        } * game_side_control_scale();
        let current = match style.transform.translation.y {
            Val::Px(current) => current,
            _ => 0.0,
        };
        style.transform.translation.y = px(advance_towards(current, lift, 0.35));
        HandCardHighlight::new(f32::from(hovered), f32::from(selected), selected, pulse).apply(
            &mut style.image,
            &mut style.border,
            &mut style.outline,
            &mut style.shadow,
        );
    }
}
