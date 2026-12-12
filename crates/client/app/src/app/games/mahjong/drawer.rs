use super::spectator::TableView;
use super::{MahjongUiAction, MahjongUiState};
use crate::app::presentation::add_switch_drawer;
use crate::app::runtime::UiAssets;
use crate::app::shell::UiAction;
use bevy::prelude::*;
use leocard_ui::{DrawerSwitch, SwitchDrawer, UiComposer};

pub(super) fn render(
    commands: &mut UiComposer,
    viewport: Entity,
    ui: &MahjongUiState,
    view: &TableView<'_>,
    assets: &UiAssets,
) {
    let mut switches = Vec::with_capacity(4);
    let mut add = |short, label, enabled, action| {
        switches.push(DrawerSwitch {
            short,
            label,
            enabled,
            action: UiAction::Mahjong(action),
        });
    };
    if view.spectating {
        add(
            "亮",
            "胡牌高亮",
            ui.spectator.highlight_waits,
            MahjongUiAction::ToggleWaitHighlights,
        );
        add(
            "摊",
            "展示手牌",
            ui.spectator.show_hands,
            MahjongUiAction::ToggleShowHands,
        );
    } else {
        let game = view.game;
        if !game.rules.false_win {
            add(
                "和",
                "自动和牌",
                ui.auto_win,
                MahjongUiAction::ToggleAutoWin,
            );
        }
        add(
            "鸣",
            "不再鸣牌",
            ui.no_claim,
            MahjongUiAction::ToggleNoClaim,
        );
        if !game.your_declared_ready() {
            add(
                "打",
                "自动摸打",
                ui.auto_draw_discard,
                MahjongUiAction::ToggleAutoDrawDiscard,
            );
        }
        add(
            "花",
            "自动补花",
            game.your_auto_flower,
            MahjongUiAction::SetAutoFlower(!game.your_auto_flower),
        );
    }
    add_switch_drawer(
        commands,
        viewport,
        SwitchDrawer {
            expanded: ui.drawer_open,
            toggle_action: UiAction::Mahjong(MahjongUiAction::ToggleDrawer),
            switches: &switches,
        },
        assets,
    );
}
