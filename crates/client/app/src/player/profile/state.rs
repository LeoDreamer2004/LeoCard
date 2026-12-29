//! 本机玩家身份、长期统计与已结算对局记录。

use super::super::PlayerIdentity;
use bevy::prelude::Resource;
use leocard_game_common::PlayerId;
use leocard_protocol::{
    EscapeSettlement, MatchId, PlayerReferenceChange, PlayerStats, PublicProfile,
};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Resource)]
pub struct LocalPlayerProfile {
    pub identity: PlayerIdentity,
    pub rating: PlayerRatingProfile,
    pub public_profile: PublicProfile,
    pub stats: PlayerStats,
}

#[derive(Clone, Default, Deserialize, Serialize)]
pub struct PlayerRatingProfile {
    pub reference_points: i32,
    pub completed_games: u32,
    pub applied_matches: HashSet<MatchId>,
    #[serde(skip)]
    pub last_change: Option<(MatchId, i16)>,
}

impl LocalPlayerProfile {
    pub fn new(identity: PlayerIdentity) -> Self {
        Self {
            identity,
            rating: PlayerRatingProfile::default(),
            public_profile: PublicProfile::default(),
            stats: PlayerStats::default(),
        }
    }

    pub fn apply_finished_match(
        &mut self,
        match_id: MatchId,
        reference_changes: &[PlayerReferenceChange],
    ) -> bool {
        self.apply_reference_changes(match_id, reference_changes, None)
    }

    pub fn apply_escape_settlement(&mut self, receipt: &EscapeSettlement) -> bool {
        self.apply_reference_changes(receipt.id, &receipt.changes, Some(receipt.escaped))
    }

    fn apply_reference_changes(
        &mut self,
        match_id: MatchId,
        reference_changes: &[PlayerReferenceChange],
        escaped: Option<PlayerId>,
    ) -> bool {
        if self.rating.applied_matches.contains(&match_id) {
            return false;
        }
        let profile_id = self.identity.profile_id();
        let Some(change) = reference_changes
            .iter()
            .find(|change| change.profile_id == profile_id)
        else {
            return false;
        };
        self.rating.reference_points = self
            .rating
            .reference_points
            .saturating_add(i32::from(change.delta));
        if escaped.is_none_or(|player| player == change.player) {
            self.rating.completed_games = self.rating.completed_games.saturating_add(1);
        }
        self.rating.applied_matches.insert(match_id);
        self.rating.last_change = Some((match_id, change.delta));
        true
    }

    pub fn reference_points(&self) -> i32 {
        self.rating.reference_points
    }

    pub fn completed_games(&self) -> u32 {
        self.rating.completed_games
    }

    pub fn longest_action_millis(&self) -> u64 {
        self.stats.games.longest_action_millis()
    }

    pub fn sync_stats(&mut self, stats: &PlayerStats) -> bool {
        if self.stats == *stats {
            return false;
        }
        self.stats.clone_from(stats);
        true
    }
}
