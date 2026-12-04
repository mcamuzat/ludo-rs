use ludo_core::Viewer;
use serde::Serialize;

use crate::{Event, Fish, State};

/// A fish with the bait power it needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct FishView {
    pub sides: u8,
    pub size: u8,
    pub need: u8,
}

impl FishView {
    fn of(f: Fish) -> Self {
        FishView {
            sides: f.sides,
            size: f.size,
            need: f.need(),
        }
    }
}

/// Everything but the rolls to come is public.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    pub players: u8,
    pub turn: u8,
    pub ponds: Vec<Vec<FishView>>,
    pub buckets: Vec<Vec<FishView>>,
    pub scores: Vec<u32>,
    /// A fish just caught, waiting to be kept or released.
    pub caught: Option<FishView>,
    /// Seats in the order their pond emptied.
    pub emptied: Vec<u8>,
    /// Turns left in the final round (`None` before it starts).
    pub final_turns: Option<u8>,
    pub last: Option<Event>,
    pub over: bool,
    /// The winning seats once the game is over.
    pub winners: Vec<u8>,
}

impl View {
    pub fn of(s: &State, _viewer: Viewer) -> Self {
        let n = usize::from(s.players);
        let fish = |v: &Vec<Fish>| v.iter().map(|&f| FishView::of(f)).collect();
        View {
            players: s.players,
            turn: s.turn,
            ponds: s.ponds.iter().map(fish).collect(),
            buckets: s.buckets.iter().map(fish).collect(),
            scores: (0..n).map(|i| s.score(i)).collect(),
            caught: s.caught.map(FishView::of),
            emptied: s.emptied.clone(),
            final_turns: s.final_turns,
            last: s.last,
            over: s.over,
            winners: match <crate::Chum as ludo_core::Game>::outcome(s) {
                Some(ludo_core::Outcome::Ranked(ranks)) => (0..s.players)
                    .filter(|&i| ranks[usize::from(i)] == 0)
                    .collect(),
                None => Vec::new(),
            },
        }
    }
}
