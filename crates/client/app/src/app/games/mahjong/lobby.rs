use super::MahjongUiAction;
use crate::app::presentation::{EditableRuleSet, RuleConfigRow, add_rule_config_row};
use crate::app::runtime::{AvatarImages, ClientResource, UiAssets};
use crate::app::shell::{LobbyPage, LobbyPageConfig, LobbyPageStyle, UiAction};
use bevy::prelude::*;
use leocard_mahjong::{MahjongMatchLength, MahjongRuleSet, MahjongUmaStyle};
use leocard_protocol::LobbySnapshot;
use leocard_ui::UiComposer;

type MahjongRuleConfigRow<'a> = RuleConfigRow<'a, MahjongRuleSet>;

fn adjacent_options<T: Copy + Eq>(options: &[T], current: T) -> (T, T) {
    let index = options
        .iter()
        .position(|&value| value == current)
        .unwrap_or_default();
    let len = options.len();
    (options[(index + len - 1) % len], options[(index + 1) % len])
}

impl EditableRuleSet for MahjongRuleSet {
    const ROW_HEIGHT: f32 = 38.0;
    const VALUE_WIDTH: f32 = 92.0;

    fn update_action(self) -> UiAction {
        UiAction::Mahjong(MahjongUiAction::UpdateRules(self))
    }
}

