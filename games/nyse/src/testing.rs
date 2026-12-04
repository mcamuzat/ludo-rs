//! Hand-built tables for tests.

use ludo_core::Seat;

use crate::{Chip, Color, Config, Kind, Phase, State, RULE_BOARD};

/// A table on the rule's board, seat 0 to play, markers on A, 10 plain
/// chips in each pile, and these hands (each chip seen by its holder only).
pub fn table(hands: &[&[(Color, Kind)]]) -> State {
    State {
        config: Config::default(),
        players: hands.len() as u8,
        board: RULE_BOARD,
        markers: [0; 4],
        piles: [(); 4].map(|_| vec![Kind::Plain; 10]),
        hands: hands
            .iter()
            .enumerate()
            .map(|(seat, h)| {
                h.iter()
                    .map(|&(color, kind)| Chip {
                        color,
                        kind,
                        seen: 1 << seat,
                    })
                    .collect()
            })
            .collect(),
        removed: Vec::new(),
        offered: None,
        turn: Seat(0),
        phase: Phase::Turn,
        log: Vec::new(),
    }
}
