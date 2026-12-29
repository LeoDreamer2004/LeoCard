use super::ShopRarity;
use super::storage::EconomyArchive;
use leocard_protocol::MahjongWinSkinId;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Copy)]
pub struct ShopWinSkin {
    pub id: MahjongWinSkinId,
    pub name: &'static str,
    pub description: &'static str,
    pub rarity: ShopRarity,
    pub price: u32,
}

impl ShopWinSkin {
    pub const ALL: [Self; 4] = [
        Self::definition(MahjongWinSkinId::Default),
        Self::definition(MahjongWinSkinId::Sakura),
        Self::definition(MahjongWinSkinId::Moon),
        Self::definition(MahjongWinSkinId::Thunder),
    ];

    pub const fn definition(id: MahjongWinSkinId) -> Self {
        use MahjongWinSkinId::{Default, Moon, Sakura, Thunder};
        use ShopRarity::{Common, Epic, Fine};

        let (name, description, rarity, price) = match id {
            Default => ("默认外观", "原版金色书法", Common, 0),
            Sakura => ("樱落成和", "花枝掠过，落樱成字", Common, 700),
            Moon => ("沧海映月", "月轮升起，双浪合拢", Fine, 2_000),
            Thunder => ("紫电破夜", "紫雷斜切，余光碎裂", Epic, 3_500),
        };
        Self {
            id,
            name,
            description,
            rarity,
            price,
        }
    }
}

#[derive(Clone, Default, Deserialize, Serialize)]
pub(super) struct OwnedWinSkins {
    owned: BTreeSet<MahjongWinSkinId>,
    equipped: MahjongWinSkinId,
}

impl OwnedWinSkins {
    pub(super) fn owns(&self, id: MahjongWinSkinId) -> bool {
        id == MahjongWinSkinId::Default || self.owned.contains(&id)
    }

    pub(super) fn equipped(&self) -> MahjongWinSkinId {
        if self.owns(self.equipped) {
            self.equipped
        } else {
            MahjongWinSkinId::Default
        }
    }
}

impl EconomyArchive {
    pub(super) fn buy_win_skin(&mut self, id: MahjongWinSkinId) -> Result<(), String> {
        if self.win_skins.owns(id) {
            return Err("已拥有这款和牌外观".to_owned());
        }
        self.ledger.spend(ShopWinSkin::definition(id).price)?;
        self.win_skins.owned.insert(id);
        Ok(())
    }

    pub(super) fn equip_win_skin(&mut self, id: MahjongWinSkinId) -> Result<(), String> {
        if !self.win_skins.owns(id) {
            return Err("尚未拥有这款和牌外观".to_owned());
        }
        self.win_skins.equipped = id;
        Ok(())
    }
}
