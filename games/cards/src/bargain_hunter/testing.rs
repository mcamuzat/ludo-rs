//! Hand-built positions for tests.

use ludo_core::{Game, Seat};

use super::{BargainHunter, Card, Color, Config, Phase, State};

/// A card from its short name: `r5` (Red 5), `b9`, `g1`, `y2`, `v3`, `x4`
/// (Gray) or `O` for an Irresistible Offer.
pub fn c(name: &str) -> Card {
    if name == "O" {
        return Card::Offer;
    }
    let (color, number) = name.split_at(1);
    let color = match color {
        "r" => Color::Red,
        "b" => Color::Blue,
        "g" => Color::Green,
        "y" => Color::Yellow,
        "v" => Color::Violet,
        "x" => Color::Gray,
        other => panic!("unknown color {other}"),
    };
    Card::Item {
        color,
        number: number.parse().expect("a number"),
    }
}

pub fn cards(names: &str) -> Vec<Card> {
    names.split_whitespace().map(c).collect()
}

/// A round in its tricks: these hands, these Bargain Piles (the cards of
/// each, bottom first), `leader` to lead. The Junk Piles, the stock and the
/// trash are empty.
pub fn table(players: u8, hands: &[&str], bargains: &[&str], leader: u8) -> State {
    let mut s = BargainHunter::new(&Config::default(), players, 0);
    s.hands = hands.iter().map(|h| cards(h)).collect();
    s.bargain = bargains.iter().map(|b| cards(b)).collect();
    s.stock.clear();
    s.trash.clear();
    s.leader = Seat(leader);
    s.round = 1;
    s.final_round = false;
    s.phase = Phase::Trick;
    s
}
