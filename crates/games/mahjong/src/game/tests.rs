use super::*;
use crate::{MahjongMeld, MahjongRuleSet, MahjongTile, MahjongTileKind, MahjongWind, build_deck};
use leocard_game_common::PlayerId;
use std::collections::HashSet;

fn finish_dealing(game: &mut MahjongGameState) {
    while matches!(game.phase(), MahjongPhase::Dealing { .. }) {
        game.advance_deal().unwrap();
    }
}

#[test]
fn three_opens_the_opposite_wall_after_three_stacks() {
    let dealer = PlayerId(1);
    let dice = MahjongWallBreak::new([1, 2]).unwrap();
    let deck = build_deck();
    let mut game =
        MahjongGameState::new_with_deck(MahjongRuleSet::default(), deck.clone(), dealer).unwrap();
    assert_eq!(dice.side(dealer), PlayerId(3));
    let first = MahjongWallBreak::STACKS_PER_SIDE * 2 + 6;
    assert_eq!(dice.first_tile_index(dealer), first);
    game.break_wall(dice).unwrap();
    game.advance_deal().unwrap();
    game.advance_deal().unwrap();
    assert_eq!(game.players[1].hand(), &deck[first..first + 4]);
    assert_eq!(game.players[2].hand(), &deck[first + 4..first + 8]);
    assert_eq!(game.pop_wall_tail(), Some(deck[first - 1]));
    assert_eq!(game.wall_tail_drawn(), 1);
    assert_eq!(game.wall_len(), deck.len() - 9);
}

#[test]
fn dealer_jumps_two_stack_tops_and_next_turn_draws_the_third_stack_bottom() {
    let deck = build_deck();
    let dealer = PlayerId(0);
    let mut game =
        MahjongGameState::new_with_deck(MahjongRuleSet::default(), deck.clone(), dealer).unwrap();
    for player in 0..MahjongRuleSet::PLAYER_COUNT {
        game.set_auto_flower(PlayerId(player), false).unwrap();
    }
    // Eleven puts the last three stacks across the end of the physical wall.
    game.break_wall(MahjongWallBreak::new([5, 6]).unwrap())
        .unwrap();
    for _ in 0..12 {
        game.advance_deal().unwrap();
    }
    let [a_top, a_bottom, b_top, b_bottom, c_top, c_bottom] =
        [142, 143, 0, 1, 2, 3].map(|index| deck[index]);

    game.advance_deal().unwrap();
    assert_eq!(&game.players[0].hand()[12..], &[a_top, c_top]);
    assert_eq!(game.last_drawn(), Some(c_top));
    for (index, tile) in [a_bottom, b_top, b_bottom].into_iter().enumerate() {
        let MahjongPhase::Dealing { batch } = *game.phase() else {
            panic!("expected an opening deal");
        };
        assert_eq!(mahjong_deal_wall_gap(batch), Some(52));
        game.advance_deal().unwrap();
        assert_eq!(&game.players[index + 1].hand()[12..], &[tile]);
    }
    assert_eq!(mahjong_deal_wall_gap(16), None);
    finish_dealing(&mut game);
    assert_eq!(
        game.discard(dealer, a_top).unwrap(),
        MahjongActionOutcome::Drew {
            player: PlayerId(1),
            tile: c_bottom,
            origin: MahjongDrawOrigin::Normal,
        }
    );
}

#[test]
fn developer_hand_replacement_swaps_only_with_wall_tiles() {
    let mut game =
        MahjongGameState::new_with_deck(MahjongRuleSet::default(), build_deck(), PlayerId(0))
            .unwrap();
    finish_dealing(&mut game);
    let player = PlayerId(1);
    let old_hand = game.players[player.index()].hand.clone();
    let target = game
        .wall
        .iter()
        .copied()
        .find(|tile| {
            !tile.kind().is_flower() && old_hand.iter().all(|held| held.kind() != tile.kind())
        })
        .unwrap();
    let before_pool = old_hand
        .iter()
        .chain(game.wall.iter())
        .copied()
        .collect::<HashSet<_>>();
    let wall_len = game.wall.len();
    let mut kinds = old_hand.iter().map(|tile| tile.kind()).collect::<Vec<_>>();
    kinds[0] = target.kind();

    game.replace_player_hand_from_wall(player, &kinds).unwrap();

    assert_eq!(game.wall.len(), wall_len);
    assert_eq!(
        game.players[player.index()]
            .hand
            .iter()
            .map(|tile| tile.kind())
            .collect::<Vec<_>>(),
        kinds
    );
    assert!(game.players[player.index()].hand.contains(&target));
    assert!(!game.wall.contains(&target));
    assert_eq!(
        game.players[player.index()]
            .hand
            .iter()
            .chain(game.wall.iter())
            .copied()
            .collect::<HashSet<_>>(),
        before_pool
    );
}

