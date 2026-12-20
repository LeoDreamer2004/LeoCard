use crate::{DoudizhuGameError, DoudizhuMode, DoudizhuResultView, DoudizhuRuleSet};
use leocard_game_common::{PlayerId, ReferenceAwards};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct DoudizhuMatchProgress {
    pub hand_number: u8,
    pub rounds: u8,
    pub player_count: u8,
}

impl DoudizhuMatchProgress {
    pub const fn round(self) -> u8 {
        (self.hand_number - 1) / self.player_count + 1
    }

    pub const fn hand_in_round(self) -> u8 {
        (self.hand_number - 1) % self.player_count + 1
    }

    pub const fn total_hands(self) -> u8 {
        self.rounds * self.player_count
    }

    pub const fn is_last_hand(self) -> bool {
        self.hand_number == self.total_hands()
    }
}

#[derive(Clone, Debug)]
pub struct DoudizhuMatchState {
    progress: DoudizhuMatchProgress,
    first: PlayerId,
    scores: Vec<i32>,
    hand_finished: bool,
}

impl DoudizhuMatchState {
    pub fn new(rules: DoudizhuRuleSet, first: PlayerId) -> Result<Self, DoudizhuGameError> {
        if !rules.is_valid() {
            return Err(DoudizhuGameError::InvalidRules);
        }
        if first.0 >= rules.mode.players() {
            return Err(DoudizhuGameError::InvalidPlayer);
        }
        Ok(Self {
            progress: DoudizhuMatchProgress {
                hand_number: 1,
                rounds: rules.rounds,
                player_count: rules.mode.players(),
            },
            first,
            scores: vec![0; usize::from(rules.mode.players())],
            hand_finished: false,
        })
    }

    pub const fn progress(&self) -> DoudizhuMatchProgress {
        self.progress
    }

    pub const fn first_bidder(&self) -> PlayerId {
        PlayerId((self.first.0 + self.progress.hand_number - 1) % self.progress.player_count)
    }

    pub fn scores(&self) -> &[i32] {
        &self.scores
    }

    pub const fn complete(&self) -> bool {
        self.hand_finished && self.progress.is_last_hand()
    }

    pub fn finish_hand(&mut self, result: &DoudizhuResultView) -> bool {
        if self.hand_finished || result.scores.len() != self.scores.len() {
            return false;
        }
        for (total, score) in self.scores.iter_mut().zip(&result.scores) {
            *total = total.saturating_add(*score);
        }
        self.hand_finished = true;
        true
    }

    pub fn next_hand(&mut self) -> bool {
        if !self.hand_finished || self.progress.is_last_hand() {
            return false;
        }
        self.progress.hand_number += 1;
        self.hand_finished = false;
        true
    }

    pub fn reference_deltas(&self, mode: DoudizhuMode) -> Option<Vec<i16>> {
        if !self.complete() {
            return None;
        }
        mode.reference_awards(self.progress.rounds)
            .ranked(&self.scores)
    }
}

impl DoudizhuMode {
    pub const fn reference_awards(self, rounds: u8) -> ReferenceAwards {
        let awards = match (self, rounds >= 3) {
            (Self::Three, false) => ReferenceAwards::new(&[3, 0, -3], 1),
            (Self::Four, false) => ReferenceAwards::new(&[4, 2, -2, -4], 1),
            (Self::Three, true) => ReferenceAwards::new(&[5, 0, -5], 2),
            (Self::Four, true) => ReferenceAwards::new(&[6, 3, -3, -6], 1),
        };
        awards.with_loss_relief(matches!(self, Self::Four) || rounds >= 3)
    }
}
