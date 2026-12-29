use bevy::image::{ImageLoaderSettings, ImageSampler};
use bevy::prelude::*;
use leocard_protocol::MahjongWinSkinId;

#[derive(Default)]
pub(crate) struct MahjongWinSkinAssets {
    sakura: MahjongWinSkinArt,
    moon: MahjongWinSkinArt,
    thunder: MahjongWinSkinArt,
}

#[derive(Default)]
pub(crate) struct MahjongWinSkinArt {
    pub field: Handle<Image>,
    pub particles: Handle<Image>,
    pub win: Handle<Image>,
    pub self_draw: Handle<Image>,
}

impl MahjongWinSkinAssets {
    pub fn load(server: &AssetServer) -> Self {
        Self {
            sakura: MahjongWinSkinArt::load(server, "sakura"),
            moon: MahjongWinSkinArt::load(server, "moon"),
            thunder: MahjongWinSkinArt::load(server, "thunder"),
        }
    }

    pub fn get(&self, id: MahjongWinSkinId) -> Option<&MahjongWinSkinArt> {
        match id {
            MahjongWinSkinId::Default => None,
            MahjongWinSkinId::Sakura => Some(&self.sakura),
            MahjongWinSkinId::Moon => Some(&self.moon),
            MahjongWinSkinId::Thunder => Some(&self.thunder),
        }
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
