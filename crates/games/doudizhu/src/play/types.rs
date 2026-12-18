use crate::{DoudizhuCard, DoudizhuMode};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum DoudizhuPlayKind {
    Single,
    Pair,
    Triple,
    TripleSingle,
    TriplePair,
    Straight,
    Pairs,
    Airplane,
    AirplaneSingles,
    AirplanePairs,
    FourSingles,
    FourPairs,
    Bomb,
    Rocket,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DoudizhuSequenceMinimums {
    straight: usize,
    pairs: usize,
}

impl DoudizhuSequenceMinimums {
    pub const STANDARD: Self = Self::new(5, 3);

    pub const fn new(straight: usize, pairs: usize) -> Self {
        assert!(straight >= 3 && straight <= 12);
        assert!(pairs >= 2 && pairs <= 12);
        Self { straight, pairs }
    }

    pub(crate) const fn patterns(self) -> [(DoudizhuPlayKind, u8, usize); 3] {
        [
            (DoudizhuPlayKind::Straight, 1, self.straight),
            (DoudizhuPlayKind::Pairs, 2, self.pairs),
            (DoudizhuPlayKind::Airplane, 3, 2),
        ]
    }
}

impl DoudizhuPlayKind {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Single => "单张",
            Self::Pair => "对子",
            Self::Triple => "三张",
            Self::TripleSingle => "三带一",
            Self::TriplePair => "三带二",
            Self::Straight => "顺子",
            Self::Pairs => "连对",
            Self::Airplane => "飞机",
            Self::AirplaneSingles => "飞机带单",
            Self::AirplanePairs => "飞机带对",
            Self::FourSingles => "四带二",
            Self::FourPairs => "四带两对",
            Self::Bomb => "炸弹",
            Self::Rocket => "王炸",
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct DoudizhuPlay {
    pub cards: Vec<DoudizhuCard>,
    pub kind: DoudizhuPlayKind,
    pub rank: u8,
}

impl DoudizhuPlay {
    pub fn beats(&self, other: &Self) -> bool {
        if other.kind == DoudizhuPlayKind::Rocket {
            return false;
        }
        if self.kind == DoudizhuPlayKind::Rocket {
            return true;
        }
        if self.kind == DoudizhuPlayKind::Bomb {
            return other.kind != DoudizhuPlayKind::Bomb
                || (self.cards.len(), self.rank) > (other.cards.len(), other.rank);
        }
        other.kind != DoudizhuPlayKind::Bomb
            && self.kind == other.kind
            && self.cards.len() == other.cards.len()
            && self.rank > other.rank
    }

    pub fn doubles(&self, mode: DoudizhuMode) -> bool {
        self.kind == DoudizhuPlayKind::Rocket
            || (self.kind == DoudizhuPlayKind::Bomb
                && (mode == DoudizhuMode::Three || self.cards.len() >= 6))
    }
}
