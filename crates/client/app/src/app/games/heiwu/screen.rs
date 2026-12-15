use super::{HeiwuUiAction, actions, cards, counter, table};
use crate::app::games::{
    GameActionPrompt, GameDescriptor, GameLobbyContext, GameLobbyRules, GameMetadata, GameScreen,
    GameTableContext, GameUiLifecycle, HandSelection,
};
use crate::app::presentation::CardCounterWindowState;
use crate::app::runtime::{ClientResource, ClientUpdateSet};
use crate::app::shell::{
    CozyDropdown, CozyDropdownOption, LobbyPage, LobbyPageConfig, SocialUiState, UiAction,
    UiActionSet,
};
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use leocard_heiwu::{HeiwuCard, HeiwuRuleSet};
use leocard_platform::is_mobile;
use leocard_protocol::{GameKind, GameSnapshot, HeiwuSnapshot, LobbySnapshot, MatchId};
use leocard_ui::{DraggableWindowOwner, DraggableWindowState, UiComposer, drag_draggable_window};
use std::collections::HashSet;

impl GameMetadata for HeiwuRuleSet {
    const DESCRIPTOR: GameDescriptor = GameDescriptor {
        kind: GameKind::Heiwu,
        title: "黑五",
        description: "黑桃五与庄家搭档 逆时针出牌",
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
            "三张起顺 两对起连".to_owned(),
        ]
    }
}

#[derive(Resource)]
pub(super) struct HeiwuUiState {
    match_id: Option<MatchId>,
    pub(super) selected: HashSet<HeiwuCard>,
    pub(super) mode_menu_open: bool,
    pub(super) counter: CardCounterWindowState,
}

impl Default for HeiwuUiState {
    fn default() -> Self {
        let mut counter = CardCounterWindowState::default();
        if is_mobile() {
            counter.drag.position.y = 34.0;
        }
        Self {
            match_id: None,
            selected: HashSet::new(),
            mode_menu_open: false,
            counter,
        }
    }
}

impl HandSelection for HeiwuUiState {
    type Card = HeiwuCard;

    fn selected_cards(&self) -> &HashSet<HeiwuCard> {
        &self.selected
    }

    fn selected_cards_mut(&mut self) -> &mut HashSet<HeiwuCard> {
        &mut self.selected
    }
}

impl DraggableWindowOwner for HeiwuUiState {
    fn window_state(&mut self) -> &mut DraggableWindowState {
        &mut self.counter.drag
    }
}

pub(super) fn can_select(game: &HeiwuSnapshot) -> bool {
    game.result.is_none()
        && game
            .players
            .iter()
            .any(|view| view.player.id == game.you && !view.auto_play && view.remaining > 0)
}

pub(super) fn can_act(game: &HeiwuSnapshot) -> bool {
    can_select(game) && game.current_player == Some(game.you)
}

pub(crate) struct HeiwuPlugin;

impl Plugin for HeiwuPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<HeiwuUiState>()
            .add_systems(
                Update,
                (drag_draggable_window::<HeiwuUiState>, cards::drag_selection)
                    .chain()
                    .in_set(ClientUpdateSet::Input)
                    .before(UiActionSet),
            )
            .add_systems(Update, counter::sync_counter.in_set(ClientUpdateSet::Sync))
            .add_systems(Update, actions::dispatch_actions.in_set(UiActionSet))
            .add_systems(Update, cards::animate_selection);
    }
}

#[derive(SystemParam)]
pub(crate) struct HeiwuScreen<'w> {
    ui: ResMut<'w, HeiwuUiState>,
}

impl GameScreen for HeiwuScreen<'_> {
    type Snapshot = HeiwuSnapshot;

    fn render_lobby(
        &self,
        commands: &mut UiComposer,
        root: Entity,
        lobby: &LobbySnapshot,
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
            LobbyPageConfig::new("黑五配置").mode(mode_dropdown(rules), self.ui.mode_menu_open),
        );
    }

    fn render_table(
        &mut self,
        commands: &mut UiComposer,
        root: Entity,
        game: &Self::Snapshot,
        context: GameTableContext<'_>,
    ) {
        table::render(commands, root, game, &self.ui, context);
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

impl GameUiLifecycle for HeiwuScreen<'_> {
    fn reconcile(&mut self, client: Option<&ClientResource>, _social: &mut SocialUiState) {
        let game = client
            .filter(|client| !client.0.model().is_spectating())
            .and_then(|client| client.0.model().game_snapshot())
            .and_then(GameSnapshot::heiwu);
        if client
            .and_then(|client| client.0.model().lobby())
            .is_none_or(|lobby| lobby.game != GameKind::Heiwu)
        {
            self.ui.mode_menu_open = false;
        }
        let match_id = game.map(|game| game.match_id);
        if self.ui.match_id != match_id {
            self.ui.clear_selection();
            self.ui.match_id = match_id;
        }
        if let Some(game) = game {
            self.ui.selected.retain(|card| game.hand.contains(card));
        }
    }
}

impl GameActionPrompt for HeiwuScreen<'_> {
    fn requires_action(&self, game: &Self::Snapshot) -> bool {
        can_act(game)
    }
}
