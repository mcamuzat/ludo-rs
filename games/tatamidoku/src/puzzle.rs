//! The grid: its mats, its numbers, and the deductions that solve it.
//! Cells count row by row from the top left; every draw is a `u32`, and the
//! searches are bounded in steps, never in time, so that a seed gives the
//! same grid in the browser and natively.

use rand::Rng;
use serde::{Deserialize, Serialize};

use crate::Level;

/// Steps of one attempt at laying the mats, or at filling them.
const LAY_STEPS: u32 = 5_000;
const FILL_STEPS: u32 = 200;
/// Steps spent proving that a number can go (level Hard); past them it stays.
const PROOF_STEPS: u32 = 60;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Puzzle {
    /// Numbers 1 to `mat_size`; also the length of a mat.
    pub mat_size: u8,
    /// How many times each number appears in a row or a column.
    pub repeats: u8,
    /// The mat of each cell.
    pub mats: Vec<u8>,
    pub solution: Vec<u8>,
    /// The numbers given at the start (0: none).
    pub clues: Vec<u8>,
}

/// The numbers each cell may still hold: bit `v` for the number `v`.
type Marks = Vec<u8>;

/// The marks contradict the rules.
#[derive(Debug)]
pub(crate) struct Contradiction;

/// The rules on one layout of mats.
pub(crate) struct Rules {
    mat_size: usize,
    repeats: usize,
    /// The other cells of its mat and its orthogonal neighbours: none may
    /// hold the cell's number.
    peers: Vec<Vec<usize>>,
    mats: Vec<Vec<usize>>,
    /// Rows, then columns.
    lines: Vec<Vec<usize>>,
}

fn single(marks: u8) -> bool {
    marks.count_ones() == 1
}

/// Up, down, left and right.
pub fn neighbours(side: usize, cell: usize) -> Vec<usize> {
    let (row, col) = (cell / side, cell % side);
    let mut out = Vec::with_capacity(4);
    if row > 0 {
        out.push(cell - side);
    }
    if col > 0 {
        out.push(cell - 1);
    }
    if col + 1 < side {
        out.push(cell + 1);
    }
    if row + 1 < side {
        out.push(cell + side);
    }
    out
}

impl Rules {
    pub(crate) fn new(mat_size: usize, repeats: usize, mat_of: &[u8]) -> Rules {
        let side = mat_size * repeats;
        let mut mats = vec![Vec::with_capacity(mat_size); side * repeats];
        for (cell, &mat) in mat_of.iter().enumerate() {
            mats[usize::from(mat)].push(cell);
        }
        let peers = (0..side * side)
            .map(|cell| {
                let mut peers = neighbours(side, cell);
                for &mate in &mats[usize::from(mat_of[cell])] {
                    if mate != cell && !peers.contains(&mate) {
                        peers.push(mate);
                    }
                }
                peers
            })
            .collect();
        let rows = (0..side).map(|r| (0..side).map(|c| r * side + c).collect());
        let cols = (0..side).map(|c| (0..side).map(|r| r * side + c).collect());
        Rules {
            mat_size,
            repeats,
            peers,
            mats,
            lines: rows.chain(cols).collect(),
        }
    }

    fn full(&self) -> u8 {
        ((1 << self.mat_size) - 1) << 1
    }

    fn marks(&self, values: &[u8]) -> Marks {
        values
            .iter()
            .map(|&v| if v == 0 { self.full() } else { 1 << v })
            .collect()
    }

    /// Every cell left with one number, every number left with as many
    /// places as it needs in a mat or a line, until nothing moves.
    fn propagate(&self, marks: &mut [u8]) -> Result<(), Contradiction> {
        loop {
            let mut moved = false;
            for (cell, peers) in self.peers.iter().enumerate() {
                let m = marks[cell];
                if m == 0 {
                    return Err(Contradiction);
                }
                if single(m) {
                    for &peer in peers {
                        moved |= marks[peer] & m != 0;
                        marks[peer] &= !m;
                    }
                }
            }
            let mats = self.mats.iter().map(|m| (m, 1));
            for (cells, times) in mats.chain(self.lines.iter().map(|l| (l, self.repeats))) {
                for v in 1..=self.mat_size {
                    let bit = 1 << v;
                    let open = cells.iter().filter(|&&c| marks[c] & bit != 0).count();
                    let set = cells.iter().filter(|&&c| marks[c] == bit).count();
                    if open < times || set > times {
                        return Err(Contradiction);
                    }
                    if open == set {
                        continue;
                    }
                    if open == times {
                        for &c in cells {
                            if marks[c] & bit != 0 {
                                marks[c] = bit;
                            }
                        }
                        moved = true;
                    } else if set == times {
                        for &c in cells {
                            if marks[c] != bit {
                                marks[c] &= !bit;
                            }
                        }
                        moved = true;
                    }
                }
            }
            if !moved {
                return Ok(());
            }
        }
    }

