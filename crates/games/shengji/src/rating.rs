use crate::{ShengjiHandResult, ShengjiMode, ShengjiRuleSet, ShengjiTeamId};
use leocard_game_common::EscapePoints;

impl ShengjiRuleSet {
    /// 升级按本手当前得分对应的负方计分，额外补偿按人数和牌副数配置。
    pub fn escape_points(self, collecting_score: u32) -> Option<EscapePoints> {
        let compensation = match (self.player_count(), self.deck_count) {
            (4, 2) | (6, 3) => 1,
            (4, 3) | (6, 4) => 2,
            (4, 4) => 3,
            _ => return None,
        };
        let magnitude = reference_point_magnitude(
            collecting_score < self.takeover_score(),
            self.promotion_steps(collecting_score),
        );
        EscapePoints::new(-magnitude, compensation, usize::from(self.player_count()))
    }
}

fn reference_point_magnitude(dealer_won: bool, steps: u8) -> i16 {
    let levels = if dealer_won {
        steps
    } else {
        steps.saturating_add(1)
    };
    i16::from(levels) * 2
}

impl ShengjiHandResult {
    /// 四人标准的守庄升一级和刚好上台按原分结算，其余档位负方每人少扣 1 分。
    pub fn reference_delta(&self, mode: ShengjiMode, team: ShengjiTeamId) -> i16 {
        let magnitude =
            reference_point_magnitude(self.promoted_team == self.dealer_team, self.promoted_steps);
        if team == self.promoted_team {
            magnitude
        } else if mode == ShengjiMode::Classic && magnitude == 2 {
            -magnitude
        } else {
            1 - magnitude
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{ShengjiMode, ShengjiRuleSet};

    #[test]
    fn escape_uses_losing_team_points_and_compensates_all_other_seats() {
        for (mode, deck_count, extra) in [
            (ShengjiMode::Classic, 2, -3),
            (ShengjiMode::Classic, 3, -6),
            (ShengjiMode::Classic, 4, -9),
            (ShengjiMode::SixPlayer, 3, -5),
            (ShengjiMode::SixPlayer, 4, -10),
        ] {
            let rules = ShengjiRuleSet {
                deck_count,
                ..ShengjiRuleSet::for_mode(mode)
            };
            for (score, loss) in [
                (0, -6),
                (rules.takeover_score(), -2),
                (rules.score_step() * 3, -4),
            ] {
                let points = rules.escape_points(score).unwrap();
                assert_eq!(points.total_delta(), loss + extra);
                assert_eq!(
                    points.compensation * i16::from(rules.player_count() - 1),
                    -extra
                );
            }
        }
    }
}
