use super::rewards::login_day;
use super::storage::{EconomyArchive, FORMAT_VERSION};
use super::{PropId, ShopAvatarFrame, ShopWinSkin, migration};
use AvatarFrameId::{Cattail, Default as DefaultFrame, Horse, Host, IronBasin, Orange};
use leocard_achievements::AchievementTier;
use leocard_game_common::PlayerId;
use leocard_protocol::{
    ACHIEVEMENT_REGISTRY, AvatarFrameId, MahjongWinSkinId, MatchId, PlayerReferenceChange,
    ProfileId,
};
use std::collections::BTreeMap;

fn changes(deltas: &[i16]) -> Vec<PlayerReferenceChange> {
    deltas
        .iter()
        .enumerate()
        .map(|(index, delta)| PlayerReferenceChange {
            player: PlayerId(index as u8),
            profile_id: ProfileId([index as u8 + 1; 32]),
            delta: *delta,
        })
        .collect()
}

#[test]
fn settlement_uses_platform_points_and_the_shared_rounded_down_ticket() {
    let changes = changes(&[5, 0, -1, -4]);
    for (index, expected) in [123, 98, 93, 78].into_iter().enumerate() {
        let mut wallet = EconomyArchive::new(changes[index].profile_id);
        wallet.ledger.coins = 100;
        assert!(wallet.ledger.settle_match(MatchId([1; 16]), &changes));
        assert_eq!(wallet.ledger.coins, expected);
        assert!(!wallet.ledger.settle_match(MatchId([1; 16]), &changes));
        assert_eq!(wallet.ledger.coins, expected);
    }
}

#[test]
fn balances_never_go_below_zero_or_overflow() {
    let changes = changes(&[i16::MIN, i16::MAX]);
    let mut wallet = EconomyArchive::new(changes[0].profile_id);
    wallet.ledger.coins = 3;
    assert!(wallet.ledger.settle_match(MatchId([2; 16]), &changes));
    assert_eq!(wallet.ledger.coins, 0);
    wallet.ledger.change_coins(i64::from(u32::MAX));
    wallet.ledger.change_coins(1500);
    assert_eq!(wallet.ledger.coins, u32::MAX);
    assert!(!wallet.ledger.settle_match(MatchId([3; 16]), &changes[1..]));
    assert!(!wallet.ledger.settled_matches.contains(&MatchId([3; 16])));
}

#[test]
fn daily_login_resets_at_beijing_midnight_and_does_not_replay_on_clock_rollback() {
    assert_eq!(login_day(16 * 3600 - 1), 0);
    assert_eq!(login_day(16 * 3600), 1);
    let mut wallet = EconomyArchive::new(ProfileId([1; 32]));
    assert!(wallet.ledger.reward_daily(1));
    assert!(!wallet.ledger.reward_daily(1));
    assert!(!wallet.ledger.reward_daily(0));
    assert!(wallet.ledger.reward_daily(2));
    assert_eq!(wallet.ledger.coins, 200);
}

#[test]
fn achievement_tiers_pay_once_each() {
    let mut wallet = EconomyArchive::new(ProfileId([1; 32]));
    for (tier, total) in [
        (AchievementTier::Bronze, 50),
        (AchievementTier::Silver, 450),
        (AchievementTier::Gold, 1950),
    ] {
        let definition = ACHIEVEMENT_REGISTRY
            .iter()
            .find(|definition| definition.tier == tier)
            .unwrap();
        assert!(wallet.ledger.reward_achievement(definition));
        assert!(!wallet.ledger.reward_achievement(definition));
        assert_eq!(wallet.ledger.coins, total);
    }
}

#[test]
fn reloading_preserves_reward_and_settlement_receipts() {
    let changes = changes(&[5, -5]);
    let mut wallet = EconomyArchive::new(changes[0].profile_id);
    let definition = &ACHIEVEMENT_REGISTRY[0];
    wallet.ledger.reward_daily(12);
    wallet.ledger.reward_achievement(definition);
    wallet.ledger.settle_match(MatchId([4; 16]), &changes);
    let coins = wallet.ledger.coins;
    let mut reloaded = migration::decode(
        FORMAT_VERSION,
        &postcard::to_allocvec(&wallet).unwrap(),
        wallet.ledger.profile_id,
    )
    .unwrap();
    assert!(!reloaded.ledger.reward_daily(12));
    assert!(!reloaded.ledger.reward_achievement(definition));
    assert!(!reloaded.ledger.settle_match(MatchId([4; 16]), &changes));
    assert_eq!(reloaded.ledger.coins, coins);
}

