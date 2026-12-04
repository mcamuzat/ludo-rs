//! Hand-built positions for tests.

use ludo_core::Game;

use crate::{Card, Config, Frousse, State};

/// A game of `players` at the start of its first journey, with these piles
/// (top last). Cards not in the piles are out of play.
pub fn with_piles(players: u8, pile0: &[Card], pile1: &[Card]) -> State {
    let mut s = Frousse::new(&Config::default(), players, 0);
    s.piles = [pile0.to_vec(), pile1.to_vec()];
    s
}

/// A treasure of `points`, with the stars its value implies (3 and 5 are
/// read as the lower level).
pub fn t(points: u8) -> Card {
    let stars = match points {
        0..=3 => 1,
        4 | 5 => 2,
        _ => 3,
    };
    Card::treasure(stars, points)
}

/// A monster of `stars`.
pub fn m(stars: u8) -> Card {
    Card::monster(stars)
}
