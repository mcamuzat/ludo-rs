use ludo_core::Viewer;
use serde::Serialize;

use crate::{cart_sum, Event, State, Step};

/// Everything but the rolls to come is public.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    pub players: u8,
    /// Rounds finished, and in all.
    pub round: u32,
    pub rounds: u32,
    /// Each seat's cart, front first.
    pub carts: Vec<Vec<u8>>,
    pub sums: Vec<u32>,
    /// Dice rolled for a cart and not yet arranged, by seat.
    pub rolled: Vec<Vec<u8>>,
    pub step: Step,
    /// The seat to move (meaningless while arranging or once over).
    pub turn: u8,
    /// The seat that may not be aimed at this turn.
    pub protected: Option<u8>,
    pub scores: Vec<u32>,
    pub history: Vec<Vec<u32>>,
    pub events: Vec<Event>,
    pub over: bool,
    /// The seats with the highest total once the game is over.
    pub winners: Vec<u8>,
}

impl View {
    pub fn of(s: &State, _viewer: Viewer) -> Self {
        let over = s.over();
        let top = s.scores.iter().copied().max().unwrap_or(0);
        View {
            players: s.players,
            round: s.round,
            rounds: s.rounds,
            carts: s.carts.clone(),
            sums: s.carts.iter().map(|c| cart_sum(c)).collect(),
            rolled: s.rolled.clone(),
            step: s.step,
            turn: s.turn.0,
            protected: s.protected,
            scores: s.scores.clone(),
            history: s.history.clone(),
            events: s.events.clone(),
            over,
            winners: if over {
                (0..s.players)
                    .filter(|&i| s.scores[usize::from(i)] == top)
                    .collect()
            } else {
                Vec::new()
            },
        }
    }
}