#[test]
fn win_skins_charge_once_and_keep_the_equipped_choice_on_reload() {
    let profile_id = ProfileId([1; 32]);
    let mut wallet = EconomyArchive::new(profile_id);
    assert_eq!(wallet.win_skins.equipped(), MahjongWinSkinId::Default);
    assert!(wallet.equip_win_skin(MahjongWinSkinId::Sakura).is_err());
    assert!(wallet.buy_win_skin(MahjongWinSkinId::Sakura).is_err());
    assert!(!wallet.win_skins.owns(MahjongWinSkinId::Sakura));

    wallet.ledger.coins = 6_200;
    for (listing, price) in ShopWinSkin::ALL
        .into_iter()
        .skip(1)
        .zip([700, 2_000, 3_500])
    {
        let balance = wallet.ledger.coins;
        assert_eq!(listing.price, price);
        wallet.buy_win_skin(listing.id).unwrap();
        assert!(wallet.buy_win_skin(listing.id).is_err());
        assert_eq!(wallet.ledger.coins, balance - price);
        wallet.equip_win_skin(listing.id).unwrap();
    }
    let payload = postcard::to_allocvec(&wallet).unwrap();
    let mut reloaded = migration::decode(FORMAT_VERSION, &payload, profile_id).unwrap();
    assert_eq!(reloaded.ledger.coins, 0);
    assert_eq!(reloaded.win_skins.equipped(), MahjongWinSkinId::Thunder);
    assert!(reloaded.win_skins.owns(MahjongWinSkinId::Sakura));
    assert!(reloaded.win_skins.owns(MahjongWinSkinId::Moon));
    reloaded.equip_win_skin(MahjongWinSkinId::Default).unwrap();
    assert_eq!(reloaded.win_skins.equipped(), MahjongWinSkinId::Default);
}

#[test]
fn upgrading_v7_wallet_keeps_balance_frames_and_consumables() {
    let profile_id = ProfileId([1; 32]);
    let mut old = EconomyArchive::new(profile_id);
    old.ledger.coins = 5233;
    old.owned_frames.insert(AvatarFrameId::Study);
    old.equipped_frame = AvatarFrameId::Study;
    old.consumables.insert(PropId::AutoEggThrower, 3);
    let payload = postcard::to_allocvec(&(
        &old.ledger,
        &old.owned_frames,
        old.equipped_frame,
        old.exclusive_frame,
        BTreeMap::from([(8_u8, 3_u32)]),
    ))
    .unwrap();
    let migrated = migration::decode(7, &payload, profile_id).unwrap();
    assert_eq!(migrated.ledger.coins, 5233);
    assert_eq!(migrated.owned_frames, old.owned_frames);
    assert_eq!(migrated.equipped_frame, old.equipped_frame);
    assert_eq!(migrated.consumables, old.consumables);
    assert_eq!(migrated.win_skins.equipped(), MahjongWinSkinId::Default);
}

#[test]
fn persona_changes_equip_the_new_frame_and_only_keep_departed_frames_if_owned() {
    let mut wallet = EconomyArchive::new(ProfileId([1; 32]));
    for (name, frame) in [
        ("Yang120", Orange),
        ("DreamerLeo", Cattail),
        ("wpy03", IronBasin),
        ("SnowyWind", Horse),
        ("Cnofne", Host),
    ] {
        let exclusive = ShopAvatarFrame::exclusive_for_name(name);
        assert_eq!(exclusive, Some(frame));
        assert!(wallet.update_exclusive_frame(exclusive));
        assert_eq!(wallet.equipped_frame, frame);
        assert!(wallet.can_use_frame(frame));
        assert!(!wallet.owns_frame(frame));
    }
    let regular = ShopAvatarFrame::exclusive_for_name("玩家");
    assert_eq!(regular, None);
    assert!(wallet.update_exclusive_frame(regular));
    assert_eq!(wallet.equipped_frame, DefaultFrame);
    assert!(!wallet.can_use_frame(Host));

    wallet.owned_frames.insert(Host);
    assert!(wallet.update_exclusive_frame(Some(Host)));
    assert!(wallet.update_exclusive_frame(regular));
    assert_eq!(wallet.equipped_frame, Host);
}

#[test]
fn unsupported_versions_and_wrong_identity_are_rejected() {
    let id = ProfileId([1; 32]);
    let bytes = postcard::to_allocvec(&EconomyArchive::new(id)).unwrap();
    for version in [6, FORMAT_VERSION + 1] {
        assert!(migration::decode(version, &bytes, id).is_err());
    }
    assert!(migration::decode(FORMAT_VERSION, &bytes, ProfileId([2; 32])).is_err());
}
