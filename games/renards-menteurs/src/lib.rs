//! Renards menteurs, a solo deduction puzzle. Rules and their sources:
//! RULES.md.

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

pub struct RenardsMenteurs;

/// [U] The side of the grid; [C] is a 6×6.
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
            Size::Small => 5,
            Size::Medium => 6,
            Size::Large => 7,
        }
    }
}

/// [C] Three levels; what they mean is [U].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Level {
    /// Enough burrows shown to never have to suppose anything.
    Easy,
    /// One burrow shown, and at most one supposition per row.
    #[default]
    Medium,
    /// Nothing shown, and more suppositions.
    Hard,
}

impl Level {
    /// Is a grid that takes this many suppositions of this level?
    fn accepts(self, side: usize, suppositions: u32) -> bool {
        match self {
            Level::Easy => suppositions == 0,
            Level::Medium => (1..=side as u32).contains(&suppositions),
            Level::Hard => suppositions > side as u32,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Config {
    pub level: Level,
    pub size: Size,
}

/// What the player wrote on a burrow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Mark {
    Blank,
    Owl,
    Fox,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Action {
    /// Writes a mark on a burrow (`Blank` erases it). `cell` counts row by
    /// row from the top left.
    Mark { cell: u8, mark: Mark },
    /// Writes the right mark on one burrow, for good: a wrong mark if there
    /// is one, the next burrow that can be proven otherwise.
    Hint,
    /// Erases every mark the player may erase.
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
    /// The burrows whose mark stays: given at the start, or by a hint.
    pub fixed: u64,
    pub hints: u32,
    pub status: Status,
    pub moves: u32,
}

impl State {
    /// A game on this puzzle, nothing marked yet.
    pub fn fresh(config: Config, puzzle: Puzzle) -> State {
        let mut s = State {
            config,
            marks: vec![Mark::Blank; puzzle.clues.len()],
            fixed: 0,
            hints: 0,
            status: Status::Playing,
            moves: 0,
            puzzle,
        };
        for cell in 0..s.marks.len() {
            if s.puzzle.given >> cell & 1 == 1 {
                s.fix(cell);
            }
        }
        s
    }

    fn answer(&self, cell: usize) -> Mark {
        if self.puzzle.solution >> cell & 1 == 1 {
            Mark::Fox
        } else {
            Mark::Owl
        }
    }

    /// Writes the right mark on a burrow, for good.
    fn fix(&mut self, cell: usize) {
        self.marks[cell] = self.answer(cell);
        self.fixed |= 1 << cell;
    }

    /// The burrow a hint settles. There is one while a fox is missing or an
    /// owl is marked as a fox.
    fn hinted(&self) -> Option<usize> {
        let wrong = (0..self.marks.len())
            .find(|&c| self.marks[c] != Mark::Blank && self.marks[c] != self.answer(c));
        wrong.or_else(|| {
            let known = self.marked(Mark::Fox) | self.marked(Mark::Owl);
            self.puzzle.next_step(known)
        })
    }

    fn erasable(&self) -> bool {
        (self.marked(Mark::Fox) | self.marked(Mark::Owl)) & !self.fixed != 0
    }

    /// [U] Every fox found and nothing else: the owls need no mark.
    fn settle(&mut self) {
        self.moves += 1;
        if self.marked(Mark::Fox) == self.puzzle.solution {
            self.status = Status::Won;
        }
    }

    pub(crate) fn marked(&self, mark: Mark) -> u64 {
        self.marks
            .iter()
            .enumerate()
            .filter(|(_, m)| **m == mark)
            .fold(0, |mask, (i, _)| mask | 1 << i)
    }
}

impl Game for RenardsMenteurs {
    type State = State;
    type Action = Action;
    type View = View;
    type Config = Config;

    fn meta() -> GameMeta {
        GameMeta {
            id: "renards-menteurs",
            name: "Renards menteurs",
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
                    values: &["Easy", "Medium", "Hard"],
                    default: "Medium",
                },
            },
            GameOption {
                key: "size",
                kind: OptionKind::Choice {
                    values: &["Small", "Medium", "Large"],
                    default: "Medium",
                },
            },
        ]
    }

    fn new(config: &Config, _players: u8, seed: u64) -> State {
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        let puzzle = Puzzle::generate(config.size.side(), config.level, &mut rng);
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
            if s.fixed >> cell & 1 == 1 {
                continue;
            }
            for mark in [Mark::Blank, Mark::Owl, Mark::Fox] {
                if mark != now {
                    out.push(Action::Mark {
                        cell: cell as u8,
                        mark,
                    });
                }
            }
        }
        if s.hinted().is_some() {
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
            Action::GiveUp => s.status = Status::GaveUp,
            Action::Hint => {
                let cell = s
                    .hinted()
                    .ok_or_else(|| Illegal::new("Aucun indice à donner."))?;
                s.fix(cell);
                s.hints += 1;
                s.settle();
            }
            Action::Clear => {
                if !s.erasable() {
                    return Err(Illegal::new("Aucune marque à effacer."));
                }
                for (cell, mark) in s.marks.iter_mut().enumerate() {
                    if s.fixed >> cell & 1 == 0 {
                        *mark = Mark::Blank;
                    }
                }
                s.settle();
            }
            Action::Mark { cell, mark } => {
                let cell = usize::from(cell);
                let now = s
                    .marks
                    .get_mut(cell)
                    .ok_or_else(|| Illegal::new("Case hors de la grille."))?;
                if s.fixed >> cell & 1 == 1 {
                    return Err(Illegal::new("L'animal de ce terrier est déjà révélé."));
                }
                if *now == mark {
                    return Err(Illegal::new("Ce terrier porte déjà cette marque."));
                }
                *now = mark;
                s.settle();
            }
        }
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
impl Determinize for RenardsMenteurs {
    fn determinize<R: Rng + ?Sized>(s: &State, _observer: Seat, _rng: &mut R) -> State {
        s.clone()
    }
}
