use crate::{
    DoudizhuAction, DoudizhuCard, DoudizhuGameState, DoudizhuPhase, DoudizhuPlay, DoudizhuPlayKind,
    DoudizhuRuleSet, DoudizhuSequenceMinimums, classify_with_sequence_minimums,
};
use std::collections::HashSet;

/// Default rule-based robot. Uses only its hand, public table and team membership.
pub fn bot_action(game: &DoudizhuGameState) -> Option<DoudizhuAction> {
    let hand = game.hand(game.current)?;
    match game.phase {
        DoudizhuPhase::Bidding => {
            let power: usize = hand
                .iter()
                .map(|c| if c.rank() >= 12 { 2 } else { 0 })
                .sum();
            let bid = if power >= 8 {
                3
            } else if power >= 5 {
                2
            } else if power >= 3 {
                1
            } else {
                0
            };
            Some(DoudizhuAction::Bid(if bid > game.highest_bid {
                bid
            } else {
                0
            }))
        }
        DoudizhuPhase::Playing => {
            let play = hint(hand, game.table.as_ref().map(|(_, p)| p), game.rules);
            if let Some((leader, _)) = &game.table
                && Some(*leader) != game.landlord
                && Some(game.current) != game.landlord
                && play.as_ref().is_none_or(|p| p.cards.len() != hand.len())
            {
                return Some(DoudizhuAction::Pass);
            }
            Some(play.map_or(DoudizhuAction::Pass, |p| DoudizhuAction::Play(p.cards)))
        }
        DoudizhuPhase::Redeal | DoudizhuPhase::Finished => None,
    }
}

/// Conservative policy for human auto-play and disconnected-player takeover.
/// Downloaded strong models are selected separately by the room host.
pub fn auto_play_action(game: &DoudizhuGameState) -> Option<DoudizhuAction> {
    bot_action(game)
}

pub fn hint(
    hand: &[DoudizhuCard],
    table: Option<&DoudizhuPlay>,
    rules: DoudizhuRuleSet,
) -> Option<DoudizhuPlay> {
    hint_options(hand, table, rules).into_iter().next()
}

/// Distinct suggested responses, ordered by the conservative heuristic policy.
pub fn hint_options(
    hand: &[DoudizhuCard],
    table: Option<&DoudizhuPlay>,
    rules: DoudizhuRuleSet,
) -> Vec<DoudizhuPlay> {
    hint_options_with_sequence_minimums(hand, table, rules, DoudizhuSequenceMinimums::STANDARD)
}

pub fn hint_options_with_sequence_minimums(
    hand: &[DoudizhuCard],
    table: Option<&DoudizhuPlay>,
    rules: DoudizhuRuleSet,
    sequence_minimums: DoudizhuSequenceMinimums,
) -> Vec<DoudizhuPlay> {
    let mut groups = vec![Vec::new(); 15];
    for &card in hand {
        groups[usize::from(card.rank())].push(card);
    }
    let mut candidates = Vec::new();
    let mut add = |cards: Vec<DoudizhuCard>| {
        if let Some(play) = classify_with_sequence_minimums(&cards, rules, sequence_minimums)
            && table.is_none_or(|previous| play.beats(previous))
        {
            candidates.push(play);
        }
    };
    add(hand.to_vec());
    for rank in 0..15 {
        for size in 1..=groups[rank].len() {
            add(groups[rank][..size].to_vec());
        }
        if rank < 13 && groups[rank].len() >= 3 {
            if rules.allows_single_wings() {
                attachments(&groups, rank, rank + 1, 3, 1, 1, &mut add);
            }
            attachments(&groups, rank, rank + 1, 3, 2, 1, &mut add);
        }
        if rank < 13 && groups[rank].len() >= 4 {
            attachments(&groups, rank, rank + 1, 4, 1, 2, &mut add);
            attachments(&groups, rank, rank + 1, 4, 2, 2, &mut add);
        }
    }
    let mut rocket = groups[13].clone();
    rocket.extend_from_slice(&groups[14]);
    add(rocket);
    for (_, width, minimum) in sequence_minimums.patterns() {
        let width = usize::from(width);
        for start in 0..12 {
            for end in start + minimum..=12 {
                if !groups[start..end].iter().all(|g| g.len() >= width) {
                    break;
                }
                add(groups[start..end]
                    .iter()
                    .flat_map(|g| g[..width].iter().copied())
                    .collect());
                if width == 3 {
                    if rules.allows_single_wings() {
                        attachments(&groups, start, end, 3, 1, end - start, &mut add);
                    }
                    attachments(&groups, start, end, 3, 2, end - start, &mut add);
                }
            }
        }
    }
    candidates.sort_by_key(|p| {
        (
            p.cards.len() != hand.len(),
            matches!(p.kind, DoudizhuPlayKind::Bomb | DoudizhuPlayKind::Rocket),
            if table.is_some() {
                p.cards.len()
            } else {
                hand.len() - p.cards.len()
            },
            p.rank,
        )
    });
    let mut seen = HashSet::new();
    candidates.retain(|play| seen.insert(play.cards.clone()));
    candidates
}

fn attachments(
    groups: &[Vec<DoudizhuCard>],
    start: usize,
    end: usize,
    body: usize,
    wing: usize,
    count: usize,
    add: &mut impl FnMut(Vec<DoudizhuCard>),
) {
    let base: Vec<_> = groups[start..end]
        .iter()
        .flat_map(|g| g[..body].iter().copied())
        .collect();
    let available: Vec<_> = groups
        .iter()
        .enumerate()
        .filter(|(r, g)| !(start..end).contains(r) && g.len() >= wing)
        .collect();
    // Each rotation offers a different low-cost wing selection without exponential search.
    for offset in 0..available.len() {
        let mut cards = base.clone();
        let mut needed = count;
        for step in 0..available.len() {
            let (_, group) = available[(offset + step) % available.len()];
            let take = if wing == 1 {
                group.len().min(needed)
            } else {
                2
            };
            cards.extend_from_slice(&group[..take]);
            needed -= if wing == 1 { take } else { 1 };
            if needed == 0 {
                add(cards);
                break;
            }
        }
    }
}
