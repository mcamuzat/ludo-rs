//! Hand-built positions for tests.

use ludo_core::{Game, Seat};

use super::{Card, Config, Diamonds, Phase, State, Suit};

pub fn c(suit: Suit, value: u8) -> Card {
    Card { suit, value }
}

/// A game of `players` in its first trick, `hands` dealt, seat 0 leading.
pub fn trick(players: u8, config: Config, hands: Vec<Vec<Card>>) -> State {
    let mut s = Diamonds::new(&config, players, 0);
    s.hands = hands;
    for h in s.hands.iter_mut() {
        h.sort_unstable();
    }
    s.set_aside.clear();
    s.leader = Seat(0);
    s.phase = Phase::Trick;
    s
}
