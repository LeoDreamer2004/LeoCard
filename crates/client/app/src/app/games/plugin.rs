//! 棋牌游戏客户端插件组合。

use super::{
    blackjack, doudizhu, draw_guess, guandan, heiwu, mahjong, mahjong_link, mc_guess, qigui523,
    shengji, sync_summary_playback, texas, uno,
};
use crate::app::presentation::update_summary_animation;
use crate::app::runtime::ClientUpdateSet;
use bevy::prelude::*;

pub(crate) struct GamesPlugin;

impl Plugin for GamesPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            blackjack::BlackjackPlugin,
            doudizhu::DoudizhuPlugin,
            draw_guess::DrawGuessPlugin,
            guandan::GuandanPlugin,
            heiwu::HeiwuPlugin,
            mc_guess::McGuessPlugin,
            qigui523::QiGui523Plugin,
            texas::TexasPlugin,
            shengji::ShengjiPlugin,
            uno::UnoPlugin,
            mahjong::MahjongPlugin,
            mahjong_link::MahjongLinkPlugin,
        ))
        .add_systems(
            Update,
            sync_summary_playback
                .in_set(ClientUpdateSet::Sync)
                .before(update_summary_animation),
        );
    }
}
