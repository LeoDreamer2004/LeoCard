use leocard_game_common::ReferenceAwards;

pub const fn reference_awards(player_count: usize) -> Option<ReferenceAwards> {
    let awards = match player_count {
        1 => ReferenceAwards::new(&[0], 0),
        2 => ReferenceAwards::new(&[2, -2], 1),
        3 => ReferenceAwards::new(&[3, 0, -3], 1),
        4 => ReferenceAwards::new(&[4, 2, -2, -4], 1),
        5 => ReferenceAwards::new(&[4, 2, 0, -2, -4], 1),
        6 => ReferenceAwards::new(&[6, 4, 2, -2, -4, -6], 1),
        _ => return None,
    };
    Some(awards.with_loss_relief(player_count >= 4))
}

pub fn reference_point_deltas(scores: &[u32]) -> Option<Vec<i16>> {
    reference_awards(scores.len())?.ranked(scores)
}
