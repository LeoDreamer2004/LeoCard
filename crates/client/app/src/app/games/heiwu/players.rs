use super::cards;
use crate::app::games::GameTableContext;
use crate::app::presentation::{
    ACCENT, MUTED, PlayerMenuProfile, PlayerPortraitSpec, SeatSide, TEXT, TRICK_AVATAR_SIZE,
    TRICK_PORTRAIT_WIDTH, TrickSeatLayout, TurnBorderAnimationKey, add_hand_count,
    add_player_portrait, add_player_role_badge, add_player_role_badge_row, add_text,
    add_turn_border_trace_with_radius, attach_start_game_seat_transition, game_side_control_scale,
};
use bevy::prelude::*;
use leocard_heiwu::HeiwuAction;
use leocard_platform::is_mobile;
use leocard_protocol::{GameKind, HeiwuPlayerView, HeiwuSnapshot};
use leocard_ui::{UiComposer, spawn_node};

const PLAY_WIDTH: f32 = 246.0;

pub(super) fn render(
    commands: &mut UiComposer,
    table: Entity,
    hand_area: Entity,
    game: &HeiwuSnapshot,
    context: &mut GameTableContext<'_>,
) {
    let seats = game.rules.players();
    let own_seat = game
        .players
        .iter()
        .find(|view| view.player.id == game.you)
        .map_or(0, |view| view.seat.0);
    let avatar_size = TRICK_AVATAR_SIZE * game_side_control_scale();
    let portrait_width = TRICK_PORTRAIT_WIDTH * game_side_control_scale();
    let intro = context.transition.is_active_for(game.match_id);
    for view in &game.players {
        let player = &view.player;
        let relative = (view.seat.0 + seats - own_seat) % seats;
        let layout = TrickSeatLayout::new(
            relative,
            seats,
            PLAY_WIDTH + portrait_width - TRICK_PORTRAIT_WIDTH,
        );
        let side = layout.side;
        let slot = if relative == 0 {
            spawn_node(
                commands,
                hand_area,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(18),
                    bottom: px(22),
                    ..default()
                },
                None,
            )
        } else {
            layout.spawn(commands, table)
        };
        let show_play = !intro && game.result.is_none();
        if show_play && matches!(side, SeatSide::Right) {
            render_action(commands, slot, side, view, context);
        }
        if is_mobile() && relative != 0 && matches!(side, SeatSide::Top) {
            commands
                .entity(slot)
                .entry::<Node>()
                .and_modify(|mut node| {
                    node.left = percent(22);
                    node.right = percent(22);
                    node.flex_direction = FlexDirection::Row;
                });
        }
        let avatar = if context.client.0.model().you() == Some(player.id) {
            context.avatars.local.as_ref()
        } else {
            player.avatar.and_then(|id| context.avatars.remote.get(&id))
        };
        let portrait = add_player_portrait(
            commands,
            slot,
            Node {
                width: px(portrait_width),
                ..default()
            },
            PlayerPortraitSpec {
                player: player.id,
                profile: PlayerMenuProfile {
                    name: &player.name,
                    avatar,
                    reference_points: player.reference_points,
                    completed_games: player.completed_games,
                    game_profiles: &player.game_profiles,
                },
                avatar_size,
                menu_open: context.social.interaction_menu_open == Some(player.id),
                auto_play: view.auto_play,
                name_color: if relative == 0 { ACCENT } else { TEXT },
            },
            context.assets,
        );
        attach_start_game_seat_transition(commands, portrait.portrait, player.id, intro);
        if game.current_player == Some(player.id) && !intro {
            add_turn_border_trace_with_radius(
                commands,
                portrait.avatar_ring,
                context.turn_border_materials,
                TurnBorderAnimationKey::new(GameKind::Heiwu, game.match_id, player.id),
                avatar_size * 0.5,
                avatar_size,
            );
        }
        let dealer = player.id == game.dealer;
        let black_five = game.visible_black_five == Some(player.id);
        if dealer || black_five {
            let badges = add_player_role_badge_row(commands, portrait.avatar_ring);
            let label = match (dealer, black_five) {
                (true, true) => "独庄",
                (true, false) => "庄",
                _ => "黑五",
            };
            add_player_role_badge(commands, badges, label, context.assets);
        }
        let status = spawn_node(
            commands,
            portrait.portrait,
            Node {
                align_items: AlignItems::Center,
                column_gap: px(5),
                ..default()
            },
            None,
        );
        match view.remaining {
            0 => {
                add_text(
                    commands,
                    status,
                    "已出完",
                    14.0 * game_side_control_scale(),
                    MUTED,
                    context.assets,
                );
            }
            1 => {
                add_text(
                    commands,
                    status,
                    "报单",
                    15.0 * game_side_control_scale(),
                    ACCENT,
                    context.assets,
                );
            }
            count => add_hand_count(commands, status, u16::from(count), context.assets),
        }
        if show_play && !matches!(side, SeatSide::Right) {
            let play_parent = if relative == 0 {
                spawn_node(
                    commands,
                    table,
                    Node {
                        position_type: PositionType::Absolute,
                        left: percent(25),
                        right: percent(25),
                        bottom: px(10),
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    None,
                )
            } else {
                slot
            };
            render_action(commands, play_parent, side, view, context);
        }
    }
}

fn render_action(
    commands: &mut UiComposer,
    parent: Entity,
    side: SeatSide,
    view: &HeiwuPlayerView,
    context: &GameTableContext<'_>,
) {
    let row = spawn_node(
        commands,
        parent,
        Node {
            width: px(PLAY_WIDTH),
            flex_shrink: 0.0,
            align_items: AlignItems::Center,
            justify_content: match side {
                SeatSide::Left => JustifyContent::FlexStart,
                SeatSide::Top => JustifyContent::Center,
                SeatSide::Right => JustifyContent::FlexEnd,
            },
            ..default()
        },
        None,
    );
    match &view.trick_action {
        Some(HeiwuAction::Play(played)) => {
            cards::render_play(commands, row, played, PLAY_WIDTH, context.assets)
        }
        Some(HeiwuAction::Pass) => {
            add_text(
                commands,
                row,
                "不出",
                16.0 * game_side_control_scale(),
                MUTED,
                context.assets,
            );
        }
        None => {}
    }
}
