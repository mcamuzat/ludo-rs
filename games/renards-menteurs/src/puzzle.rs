//! The grid: what each animal says, and the deductions that solve it.
//! Sets of burrows are bit masks, row by row from the top left.

use rand::Rng;
use serde::{Deserialize, Serialize};

use crate::Level;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Puzzle {
    pub side: usize,
    /// What the animal of each burrow says.
    pub clues: Vec<u8>,
    /// How many foxes there are; the player is told.
    pub foxes: u32,
    /// The burrows of the foxes.
    pub solution: u64,
    /// The burrows shown from the start.
    pub given: u64,
}

/// The burrows up, down, left and right of a burrow.
pub fn neighbours(side: usize, cell: usize) -> u64 {
    let (row, col) = (cell / side, cell % side);
    let mut mask = 0;
    if row > 0 {
        mask |= 1 << (cell - side);
    }
    if row + 1 < side {
        mask |= 1 << (cell + side);
    }
    if col > 0 {
        mask |= 1 << (cell - 1);
    }
    if col + 1 < side {
        mask |= 1 << (cell + 1);
    }
    mask
}

/// What is known so far: burrows proven foxes, burrows proven owls.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Known {
    pub fox: u64,
    pub owl: u64,
}

/// The clues contradict what is known.
#[derive(Debug)]
pub(crate) struct Contradiction;

struct Solver<'a> {
    clues: &'a [u8],
    around: Vec<u64>,
    foxes: u32,
    all: u64,
}

impl Solver<'_> {
    fn new(side: usize, clues: &[u8], foxes: u32) -> Solver<'_> {
        Solver {
            clues,
            around: (0..clues.len()).map(|c| neighbours(side, c)).collect(),
            foxes,
            all: (1 << clues.len()) - 1,
        }
    }

    /// The direct consequences of each number, then of the total, once.
    fn pass(&self, mut k: Known) -> Result<Known, Contradiction> {
        for (cell, &clue) in self.clues.iter().enumerate() {
            let clue = u32::from(clue);
            let open = self.around[cell] & !(k.fox | k.owl);
            let sure = (self.around[cell] & k.fox).count_ones();
            let most = sure + open.count_ones();
            let bit = 1 << cell;
            if clue < sure || clue > most {
                // It cannot be true: a fox speaks.
                k.fox |= bit;
            } else if open == 0 {
                // It is true: an owl speaks.
                k.owl |= bit;
            }
            if k.owl & bit != 0 {
                if clue == sure {
                    k.owl |= open;
                } else if clue == most {
                    k.fox |= open;
                }
            } else if k.fox & bit != 0 && open.count_ones() == 1 {
                // The last neighbour must make the lie a lie.
                if clue == sure {
                    k.fox |= open;
                } else if clue == most {
                    k.owl |= open;
                }
            }
            if k.fox & k.owl != 0 {
                return Err(Contradiction);
            }
        }
        let open = self.all & !(k.fox | k.owl);
        let sure = k.fox.count_ones();
        let most = sure + open.count_ones();
        if self.foxes < sure || self.foxes > most {
            return Err(Contradiction);
        }
        if self.foxes == sure {
            k.owl |= open;
        } else if self.foxes == most {
            k.fox |= open;
        }
        if k.fox & k.owl != 0 {
            return Err(Contradiction);
        }
        Ok(k)
    }

    /// Every direct consequence, until nothing moves.
    fn propagate(&self, mut k: Known) -> Result<Known, Contradiction> {
        loop {
            let next = self.pass(k)?;
            if next == k {
                return Ok(k);
            }
            k = next;
        }
    }

    /// Suppose a burrow holds a fox, or an owl: if the direct consequences
    /// contradict each other, it holds the other. The first such burrow,
    /// with everything that follows; `None` when no supposition helps.
    fn suppose(&self, k: Known) -> Result<Option<(usize, Known)>, Contradiction> {
        for cell in 0..self.clues.len() {
            let bit = 1 << cell;
            if (k.fox | k.owl) & bit != 0 {
                continue;
            }
            let fox = self.propagate(Known {
                fox: k.fox | bit,
                ..k
            });
            let owl = self.propagate(Known {
                owl: k.owl | bit,
                ..k
            });
            match (fox, owl) {
                (Ok(_), Ok(_)) => {}
                (Err(_), Err(_)) => return Err(Contradiction),
                (Ok(k), Err(_)) | (Err(_), Ok(k)) => return Ok(Some((cell, k))),
            }
        }
        Ok(None)
    }

    /// Everything single suppositions prove, and how many it took.
    fn deduce(&self, k: Known) -> Result<(Known, u32), Contradiction> {
        let mut k = self.propagate(k)?;
        let mut suppositions = 0;
        while let Some((_, next)) = self.suppose(k)? {
            k = next;
            suppositions += 1;
        }
        Ok((k, suppositions))
    }
}

