//! Route screens to game-owned composition resources.

use super::blackjack::BlackjackScreen;
use super::doudizhu::DoudizhuScreen;
use super::draw_guess::DrawGuessScreen;
use super::guandan::GuandanScreen;
use super::heiwu::HeiwuScreen;
use super::mahjong::MahjongScreen;
use super::mahjong_link::MahjongLinkScreen;
use super::mc_guess::McGuessScreen;
use super::qigui523::QiGui523Screen;
use super::shengji::ShengjiScreen;
use super::texas::TexasScreen;
use super::uno::UnoScreen;
use super::{
    GameActionPrompt, GameLobbyContext, GameScreen, GameSummary, GameTableContext, GameUiLifecycle,
};
use crate::app::presentation::SummaryPlayback;
use crate::app::runtime::ClientResource;
use crate::app::shell::UiState;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use leocard_protocol::{GameKind, GameSnapshot, LobbySnapshot};
use leocard_ui::UiComposer;

#[derive(SystemParam)]
pub(crate) struct GameScreens<'w> {
    blackjack: BlackjackScreen<'w>,
    doudizhu: DoudizhuScreen<'w>,
    draw_guess: DrawGuessScreen<'w>,
    guandan: GuandanScreen<'w>,
    heiwu: HeiwuScreen<'w>,
    mc_guess: McGuessScreen<'w>,
    qigui523: QiGui523Screen<'w>,
    texas: TexasScreen<'w>,
    shengji: ShengjiScreen<'w>,
    uno: UnoScreen<'w>,
    mahjong: MahjongScreen<'w>,
    mahjong_link: MahjongLinkScreen<'w>,
}

