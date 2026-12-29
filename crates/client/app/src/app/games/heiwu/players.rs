use super::play::SIDE_WIDTH;
use super::table::HeiwuTable;
use crate::app::games::GameTableContext;
use crate::app::presentation::{
    ACCENT, MUTED, PlayerMenuProfile, PlayerPortraitSpec, SeatSide, TEXT, TRICK_AVATAR_SIZE,
    TRICK_PORTRAIT_WIDTH, TableSeat, TableSeats, TrickSeatLayout, TurnBorderAnimationKey,
    add_hand_count, add_play_effect_overlay, add_player_portrait, add_player_role_badge,
    add_player_role_badge_row, add_text, add_turn_border_trace_with_radius,
    attach_start_game_seat_transition,
};
use bevy::picking::Pickable;
use bevy::prelude::*;
use leocard_protocol::{GameKind, HeiwuPlayerView};
use leocard_ui::{UiComposer, spawn_node};

pub(super) fn profile<'a>(
    view: &'a HeiwuPlayerView,
    context: &'a GameTableContext<'_>,
) -> PlayerMenuProfile<'a> {
    let player = &view.player;
    PlayerMenuProfile {
        name: &player.name,
        avatar: if context.client.0.model().you() == Some(player.id) {
            context.avatars.local.as_ref()
        } else {
            player.avatar.and_then(|id| context.avatars.remote.get(&id))
        },
        reference_points: player.reference_points,
        completed_games: player.completed_games,
        public_profile: &player.public_profile,
    }
}

impl HeiwuTable<'_> {
    pub fn players(&mut self, commands: &mut UiComposer, table: Entity, hand: Entity, intro: bool) {
        let game = self.game;
        let count = game.rules.players();
        let seats = TableSeats::new(count);
        let own = game
            .players
            .iter()
            .find(|view| view.player.id == game.you)
            .map_or(0, |view| view.seat.0);
        let playing = !intro && game.result.is_none();
        for view in &game.players {
            let relative = seats.relative(own, view.seat.0);
            let seat = seats.seat(relative);
            let side = seat.side();
            let local = matches!(seat, TableSeat::Bottom);
            let slot = if local {
                hand
            } else {
                TrickSeatLayout::new(relative, count, SIDE_WIDTH).spawn(commands, table)
            };
            if playing && matches!(side, SeatSide::Right) {
                self.play_area(commands, slot, view, side);
            }
            self.portrait(commands, slot, view, local, intro);
            if playing && !matches!(side, SeatSide::Right) {
                let parent = if local {
                    self.local_play_area(commands, table)
                } else {
                    slot
                };
                self.play_area(commands, parent, view, side);
            }
            if playing
                && !self.state.history.showing()
                && let Some(effect) = self.effects.active.as_ref().filter(|effect| {
                    effect.match_id == game.match_id
                        && effect.player == view.player.id
                        && effect.kind.is_bomb()
                })
            {
                let source = match seat {
                    TableSeat::Bottom => Vec2::new(0.0, 160.0),
                    TableSeat::Top => Vec2::new(0.0, -85.0),
                    TableSeat::Left(_) => Vec2::new(-380.0, 0.0),
                    TableSeat::Right(_) => Vec2::new(380.0, 0.0),
                };
                add_play_effect_overlay(
                    commands,
                    table,
                    table,
                    effect.kind,
                    source,
                    self.context.assets,
                );
            }
        }
    }

    fn portrait(
        &mut self,
        commands: &mut UiComposer,
        parent: Entity,
        view: &HeiwuPlayerView,
        local: bool,
        intro: bool,
    ) {
        let game = self.game;
        let assets = self.context.assets;
        let player = &view.player;
        let mut node = Node {
            width: px(TRICK_PORTRAIT_WIDTH),
            height: px(76.0 * 1.17 + 27.0),
            flex_shrink: 0.0,
            ..default()
        };
        if local {
            node.position_type = PositionType::Absolute;
            node.left = px(12);
            node.bottom = px(16);
        }
        let portrait = add_player_portrait(
            commands,
            parent,
            node,
            PlayerPortraitSpec {
                player: player.id,
                profile: profile(view, &self.context),
                avatar_size: TRICK_AVATAR_SIZE,
                menu_open: self.context.social.interaction_menu_open == Some(player.id),
                auto_play: view.auto_play,
                name_color: if local { ACCENT } else { TEXT },
            },
            assets,
        );
        attach_start_game_seat_transition(commands, portrait.portrait, player.id, intro);
        if intro {
            return;
        }
        if game.current_player == Some(player.id) && game.result.is_none() {
            add_turn_border_trace_with_radius(
                commands,
                portrait.avatar_ring,
                self.context.turn_border_materials,
                TurnBorderAnimationKey::new(GameKind::Heiwu, game.match_id, player.id),
                TRICK_AVATAR_SIZE * 0.2,
                TRICK_AVATAR_SIZE,
            );
        }
        let role = match (
            player.id == game.dealer,
            game.visible_black_five == Some(player.id),
        ) {
            (true, true) => Some("独庄"),
            (true, false) => Some("庄"),
            (false, true) => Some("黑五"),
            _ => None,
        };
        if let Some(role) = role {
            let badges = add_player_role_badge_row(commands, portrait.avatar_ring);
            add_player_role_badge(commands, badges, role, assets);
        }
        let status = spawn_node(
            commands,
            portrait.portrait,
            Node {
                height: px(24),
                align_items: AlignItems::Center,
                column_gap: px(4),
                ..default()
            },
            None,
        );
        commands.entity(status).insert(Pickable::IGNORE);
        match view.remaining {
            0 => {
                add_text(commands, status, "已出完", 14.0, MUTED, assets);
            }
            1 => {
                add_text(commands, status, "报单", 16.0, ACCENT, assets);
            }
            count => add_hand_count(commands, status, u16::from(count), assets),
        }
    }
}