impl Puzzle {
    fn solver(&self) -> Solver<'_> {
        Solver::new(self.side, &self.clues, self.foxes)
    }

    /// The animals of these burrows, known.
    fn known(&self, cells: u64) -> Known {
        Known {
            fox: cells & self.solution,
            owl: cells & !self.solution,
        }
    }

    /// The suppositions it takes to solve the grid from the given burrows,
    /// or `None` if they are not enough. Every step is a proof: a grid
    /// solved this way has no other solution.
    pub fn suppositions(&self) -> Option<u32> {
        let solver = self.solver();
        let (k, n) = solver.deduce(self.known(self.given)).ok()?;
        (k.fox | k.owl == solver.all).then_some(n)
    }

    /// The easiest burrow to prove, knowing the animals of `cells`: a direct
    /// consequence if there is one, a supposition otherwise.
    pub fn next_step(&self, cells: u64) -> Option<usize> {
        let solver = self.solver();
        let k = self.known(cells);
        let direct = solver.pass(k).ok()?;
        let new = (direct.fox | direct.owl) & !cells;
        if new != 0 {
            return Some(new.trailing_zeros() as usize);
        }
        solver.suppose(k).ok()?.map(|(cell, _)| cell)
    }

    /// Draws grids until one suits the level.
    pub fn generate<R: Rng + ?Sized>(side: usize, level: Level, rng: &mut R) -> Puzzle {
        let cells = (side * side) as u32;
        loop {
            // [C] 16 and 17 foxes on the 6x6.
            let foxes = rng.gen_range(cells * 2 / 5..=cells / 2);
            let mut puzzle = Puzzle::draw(side, foxes, rng);
            match level {
                Level::Easy => puzzle.give_until_direct(rng),
                Level::Medium => puzzle.given = 1 << rng.gen_range(0..cells),
                Level::Hard => {}
            }
            if puzzle
                .suppositions()
                .is_some_and(|n| level.accepts(side, n))
            {
                return puzzle;
            }
        }
    }

    /// Shows burrows, each one not provable from the others, until the
    /// direct consequences alone solve the grid.
    fn give_until_direct<R: Rng + ?Sized>(&mut self, rng: &mut R) {
        let solver = Solver::new(self.side, &self.clues, self.foxes);
        let mut given = 0;
        while let Ok(k) = solver.propagate(Known {
            fox: given & self.solution,
            owl: given & !self.solution,
        }) {
            let open = solver.all & !(k.fox | k.owl);
            if open == 0 {
                break;
            }
            let cell = rng.gen_range(0..self.clues.len() as u32);
            given |= open & 1 << cell;
        }
        self.given = given;
    }

    /// Foxes placed at random; owls tell the truth, each fox says another
    /// number, never more than it has neighbours.
    fn draw<R: Rng + ?Sized>(side: usize, foxes: u32, rng: &mut R) -> Puzzle {
        let cells = side * side;
        let mut solution: u64 = 0;
        while solution.count_ones() < foxes {
            solution |= 1 << rng.gen_range(0..cells as u32);
        }
        let clues = (0..cells)
            .map(|cell| {
                let around = neighbours(side, cell);
                let truth = (around & solution).count_ones();
                if solution >> cell & 1 == 0 {
                    return truth as u8;
                }
                let lie = rng.gen_range(0..around.count_ones());
                (if lie >= truth { lie + 1 } else { lie }) as u8
            })
            .collect();
        Puzzle {
            side,
            clues,
            foxes,
            solution,
            given: 0,
        }
    }
}
