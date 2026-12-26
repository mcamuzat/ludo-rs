//! Tatamidoku, a solo number puzzle on tatami mats. Rules and their
//! sources: RULES.md.

mod heuristics;
pub mod puzzle;
mod view;

pub use puzzle::Puzzle;
pub use view::View;

use ludo_core::{
    Determinize, Game, GameMeta, GameOption, Illegal, OptionKind, Outcome, Pending, Seat, Viewer,
};
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

pub struct Tatamidoku;

/// [D] The six grids: the side, then the length of a mat.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Size {
    #[default]
    Side6,
    Side8,
    Side9,
    Side10,
    Side12,
    Side15,
}

impl Size {
    /// The length of a mat, and how many times a line repeats each number.
    pub fn shape(self) -> (usize, usize) {
        match self {
            Size::Side6 => (3, 2),
            Size::Side8 => (4, 2),
            Size::Side9 => (3, 3),
            Size::Side10 => (5, 2),
            Size::Side12 => (4, 3),
            Size::Side15 => (5, 3),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Level {
    /// The plain deductions are enough.
    Easy,
    /// Never a supposition to make.
    #[default]
    Normal,
    /// Suppositions needed; no hint.
    Hard,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Config {
    pub level: Level,
    pub size: Size,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Action {
    /// Writes a number in a cell (0 erases it). `cell` counts row by row
    /// from the top left.
    Write { cell: u8, value: u8 },
    /// Writes the right number in one cell, for good: a wrong one if there
    /// is any, the easiest to find otherwise.
    Hint,
    /// Erases every number the player may erase.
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
    /// What the grid holds, clues included (0: empty).
    pub values: Vec<u8>,
    /// The cells filled by a hint, in order.
    pub hinted: Vec<u8>,
    pub status: Status,
    pub moves: u32,
}

impl State {
    pub fn fresh(config: Config, puzzle: Puzzle) -> State {
        State {
            config,
            values: puzzle.clues.clone(),
            puzzle,
            hinted: Vec::new(),
            status: Status::Playing,
            moves: 0,
        }
    }

    /// Given at the start, or by a hint.
    pub(crate) fn fixed(&self, cell: usize) -> bool {
        self.puzzle.clues[cell] != 0 || self.hinted.contains(&(cell as u8))
    }

    fn erasable(&self) -> bool {
        (0..self.values.len()).any(|c| self.values[c] != 0 && !self.fixed(c))
    }

    fn hint(&self) -> Option<usize> {
        let answer = &self.puzzle.solution;
        (0..answer.len())
            .find(|&c| self.values[c] != 0 && self.values[c] != answer[c])
            .or_else(|| self.puzzle.next_step(&self.values))
    }

    fn settle(&mut self) {
        self.moves += 1;
        // The solution is the only full grid that follows the rules.
        if self.values == self.puzzle.solution {
            self.status = Status::Won;
        }
    }
}

impl Game for Tatamidoku {
    type State = State;
    type Action = Action;
    type View = View;
    type Config = Config;

    fn meta() -> GameMeta {
        GameMeta {
            id: "tatamidoku",
            name: "Tatamidoku",
            min_players: 1,
            max_players: 1,
            hidden_info: false,
            clock: false,
        }
    }

    fn options() -> Vec<GameOption> {
        vec![
            GameOption {
                key: "level",
                kind: OptionKind::Choice {
                    values: &["Easy", "Normal", "Hard"],
                    default: "Normal",
                },
            },
            GameOption {
                key: "size",
                kind: OptionKind::Choice {
                    values: &["Side6", "Side8", "Side9", "Side10", "Side12", "Side15"],
                    default: "Side6",
                },
            },
        ]
    }

    fn new(config: &Config, _players: u8, seed: u64) -> State {
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        let (mat_size, repeats) = config.size.shape();
        let puzzle = Puzzle::generate(mat_size, repeats, config.level, &mut rng);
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
        for (cell, &now) in s.values.iter().enumerate() {
            if s.fixed(cell) {
                continue;
            }
            for value in (0..=s.puzzle.mat_size).filter(|&v| v != now) {
                out.push(Action::Write {
                    cell: cell as u8,
                    value,
                });
            }
        }
        // While the grid is not solved, a cell is empty or wrong.
        if s.config.level != Level::Hard {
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
                if s.config.level == Level::Hard {
                    return Err(Illegal::new("Pas d'indice au niveau difficile."));
                }
                let cell = s
                    .hint()
                    .ok_or_else(|| Illegal::new("Aucun indice à donner."))?;
                s.values[cell] = s.puzzle.solution[cell];
                s.hinted.push(cell as u8);
            }
            Action::Clear => {
                if !s.erasable() {
                    return Err(Illegal::new("Aucun chiffre à effacer."));
                }
                for cell in 0..s.values.len() {
                    if !s.fixed(cell) {
                        s.values[cell] = 0;
                    }
                }
            }
            Action::Write { cell, value } => {
                let cell = usize::from(cell);
                if cell >= s.values.len() {
                    return Err(Illegal::new("Case hors de la grille."));
                }
                if value > s.puzzle.mat_size {
                    return Err(Illegal::new("Ce chiffre n'existe pas dans cette grille."));
                }
                if s.fixed(cell) {
                    return Err(Illegal::new("Ce chiffre est donné."));
                }
                if s.values[cell] == value {
                    return Err(Illegal::new("Cela ne change rien."));
                }
                s.values[cell] = value;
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
impl Determinize for Tatamidoku {
    fn determinize<R: Rng + ?Sized>(s: &State, _observer: Seat, _rng: &mut R) -> State {
        s.clone()
    }
}
