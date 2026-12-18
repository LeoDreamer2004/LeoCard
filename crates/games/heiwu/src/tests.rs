use super::*;
use crate::{can_play, hint_options, suggest_action};

fn cards<const COUNT: usize>(ids: [u8; COUNT]) -> [HeiwuCard; COUNT] {
    ids.map(HeiwuCard)
}

fn play<const COUNT: usize>(ids: [u8; COUNT]) -> HeiwuAction {
    HeiwuAction::Play(cards(ids).to_vec())
}

fn fixture(hands: &[&[u8]], holder: usize) -> HeiwuGame {
    HeiwuGame {
        hands: hands
            .iter()
            .map(|hand| hand.iter().copied().map(HeiwuCard).collect())
            .collect(),
        dealer: 0,
        black_five: holder,
        current: 0,
        leading: None,
        trick_actions: vec![None; hands.len()],
        played: Vec::new(),
        passes: 0,
        finish_order: Vec::new(),
    }
}

#[test]
fn play_requires_the_same_shape_and_count_including_bombs() {
    let ascending = cards([4, 12, 16, 20, 24, 28, 32, 36, 40, 44, 48, 0, 52, 53, 8]);
    for pair in ascending.windows(2) {
        assert!(can_play(&pair[1..], Some(&pair[..1])));
        assert!(!can_play(&pair[..1], Some(&pair[1..])));
    }
    assert!(can_play(&cards([8]), Some(&cards([11]))));
    assert!(can_play(&cards([8, 9]), Some(&cards([10, 11]))));
    assert!(!can_play(&cards([53]), Some(&cards([11]))));
    for rank in (0..52).step_by(4).filter(|rank| *rank != 8) {
        assert!(!can_play(&cards([rank + 1]), Some(&cards([rank]))));
        assert!(!can_play(
            &cards([rank + 2, rank + 3]),
            Some(&cards([rank, rank + 1]))
        ));
    }
    assert!(!can_play(&cards([8, 9]), Some(&cards([11]))));
    assert!(!can_play(&cards([8, 9, 10, 11]), Some(&cards([53]))));
    assert!(!can_play(&cards([52, 53]), Some(&cards([10, 11]))));
    assert!(can_play(
        &cards([12, 16, 20, 24, 28]),
        Some(&cards([4, 8, 12, 16, 20]))
    ));
}

#[test]
fn short_straights_and_pair_runs_are_legal_responses_and_suggestions() {
    let low_straight = cards([12, 16, 20]);
    let high_straight = cards([17, 21, 24]);
    let low_pairs = cards([12, 13, 16, 17]);
    let high_pairs = cards([18, 19, 20, 21]);
    for (low, high) in [
        (low_straight.as_slice(), high_straight.as_slice()),
        (low_pairs.as_slice(), high_pairs.as_slice()),
    ] {
        assert!(can_play(low, None));
        assert!(can_play(high, Some(low)));
        assert!(!can_play(low, Some(high)));
        assert!(!can_play(low, Some(low)));
        let mut hand = high.to_vec();
        hand.push(HeiwuCard(53));
        assert_eq!(
            suggest_action(&hand, Some(low)),
            HeiwuAction::Play(high.to_vec())
        );
    }
    assert!(!can_play(&cards([12, 16]), None));
    assert!(!can_play(&cards([12, 16, 24]), None));
    assert!(!can_play(&cards([12, 13, 20, 21]), None));
    assert!(!can_play(&cards([40, 44, 48]), None));
    assert!(!can_play(&cards([24, 28, 32, 36]), Some(&low_straight)));
}

#[test]
fn deal_belongs_to_dealer_and_black_five_is_private_until_played() {
    let mut game = HeiwuGame::new(build_deck(), 2, HeiwuRuleSet::Four).unwrap();
    assert_eq!(game.current(), Some(2));
    assert_eq!(game.hand(2).len(), 14);
    assert_eq!(game.hand(0).len(), 13);
    assert_eq!(game.visible_black_five(Some(2)), None);
    assert_eq!(game.visible_black_five(Some(1)), Some(1));
    assert_eq!(game.act(2, HeiwuAction::Pass), Err(HeiwuError::CannotPass));
    assert_eq!(game.act(2, play([11])), Err(HeiwuError::CardsNotHeld));
    assert_eq!(game.act(1, play([11])), Err(HeiwuError::NotYourTurn));
    game.act(2, play([4])).unwrap();
    game.act(3, HeiwuAction::Pass).unwrap();
    game.act(0, HeiwuAction::Pass).unwrap();
    game.act(1, play([11])).unwrap();
    assert_eq!(game.visible_black_five(None), Some(1));
}

