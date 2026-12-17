use super::{MahjongTileHighlight, WaitScoreCalculator};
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
    waits: [MahjongTileHighlight; 34],
}

impl<'a> TableView<'a> {
    pub fn new(game: &'a MahjongSnapshot, spectating: bool, options: &SpectatorOptions) -> Self {
        let active = spectating && !matches!(game.phase, MahjongPhaseView::Finished { .. });
        let mut view = Self {
            game,
            spectating,
            show_hands: active && options.show_hands,
            waits: [MahjongTileHighlight::None; 34],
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
            let scores = WaitScoreCalculator::new(game);
            for player in game.players.iter().filter(|player| !player.dead_hand) {
                if let Some(hand) = &player.spectator_hand {
                    view.add_waits(player, hand, &scores);
                }
            }
        }
        view
    }

    fn add_waits(
        &mut self,
        player: &MahjongPlayerView,
        hand: &MahjongSpectatorHand,
        scores: &WaitScoreCalculator<'_>,
    ) {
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
            let index = kind.index34().expect("听牌候选不包含花牌");
            // 多家同听时，只要一家点和够八番就保持红色。
            if matches!(self.waits[index], MahjongTileHighlight::Red) {
                continue;
            }
            let score = scores.discard_score(player, &concealed, &hand.melds, kind);
            self.waits[index] = if score.points_without_flowers >= 8 {
                MahjongTileHighlight::Red
            } else {
                MahjongTileHighlight::Yellow
            };
        }
    }

    pub fn hand<'p>(&self, player: &'p MahjongPlayerView) -> Option<&'p MahjongSpectatorHand> {
        player.spectator_hand.as_ref().filter(|_| {
            self.show_hands
                || self
                    .waits
                    .iter()
                    .any(|wait| !matches!(wait, MahjongTileHighlight::None))
        })
    }

    pub fn highlight(&self, kind: impl Into<Option<MahjongTileKind>>) -> MahjongTileHighlight {
        kind.into()
            .and_then(|kind| kind.index34())
            .map(|index| self.waits[index])
            .unwrap_or_default()
    }
}
