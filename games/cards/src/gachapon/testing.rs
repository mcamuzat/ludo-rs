//! Hand-built tables for tests.

use ludo_core::Seat;

use super::{Card, Config, Gachapon, State, SUITS};
use ludo_core::Game;

/// A toy from its colour (0 to 6) and price in ¥ (200 to 800).
pub fn t(suit: u8, yen: u32) -> Card {
    Card::Toy {
        suit,
        rank: (yen / 100 - 2) as u8,
    }
}

/// A fresh round at `players`, then these hands (empty piles), this deck
/// (top last), `leader` to lead.
pub fn table(players: u8, hands: Vec<Vec<Card>>, deck: Vec<Card>, leader: u8) -> State {
    let mut s = Gachapon::new(&Config::default(), players, 0);
    let n = usize::from(players);
    s.hands = hands;
    s.piles = vec![Vec::new(); n];
    s.deck = deck;
    s.void = vec![[false; SUITS as usize]; n];
    s.leader = Seat(leader);
    s.turn = Some(Seat(leader));
    s
}
