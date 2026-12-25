use crate::app::runtime::ClientResource;
use crate::app::shell::UiState;
use bevy::prelude::*;
use leocard_client::{PlayerEconomy, PropId};
use leocard_mahjong::{
    MahjongMeld, MahjongScoreInput, MahjongTileKind, MahjongWinContext, MahjongWinSource,
};
use leocard_protocol::{GameSnapshot, MahjongPlayerView, MahjongSnapshot};

#[derive(Resource, Default)]
pub(crate) struct MahjongFanCalculator {
    pub active: bool,
}

pub(in super::super) fn sync_fan_calculator(
    economy: Res<PlayerEconomy>,
    mut calculator: ResMut<MahjongFanCalculator>,
    client: Option<Res<ClientResource>>,
    mut ui: ResMut<UiState>,
) {
    let active = economy.active(PropId::MahjongFanCalculator);
    if calculator.active != active {
        calculator.active = active;
        if client.is_some_and(|client| {
            client
                .0
                .model()
                .game_snapshot()
                .and_then(GameSnapshot::mahjong)
                .is_some()
        }) {
            ui.dirty = true;
        }
    }
}

pub(in super::super) struct WaitScore {
    pub points_without_flowers: u16,
    pub flower_points: u8,
    pub legal: bool,
}

pub(super) struct WaitScores {
    pub self_draw: WaitScore,
    pub discard: WaitScore,
}

enum WaitTiming {
    CurrentDiscard,
    NextTile { discarded: Option<MahjongTileKind> },
}

pub(in super::super) struct WaitScoreCalculator<'a> {
    game: &'a MahjongSnapshot,
    exposed: [u8; 34],
}

impl<'a> WaitScoreCalculator<'a> {
    pub fn new(game: &'a MahjongSnapshot) -> Self {
        let mut exposed = [0; 34];
        for discard in game
            .discards
            .iter()
            .filter(|discard| discard.claimed_by.is_none())
        {
            if let Some(index) = discard.tile.kind().index34() {
                exposed[index] += 1;
            }
        }
        for meld in game.players.iter().flat_map(|player| &player.melds) {
            if let Some(core) = super::waits::core_meld(meld).filter(|meld| meld.is_open()) {
                for kind in core.tile_kinds() {
                    exposed[kind.index34().expect("副露不包含花牌")] += 1;
                }
            }
        }
        Self { game, exposed }
    }

    fn discard_input(
        &self,
        player: &MahjongPlayerView,
        concealed: &[MahjongTileKind],
        melds: &[MahjongMeld],
        winning_tile: MahjongTileKind,
        timing: WaitTiming,
    ) -> MahjongScoreInput {
        let index = winning_tile.index34().expect("听牌候选不包含花牌");
        let exposed = self.exposed[index];
        let (last_wall_tile, last_of_kind) = match timing {
            WaitTiming::CurrentDiscard => {
                // 待响应的弃牌已在牌河中，判断和绝张时不能把它本身算进去。
                let pending =
                    self.game.pending_claim.as_ref().is_some_and(|claim| {
                        !claim.robbing_kong && claim.tile.kind() == winning_tile
                    });
                (self.game.wall_len == 0, exposed >= 3 + u8::from(pending))
            }
            WaitTiming::NextTile { discarded } => {
                // 悬停提示预测下一张牌，自己的弃牌同样属于公开牌。
                let visible = exposed + u8::from(discarded == Some(winning_tile));
                (self.game.wall_len <= 1, visible >= 3)
            }
        };
        MahjongScoreInput {
            concealed: concealed.iter().copied().chain([winning_tile]).collect(),
            melds: melds.to_vec(),
            winning_tile,
            context: MahjongWinContext {
                declared_ready: player.declared_ready,
                source: MahjongWinSource::Discard(self.game.current_player),
                seat_wind: player.seat_wind,
                prevalent_wind: self.game.prevalent_wind,
                last_wall_tile,
                last_of_kind,
                flower_count: player.flowers.len() as u8,
            },
        }
    }

    fn score(&self, input: &MahjongScoreInput) -> WaitScore {
        let score = self
            .game
            .rules
            .score_hand(input)
            .expect("结构听牌必须能够算番");
        WaitScore {
            points_without_flowers: score.points_without_flowers,
            flower_points: score.flower_points,
            legal: self.game.rules.is_legal_score(&score),
        }
    }

    pub fn discard_score(
        &self,
        player: &MahjongPlayerView,
        concealed: &[MahjongTileKind],
        melds: &[MahjongMeld],
        winning_tile: MahjongTileKind,
    ) -> WaitScore {
        self.score(&self.discard_input(
            player,
            concealed,
            melds,
            winning_tile,
            WaitTiming::CurrentDiscard,
        ))
    }

    pub(super) fn calculate(
        &self,
        player: &MahjongPlayerView,
        concealed: &[MahjongTileKind],
        melds: &[MahjongMeld],
        winning_tile: MahjongTileKind,
        discarded: Option<MahjongTileKind>,
    ) -> WaitScores {
        let mut input = self.discard_input(
            player,
            concealed,
            melds,
            winning_tile,
            WaitTiming::NextTile { discarded },
        );
        let discard = self.score(&input);
        input.context.source = MahjongWinSource::SelfDraw;
        let self_draw = self.score(&input);
        WaitScores { self_draw, discard }
    }
}
