//! Hand-built tables for tests.

use ludo_core::Seat;

use super::{Bone, Config, Phase, State, Tile};

/// A tile from `6-5` (either order).
pub fn t(name: &str) -> Tile {
    let (a, b) = name.split_once('-').expect("a-b");
    Tile::new(a.parse().expect("a number"), b.parse().expect("a number"))
}

pub fn tiles(names: &str) -> Vec<Tile> {
    names.split_whitespace().map(t).collect()
}

/// A round in play with these hands, `trump`, and `leader` to lead; no
/// bones, empty Leftovers.
pub fn table(hands: &[&str], trump: u8, leader: u8) -> State {
    let n = hands.len();
    State {
        config: Config::default(),
        players: n as u8,
        seed: 0,
        round: 0,
        trump,
        picker: Seat(0),
        phase: Phase::Play,
        hands: hands.iter().map(|h| tiles(h)).collect(),
        bones: if n == 2 {
            vec![vec![Bone::default(); super::BONES]; 2]
        } else {
            Vec::new()
        },
        leftovers: if n == 2 {
            vec![Vec::new(), Vec::new()]
        } else {
            vec![Vec::new()]
        },
        swapped: if n == 2 {
            vec![vec![false; super::BONES]; 2]
        } else {
            Vec::new()
        },
        passes: vec![None; n],
        gave: vec![None; n],
        trick: Vec::new(),
        last_trick: None,
        tricks: vec![0; 2],
        demons: vec![Vec::new(); 2],
        scores: vec![0; 2],
        void: vec![[false; 10]; n],
        turn: Some(Seat(leader)),
        last_round: None,
    }
}
