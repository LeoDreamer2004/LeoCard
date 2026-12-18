//! 与具体游戏和业务功能无关的控件、运动效果与共用演出设施。

mod answer_reveal;
mod button_feedback;
mod card_audio;
mod corner_notices;
mod hand;
mod hand_row;
mod hand_style;
pub(crate) mod mahjong;
mod motion;
mod ore;
mod plugin;
mod score_motion;
pub(super) mod seat_transition;
mod seats;
mod state;
pub(super) mod summary;
mod tabletop;
mod turn_border;
pub(super) mod ui;

pub(crate) use answer_reveal::*;
pub(crate) use button_feedback::*;
pub(crate) use card_audio::*;
pub(crate) use corner_notices::CornerNotifications;
pub(crate) use hand::*;
pub(crate) use hand_row::*;
pub(crate) use hand_style::*;
pub(crate) use mahjong::{
    MahjongTileHighlight, MahjongTileMaterial, MahjongTileRestRotation, MahjongTileSurface,
    attach_mahjong_tile_surface, mahjong_local_light,
};
pub(crate) use motion::*;
pub(crate) use ore::OreUiSkin;
pub(super) use plugin::*;
pub(crate) use score_motion::*;
pub(crate) use seat_transition::*;
pub(crate) use seats::*;
pub(super) use state::*;
pub(crate) use summary::*;
pub(crate) use tabletop::*;
pub(crate) use turn_border::*;
pub(crate) use ui::*;
