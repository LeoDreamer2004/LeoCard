use crate::card::rank_strength;
use crate::{HeiwuAction, HeiwuCard};
use leocard_doudizhu::{
    DoudizhuCard, DoudizhuPlay, DoudizhuPlayKind, DoudizhuRuleSet, DoudizhuSequenceMinimums,
    classify_with_sequence_minimums, hint_options_with_sequence_minimums,
};
use std::cmp::Reverse;

const SEQUENCE_MINIMUMS: DoudizhuSequenceMinimums = DoudizhuSequenceMinimums::new(3, 2);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Play {
    kind: DoudizhuPlayKind,
    count: usize,
    strength: u8,
    is_five: bool,
}

/// 黑五与单副斗地主共用牌型，顺子和连对的起始长度不同。压牌仍由黑五判定。
pub fn classify_pattern(cards: &[HeiwuCard]) -> Option<DoudizhuPlay> {
    let poker: Vec<_> = cards.iter().map(|card| DoudizhuCard(card.0)).collect();
    classify_with_sequence_minimums(&poker, DoudizhuRuleSet::default(), SEQUENCE_MINIMUMS)
}

impl Play {
    pub(crate) fn classify(cards: &[HeiwuCard]) -> Option<Self> {
        classify_pattern(cards).as_ref().map(Self::from_doudizhu)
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

fn legal_plays(
    hand: &[HeiwuCard],
    leading: Option<&[HeiwuCard]>,
) -> impl Iterator<Item = (Play, Vec<DoudizhuCard>)> {
    let previous = leading.and_then(Play::classify);
    let poker: Vec<_> = hand.iter().map(|card| DoudizhuCard(card.0)).collect();
    let free_lead = leading.is_none();
    hint_options_with_sequence_minimums(&poker, None, DoudizhuRuleSet::default(), SEQUENCE_MINIMUMS)
        .into_iter()
        .filter_map(move |candidate| {
            let play = Play::from_doudizhu(&candidate);
            (free_lead || previous.is_some_and(|last| play.beats(last)))
                .then_some((play, candidate.cards))
        })
}

/// 先提示长牌型，同长度从小到大。可保留黑桃 5 时也提供主动亮明身份的选择。
pub fn hint_options(hand: &[HeiwuCard], leading: Option<&[HeiwuCard]>) -> Vec<Vec<HeiwuCard>> {
    // 同点数按实际牌号取牌，保证不依赖调用方传入的顺序，黑桃 5 最后使用。
    let mut hand = hand.to_vec();
    hand.sort_unstable();
    let mut candidates: Vec<_> = legal_plays(&hand, leading).collect();
    candidates.sort_by_key(|(play, _)| (Reverse(play.count), play.strength));
    let has_black_five = hand.contains(&HeiwuCard::SPADE_FIVE);
    let mut options = Vec::with_capacity(candidates.len());
    for (_, cards) in candidates {
        let mut cards: Vec<_> = cards.into_iter().map(|card| HeiwuCard(card.0)).collect();
        if has_black_five
            && !cards.contains(&HeiwuCard::SPADE_FIVE)
            && let Some(index) = cards
                .iter()
                .position(|card| card.rank() == HeiwuCard::FIVE_RANK)
        {
            options.push(cards.clone());
            cards[index] = HeiwuCard::SPADE_FIVE;
        }
        options.push(cards);
    }
    options
}

pub fn suggest_action(hand: &[HeiwuCard], leading: Option<&[HeiwuCard]>) -> HeiwuAction {
    legal_plays(hand, leading)
        .max_by_key(|(play, _)| (play.count, u8::MAX - play.strength))
        .map_or(HeiwuAction::Pass, |(_, cards)| {
            HeiwuAction::Play(cards.into_iter().map(|card| HeiwuCard(card.0)).collect())
        })
}
