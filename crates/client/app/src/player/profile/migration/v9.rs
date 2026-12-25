//! v9 在各游戏的 v8 统计末尾追加了用时，尚未记录麻将和牌巡数。
use super::super::{StoredGameProfiles, StoredPlayerProfile, StoredRatingProfile};
use super::legacy::{
    BlackjackProfileStats, DoudizhuProfileStats, GuandanProfileStats, MahjongProfileStats,
    McGuessProfileStats, QiGui523ProfileStats, ShengjiProfileStats, TexasProfileStats,
    UnoProfileStats,
};
use super::profile::decode_exact;
use leocard_game_common::{ActionTimeProfile, ActionTimeStats};
use leocard_mahjong_link::MahjongLinkProfileStats;
use leocard_protocol::PlayerInteractionStats;
use serde::Deserialize;

pub(super) const V9_PROFILE_HEADER: &[u8] = b"LeoCard/profile/v9\0";

#[derive(Deserialize)]
struct Timed<T> {
    stats: T,
    action_time: ActionTimeStats,
}

impl<T> Timed<T> {
    fn restore<P: From<T> + ActionTimeProfile>(self) -> P {
        let mut profile = P::from(self.stats);
        *profile.action_time_stats_mut() = self.action_time;
        profile
    }
}

#[derive(Deserialize)]
struct V9PlayerProfile {
    secret_key: [u8; 32],
    rating: StoredRatingProfile,
    interaction_stats: Option<PlayerInteractionStats>,
    games: V9GameProfiles,
}

#[derive(Deserialize)]
struct V9GameProfiles {
    qigui523_stats: Option<Timed<QiGui523ProfileStats>>,
    texas_stats: Option<Timed<TexasProfileStats>>,
    shengji_stats: Option<Timed<ShengjiProfileStats>>,
    uno_stats: Option<Timed<UnoProfileStats>>,
    mahjong_stats: Option<Timed<MahjongProfileStats>>,
    mc_guess_stats: Option<Timed<McGuessProfileStats>>,
    blackjack_stats: Option<Timed<BlackjackProfileStats>>,
    doudizhu_stats: Option<Timed<DoudizhuProfileStats>>,
    guandan_stats: Option<Timed<GuandanProfileStats>>,
    mahjong_link_stats: Option<MahjongLinkProfileStats>,
}

pub(super) fn decode_v9(bytes: &[u8]) -> Result<StoredPlayerProfile, String> {
    let previous: V9PlayerProfile =
        decode_exact(bytes).map_err(|error| format!("玩家档案已损坏：{error}"))?;
    let games = previous.games;
    Ok(StoredPlayerProfile {
        secret_key: previous.secret_key,
        rating: previous.rating,
        interaction_stats: previous.interaction_stats,
        games: StoredGameProfiles {
            qigui523_stats: games.qigui523_stats.map(Timed::restore),
            texas_stats: games.texas_stats.map(Timed::restore),
            shengji_stats: games.shengji_stats.map(Timed::restore),
            uno_stats: games.uno_stats.map(Timed::restore),
            mahjong_stats: games.mahjong_stats.map(Timed::restore),
            mc_guess_stats: games.mc_guess_stats.map(Timed::restore),
            blackjack_stats: games.blackjack_stats.map(Timed::restore),
            doudizhu_stats: games.doudizhu_stats.map(Timed::restore),
            guandan_stats: games.guandan_stats.map(Timed::restore),
            mahjong_link_stats: games.mahjong_link_stats,
        },
    })
}
