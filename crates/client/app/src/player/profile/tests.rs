use super::*;
use leocard_guandan::GuandanProfileStats;
use leocard_mahjong::MahjongProfileStats;
use leocard_protocol::MatchId;
use std::{env, fs};

#[test]
fn game_profile_timing_and_win_turns_survive_save_and_reload() {
    let directory = env::temp_dir().join(format!("leocard-profile-{:016x}", fastrand::u64(..)));
    fs::create_dir(&directory).unwrap();
    let path = directory.join("profile.dat");
    let profile = LocalPlayerProfile::load_or_create_at(&path).unwrap();
    let key = profile.identity.secret_bytes();
    let mut games = PlayerGameStats {
        mahjong: Some(MahjongProfileStats::default()),
        guandan: Some(GuandanProfileStats::default()),
        ..Default::default()
    };
    let mahjong = games.mahjong.as_mut().unwrap();
    mahjong.total_win_turns = 21;
    mahjong.wins_with_turns = 2;
    let timing = &mut games.guandan.as_mut().unwrap().action_time;
    timing.record(60_250);
    timing.record(750);
    let stats = PlayerStats {
        games,
        interactions: Some(PlayerInteractionStats {
            flowers_received: 3,
            eggs_received: 70,
        }),
    };
    let receipt = MatchId([4; 16]);
    let old = (
        key,
        (815_i32, 9_u32, vec![receipt]),
        stats.interactions,
        &stats.games,
    );
    let mut bytes = b"LeoCard/profile/v10\0".to_vec();
    bytes.extend(postcard::to_allocvec(&old).unwrap());
    fs::write(&path, bytes).unwrap();
    let migrated = LocalPlayerProfile::load_or_create_at(&path).unwrap();
    assert_eq!(migrated.stats, stats);
    assert!(fs::read(&path).unwrap().starts_with(PROFILE_HEADER));

    let restored = LocalPlayerProfile::load_or_create_at(&path).unwrap();
    assert_eq!(restored.identity.secret_bytes(), key);
    assert_eq!(restored.rating.reference_points, 815);
    assert_eq!(restored.rating.completed_games, 9);
    assert!(restored.rating.applied_matches.contains(&receipt));
    assert_eq!(restored.stats, stats);
    fs::remove_dir_all(directory).unwrap();
}
