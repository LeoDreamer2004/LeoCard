use std::cmp::Reverse;

/// 逃跑按原始末位分结算，只有额外扣分在其余玩家间均分。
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
    loss_relief: bool,
}

impl ReferenceAwards {
    pub const fn new(placements: &'static [i16], compensation: i16) -> Self {
        Self {
            placements,
            compensation,
            loss_relief: false,
        }
    }

    /// 由各游戏按赛制选择完赛减免，逃跑仍取原始名次分。
    #[must_use]
    pub const fn with_loss_relief(mut self, enabled: bool) -> Self {
        self.loss_relief = enabled;
        self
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
        self.ranked_with(scores, |delta| delta)
    }

    pub fn ranked_with<Score: Ord>(
        self,
        scores: &[Score],
        scale: impl Fn(i16) -> i16,
    ) -> Option<Vec<i16>> {
        let mut deltas = ranked_awards(scores, self.placements)?;
        for delta in &mut deltas {
            *delta = scale(*delta);
        }
        self.apply_loss_relief(&mut deltas);
        Some(deltas)
    }

    pub fn apply_loss_relief(self, deltas: &mut [i16]) {
        if self.loss_relief {
            ease_reference_losses(deltas);
        }
    }
}

/// 在倍率、取整和盈亏限制生效后，尽量让全桌净增 1 分。
/// 优先减免最轻的扣分，同档同分，已有正和时不叠加。
fn ease_reference_losses(deltas: &mut [i16]) {
    let mut total: i32 = deltas.iter().copied().map(i32::from).sum();
    if total > 0 || !deltas.iter().any(|&delta| delta > 0) {
        return;
    }

    // 零和时优先选独自一档的输家。若输家全部并列（如麻将自摸），则奖励独赢者。
    if total == 0 {
        let single_loss = deltas
            .iter()
            .copied()
            .enumerate()
            .filter(|&(_, loss)| loss < 0 && deltas.iter().filter(|&&d| d == loss).count() == 1)
            .max_by_key(|&(_, loss)| loss);
        if let Some((index, _)) = single_loss {
            deltas[index] += 1;
            return;
        }
        let mut winners = deltas.iter_mut().filter(|d| **d > 0);
        if let (Some(winner), None) = (winners.next(), winners.next())
            && *winner < i16::MAX
        {
            *winner += 1;
            return;
        }
    }

    // 取整或德州盈亏限制可能产生净扣分，按档轮流减免，最多减到零。
    let mut losses: Vec<_> = deltas.iter_mut().filter(|delta| **delta < 0).collect();
    losses.sort_unstable_by_key(|delta| Reverse(**delta));
    while total <= 0 {
        for tier in losses.chunk_by_mut(|a, b| **a == **b) {
            if *tier[0] == 0 {
                continue;
            }
            for delta in tier {
                **delta += 1;
                total += 1;
            }
            if total > 0 {
                break;
            }
        }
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
