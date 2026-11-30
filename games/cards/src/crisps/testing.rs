//! Hand-built tables for tests.

use ludo_core::Seat;

use super::{Card, Config, Phase, State, C};

/// Cards from their names: `1` to `9`, `C`.
pub fn cards(names: &str) -> Vec<Card> {
    let mut out: Vec<Card> = names
        .split_whitespace()
        .map(|n| match n {
            "C" => C,
            _ => n.parse().expect("a rank"),
        })
        .collect();
    out.sort_unstable();
    out
}

/// A deal with these hands and this pile (top last), `leader` to start.
pub fn table(hands: [&str; 2], pile: &str, face_up: Option<Card>, leader: u8) -> State {
    State {
        config: Config::default(),
        seed: 0,
        deal: 0,
        scores: vec![0; 2],
        hands: hands.iter().map(|h| cards(h)).collect(),
        known: vec![Vec::new(); 2],
        pile: pile
            .split_whitespace()
            .map(|n| if n == "C" { C } else { n.parse().unwrap() })
            .collect(),
        set_aside: Vec::new(),
        face_up,
        table: Vec::new(),
        phase: Phase::Play,
        turn: Some(Seat(leader)),
        deal_starter: Seat(leader),
        last_round: None,
        last_draw: None,
        last_deal: None,
    }
}
