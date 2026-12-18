use super::HeiwuUiAction;
use super::cards::rank_examples;
use crate::app::games::{GameDescriptor, GameLobbyContext, GameLobbyRules, GameMetadata};
use crate::app::presentation::{ACCENT, CardSize, TEXT, add_card_image, add_text, add_title};
use crate::app::shell::{CozyDropdown, CozyDropdownOption, LobbyPage, LobbyPageConfig, UiAction};
use bevy::picking::Pickable;
use bevy::prelude::*;
use leocard_heiwu::HeiwuRuleSet;
use leocard_protocol::{GameKind, LobbySnapshot};
use leocard_ui::{UiComposer, spawn_node};

impl GameMetadata for HeiwuRuleSet {
    const DESCRIPTOR: GameDescriptor = GameDescriptor {
        kind: GameKind::Heiwu,
        title: "黑五",
        description: "黑桃 5 与庄家搭档，打出后亮明身份",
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
            format!("{} 人一副牌", self.players()),
            "只有 5 能压 5".to_owned(),
            "三张起顺，两对起连".to_owned(),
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
    let deal = match rules {
        HeiwuRuleSet::Three => "一副牌，每人 18 张，庄家先出，逆时针轮转。",
        HeiwuRuleSet::Four => "从庄家起逆时针发牌，前两家各 14 张，后两家各 13 张。",
    };
    let assets = context.assets;
    let page = LobbyPage::spawn(
        commands,
        root,
        context.client,
        lobby,
        assets,
        context.avatars,
        LobbyPageConfig::new("黑五配置")
            .mode(mode_dropdown(rules), menu_open)
            .description(deal),
    );
    let section = |commands: &mut UiComposer, heading: &str| {
        let group = spawn_node(
            commands,
            page.rules,
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                flex_shrink: 0.0,
                row_gap: px(6),
                ..default()
            },
            None,
        );
        add_title(commands, group, heading, 17.0, ACCENT, assets);
        group
    };
    let ranks = section(commands, "牌点从大到小");
    let row = spawn_node(
        commands,
        ranks,
        Node {
            width: percent(100),
            justify_content: JustifyContent::SpaceBetween,
            ..default()
        },
        None,
    );
    let deck = rank_examples();
    for (index, &card) in deck.iter().enumerate() {
        let image = add_card_image(
            commands,
            row,
            card,
            CardSize::FinishedHand,
            index,
            index + 1 == deck.len(),
            false,
            assets,
        );
        commands.entity(image).insert(Pickable::IGNORE);
    }
    for (heading, body) in [
        (
            "暗中组队",
            "庄家与持黑桃 5 的玩家同队，打出黑桃 5 后公开身份。庄家自己拿到则为独庄。",
        ),
        (
            "跟牌",
            "牌型和张数须相同，炸弹也不例外。5 可以压 5。顺子三张起，连对两对起，连续牌按 3 到 A 排列。",
        ),
        (
            "胜负",
            "首尾同队则平局，否则首名所在队获胜。独庄拿第一为红庄，垫底为黑庄，其余为平局。",
        ),
    ] {
        let group = section(commands, heading);
        add_text(commands, group, body, 15.0, TEXT, assets);
    }
}
