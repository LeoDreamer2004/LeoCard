use crate::DrawGuessRuleSet;
use leocard_game_common::{EscapePoints, ReferenceAwards};

const fn reference_awards(player_count: usize) -> Option<ReferenceAwards> {
    let awards = match player_count {
        2 => ReferenceAwards::new(&[2, -2], 1),
        3 => ReferenceAwards::new(&[2, 0, -2], 1),
        4 => ReferenceAwards::new(&[3, 2, -2, -3], 1),
        5 => ReferenceAwards::new(&[3, 2, 0, -2, -3], 1),
        6 => ReferenceAwards::new(&[5, 3, 1, -1, -3, -5], 1),
        7 => ReferenceAwards::new(&[5, 3, 1, 0, -1, -3, -5], 1),
        8 => ReferenceAwards::new(&[5, 3, 2, 1, -1, -2, -3, -5], 1),
        _ => return None,
    };
    Some(awards.with_loss_relief(player_count >= 4))
}

impl DrawGuessRuleSet {
    fn scale_reference_delta(self, delta: i16) -> i16 {
        if self.rounds >= 3 { delta * 2 } else { delta }
    }

    pub fn escape_points(self, player_count: usize) -> Option<EscapePoints> {
        reference_awards(player_count)?
            .escape_points_with(|delta| self.scale_reference_delta(delta))
    }

    pub fn reference_point_deltas(self, scores: &[u32]) -> Option<Vec<i16>> {
        reference_awards(scores.len())?
            .ranked_with(scores, |delta| self.scale_reference_delta(delta))
    }
}
