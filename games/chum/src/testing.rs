//! Hand-built positions for tests.

use ludo_core::Game;

use crate::{Chum, Config, Fish, State};

/// A fish of `sides` showing `size`.
pub fn fish(sides: u8, size: u8) -> Fish {
    Fish { sides, size }
}

/// A game of `players` with these ponds (seat by seat) and empty buckets.
pub fn with_ponds(ponds: &[&[Fish]]) -> State {
    let mut s = Chum::new(&Config::default(), ponds.len() as u8, 0);
    s.ponds = ponds.iter().map(|p| p.to_vec()).collect();
    s
}
