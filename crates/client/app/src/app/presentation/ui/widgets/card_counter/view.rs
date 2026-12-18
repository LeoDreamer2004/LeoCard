use super::CardCounterWindowState;
use crate::app::presentation::{MUTED, TEXT, add_text, add_title};
use crate::app::runtime::{CardFace, UiAssets};
use crate::app::shell::add_cozy_panel;
use bevy::picking::Pickable;
use bevy::{prelude::*, ui::RelativeCursorPosition};
use leocard_ui::{DraggableWindow, DraggableWindowOwner, UiComposer, WindowDragHandle, spawn_node};
use std::marker::PhantomData;

pub(crate) struct CardCounterCell {
    pub face: CardFace,
    pub remaining: u8,
    pub color: Color,
}

pub(crate) fn add_card_counter_window<T: DraggableWindowOwner>(
    commands: &mut UiComposer,
    parent: Entity,
    state: &CardCounterWindowState,
    rows: [[Option<CardCounterCell>; 14]; 4],
    assets: &UiAssets,
) {
    let panel = add_cozy_panel(
        commands,
        parent,
        Node {
            position_type: PositionType::Absolute,
            left: px(state.drag.position.x),
            top: px(state.drag.position.y),
            width: px(state.width()),
            max_width: percent(94),
            padding: UiRect::all(px(if state.single_deck { 9.0 } else { 13.0 })),
            flex_direction: FlexDirection::Column,
            row_gap: px(if state.single_deck { 3.0 } else { 5.0 }),
            ..default()
        },
        assets,
    );
    commands.entity(panel).insert((
        DraggableWindow::<T>(PhantomData),
        GlobalZIndex(1400),
        Pickable::default(),
    ));
    let handle = spawn_node(
        commands,
        panel,
        Node {
            width: percent(100),
            height: px(20.0),
            align_items: AlignItems::Center,
            ..default()
        },
        None,
    );
    commands.entity(handle).insert((
        WindowDragHandle::<T>(PhantomData),
        RelativeCursorPosition::default(),
    ));
    let title = add_title(commands, handle, "记牌器", 13.0, TEXT, assets);
    commands.entity(title).insert(Pickable::IGNORE);
    for cells in rows {
        let row = spawn_node(
            commands,
            panel,
            Node {
                width: percent(100),
                column_gap: px(3.0),
                ..default()
            },
            None,
        );
        for cell in cells {
            let slot = spawn_node(
                commands,
                row,
                Node {
                    flex_basis: px(0),
                    flex_grow: 1.0,
                    min_width: px(0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(2.0),
                    ..default()
                },
                None,
            );
            commands.entity(slot).insert(Pickable::IGNORE);
            if let Some(cell) = cell {
                let mut image = ImageNode::new(assets.playing_cards.face(cell.face));
                if state.single_deck {
                    // 单副牌只显示牌角或王冠，用明暗区分牌是否还在对手手中。
                    image.rect = Some(match cell.face {
                        CardFace::Suited { .. } => Rect::new(6.0, 6.0, 35.0, 62.0),
                        CardFace::SmallJoker | CardFace::BigJoker => {
                            Rect::new(31.0, 45.0, 109.0, 145.0)
                        }
                    });
                    image.color = if cell.remaining == 0 {
                        Color::WHITE.with_alpha(0.20)
                    } else {
                        Color::WHITE.mix(&cell.color, 0.30)
                    };
                }
                commands.child(
                    slot,
                    (
                        Node {
                            width: percent(100),
                            aspect_ratio: Some(48.0 / 65.0),
                            border_radius: BorderRadius::all(px(if state.single_deck {
                                2.0
                            } else {
                                0.0
                            })),
                            ..default()
                        },
                        image,
                        Pickable::IGNORE,
                    ),
                );
                if state.single_deck {
                    continue;
                }
                let number = add_text(
                    commands,
                    slot,
                    cell.remaining.to_string(),
                    15.0,
                    if cell.remaining == 0 {
                        MUTED.with_alpha(0.4)
                    } else {
                        cell.color
                    },
                    assets,
                );
                commands.entity(number).insert(Pickable::IGNORE);
            }
        }
    }
}
