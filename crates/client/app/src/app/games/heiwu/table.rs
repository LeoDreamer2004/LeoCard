use super::actions::HeiwuUiAction;
use super::screen::{HeiwuUiState, can_act, can_select};
use super::{cards, counter, players, summary};
use crate::app::games::GameTableContext;
use crate::app::presentation::{
    ACCENT, CardTableSurface, PaperCardButtonTone, TableActionButton, TableButtonSkin,
    add_auto_play_overlay, add_text, game_side_control_scale,
};
use crate::app::shell::{ChatPanelOptions, UiAction, add_reconnecting_overlay};
use bevy::prelude::*;
use leocard_heiwu::can_play;
use leocard_platform::is_mobile;
use leocard_protocol::HeiwuSnapshot;
use leocard_ui::{UiComposer, spawn_node};

pub(super) fn render(
    commands: &mut UiComposer,
    root: Entity,
    game: &HeiwuSnapshot,
    state: &HeiwuUiState,
    mut context: GameTableContext<'_>,
) {
    let model = context.client.0.model();
    let can_control = !model.is_spectating() && model.you() == Some(game.you);
    let intro = context.transition.is_active_for(game.match_id);
    let scale = game_side_control_scale();
    let content = commands.keyed_child(
        root,
        format!("heiwu:{:?}", game.match_id),
        (Node {
            width: percent(100),
            flex_grow: 1.0,
            min_height: px(0),
            position_type: PositionType::Relative,
            flex_direction: FlexDirection::Column,
            ..default()
        },),
    );
    CardTableSurface {
        brightness: context.form.table_brightness,
        default_felt: &context.assets.tables.felts.paper_card,
        custom_felt: context.appearance.cards.custom_felt.as_ref(),
    }
    .apply(
        commands,
        content,
        &context.assets.tables,
        context.table_materials,
    );
    let table = spawn_node(
        commands,
        content,
        Node {
            flex_grow: 1.0,
            min_height: px(if is_mobile() { 275 } else { 330 }),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        None,
    );
    let hand_area = spawn_node(
        commands,
        content,
        Node {
            height: px(178.0 * scale),
            flex_shrink: 0.0,
            width: percent(100),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(7),
            ..default()
        },
        None,
    );
    players::render(commands, table, hand_area, game, &mut context);
    if intro {
        return;
    }
    if game.result.is_none() {
        if can_control {
            counter::render(commands, content, game, state, context.assets);
        }
        render_turn_status(commands, table, game, can_control, &context);
        let buttons = spawn_node(
            commands,
            hand_area,
            Node {
                column_gap: px(12.0 * scale),
                align_items: AlignItems::Center,
                ..default()
            },
            None,
        );
        if can_control && can_select(game) {
            let selected: Vec<_> = game
                .hand
                .iter()
                .copied()
                .filter(|card| state.selected.contains(card))
                .collect();
            let leading = game.leading.as_ref().map(|(_, cards)| cards.as_slice());
            let can_act = can_act(game);
            for (label, button, enabled, tone) in [
                (
                    "不出",
                    HeiwuUiAction::Pass,
                    can_act && leading.is_some(),
                    PaperCardButtonTone::Stone,
                ),
                (
                    "提示",
                    HeiwuUiAction::Hint,
                    can_act,
                    PaperCardButtonTone::Jade,
                ),
                (
                    "出牌",
                    HeiwuUiAction::Play,
                    can_act && can_play(&selected, leading),
                    PaperCardButtonTone::Rust,
                ),
            ] {
                TableActionButton {
                    size: Vec2::new(142.0, 48.0),
                    ..TableActionButton::new(
                        label,
                        enabled.then_some(UiAction::Heiwu(button)),
                        TableButtonSkin::PaperCard(tone),
                    )
                }
                .scaled(scale)
                .mount(commands, buttons, context.assets);
            }
        }
        let row = spawn_node(
            commands,
            hand_area,
            Node {
                margin: UiRect::top(px(4)),
                justify_content: JustifyContent::Center,
                ..default()
            },
            None,
        );
        cards::render_hand(
            commands,
            row,
            game,
            state,
            can_control && can_select(game),
            context.assets,
        );
    } else {
        summary::render(commands, content, game, &context);
    }
    let auto_play = if can_control && game.result.is_none() {
        game.players
            .iter()
            .find(|view| view.player.id == game.you)
            .map(|view| view.auto_play)
    } else {
        None
    };
    ChatPanelOptions::new(auto_play, &[]).spawn(commands, content, context.chat, context.assets);
    if auto_play == Some(true) {
        add_auto_play_overlay(commands, content, context.assets);
    }
    if let Some(message) = context.client.0.reconnecting_message() {
        add_reconnecting_overlay(commands, content, message, context.assets);
    }
}

fn render_turn_status(
    commands: &mut UiComposer,
    table: Entity,
    game: &HeiwuSnapshot,
    can_control: bool,
    context: &GameTableContext<'_>,
) {
    let scale = game_side_control_scale();
    let center = spawn_node(
        commands,
        table,
        Node {
            position_type: PositionType::Absolute,
            left: percent(34),
            right: percent(34),
            top: percent(if game.rules.players() == 4 { 53 } else { 20 }),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        None,
    );
    let name = |id| {
        game.players
            .iter()
            .find(|view| view.player.id == id)
            .map_or("", |view| view.player.name.as_str())
    };

    if let Some(player) = game.current_player {
        let status = if can_control && player == game.you {
            if game.leading.is_some() {
                "轮到你接牌"
            } else {
                "轮到你领出"
            }
            .to_owned()
        } else {
            format!("等待 {} 出牌", name(player))
        };
        add_text(
            commands,
            center,
            status,
            17.0 * scale,
            ACCENT,
            context.assets,
        );
    }
}
