//! 麻将按钮动作到网络命令的转换。
use crate::app::games::mahjong::{MahjongChoiceMenu, MahjongUiState};
use crate::app::runtime::ClientResource;
use crate::app::shell::{
    DomainUiAction, PressedUiAction, UiAction, UiActionHandler, dispatch_domain_actions,
    send_game_command,
};
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use leocard_mahjong::{
    MahjongClaim, MahjongMatchLength, MahjongRuleSet, MahjongTile, MahjongTileKind,
};
use leocard_platform::is_mobile;
use leocard_protocol::{GameSnapshot, MahjongCommand, MahjongPhaseView};

#[derive(Clone)]
pub(crate) enum MahjongUiAction {
    ToggleWaitHighlights,
    ToggleShowHands,
    ToggleDrawer,
    ToggleAutoWin,
    ToggleNoClaim,
    ToggleAutoDrawDiscard,
    SetAutoFlower(bool),
    ToggleDeclareReady,
    ToggleReadyHandPeek,
    DeclareReady(MahjongTile),
    ToggleFanGuide,
    CloseFanGuide,
    SelectFanGuideTier(u16),
    UpdateRules(MahjongRuleSet),
    ToggleChoiceMenu(MahjongChoiceMenu),
    ContinueFanSummary,
    ShowFinalSummary,
    Discard(MahjongTile),
    DiscardDrawnTile(MahjongTile),
    Respond(MahjongClaim),
    SelfDraw,
    ConcealedKong(MahjongTileKind),
    AddedKong(MahjongTile),
}

impl DomainUiAction for MahjongUiAction {
    fn extract(action: &UiAction) -> Option<&Self> {
        let UiAction::Mahjong(action) = action else {
            return None;
        };
        Some(action)
    }

    fn rebuilds_ui(&self) -> bool {
        !matches!(
            self,
            Self::ToggleFanGuide
                | Self::CloseFanGuide
                | Self::SelectFanGuideTier(_)
                | Self::Discard(_)
                | Self::DiscardDrawnTile(_)
                | Self::SetAutoFlower(_)
                | Self::ToggleReadyHandPeek
        )
    }
}

#[derive(SystemParam)]
pub(crate) struct MahjongActionContext<'w> {
    client: Option<ResMut<'w, ClientResource>>,
    ui: ResMut<'w, MahjongUiState>,
    time: Res<'w, Time>,
}

pub(super) fn dispatch_mahjong_actions(
    mut actions: MessageReader<PressedUiAction>,
    mut context: MahjongActionContext,
) {
    dispatch_domain_actions::<MahjongUiAction, _>(&mut actions, &mut context);
}

