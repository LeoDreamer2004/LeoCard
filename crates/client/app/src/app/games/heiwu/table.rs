use super::state::{HeiwuUiState, can_act, can_control, can_select, leading};
use super::{HeiwuUiAction, cards, counter, summary};
use crate::app::games::GameTableContext;
use crate::app::presentation::{
    ACCENT, CardSize, CardTableSurface, PaperCardButtonTone, PlayEffectState, TEXT,
    TableActionButton, TableButtonSkin, add_auto_play_overlay, add_card_image,
    add_hanging_table_sign, add_no_legal_response_hint, add_text, add_title,
    game_side_control_scale,
};
use crate::app::shell::{
    ChatAuxiliaryAction, ChatPanelOptions, UiAction, add_reconnecting_overlay,
};
use bevy::picking::Pickable;
use bevy::prelude::*;
use leocard_heiwu::{HeiwuCard, can_play};
use leocard_protocol::HeiwuSnapshot;
use leocard_ui::{UiComposer, spawn_node};
use std::slice;

pub(super) struct HeiwuTable<'a> {
    pub game: &'a HeiwuSnapshot,
    pub state: &'a HeiwuUiState,
    pub effects: &'a PlayEffectState,
    pub context: GameTableContext<'a>,
}

impl HeiwuTable<'_> {
    pub fn render(mut self, commands: &mut UiComposer, root: Entity) {
        let game = self.game;
        let assets = self.context.assets;
        let control = can_control(self.context.client, game);

        let content = commands.keyed_child(
            root,
            format!("heiwu:{:?}", game.match_id),
            Node {
                width: percent(100),
                flex_grow: 1.0,
                min_height: px(0),
                flex_direction: FlexDirection::Column,
                ..default()
            },
        );
        CardTableSurface {
            brightness: self.context.form.table_brightness,
            default_felt: &assets.tables.felts.paper_card,
            custom_felt: self.context.appearance.cards.custom_felt.as_ref(),
        }
        .apply(
            commands,
            content,
            &assets.tables,
            self.context.table_materials,
        );

        let table = spawn_node(
            commands,
            content,
            Node {
                width: percent(100),
                flex_grow: 1.0,
                min_height: px(0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            None,
        );
        // 操作区始终占位，轮转、托管和提示都不改变手牌及出牌区的位置。
        let hand = spawn_node(
            commands,
            content,
            Node {
                width: percent(100),
                height: px(Self::hand_height()),
                flex_shrink: 0.0,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(6),
                ..default()
            },
            None,
        );
        let intro = self.context.transition.is_active_for(game.match_id);
        self.players(commands, table, hand, intro);
        if intro {
            return;
        }

        let playing = game.result.is_none();
        if playing {
            self.sign(commands, table);
            self.controls(commands, hand, control);
            let row = spawn_node(
                commands,
                hand,
                Node {
                    justify_content: JustifyContent::Center,
                    height: px(CardSize::QiGuiHand.dimensions().1 + 24.0),
                    flex_shrink: 0.0,
                    ..default()
                },
                None,
            );
            cards::render_hand(
                commands,
                row,
                game,
                self.state,
                control && can_select(game) && !self.state.dealing(),
                assets,
            );
            if control {
                counter::render(commands, content, game, self.state, assets);
            }
        } else {
            summary::render(commands, content, game, &self.context);
        }

        let auto_play = game
            .players
            .iter()
            .find(|view| playing && control && view.player.id == game.you && view.remaining > 0)
            .map(|view| view.auto_play);
        let previous = ChatAuxiliaryAction {
            label: "上",
            action: self
                .state
                .history
                .available()
                .then_some(UiAction::Heiwu(HeiwuUiAction::ShowPreviousTrick)),
            highlighted: self.state.history.showing(),
        };
        let auxiliary = if playing {
            slice::from_ref(&previous)
        } else {
            &[]
        };
        ChatPanelOptions::new(auto_play, auxiliary).spawn(
            commands,
            content,
            self.context.chat,
            assets,
        );
        if auto_play == Some(true) {
            add_auto_play_overlay(commands, content, assets);
        }
        if let Some(message) = self.context.client.0.reconnecting_message() {
            add_reconnecting_overlay(commands, content, message, assets);
        }
    }

    fn hand_height() -> f32 {
        CardSize::QiGuiHand.dimensions().1 + 54.0 * game_side_control_scale() + 38.0
    }

    fn sign(&self, commands: &mut UiComposer, table: Entity) {
        let game = self.game;
        let assets = self.context.assets;
        let sign = add_hanging_table_sign(
            commands,
            table,
            assets,
            game_side_control_scale(),
            false,
            168.0,
        );
        let card = add_card_image(
            commands,
            sign.content,
            HeiwuCard::SPADE_FIVE,
            CardSize::Score,
            0,
            true,
            false,
            assets,
        );
        commands.entity(card).insert(Pickable::IGNORE);
        let labels = spawn_node(
            commands,
            sign.content,
            Node {
                flex_grow: 1.0,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(3),
                ..default()
            },
            None,
        );
        let status = if self.state.history.showing() {
            "上一圈回看"
        } else if self.context.client.0.model().is_spectating() {
            "观战中"
        } else if game.you == game.dealer {
            if game.visible_black_five == Some(game.you) {
                "你是独庄"
            } else {
                "你是庄家"
            }
        } else if game.visible_black_five == Some(game.you) {
            "你是黑五"
        } else {
            "你是闲家"
        };
        add_text(commands, labels, game.rules.label(), 15.0, TEXT, assets);
        add_title(commands, labels, status, 19.0, ACCENT, assets);
    }

    pub fn no_response(&self) -> bool {
        can_act(self.game) && self.game.leading.is_some() && self.state.hints.is_empty()
    }

    fn controls(&self, commands: &mut UiComposer, parent: Entity, control: bool) {
        let scale = game_side_control_scale();
        let row = spawn_node(
            commands,
            parent,
            Node {
                height: px(54.0 * scale),
                flex_shrink: 0.0,
                column_gap: px(10.0 * scale),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            None,
        );
        if !control || !can_act(self.game) || self.state.dealing() {
            return;
        }
        let game = self.game;
        let assets = self.context.assets;
        let legal = can_play(&self.state.selection(game), leading(game));
        for (label, action, enabled, tone) in [
            (
                "出牌",
                HeiwuUiAction::Play,
                legal,
                PaperCardButtonTone::Rust,
            ),
            (
                "不出",
                HeiwuUiAction::Pass,
                game.leading.is_some(),
                PaperCardButtonTone::Stone,
            ),
            (
                "提示",
                HeiwuUiAction::Hint,
                !self.state.hints.is_empty(),
                PaperCardButtonTone::Jade,
            ),
        ] {
            TableActionButton {
                size: Vec2::new(142.0, 48.0),
                ..TableActionButton::new(
                    label,
                    enabled.then_some(UiAction::Heiwu(action)),
                    TableButtonSkin::PaperCard(tone),
                )
            }
            .scaled(scale)
            .mount(commands, row, assets);
        }
        if self.no_response() && !self.state.history.showing() {
            let hint = add_no_legal_response_hint(commands, row, "没有牌能压过桌面牌", assets);
            commands
                .entity(hint)
                .entry::<Node>()
                .and_modify(move |mut node| {
                    node.bottom = px(54.0 * scale + 7.0);
                });
        }
    }
}
