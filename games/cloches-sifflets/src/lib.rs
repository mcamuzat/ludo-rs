//! Cloches et sifflets, a solo puzzle close to nonograms. Rules and their
//! sources: RULES.md.

mod heuristics;
pub mod puzzle;
mod view;

pub use puzzle::Puzzle;
pub use view::{Line, LineState, View};

use ludo_core::{
    Determinize, Game, GameMeta, GameOption, Illegal, OptionKind, Outcome, Pending, Seat, Viewer,
};
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

pub struct ClochesSifflets;

/// [C] Three sizes, the middle one 9×9; the two others are [U].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Size {
    Small,
    #[default]
    Medium,
    Large,
}

impl Size {
    pub fn side(self) -> usize {
        match self {
            Size::Small => 6,
            Size::Medium => 9,
            Size::Large => 12,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Config {
    pub size: Size,
}

/// What a cell holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Mark {
    Blank,
    Bell,
    Whistle,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Action {
    /// Writes a mark in a cell (`Blank` erases it). `cell` counts row by row
    /// from the top left.
    Mark { cell: u8, mark: Mark },
    /// [C] Fills the blanks of a line whose clue is met with the symbol the
    /// clue does not count. Rows come first, then columns.
    Fill { line: u8 },
    /// Writes the right mark in one cell, for good: over a wrong mark if
    /// there is one, in the next cell that can be proven otherwise.
    Hint,
    /// Erases every mark but those of the hints.
    Clear,
    /// Ends the game, lost, and shows the solution.
    GiveUp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Status {
    Playing,
    Won,
    GaveUp,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct State {
    pub config: Config,
    pub puzzle: Puzzle,
    pub marks: Vec<Mark>,
    /// The cells settled by a hint, in order.
    pub hinted: Vec<u8>,
    pub status: Status,
    pub moves: u32,
}

impl State {
    /// A game on this puzzle, nothing marked yet.
    pub fn fresh(config: Config, puzzle: Puzzle) -> State {
        State {
            config,
            marks: vec![Mark::Blank; puzzle.solution.len()],
            hinted: Vec::new(),
            status: Status::Playing,
            moves: 0,
            puzzle,
        }
    }

    fn is_hinted(&self, cell: usize) -> bool {
        self.hinted.iter().any(|&c| usize::from(c) == cell)
    }

    /// The cell a hint settles. There is one until the grid is solved.
    fn next_hint(&self) -> Option<usize> {
        (0..self.marks.len())
            .find(|&c| self.marks[c] != Mark::Blank && self.marks[c] != self.puzzle.solution[c])
            .or_else(|| self.puzzle.next_step(&self.marks))
    }

    fn erasable(&self) -> bool {
        (0..self.marks.len()).any(|c| self.marks[c] != Mark::Blank && !self.is_hinted(c))
    }

    /// The blanks that `Fill` would fill, none if the clue is not met.
    fn fillable(&self, line: usize) -> Vec<usize> {
        if !self.puzzle.is_done(&self.marks, line) {
            return Vec::new();
        }
        (0..self.puzzle.side)
            .map(|place| self.puzzle.cell(line, place))
            .filter(|&cell| self.marks[cell] == Mark::Blank)
            .collect()
    }

    fn settle(&mut self) {
        self.moves += 1;
        if self.marks == self.puzzle.solution {
            self.status = Status::Won;
        }
    }
}

impl Game for ClochesSifflets {
    type State = State;
    type Action = Action;
    type View = View;
    type Config = Config;

    fn meta() -> GameMeta {
        GameMeta {
            id: "cloches-sifflets",
            name: "Cloches et sifflets",
            min_players: 1,
            max_players: 1,
            hidden_info: false,
            clock: false,
        }
    }

    fn options() -> Vec<GameOption> {
        vec![GameOption {
            key: "size",
            kind: OptionKind::Choice {
                values: &["Small", "Medium", "Large"],
                default: "Medium",
            },
        }]
    }

    fn new(config: &Config, _players: u8, seed: u64) -> State {
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        let puzzle = Puzzle::generate(config.size.side(), &mut rng);
        State::fresh(config.clone(), puzzle)
    }

    fn pending(s: &State) -> Pending {
        if s.status == Status::Playing {
            Pending::one(Seat(0))
        } else {
            Pending::none()
        }
    }

    fn legal_actions(s: &State, seat: Seat) -> Vec<Action> {
        if seat != Seat(0) || s.status != Status::Playing {
            return Vec::new();
        }
        let mut out = Vec::new();
        for (cell, &now) in s.marks.iter().enumerate() {
            if s.is_hinted(cell) {
                continue;
            }
            for mark in [Mark::Blank, Mark::Bell, Mark::Whistle] {
                if mark != now {
                    out.push(Action::Mark {
                        cell: cell as u8,
                        mark,
                    });
                }
            }
        }
        for line in 0..2 * s.puzzle.side {
            if !s.fillable(line).is_empty() {
                out.push(Action::Fill { line: line as u8 });
            }
        }
        if s.next_hint().is_some() {
            out.push(Action::Hint);
        }
        if s.erasable() {
            out.push(Action::Clear);
        }
        out.push(Action::GiveUp);
        out
    }

    fn apply(s: &mut State, seat: Seat, action: &Action) -> Result<(), Illegal> {
        if seat != Seat(0) {
            return Err(Illegal::new("Ce n'est pas ton tour."));
        }
        if s.status != Status::Playing {
            return Err(Illegal::new("La partie est finie."));
        }
        match *action {
            Action::GiveUp => {
                s.status = Status::GaveUp;
                return Ok(());
            }
            Action::Hint => {
                let cell = s
                    .next_hint()
                    .ok_or_else(|| Illegal::new("Aucun indice à donner."))?;
                s.marks[cell] = s.puzzle.solution[cell];
                s.hinted.push(cell as u8);
            }
            Action::Clear => {
                if !s.erasable() {
                    return Err(Illegal::new("Aucune marque à effacer."));
                }
                for cell in 0..s.marks.len() {
                    if !s.is_hinted(cell) {
                        s.marks[cell] = Mark::Blank;
                    }
                }
            }
            Action::Fill { line } => {
                let line = usize::from(line);
                if line >= 2 * s.puzzle.side {
                    return Err(Illegal::new("Ligne hors de la grille."));
                }
                let cells = s.fillable(line);
                if cells.is_empty() {
                    return Err(Illegal::new("Il n'y a rien à compléter sur cette ligne."));
                }
                let (_, other) = s.puzzle.symbols(line);
                for cell in cells {
                    s.marks[cell] = other;
                }
            }
            Action::Mark { cell, mark } => {
                let cell = usize::from(cell);
                let now = *s
                    .marks
                    .get(cell)
                    .ok_or_else(|| Illegal::new("Case hors de la grille."))?;
                if s.is_hinted(cell) {
                    return Err(Illegal::new("Cette case vient d'un indice."));
                }
                if now == mark {
                    return Err(Illegal::new("Cette case porte déjà cette marque."));
                }
                s.marks[cell] = mark;
            }
        }
        s.settle();
        Ok(())
    }

    fn view(s: &State, _viewer: Viewer) -> View {
        View::of(s)
    }

    fn outcome(s: &State) -> Option<Outcome> {
        (s.status != Status::Playing).then(|| Outcome::Ranked(vec![0]))
    }
}

/// The solution follows from what is shown: nothing to deal again.
impl Determinize for ClochesSifflets {
    fn determinize<R: Rng + ?Sized>(s: &State, _observer: Seat, _rng: &mut R) -> State {
        s.clone()
    }
}