    /// A full grid agreeing with the marks, numbers tried in random order.
    /// `Err` when the steps run out.
    fn fill<R: Rng + ?Sized>(
        &self,
        mut marks: Marks,
        rng: &mut R,
        steps: &mut u32,
    ) -> Result<Option<Marks>, ()> {
        if *steps == 0 {
            return Err(());
        }
        *steps -= 1;
        if self.propagate(&mut marks).is_err() {
            return Ok(None);
        }
        let open = (0..marks.len())
            .filter(|&c| !single(marks[c]))
            .min_by_key(|&c| marks[c].count_ones());
        let Some(cell) = open else {
            return Ok(Some(marks));
        };
        let mut numbers: Vec<u8> = (1..=self.mat_size as u8).collect();
        shuffle(&mut numbers, rng);
        for v in numbers {
            if marks[cell] >> v & 1 == 1 {
                let mut next = marks.clone();
                next[cell] = 1 << v;
                if let Some(found) = self.fill(next, rng, steps)? {
                    return Ok(Some(found));
                }
            }
        }
        Ok(None)
    }

    /// The cells whose number breaks a rule: twice in a mat, twice side by
    /// side, or too many times in a line.
    pub(crate) fn conflicts(&self, values: &[u8]) -> Vec<u8> {
        let mut wrong: Vec<bool> = (0..values.len())
            .map(|c| values[c] != 0 && self.peers[c].iter().any(|&p| values[p] == values[c]))
            .collect();
        for line in &self.lines {
            for v in 1..=self.mat_size as u8 {
                let holders = || line.iter().filter(|&&c| values[c] == v);
                if holders().count() > self.repeats {
                    holders().for_each(|&c| wrong[c] = true);
                }
            }
        }
        (0..values.len())
            .filter(|&c| wrong[c])
            .map(|c| c as u8)
            .collect()
    }

    /// The simplest deductions: a mat with one empty cell, or a line whose
    /// empty cells all take the same number. The first cell they give.
    fn plain_step(&self, values: &[u8]) -> Option<(usize, u8)> {
        let mats = self.mats.iter().map(|m| (m, 1));
        mats.chain(self.lines.iter().map(|l| (l, self.repeats)))
            .find_map(|(cells, times)| {
                let mut count = [0; 8];
                for &c in cells {
                    count[usize::from(values[c])] += 1;
                }
                let mut missing = (1..=self.mat_size).filter(|&v| count[v] < times);
                let v = missing.next()?;
                if missing.next().is_some() {
                    return None;
                }
                let cell = cells.iter().find(|&&c| values[c] == 0)?;
                Some((*cell, v as u8))
            })
    }

    /// Do the plain deductions alone fill the grid?
    pub(crate) fn plainly_solvable(&self, values: &[u8]) -> bool {
        let mut values = values.to_vec();
        while let Some((cell, v)) = self.plain_step(&values) {
            values[cell] = v;
        }
        values.iter().all(|&v| v != 0)
    }

    /// Do all the deductions, without any supposition, fill the grid?
    pub(crate) fn logically_solvable(&self, values: &[u8]) -> bool {
        let mut marks = self.marks(values);
        self.propagate(&mut marks).is_ok() && marks.iter().all(|&m| single(m))
    }

    /// With `cell` emptied, is its number still the only one possible?
    fn forced<R: Rng + ?Sized>(&self, values: &[u8], cell: usize, v: u8, rng: &mut R) -> bool {
        let mut marks = self.marks(values);
        marks[cell] = self.full() & !(1 << v);
        let mut steps = PROOF_STEPS;
        matches!(self.fill(marks, rng, &mut steps), Ok(None))
    }
}

pub(crate) fn shuffle<T, R: Rng + ?Sized>(items: &mut [T], rng: &mut R) {
    for i in (1..items.len()).rev() {
        items.swap(i, rng.gen_range(0..=i as u32) as usize);
    }
}

