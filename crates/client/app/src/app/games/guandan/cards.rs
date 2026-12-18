use crate::app::presentation::{
    PlayEffectKind, SeatSide, TrickCardLayout, TrickCardRows, add_card_stars,
};
use crate::app::runtime::{CardFace, CardRank, CardSuit, UiAssets};
use bevy::prelude::*;
use leocard_guandan::{GuandanCard, GuandanSuit};
use leocard_ui::UiComposer;
use std::cmp::Reverse;

impl From<GuandanCard> for CardFace {
    fn from(card: GuandanCard) -> Self {
        let rank = match card.rank {
            2 => CardRank::Two,
            3 => CardRank::Three,
            4 => CardRank::Four,
            5 => CardRank::Five,
            6 => CardRank::Six,
            7 => CardRank::Seven,
            8 => CardRank::Eight,
            9 => CardRank::Nine,
            10 => CardRank::Ten,
            11 => CardRank::Jack,
            12 => CardRank::Queen,
            13 => CardRank::King,
            14 => CardRank::Ace,
            16 => return Self::SmallJoker,
            _ => return Self::BigJoker,
        };
        let suit = match card.suit {
            GuandanSuit::Diamonds => CardSuit::Diamond,
            GuandanSuit::Clubs => CardSuit::Club,
            GuandanSuit::Hearts => CardSuit::Heart,
            GuandanSuit::Spades => CardSuit::Spade,
            GuandanSuit::Joker => return Self::SmallJoker,
        };
        Self::Suited { rank, suit }
    }
}

pub(super) fn play_area_width(side: SeatSide) -> f32 {
    TrickCardLayout::default().row_width(cards_per_row(side))
}

fn cards_per_row(side: SeatSide) -> usize {
    if matches!(side, SeatSide::Top) { 10 } else { 6 }
}

pub(super) fn render_card_row(
    commands: &mut UiComposer,
    parent: Entity,
    cards: &[GuandanCard],
    level: u8,
    side: SeatSide,
    effect: Option<PlayEffectKind>,
    assets: &UiAssets,
) {
    let mut sorted = cards.to_vec();
    sorted.sort_by_key(|card| Reverse((card.rank, card.suit, card.deck)));
    TrickCardRows {
        layout: TrickCardLayout::default(),
        per_row: cards_per_row(side),
        row_gap: 3.0,
        tint: Color::WHITE,
        effect,
    }
    .render(
        commands,
        parent,
        side,
        &sorted,
        assets,
        |commands, image, card| {
            add_level_marker(commands, image, card, level, assets);
        },
    );
}

pub(super) fn add_level_marker(
    commands: &mut UiComposer,
    parent: Entity,
    card: GuandanCard,
    level: u8,
    assets: &UiAssets,
) {
    if card.rank != level {
        return;
    }
    let count = if card.is_wild(level) { 2 } else { 1 };
    add_card_stars(commands, parent, count, 14.0, 4.0, assets);
}
