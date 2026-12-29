use crate::players::PlayerRoster;
use crate::{
    BlackjackCommand, DoudizhuCommand, GameCommand, GameRules, GameSnapshot, GuandanCommand,
    HeiwuCommand, MahjongCommand, MahjongLinkCommand, MahjongPhaseView, MatchId, PlayerPublicInfo,
    PlayerReferenceChange, QiGui523Command, QiGui523PhaseView, ShengjiCommand, ShengjiPhaseView,
    TexasCommand, TexasPhaseView, UnoCommand, UnoPhaseView,
};
use leocard_blackjack::reference_awards as blackjack_awards;
use leocard_game_common::{EscapePoints, PlayerId};
use leocard_qigui523::reference_awards as qigui523_awards;
use leocard_texas_holdem::reference_awards as texas_awards;
use leocard_uno::reference_awards as uno_awards;

macro_rules! snapshot_field {
    ($self:expr, $game:ident, $body:expr) => {
        match $self {
            GameSnapshot::QiGui523($game) => $body,
            GameSnapshot::Texas($game) => $body,
            GameSnapshot::Shengji($game) => $body,
            GameSnapshot::Uno($game) => $body,
            GameSnapshot::Mahjong($game) => $body,
            GameSnapshot::McGuess($game) => $body,
            GameSnapshot::Blackjack($game) => $body,
            GameSnapshot::Doudizhu($game) => $body,
            GameSnapshot::Guandan($game) => $body,
            GameSnapshot::MahjongLink($game) => $body,
            GameSnapshot::DrawGuess($game) => $body,
            GameSnapshot::Heiwu($game) => $body,
        }
    };
}

impl GameSnapshot {
    fn player_roster(&self) -> &dyn PlayerRoster {
        match self {
            Self::QiGui523(snapshot) => &snapshot.players,
            Self::Doudizhu(snapshot) => &snapshot.players,
            Self::Guandan(snapshot) => &snapshot.players,
            Self::MahjongLink(snapshot) => &snapshot.players,
            Self::DrawGuess(snapshot) => &snapshot.players,
            Self::Heiwu(snapshot) => &snapshot.players,
            Self::Texas(snapshot) => &snapshot.players,
            Self::Shengji(snapshot) => &snapshot.players,
            Self::Uno(snapshot) => &snapshot.players,
            Self::Mahjong(snapshot) => &snapshot.players,
            Self::McGuess(snapshot) => &snapshot.players,
            Self::Blackjack(snapshot) => &snapshot.players,
        }
    }

    pub fn players(&self) -> impl ExactSizeIterator<Item = &PlayerPublicInfo> {
        let roster = self.player_roster();
        (0..roster.player_count()).map(move |index| roster.player_info(index))
    }

    pub fn player(&self, id: PlayerId) -> Option<&PlayerPublicInfo> {
        self.players().find(|player| player.id == id)
    }

    pub fn player_mut(&mut self, id: PlayerId) -> Option<&mut PlayerPublicInfo> {
        snapshot_field!(
            self,
            game,
            game.players
                .iter_mut()
                .map(|p| &mut p.player)
                .find(|p| p.id == id)
        )
    }

    pub const fn host(&self) -> PlayerId {
        match self {
            Self::QiGui523(snapshot) => snapshot.host,
            Self::Doudizhu(snapshot) => snapshot.host,
            Self::Guandan(snapshot) => snapshot.host,
            Self::MahjongLink(snapshot) => snapshot.host,
            Self::DrawGuess(snapshot) => snapshot.host,
            Self::Heiwu(snapshot) => snapshot.host,
            Self::Texas(snapshot) => snapshot.host,
            Self::Shengji(snapshot) => snapshot.host,
            Self::Uno(snapshot) => snapshot.host,
            Self::Mahjong(snapshot) => snapshot.host,
            Self::McGuess(snapshot) => snapshot.host,
            Self::Blackjack(snapshot) => snapshot.host,
        }
    }

    pub fn toggle_auto_play_command(&self) -> Option<GameCommand> {
        macro_rules! toggle {
            ($snapshot:expr, $command:ident) => {{
                let game = $snapshot;
                let player = game
                    .players
                    .iter()
                    .find(|player| player.player.id == self.you())?;
                Some(
                    $command::SetAutoPlay {
                        enabled: !player.auto_play,
                    }
                    .into(),
                )
            }};
        }
        match self {
            Self::QiGui523(snapshot) => toggle!(snapshot, QiGui523Command),
            Self::Doudizhu(snapshot) => toggle!(snapshot, DoudizhuCommand),
            Self::Guandan(snapshot) => toggle!(snapshot, GuandanCommand),
            Self::Texas(snapshot) => toggle!(snapshot, TexasCommand),
            Self::Shengji(snapshot) => toggle!(snapshot, ShengjiCommand),
            Self::Uno(snapshot) => toggle!(snapshot, UnoCommand),
            Self::Mahjong(snapshot) => toggle!(snapshot, MahjongCommand),
            Self::Blackjack(snapshot) => toggle!(snapshot, BlackjackCommand),
            Self::MahjongLink(snapshot) => toggle!(snapshot, MahjongLinkCommand),
            Self::Heiwu(snapshot) => toggle!(snapshot, HeiwuCommand),
            Self::McGuess(_) | Self::DrawGuess(_) => None,
        }
    }

