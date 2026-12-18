use leocard_game_common::PlayerId;
use leocard_heiwu::HeiwuAction;
use leocard_protocol::HeiwuSnapshot;
use std::collections::HashMap;
use std::mem;

#[derive(Default)]
pub(super) struct TrickHistory {
    current: HashMap<PlayerId, HeiwuAction>,
    previous: HashMap<PlayerId, HeiwuAction>,
    turn: Option<PlayerId>,
    played: usize,
    remaining: f32,
}

impl TrickHistory {
    // 依次处理每份快照，出完牌的玩家不再跟牌，不能按固定的过牌次数收圈。
    pub fn observe(&mut self, game: &HeiwuSnapshot) {
        if self.turn != game.current_player || self.played != game.played.len() {
            self.hide();
        }
        if game.leading.is_some() {
            self.current = game
                .players
                .iter()
                .filter_map(|view| {
                    view.trick_action
                        .clone()
                        .map(|action| (view.player.id, action))
                })
                .collect();
        } else if !self.current.is_empty() {
            // 收圈快照已清空各席。最后一位过牌时保留他此前在本圈出过的牌。
            if self.played == game.played.len()
                && let Some(player) = self.turn
            {
                self.current.entry(player).or_insert(HeiwuAction::Pass);
                self.previous = mem::take(&mut self.current);
            } else {
                self.current.clear();
                self.previous.clear();
            }
        }
        self.turn = game.current_player;
        self.played = game.played.len();
    }

    pub fn available(&self) -> bool {
        !self.previous.is_empty()
    }

    pub fn showing(&self) -> bool {
        self.remaining > 0.0
    }

    pub fn action(&self, player: PlayerId) -> Option<&HeiwuAction> {
        self.previous.get(&player)
    }

    pub fn toggle(&mut self) {
        self.remaining = if self.available() && !self.showing() {
            2.0
        } else {
            0.0
        };
    }

    pub fn hide(&mut self) {
        self.remaining = 0.0;
    }

    pub fn advance(&mut self, delta: f32) -> bool {
        let showing = self.showing();
        self.remaining = (self.remaining - delta).max(0.0);
        showing && !self.showing()
    }
}
