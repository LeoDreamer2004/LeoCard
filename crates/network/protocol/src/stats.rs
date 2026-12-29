use crate::{PlayerInteractionStats, PublicProfile};
use leocard_blackjack::BlackjackProfileStats;
use leocard_doudizhu::DoudizhuProfileStats;
use leocard_game_common::{ActionTimeProfile, PlayerId};
use leocard_guandan::GuandanProfileStats;
use leocard_mahjong::MahjongProfileStats;
use leocard_mahjong_link::MahjongLinkProfileStats;
use leocard_mc_guess::McGuessProfileStats;
use leocard_qigui523::QiGui523ProfileStats;
use leocard_shengji::ShengjiProfileStats;
use leocard_texas_holdem::TexasProfileStats;
use leocard_uno::UnoProfileStats;
use serde::{Deserialize, Serialize};

/// 仅在加入房间时提交完整统计，房主随后只同步变动的部分。
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct JoinProfile {
    pub public: PublicProfile,
    pub stats: PlayerStats,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct PlayerStats {
    pub interactions: Option<PlayerInteractionStats>,
    pub games: PlayerGameStats,
}

/// 每项统计使用绝对值，重发同一更新不会重复累计。
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct StatsUpdate {
    pub player: PlayerId,
    pub change: StatsChange,
}

impl StatsUpdate {
    pub fn full(player: PlayerId, stats: &PlayerStats) -> Self {
        Self {
            player,
            change: StatsChange::Full(Box::new(stats.clone())),
        }
    }
}

macro_rules! game_stats {
    ($($field:ident: $kind:ident($stats:ty)),+ $(,)?) => {
        /// None 表示尚无该游戏的记录，和零次统计有区别。
        #[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
        pub struct PlayerGameStats {
            $(pub $field: Option<$stats>,)+
        }

        #[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
        pub enum StatsChange {
            Full(Box<PlayerStats>),
            Interactions(Option<PlayerInteractionStats>),
            $($kind(Option<$stats>),)+
        }

        impl PlayerStats {
            pub fn apply(&mut self, change: StatsChange) {
                match change {
                    StatsChange::Full(stats) => *self = *stats,
                    StatsChange::Interactions(stats) => self.interactions = stats,
                    $(StatsChange::$kind(stats) => self.games.$field = stats,)+
                }
            }

            pub fn changes_since(&self, player: PlayerId, old: &Self, updates: &mut Vec<StatsUpdate>) {
                if self.interactions != old.interactions {
                    updates.push(StatsUpdate { player, change: StatsChange::Interactions(self.interactions) });
                }
                $(if self.games.$field != old.games.$field {
                    updates.push(StatsUpdate { player, change: StatsChange::$kind(self.games.$field.clone()) });
                })+
            }
        }

        impl PlayerGameStats {
            pub fn longest_action_millis(&self) -> u64 {
                [$(self.$field.as_ref().map(|stats| stats.action_time_stats().longest_millis),)+]
                    .into_iter().flatten().max().unwrap_or(0)
            }
        }
    };
}

game_stats! {
    qigui523: QiGui523(QiGui523ProfileStats),
    texas: Texas(TexasProfileStats),
    shengji: Shengji(ShengjiProfileStats),
    uno: Uno(UnoProfileStats),
    mahjong: Mahjong(MahjongProfileStats),
    mc_guess: McGuess(McGuessProfileStats),
    blackjack: Blackjack(BlackjackProfileStats),
    doudizhu: Doudizhu(DoudizhuProfileStats),
    guandan: Guandan(GuandanProfileStats),
    mahjong_link: MahjongLink(MahjongLinkProfileStats),
}
