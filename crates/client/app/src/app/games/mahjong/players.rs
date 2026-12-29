use super::layout::MahjongLayout as Layout;
use super::spectator::TableView;
use super::tiles::{MahjongHandTile, mahjong_deal_spec, mahjong_draw_spec};
use super::{
    ActiveMahjongClaimPresentation, MAHJONG_REMOTE_DRAW_GAP, MAHJONG_REMOTE_MELD_WIDTH,
    MahjongAssets, MahjongClaimHandShift, MahjongDiscardRiverTile, MahjongDisplayedHand,
    MahjongMeldPresentation, MahjongOwnDiscardAnimation, MahjongRemoteDiscardAnimation,
    MahjongRemoteHandShift, MahjongTileHighlight, MahjongTileMaterial, MahjongTileRestRotation,
    MahjongTileSize, MahjongTileVisual, MahjongWinningHand, MahjongWinningHandVisual,
    add_mahjong_response_indicator, add_mahjong_tile_material, apply_mahjong_winning_hand_visual,
    mahjong_claim_hand_shift_x, mahjong_own_row_left, mahjong_remote_tile_advance,
    mahjong_win_tile_cues, mahjong_winning_hand_progress, mark_mahjong_win_tile,
    render_mahjong_meld, render_remote_discard_river_tile,
};
use crate::app::presentation::mahjong::{own_overlay, world_layout};
use crate::app::presentation::{
    DANGER, GameSummaryAnimation, MUTED, PlayerMenuProfile, PlayerPortraitSpec, TEXT, TableSeat,
    TableSeatAnchors, TableSeats, add_player_portrait, add_text, attach_start_game_seat_transition,
};
use crate::app::runtime::{AvatarImages, UiAssets};
use bevy::picking::Pickable;
use bevy::prelude::*;
use leocard_game_common::PlayerId;
use leocard_mahjong::MahjongTile;
use leocard_platform::is_mobile;
use leocard_protocol::{MahjongHandResultView, MahjongPhaseView, MahjongPlayerView};
use leocard_ui::{UiComposer, spawn_node};
use std::f32::consts;

pub(super) struct MahjongPlayerPanelVisuals<'a> {
    pub own_seat: u8,
    pub interaction_menu_open: Option<PlayerId>,
    pub start_transition_active: bool,
    pub assets: &'a UiAssets,
    pub avatars: &'a AvatarImages,
}

pub(super) fn render_mahjong_player_panel(
    commands: &mut UiComposer,
    table: Entity,
    player: &MahjongPlayerView,
    visuals: MahjongPlayerPanelVisuals<'_>,
) -> Entity {
    let MahjongPlayerPanelVisuals {
        own_seat,
        interaction_menu_open,
        start_transition_active,
        assets,
        avatars,
    } = visuals;
    let seats = TableSeats::new(4);
    let relative = seats.relative(own_seat, player.seat.0);
    let seat = seats.seat(relative).mirrored();
    let position = seat.position(TableSeatAnchors {
        bottom: Vec2::new(20.0, 0.0),
        top: Vec2::new(920.0, 8.0),
        columns: Vec2::new(20.0, 1280.0 - 96.0 * 1.17 - 20.0),
        rows: &[184.0],
    });
    let own = matches!(seat, TableSeat::Bottom);
    let portrait = add_player_portrait(
        commands,
        table,
        Node {
            position_type: PositionType::Absolute,
            left: px(position.x),
            top: if own { Val::Auto } else { px(position.y) },
            bottom: if own {
                px(if is_mobile() {
                    Layout::own_row_height() + 30.0
                } else {
                    8.0
                })
            } else {
                Val::Auto
            },
            width: px(96.0 * 1.17),
            height: px(76.0 * 1.17 + 20.0),
            ..default()
        },
        PlayerPortraitSpec {
            player: player.player.id,
            profile: PlayerMenuProfile {
                name: &player.player.name,
                avatar: player.player.avatar.and_then(|id| avatars.remote.get(&id)),
                reference_points: player.player.reference_points,
                completed_games: player.player.completed_games,
                public_profile: &player.player.public_profile,
            },
            avatar_size: 52.0 * 1.17,
            auto_play: player.auto_play,
            menu_open: interaction_menu_open == Some(player.player.id),
            name_color: if player.dead_hand { DANGER } else { TEXT },
        },
        assets,
    );
    commands.entity(portrait.portrait).insert(ZIndex(40));
    attach_start_game_seat_transition(
        commands,
        portrait.portrait,
        player.player.id,
        start_transition_active,
    );
    let flower_count = spawn_node(
        commands,
        portrait.portrait,
        Node {
            position_type: PositionType::Absolute,
            top: px(76.0 * 1.17 + 2.0),
            width: percent(100),
            height: px(18),
            justify_content: JustifyContent::Center,
            ..default()
        },
        None,
    );
    commands.entity(flower_count).insert(Pickable::IGNORE);
    let label = add_text(
        commands,
        flower_count,
        if player.declared_ready {
            format!("报听 补花 {}", player.flowers.len())
        } else {
            format!("补花 {}", player.flowers.len())
        },
        13.0,
        MUTED,
        assets,
    );
    commands
        .entity(label)
        .insert((TextLayout::default().with_no_wrap(), Pickable::IGNORE));
    portrait.portrait
}