impl GameScreens<'_> {
    pub(crate) fn summary_playback(&self, game: &GameSnapshot) -> SummaryPlayback {
        macro_rules! project {
            ($screen:ident, $game:expr) => {
                SummaryPlayback {
                    descriptor: self.$screen.summary_descriptor($game),
                    pause_at: self.$screen.summary_pause($game),
                }
            };
        }
        match game {
            GameSnapshot::Blackjack(game) => project!(blackjack, game),
            GameSnapshot::Doudizhu(game) => project!(doudizhu, game),
            GameSnapshot::DrawGuess(game) => project!(draw_guess, game),
            GameSnapshot::Guandan(game) => project!(guandan, game),
            GameSnapshot::Heiwu(game) => project!(heiwu, game),
            GameSnapshot::Mahjong(game) => project!(mahjong, game),
            GameSnapshot::MahjongLink(game) => project!(mahjong_link, game),
            GameSnapshot::McGuess(game) => project!(mc_guess, game),
            GameSnapshot::QiGui523(game) => project!(qigui523, game),
            GameSnapshot::Shengji(game) => project!(shengji, game),
            GameSnapshot::Texas(game) => project!(texas, game),
            GameSnapshot::Uno(game) => project!(uno, game),
        }
    }

    pub(crate) fn requires_action(&self, game: &GameSnapshot) -> bool {
        match game {
            GameSnapshot::Blackjack(game) => self.blackjack.requires_action(game),
            GameSnapshot::Doudizhu(game) => self.doudizhu.requires_action(game),
            GameSnapshot::DrawGuess(game) => self.draw_guess.requires_action(game),
            GameSnapshot::Guandan(game) => self.guandan.requires_action(game),
            GameSnapshot::Heiwu(game) => self.heiwu.requires_action(game),
            GameSnapshot::McGuess(game) => self.mc_guess.requires_action(game),
            GameSnapshot::QiGui523(game) => self.qigui523.requires_action(game),
            GameSnapshot::Texas(game) => self.texas.requires_action(game),
            GameSnapshot::Shengji(game) => self.shengji.requires_action(game),
            GameSnapshot::Uno(game) => self.uno.requires_action(game),
            GameSnapshot::Mahjong(game) => self.mahjong.requires_action(game),
            GameSnapshot::MahjongLink(game) => self.mahjong_link.requires_action(game),
        }
    }

    pub(crate) fn reconcile_screen_state(
        &mut self,
        client: Option<&ClientResource>,
        shell: &mut UiState,
    ) {
        self.blackjack.reconcile(client, &mut shell.social);
        self.doudizhu.reconcile(client, &mut shell.social);
        self.draw_guess.reconcile(client, &mut shell.social);
        self.guandan.reconcile(client, &mut shell.social);
        self.heiwu.reconcile(client, &mut shell.social);
        self.mc_guess.reconcile(client, &mut shell.social);
        self.qigui523.reconcile(client, &mut shell.social);
        self.texas.reconcile(client, &mut shell.social);
        self.shengji.reconcile(client, &mut shell.social);
        self.uno.reconcile(client, &mut shell.social);
        self.mahjong.reconcile(client, &mut shell.social);
        self.mahjong_link.reconcile(client, &mut shell.social);
        if shell.social.interaction_menu_open.is_some_and(|target| {
            client.is_none_or(|client| {
                let model = client.0.model();
                !model.can_send_interactions() || !model.has_player(target)
            })
        }) {
            shell.social.interaction_menu_open = None;
        }
    }

    pub(crate) fn render_lobby(
        &self,
        commands: &mut UiComposer,
        root: Entity,
        lobby: &LobbySnapshot,
        context: GameLobbyContext<'_>,
    ) {
        match lobby.game {
            GameKind::Doudizhu => self.doudizhu.render_lobby(commands, root, lobby, context),
            GameKind::DrawGuess => self.draw_guess.render_lobby(commands, root, lobby, context),
            GameKind::Guandan => self.guandan.render_lobby(commands, root, lobby, context),
            GameKind::Heiwu => self.heiwu.render_lobby(commands, root, lobby, context),
            GameKind::Blackjack => self.blackjack.render_lobby(commands, root, lobby, context),
            GameKind::McGuess => self.mc_guess.render_lobby(commands, root, lobby, context),
            GameKind::QiGui523 => self.qigui523.render_lobby(commands, root, lobby, context),
            GameKind::Texas => self.texas.render_lobby(commands, root, lobby, context),
            GameKind::Shengji => self.shengji.render_lobby(commands, root, lobby, context),
            GameKind::Uno => self.uno.render_lobby(commands, root, lobby, context),
            GameKind::Mahjong => self.mahjong.render_lobby(commands, root, lobby, context),
            GameKind::MahjongLink => self
                .mahjong_link
                .render_lobby(commands, root, lobby, context),
        }
    }

    pub(crate) fn render_table(
        &mut self,
        commands: &mut UiComposer,
        root: Entity,
        game: &GameSnapshot,
        context: GameTableContext<'_>,
    ) {
        match game {
            GameSnapshot::Doudizhu(game) => {
                self.doudizhu.render_table(commands, root, game, context)
            }
            GameSnapshot::Guandan(game) => self.guandan.render_table(commands, root, game, context),
            GameSnapshot::DrawGuess(game) => {
                self.draw_guess.render_table(commands, root, game, context)
            }
            GameSnapshot::Heiwu(game) => self.heiwu.render_table(commands, root, game, context),
            GameSnapshot::Blackjack(game) => {
                self.blackjack.render_table(commands, root, game, context)
            }
            GameSnapshot::McGuess(game) => {
                self.mc_guess.render_table(commands, root, game, context)
            }
            GameSnapshot::QiGui523(game) => {
                self.qigui523.render_table(commands, root, game, context)
            }
            GameSnapshot::Texas(game) => self.texas.render_table(commands, root, game, context),
            GameSnapshot::Shengji(game) => self.shengji.render_table(commands, root, game, context),
            GameSnapshot::Uno(game) => self.uno.render_table(commands, root, game, context),
            GameSnapshot::Mahjong(game) => self.mahjong.render_table(commands, root, game, context),
            GameSnapshot::MahjongLink(game) => self
                .mahjong_link
                .render_table(commands, root, game, context),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::GameScreens;
    use bevy::ecs::system::SystemState;
    use bevy::prelude::World;

    #[test]
    fn game_screens_share_rendering_resources_without_conflicting_mutable_access() {
        let mut world = World::new();
        let _screens = SystemState::<GameScreens>::new(&mut world);
    }
}
