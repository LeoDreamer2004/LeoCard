use crate::card::rank_strength;
use crate::{HeiwuAction, HeiwuCard};
use leocard_doudizhu::{
    DoudizhuCard, DoudizhuPlay, DoudizhuPlayKind, DoudizhuRuleSet, DoudizhuSequenceMinimums,
    classify_with_sequence_minimums, hint_options_with_sequence_minimums,
};

const SEQUENCE_MINIMUMS: DoudizhuSequenceMinimums = DoudizhuSequenceMinimums::new(3, 2);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Play {
    kind: DoudizhuPlayKind,
    count: usize,
    strength: u8,
    is_five: bool,
}

impl Play {
    pub(crate) fn classify(cards: &[HeiwuCard]) -> Option<Self> {
        let poker: Vec<_> = cards.iter().map(|card| DoudizhuCard(card.0)).collect();
        classify_with_sequence_minimums(&poker, DoudizhuRuleSet::default(), SEQUENCE_MINIMUMS)
            .as_ref()
            .map(Self::from_doudizhu)
    }

    fn from_doudizhu(play: &DoudizhuPlay) -> Self {
        let sequence = matches!(
            play.kind,
            DoudizhuPlayKind::Straight
                | DoudizhuPlayKind::Pairs
                | DoudizhuPlayKind::Airplane
                | DoudizhuPlayKind::AirplaneSingles
                | DoudizhuPlayKind::AirplanePairs
        );
        Self {
            kind: play.kind,
            count: play.cards.len(),
            strength: if sequence {
                play.rank
            } else {
                rank_strength(play.rank)
            },
            is_five: !sequence && play.rank == HeiwuCard::FIVE_RANK,
        }
    }

    pub(crate) fn beats(self, other: Self) -> bool {
        self.kind == other.kind
            && self.count == other.count
            && (self.strength > other.strength || (self.is_five && other.is_five))
    }
}

pub fn can_play(cards: &[HeiwuCard], leading: Option<&[HeiwuCard]>) -> bool {
    Play::classify(cards).is_some_and(|play| {
        leading.is_none_or(|cards| Play::classify(cards).is_some_and(|last| play.beats(last)))
    })
}

pub fn suggest_action(hand: &[HeiwuCard], leading: Option<&[HeiwuCard]>) -> HeiwuAction {
    let previous = leading.and_then(Play::classify);
    if leading.is_some() && previous.is_none() {
        return HeiwuAction::Pass;
    }
    let poker: Vec<_> = hand.iter().map(|card| DoudizhuCard(card.0)).collect();
    hint_options_with_sequence_minimums(&poker, None, DoudizhuRuleSet::default(), SEQUENCE_MINIMUMS)
        .into_iter()
        .filter_map(|candidate| {
            let play = Play::from_doudizhu(&candidate);
            previous
                .is_none_or(|last| play.beats(last))
                .then_some((play, candidate.cards))
        })
        .max_by_key(|(play, _)| (play.count, u8::MAX - play.strength))
        .map_or(HeiwuAction::Pass, |(_, cards)| {
            HeiwuAction::Play(cards.into_iter().map(|card| HeiwuCard(card.0)).collect())
        })
}
