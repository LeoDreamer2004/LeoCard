use crate::play::Play;
use crate::{HeiwuCard, build_deck};
use leocard_game_common::{DeckError, contains_unique_cards, validate_deck};
use serde::{Deserialize, Serialize};
use std::{error::Error, fmt};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Deserialize, Serialize)]
pub enum HeiwuRuleSet {
    Three,
    #[default]
    Four,
}

impl HeiwuRuleSet {
    pub const fn players(self) -> u8 {
        match self {
            Self::Three => 3,
            Self::Four => 4,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Three => "三人黑五",
            Self::Four => "四人黑五",
        }
    }
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
pub enum HeiwuAction {
    Play(Vec<HeiwuCard>),
    Pass,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize, Serialize)]
pub enum HeiwuOutcome {
    RedDealer,
    BlackDealer,
    DealerTeamWins,
    OtherTeamWins,
    Draw,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize, Serialize)]
pub enum HeiwuError {
    NotYourTurn,
    RoundComplete,
    CardsNotHeld,
    InvalidPlay,
    CannotBeat,
    CannotPass,
}

impl fmt::Display for HeiwuError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::NotYourTurn => "还没轮到你出牌",
            Self::RoundComplete => "本局已经结束",
            Self::CardsNotHeld => "所选牌不在手中或有重复",
            Self::InvalidPlay => "所选牌不构成有效牌型",
            Self::CannotBeat => "这手牌压不过上家",
            Self::CannotPass => "领出时不能过牌",
        })
    }
}

impl Error for HeiwuError {}

#[derive(Clone, Debug)]
pub struct HeiwuGame {
    hands: Vec<Vec<HeiwuCard>>,
    dealer: usize,
    black_five: usize,
    current: usize,
    leading: Option<usize>,
    trick_actions: Vec<Option<HeiwuAction>>,
    played: Vec<HeiwuCard>,
    passes: usize,
    finish_order: Vec<usize>,
}

impl HeiwuGame {
    pub fn new(
        deck: Vec<HeiwuCard>,
        dealer: usize,
        rules: HeiwuRuleSet,
    ) -> Result<Self, DeckError> {
        let seats = usize::from(rules.players());
        assert!(dealer < seats);
        validate_deck(&deck, &build_deck())?;
        let mut hands = vec![Vec::new(); seats];
        for (index, card) in deck.into_iter().enumerate() {
            hands[(dealer + index) % seats].push(card);
        }
        for hand in &mut hands {
            hand.sort_unstable_by_key(|card| (card.strength(), *card));
        }
        let holder = |card| {
            hands
                .iter()
                .position(|hand| hand.contains(&card))
                .expect("validated deck")
        };
        Ok(Self {
            dealer,
            black_five: holder(HeiwuCard::SPADE_FIVE),
            current: dealer,
            hands,
            leading: None,
            trick_actions: vec![None; seats],
            played: Vec::with_capacity(54),
            passes: 0,
            finish_order: Vec::with_capacity(seats),
        })
    }

    pub fn hand(&self, seat: usize) -> &[HeiwuCard] {
        &self.hands[seat]
    }

    pub fn current(&self) -> Option<usize> {
        (self.finish_order.len() < self.hands.len()).then_some(self.current)
    }

    pub fn dealer(&self) -> usize {
        self.dealer
    }

    pub fn visible_black_five(&self, viewer: Option<usize>) -> Option<usize> {
        (viewer == Some(self.black_five)
            || !self.hand(self.black_five).contains(&HeiwuCard::SPADE_FIVE))
        .then_some(self.black_five)
    }

    pub fn leading(&self) -> Option<(usize, &[HeiwuCard])> {
        let seat = self.leading?;
        match self.trick_action(seat) {
            Some(HeiwuAction::Play(cards)) => Some((seat, cards)),
            _ => unreachable!("the trick leader played cards"),
        }
    }

    pub fn trick_action(&self, seat: usize) -> Option<&HeiwuAction> {
        self.trick_actions[seat].as_ref()
    }

    pub fn played(&self) -> &[HeiwuCard] {
        &self.played
    }

    pub fn finish_order(&self) -> &[usize] {
        &self.finish_order
    }

    pub fn result(&self) -> Option<(HeiwuOutcome, usize)> {
        if self.current().is_some() {
            return None;
        }
        let first = self.finish_order[0];
        let last = self.finish_order[self.hands.len() - 1];
        let dealer_team = |seat| seat == self.dealer || seat == self.black_five;
        let outcome = if self.dealer == self.black_five {
            if first == self.dealer {
                HeiwuOutcome::RedDealer
            } else if last == self.dealer {
                HeiwuOutcome::BlackDealer
            } else {
                HeiwuOutcome::Draw
            }
        } else if dealer_team(first) == dealer_team(last) {
            HeiwuOutcome::Draw
        } else if dealer_team(first) {
            HeiwuOutcome::DealerTeamWins
        } else {
            HeiwuOutcome::OtherTeamWins
        };
        Some((outcome, self.black_five))
    }

    pub fn next_dealer(&self) -> Option<usize> {
        self.result().map(|(outcome, _)| {
            if outcome == HeiwuOutcome::Draw {
                (self.dealer + 1) % self.hands.len()
            } else {
                self.dealer
            }
        })
    }

    pub fn act(&mut self, seat: usize, action: HeiwuAction) -> Result<(), HeiwuError> {
        if self.current().is_none() {
            return Err(HeiwuError::RoundComplete);
        }
        if seat != self.current {
            return Err(HeiwuError::NotYourTurn);
        }
        match action {
            HeiwuAction::Play(mut cards) => {
                if !contains_unique_cards(&self.hands[seat], &cards) {
                    return Err(HeiwuError::CardsNotHeld);
                }
                let play = Play::classify(&cards).ok_or(HeiwuError::InvalidPlay)?;
                if let Some((_, last)) = self.leading()
                    && !play.beats(Play::classify(last).expect("validated lead"))
                {
                    return Err(HeiwuError::CannotBeat);
                }
                self.hands[seat].retain(|card| !cards.contains(card));
                cards.sort_unstable_by_key(|card| (card.strength(), *card));
                if self.leading.is_none() {
                    self.trick_actions.fill(None);
                }
                self.played.extend_from_slice(&cards);
                self.trick_actions[seat] = Some(HeiwuAction::Play(cards));
                self.leading = Some(seat);
                self.passes = 0;
                if self.hands[seat].is_empty() {
                    self.finish_order.push(seat);
                }
                if self.current().is_some() {
                    self.current = self.next_active(seat);
                    if self.current == seat {
                        self.leading = None;
                    }
                }
            }
            HeiwuAction::Pass => {
                let leader = self.leading.ok_or(HeiwuError::CannotPass)?;
                self.trick_actions[seat].get_or_insert(HeiwuAction::Pass);
                self.current = self.next_active(seat);
                self.passes += 1;
                let active = self.hands.len() - self.finish_order.len();
                if self.passes == active - usize::from(!self.hands[leader].is_empty()) {
                    self.trick_actions.fill(None);
                    self.leading = None;
                    self.passes = 0;
                }
            }
        }
        Ok(())
    }

    fn next_active(&self, seat: usize) -> usize {
        (1..=self.hands.len())
            .map(|offset| (seat + offset) % self.hands.len())
            .find(|&index| !self.hands[index].is_empty())
            .expect("unfinished game has active seats")
    }
}
