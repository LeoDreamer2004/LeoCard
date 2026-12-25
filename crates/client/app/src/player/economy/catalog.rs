use self::ShopRarity::{Common, Epic, Fine};
use leocard_game_common::PlayerPersona;
use leocard_protocol::{AvatarFrameId, GameKind};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub enum PropId {
    ObservationLens,
    /// 旧钱包中的道具 ID，保留枚举顺序以读取历史存档。
    #[doc(hidden)]
    ShengjiCardCounter,
    ShengjiMissingSuitCard,
    #[doc(hidden)]
    QiGui523CardCounter,
    UnoJumpInDevice,
    MahjongFanCalculator,
    #[doc(hidden)]
    DoudizhuCardCounter,
    CardCounter,
    AutoEggThrower,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum ShopRarity {
    Common,
    Fine,
    Epic,
}

pub struct ShopProp {
    pub id: PropId,
    /// An empty list denotes a prop available in every game.
    pub games: &'static [GameKind],
    pub name: &'static str,
    pub description: &'static str,
    pub rarity: ShopRarity,
    pub price: u32,
    pub duration_seconds: u64,
}

#[derive(Clone, Copy)]
pub struct ShopAvatarFrame {
    pub id: AvatarFrameId,
    pub name: &'static str,
    pub asset: &'static str,
    pub rarity: ShopRarity,
    pub price: u32,
}

impl ShopAvatarFrame {
    pub const ALL: [Self; 17] = [
        Self::new(AvatarFrameId::Default, "胡桃木", "walnut", Common, 0),
        Self::new(AvatarFrameId::QqAdmin, "大官", "qq-admin", Epic, 10_000),
        Self::new(AvatarFrameId::IronBasin, "铁盆", "iron-basin", Fine, 2_000),
        Self::new(AvatarFrameId::Orange, "橘子", "orange", Fine, 2_000),
        Self::new(AvatarFrameId::Horse, "马儿", "horse", Fine, 2_000),
        Self::new(AvatarFrameId::ChinaRose, "月季", "china-rose", Common, 700),
        Self::new(AvatarFrameId::Cattail, "香蒲", "pvz-cattail", Fine, 2_000),
        Self::new(AvatarFrameId::Study, "知识", "study", Common, 700),
        Self::new(AvatarFrameId::Create, "机械动力", "create", Fine, 2_000),
        Self::new(AvatarFrameId::GregTech, "格雷员工", "gregtech", Fine, 2_000),
        Self::new(AvatarFrameId::Host, "东道主", "host", Fine, 2_000),
        Self::new(
            AvatarFrameId::WhaleGirl,
            "哦鲸鲸",
            "whale-girl",
            Epic,
            10_000,
        ),
        Self::new(AvatarFrameId::Riichi, "立直", "riichi", Fine, 2_000),
        Self::new(AvatarFrameId::Programmer, "码农", "programmer", Common, 700),
        Self::new(AvatarFrameId::Strong, "强壮", "strong", Fine, 2_000),
        Self::new(AvatarFrameId::Table, "桌子", "table", Common, 700),
        Self::new(AvatarFrameId::Chemistry, "化学", "chemistry", Common, 700),
    ];

    const fn new(
        id: AvatarFrameId,
        name: &'static str,
        asset: &'static str,
        rarity: ShopRarity,
        price: u32,
    ) -> Self {
        Self {
            id,
            name,
            asset,
            rarity,
            price,
        }
    }

    pub fn definition(id: AvatarFrameId) -> Self {
        Self::ALL
            .into_iter()
            .find(|frame| frame.id == id)
            .expect("every avatar frame has a shop listing")
    }

    pub(super) fn exclusive_for_name(name: &str) -> Option<AvatarFrameId> {
        match PlayerPersona::from(name) {
            PlayerPersona::Yang120 => Some(AvatarFrameId::Orange),
            PlayerPersona::DreamerLeo => Some(AvatarFrameId::Cattail),
            PlayerPersona::Wpy03 => Some(AvatarFrameId::IronBasin),
            PlayerPersona::SnowyWind => Some(AvatarFrameId::Horse),
            PlayerPersona::Cnofne => Some(AvatarFrameId::Host),
            PlayerPersona::Regular => None,
        }
    }
}

impl PropId {
    pub const ALL: [Self; 6] = [
        Self::ObservationLens,
        Self::CardCounter,
        Self::ShengjiMissingSuitCard,
        Self::UnoJumpInDevice,
        Self::MahjongFanCalculator,
        Self::AutoEggThrower,
    ];

    pub const fn is_consumable(self) -> bool {
        matches!(self, Self::AutoEggThrower)
    }

    pub(crate) const fn canonical(self) -> Self {
        match self {
            Self::ShengjiCardCounter | Self::QiGui523CardCounter | Self::DoudizhuCardCounter => {
                Self::CardCounter
            }
            _ => self,
        }
    }

    pub const fn definition(self) -> ShopProp {
        match self {
            Self::AutoEggThrower => ShopProp {
                id: self,
                games: &[],
                name: "自动砸蛋器",
                description: "消耗一个，向选中的玩家按节奏连发100个鸡蛋，最后以巨型拖鞋收尾。\n长按头像互动菜单中的拖鞋展开砸蛋器后使用。",
                rarity: Fine,
                price: 40,
                duration_seconds: 0,
            },
            Self::CardCounter
            | Self::ShengjiCardCounter
            | Self::QiGui523CardCounter
            | Self::DoudizhuCardCounter => ShopProp {
                id: Self::CardCounter,
                games: &[
                    GameKind::Shengji,
                    GameKind::QiGui523,
                    GameKind::Doudizhu,
                    GameKind::Guandan,
                    GameKind::Heiwu,
                ],
                name: "记牌器",
                description: "购买一次即可在五款游戏中使用，共享一小时有效期，各游戏按自己的规则统计剩余牌。",
                rarity: Common,
                price: 180,
                duration_seconds: 3600,
            },
            Self::MahjongFanCalculator => ShopProp {
                id: self,
                games: &[GameKind::Mahjong],
                name: "算番卡",
                description: "开启「允许错和」时不可用。\n在听牌提示中显示当前牌型自摸与和牌的番数。\n未达到起和番数也会显示，花牌不计入起和门槛。",
                rarity: Common,
                price: 60,
                duration_seconds: 3600,
            },
            Self::UnoJumpInDevice => ShopProp {
                id: self,
                games: &[GameKind::Uno],
                name: "抢出器",
                description: "开启后，在符合抢出规则时自动出牌。\n抢出结果可能受网络延迟影响。",
                rarity: Fine,
                price: 300,
                duration_seconds: 3600,
            },
            Self::ObservationLens => ShopProp {
                id: self,
                games: &[GameKind::Texas],
                name: "观局镜",
                description: "弃牌后，查看仍在对局的玩家胜率。\n仅在弃牌所在下注轮结束后可用，不显示其他玩家的底牌。",
                rarity: Common,
                price: 40,
                duration_seconds: 3600,
            },
            Self::ShengjiMissingSuitCard => ShopProp {
                id: self,
                games: &[GameKind::Shengji],
                name: "缺门卡",
                description: "根据公开跟牌，标记其他玩家已经缺少的副牌花色或主牌。",
                rarity: Common,
                price: 60,
                duration_seconds: 3600,
            },
        }
    }
}
