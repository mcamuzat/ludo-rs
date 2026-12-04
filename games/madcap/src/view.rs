use ludo_core::Viewer;
use serde::Serialize;

use crate::{LastMove, State, TURNS};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct DieView {
    pub colour: u8,
    pub pips: u8,
    pub used: bool,
}

/// Everything is public.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    /// Grouped by colour (red, black, blue), in ascending pips.
    pub dice: Vec<DieView>,
    /// Level of each barrel (red, black, blue), `null` outside the mine.
    pub barrels: [Option<u8>; 3],
    pub gold: [u32; 2],
    pub turn: u8,
    /// The barrel the player to move may not send this turn.
    pub forbidden: Option<u8>,
    pub turns_left: u8,
    pub last: Option<LastMove>,
    pub over: bool,
    /// The seats ranked first once the game is over (both on a draw).
    pub winners: Vec<u8>,
}

impl View {
    pub fn of(s: &State, _viewer: Viewer) -> Self {
        let over = s.over();
        View {
            dice: s
                .dice
                .iter()
                .map(|d| DieView {
                    colour: d.colour,
                    pips: d.pips,
                    used: d.used,
                })
                .collect(),
            barrels: s.barrels,
            gold: s.gold,
            turn: s.turn.0,
            forbidden: if over { None } else { s.forbidden() },
            turns_left: TURNS - s.played,
            last: s.last,
            over,
            winners: if !over {
                Vec::new()
            } else {
                (0..2u8)
                    .filter(|&i| s.gold[usize::from(i)] >= s.gold[usize::from(1 - i)])
                    .collect()
            },
        }
    }
}
