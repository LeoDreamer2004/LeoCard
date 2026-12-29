use super::GameProfileRows;
use super::rows::{
    ProfileRow, ProfileRowsBuilder, average_or_placeholder, rate_or_placeholder,
    seconds_or_placeholder,
};
use leocard_game_common::{ActionTimeProfile, GameCountStats, PlacementStats, ReferenceStats};
use leocard_mahjong::{MAHJONG_MAJOR_FANS, MahjongProfileStats};

impl GameProfileRows for MahjongProfileStats {
    fn rows(stats: Option<&Self>) -> Vec<ProfileRow> {
        const LABELS: [&str; 15] = [
            "对局数",
            "分数增减",
            "场得分",
            "平均番数",
            "平均和牌巡数",
            "平均顺位",
            "一位率",
            "二位率",
            "三位率",
            "四位率",
            "和牌率",
            "点炮率",
            "自摸率",
            "流局率",
            "错和率",
        ];
        let mut labels = LABELS.to_vec();
        labels.extend(MAHJONG_MAJOR_FANS.iter().map(|fan| fan.name()));
        let action_time = (
            "平均每手用时",
            seconds_or_placeholder(
                stats.and_then(|stats| stats.action_time_stats().average_seconds()),
            ),
        );
        let Some(stats) =
            stats.filter(|stats| stats.completed_games() > 0 || stats.hands_played > 0)
        else {
            return ProfileRowsBuilder::unavailable(&labels, [action_time]);
        };
        let hands = stats.hands_played;
        let mut rows = ProfileRowsBuilder::ranked(
            stats.completed_games(),
            stats.total_reference_delta(),
            "场得分",
            stats.total_match_score as f64,
            stats.placement_counts(),
            &LABELS[6..10],
        )
        .finish();
        rows.splice(
            3..3,
            [
                (
                    "平均番数",
                    average_or_placeholder(stats.total_win_fan, stats.wins),
                ),
                (
                    "平均和牌巡数",
                    average_or_placeholder(stats.total_win_turns, stats.wins_with_turns),
                ),
            ],
        );
        rows.extend(
            [
                ("和牌率", stats.wins),
                ("点炮率", stats.discards_into_win),
                ("自摸率", stats.self_draws),
                ("流局率", stats.exhaustive_draws),
                ("错和率", stats.false_wins),
            ]
            .into_iter()
            .map(|(label, count)| (label, rate_or_placeholder(count, hands))),
        );
        rows.extend(
            MAHJONG_MAJOR_FANS
                .iter()
                .zip(stats.major_fan_counts)
                .map(|(fan, count)| (fan.name(), count.to_string())),
        );
        rows.push(action_time);
        rows
    }
}
