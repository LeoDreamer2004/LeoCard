use crate::app::games::GameFeedback;
use crate::app::presentation::{CardVoice, CardVoices, PlayEffectState};
use crate::app::runtime::{ClientResource, ServerNotification, UiAssets};
use bevy::prelude::*;
use leocard_heiwu::{HeiwuAction, classify_pattern};
use leocard_protocol::{GameEvent, GameSnapshot, MatchId, ServerEvent};

pub(super) fn play_feedback(
    mut commands: Commands,
    client: Option<Res<ClientResource>>,
    mut notifications: MessageReader<ServerNotification>,
    mut last: Local<Option<(MatchId, u128)>>,
    mut effects: ResMut<PlayEffectState>,
    mut voices: ResMut<CardVoices>,
    assets: Res<UiAssets>,
) {
    let Some(game) = client
        .as_deref()
        .and_then(|c| c.0.model().game_snapshot().and_then(GameSnapshot::heiwu))
    else {
        notifications.clear();
        *last = None;
        return;
    };
    for notification in notifications.read() {
        let ServerEvent::GameEvent(GameEvent::Heiwu(event)) = &notification.event else {
            continue;
        };
        let Some(context) = notification.game_context else {
            continue;
        };
        if context.match_id != game.match_id
            || last
                .is_some_and(|(id, sequence)| id == game.match_id && sequence >= context.sequence)
        {
            continue;
        }
        *last = Some((game.match_id, context.sequence));
        let voice = match &event.action {
            HeiwuAction::Pass => Some(CardVoice::Pass),
            HeiwuAction::Play(cards) => {
                let Some(play) = classify_pattern(cards) else {
                    continue;
                };
                effects.play_cards(
                    &mut commands,
                    &assets,
                    game.match_id,
                    event.player,
                    play.kind.feedback(()),
                    cards.len(),
                );
                play.feedback(())
            }
        };
        if let Some(voice) = voice
            && let Some(view) = game
                .players
                .iter()
                .find(|view| view.player.id == event.player)
        {
            voices.announce(context, view.player.public_profile.gender, voice);
        }
    }
}
