use crate::app::games::GameFeedback;
use crate::app::presentation::{CardVoice, CardVoices};
use crate::app::runtime::{ClientResource, ServerNotification};
use bevy::prelude::*;
use leocard_protocol::{GameEvent, GameSnapshot, QiGui523Event, ServerEvent};
use leocard_qigui523::{QiGuiBombKind, QiGuiPlayKind, QiGuiRank};

pub(super) fn sync_qigui_voices(
    client: Option<Res<ClientResource>>,
    mut notifications: MessageReader<ServerNotification>,
    mut voices: ResMut<CardVoices>,
) {
    let game = client.as_deref().and_then(|client| {
        client
            .0
            .model()
            .game_snapshot()
            .and_then(GameSnapshot::qigui523)
    });
    let Some(game) = game else {
        notifications.clear();
        return;
    };
    for notification in notifications.read() {
        let (player, voice) = match &notification.event {
            ServerEvent::GameEvent(GameEvent::QiGui523(QiGui523Event::PlayEffect {
                player,
                play,
            })) => (*player, play.kind.feedback(())),
            ServerEvent::GameEvent(GameEvent::QiGui523(QiGui523Event::Passed { player })) => {
                (*player, Some(CardVoice::Pass))
            }
            _ => continue,
        };
        let Some(context) = notification.game_context else {
            continue;
        };
        if let Some(pattern) = voice
            && let Some(profile) = game
                .players
                .iter()
                .find(|profile| profile.player.id == player)
        {
            voices.announce(context, profile.player.public_profile.gender, pattern);
        }
    }
}

impl GameFeedback<()> for QiGuiPlayKind {
    type Cue = Option<CardVoice>;

    fn feedback(&self, _context: ()) -> Self::Cue {
        match self {
            QiGuiPlayKind::Straight { .. } => Some(CardVoice::Straight),
            QiGuiPlayKind::ConsecutivePairs { .. } => Some(CardVoice::ConsecutivePairs),
            QiGuiPlayKind::Airplane { .. } => Some(CardVoice::Airplane),
            QiGuiPlayKind::Bomb(QiGuiBombKind::OfAKind {
                rank: QiGuiRank::Joker,
                ..
            }) => Some(CardVoice::Rocket),
            QiGuiPlayKind::Bomb(_) => Some(CardVoice::Bomb),
            QiGuiPlayKind::HeavenBomb => Some(CardVoice::HeavenBomb),
            _ => None,
        }
    }
}
