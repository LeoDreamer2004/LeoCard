use crate::app::presentation::{CardVoice, PlayEffectKind};
use leocard_doudizhu::{DoudizhuPlay, DoudizhuPlayKind};

/// Convert a game fact into typed feedback. Scheduling, deduplication and assets remain game-owned.
pub(crate) trait GameFeedback<Context = ()> {
    type Cue;

    fn feedback(&self, context: Context) -> Self::Cue;
}

impl GameFeedback for DoudizhuPlayKind {
    type Cue = Option<PlayEffectKind>;

    fn feedback(&self, _: ()) -> Self::Cue {
        match self {
            DoudizhuPlayKind::Straight => Some(PlayEffectKind::Straight),
            DoudizhuPlayKind::Pairs => Some(PlayEffectKind::ConsecutivePairs),
            DoudizhuPlayKind::Airplane
            | DoudizhuPlayKind::AirplaneSingles
            | DoudizhuPlayKind::AirplanePairs => Some(PlayEffectKind::Airplane),
            DoudizhuPlayKind::Bomb | DoudizhuPlayKind::Rocket => Some(PlayEffectKind::Bomb),
            _ => None,
        }
    }
}

impl GameFeedback for DoudizhuPlay {
    type Cue = Option<CardVoice>;

    fn feedback(&self, _: ()) -> Self::Cue {
        match self.kind {
            DoudizhuPlayKind::Single => self
                .cards
                .first()
                .map(|card| CardVoice::Single((*card).into())),
            DoudizhuPlayKind::Pair => self
                .cards
                .first()
                .map(|card| CardVoice::Pair((*card).into())),
            DoudizhuPlayKind::Triple => Some(CardVoice::Triple),
            DoudizhuPlayKind::TripleSingle => Some(CardVoice::TripleSingle),
            DoudizhuPlayKind::TriplePair => Some(CardVoice::TriplePair),
            DoudizhuPlayKind::FourSingles | DoudizhuPlayKind::FourPairs => Some(CardVoice::FourTwo),
            DoudizhuPlayKind::Straight => Some(CardVoice::Straight),
            DoudizhuPlayKind::Pairs => Some(CardVoice::ConsecutivePairs),
            DoudizhuPlayKind::Airplane => Some(CardVoice::TripleSequence),
            DoudizhuPlayKind::AirplaneSingles | DoudizhuPlayKind::AirplanePairs => {
                Some(CardVoice::Airplane)
            }
            DoudizhuPlayKind::Bomb => Some(CardVoice::Bomb),
            DoudizhuPlayKind::Rocket if self.cards.len() == 4 => Some(CardVoice::HeavenBomb),
            DoudizhuPlayKind::Rocket => Some(CardVoice::Rocket),
        }
    }
}
