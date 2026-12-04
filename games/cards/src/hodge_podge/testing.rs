//! Hand-built tables for tests.

use super::{Card, Config, MatchPoint, Phase, State, Suit, PLAYERS};

/// A card from its short name: `s7`, `h13`, `d1`, `c10`; `r` + suit for a
/// Ringer (`rs`), `*` for an All-Star.
pub fn c(name: &str) -> Card {
    if name == "*" {
        return Card::AllStar;
    }
    let suit = |x: &str| match x {
        "s" => Suit::Spades,
        "h" => Suit::Hearts,
        "d" => Suit::Diamonds,
        "c" => Suit::Clubs,
        other => panic!("unknown suit {other}"),
    };
    if let Some(rest) = name.strip_prefix('r') {
        return Card::Ringer { suit: suit(rest) };
    }
    let (s, rank) = name.split_at(1);
    Card::Number {
        suit: suit(s),
        rank: rank.parse().expect("a rank"),
    }
}

pub fn cards(names: &str) -> Vec<Card> {
    let mut out: Vec<Card> = names.split_whitespace().map(c).collect();
    out.sort();
    out
}

/// A round in play with these hands and benches, `leader` to lead.
pub fn table(hands: [&str; 4], benches: [&str; 2], leader: u8) -> State {
    let n = usize::from(PLAYERS);
    State {
        config: Config::default(),
        seed: 0,
        round: 0,
        hands: hands.iter().map(|h| cards(h)).collect(),
        benches: [cards(benches[0]), cards(benches[1])],
        chosen: vec![None; n],
        decided: vec![false; n],
        timeouts: [true, true],
        phase: Phase::Lead,
        turn: leader,
        trick: Vec::new(),
        starter: leader,
        match_point: MatchPoint::Nobody,
        winner: None,
        received: vec![None; n],
        recent: Vec::new(),
    }
}
