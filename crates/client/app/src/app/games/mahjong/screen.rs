//! This game owns its screen resources, state reconciliation and view assembly.

use super::super::{GameLobbyContext, GameScreen, GameTableContext};
use super::{
    MahjongAssets, MahjongClaimPresentationState, MahjongFanCalculator, MahjongMajorFanAssets,
    MahjongTableVisuals, MahjongUiState, MahjongWinArtMaterial, MahjongWinInkMaterial,
    mahjong_major_fan, render_mahjong_lobby, render_mahjong_table,
};
use crate::app::games::{GameActionPrompt, GameUiLifecycle};
use crate::app::runtime::ClientResource;
use crate::app::shell::SocialUiState;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use leocard_client::ClientPhaseRef;
use leocard_mahjong::MahjongClaimOption;
use leocard_protocol::{GameSnapshot, LobbySnapshot, MahjongPhaseView, MahjongSnapshot};
use leocard_ui::UiComposer;

#[derive(SystemParam)]
pub(crate) struct MahjongScreen<'w> {
    assets: Res<'w, MahjongAssets>,
    asset_server: Res<'w, AssetServer>,
    ink_materials: ResMut<'w, Assets<MahjongWinInkMaterial>>,
    major_assets: ResMut<'w, MahjongMajorFanAssets>,
    art_materials: ResMut<'w, Assets<MahjongWinArtMaterial>>,
    pub(super) ui: ResMut<'w, MahjongUiState>,
    fan_calculator: Res<'w, MahjongFanCalculator>,
    claim_presentation: Res<'w, MahjongClaimPresentationState>,
}

impl GameScreen for MahjongScreen<'_> {
    type Snapshot = MahjongSnapshot;

    fn render_lobby(
        &self,
        commands: &mut UiComposer,
        root: Entity,
        lobby: &LobbySnapshot,
        context: GameLobbyContext<'_>,
    ) {
        render_mahjong_lobby(
            commands,
            root,
            context.client,
            lobby,
            context.assets,
            context.avatars,
        );
    }

    fn render_table(
        &mut self,
        commands: &mut UiComposer,
        root: Entity,
        game: &Self::Snapshot,
        context: GameTableContext<'_>,
    ) {
        let GameTableContext {
            client,
            social,
            chat,
            developer_hand,
            form,
            assets,
            avatars,
            appearance,
            game_summary,
            transition,
            table_materials,
            mahjong_tile_materials,
            ..
        } = context;
        let interaction_menu_open = social.interaction_menu_open;
        let winners = match &game.phase {
            MahjongPhaseView::Finished { result } => result.winners.as_slice(),
            _ => &[],
        };
        self.major_assets.prepare(
            &self.asset_server,
            winners.iter().filter_map(mahjong_major_fan),
        );
        render_mahjong_table(
            commands,
            root,
            client,
            game,
            &mut self.ui,
            chat,
            interaction_menu_open,
            MahjongTableVisuals {
                assets,
                game_assets: &self.assets,
                avatars,
                developer_hand,
                appearance,
                brightness: form.mahjong_table_brightness,
                table_materials,
                tile_materials: mahjong_tile_materials,
                ink_materials: &mut self.ink_materials,
                major_assets: &self.major_assets,
                art_materials: &mut self.art_materials,
                start_game_transition: transition,
                game_summary,
                claim_presentation: &self.claim_presentation,
                fan_calculator_active: self.fan_calculator.active,
            },
        );
    }
}

impl GameActionPrompt for MahjongScreen<'_> {
    fn requires_action(&self, game: &Self::Snapshot) -> bool {
        let no_claim = self.ui.no_claim;
        if !game
            .players
            .iter()
            .any(|player| player.player.id == game.you && player.connected && !player.auto_play)
        {
            return false;
        }
        if let Some(claim) = &game.pending_claim {
            return claim.your_response.is_none()
                && claim
                    .your_options
                    .iter()
                    .any(|option| !no_claim || *option == MahjongClaimOption::Win);
        }
        // 普通摸牌后的出牌同样需要操作，不限于显示吃碰杠／和按钮的时候。
        matches!(game.phase, MahjongPhaseView::Playing) && game.current_player == game.you
    }
}

impl GameUiLifecycle for MahjongScreen<'_> {
    fn reconcile(&mut self, client: Option<&ClientResource>, _social: &mut SocialUiState) {
        match client.map(|client| client.0.model().phase()) {
            Some(ClientPhaseRef::Playing(GameSnapshot::Mahjong(game))) => self.ui.reconcile(game),
            _ => {
                self.ui.clear();
                self.major_assets.prepare(&self.asset_server, []);
            }
        }
    }
}