pub(super) struct MahjongPlayerTileVisuals<'a> {
    pub view: &'a TableView<'a>,
    pub ui_assets: &'a UiAssets,
    pub robbing_tile: Option<MahjongTile>,
    pub own_seat: u8,
    pub observed_count: u8,
    pub flower_replaced: bool,
    pub dealing: bool,
    pub winning_hand: Option<MahjongWinningHandVisual>,
    pub separate_last_concealed: bool,
    pub drawn_tile_falling: bool,
    pub animation: &'a GameSummaryAnimation,
    pub active_claim: Option<&'a ActiveMahjongClaimPresentation>,
    pub remote_discard: Option<&'a MahjongRemoteDiscardAnimation>,
    pub result: Option<&'a MahjongHandResultView>,
    pub game_assets: &'a MahjongAssets,
    pub materials: &'a mut Assets<MahjongTileMaterial>,
}

pub(super) fn render_mahjong_player_tiles(
    commands: &mut UiComposer,
    table: Entity,
    player: &MahjongPlayerView,
    visuals: MahjongPlayerTileVisuals<'_>,
) {
    let MahjongPlayerTileVisuals {
        view,
        ui_assets,
        robbing_tile,
        own_seat,
        observed_count,
        flower_replaced,
        dealing,
        winning_hand,
        separate_last_concealed,
        drawn_tile_falling,
        animation,
        active_claim,
        remote_discard,
        result,
        game_assets,
        materials,
    } = visuals;
    let (winning_hand_start, win_reveal_duration) = winning_hand
        .map(|visual| (visual.start, visual.reveal_duration))
        .unwrap_or_default();
    let winning_hand = winning_hand.is_some();
    let spectator_hand = view.hand(player);
    let face_up = winning_hand || (view.show_hands && spectator_hand.is_some());
    let face_down = player.declared_ready && !face_up;
    let relative = (player.seat.0 + 4 - own_seat) % 4;
    let remote_discard =
        remote_discard.filter(|active| active.player == player.player.id && relative != 0);
    let separate_last_concealed = robbing_tile.is_some()
        || remote_discard
            .map(|active| active.from_drawn)
            .unwrap_or(separate_last_concealed);
    if relative == 0 && player.melds.is_empty() {
        return;
    }
    let (left, top, bottom, width, height, rotation) = if relative == 0 {
        (
            mahjong_own_row_left(
                player.melds.len(),
                usize::from(player.concealed_count)
                    .saturating_sub(usize::from(separate_last_concealed)),
            ),
            None,
            Some(Layout::own_bottom()),
            Layout::own_row_width(),
            Layout::own_row_height(),
            0.0,
        )
    } else {
        let world = match relative {
            1 => Vec2::new(12.625, -2.2402),
            2 => Vec2::new(1.61, 11.395),
            _ => Vec2::new(-12.627, 2.0753),
        };
        let width = 450.0;
        let height = Layout::REMOTE_HEIGHT;
        let rotation = -f32::from(relative) * consts::FRAC_PI_2;
        let footprint_height = if face_down || view.show_hands {
            Layout::MINI_HEIGHT
        } else if relative == 2 {
            8.96
        } else {
            10.4
        };
        let center = world_layout(world)
            - Rot2::radians(rotation) * Vec2::new(0.0, (height - footprint_height) * 0.5);
        (
            center.x - width * 0.5,
            Some(center.y - height * 0.5),
            None,
            width,
            height,
            rotation,
        )
    };
    let parent = if relative == 0 {
        own_overlay(commands, table)
    } else {
        table
    };
    let group = spawn_node(
        commands,
        parent,
        Node {
            position_type: PositionType::Absolute,
            left: px(left),
            top: top.map_or(Val::Auto, px),
            bottom: bottom.map_or(Val::Auto, px),
            width: px(width),
            height: px(height),
            align_items: AlignItems::FlexEnd,
            justify_content: if relative == 0 {
                JustifyContent::FlexStart
            } else {
                JustifyContent::Center
            },
            flex_direction: FlexDirection::Row,
            column_gap: px(0),
            ..default()
        },
        None,
    );
    let mut transform = UiTransform::from_rotation(Rot2::radians(rotation));
    if winning_hand {
        apply_mahjong_winning_hand_visual(
            &mut transform,
            relative,
            rotation,
            mahjong_winning_hand_progress(
                animation.elapsed,
                win_reveal_duration,
                winning_hand_start,
            ),
        );
        commands.entity(group).insert(MahjongWinningHand {
            relative,
            base_rotation: rotation,
            reveal_duration: win_reveal_duration,
            start: winning_hand_start,
        });
    }
    commands
        .entity(group)
        .insert((transform, ZIndex(if winning_hand { 100 } else { 8 })));

    let staged_claim = active_claim.filter(|claim| claim.source.is_some());
    let mut meld_index = 20;
    for (number, meld) in player.melds.iter().enumerate() {
        render_mahjong_meld(
            commands,
            group,
            meld,
            &mut meld_index,
            MahjongMeldPresentation {
                view,
                spectator_kind: spectator_hand
                    .and_then(|hand| hand.melds.get(number))
                    .map(|meld| meld.tile()),
                relative,
                claim: staged_claim.filter(|_| number + 1 == player.melds.len()),
            },
            game_assets,
            materials,
        );
    }
    if relative != 0 && !player.melds.is_empty() {
        let gap = spawn_node(
            commands,
            group,
            Node {
                width: px(Layout::REMOTE_HAND_GAP),
                min_width: px(Layout::REMOTE_HAND_GAP),
                height: px(1),
                ..default()
            },
            None,
        );
        commands.entity(gap).insert(Pickable::IGNORE);
    }

    if relative != 0 {
        let concealed = spawn_node(
            commands,
            group,
            Node {
                height: px(height),
                align_items: AlignItems::FlexEnd,
                flex_direction: FlexDirection::Row,
                flex_shrink: 0.0,
                overflow: Overflow::visible(),
                ..default()
            },
            None,
        );
        if let Some(claim) = active_claim.filter(|claim| claim.shift_hand) {
            let distance = if player.melds.len() == 1 {
                MAHJONG_REMOTE_MELD_WIDTH + Layout::REMOTE_HAND_GAP
            } else {
                MAHJONG_REMOTE_MELD_WIDTH
            };
            commands.entity(concealed).insert((
                MahjongClaimHandShift {
                    player: player.player.id,
                    distance,
                },
                UiTransform::from_translation(Val2::px(
                    mahjong_claim_hand_shift_x(claim.elapsed, distance),
                    0.0,
                )),
            ));
        }
        // The drawn tile sits outside the centered row. A discard from the hand
        // replaces its slot with that tile, so this width stays constant.
        let concealed_count = usize::from(player.concealed_count);
        let regular_count = concealed_count.saturating_sub(usize::from(
            separate_last_concealed && remote_discard.is_none(),
        ));
        let standing_size = match relative {
            1 | 3 => MahjongTileSize::HiddenSide,
            _ => MahjongTileSize::HiddenOpposite,
        };
        let hidden_size = if face_down {
            MahjongTileSize::Mini
        } else {
            standing_size
        };
        let spectator_tiles = spectator_hand.map(|hand| {
            MahjongDisplayedHand::spectator(
                hand,
                separate_last_concealed && remote_discard.is_none(),
            )
        });
        let advance = mahjong_remote_tile_advance(relative, face_down || face_up);
        let drawn_left = regular_count as f32 * advance + MAHJONG_REMOTE_DRAW_GAP;
        let discarded_index = regular_count / 2;
        if let Some(active) = remote_discard {
            let left = if active.from_drawn {
                drawn_left
            } else {
                let slot = spectator_tiles
                    .as_ref()
                    .filter(|_| view.show_hands)
                    .map_or(discarded_index, |hand| {
                        hand.regular.partition_point(|tile| *tile < active.tile)
                    });
                slot as f32 * advance
            };
            active.render_source(commands, concealed, left);
        }
        let revealed = player
            .revealed_hand
            .as_ref()
            .filter(|_| !face_down)
            .map(|tiles| {
                let winner = result.and_then(|result| {
                    result
                        .winners
                        .iter()
                        .find(|winner| winner.player == player.player.id)
                });
                MahjongDisplayedHand::new(tiles, winner)
            });
        if let Some(displayed) = spectator_tiles
            .as_ref()
            .filter(|_| view.show_hands)
            .or(revealed.as_ref())
        {
            let regular_len = displayed.regular.len();
            for (index, tile) in displayed
                .regular
                .iter()
                .copied()
                .chain(displayed.drawn)
                .enumerate()
            {
                if index == regular_len && !view.show_hands {
                    spawn_node(
                        commands,
                        concealed,
                        Node {
                            width: px(MAHJONG_REMOTE_DRAW_GAP),
                            min_width: px(MAHJONG_REMOTE_DRAW_GAP),
                            height: px(1),
                            ..default()
                        },
                        None,
                    );
                }
                let cues = result.map(|result| {
                    mahjong_win_tile_cues(result, |winner| {
                        winner.winning_tile == tile
                            && (winner.from == Some(player.player.id)
                                || (winner.from.is_none() && winner.player == player.player.id))
                    })
                });
                let entity = add_mahjong_tile_material(
                    commands,
                    concealed,
                    MahjongTileVisual {
                        elevation: 0.0,
                        kind: Some(tile.kind()),
                        size: if face_up {
                            MahjongTileSize::Mini
                        } else {
                            standing_size
                        },
                        index,
                        highlight: view.highlight(tile.kind()),
                        deal: if drawn_tile_falling && index == regular_len {
                            Some(mahjong_draw_spec(relative))
                        } else {
                            (dealing
                                && (index >= usize::from(observed_count)
                                    || (flower_replaced && index + 1 == concealed_count)))
                                .then(|| {
                                    mahjong_deal_spec(
                                        relative,
                                        index,
                                        concealed_count,
                                        if is_mobile() {
                                            mahjong_remote_tile_advance(relative, face_up)
                                        } else {
                                            24.0
                                        },
                                    )
                                })
                        },
                        relative,
                    },
                    game_assets,
                    materials,
                );
                if view.show_hands {
                    MahjongHandTile::attach(commands, entity, view, tile, index);
                    if index == regular_len {
                        position_drawn_tile(commands, entity, drawn_left, 0.0);
                    }
                }
                if robbing_tile == Some(tile) {
                    add_mahjong_response_indicator(
                        commands,
                        entity,
                        if matches!(relative, 1 | 3) {
                            if is_mobile() {
                                Vec2::new(46.0, 62.0)
                            } else {
                                Vec2::new(34.0, 46.0)
                            }
                        } else {
                            if is_mobile() {
                                Vec2::new(42.0, 57.0)
                            } else {
                                Vec2::new(31.0, 42.0)
                            }
                        },
                        rotation,
                        true,
                        ui_assets,
                    );
                }
                if let (Some(result), Some(cues)) = (result, cues) {
                    mark_mahjong_win_tile(
                        commands,
                        entity,
                        result,
                        cues,
                        winning_hand.then_some(winning_hand_start),
                    );
                }
            }
        } else {
            for index in 0..regular_count {
                let entity = add_mahjong_tile_material(
                    commands,
                    concealed,
                    MahjongTileVisual {
                        elevation: 0.0,
                        kind: None,
                        size: hidden_size,
                        index,
                        highlight: view.highlight(
                            spectator_tiles
                                .as_ref()
                                .and_then(|hand| hand.regular.get(index))
                                .map(|tile| tile.kind()),
                        ),
                        deal: (dealing
                            && (index >= usize::from(observed_count)
                                || (flower_replaced && index + 1 == concealed_count)))
                            .then(|| {
                                mahjong_deal_spec(
                                    relative,
                                    index,
                                    concealed_count,
                                    if is_mobile() {
                                        mahjong_remote_tile_advance(relative, winning_hand)
                                    } else {
                                        24.0
                                    },
                                )
                            }),
                        relative,
                    },
                    game_assets,
                    materials,
                );
                if let Some(active) = remote_discard.filter(|active| !active.from_drawn) {
                    let start_x = if index == regular_count - 1 {
                        advance + MAHJONG_REMOTE_DRAW_GAP
                    } else if index >= discarded_index {
                        advance
                    } else {
                        0.0
                    };
                    if start_x > 0.0 {
                        commands.entity(entity).insert((
                            MahjongRemoteHandShift {
                                discard_index: active.discard_index,
                                start_x,
                                end_x: 0.0,
                            },
                            active.hand_shift_transform(start_x, 0.0),
                        ));
                    }
                }
            }
            if regular_count > 0 && separate_last_concealed && remote_discard.is_none() {
                let entity = add_mahjong_tile_material(
                    commands,
                    concealed,
                    MahjongTileVisual {
                        elevation: 0.0,
                        kind: robbing_tile.map(|tile| tile.kind()),
                        size: if robbing_tile.is_some() {
                            MahjongTileSize::River
                        } else {
                            standing_size
                        },
                        index: regular_count,
                        highlight: view.highlight(
                            robbing_tile
                                .or_else(|| spectator_tiles.as_ref().and_then(|hand| hand.drawn))
                                .map(|tile| tile.kind()),
                        ),
                        deal: drawn_tile_falling.then(|| mahjong_draw_spec(relative)),
                        relative,
                    },
                    game_assets,
                    materials,
                );
                let tile_bottom = if face_down && robbing_tile.is_none() {
                    (Layout::MINI_HEIGHT - standing_size.dimensions().1) * 0.5
                } else {
                    0.0
                };
                position_drawn_tile(commands, entity, drawn_left, tile_bottom);
                if robbing_tile.is_some() {
                    add_mahjong_response_indicator(
                        commands,
                        entity,
                        Vec2::new(Layout::RIVER_WIDTH, Layout::RIVER_HEIGHT),
                        rotation,
                        true,
                        ui_assets,
                    );
                }
            }
        }
    }
}

