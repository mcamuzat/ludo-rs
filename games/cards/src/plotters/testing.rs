//! Hand-built positions for tests.

use ludo_core::{Game, Seat};

use super::{Card, Color, Config, Phase, Plotters, State};

pub fn c(color: Color, value: u8) -> Card {
    Card { color, value }
}

/// A game of `players` in its first trick, `hands` dealt, seat 0 leading.
pub fn trick(players: u8, hands: Vec<Vec<Card>>) -> State {
    let mut s = Plotters::new(&Config::default(), players, 0);
    s.hands = hands;
    for h in s.hands.iter_mut() {
        h.sort_unstable();
    }
    s.leader = Seat(0);
    s.next_leader = Seat(0);
    s.phase = Phase::Trick;
    s
}
