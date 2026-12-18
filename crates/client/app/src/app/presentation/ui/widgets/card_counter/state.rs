use crate::app::presentation::game_side_control_scale;
use bevy::prelude::*;
use leocard_ui::DraggableWindowState;

pub(crate) struct CardCounterWindowState {
    pub drawer_open: bool,
    pub enabled: bool,
    pub active: bool,
    pub drag: DraggableWindowState,
    pub single_deck: bool,
}

impl Default for CardCounterWindowState {
    fn default() -> Self {
        Self {
            drawer_open: false,
            single_deck: false,
            enabled: false,
            active: false,
            drag: DraggableWindowState {
                position: Vec2::new(34.0, 296.0),
                ..Default::default()
            },
        }
    }
}

impl CardCounterWindowState {
    pub fn width(&self) -> f32 {
        if self.single_deck {
            if game_side_control_scale() > 1.0 {
                334.0
            } else {
                414.0
            }
        } else {
            509.0
        }
    }
}
