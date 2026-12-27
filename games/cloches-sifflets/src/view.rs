use serde::Serialize;

use crate::{Mark, Size, State, Status};

/// How the marks of a line stand against its clue. Says nothing of the
/// solution.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum LineState {
    Open,
    /// The marked groups match the clue.
    Done,
    /// No way to fill the blanks can match the clue any more.
    Broken,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Line {
    pub groups: Vec<u8>,
    pub state: LineState,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    pub size: Size,
    pub side: u8,
    /// The rows, counting bells, from the top.
    pub rows: Vec<Line>,
    /// The columns, counting whistles, from the left.
    pub columns: Vec<Line>,
    /// Row by row.
    pub marks: Vec<Mark>,
    /// The cells settled by a hint, in order.
    pub hinted: Vec<u8>,
    pub blanks: u32,
    pub status: Status,
    pub moves: u32,
    /// Once the game is over.
    pub solution: Option<Vec<Mark>>,
}

impl View {
    pub(crate) fn of(s: &State) -> View {
        let side = s.puzzle.side;
        let line = |l: usize| Line {
            groups: s.puzzle.clues[l].clone(),
            state: if s.puzzle.is_done(&s.marks, l) {
                LineState::Done
            } else if s.puzzle.is_possible(&s.marks, l) {
                LineState::Open
            } else {
                LineState::Broken
            },
        };
        View {
            size: s.config.size,
            side: side as u8,
            rows: (0..side).map(line).collect(),
            columns: (side..2 * side).map(line).collect(),
            marks: s.marks.clone(),
            hinted: s.hinted.clone(),
            blanks: s.marks.iter().filter(|m| **m == Mark::Blank).count() as u32,
            status: s.status,
            moves: s.moves,
            solution: (s.status != Status::Playing).then(|| s.puzzle.solution.clone()),
        }
    }
}
