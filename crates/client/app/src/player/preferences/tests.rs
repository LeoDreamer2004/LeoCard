use super::files::PreferenceFiles;
use super::{GlobalPreferences, SavedPreferences};
use leocard_doudizhu::DoudizhuMode;
use std::env;
use std::fs;
use std::path::PathBuf;

struct TestFiles {
    root: PathBuf,
    files: PreferenceFiles,
}

impl TestFiles {
    fn new() -> Self {
        let root = env::temp_dir().join(format!("leocard-preferences-{:016x}", fastrand::u64(..)));
        fs::create_dir_all(&root).unwrap();
        Self {
            files: PreferenceFiles::new(root.join("preferences")),
            root,
        }
    }

    fn path(&self, name: &str) -> PathBuf {
        self.root.join("preferences").join(name)
    }
}

impl Drop for TestFiles {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn saved_preferences() -> SavedPreferences {
    let mut preferences = SavedPreferences::default();
    preferences.global.player_name = "保留的玩家".to_owned();
    preferences.global.avatar_png = Some(vec![1, 2, 3, 4]);
    preferences.global.audio_volume = 0.37;
    preferences.games.texas.host_rules.starting_chips = 50;
    preferences.games.texas.host_rules.squid_markers = 2;
    preferences.games.texas.host_rules.omaha = true;
    preferences.games.texas.host_rules.fixed_limit = true;
    preferences.games.shengji.host_rules.bottom_copy = true;
    preferences.games.mc_guess.host_rules.graph.temperature = 8;
    preferences
}

#[test]
fn invalid_game_rules_reset_only_that_game_and_rule_saves_leave_global_bytes_unchanged() {
    let directory = TestFiles::new();
    let saved = saved_preferences();
    directory.files.save_global(&saved.global).unwrap();
    directory.files.save_games(&saved.games).unwrap();
    let global = fs::read(directory.path("global.json")).unwrap();
    fs::write(
        directory.path("games/texas_holdem.json"),
        b"{\"host_rules\":{}}",
    )
    .unwrap();
    let restored = directory.files.load().unwrap();
    assert_eq!(restored.global.avatar_png, saved.global.avatar_png);
    assert_eq!(
        restored.games.texas.host_rules,
        SavedPreferences::default().games.texas.host_rules
    );
    assert_eq!(
        restored.games.shengji.host_rules,
        saved.games.shengji.host_rules
    );
    directory.files.save_games(&restored.games).unwrap();
    assert_eq!(fs::read(directory.path("global.json")).unwrap(), global);
}

#[test]
fn doudizhu_preferences_default_and_persist_without_changing_existing_files() {
    let directory = TestFiles::new();
    let saved = saved_preferences();
    directory.files.save_global(&saved.global).unwrap();
    directory.files.save_games(&saved.games).unwrap();
    fs::remove_file(directory.path("games/doudizhu.json")).unwrap();
    let global = fs::read(directory.path("global.json")).unwrap();
    let texas = fs::read(directory.path("games/texas_holdem.json")).unwrap();
    let mut restored = directory.files.load().unwrap();
    assert_eq!(restored.games.doudizhu.host_rules.mode, DoudizhuMode::Three);
    restored.games.doudizhu.mode_rules[0].rounds = 2;
    restored.games.doudizhu.mode_rules[1].rounds = 4;
    restored.games.doudizhu.mode_rules[1].allow_single_wings = true;
    restored.games.doudizhu.host_rules.mode = DoudizhuMode::Four;
    restored.games.doudizhu.host_rules.rounds = 4;
    restored.games.doudizhu.host_rules.allow_single_wings = true;
    directory.files.save_games(&restored.games).unwrap();
    let restored = directory.files.load().unwrap();
    assert_eq!(restored.games.doudizhu.host_rules.mode, DoudizhuMode::Four);
    let modes = restored.games.doudizhu.remembered_modes();
    assert_eq!(modes[0].mode, DoudizhuMode::Three);
    assert_eq!(modes[0].rounds, 2);
    assert_eq!(modes[1].mode, DoudizhuMode::Four);
    assert_eq!(modes[1].rounds, 4);
    assert!(modes[1].allow_single_wings);
    assert!(!modes[0].allow_single_wings);
    assert_eq!(fs::read(directory.path("global.json")).unwrap(), global);
    assert_eq!(
        fs::read(directory.path("games/texas_holdem.json")).unwrap(),
        texas
    );
}

#[test]
fn global_fields_default_independently_without_touching_existing_values() {
    let saved: GlobalPreferences = serde_json::from_str(
        r#"{"player_name":"原玩家","avatar_png":[1,2],"turn_notifications":false}"#,
    )
    .unwrap();
    assert_eq!(saved.player_name, "原玩家");
    assert_eq!(saved.avatar_png, Some(vec![1, 2]));
    assert!(!saved.turn_notifications);
    assert!(saved.vsync);
    assert!(saved.mahjong_tile_voices);
    assert!(saved.own_achievement_notifications);
    assert!(saved.other_achievement_notifications);
    assert!(!saved.controls.mahjong_right_click_draw_discard);
    assert_eq!(
        saved.audio_volume,
        GlobalPreferences::default().audio_volume
    );
}

#[test]
fn tile_voice_switch_preserves_old_global_settings_and_persists_independently() {
    let directory = TestFiles::new();
    let saved = saved_preferences();
    let mut old = serde_json::to_value(&saved.global).unwrap();
    old.as_object_mut().unwrap().remove("mahjong_tile_voices");
    fs::create_dir_all(directory.path("global.json").parent().unwrap()).unwrap();
    fs::write(
        directory.path("global.json"),
        serde_json::to_vec(&old).unwrap(),
    )
    .unwrap();
    let mut restored = directory.files.load().unwrap().global;
    assert_eq!(restored.avatar_png, saved.global.avatar_png);
    assert_eq!(restored.player_name, saved.global.player_name);
    assert_eq!(restored.audio_volume, saved.global.audio_volume);
    assert!(restored.mahjong_tile_voices);
    restored.mahjong_tile_voices = false;
    directory.files.save_global(&restored).unwrap();
    let restored = directory.files.load().unwrap().global;
    assert!(!restored.mahjong_tile_voices);
    assert_eq!(
        restored.mahjong_action_voices,
        saved.global.mahjong_action_voices
    );
    assert_eq!(restored.mahjong_fan_voices, saved.global.mahjong_fan_voices);
}

#[test]
fn card_and_mahjong_table_settings_persist_and_reset_independently() {
    let directory = TestFiles::new();
    let mut global = GlobalPreferences {
        table_felt_path: Some(PathBuf::from("cards.png")),
        table_brightness: 0.7,
        mahjong_table_felt_path: Some(PathBuf::from("mahjong.png")),
        mahjong_table_brightness: 0.55,
        power_saving: true,
        ..GlobalPreferences::default()
    };
    directory.files.save_global(&global).unwrap();
    let loaded = directory.files.load().unwrap().global;
    assert_eq!(loaded.table_felt_path, global.table_felt_path);
    assert_eq!(loaded.table_brightness, 0.7);
    assert_eq!(
        loaded.mahjong_table_felt_path,
        global.mahjong_table_felt_path
    );
    assert_eq!(loaded.mahjong_table_brightness, 0.55);
    assert!(loaded.power_saving);

    global.mahjong_table_felt_path = None;
    global.mahjong_table_brightness = GlobalPreferences::default().mahjong_table_brightness;
    directory.files.save_global(&global).unwrap();
    let loaded = directory.files.load().unwrap().global;
    assert_eq!(loaded.table_felt_path, global.table_felt_path);
    assert_eq!(loaded.table_brightness, 0.7);
    assert!(loaded.mahjong_table_felt_path.is_none());
    assert!(loaded.power_saving);
    assert_eq!(
        loaded.mahjong_table_brightness,
        GlobalPreferences::default().mahjong_table_brightness
    );
}
