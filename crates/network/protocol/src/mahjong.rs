use crate::{MatchId, PlayerPublicInfo, PlayerReferenceChange, SeatId};
use leocard_game_common::PlayerId;
use leocard_mahjong::{
    MahjongClaim, MahjongClaimOption, MahjongDiscard, MahjongHandReplacementError,
    MahjongMatchLength, MahjongMatchProgress, MahjongMeld, MahjongPublicMeld, MahjongRuleSet,
    MahjongTile, MahjongTileKind, MahjongWallBreak, MahjongWinRecord, MahjongWind,
};
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct MahjongSnapshot {
    pub match_id: MatchId,
    pub host_port: u16,
    pub you: PlayerId,
    pub host: PlayerId,
    pub rules: MahjongRuleSet,
    pub players: Vec<MahjongPlayerView>,
    pub your_hand: Vec<MahjongTile>,
    pub your_drawn_tile: Option<MahjongTile>,
    pub your_auto_flower: bool,
    pub discards: Vec<MahjongDiscard>,
    pub dealer: PlayerId,
    pub prevalent_wind: MahjongWind,
    pub sequence_index: u8,
    pub current_player: PlayerId,
    pub wall_len: u16,
    pub wall_break: MahjongWallBreak,
    pub wall_tail_drawn: u8,
    pub match_scores: [i32; 4],
    pub pending_claim: Option<MahjongPendingClaimView>,
    pub can_self_draw: bool,
    pub can_legal_self_draw: bool,
    pub concealed_kong_options: Vec<MahjongTileKind>,
    pub added_kong_options: Vec<MahjongTile>,
    pub ready_discards: Vec<MahjongTile>,
    pub phase: MahjongPhaseView,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct MahjongPlayerView {
    pub player: PlayerPublicInfo,
    pub seat: SeatId,
    pub seat_wind: MahjongWind,
    pub concealed_count: u8,
    pub revealed_hand: Option<Vec<MahjongTile>>,
    pub spectator_hand: Option<MahjongSpectatorHand>,
    pub melds: Vec<MahjongPublicMeld>,
    pub flowers: Vec<MahjongTile>,
    pub dead_hand: bool,
    pub declared_ready: bool,
    pub auto_play: bool,
    pub ready: bool,
    pub connected: bool,
}

/// 仅随旁观者的局中快照发送，和规则要求的公开亮牌分开。
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct MahjongSpectatorHand {
    pub tiles: Vec<MahjongTile>,
    pub drawn_tile: Option<MahjongTile>,
    pub melds: Vec<MahjongMeld>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct MahjongPendingClaimView {
    pub source: PlayerId,
    pub tile: MahjongTile,
    pub robbing_kong: bool,
    pub your_options: Vec<MahjongClaimOption>,
    pub can_legal_win: bool,
    pub your_response: Option<MahjongClaim>,
    pub waiting_for: Vec<PlayerId>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct MahjongHandResultView {
    pub winners: Vec<MahjongWinRecord>,
    pub exhaustive_draw: bool,
    pub match_length: MahjongMatchLength,
    pub match_progress: MahjongMatchProgress,
    pub deltas: [i32; 4],
    pub match_scores: [i32; 4],
    pub match_complete: bool,
    pub sequence_index: u8,
    pub reference_changes: Vec<PlayerReferenceChange>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum MahjongPhaseView {
    RollingDice,
    Dealing { batch: u8 },
    ReplacingFlower { player: PlayerId },
    Playing,
    WaitingForClaims,
    Finished { result: MahjongHandResultView },
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum MahjongViolation {
    InvalidPlayer,
    NotPlayersTurn,
    WrongPhase,
    TileNotInHand,
    InvalidClaim,
    AlreadyResponded,
    CannotWin,
    CannotKong,
    InvalidDeveloperHand(MahjongHandReplacementError),
    CannotDeclareReady,
    ReadyHandLocked,
}

impl fmt::Display for MahjongViolation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidDeveloperHand(reason) => return reason.fmt(f),
            Self::InvalidPlayer => "玩家身份无效",
            Self::NotPlayersTurn => "还没有轮到你出牌",
            Self::WrongPhase => "当前阶段不能执行这个操作",
            Self::TileNotInHand => "这张牌不在你的手中",
            Self::InvalidClaim => "当前不能这样吃、碰、杠或和",
            Self::AlreadyResponded => "你已经响应过这张牌",
            Self::CannotWin => "当前手牌不能和牌",
            Self::CannotKong => "当前不能开杠",
            Self::CannotDeclareReady => "当前不能报听",
            Self::ReadyHandLocked => "报听后只能打出刚摸到的牌",
        })
    }
}

impl MahjongSnapshot {
    pub fn your_declared_ready(&self) -> bool {
        self.players
            .iter()
            .any(|player| player.player.id == self.you && player.declared_ready)
    }
}
