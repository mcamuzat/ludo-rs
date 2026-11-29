//! Hand-built tables for tests.

use ludo_core::Seat;

use super::{Config, State, Strawman, STRAWMEN};
use crate::deck::{Card, Rank, Suit};

/// A card from its short name: `6s`, `10h`, `Jd`, `Ac` (s, h, d, c).
pub fn c(name: &str) -> Card {
    let (rank, suit) = name.split_at(name.len() - 1);
    let rank = match rank {
        "6" => Rank::Six,
        "7" => Rank::Seven,
        "8" => Rank::Eight,
        "9" => Rank::Nine,
        "10" => Rank::Ten,
        "J" => Rank::Jack,
        "Q" => Rank::Queen,
        "K" => Rank::King,
        "A" => Rank::Ace,
        other => panic!("unknown rank {other}"),
    };
    let suit = match suit {
        "s" => Suit::Spades,
        "h" => Suit::Hearts,
        "d" => Suit::Diamonds,
        "c" => Suit::Clubs,
        other => panic!("unknown suit {other}"),
    };
    Card::Natural { rank, suit }
}

pub fn cards(names: &str) -> Vec<Card> {
    names.split_whitespace().map(c).collect()
}

/// A table with these rows and hands, no strawmen, `leader` to lead.
pub fn table(rows: &[&str], hands: [&str; 2], leader: u8) -> State {
    State {
        config: Config::default(),
        seed: 0,
        dealer: Seat(1 - leader),
        rows: rows.iter().map(|r| cards(r)).collect(),
        nines_out: Vec::new(),
        unused: Vec::new(),
        hands: hands.iter().map(|h| cards(h)).collect(),
        strawmen: vec![[Strawman::default(); STRAWMEN]; 2],
        trick: Vec::new(),
        to_place: Vec::new(),
        last_trick: None,
        captured: vec![Vec::new(); 2],
        void: vec![[false; 4]; 2],
        tricks: 0,
        turn: Some(Seat(leader)),
    }
}

/// Puts strawmen (`up`, `down`) in front of `seat`.
pub fn with_strawmen(mut s: State, seat: u8, stacks: &[(&str, &str)]) -> State {
    for (k, &(up, down)) in stacks.iter().enumerate() {
        s.strawmen[usize::from(seat)][k] = Strawman {
            up: (!up.is_empty()).then(|| c(up)),
            down: (!down.is_empty()).then(|| c(down)),
        };
    }
    s
}
