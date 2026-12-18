use crate::{MatchId, PlayerPublicInfo, SeatId};
use leocard_game_common::PlayerId;
use leocard_heiwu::{HeiwuAction, HeiwuCard, HeiwuOutcome, HeiwuRuleSet};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum HeiwuCommand {
    Act(HeiwuAction),
    SetAutoPlay { enabled: bool },
    UpdateRules(HeiwuRuleSet),
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct HeiwuPlayerView {
    pub player: PlayerPublicInfo,
    pub seat: SeatId,
    pub connected: bool,
    pub ready: bool,
    pub auto_play: bool,
    pub remaining: u8,
    pub trick_action: Option<HeiwuAction>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct HeiwuEvent {
    pub player: PlayerId,
    pub action: HeiwuAction,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct HeiwuResultView {
    pub outcome: HeiwuOutcome,
    pub black_five: PlayerId,
    pub next_dealer: PlayerId,
    pub finish_order: Vec<PlayerId>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct HeiwuSnapshot {
    pub match_id: MatchId,
    pub you: PlayerId,
    pub host: PlayerId,
    pub dealer: PlayerId,
    pub visible_black_five: Option<PlayerId>,
    pub host_port: u16,
    pub rules: HeiwuRuleSet,
    pub players: Vec<HeiwuPlayerView>,
    pub hand: Vec<HeiwuCard>,
    pub played: Vec<HeiwuCard>,
    pub current_player: Option<PlayerId>,
    pub leading: Option<(PlayerId, Vec<HeiwuCard>)>,
    pub result: Option<HeiwuResultView>,
}
