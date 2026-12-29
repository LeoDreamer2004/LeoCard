//! 与传输方式无关的联机协议。
//!
//! TCP 层只需读取 4 字节大端长度，再读取对应的 Postcard 负载。业务层始终处理
//! [`ClientMessage`] 和 [`ServerMessage`]。

pub mod achievements;
mod action_timing;
pub mod blackjack;
pub mod discovery;
pub mod doudizhu;
pub mod draw_guess;
pub mod events;
pub mod framing;
pub mod game;
mod game_view;
pub mod guandan;
pub mod heiwu;
pub mod identity;
pub mod mahjong;
pub mod mahjong_link;
pub mod mc_guess;
pub mod messages;
pub mod moderation;
pub mod players;
pub mod qigui523;
pub mod shengji;
mod stats;
#[cfg(test)]
mod tests;
pub mod texas;
pub mod uno;
pub mod violations;

pub use achievements::*;
pub use action_timing::*;
pub use blackjack::*;
pub use discovery::*;
pub use doudizhu::*;
pub use draw_guess::*;
pub use events::*;
pub use framing::*;
pub use game::*;
pub use guandan::*;
pub use heiwu::*;
pub use identity::*;
pub use mahjong::*;
pub use mahjong_link::*;
pub use mc_guess::*;
pub use messages::*;
pub use moderation::*;
pub use players::*;
pub use qigui523::*;
pub use shengji::*;
pub use stats::*;
pub use texas::*;
pub use uno::*;
pub use violations::*;

pub const PROTOCOL_VERSION: u16 = 128;
pub const MAX_FRAME_PAYLOAD: usize = 1024 * 1024;
pub const MAX_PLAYER_NAME_CHARS: usize = 7;
pub const AVATAR_DIMENSION: u32 = 64;
pub const MAX_AVATAR_BYTES: usize = 32 * 1024;
pub const MAX_CHAT_MESSAGE_CHARS: usize = 120;
pub const QUICK_VOICE_COUNT: u8 = 23;
pub const TABLE_SEAT_COUNT: u8 = 6;
