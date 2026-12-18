use super::{PlayEffectKind, SequenceEffectCard, add_sequence_play_decoration};
use crate::app::presentation::{SeatSide, TrickCardLayout};
use crate::app::runtime::{CardFace, UiAssets};
use bevy::picking::Pickable;
use bevy::prelude::*;
use leocard_ui::{UiComposer, spawn_node};

/// 座位旁的出牌组，跨行延续同一段飞牌动画，特效只挂在最后一行。
pub(crate) struct TrickCardRows {
    pub layout: TrickCardLayout,
    pub per_row: usize,
    pub row_gap: f32,
    pub tint: Color,
    pub effect: Option<PlayEffectKind>,
}

impl TrickCardRows {
    pub fn render<C: Copy + Into<CardFace>>(
        &self,
        commands: &mut UiComposer,
        area: Entity,
        side: SeatSide,
        cards: &[C],
        assets: &UiAssets,
        decorate: impl Fn(&mut UiComposer, Entity, C),
    ) {
        // 快速跟牌时，静态牌组不能继承上一段飞牌还没走完的位移和缩放。
        let column = commands.keyed_child(
            area,
            if self.effect.is_some() {
                "trick:sequence"
            } else {
                "trick:static"
            },
            (
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    top: percent(50),
                    width: percent(100),
                    flex_direction: FlexDirection::Column,
                    align_items: match side {
                        SeatSide::Left => AlignItems::FlexStart,
                        SeatSide::Top => AlignItems::Center,
                        SeatSide::Right => AlignItems::FlexEnd,
                    },
                    ..default()
                },
                UiTransform::from_translation(Val2::new(px(0), percent(-50))),
                Pickable::IGNORE,
            ),
        );
        let layout = &self.layout;
        let per_row = self.per_row;
        let effect = self.effect;
        let (width, height, reveal) = (layout.width, layout.height, layout.reveal);
        for (row_index, chunk) in cards.chunks(per_row).enumerate() {
            let row_width = layout.row_width(chunk.len());
            let row = spawn_node(
                commands,
                column,
                Node {
                    width: px(row_width),
                    height: px(height),
                    margin: UiRect::top(px(if row_index == 0 { 0.0 } else { self.row_gap })),
                    flex_shrink: 0.0,
                    ..default()
                },
                None,
            );
            for (index, card) in chunk.iter().copied().enumerate() {
                let image = commands.child(
                    row,
                    (
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(index as f32 * reveal),
                            width: px(width),
                            height: px(height),
                            border_radius: BorderRadius::all(px(4)),
                            ..default()
                        },
                        ImageNode::new(assets.playing_cards.face(card)).with_color(
                            if effect.is_some() {
                                Color::NONE
                            } else {
                                self.tint
                            },
                        ),
                        ZIndex(index as i32),
                        Pickable::IGNORE,
                    ),
                );
                if effect.is_some() {
                    commands.entity(image).insert((
                        SequenceEffectCard {
                            index: row_index * per_row + index,
                        },
                        UiTransform::IDENTITY,
                        Visibility::Hidden,
                    ));
                }
                decorate(commands, image, card);
            }
            if let Some(kind) = effect
                && (row_index + 1) * per_row >= cards.len()
            {
                add_sequence_play_decoration(commands, row, row_width, kind, assets);
            }
        }
    }
}
