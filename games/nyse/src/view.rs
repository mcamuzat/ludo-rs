use ludo_core::{Seat, Viewer};
use serde::Serialize;

use crate::{Action, Chip, Color, Event, Kind, Phase, State};

/// A chip as one viewer sees it: its colour always, its marking only if the
/// viewer has seen it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ChipView {
    pub color: Color,
    pub kind: Option<Kind>,
}

impl ChipView {
    fn of(chip: &Chip, me: Option<Seat>) -> Self {
        Self {
            color: chip.color,
            kind: me.filter(|&m| chip.seen_by(m)).map(|_| chip.kind),
        }
    }
}

/// What one seat sees: the board, the size of each supply pile, every hand's
/// colours (drawn in front of everyone), and the markings of the chips it
/// has held. Never the order of a pile, a valuation marker's marking nor a
/// marking it has not seen.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    pub me: Option<Seat>,
    pub players: u8,
    pub board: [u8; 6],
    /// Spot of each colour's marker (0 = A … 11 = L, 12 = gone).
    pub markers: [u8; 4],
    /// What one chip of each colour is worth now.
    pub values: [u32; 4],
    pub piles: [u8; 4],
    pub hands: Vec<Vec<ChipView>>,
    /// Each hand at the current values.
    pub worth: Vec<u32>,
    pub turn: Seat,
    pub phase: Phase,
    /// The chip a swap offers while its victim chooses.
    pub offered: Option<ChipView>,
    pub log: Vec<Event>,
    pub pending: Vec<Seat>,
    pub legal: Vec<Action>,
    /// Final ranks, once the game is over.
    pub ranks: Option<Vec<u8>>,
}

impl View {
    pub fn of(s: &State, viewer: Viewer) -> Self {
        let me = match viewer {
            Viewer::Seat(seat) if seat.index() < s.n() => Some(seat),
            _ => None,
        };
        Self {
            me,
            players: s.players,
            board: s.board,
            markers: s.markers,
            values: Color::ALL.map(|c| s.value(c)),
            piles: Color::ALL.map(|c| s.piles[c.index()].len() as u8),
            hands: s
                .hands
                .iter()
                .map(|h| h.iter().map(|c| ChipView::of(c, me)).collect())
                .collect(),
            worth: (0..s.players).map(|i| s.worth(Seat(i))).collect(),
            turn: s.turn,
            phase: s.phase,
            offered: s.offered.as_ref().map(|(_, c)| ChipView::of(c, me)),
            log: s.log.clone(),
            pending: s.pending_seat().into_iter().collect(),
            legal: me.map(|m| s.moves(m)).unwrap_or_default(),
            ranks: s.is_over().then(|| s.ranks()),
        }
    }
}
