use super::history::TrickHistory;
use crate::app::games::HandSelection;
use crate::app::presentation::{CardAnimationState, CardCounterWindowState, DESIGN_WIDTH};
use crate::app::runtime::{ClientResource, GameProjection};
use bevy::prelude::*;
use leocard_game_common::PlayerId;
use leocard_heiwu::{HeiwuCard, hint_options};
use leocard_protocol::{GameSnapshot, HeiwuSnapshot, MatchId, ServerEvent};
use leocard_ui::{DraggableWindowOwner, DraggableWindowState};
use std::collections::{HashMap, HashSet};
use std::mem;

#[derive(Resource)]
pub(super) struct HeiwuUiState {
    pub mode_menu_open: bool,
    pub counter: CardCounterWindowState,
    pub selected: HashSet<HeiwuCard>,
    pub animations: HashMap<HeiwuCard, CardAnimationState>,
    pub pending_deal: bool,
    pub history: TrickHistory,
    pub hints: Vec<Vec<HeiwuCard>>,
    viewer: Option<(MatchId, PlayerId)>,
}

impl Default for HeiwuUiState {
    fn default() -> Self {
        let mut counter = CardCounterWindowState {
            single_deck: true,
            ..default()
        };
        counter.drag.position = Vec2::new(DESIGN_WIDTH - counter.width() - 12.0, 4.0);
        Self {
            mode_menu_open: false,
            counter,
            selected: HashSet::new(),
            animations: HashMap::new(),
            pending_deal: false,
            history: TrickHistory::default(),
            hints: Vec::new(),
            viewer: None,
        }
    }
}

impl GameProjection for HeiwuUiState {
    fn apply(&mut self, update: &ServerEvent) {
        match update {
            ServerEvent::GameSnapshot(GameSnapshot::Heiwu(game)) => self.observe(game),
            ServerEvent::GameSnapshot(_)
            | ServerEvent::LobbySnapshot(_)
            | ServerEvent::RoomClosed
            | ServerEvent::LeftRoom
            | ServerEvent::KickedFromRoom
                if self.viewer.is_some() =>
            {
                self.clear_table()
            }
            _ => {}
        }
    }
}

impl HeiwuUiState {
    fn clear_table(&mut self) {
        *self = Self {
            counter: mem::take(&mut self.counter),
            ..default()
        };
        self.counter.drag.grab = None;
    }

    fn observe(&mut self, game: &HeiwuSnapshot) {
        let viewer = (game.match_id, game.you);
        if self.viewer != Some(viewer) {
            let new_round = self.viewer.is_none_or(|(id, _)| id != game.match_id);
            self.clear_table();
            self.viewer = Some(viewer);
            self.pending_deal = new_round && game.played.is_empty() && !game.hand.is_empty();
        }
        self.history.observe(game);
        self.animations.retain(|card, _| game.hand.contains(card));
        if can_select(game) {
            self.selected.retain(|card| game.hand.contains(card));
        } else {
            self.clear_selection();
        }
        if can_act(game) {
            self.hints = hint_options(&game.hand, leading(game));
        } else {
            self.hints.clear();
        }
    }

    pub fn dealing(&self) -> bool {
        self.pending_deal || self.animations.values().any(|animation| animation.dealing)
    }

    pub fn selection(&self, game: &HeiwuSnapshot) -> Vec<HeiwuCard> {
        game.hand
            .iter()
            .copied()
            .filter(|card| self.selected.contains(card))
            .collect()
    }

    pub fn next_hint(&mut self) {
        if self.hints.is_empty() {
            return;
        }
        let next = self
            .hints
            .iter()
            .position(|cards| {
                cards.len() == self.selected.len()
                    && cards.iter().all(|card| self.selected.contains(card))
            })
            .map_or(0, |index| (index + 1) % self.hints.len());
        self.selected.clear();
        self.selected.extend(&self.hints[next]);
    }
}

impl HandSelection for HeiwuUiState {
    type Card = HeiwuCard;

    fn selected_cards(&self) -> &HashSet<HeiwuCard> {
        &self.selected
    }

    fn selected_cards_mut(&mut self) -> &mut HashSet<HeiwuCard> {
        &mut self.selected
    }
}

impl DraggableWindowOwner for HeiwuUiState {
    fn window_state(&mut self) -> &mut DraggableWindowState {
        &mut self.counter.drag
    }
}

pub(super) fn can_control(client: &ClientResource, game: &HeiwuSnapshot) -> bool {
    let model = client.0.model();
    !model.is_spectating()
        && model.you() == Some(game.you)
        && client.0.reconnecting_message().is_none()
}

pub(super) fn can_select(game: &HeiwuSnapshot) -> bool {
    game.result.is_none()
        && game.players.iter().any(|view| {
            view.player.id == game.you && view.connected && !view.auto_play && view.remaining > 0
        })
}

pub(super) fn can_act(game: &HeiwuSnapshot) -> bool {
    can_select(game) && game.current_player == Some(game.you)
}

pub(super) fn leading(game: &HeiwuSnapshot) -> Option<&[HeiwuCard]> {
    game.leading.as_ref().map(|(_, cards)| cards.as_slice())
}
