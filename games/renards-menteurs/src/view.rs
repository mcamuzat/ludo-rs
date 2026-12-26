use serde::Serialize;

use crate::puzzle::neighbours;
use crate::{Level, Mark, Size, State, Status};

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    pub level: Level,
    pub size: Size,
    pub side: u8,
    /// What each animal says, row by row.
    pub clues: Vec<u8>,
    pub marks: Vec<Mark>,
    /// The burrows whose mark cannot be changed.
    pub fixed: Vec<u8>,
    pub hints: u32,
    pub foxes: u32,
    pub foxes_marked: u32,
    /// Marked burrows whose number contradicts the marks around them: an
    /// owl that would lie, a fox that would tell the truth. Says nothing of
    /// the solution.
    pub conflicts: Vec<u8>,
    pub status: Status,
    pub moves: u32,
    /// The burrows of the foxes, once the game is over.
    pub solution: Option<Vec<u8>>,
}

impl View {
    pub(crate) fn of(s: &State) -> View {
        let fox = s.marked(Mark::Fox);
        let owl = s.marked(Mark::Owl);
        let list = |set: u64| -> Vec<u8> {
            (0..s.marks.len() as u8)
                .filter(|&cell| set >> cell & 1 == 1)
                .collect()
        };
        let conflicts = (0..s.marks.len())
            .filter(|&cell| {
                let around = neighbours(s.puzzle.side, cell);
                let clue = u32::from(s.puzzle.clues[cell]);
                let sure = (around & fox).count_ones();
                let most = (around & !owl).count_ones();
                match s.marks[cell] {
                    Mark::Blank => false,
                    Mark::Owl => clue < sure || clue > most,
                    Mark::Fox => sure == most && clue == sure,
                }
            })
            .map(|cell| cell as u8)
            .collect();
        View {
            level: s.config.level,
            size: s.config.size,
            side: s.puzzle.side as u8,
            clues: s.puzzle.clues.clone(),
            marks: s.marks.clone(),
            fixed: list(s.fixed),
            hints: s.hints,
            foxes: s.puzzle.foxes,
            foxes_marked: fox.count_ones(),
            conflicts,
            status: s.status,
            moves: s.moves,
            solution: (s.status != Status::Playing).then(|| list(s.puzzle.solution)),
        }
    }
}
