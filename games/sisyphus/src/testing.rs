//! Hand-built positions for tests.

use ludo_core::Game;

use crate::{Config, Sisyphus, State};

/// A game of `players` where seat 0 holds `pair` against a boulder of
/// `weight`, with these `dice` in play (the pair included).
pub fn pushing(players: u8, weight: u8, pair: (u8, u8), dice: &[u8]) -> State {
    let mut s = Sisyphus::new(&Config::default(), players, 0);
    s.weights[0] = weight;
    s.pairs[0] = Some(pair);
    s.dice[0] = dice.to_vec();
    s
}
