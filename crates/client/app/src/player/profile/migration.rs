//! 0.13.7 的 v10 档案按固定顺序存储十款游戏的数据。
use super::state::LocalPlayerProfile;
use super::storage::decode_exact;
use crate::player::PlayerIdentity;
use leocard_protocol::{PlayerGameStats, PlayerStats};

const V10: &[u8] = b"LeoCard/profile/v10\0";

pub(super) fn decode(bytes: &[u8]) -> Result<LocalPlayerProfile, String> {
    let payload = bytes.strip_prefix(V10).ok_or("不支持此玩家档案版本")?;
    // 单独固定 v10 的字段顺序，新增游戏不应改变这个读取顺序。
    let (
        secret_key,
        rating,
        interactions,
        qigui523,
        texas,
        shengji,
        uno,
        mahjong,
        mc_guess,
        blackjack,
        doudizhu,
        guandan,
        mahjong_link,
    ) = decode_exact(payload)?;
    Ok(LocalPlayerProfile {
        identity: PlayerIdentity::from_secret_bytes(secret_key),
        rating,
        stats: PlayerStats {
            interactions,
            games: PlayerGameStats {
                qigui523,
                texas,
                shengji,
                uno,
                mahjong,
                mc_guess,
                blackjack,
                doudizhu,
                guandan,
                mahjong_link,
            },
        },
        public_profile: Default::default(),
    })
}
