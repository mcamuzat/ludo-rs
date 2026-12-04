//! Hand-built tables for tests.

use ludo_core::{Game, Seat};

use super::{Card, Color, Config, Faehrte, Phase, State};

/// A card from its short name: `r7`, `y12`, `g0`, `b3`, or `J` for a joker.
pub fn c(name: &str) -> Card {
    if name == "J" {
        return Card::Joker;
    }
    let (color, value) = name.split_at(1);
    let color = match color {
        "r" => Color::Red,
        "y" => Color::Yellow,
        "g" => Color::Green,
        "b" => Color::Blue,
        other => panic!("unknown color {other}"),
    };
    Card::Suit {
        color,
        value: value.parse().expect("a value"),
    }
}

pub fn cards(names: &str) -> Vec<Card> {
    names.split_whitespace().map(c).collect()
}

/// A round in play: these hands, these hidden cards (the pile, in that
/// order), `leader` to lead.
pub fn table(config: Config, hands: &[&str], pile: &str, leader: u8) -> State {
    let mut s = Faehrte::new(&config, hands.len() as u8, 0);
    s.hands = hands.iter().map(|h| cards(h)).collect();
    s.pile = cards(pile);
    s.hidden = s.pile.iter().map(|&c| Some(c)).collect();
    s.set_aside.clear();
    s.phase = Phase::Tricks;
    s.turn = Seat(leader);
    s
}
