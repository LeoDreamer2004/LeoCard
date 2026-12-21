use leocard_game_common::ReferenceAwards;

pub const fn reference_awards(player_count: usize) -> Option<ReferenceAwards> {
    let awards = match player_count {
        2 => ReferenceAwards::new(&[2, -2], 1),
        3 => ReferenceAwards::new(&[2, 0, -2], 1),
        4 => ReferenceAwards::new(&[3, 1, -1, -3], 1),
        5 => ReferenceAwards::new(&[3, 1, 0, -1, -3], 1),
        6 => ReferenceAwards::new(&[5, 3, 1, -1, -3, -5], 1),
        _ => return None,
    };
    Some(awards.with_loss_relief(player_count == 6))
}

/// 按最终牌局得分从高到低计算2–6人局的参考积分变化。
///
/// 并列玩家都取得该并列区间中较高名次的档位。例如四人局的第二、三名
/// 同分时，两人都得到第二名的 `+1`。
pub fn reference_point_deltas(scores: &[u32]) -> Option<Vec<i16>> {
    reference_awards(scores.len())?.ranked(scores)
}