/// Covers the grid with straight mats, or gives up when the steps run out.
fn lay<R: Rng + ?Sized>(
    mat_size: usize,
    side: usize,
    mats: &mut [u8],
    next: u8,
    steps: &mut u32,
    rng: &mut R,
) -> bool {
    const BARE: u8 = u8::MAX;
    let Some(first) = mats.iter().position(|&m| m == BARE) else {
        return true;
    };
    if *steps == 0 {
        return false;
    }
    *steps -= 1;
    let mut strides = [1, side];
    shuffle(&mut strides, rng);
    for stride in strides {
        let last = if stride == 1 {
            first % side + mat_size <= side
        } else {
            first / side + mat_size <= side
        };
        let cells = (0..mat_size).map(|i| first + i * stride);
        if !last || cells.clone().any(|c| mats[c] != BARE) {
            continue;
        }
        cells.clone().for_each(|c| mats[c] = next);
        if lay(mat_size, side, mats, next + 1, steps, rng) {
            return true;
        }
        cells.for_each(|c| mats[c] = BARE);
    }
    false
}

impl Puzzle {
    pub fn side(&self) -> usize {
        usize::from(self.mat_size) * usize::from(self.repeats)
    }

    /// Do the plain deductions alone fill the grid?
    pub fn is_plain(&self) -> bool {
        self.rules().plainly_solvable(&self.clues)
    }

    /// Do the deductions fill the grid without any supposition?
    pub fn is_logical(&self) -> bool {
        self.rules().logically_solvable(&self.clues)
    }

    pub(crate) fn rules(&self) -> Rules {
        Rules::new(self.mat_size.into(), self.repeats.into(), &self.mats)
    }

    pub fn generate<R: Rng + ?Sized>(
        mat_size: usize,
        repeats: usize,
        level: Level,
        rng: &mut R,
    ) -> Puzzle {
        loop {
            if let Some(full) = Puzzle::full(mat_size, repeats, rng) {
                let puzzle = full.thinned(level, rng);
                // Hard: the deductions alone must not be enough.
                if level != Level::Hard || !puzzle.is_logical() {
                    return puzzle;
                }
            }
        }
    }

    /// Mats laid at random, then filled: every number is a clue.
    fn full<R: Rng + ?Sized>(mat_size: usize, repeats: usize, rng: &mut R) -> Option<Puzzle> {
        let side = mat_size * repeats;
        let mut mats = vec![u8::MAX; side * side];
        if !lay(mat_size, side, &mut mats, 0, &mut LAY_STEPS.clone(), rng) {
            return None;
        }
        let rules = Rules::new(mat_size, repeats, &mats);
        let blank = rules.marks(&vec![0; side * side]);
        let marks = rules.fill(blank, rng, &mut FILL_STEPS.clone()).ok()??;
        let solution: Vec<u8> = marks.iter().map(|m| m.trailing_zeros() as u8).collect();
        Some(Puzzle {
            mat_size: mat_size as u8,
            repeats: repeats as u8,
            mats,
            clues: solution.clone(),
            solution,
        })
    }

    /// Removes every clue the level can do without, in random order.
    fn thinned<R: Rng + ?Sized>(mut self, level: Level, rng: &mut R) -> Puzzle {
        let rules = self.rules();
        let mut cells: Vec<usize> = (0..self.clues.len()).collect();
        shuffle(&mut cells, rng);
        for cell in cells {
            let v = std::mem::take(&mut self.clues[cell]);
            let fine = match level {
                Level::Easy => rules.plainly_solvable(&self.clues),
                Level::Normal => rules.logically_solvable(&self.clues),
                Level::Hard => rules.forced(&self.clues, cell, v, rng),
            };
            if !fine {
                self.clues[cell] = v;
            }
        }
        self
    }

    /// The easiest empty cell to fill from these (right) numbers: a plain
    /// deduction, else the cell left with the fewest numbers.
    pub fn next_step(&self, values: &[u8]) -> Option<usize> {
        let rules = self.rules();
        if let Some((cell, _)) = rules.plain_step(values) {
            return Some(cell);
        }
        let left = |cell: usize| {
            let taken = rules.peers[cell]
                .iter()
                .fold(0u8, |m, &p| m | 1 << values[p]);
            (rules.full() & !taken).count_ones()
        };
        (0..values.len())
            .filter(|&c| values[c] == 0)
            .min_by_key(|&c| left(c))
    }
}