#[test]
fn invalid_developer_hand_replacement_is_atomic() {
    let mut game =
        MahjongGameState::new_with_deck(MahjongRuleSet::default(), build_deck(), PlayerId(0))
            .unwrap();
    finish_dealing(&mut game);
    let player = PlayerId(1);

    let before = game.clone();
    let too_short = game.players[player.index()].hand[1..]
        .iter()
        .map(|tile| tile.kind())
        .collect::<Vec<_>>();
    assert_eq!(
        game.replace_player_hand_from_wall(player, &too_short),
        Err(MahjongGameError::InvalidHandReplacement(
            MahjongHandReplacementError::WrongTileCount {
                expected: 13,
                actual: 12,
            }
        ))
    );
    assert_eq!(game, before);

    let unavailable =
        vec![MahjongTileKind::Wind(MahjongWind::East); game.players[player.index()].hand.len()];
    assert_eq!(
        game.replace_player_hand_from_wall(player, &unavailable),
        Err(MahjongGameError::InvalidHandReplacement(
            MahjongHandReplacementError::TileUnavailable {
                tile: MahjongTileKind::Wind(MahjongWind::East),
                requested: 13,
                available: 4,
            }
        ))
    );
    assert_eq!(game, before);
}

#[test]
fn single_hand_ready_continues_round_rotation_but_resets_match_score() {
    let mut game =
        MahjongGameState::new_with_deck(MahjongRuleSet::default(), build_deck(), PlayerId(2))
            .unwrap();
    finish_dealing(&mut game);
    game.finish_exhaustive_draw().unwrap();
    game.start_next_hand(build_deck()).unwrap();
    assert!(matches!(game.phase(), MahjongPhase::Dealing { batch: 0 }));
    assert_eq!(game.sequence_index(), 1);
    assert_eq!(game.dealer(), PlayerId(3));
    assert_eq!(game.prevalent_wind(), MahjongWind::East);
    assert_eq!(game.match_scores(), &[0; 4]);
}

#[test]
fn false_win_penalty_reveals_and_kills_the_hand() {
    let mut game = MahjongGameState::new_with_deck(
        MahjongRuleSet {
            false_win: true,
            ..MahjongRuleSet::default()
        },
        build_deck(),
        PlayerId(0),
    )
    .unwrap();
    finish_dealing(&mut game);
    let delta = game.apply_false_win(PlayerId(1));
    assert_eq!(delta, [10, -30, 10, 10]);
    assert!(game.players[1].dead_hand);
    assert!(
        game.public_player(PlayerId(0), PlayerId(1))
            .unwrap()
            .revealed_hand
            .is_some()
    );
}

#[test]
fn concealed_kong_kind_is_hidden_from_other_players_until_settlement() {
    let mut game =
        MahjongGameState::new_with_deck(MahjongRuleSet::default(), build_deck(), PlayerId(0))
            .unwrap();
    finish_dealing(&mut game);
    game.players[0]
        .melds
        .push(MahjongMeld::concealed_kong(MahjongTileKind::Dragon(
            crate::MahjongDragon::White,
        )));
    let owner_view = game.public_player(PlayerId(0), PlayerId(0)).unwrap();
    let other_view = game.public_player(PlayerId(1), PlayerId(0)).unwrap();
    assert_eq!(
        owner_view.melds.last().unwrap().tile,
        Some(MahjongTileKind::Dragon(crate::MahjongDragon::White))
    );
    assert_eq!(other_view.melds.last().unwrap().tile, None);
    game.finish_exhaustive_draw().unwrap();
    assert_eq!(
        game.public_player(PlayerId(1), PlayerId(0))
            .unwrap()
            .melds
            .last()
            .unwrap()
            .tile,
        Some(MahjongTileKind::Dragon(crate::MahjongDragon::White))
    );
}

#[test]
fn a_chow_waits_for_a_possible_higher_priority_pung() {
    let mut game =
        MahjongGameState::new_with_deck(MahjongRuleSet::default(), build_deck(), PlayerId(0))
            .unwrap();
    finish_dealing(&mut game);
    for player in &mut game.players {
        player.hand.clear();
    }
    game.players[1].hand.extend([
        MahjongTile::new(
            MahjongTileKind::suited(crate::MahjongSuit::Characters, 2),
            0,
        ),
        MahjongTile::new(
            MahjongTileKind::suited(crate::MahjongSuit::Characters, 3),
            0,
        ),
    ]);
    game.players[2].hand.extend([
        MahjongTile::new(
            MahjongTileKind::suited(crate::MahjongSuit::Characters, 1),
            1,
        ),
        MahjongTile::new(
            MahjongTileKind::suited(crate::MahjongSuit::Characters, 1),
            2,
        ),
    ]);
    let discarded = MahjongTile::new(
        MahjongTileKind::suited(crate::MahjongSuit::Characters, 1),
        0,
    );
    let pending = game.pending_for_discard(0, PlayerId(0), discarded).unwrap();
    assert!(
        pending
            .options_for(PlayerId(1))
            .unwrap()
            .contains(&MahjongClaimOption::Chow { start: 1 })
    );
    assert!(
        pending
            .options_for(PlayerId(2))
            .unwrap()
            .contains(&MahjongClaimOption::Pung)
    );
    assert_eq!(pending.waiting_for(), vec![PlayerId(1), PlayerId(2)]);
}