    pub fn host_port(&self) -> u16 {
        snapshot_field!(self, game, game.host_port)
    }

    pub fn rules(&self) -> Option<GameRules> {
        Some(match self {
            Self::QiGui523(_) | Self::Texas(_) => return None,
            Self::Shengji(game) => GameRules::Shengji(game.rules),
            Self::Uno(game) => GameRules::Uno(game.rules),
            Self::Mahjong(game) => GameRules::Mahjong(game.rules),
            Self::McGuess(game) => GameRules::McGuess(game.rules),
            Self::Blackjack(game) => GameRules::Blackjack(game.rules),
            Self::Doudizhu(game) => GameRules::Doudizhu(game.rules),
            Self::Guandan(game) => GameRules::Guandan(game.rules),
            Self::MahjongLink(game) => GameRules::MahjongLink(game.rules),
            Self::DrawGuess(game) => GameRules::DrawGuess(game.rules),
            Self::Heiwu(game) => game.rules.into(),
        })
    }

    /// 返回本局末位分与额外扣分，不判断玩家是否逃跑或房间是否计分。
    pub fn escape_points(&self) -> Option<EscapePoints> {
        let count = self.players().len();
        let awards = match self {
            Self::QiGui523(_) => qigui523_awards(count)?,
            Self::Texas(_) => texas_awards(count)?,
            Self::Shengji(game) => {
                if count != usize::from(game.rules.player_count()) {
                    return None;
                }
                return game.rules.escape_points(game.collecting_score);
            }
            Self::Uno(_) => uno_awards(count)?,
            Self::Mahjong(game) => game.rules.reference_awards(),
            Self::McGuess(game) => return game.rules.escape_points(count),
            Self::Blackjack(_) => blackjack_awards(count)?,
            Self::Doudizhu(game) => game.rules.mode.reference_awards(game.rules.rounds),
            Self::DrawGuess(game) => return game.rules.escape_points(count),
            Self::Guandan(_) | Self::Heiwu(_) | Self::MahjongLink(_) => return None,
        };
        if awards.placements.len() != count {
            return None;
        }
        awards.escape_points()
    }

    /// 末位按完整的名次表计算，只有仍在本局的席位参与额外扣分和补偿。
    pub fn escape_reference_changes(
        &self,
        escaped: PlayerId,
        participating: impl Fn(PlayerId) -> bool,
    ) -> Option<Vec<PlayerReferenceChange>> {
        let points = self.escape_points()?;
        let mut changes: Vec<_> = self
            .players()
            .filter(|player| participating(player.id))
            .map(|player| PlayerReferenceChange {
                player: player.id,
                profile_id: player.profile_id,
                delta: points.compensation,
            })
            .collect();
        let active = EscapePoints::new(points.last_place, points.compensation, changes.len())?;
        changes
            .iter_mut()
            .find(|change| change.player == escaped)?
            .delta = active.total_delta();
        Some(changes)
    }

    pub fn settlement(&self) -> Option<(MatchId, &[PlayerReferenceChange])> {
        let (id, changes): (MatchId, &[PlayerReferenceChange]) = match self {
            Self::QiGui523(game) => match &game.phase {
                QiGui523PhaseView::Finished {
                    match_id,
                    reference_changes,
                    ..
                } => (*match_id, reference_changes),
                _ => return None,
            },
            Self::Texas(game) => match &game.phase {
                TexasPhaseView::HandComplete {
                    tournament_complete: true,
                    reference_changes,
                    ..
                } => (game.match_id, reference_changes),
                _ => return None,
            },
            Self::Shengji(game) => match &game.phase {
                ShengjiPhaseView::Finished { result, .. } => {
                    (result.settlement_id, &result.reference_changes)
                }
                _ => return None,
            },
            Self::Uno(game) => match &game.phase {
                UnoPhaseView::Finished {
                    reference_changes, ..
                } => (game.match_id, reference_changes),
                _ => return None,
            },
            Self::Mahjong(game) => match &game.phase {
                MahjongPhaseView::Finished { result } if result.match_complete => {
                    (game.match_id, &result.reference_changes)
                }
                _ => return None,
            },
            Self::McGuess(game) if self.match_complete() => {
                (game.match_id, &game.reference_changes)
            }
            Self::Blackjack(game) if self.match_complete() => {
                (game.match_id, &game.reference_changes)
            }
            Self::Doudizhu(game) if self.match_complete() => {
                (game.match_id, &game.reference_changes)
            }
            Self::MahjongLink(game) if self.match_complete() => {
                (game.match_id, &game.reference_changes)
            }
            Self::DrawGuess(game) if self.match_complete() => {
                (game.match_id, &game.reference_changes)
            }
            Self::Guandan(game) if self.match_complete() => {
                (game.match_id, &game.reference_changes)
            }
            // 黑五只结算名次，空的分数变动仍标记本局结束，停止退出投票。
            Self::Heiwu(game) if self.match_complete() => (game.match_id, &[]),
            _ => return None,
        };
        Some((id, changes))
    }
}
