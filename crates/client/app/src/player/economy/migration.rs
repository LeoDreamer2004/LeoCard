use super::PropId;
use super::storage::{EconomyArchive, EconomyLedger, FORMAT_VERSION};
use leocard_protocol::{AvatarFrameId, ProfileId};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Deserialize)]
struct V7EconomyArchive {
    ledger: EconomyLedger,
    owned_frames: BTreeSet<AvatarFrameId>,
    equipped_frame: AvatarFrameId,
    exclusive_frame: Option<AvatarFrameId>,
    consumables: BTreeMap<PropId, u32>,
}

pub(super) fn decode(
    version: u16,
    payload: &[u8],
    profile_id: ProfileId,
) -> Result<EconomyArchive, String> {
    let archive = match version {
        7 => postcard::from_bytes::<V7EconomyArchive>(payload).map(|previous| EconomyArchive {
            ledger: previous.ledger,
            owned_frames: previous.owned_frames,
            equipped_frame: previous.equipped_frame,
            exclusive_frame: previous.exclusive_frame,
            consumables: previous.consumables,
            win_skins: Default::default(),
        }),
        FORMAT_VERSION => postcard::from_bytes(payload),
        _ => return Err("不支持此钱包版本，原存档已保留".to_owned()),
    }
    .map_err(|error| format!("无法解析钱包：{error}"))?;
    if archive.ledger.profile_id != profile_id {
        return Err("钱包与当前玩家身份不匹配，原存档已保留".to_owned());
    }
    Ok(archive)
}