#[test]
fn follow_wind_goes_to_the_next_active_seat_even_on_the_other_team() {
    let mut game = fixture(&[&[8], &[4], &[11], &[12, 13, 16]], 2);
    game.act(0, play([8])).unwrap();
    for seat in [1, 2, 3] {
        game.act(seat, HeiwuAction::Pass).unwrap();
    }
    assert_eq!(game.current(), Some(1));
    assert_eq!(game.leading(), None);
    game.act(1, play([4])).unwrap();
    game.act(2, play([11])).unwrap();
    assert_eq!(game.current(), Some(3));
    game.act(3, HeiwuAction::Pass).unwrap();
    assert_eq!(game.leading(), None);
    for _ in 0..2 {
        assert_eq!(game.leading(), None);
        let action = suggest_action(game.hand(3), game.leading().map(|(_, cards)| cards));
        game.act(3, action).unwrap();
    }
    assert_eq!(game.finish_order(), [0, 1, 2, 3]);
    assert_eq!(game.result(), Some((HeiwuOutcome::DealerTeamWins, 2)));
    assert_eq!(game.next_dealer(), Some(0));
}

#[test]
fn three_player_deal_and_trick_display_follow_active_seats() {
    let game = HeiwuGame::new(build_deck(), 2, HeiwuRuleSet::Three).unwrap();
    assert_eq!(game.current(), Some(2));
    assert!((0..3).all(|seat| game.hand(seat).len() == 18));

    let mut game = fixture(&[&[4, 5], &[12, 13], &[11, 16]], 2);
    game.act(0, play([4])).unwrap();
    game.act(1, play([12])).unwrap();
    game.act(2, play([16])).unwrap();
    assert_eq!(game.trick_action(1), Some(&play([12])));
    game.act(0, HeiwuAction::Pass).unwrap();
    assert_eq!(game.trick_action(0), Some(&play([4])));
    game.act(1, HeiwuAction::Pass).unwrap();
    assert_eq!(game.leading(), None);
    assert!((0..3).all(|seat| game.trick_action(seat).is_none()));
    assert_eq!(game.played(), &cards([4, 12, 16]));
    assert_eq!(game.current(), Some(2));
}

#[test]
fn finish_order_decides_teams_and_solo_outcomes() {
    for (holder, order, outcome, next_dealer) in [
        (0, [0, 1, 2, 3], HeiwuOutcome::RedDealer, 0),
        (0, [1, 2, 3, 0], HeiwuOutcome::BlackDealer, 0),
        (0, [1, 0, 2, 3], HeiwuOutcome::Draw, 1),
        (2, [0, 1, 3, 2], HeiwuOutcome::Draw, 1),
        (2, [1, 0, 2, 3], HeiwuOutcome::Draw, 1),
        (2, [3, 0, 1, 2], HeiwuOutcome::OtherTeamWins, 0),
    ] {
        let mut game = fixture(&[&[], &[], &[], &[]], holder);
        game.finish_order.extend(&order[..3]);
        assert_eq!(game.result(), None);
        game.finish_order.push(order[3]);
        assert_eq!(game.result(), Some((outcome, holder)));
        assert_eq!(game.next_dealer(), Some(next_dealer));
    }
    for (holder, order, expected) in [
        (0, [2, 0, 1], HeiwuOutcome::Draw),
        (1, [0, 2, 1], HeiwuOutcome::Draw),
        (1, [0, 1, 2], HeiwuOutcome::DealerTeamWins),
        (1, [2, 1, 0], HeiwuOutcome::OtherTeamWins),
    ] {
        let mut game = fixture(&[&[], &[], &[]], holder);
        game.finish_order.extend(order);
        assert_eq!(game.result(), Some((expected, holder)));
    }
}

#[test]
fn hints_preserve_the_choice_of_revealing_the_black_five() {
    let hand = cards([11, 4, 12, 16, 20, 8]);
    let options = hint_options(&hand, Some(&cards([9])));
    assert_eq!(options, [vec![HeiwuCard(8)], vec![HeiwuCard::SPADE_FIVE]]);
    let sequences = hint_options(&hand, Some(&cards([0, 5, 10])));
    assert!(sequences.contains(&cards([4, 8, 12]).to_vec()));
    assert!(sequences.contains(&cards([4, 11, 12]).to_vec()));
    assert!(
        sequences
            .iter()
            .all(|play| can_play(play, Some(&cards([0, 5, 10]))))
    );
    assert!(hint_options(&cards([52, 53]), Some(&cards([10, 11]))).is_empty());
}
