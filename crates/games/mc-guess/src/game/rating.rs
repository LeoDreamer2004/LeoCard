use crate::{McGuessMode, McGuessRuleSet};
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

fn turn_based_delta(delta: i16, rounds: u8) -> i16 {
    if rounds >= 3 { delta * 2 } else { delta }
}

/// 轮流竞猜的名次分。
pub fn reference_point_deltas(scores: &[u32], rounds: u8) -> Option<Vec<i16>> {
    reference_awards(scores.len())?.ranked_with(scores, |delta| turn_based_delta(delta, rounds))
}

impl McGuessRuleSet {
    fn scale_reference_delta(self, delta: i16) -> i16 {
        match self.mode {
            McGuessMode::TurnBased => turn_based_delta(delta, self.turn_based.rounds),
            McGuessMode::Race => delta,
            McGuessMode::Graph => {
                // 先按节点数取整，再计算轮流首位的倍率。
                let scaled = delta * i16::from(self.graph.nodes) / 16;
                if self.graph.round_robin {
                    scaled * 3
                } else {
                    scaled
                }
            }
        }
    }

    pub fn escape_points(self, player_count: usize) -> Option<EscapePoints> {
        reference_awards(player_count)?
            .escape_points_with(|delta| self.scale_reference_delta(delta))
    }

    pub fn reference_point_deltas(self, scores: &[u32]) -> Option<Vec<i16>> {
        let mut awards = reference_awards(scores.len())?;
        // 轮流首位要打完整桌的局数，40 节点的大图也按长局结算。
        if self.mode == McGuessMode::Graph && (self.graph.round_robin || self.graph.nodes == 40) {
            awards = awards.with_loss_relief(true);
        }
        awards.ranked_with(scores, |delta| self.scale_reference_delta(delta))
    }
}
