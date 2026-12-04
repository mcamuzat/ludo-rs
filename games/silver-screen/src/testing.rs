//! Hand-built positions for tests.

use ludo_core::Game;

use crate::{Config, Phase, SilverScreen, State, PRODUCTION};

/// A game of `players` where `seat` holds `hand` and is about to decide
/// on a movie after an auction.
pub fn making(players: u8, seat: u8, hand: &[u8]) -> State {
    let mut s = SilverScreen::new(&Config::default(), players, 0);
    for h in s.hands.iter_mut() {
        h.clear();
    }
    s.hands[usize::from(seat)] = hand.to_vec();
    s.phase = Phase::Movie { seat, party: None };
    s
}

/// The id of the production card called `name` of this kind.
pub fn card(name: &str, kind: crate::Kind) -> u8 {
    PRODUCTION
        .iter()
        .position(|p| p.name == name && p.kind == kind)
        .unwrap_or_else(|| panic!("no card {name}")) as u8
}
