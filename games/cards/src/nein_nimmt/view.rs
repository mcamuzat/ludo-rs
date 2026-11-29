use ludo_core::{Seat, Viewer};
use serde::Serialize;

use super::{Action, LastTrick, State, ROWS, TRICKS};
use crate::deck::Card;

/// A strawman as everyone sees it: the face-up card, and whether a
/// face-down card lies under it (or lies uncovered, to be turned up).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StrawmanView {
    pub up: Option<Card>,
    pub face_down: bool,
}

/// What one seat sees: its own hand, both rows of strawmen, the centre, the
/// cards captured and the scores. Never the other hand, a face-down card
/// nor the seed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    pub me: Option<Seat>,
    /// By suit, then highest first (empty for a spectator).
    pub hand: Vec<Card>,
    pub hand_counts: Vec<u8>,
    pub strawmen: Vec<Vec<StrawmanView>>,
    pub rows: Vec<Vec<Card>>,
    pub nines_out: Vec<Card>,
    pub unused: u8,
    pub trick: Vec<(Seat, Card)>,
    pub last_trick: Option<LastTrick>,
    /// The card waiting for its row, and the rows it may go to.
    pub placing: Option<Placing>,
    /// By seat, captured cards sorted.
    pub captured: Vec<Vec<Card>>,
    pub points: Vec<i32>,
    pub dealer: Seat,
    /// From 1, for display (the last trick once over).
    pub trick_number: u8,
    pub tricks: u8,
    pub turn: Option<Seat>,
    pub legal: Vec<Action>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Placing {
    pub seat: Seat,
    pub card: Card,
    pub rows: Vec<u8>,
    /// The card goes below every row and takes the row chosen.
    pub takes: bool,
}

impl View {
    pub fn of(s: &State, viewer: Viewer) -> Self {
        let me = match viewer {
            Viewer::Seat(seat) if seat.index() < s.hands.len() => Some(seat),
            _ => None,
        };
        let mut hand = me.map(|m| s.hands[m.index()].clone()).unwrap_or_default();
        hand.sort_by_key(|c| (c.suit(), std::cmp::Reverse(c.rank())));
        let placing = s.to_place.first().map(|&(seat, card)| {
            let rows = s.rows_for(card);
            let takes = rows.len() == ROWS
                && s.rows
                    .iter()
                    .all(|r| r.last().is_some_and(|&l| l.rank() >= card.rank()));
            Placing {
                seat,
                card,
                rows,
                takes,
            }
        });
        Self {
            me,
            hand,
            hand_counts: s.hands.iter().map(|h| h.len() as u8).collect(),
            strawmen: s
                .strawmen
                .iter()
                .map(|stacks| {
                    stacks
                        .iter()
                        .map(|st| StrawmanView {
                            up: st.up,
                            face_down: st.down.is_some(),
                        })
                        .collect()
                })
                .collect(),
            rows: s.rows.clone(),
            nines_out: s.nines_out.clone(),
            unused: s.unused.len() as u8,
            trick: s.trick.clone(),
            last_trick: s.last_trick.clone(),
            placing,
            captured: s
                .captured
                .iter()
                .map(|c| {
                    let mut c = c.clone();
                    c.sort_by_key(|c| (c.rank(), c.suit()));
                    c
                })
                .collect(),
            points: s.points(),
            dealer: s.dealer,
            trick_number: (s.tricks + 1).min(TRICKS),
            tricks: TRICKS,
            turn: s.turn,
            legal: me.map(|m| s.moves(m)).unwrap_or_default(),
        }
    }
}
