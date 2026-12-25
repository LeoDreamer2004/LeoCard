use crate::{MahjongFan, MahjongScoreResult};
use leocard_game_common::ReferenceAwards;
use serde::{Deserialize, Serialize};
use std::cmp::Reverse;
use std::fmt;

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub enum MahjongMatchLength {
    #[default]
    SingleHand,
    EastRound,
    HalfGame,
    FullGame,
}

impl MahjongMatchLength {
    pub const fn hand_count(self) -> u8 {
        match self {
            Self::SingleHand => 1,
            Self::EastRound => 4,
            Self::HalfGame => 8,
            Self::FullGame => 16,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub enum MahjongUmaStyle {
    #[default]
    Balanced,
    FirstPlace,
    AvoidFourth,
}

impl MahjongUmaStyle {
    pub const fn points(self, length: MahjongMatchLength) -> &'static [i16; 4] {
        match (length, self) {
            (MahjongMatchLength::SingleHand, _) => &[0; 4],
            (MahjongMatchLength::EastRound, Self::Balanced) => &[3, 1, -1, -3],
            (MahjongMatchLength::EastRound, Self::FirstPlace) => &[5, 0, -2, -3],
            (MahjongMatchLength::EastRound, Self::AvoidFourth) => &[3, 1, 0, -4],
            (MahjongMatchLength::HalfGame, Self::Balanced) => &[6, 3, -3, -6],
            (MahjongMatchLength::HalfGame, Self::FirstPlace) => &[11, 1, -4, -6],
            (MahjongMatchLength::HalfGame, Self::AvoidFourth) => &[6, 3, 0, -9],
            (MahjongMatchLength::FullGame, Self::Balanced) => &[15, 4, -4, -15],
            (MahjongMatchLength::FullGame, Self::FirstPlace) => &[20, 3, -8, -15],
            (MahjongMatchLength::FullGame, Self::AvoidFourth) => &[15, 7, -2, -20],
        }
    }
}

/// 四人最终分数换算为档案积分。并列时按座次决定马点名次。
pub fn mahjong_reference_deltas(scores: &[i32; 4], rules: MahjongRuleSet) -> [i16; 4] {
    let divisor = match rules.match_length {
        MahjongMatchLength::SingleHand => 8,
        MahjongMatchLength::EastRound => 16,
        MahjongMatchLength::HalfGame => 24,
        MahjongMatchLength::FullGame => 32,
    };
    let awards = rules.reference_awards();
    let mut order = [0, 1, 2, 3];
    order.sort_by_key(|index| (Reverse(scores[*index]), *index));
    let mut deltas = [0; 4];
    for (rank, player) in order.into_iter().enumerate() {
        deltas[player] = (scores[player] / divisor) as i16 + awards.placements[rank];
    }
    awards.apply_loss_relief(&mut deltas);
    deltas
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct MahjongRuleSet {
    pub match_length: MahjongMatchLength,
    pub uma_style: MahjongUmaStyle,
    pub minimum_eight_points: bool,
    pub multiple_winners: bool,
    pub false_win: bool,
    #[serde(default)]
    pub balanced_scoring: bool,
    #[serde(default)]
    pub declared_ready: bool,
    /// 在 8 番起和的基础上提高和牌门槛，不改变结算底分。
    #[serde(default)]
    pub fan_limit: Option<u16>,
}

impl Default for MahjongRuleSet {
    fn default() -> Self {
        Self {
            match_length: MahjongMatchLength::SingleHand,
            uma_style: MahjongUmaStyle::Balanced,
            minimum_eight_points: true,
            multiple_winners: false,
            false_win: false,
            balanced_scoring: false,
            declared_ready: false,
            fan_limit: None,
        }
    }
}

impl MahjongRuleSet {
    pub const PLAYER_COUNT: u8 = 4;
    pub const FAN_LIMIT_OPTIONS: [Option<u16>; 8] = [
        None,
        Some(10),
        Some(12),
        Some(16),
        Some(20),
        Some(24),
        Some(32),
        Some(64),
    ];

    pub fn minimum_fan(self) -> u16 {
        if self.minimum_eight_points {
            self.fan_limit.unwrap_or(8)
        } else {
            0
        }
    }

    pub fn is_legal_score(self, score: &MahjongScoreResult) -> bool {
        score.points_without_flowers >= self.minimum_fan()
    }

    pub const fn reference_awards(self) -> ReferenceAwards {
        let compensation = match self.match_length {
            MahjongMatchLength::SingleHand | MahjongMatchLength::EastRound => 2,
            MahjongMatchLength::HalfGame | MahjongMatchLength::FullGame => 3,
        };
        ReferenceAwards::new(self.uma_style.points(self.match_length), compensation)
            .with_loss_relief(!matches!(self.match_length, MahjongMatchLength::SingleHand))
    }

    pub const fn fan_points(self, fan: MahjongFan) -> u16 {
        match (self.balanced_scoring, fan) {
            (
                true,
                MahjongFan::SevenPairs | MahjongFan::ReversibleTiles | MahjongFan::BigThreeWinds,
            ) => 16,
            (true, MahjongFan::LittleThreeDragons) => 32,
            (true, MahjongFan::BigThreeDragons) => 64,
            (true, MahjongFan::ThreeSuitedTerminalChows) => 24,
            _ => fan.points(),
        }
    }

    pub fn validate(self) -> Result<Self, MahjongRuleError> {
        if self.false_win && !self.minimum_eight_points {
            return Err(MahjongRuleError::FalseWinRequiresMinimum);
        }
        if self.fan_limit.is_some() && !self.minimum_eight_points {
            return Err(MahjongRuleError::FanLimitRequiresMinimum);
        }
        if !Self::FAN_LIMIT_OPTIONS.contains(&self.fan_limit) {
            return Err(MahjongRuleError::InvalidFanLimit);
        }
        Ok(self)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MahjongRuleError {
    FalseWinRequiresMinimum,
    FanLimitRequiresMinimum,
    InvalidFanLimit,
}

impl fmt::Display for MahjongRuleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::FalseWinRequiresMinimum => f.write_str("允许错和依赖 8 番起和"),
            Self::FanLimitRequiresMinimum => f.write_str("番缚依赖 8 番起和"),
            Self::InvalidFanLimit => f.write_str("无效的番缚档位"),
        }
    }
}

impl std::error::Error for MahjongRuleError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_to_one_hand_with_standard_minimum() {
        let rules = MahjongRuleSet::default();
        assert_eq!(rules.match_length.hand_count(), 1);
        assert!(rules.minimum_eight_points);
        assert_eq!(rules.minimum_fan(), 8);
        assert!(!rules.multiple_winners);
        assert!(!rules.false_win);
    }

    #[test]
    fn balance_changes_the_six_fan_values() {
        let standard = MahjongRuleSet::default();
        let balanced = MahjongRuleSet {
            balanced_scoring: true,
            ..standard
        };
        for (fan, original, adjusted) in [
            (MahjongFan::SevenPairs, 24, 16),
            (MahjongFan::LittleThreeDragons, 64, 32),
            (MahjongFan::BigThreeDragons, 88, 64),
            (MahjongFan::ThreeSuitedTerminalChows, 16, 24),
            (MahjongFan::ReversibleTiles, 8, 16),
            (MahjongFan::BigThreeWinds, 12, 16),
        ] {
            assert_eq!(standard.fan_points(fan), original);
            assert_eq!(balanced.fan_points(fan), adjusted);
        }
    }

    #[test]
    fn fan_limit_checks_the_selected_threshold_without_flowers() {
        let mut rules = MahjongRuleSet {
            false_win: true,
            ..Default::default()
        };
        for fan_limit in MahjongRuleSet::FAN_LIMIT_OPTIONS {
            rules.fan_limit = fan_limit;
            assert!(rules.validate().is_ok());
            let minimum = fan_limit.unwrap_or(8);
            let mut score = MahjongScoreResult {
                fans: Vec::new(),
                points_without_flowers: minimum - 1,
                flower_points: 1,
                total_points: minimum,
            };
            assert!(!rules.is_legal_score(&score));
            score.points_without_flowers += 1;
            score.total_points += 1;
            assert!(rules.is_legal_score(&score));
        }
        rules.fan_limit = Some(18);
        assert_eq!(rules.validate(), Err(MahjongRuleError::InvalidFanLimit));
        rules.fan_limit = Some(10);
        rules.false_win = false;
        rules.minimum_eight_points = false;
        assert_eq!(
            rules.validate(),
            Err(MahjongRuleError::FanLimitRequiresMinimum)
        );
    }

    #[test]
    fn false_win_requires_the_minimum() {
        let rules = MahjongRuleSet {
            minimum_eight_points: false,
            false_win: true,
            ..MahjongRuleSet::default()
        };
        assert_eq!(
            rules.validate(),
            Err(MahjongRuleError::FalseWinRequiresMinimum)
        );
    }

    #[test]
    fn escape_compensation_excludes_fourth_place_uma() {
        use MahjongMatchLength::{EastRound, FullGame, HalfGame, SingleHand};
        use MahjongUmaStyle::{AvoidFourth, Balanced, FirstPlace};

        for (match_length, extra) in [
            (SingleHand, -6),
            (EastRound, -6),
            (HalfGame, -9),
            (FullGame, -9),
        ] {
            for uma_style in [Balanced, FirstPlace, AvoidFourth] {
                let rules = MahjongRuleSet {
                    match_length,
                    uma_style,
                    ..Default::default()
                };
                let points = rules.reference_awards().escape_points().unwrap();
                let fourth = uma_style.points(match_length)[3];
                assert_eq!(points.total_delta(), fourth + extra);
                assert_eq!(points.compensation * 3, -extra);
            }
        }
    }

    #[test]
    fn reference_deltas_follow_length_and_uma() {
        let mut rules = MahjongRuleSet::default();
        assert_eq!(
            mahjong_reference_deltas(&[-20, 36, -8, -8], rules),
            [-2, 4, -1, -1]
        );
        assert_eq!(
            mahjong_reference_deltas(&[48, -16, -16, -16], rules),
            [6, -2, -2, -2]
        );
        assert_eq!(mahjong_reference_deltas(&[0; 4], rules), [0; 4]);
        rules.match_length = MahjongMatchLength::EastRound;
        assert_eq!(
            mahjong_reference_deltas(&[100, -24, -96, 20], rules),
            [9, -1, -9, 2]
        );
        rules.uma_style = MahjongUmaStyle::FirstPlace;
        assert_eq!(
            mahjong_reference_deltas(&[100, -24, -96, 20], rules),
            [11, -2, -9, 1]
        );
        rules.uma_style = MahjongUmaStyle::AvoidFourth;
        assert_eq!(
            mahjong_reference_deltas(&[100, -24, -96, 20], rules),
            [9, 0, -10, 2]
        );
        for (length, style, expected) in [
            (
                MahjongMatchLength::HalfGame,
                MahjongUmaStyle::Balanced,
                [10, -3, -9, 3],
            ),
            (
                MahjongMatchLength::HalfGame,
                MahjongUmaStyle::FirstPlace,
                [15, -5, -10, 1],
            ),
            (
                MahjongMatchLength::HalfGame,
                MahjongUmaStyle::AvoidFourth,
                [10, 0, -12, 3],
            ),
            (
                MahjongMatchLength::FullGame,
                MahjongUmaStyle::Balanced,
                [18, -3, -18, 4],
            ),
            (
                MahjongMatchLength::FullGame,
                MahjongUmaStyle::FirstPlace,
                [23, -7, -18, 3],
            ),
            (
                MahjongMatchLength::FullGame,
                MahjongUmaStyle::AvoidFourth,
                [18, -1, -23, 7],
            ),
        ] {
            rules.match_length = length;
            rules.uma_style = style;
            assert_eq!(
                mahjong_reference_deltas(&[100, -24, -96, 20], rules),
                expected
            );
        }
    }
}
