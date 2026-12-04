//! Hand-built positions for tests.

use ludo_core::{Game, Seat};

use crate::{Config, Die, Madcap, State};

/// A game whose unused dice are `dice` (colour, pips), barrels at `barrels`,
/// `previous` the barrel moved last turn, `played` turns already played
/// (the rest of the twelve dice marked used), `turn` to move.
pub fn position(
    dice: &[(u8, u8)],
    barrels: [Option<u8>; 3],
    previous: Option<u8>,
    turn: u8,
) -> State {
    let mut s = Madcap::new(&Config::default(), 2, 0);
    let mut all: Vec<Die> = dice
        .iter()
        .map(|&(colour, pips)| Die {
            colour,
            pips,
            used: false,
        })
        .collect();
    while all.len() < s.dice.len() {
        all.push(Die {
            colour: 0,
            pips: 1,
            used: true,
        });
    }
    all.sort_by_key(|d| (d.colour, d.pips, d.used));
    s.played = (s.dice.len() - dice.len()) as u8;
    s.dice = all;
    s.barrels = barrels;
    s.previous = previous;
    s.turn = Seat(turn);
    s
}
