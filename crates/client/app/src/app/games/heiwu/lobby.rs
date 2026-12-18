use super::HeiwuUiAction;
use crate::app::games::{GameDescriptor, GameLobbyContext, GameLobbyRules, GameMetadata};
use crate::app::shell::{CozyDropdown, CozyDropdownOption, LobbyPage, LobbyPageConfig, UiAction};
use bevy::prelude::*;
use leocard_heiwu::HeiwuRuleSet;
use leocard_protocol::{GameKind, LobbySnapshot};
use leocard_ui::UiComposer;

impl GameMetadata for HeiwuRuleSet {
    const DESCRIPTOR: GameDescriptor = GameDescriptor {
        kind: GameKind::Heiwu,
        title: "黑五",
        description: "谁是自己人？",
    };
}

impl GameLobbyRules for HeiwuRuleSet {
    fn seat_count(&self) -> u8 {
        self.players()
    }

    fn accepts_player_count(&self, count: u8) -> bool {
        count == self.players()
    }

    fn lobby_rule_labels(&self) -> [String; 3] {
        [
            self.label().to_owned(),
            "一副牌".to_owned(),
            "54 张".to_owned(),
        ]
    }
}

fn mode_dropdown(selected: HeiwuRuleSet) -> CozyDropdown {
    CozyDropdown {
        label: selected.label(),
        toggle_action: UiAction::Heiwu(HeiwuUiAction::ToggleModeMenu),
        close_action: UiAction::Heiwu(HeiwuUiAction::CloseModeMenu),
        options: [HeiwuRuleSet::Three, HeiwuRuleSet::Four]
            .into_iter()
            .map(|rules| CozyDropdownOption {
                label: rules.label(),
                selected: rules == selected,
                action: Some(UiAction::Heiwu(HeiwuUiAction::SelectMode(rules))),
            })
            .collect(),
    }
}

pub(super) fn render(
    commands: &mut UiComposer,
    root: Entity,
    lobby: &LobbySnapshot,
    menu_open: bool,
    context: GameLobbyContext<'_>,
) {
    let rules = *lobby.rules.heiwu().expect("heiwu lobby rules");
    LobbyPage::spawn(
        commands,
        root,
        context.client,
        lobby,
        context.assets,
        context.avatars,
        LobbyPageConfig::new("黑五配置").mode(mode_dropdown(rules), menu_open),
    );
}
