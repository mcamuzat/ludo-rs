//! Hand-built positions for tests.

use ludo_core::{Game, Seat};

use crate::{Config, MyCabbages, State, Step};

/// A game in play with these carts (front first), `turn` to grow, and
/// `protected` aimed at on the previous turn.
pub fn position(carts: &[&[u8]], turn: u8, protected: Option<u8>) -> State {
    let mut s = MyCabbages::new(&Config::default(), carts.len() as u8, 0);
    s.carts = carts.iter().map(|c| c.to_vec()).collect();
    s.rolled = vec![Vec::new(); carts.len()];
    s.turn = Seat(turn);
    s.protected = protected;
    s.step = Step::Grow;
    s
}

/// As if the player to move had rolled `high` and `low` for Mischief.
pub fn mischief(s: &mut State, high: u8, low: u8) {
    s.step = Step::Target { high, low };
}