fn game_waiting_for_win_pung_and_chow() -> MahjongGameState {
    let mut game = MahjongGameState::new_with_deck(
        MahjongRuleSet {
            minimum_eight_points: false,
            ..MahjongRuleSet::default()
        },
        build_deck(),
        PlayerId(0),
    )
    .unwrap();
    finish_dealing(&mut game);
    for player in &mut game.players {
        player.hand.clear();
    }
    let character = |rank| MahjongTileKind::suited(crate::MahjongSuit::Characters, rank);
    game.players[1].hand.extend([
        MahjongTile::new(character(2), 0),
        MahjongTile::new(character(3), 0),
    ]);
    game.players[2].hand.extend([
        MahjongTile::new(character(1), 1),
        MahjongTile::new(character(1), 2),
    ]);
    game.players[3].hand.extend([
        MahjongTile::new(character(2), 1),
        MahjongTile::new(character(3), 1),
        MahjongTile::new(character(4), 0),
        MahjongTile::new(character(5), 0),
        MahjongTile::new(character(6), 0),
        MahjongTile::new(character(7), 0),
        MahjongTile::new(character(8), 0),
        MahjongTile::new(character(9), 0),
        MahjongTile::new(MahjongTileKind::Wind(MahjongWind::East), 0),
        MahjongTile::new(MahjongTileKind::Wind(MahjongWind::East), 1),
        MahjongTile::new(MahjongTileKind::Wind(MahjongWind::East), 2),
        MahjongTile::new(MahjongTileKind::Dragon(crate::MahjongDragon::Red), 0),
        MahjongTile::new(MahjongTileKind::Dragon(crate::MahjongDragon::Red), 1),
    ]);
    let tile = MahjongTile::new(character(1), 0);
    game.discards.push(MahjongDiscard {
        player: PlayerId(0),
        tile,
        claimed_by: None,
        from_drawn: false,
    });
    game.phase =
        MahjongPhase::WaitingForClaims(game.pending_for_discard(0, PlayerId(0), tile).unwrap());
    game
}

#[test]
fn highest_priority_claim_skips_all_lower_players() {
    let mut game = game_waiting_for_win_pung_and_chow();
    let outcome = game
        .respond_to_claim(PlayerId(3), MahjongClaim::Win)
        .unwrap();
    let MahjongActionOutcome::HandFinished(result) = outcome else {
        panic!("the winning claim should resolve immediately");
    };
    assert_eq!(result.winners.len(), 1);
    assert_eq!(result.winners[0].player, PlayerId(3));
}

#[test]
fn next_claim_resolves_as_soon_as_higher_player_passes() {
    let mut game = game_waiting_for_win_pung_and_chow();
    assert_eq!(
        game.respond_to_claim(PlayerId(3), MahjongClaim::Pass)
            .unwrap(),
        MahjongActionOutcome::ClaimRecorded {
            player: PlayerId(3)
        }
    );
    let outcome = game
        .respond_to_claim(PlayerId(2), MahjongClaim::Pung)
        .unwrap();
    assert_eq!(game.turn_number(PlayerId(0)), 2);
    assert_eq!(game.turn_number(PlayerId(2)), 1);
    assert!(matches!(
        outcome,
        MahjongActionOutcome::Claimed {
            player: PlayerId(2),
            claim: MahjongClaim::Pung,
            ..
        }
    ));
}

#[test]
fn flower_replacement_finishes_draw_when_no_tile_remains() {
    for flower_count in 1..=2 {
        for origin in [
            MahjongDrawOrigin::Normal,
            MahjongDrawOrigin::KongReplacement,
        ] {
            let mut game = MahjongGameState::new_with_deck(
                MahjongRuleSet::default(),
                build_deck(),
                PlayerId(0),
            )
            .unwrap();
            finish_dealing(&mut game);
            game.wall = game
                .wall
                .iter()
                .copied()
                .filter(|tile| tile.kind().is_flower())
                .take(flower_count)
                .collect();
            let player = PlayerId(1);
            if origin == MahjongDrawOrigin::Normal {
                game.draw_normal(player).unwrap();
            } else {
                game.draw_replacement(player, origin).unwrap();
            }
            for _ in 0..flower_count {
                assert_eq!(game.advance_flower_replacement().unwrap(), player);
            }
            let MahjongPhase::Finished(result) = game.phase() else {
                panic!("expected exhaustive draw");
            };
            assert!(result.exhaustive_draw);
            assert!(result.winners.is_empty());
            assert_eq!(result.match_progress.completed_hands, 1);
            assert_eq!(game.players[player.index()].flowers.len(), flower_count);
            assert!(game.wall.is_empty());
            assert!(game.last_drawn.is_none());
        }
    }
}
