use super::lobby;
use super::state::{HeiwuUiState, can_act};
use super::table::HeiwuTable;
use crate::app::games::{
    GameActionPrompt, GameLobbyContext, GameScreen, GameTableContext, GameUiLifecycle,
};
use crate::app::presentation::PlayEffectState;
use crate::app::runtime::ClientResource;
use crate::app::shell::SocialUiState;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use leocard_protocol::{GameKind, HeiwuSnapshot, LobbySnapshot};
use leocard_ui::UiComposer;

#[derive(SystemParam)]
pub(crate) struct HeiwuScreen<'w> {
    ui: ResMut<'w, HeiwuUiState>,
    effects: Res<'w, PlayEffectState>,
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
        lobby::render(commands, root, lobby, self.ui.mode_menu_open, context);
    }

    fn render_table(
        &mut self,
        commands: &mut UiComposer,
        root: Entity,
        game: &Self::Snapshot,
        context: GameTableContext<'_>,
    ) {
        HeiwuTable {
            game,
            state: &self.ui,
            effects: &self.effects,
            context,
        }
        .render(commands, root);
    }
}

impl GameUiLifecycle for HeiwuScreen<'_> {
    fn reconcile(&mut self, client: Option<&ClientResource>, _social: &mut SocialUiState) {
        if client
            .and_then(|client| client.0.model().lobby())
            .is_none_or(|lobby| lobby.game != GameKind::Heiwu)
        {
            self.ui.mode_menu_open = false;
        }
    }
}

impl GameActionPrompt for HeiwuScreen<'_> {
    fn requires_action(&self, game: &Self::Snapshot) -> bool {
        can_act(game)
    }
}
