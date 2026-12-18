//! 与渲染、网络和随机数来源无关的 UNO 规则核心。
//!
//! 牌堆由房主洗牌后传入。核心负责经典 108 张牌的校验、发牌、出牌、罚牌叠加、
//! `+4` 质疑、UNO 宣告/检举，以及最终排名和参考积分计算。

pub mod achievements;

mod bot;
mod card;
mod game;
mod profile;
mod rating;
mod rules;
mod statistics;

pub use bot::{UnoBot, UnoBotAction, UnoBotObservation};
pub use card::{
    UnoCard, UnoCardSide, UnoColor, UnoFace, UnoFlipSide, build_deck, build_deck_for_rules,
    build_flip_dark_sides, build_flip_deck, build_flip_light_sides, build_no_mercy_deck,
    build_reverse_pack, build_stack_pack, build_swap_pack, pair_flip_deck,
};
pub use game::{
    UnoActionOutcome, UnoChallengeResult, UnoDirection, UnoGameError, UnoGameResult, UnoGameState,
    UnoPendingDrawKind, UnoPendingSwap, UnoPhase, UnoPlayedEffect, UnoPlayerState, UnoTurnState,
};
pub use rating::{reference_awards, reference_point_deltas};
pub use rules::{UnoFlipRuleSet, UnoMode, UnoNoMercyRuleSet, UnoRuleError, UnoRuleSet};

pub use statistics::{
    UnoActionContext, UnoActionStatistics, UnoMatchStatistics, UnoPlayerStatistics,
};

pub use profile::UnoProfileStats;