fn position_drawn_tile(commands: &mut UiComposer, entity: Entity, left: f32, bottom: f32) {
    commands
        .entity(entity)
        .entry::<Node>()
        .and_modify(move |mut node| {
            node.position_type = PositionType::Absolute;
            node.left = px(left);
            node.bottom = px(bottom);
            node.margin = UiRect::ZERO;
        });
}

pub(super) struct MahjongDiscardRiverVisuals<'a> {
    pub ui_assets: &'a UiAssets,
    pub response_tile: Option<MahjongTile>,
    pub discard_animation: Option<&'a MahjongOwnDiscardAnimation>,
    pub remote_discard: Option<&'a MahjongRemoteDiscardAnimation>,
}

pub(super) fn render_discard_rivers(
    commands: &mut UiComposer,
    table: Entity,
    view: &TableView<'_>,
    own_seat: u8,
    animations: MahjongDiscardRiverVisuals<'_>,
    assets: &MahjongAssets,
    materials: &mut Assets<MahjongTileMaterial>,
) {
    let game = view.game;
    let MahjongDiscardRiverVisuals {
        ui_assets,
        response_tile,
        discard_animation,
        remote_discard,
    } = animations;
    let result = match &game.phase {
        MahjongPhaseView::Finished { result } => Some(result),
        _ => None,
    };
    for player in &game.players {
        let relative = (player.seat.0 + 4 - own_seat) % 4;
        let origin = Layout::river_origin(relative);
        let (left, top) = (origin.x, origin.y);
        let rotation = match relative {
            0 => 0.0,
            1 => -consts::FRAC_PI_2,
            2 => consts::PI,
            _ => consts::FRAC_PI_2,
        };
        let river = spawn_node(
            commands,
            table,
            Node {
                position_type: PositionType::Absolute,
                left: px(left),
                top: px(top),
                width: px(Layout::RIVER_ROWS_WIDTH),
                height: px(Layout::RIVER_ROWS_HEIGHT),
                align_content: AlignContent::FlexStart,
                flex_direction: FlexDirection::Row,
                flex_wrap: FlexWrap::Wrap,
                row_gap: px(Layout::RIVER_STEP - Layout::RIVER_WIDTH),
                overflow: Overflow::visible(),
                ..default()
            },
            None,
        );
        commands.entity(river).insert((
            UiTransform::from_rotation(Rot2::radians(rotation)),
            ZIndex(5),
        ));
        for (river_index, (index, discard)) in game
            .discards
            .iter()
            .enumerate()
            .filter(|(_, discard)| {
                discard.player == player.player.id && discard.claimed_by.is_none()
            })
            .enumerate()
        {
            let cues = result.map(|result| {
                mahjong_win_tile_cues(result, |winner| {
                    winner.from == Some(player.player.id) && winner.winning_tile == discard.tile
                })
            });
            let entity = add_mahjong_tile_material(
                commands,
                river,
                MahjongTileVisual {
                    elevation: 0.0,
                    kind: Some(discard.tile.kind()),
                    size: MahjongTileSize::River,
                    index: river_index,
                    highlight: if cues.as_ref().is_some_and(|cues| !cues.is_empty()) {
                        MahjongTileHighlight::Red
                    } else {
                        view.highlight(discard.tile.kind())
                    },
                    deal: None,
                    relative,
                },
                assets,
                materials,
            );
            let rest_rotation = Layout::river_tile_rotation(discard.tile, relative);
            commands.entity(entity).insert((
                UiTransform::from_rotation(Rot2::radians(rest_rotation)),
                MahjongTileRestRotation(rest_rotation),
            ));
            if response_tile == Some(discard.tile) {
                add_mahjong_response_indicator(
                    commands,
                    entity,
                    Vec2::new(Layout::RIVER_WIDTH, Layout::RIVER_HEIGHT),
                    rotation,
                    true,
                    ui_assets,
                );
            }
            if discard_animation.is_some_and(|animation| animation.discard_index == index) {
                commands
                    .entity(entity)
                    .insert((MahjongDiscardRiverTile(index), Visibility::Hidden));
            }
            if relative != 0 {
                render_remote_discard_river_tile(
                    commands,
                    entity,
                    index,
                    discard.tile,
                    rest_rotation,
                    remote_discard,
                );
            }
            if let (Some(result), Some(cues)) = (result, cues) {
                mark_mahjong_win_tile(commands, entity, result, cues, None);
            }
        }
    }
}
