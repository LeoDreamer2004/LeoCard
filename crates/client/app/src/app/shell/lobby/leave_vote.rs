use super::LobbyUiAction;
use crate::app::presentation::{
    ACCENT, DANGER, MUTED, READY, TEXT, add_text, game_side_control_scale,
};
use crate::app::runtime::UiAssets;
use crate::app::shell::{
    CozyButtonVariant, UiAction, add_cozy_button_variant_scaled, add_cozy_panel,
};
use bevy::prelude::*;
use leocard_client::ClientModel;
use leocard_ui::{UiComposer, spawn_node};

pub(in crate::app::shell) fn render_leave_vote(
    commands: &mut UiComposer,
    parent: Entity,
    model: &ClientModel,
    assets: &UiAssets,
) {
    let Some(vote) = model
        .room_moderation()
        .and_then(|room| room.leave_vote.as_ref())
    else {
        return;
    };
    let Some((_, answer)) = vote.votes.iter().find(|(id, _)| Some(*id) == model.you()) else {
        return;
    };
    let scale = game_side_control_scale();
    let panel = add_cozy_panel(
        commands,
        parent,
        Node {
            position_type: PositionType::Absolute,
            top: px(60.0 * scale),
            right: px(12.0 * scale),
            width: px(264.0 * scale),
            max_width: percent(46),
            padding: UiRect::all(px(16.0 * scale)),
            flex_direction: FlexDirection::Column,
            row_gap: px(8.0 * scale),
            ..default()
        },
        assets,
    );
    commands.entity(panel).insert(GlobalZIndex(950));
    let name = model.player_name(vote.requester).unwrap_or("玩家");
    add_text(
        commands,
        panel,
        format!("{name} 申请退出"),
        18.0 * scale,
        TEXT,
        assets,
    );
    let row = |commands: &mut UiComposer| {
        spawn_node(
            commands,
            panel,
            Node {
                width: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                column_gap: px(4.0 * scale),
                ..default()
            },
            None,
        )
    };
    let bar = row(commands);
    for (_, choice) in &vote.votes {
        let color = match choice {
            Some(true) => READY,
            Some(false) => DANGER,
            None => MUTED.with_alpha(0.32),
        };
        spawn_node(
            commands,
            bar,
            Node {
                flex_grow: 1.0,
                height: px(10.0 * scale),
                border_radius: BorderRadius::all(px(3.0 * scale)),
                ..default()
            },
            Some(color),
        );
    }
    let status = row(commands);
    add_text(
        commands,
        status,
        format!("同意 {}  需 {} 票", vote.approvals(), vote.required()),
        15.0 * scale,
        MUTED,
        assets,
    );
    add_text(
        commands,
        status,
        format!("{} 秒", vote.seconds_left),
        15.0 * scale,
        ACCENT,
        assets,
    );
    if let Some(agree) = answer {
        let (label, color) = if *agree {
            ("已同意", READY)
        } else {
            ("已拒绝", DANGER)
        };
        add_text(commands, panel, label, 15.0 * scale, color, assets);
    } else {
        let actions = row(commands);
        for (agree, label, variant) in [
            (true, "同意", CozyButtonVariant::Cool),
            (false, "拒绝", CozyButtonVariant::Danger),
        ] {
            add_cozy_button_variant_scaled(
                commands,
                actions,
                label,
                UiAction::Lobby(LobbyUiAction::VoteLeave {
                    vote: vote.id,
                    agree,
                }),
                assets,
                percent(48),
                40.0 * scale,
                variant,
                scale,
            );
        }
    }
}
