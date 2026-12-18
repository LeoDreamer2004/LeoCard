mod picking;
mod scores;
mod systems;
mod view;
mod waits;

pub(super) use picking::pick_spread_hands;
pub(crate) use scores::MahjongFanCalculator;
pub(super) use scores::{WaitScoreCalculator, sync_fan_calculator};
use systems::MahjongWaitPopupLink;
pub(super) use systems::{MahjongMatchingTileKind, MahjongReadyHint, sync_mahjong_hover_hints};
pub(super) use view::{add_mahjong_ready_hint, add_mahjong_wait_popup};
use waits::mahjong_current_waits;
pub(super) use waits::mahjong_discard_waits;
