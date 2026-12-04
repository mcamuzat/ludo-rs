//! Hand-built positions for tests.

use ludo_core::Game;

use crate::{Config, DucksInABucket, State, Step};

/// A game of `players` at the start of its first inning, with the dice
/// rolled as `pool` (any order) and `boss`, and `bucket` already promoted.
pub fn rolled(players: u8, pool: &[u8], boss: u8, bucket: &[u8]) -> State {
    let mut s = DucksInABucket::new(&Config::default(), players, 0);
    s.pool = pool.to_vec();
    s.pool.sort_unstable();
    s.boss = boss;
    s.bucket = bucket.to_vec();
    s.bucket.sort_unstable();
    s.step = Step::Rolled;
    s
}