pub(crate) fn render_mahjong_lobby(
    commands: &mut UiComposer,
    root: Entity,
    client: &ClientResource,
    lobby: &LobbySnapshot,
    assets: &UiAssets,
    avatars: &AvatarImages,
) {
    let rules = *lobby.rules.mahjong().expect("麻将大厅应携带对应规则");
    let page = LobbyPage::spawn(
        commands,
        root,
        client,
        lobby,
        assets,
        avatars,
        LobbyPageConfig::new("国标麻将配置")
            .description("需要四人开局，采用 2014 版国标规则。")
            .style(LobbyPageStyle {
                rules_min_width: 340.0,
                rules_basis: 390.0,
                rules_gap: 15.0,
                players_min_width: 500.0,
                players_basis: 650.0,
                players_gap: 11.0,
                wrap: false,
            }),
    );
    let rules_panel = page.rules;
    let can_configure = page.can_configure;

    let lengths = [
        MahjongMatchLength::SingleHand,
        MahjongMatchLength::EastRound,
        MahjongMatchLength::HalfGame,
        MahjongMatchLength::FullGame,
    ];
    let (previous, next) = adjacent_options(&lengths, rules.match_length);
    add_rule_config_row(
        commands,
        rules_panel,
        MahjongRuleConfigRow {
            label: "场次",
            value: match rules.match_length {
                MahjongMatchLength::SingleHand => "单局结算",
                MahjongMatchLength::EastRound => "东风场",
                MahjongMatchLength::HalfGame => "半庄场",
                MahjongMatchLength::FullGame => "全庄场",
            }
            .to_owned(),
            help: "每盘结算后全员可直接准备下一盘，不会返回大厅。单局模式仍会继续轮庄。",
            previous: can_configure.then_some(MahjongRuleSet {
                match_length: previous,
                ..rules
            }),
            next: can_configure.then_some(MahjongRuleSet {
                match_length: next,
                ..rules
            }),
        },
        assets,
    );
    let styles = [
        MahjongUmaStyle::Balanced,
        MahjongUmaStyle::FirstPlace,
        MahjongUmaStyle::AvoidFourth,
    ];
    let (previous, next) = adjacent_options(&styles, rules.uma_style);
    add_rule_config_row(
        commands,
        rules_panel,
        MahjongRuleConfigRow {
            label: "马点",
            value: match rules.uma_style {
                MahjongUmaStyle::Balanced => "均衡",
                MahjongUmaStyle::FirstPlace => "争一",
                MahjongUmaStyle::AvoidFourth => "避四",
            }
            .to_owned(),
            help: "均衡时一四位、二三位分值对等。争一提高第一名奖励，避四加重第四名惩罚。",
            previous: can_configure.then_some(MahjongRuleSet {
                uma_style: previous,
                ..rules
            }),
            next: can_configure.then_some(MahjongRuleSet {
                uma_style: next,
                ..rules
            }),
        }
        .applicable(rules.match_length != MahjongMatchLength::SingleHand),
        assets,
    );
    let minimum_toggled = MahjongRuleSet {
        minimum_eight_points: !rules.minimum_eight_points,
        fan_limit: None,
        false_win: false,
        ..rules
    };
    add_rule_config_row(
        commands,
        rules_panel,
        MahjongRuleConfigRow {
            label: "8 番起和",
            value: if rules.minimum_eight_points {
                "开启"
            } else {
                "关闭"
            }
            .to_owned(),
            help: "开启时至少 8 番才能和牌，花牌不计入起和番数。关闭后不限番数，同时关闭番缚和错和。",
            previous: can_configure.then_some(minimum_toggled),
            next: can_configure.then_some(minimum_toggled),
        },
        assets,
    );
    let (previous, next) = adjacent_options(&MahjongRuleSet::FAN_LIMIT_OPTIONS, rules.fan_limit);
    add_rule_config_row(
        commands,
        rules_panel,
        MahjongRuleConfigRow {
            label: "番缚",
            value: rules.fan_limit.map_or_else(|| "无".to_owned(), |fan| format!("{fan} 番")),
            help: "无番缚时按 8 番起和。设置番缚后，不含花牌的番数须达到所选档位才能和牌，结算底分不变。",
            previous: can_configure.then_some(MahjongRuleSet {
                fan_limit: previous,
                ..rules
            }),
            next: can_configure.then_some(MahjongRuleSet {
                fan_limit: next,
                ..rules
            }),
        }
        .applicable(rules.minimum_eight_points),
        assets,
    );
    let balanced_toggled = MahjongRuleSet {
        balanced_scoring: !rules.balanced_scoring,
        ..rules
    };
    add_rule_config_row(
        commands,
        rules_panel,
        MahjongRuleConfigRow {
            label: "平衡规则",
            value: if rules.balanced_scoring {
                "开启"
            } else {
                "关闭"
            }
            .to_owned(),
            help: "主要平衡国标麻将常见痛点，调整部分番种计番，稍削弱自摸得分。",
            previous: can_configure.then_some(balanced_toggled),
            next: can_configure.then_some(balanced_toggled),
        },
        assets,
    );
    let ready_toggled = MahjongRuleSet {
        declared_ready: !rules.declared_ready,
        ..rules
    };
    add_rule_config_row(
        commands,
        rules_panel,
        MahjongRuleConfigRow {
            label: "报听",
            value: if rules.declared_ready {
                "开启"
            } else {
                "关闭"
            }
            .to_owned(),
            help: "报听加 1 番并计入起和，可副露报听。报听后自动摸打，仍可和牌及开杠，但杠前后听牌必须完全相同。无番和不与报听叠加。",
            previous: can_configure.then_some(ready_toggled),
            next: can_configure.then_some(ready_toggled),
        },
        assets,
    );
    let winners_toggled = MahjongRuleSet {
        multiple_winners: !rules.multiple_winners,
        ..rules
    };
    add_rule_config_row(
        commands,
        rules_panel,
        MahjongRuleConfigRow {
            label: "一炮多响",
            value: if rules.multiple_winners {
                "允许"
            } else {
                "截和"
            }
            .to_owned(),
            help: "关闭时按出牌者之后的座次由最近一家截和，开启时所有合法和牌同时结算。",
            previous: can_configure.then_some(winners_toggled),
            next: can_configure.then_some(winners_toggled),
        },
        assets,
    );
    let false_win_toggled = MahjongRuleSet {
        false_win: !rules.false_win,
        ..rules
    };
    add_rule_config_row(
        commands,
        rules_panel,
        MahjongRuleConfigRow {
            label: "允许错和",
            value: if rules.false_win {
                "开启"
            } else {
                "关闭"
            }
            .to_owned(),
            help: "开启后牌型完整便显示和牌按钮。未达到当前起和番数时和牌算错和，向其余三家各付 10 分并公开手牌，本盘继续。",
            previous: can_configure.then_some(false_win_toggled),
            next: can_configure.then_some(false_win_toggled),
        }
        .applicable(rules.minimum_eight_points),
        assets,
    );
}
