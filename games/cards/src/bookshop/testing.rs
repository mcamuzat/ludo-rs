//! Hand-built tables for tests.

use ludo_core::{Game, Seat};

use super::{Bookshop, Card, Config, State};

/// A card from its colour (0 beige, 1 green, 2 blue, 3 red) and value.
pub fn c(suit: u8, value: u8) -> Card {
    Card { suit, value }
}

/// A round at `players` with these hands, `leader` to lead.
pub fn table(players: u8, hands: Vec<Vec<Card>>, leader: u8) -> State {
    let mut s = Bookshop::new(&Config::default(), players, 0);
    s.hands = hands;
    for h in &mut s.hands {
        h.sort_unstable();
    }
    s.aside.clear();
    s.dealer = Seat(leader);
    s.leader = Seat(leader);
    s.turn = Some(Seat(leader));
    s
}
