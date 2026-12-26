//! Hand-built positions for tests.

use ludo_core::{Game, Seat};

use crate::{Card, Config, Phase, State, Trois};

/// The first duel once drafted, seat 0 being the chooser. The last card of
/// each deck is the drafted one.
pub fn duel(decks: [[Card; 3]; 2]) -> State {
    let mut s = Trois::new(&Config::default(), 2, 0);
    s.chooser = Seat(0);
    s.phase = Phase::Opening;
    s.offer.clear();
    s.known = decks.map(|d| vec![d[2]]);
    s.decks = decks.map(|d| d.to_vec());
    s.decks.iter_mut().for_each(|d| d.sort_unstable());
    s
}
