use super::super::super::MahjongWinEffectTier;
use super::common::mahjong_win_effect_elapsed;
use crate::app::presentation::mahjong::{MahjongWinSkinArt, REFERENCE_DESIGN_HEIGHT};
use crate::app::presentation::{DESIGN_WIDTH, GameSummaryAnimation, ease_out_cubic};
use bevy::picking::Pickable;
use bevy::prelude::*;
use leocard_protocol::MahjongWinSkinId;
use leocard_ui::UiComposer;

pub(super) struct WinSkinPlayback<'a> {
    pub art: &'a MahjongWinSkinArt,
    pub id: MahjongWinSkinId,
    pub tier: MahjongWinEffectTier,
    pub reveal_duration: f32,
    pub seat_position: Vec2,
    pub solo: bool,
    pub self_draw: bool,
}

#[derive(Clone, Copy)]
enum Layer {
    Field,
    Particles,
    Glyph,
}

#[derive(Component)]
pub(crate) struct MahjongWinSkinLayer {
    id: MahjongWinSkinId,
    tier: MahjongWinEffectTier,
    reveal_duration: f32,
    layer: Layer,
    motion_scale: f32,
}

impl WinSkinPlayback<'_> {
    pub(super) fn spawn(&self, commands: &mut UiComposer, overlay: Entity) {
        let (center, width, glyph_height) = if self.solo {
            (
                Vec2::new(DESIGN_WIDTH * 0.5, REFERENCE_DESIGN_HEIGHT * 0.46),
                990.0,
                if self.self_draw { 202.0 } else { 265.0 },
            )
        } else {
            (
                self.seat_position,
                320.0,
                if self.self_draw { 66.0 } else { 92.0 },
            )
        };
        let field_size = Vec2::new(width, width * (400.0 / 1152.0));
        let (glyph, glyph_size) = if self.self_draw {
            (
                &self.art.self_draw,
                Vec2::new(glyph_height * (576.0 / 298.0), glyph_height),
            )
        } else {
            (&self.art.win, Vec2::splat(glyph_height))
        };
        for (depth, (layer, texture, size)) in [
            (Layer::Field, &self.art.field, field_size),
            (Layer::Particles, &self.art.particles, field_size),
            (Layer::Glyph, glyph, glyph_size),
        ]
        .into_iter()
        .enumerate()
        {
            let start = center - size * 0.5;
            commands.child(
                overlay,
                (
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(start.x),
                        top: px(start.y),
                        width: px(size.x),
                        height: px(size.y),
                        ..default()
                    },
                    ImageNode::new(texture.clone()),
                    Visibility::Hidden,
                    ZIndex(94 + depth as i32),
                    Pickable::IGNORE,
                    MahjongWinSkinLayer {
                        id: self.id,
                        tier: self.tier,
                        reveal_duration: self.reveal_duration,
                        layer,
                        motion_scale: width / 990.0,
                    },
                ),
            );
        }
    }
}

impl MahjongWinSkinLayer {
    fn pose(&self, progress: f32) -> (UiTransform, f32) {
        let (offset, scale, angle, alpha) = match self.layer {
            Layer::Field => {
                let arrival = ease_out_cubic((progress / 0.36).min(1.0));
                let remaining = 1.0 - arrival;
                let (offset, scale, angle) = match self.id {
                    MahjongWinSkinId::Sakura => (
                        Vec2::new(-84.0, 14.0) * remaining,
                        Vec2::splat(0.9 + 0.1 * arrival),
                        -0.07 * remaining,
                    ),
                    MahjongWinSkinId::Moon => (
                        Vec2::new(0.0, 48.0 * remaining),
                        Vec2::new(0.66 + 0.34 * arrival, 0.92 + 0.08 * arrival),
                        0.0,
                    ),
                    MahjongWinSkinId::Thunder => (
                        Vec2::new(-64.0, 25.0) * remaining,
                        Vec2::new(0.24 + 0.76 * arrival, 0.82 + 0.18 * arrival),
                        0.04 * remaining,
                    ),
                    MahjongWinSkinId::Default => (Vec2::ZERO, Vec2::ONE, 0.0),
                };
                let alpha = (progress / 0.18).min(1.0) * ((1.0 - progress) / 0.29).min(1.0);
                (offset, scale, angle, alpha)
            }
            Layer::Particles => {
                let travel = ease_out_cubic(progress);
                let direction = match self.id {
                    MahjongWinSkinId::Sakura => Vec2::new(74.0, 37.0),
                    MahjongWinSkinId::Moon => Vec2::new(4.0, -51.0),
                    MahjongWinSkinId::Thunder => Vec2::new(56.0, -31.0),
                    MahjongWinSkinId::Default => Vec2::ZERO,
                };
                let alpha =
                    ((progress - 0.13) / 0.20).clamp(0.0, 1.0) * ((1.0 - progress) / 0.44).min(1.0);
                (
                    direction * travel,
                    Vec2::splat(0.82 + 0.26 * travel),
                    0.0,
                    alpha,
                )
            }
            Layer::Glyph => {
                let arrive = ease_out_cubic(((progress - 0.10) / 0.32).clamp(0.0, 1.0));
                let alpha =
                    ((progress - 0.10) / 0.15).clamp(0.0, 1.0) * ((1.0 - progress) / 0.25).min(1.0);
                (
                    Vec2::new(0.0, (1.0 - arrive) * 11.0),
                    Vec2::splat(1.0 + 0.24 * (1.0 - arrive)),
                    0.0,
                    alpha,
                )
            }
        };
        let offset = offset * self.motion_scale;
        (
            UiTransform {
                translation: Val2::px(offset.x, offset.y),
                rotation: Rot2::radians(angle),
                scale,
            },
            alpha,
        )
    }
}

pub(crate) fn animate_mahjong_win_skins(
    summary: Res<GameSummaryAnimation>,
    mut layers: Query<(
        &MahjongWinSkinLayer,
        &mut UiTransform,
        &mut ImageNode,
        &mut Visibility,
    )>,
) {
    for (layer, mut transform, mut image, mut visibility) in &mut layers {
        let Some(elapsed) =
            mahjong_win_effect_elapsed(summary.elapsed, layer.reveal_duration, layer.tier)
        else {
            if *visibility != Visibility::Hidden {
                *visibility = Visibility::Hidden;
            }
            continue;
        };
        let (pose, alpha) = layer.pose(elapsed / layer.tier.duration());
        *transform = pose;
        image.color = Color::WHITE.with_alpha(alpha);
        if *visibility != Visibility::Visible {
            *visibility = Visibility::Visible;
        }
    }
}
