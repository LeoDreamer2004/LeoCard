#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct HeiwuCard(pub u8);

impl HeiwuCard {
    pub const SPADE_FIVE: Self = Self(11);
    pub(crate) const FIVE_RANK: u8 = Self::SPADE_FIVE.rank();

    pub const fn rank(self) -> u8 {
        if self.0 < 52 { self.0 / 4 } else { self.0 - 39 }
    }

    pub const fn strength(self) -> u8 {
        rank_strength(self.rank())
    }
}

pub(crate) const fn rank_strength(rank: u8) -> u8 {
    match rank {
        HeiwuCard::FIVE_RANK => 15,
        0 => 12,
        12 => 11,
        11 => 10,
        13 | 14 => rank,
        _ => rank - 1,
    }
}

pub fn build_deck() -> Vec<HeiwuCard> {
    (0..54).map(HeiwuCard).collect()
}
