//! Hand-built tables for tests.

use ludo_core::{Game, Seat};

use super::{Card, Config, Parade, State};

/// A card from its colour (0 red, 1 blue, 2 green, 3 yellow, 4 purple, 5
/// grey) and value.
pub fn c(color: u8, value: u8) -> Card {
    Card { color, value }
}

/// A game at `players` with this parade and these hands, `turn` to play,
/// a drawing pile of `draw` and nothing taken.
pub fn table(
    players: u8,
    parade: Vec<Card>,
    hands: Vec<Vec<Card>>,
    draw: Vec<Card>,
    turn: u8,
) -> State {
    let mut s = Parade::new(&Config::default(), players, 0);
    s.parade = parade;
    s.hands = hands;
    for h in &mut s.hands {
        h.sort_unstable();
    }
    s.draw = draw;
    s.turn = Some(Seat(turn));
    s
}
