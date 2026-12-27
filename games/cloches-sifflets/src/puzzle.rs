//! The grid, its generator, and the one deduction that solves every grid.

use rand::Rng;
use serde::{Deserialize, Serialize};

use crate::Mark;

/// Lines are numbered rows first (from the top), then columns (from the
/// left). Row clues count bells, column clues count whistles.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Puzzle {
    pub side: usize,
    /// The groups of each line, `2 * side` lines.
    pub clues: Vec<Vec<u8>>,
    /// Row by row, never `Blank`.
    pub solution: Vec<Mark>,
}

/// The lengths of the runs of set bits, from bit 0 up.
fn runs(mask: u32, len: usize) -> Vec<u8> {
    let mut out = Vec::new();
    let mut run = 0;
    for i in 0..=len {
        if mask >> i & 1 == 1 {
            run += 1;
        } else if run > 0 {
            out.push(run);
            run = 0;
        }
    }
    out
}

/// What the arrangements of a line have in common.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Common {
    /// Cells in a group in every arrangement.
    pub always: u32,
    /// Cells in a group in at least one.
    pub sometimes: u32,
}

/// Goes through every arrangement of `groups` in `len` cells that covers all
/// of `inside` and nothing of `outside`; `None` if there is none.
pub fn arrangements(groups: &[u8], len: usize, inside: u32, outside: u32) -> Option<Common> {
    fn place(
        groups: &[u8],
        from: usize,
        len: usize,
        placed: u32,
        known: (u32, u32),
        out: &mut Option<Common>,
    ) {
        let (inside, outside) = known;
        let Some((&group, rest)) = groups.split_first() else {
            if inside & !placed == 0 {
                let common = out.get_or_insert(Common {
                    always: placed,
                    sometimes: 0,
                });
                common.always &= placed;
                common.sometimes |= placed;
            }
            return;
        };
        let group = usize::from(group);
        for start in from..=len.saturating_sub(group) {
            // A cell of `inside` left behind can no longer be covered.
            if inside & ((1 << start) - 1) & !placed != 0 {
                break;
            }
            let block = ((1u32 << group) - 1) << start;
            if start + group <= len && block & outside == 0 {
                place(rest, start + group + 1, len, placed | block, known, out);
            }
        }
    }
    let mut out = None;
    place(groups, 0, len, 0, (inside, outside), &mut out);
    out
}

impl Puzzle {
    /// [U] Draws grids until one can be solved by logic alone. Such a grid
    /// has exactly one solution.
    pub fn generate<R: Rng + ?Sized>(side: usize, rng: &mut R) -> Puzzle {
        loop {
            let solution = (0..side * side)
                .map(|_| {
                    if rng.gen_bool(0.5) {
                        Mark::Bell
                    } else {
                        Mark::Whistle
                    }
                })
                .collect();
            let puzzle = Puzzle::of(side, solution);
            if puzzle.solves() {
                return puzzle;
            }
        }
    }

    /// The puzzle whose answer is this grid.
    pub fn of(side: usize, solution: Vec<Mark>) -> Puzzle {
        let mut puzzle = Puzzle {
            side,
            clues: Vec::new(),
            solution,
        };
        puzzle.clues = (0..2 * side)
            .map(|line| runs(puzzle.masks(&puzzle.solution, line).0, side))
            .collect();
        puzzle
    }

    /// The symbol the clue of a line counts, then the other one.
    pub fn symbols(&self, line: usize) -> (Mark, Mark) {
        if line < self.side {
            (Mark::Bell, Mark::Whistle)
        } else {
            (Mark::Whistle, Mark::Bell)
        }
    }

    /// The cell at this place of a line.
    pub fn cell(&self, line: usize, place: usize) -> usize {
        if line < self.side {
            line * self.side + place
        } else {
            place * self.side + line - self.side
        }
    }

    /// Where the line holds the symbol it counts, and where the other one.
    fn masks(&self, marks: &[Mark], line: usize) -> (u32, u32) {
        let (counted, other) = self.symbols(line);
        let mask = |wanted: Mark| {
            (0..self.side)
                .filter(|&i| marks[self.cell(line, i)] == wanted)
                .fold(0, |m, i| m | 1 << i)
        };
        (mask(counted), mask(other))
    }

    /// Do the marked groups of the line match its clue, blanks aside?
    pub fn is_done(&self, marks: &[Mark], line: usize) -> bool {
        runs(self.masks(marks, line).0, self.side) == self.clues[line]
    }

    /// Can the blanks of the line still be filled to match its clue?
    pub fn is_possible(&self, marks: &[Mark], line: usize) -> bool {
        let (counted, other) = self.masks(marks, line);
        arrangements(&self.clues[line], self.side, counted, other).is_some()
    }

    /// The blanks of a line that its clue and its marks settle.
    fn deduce(&self, marks: &[Mark], line: usize) -> Vec<(usize, Mark)> {
        let (counted, other) = self.masks(marks, line);
        let Some(common) = arrangements(&self.clues[line], self.side, counted, other) else {
            return Vec::new();
        };
        let (symbol, opposite) = self.symbols(line);
        (0..self.side)
            .filter(|i| (counted | other) >> i & 1 == 0)
            .filter_map(|i| {
                let mark = if common.always >> i & 1 == 1 {
                    symbol
                } else if common.sometimes >> i & 1 == 0 {
                    opposite
                } else {
                    return None;
                };
                Some((self.cell(line, i), mark))
            })
            .collect()
    }

    /// A blank that a single line proves, from marks that are all right.
    pub fn next_step(&self, marks: &[Mark]) -> Option<usize> {
        (0..2 * self.side).find_map(|line| Some(self.deduce(marks, line).first()?.0))
    }

    /// Does looking at one line at a time fill the whole grid?
    pub fn solves(&self) -> bool {
        let mut marks = vec![Mark::Blank; self.side * self.side];
        loop {
            let mut moved = false;
            for line in 0..2 * self.side {
                for (cell, mark) in self.deduce(&marks, line) {
                    marks[cell] = mark;
                    moved = true;
                }
            }
            if !moved {
                return marks == self.solution;
            }
        }
    }
}
