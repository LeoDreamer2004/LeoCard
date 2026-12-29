use super::MahjongSession;
use crate::features::MatchSettlement;
use leocard_game_common::PlayerId;
use leocard_mahjong::{MAHJONG_MAJOR_FANS, MahjongProfileStats};
use leocard_protocol::{MahjongEvent, MahjongHandResultView};

impl MahjongSession {
    pub(super) fn record_statistics(&mut self, events: &[MahjongEvent]) {
        let record_profiles = self.room.records_game_progress();
        for event in events {
            match event {
                MahjongEvent::FalseWin { player, .. } if record_profiles => {
                    let stats = self.player_stats(*player);
                    stats.false_wins = stats.false_wins.saturating_add(1);
                }
                MahjongEvent::HandFinished { result } => {
                    if record_profiles {
                        self.record_hand_statistics(result);
                    }
                    if result.match_complete {
                        self.commit_match(&result.match_scores);
                    }
                }
                _ => {}
            }
        }
    }

    fn record_hand_statistics(&mut self, result: &MahjongHandResultView) {
        let mut discarded_into_win = [false; 4];
        for participant in &mut self.room.players {
            let stats = participant
                .stats
                .games
                .mahjong
                .get_or_insert_with(MahjongProfileStats::default);
            stats.hands_played = stats.hands_played.saturating_add(1);
            if result.exhaustive_draw {
                stats.exhaustive_draws = stats.exhaustive_draws.saturating_add(1);
            }
        }
        for winner in &result.winners {
            let turn = self.game().map(|game| game.turn_number(winner.player));
            let stats = self.player_stats(winner.player);
            stats.wins = stats.wins.saturating_add(1);
            if let Some(turn) = turn {
                stats.total_win_turns = stats.total_win_turns.saturating_add(u64::from(turn));
                stats.wins_with_turns = stats.wins_with_turns.saturating_add(1);
            }
            stats.total_win_fan = stats
                .total_win_fan
                .saturating_add(u64::from(winner.score.total_points));
            if let Some(source) = winner.from {
                discarded_into_win[usize::from(source.0)] = true;
            } else {
                stats.self_draws = stats.self_draws.saturating_add(1);
            }
            for fan in &winner.score.fans {
                if let Some(index) = MAHJONG_MAJOR_FANS.iter().position(|item| *item == fan.fan) {
                    stats.major_fan_counts[index] =
                        stats.major_fan_counts[index].saturating_add(u32::from(fan.count));
                }
            }
        }
        for (index, was_source) in discarded_into_win.into_iter().enumerate() {
            if was_source {
                let stats = self.player_stats(PlayerId(index as u8));
                stats.discards_into_win = stats.discards_into_win.saturating_add(1);
            }
        }
    }

    fn player_stats(&mut self, player: PlayerId) -> &mut MahjongProfileStats {
        self.room
            .players
            .iter_mut()
            .find(|participant| participant.id == player)
            .expect("麻将玩家属于当前房间")
            .stats
            .games
            .mahjong
            .get_or_insert_with(MahjongProfileStats::default)
    }
}