impl UiActionHandler<MahjongActionContext<'_>> for MahjongUiAction {
    fn handle(&self, context: &mut MahjongActionContext<'_>) {
        match self {
            Self::ToggleWaitHighlights | Self::ToggleShowHands => {
                if context
                    .client
                    .as_deref()
                    .is_some_and(|client| client.0.model().is_spectating())
                {
                    let options = &mut context.ui.spectator;
                    if matches!(self, Self::ToggleWaitHighlights) {
                        options.highlight_waits = !options.highlight_waits;
                    } else {
                        options.show_hands = !options.show_hands;
                    }
                }
                return;
            }
            Self::ToggleReadyHandPeek => {
                if context
                    .client
                    .as_deref()
                    .and_then(|client| client.0.model().game_snapshot())
                    .and_then(GameSnapshot::mahjong)
                    .is_some_and(|game| game.your_declared_ready())
                {
                    context.ui.ready_hand_peek = !context.ui.ready_hand_peek;
                }
                return;
            }
            Self::ToggleDrawer => {
                context.ui.drawer_open = !context.ui.drawer_open;
                return;
            }
            Self::ToggleDeclareReady => {
                if context
                    .client
                    .as_deref()
                    .and_then(|client| client.0.model().game_snapshot())
                    .and_then(GameSnapshot::mahjong)
                    .is_some_and(|game| !game.ready_discards.is_empty())
                {
                    context.ui.declaring_ready = !context.ui.declaring_ready;
                    context.ui.selected_discard = None;
                    context.ui.last_automatic_action = None;
                }
                return;
            }
            Self::ToggleAutoWin => {
                if context
                    .client
                    .as_ref()
                    .and_then(|client| {
                        client
                            .0
                            .model()
                            .game_snapshot()
                            .and_then(GameSnapshot::mahjong)
                    })
                    .is_some_and(|game| game.rules.false_win)
                {
                    return;
                }
                context.ui.auto_win = !context.ui.auto_win;
                context.ui.last_automatic_action = None;
                return;
            }
            Self::ToggleNoClaim => {
                context.ui.no_claim = !context.ui.no_claim;
                context.ui.choice_menu = None;
                context.ui.last_automatic_action = None;
                return;
            }
            Self::ToggleAutoDrawDiscard => {
                context.ui.auto_draw_discard = !context.ui.auto_draw_discard;
                context.ui.last_automatic_action = None;
                return;
            }
            Self::SetAutoFlower(enabled) => {
                send_game_command(
                    &mut context.client,
                    MahjongCommand::SetAutoFlower { enabled: *enabled },
                );
                return;
            }
            Self::ToggleFanGuide => {
                context.ui.fan_guide_open = !context.ui.fan_guide_open;
                if context.ui.fan_guide_tier == 0 {
                    context.ui.fan_guide_tier = 88;
                }
                return;
            }
            Self::CloseFanGuide => {
                context.ui.fan_guide_open = false;
                return;
            }
            Self::SelectFanGuideTier(tier) => {
                context.ui.fan_guide_tier = *tier;
                return;
            }
            Self::ToggleChoiceMenu(menu) => {
                context.ui.choice_menu = (context.ui.choice_menu != Some(*menu)).then_some(*menu);
                return;
            }
            Self::ShowFinalSummary => {
                if let Some(game) = context.client.as_deref().and_then(|client| {
                    client
                        .0
                        .model()
                        .game_snapshot()
                        .and_then(GameSnapshot::mahjong)
                }) && let MahjongPhaseView::Finished { result } = &game.phase
                    && result.match_complete
                {
                    context.ui.final_summary_opened_at = Some((
                        game.match_id,
                        result.sequence_index,
                        context.time.elapsed_secs(),
                    ));
                }
                return;
            }
            Self::ContinueFanSummary => {
                if let Some(game) = context.client.as_deref().and_then(|client| {
                    client
                        .0
                        .model()
                        .game_snapshot()
                        .and_then(GameSnapshot::mahjong)
                }) && let MahjongPhaseView::Finished { result } = &game.phase
                    && !result.winners.is_empty()
                {
                    context.ui.fan_summary_continued = Some((game.match_id, result.sequence_index));
                    if result.match_length == MahjongMatchLength::SingleHand {
                        context.ui.final_summary_opened_at = Some((
                            game.match_id,
                            result.sequence_index,
                            context.time.elapsed_secs(),
                        ));
                    }
                }
                return;
            }
            Self::Discard(tile) | Self::DiscardDrawnTile(tile) | Self::DeclareReady(tile) => {
                let Some(game) = context.client.as_deref().and_then(|client| {
                    client
                        .0
                        .model()
                        .game_snapshot()
                        .and_then(GameSnapshot::mahjong)
                }) else {
                    return;
                };
                if !matches!(game.phase, MahjongPhaseView::Playing)
                    || game.current_player != game.you
                    || !game.your_hand.contains(tile)
                {
                    return;
                }
                if matches!(self, Self::DiscardDrawnTile(_)) {
                    if game.your_drawn_tile != Some(*tile) {
                        return;
                    }
                } else if is_mobile() && context.ui.selected_discard != Some(*tile) {
                    context.ui.selected_discard = Some(*tile);
                    return;
                }
            }
            _ => {}
        }
        context.ui.choice_menu = None;
        context.ui.selected_discard = None;
        context.ui.declaring_ready = false;
        let command = match self {
            MahjongUiAction::UpdateRules(rules) => MahjongCommand::UpdateRules { rules: *rules },
            MahjongUiAction::Discard(tile) | MahjongUiAction::DiscardDrawnTile(tile) => {
                MahjongCommand::Discard { tile: *tile }
            }
            MahjongUiAction::DeclareReady(tile) => MahjongCommand::DeclareReady { tile: *tile },
            MahjongUiAction::Respond(claim) => MahjongCommand::RespondToClaim { claim: *claim },
            MahjongUiAction::SelfDraw => MahjongCommand::DeclareSelfDraw,
            MahjongUiAction::ConcealedKong(tile) => {
                MahjongCommand::DeclareConcealedKong { tile: *tile }
            }
            MahjongUiAction::AddedKong(tile) => MahjongCommand::DeclareAddedKong { tile: *tile },
            MahjongUiAction::ToggleFanGuide
            | MahjongUiAction::ToggleWaitHighlights
            | MahjongUiAction::ToggleShowHands
            | MahjongUiAction::CloseFanGuide
            | MahjongUiAction::SelectFanGuideTier(_)
            | MahjongUiAction::ToggleDrawer
            | MahjongUiAction::ToggleDeclareReady
            | MahjongUiAction::ToggleReadyHandPeek
            | MahjongUiAction::ToggleAutoWin
            | MahjongUiAction::ToggleNoClaim
            | MahjongUiAction::ToggleAutoDrawDiscard
            | MahjongUiAction::SetAutoFlower(_) => unreachable!(),
            MahjongUiAction::ToggleChoiceMenu(_)
            | MahjongUiAction::ContinueFanSummary
            | MahjongUiAction::ShowFinalSummary => unreachable!(),
        };
        send_game_command(&mut context.client, command);
    }
}
