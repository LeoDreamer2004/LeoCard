use bevy::image::{ImageLoaderSettings, ImageSampler};
use bevy::prelude::*;
use leocard_protocol::MahjongWinSkinId;
use std::collections::BTreeMap;

#[derive(Default)]
pub(crate) struct MahjongWinSkinAssets {
    active: BTreeMap<MahjongWinSkinId, MahjongWinSkinArt>,
}

pub(crate) struct MahjongWinSkinArt {
    pub field: Handle<Image>,
    pub particles: Handle<Image>,
    pub win: Handle<Image>,
    pub self_draw: Handle<Image>,
}

impl MahjongWinSkinAssets {
    pub fn matches(&self, skins: &[MahjongWinSkinId]) -> bool {
        self.active.keys().all(|id| skins.contains(id))
            && skins
                .iter()
                .all(|id| *id == MahjongWinSkinId::Default || self.active.contains_key(id))
    }

    pub fn prepare(&mut self, server: &AssetServer, skins: &[MahjongWinSkinId]) {
        self.active.retain(|id, _| skins.contains(id));
        for &id in skins {
            let name = match id {
                MahjongWinSkinId::Default => continue,
                MahjongWinSkinId::Sakura => "sakura",
                MahjongWinSkinId::Moon => "moon",
                MahjongWinSkinId::Thunder => "thunder",
            };
            self.active
                .entry(id)
                .or_insert_with(|| MahjongWinSkinArt::load(server, name));
        }
    }

    pub fn get(&self, id: MahjongWinSkinId) -> Option<&MahjongWinSkinArt> {
        self.active.get(&id)
    }
}

impl MahjongWinSkinArt {
    fn load(server: &AssetServer, name: &str) -> Self {
        let load = |layer| {
            server
                .load_builder()
                .with_settings(|settings: &mut ImageLoaderSettings| {
                    settings.sampler = ImageSampler::linear();
                })
                .load(format!("ui/mahjong/win-skins/{name}-{layer}.png"))
        };
        Self {
            field: load("field"),
            particles: load("particles"),
            win: load("win"),
            self_draw: load("self-draw"),
        }
    }
}
