use super::DoudizhuUiState;
use crate::app::games::GameFeedback;
use crate::app::presentation::PlayEffectState;
use crate::app::runtime::{ClientResource, ServerNotification, UiAssets};
use bevy::prelude::*;
use leocard_doudizhu::{DoudizhuAction, classify};
use leocard_protocol::{DoudizhuEvent, GameEvent, GameSnapshot, MatchId, ServerEvent};

#[derive(Resource, Default)]
pub(super) struct DoudizhuFeedback {
    match_id: Option<MatchId>,
    sequence: Option<u128>,
}

pub(super) fn play_feedback(
    mut commands: Commands,
    client: Option<Res<ClientResource>>,
    mut notifications: MessageReader<ServerNotification>,
    assets: Res<UiAssets>,
    mut feedback: ResMut<DoudizhuFeedback>,
    mut ui: ResMut<DoudizhuUiState>,
    mut effects: ResMut<PlayEffectState>,
) {
    let Some(game) = client
        .as_deref()
        .and_then(|c| c.0.model().game_snapshot().and_then(GameSnapshot::doudizhu))
    else {
        notifications.clear();
        *feedback = DoudizhuFeedback::default();
        return;
    };
    ui.reconcile(game);
    if feedback.match_id != Some(game.match_id) {
        *feedback = DoudizhuFeedback {
            match_id: Some(game.match_id),
            ..default()
        };
    }
    for notification in notifications.read() {
        let ServerEvent::GameEvent(GameEvent::Doudizhu(event)) = &notification.event else {
            continue;
        };
        let Some(context) = notification.game_context else {
            continue;
        };
        if context.match_id != game.match_id
            || context.hand_index != Some(u32::from(game.progress.hand_number))
            || feedback.sequence.is_some_and(|s| s >= context.sequence)
        {
            continue;
        }
        feedback.sequence = Some(context.sequence);
        match event {
            DoudizhuEvent::ActionApplied { player, action } => {
                ui.history
                    .observe(*player, action, game.rules.mode.players());
                if let DoudizhuAction::Play(cards) = action {
                    let kind = classify(cards, game.rules).and_then(|play| play.kind.feedback(()));
                    effects.play_cards(
                        &mut commands,
                        &assets,
                        game.match_id,
                        *player,
                        kind,
                        cards.len(),
                    );
                }
            }
            DoudizhuEvent::Redealt => {
                ui.pending_deal = Some(game.match_id);
                ui.history.clear();
            }
            DoudizhuEvent::HandFinished { .. } | DoudizhuEvent::ActionAnalyzed { .. } => {}
        }
    }
}
