use super::MahjongTileHighlight;
use leocard_mahjong::{MahjongTileKind, waiting_tile_kinds};
use leocard_protocol::{
    MahjongPhaseView, MahjongPlayerView, MahjongSnapshot, MahjongSpectatorHand,
};

pub(super) struct SpectatorOptions {
    pub highlight_waits: bool,
    pub show_hands: bool,
}

impl Default for SpectatorOptions {
    fn default() -> Self {
        Self {
            highlight_waits: true,
            show_hands: true,
        }
    }
}

pub(super) struct TableView<'a> {
    pub game: &'a MahjongSnapshot,
    pub spectating: bool,
    pub show_hands: bool,
    waits: [bool; 34],
}

impl<'a> TableView<'a> {
    pub fn new(game: &'a MahjongSnapshot, spectating: bool, options: &SpectatorOptions) -> Self {
        let active = spectating && !matches!(game.phase, MahjongPhaseView::Finished { .. });
        let mut view = Self {
            game,
            spectating,
            show_hands: active && options.show_hands,
            waits: [false; 34],
        };
        if active
            && options.highlight_waits
            && matches!(
                game.phase,
                MahjongPhaseView::Playing
                    | MahjongPhaseView::ReplacingFlower { .. }
                    | MahjongPhaseView::WaitingForClaims
            )
        {
            for hand in game
                .players
                .iter()
                .filter(|player| !player.dead_hand)
                .filter_map(|player| player.spectator_hand.as_ref())
            {
                view.add_waits(hand);
            }
        }
        view
    }

    fn add_waits(&mut self, hand: &MahjongSpectatorHand) {
        // 摸牌后保留摸牌前的听口。吃碰后尚未舍牌时不猜测玩家会打哪张。
        let concealed = hand
            .tiles
            .iter()
            .copied()
            .filter(|tile| Some(*tile) != hand.drawn_tile)
            .map(|tile| tile.kind())
            .collect::<Vec<_>>();
        if concealed.len() % 3 != 1 {
            return;
        }
        for kind in waiting_tile_kinds(&concealed, &hand.melds) {
            if let Some(index) = kind.index34() {
                self.waits[index] = true;
            }
        }
    }

    pub fn hand<'p>(&self, player: &'p MahjongPlayerView) -> Option<&'p MahjongSpectatorHand> {
        player
            .spectator_hand
            .as_ref()
            .filter(|_| self.show_hands || self.waits.contains(&true))
    }

    pub fn highlight(&self, kind: impl Into<Option<MahjongTileKind>>) -> MahjongTileHighlight {
        if kind
            .into()
            .and_then(|kind| kind.index34())
            .is_some_and(|index| self.waits[index])
        {
            MahjongTileHighlight::Red
        } else {
            MahjongTileHighlight::None
        }
    }
}
