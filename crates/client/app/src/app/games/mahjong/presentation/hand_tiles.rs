use leocard_mahjong::{MahjongTile, MahjongWinRecord};
use leocard_protocol::MahjongSpectatorHand;

/// Separate the winning tile from the concealed hand. On the table, only a self-draw occupies the drawn slot.
pub(crate) struct MahjongDisplayedHand {
    pub regular: Vec<MahjongTile>,
    pub drawn: Option<MahjongTile>,
}

impl MahjongDisplayedHand {
    pub(in super::super) fn spectator(hand: &MahjongSpectatorHand, separate: bool) -> Self {
        let drawn = if separate {
            hand.drawn_tile.or_else(|| hand.tiles.last().copied())
        } else {
            None
        };
        Self {
            regular: hand
                .tiles
                .iter()
                .copied()
                .filter(|tile| Some(*tile) != drawn)
                .collect(),
            drawn,
        }
    }

    pub(crate) fn new(tiles: &[MahjongTile], winner: Option<&MahjongWinRecord>) -> Self {
        Self {
            regular: tiles
                .iter()
                .copied()
                .filter(|tile| winner.is_none_or(|winner| winner.winning_tile != *tile))
                .collect(),
            drawn: winner
                .filter(|winner| winner.from.is_none())
                .map(|winner| winner.winning_tile),
        }
    }
}
