use super::migration;
use super::state::{LocalPlayerProfile, PlayerRatingProfile};
use crate::player::{PlayerIdentity, config_file};
use leocard_platform::storage as fs;
use leocard_protocol::{PlayerGameStats, PlayerInteractionStats, PlayerStats};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

const PROFILE_HEADER: &[u8] = b"LeoCard/profile/v11\0";

fn player_profile_path() -> Result<PathBuf, String> {
    config_file("profile.dat").ok_or_else(|| "无法确定玩家档案目录".to_owned())
}

pub(super) fn decode_exact<T: DeserializeOwned>(bytes: &[u8]) -> Result<T, String> {
    let (value, rest) =
        postcard::take_from_bytes(bytes).map_err(|error| format!("玩家档案已损坏：{error}"))?;
    if !rest.is_empty() {
        return Err("玩家档案包含多余数据".to_owned());
    }
    Ok(value)
}

#[derive(Deserialize, Serialize)]
struct StoredProfile<R> {
    secret_key: [u8; 32],
    rating: R,
    interactions: Option<PlayerInteractionStats>,
    games: BTreeMap<String, GameBlock>,
}

#[derive(Deserialize, Serialize)]
struct GameBlock {
    version: u16,
    data: Vec<u8>,
}

// 固定的存档键独立于 GameKind 的枚举顺序。每个数据块单独编码，长度由 Vec 记录。
macro_rules! game_blocks {
    ($($game:ident: $version:literal),+ $(,)?) => {
        fn encode_games(stats: &PlayerGameStats) -> Result<BTreeMap<String, GameBlock>, postcard::Error> {
            let mut blocks = BTreeMap::new();
            $(if let Some(value) = &stats.$game {
                blocks.insert(stringify!($game).to_owned(), GameBlock {
                    version: $version,
                    data: postcard::to_allocvec(value)?,
                });
            })+
            Ok(blocks)
        }

        fn decode_games(blocks: BTreeMap<String, GameBlock>) -> Result<PlayerGameStats, String> {
            let mut stats = PlayerGameStats::default();
            for (name, block) in blocks {
                match (name.as_str(), block.version) {
                    $((stringify!($game), $version) => stats.$game = Some(decode_exact(&block.data)?),)+
                    _ => return Err(format!("不支持的游戏档案：{name} v{}", block.version)),
                }
            }
            Ok(stats)
        }
    }
}

game_blocks! {
    qigui523: 1,
    texas: 1,
    shengji: 1,
    uno: 1,
    mahjong: 1,
    mc_guess: 1,
    blackjack: 1,
    doudizhu: 1,
    guandan: 1,
    mahjong_link: 1,
}

impl LocalPlayerProfile {
    pub fn load_or_create() -> Result<Self, String> {
        Self::load_or_create_at(&player_profile_path()?)
    }

    fn load_or_create_at(path: &Path) -> Result<Self, String> {
        let result = match fs::read(path) {
            Ok(bytes) => {
                if let Some(data) = bytes.strip_prefix(PROFILE_HEADER) {
                    let stored: StoredProfile<PlayerRatingProfile> = decode_exact(data)?;
                    return Ok(Self {
                        identity: PlayerIdentity::from_secret_bytes(stored.secret_key),
                        rating: stored.rating,
                        public_profile: Default::default(),
                        stats: PlayerStats {
                            interactions: stored.interactions,
                            games: decode_games(stored.games)?,
                        },
                    });
                }
                migration::decode(&bytes)?
            }
            Err(error) if error.kind() == ErrorKind::NotFound => Self::new(
                PlayerIdentity::generate().map_err(|error| format!("无法生成玩家身份：{error}"))?,
            ),
            Err(error) => return Err(format!("无法读取玩家档案：{error}")),
        };
        result.save_at(path)?;
        Ok(result)
    }

    pub fn save(&self) -> Result<(), String> {
        self.save_at(&player_profile_path()?)
    }

    fn save_at(&self, path: &Path) -> Result<(), String> {
        let stored = StoredProfile {
            secret_key: self.identity.secret_bytes(),
            rating: &self.rating,
            interactions: self.stats.interactions,
            games: encode_games(&self.stats.games)
                .map_err(|error| format!("游戏统计编码失败：{error}"))?,
        };
        let mut bytes = PROFILE_HEADER.to_vec();
        bytes.extend(
            postcard::to_allocvec(&stored).map_err(|error| format!("玩家档案编码失败：{error}"))?,
        );
        fs::write_atomic(path, bytes).map_err(|error| format!("无法保存玩家档案：{error}"))
    }
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
