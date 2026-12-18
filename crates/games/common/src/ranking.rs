/// 末位分由游戏按正常规则结算，只有额外扣分在其余玩家间均分。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EscapePoints {
    pub last_place: i16,
    pub compensation: i16,
    pub extra_delta: i16,
}

impl EscapePoints {
    pub fn new(last_place: i16, compensation: i16, player_count: usize) -> Option<Self> {
        let others = i16::try_from(player_count.checked_sub(1)?).ok()?;
        if compensation < 0 || (others == 0 && compensation != 0) {
            return None;
        }
        let extra_delta = (-compensation).checked_mul(others)?;
        last_place.checked_add(extra_delta)?;
        Some(Self {
            last_place,
            compensation,
            extra_delta,
        })
    }

    pub const fn total_delta(self) -> i16 {
        self.last_place + self.extra_delta
    }
}

/// 名次分按第一名到末名排列，逃跑补偿按每名其他玩家配置。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ReferenceAwards {
    pub placements: &'static [i16],
    compensation: i16,
}

impl ReferenceAwards {
    pub const fn new(placements: &'static [i16], compensation: i16) -> Self {
        Self {
            placements,
            compensation,
        }
    }

    pub fn escape_points(self) -> Option<EscapePoints> {
        self.escape_points_with(|delta| delta)
    }

    pub fn escape_points_with(self, scale: impl Fn(i16) -> i16) -> Option<EscapePoints> {
        // 先按游戏规则换算单人补偿，避免对总额取整后无法均分。
        EscapePoints::new(
            scale(*self.placements.last()?),
            scale(self.compensation),
            self.placements.len(),
        )
    }

    pub fn ranked<Score: Ord>(self, scores: &[Score]) -> Option<Vec<i16>> {
        ranked_awards(scores, self.placements)
    }

    pub fn ranked_with<Score: Ord>(
        self,
        scores: &[Score],
        scale: impl Fn(i16) -> i16,
    ) -> Option<Vec<i16>> {
        let mut deltas = self.ranked(scores)?;
        for delta in &mut deltas {
            *delta = scale(*delta);
        }
        Some(deltas)
    }
}

/// Apply rank awards in input order; tied scores take the highest tied rank.
pub fn ranked_awards<Score: Ord>(scores: &[Score], awards: &[i16]) -> Option<Vec<i16>> {
    if scores.len() != awards.len() || scores.is_empty() {
        return None;
    }
    Some(
        scores
            .iter()
            .map(|score| awards[scores.iter().filter(|other| *other > score).count()])
            .collect(),
    )
}
