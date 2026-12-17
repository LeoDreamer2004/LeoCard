use crate::{PlayerPublicInfo, Revision};
use leocard_game_common::PlayerId;
use serde::{Deserialize, Serialize};

/// Room controls and roster shared by the lobby, game and spectator clients.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct RoomModerationSnapshot {
    pub host: Option<PlayerId>,
    pub spectator_interactions_blocked: bool,
    pub participants: Vec<RoomParticipant>,
    pub leave_vote: Option<LeaveVoteSnapshot>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct LeaveVoteSnapshot {
    pub id: Revision,
    pub requester: PlayerId,
    pub votes: Vec<(PlayerId, Option<bool>)>,
    pub seconds_left: u8,
}

impl LeaveVoteSnapshot {
    pub fn required(&self) -> usize {
        self.votes.len() / 2 + 1
    }

    pub fn approvals(&self) -> usize {
        self.votes
            .iter()
            .filter(|(_, vote)| *vote == Some(true))
            .count()
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct RoomParticipant {
    pub player: PlayerPublicInfo,
    pub spectating: bool,
    pub connected: bool,
    pub is_bot: bool,
}
