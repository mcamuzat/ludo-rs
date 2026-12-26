use serde::Serialize;

use crate::{Level, State, Status};

/// Everything is face up but the solution, shown at the end.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    pub level: Level,
    pub side: u8,
    /// Numbers 1 to `matSize`.
    pub mat_size: u8,
    /// How many times each number appears in a row or a column.
    pub repeats: u8,
    /// The mat of each cell, row by row.
    pub mats: Vec<u8>,
    /// By mat: does it lie along a column?
    pub upright: Vec<bool>,
    /// 0: empty.
    pub values: Vec<u8>,
    pub given: Vec<u8>,
    /// The cells filled by a hint, the last one at the end.
    pub hinted: Vec<u8>,
    /// Cells whose number breaks a rule with the others written.
    pub conflicts: Vec<u8>,
    pub status: Status,
    pub moves: u32,
    pub solution: Option<Vec<u8>>,
}

impl View {
    pub(crate) fn of(s: &State) -> View {
        let p = &s.puzzle;
        let side = p.side();
        let mut upright = vec![false; side * usize::from(p.repeats)];
        for cell in 0..p.mats.len() - side {
            if p.mats[cell] == p.mats[cell + side] {
                upright[usize::from(p.mats[cell])] = true;
            }
        }
        View {
            level: s.config.level,
            side: side as u8,
            mat_size: p.mat_size,
            repeats: p.repeats,
            mats: p.mats.clone(),
            upright,
            values: s.values.clone(),
            given: (0..p.clues.len())
                .filter(|&c| p.clues[c] != 0)
                .map(|c| c as u8)
                .collect(),
            hinted: s.hinted.clone(),
            conflicts: p.rules().conflicts(&s.values),
            status: s.status,
            moves: s.moves,
            solution: (s.status != Status::Playing).then(|| p.solution.clone()),
        }
    }
}
