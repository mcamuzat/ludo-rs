//! Chum (Erik Charbonneau): a polyhedral dice fishing game. Each player has
//! a pond of six fish dice; roll the worm (d6) to catch them, chum a caught
//! fish for more bait, keep the fish or release it. Rules and their
//! sources: RULES.md.

mod heuristics;
pub mod testing;
mod view;

pub use view::{FishView, View};

use ludo_core::{Determinize, Game, GameMeta, Illegal, Outcome, Pending, Seat, Viewer};
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

pub struct Chum;

/// [R] The fish dice of a set: d4, d8, two d10 (read 1 to 10), d12, d20.
pub const POND: [u8; 6] = [4, 8, 10, 10, 12, 20];
/// [R] The worm die.
pub const WORM: u8 = 6;
/// Site limit: the game stops after this many turns per player (❓ the
/// rules have none, and releasing could go on forever).
pub const MAX_ROUNDS: u32 = 40;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {}

/// A fish die: its number of sides and the size it shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Fish {
    pub sides: u8,
    pub size: u8,
}

impl Fish {
    /// [R] The bait power needed: half the size, rounded up.
    pub fn need(self) -> u8 {
        self.size.div_ceil(2)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Action {
    /// [R] Try to catch the fish at `fish` in one's pond, chumming the
    /// fish at `chum` in one's bucket first if given.
    Cast { fish: u8, chum: Option<u8> },
    /// [R] Put the caught fish in the bucket.
    Keep,
    /// [R] Re-roll the caught fish and put it back in the pond.
    Release,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Event {
    /// The worm roll: `bait` = `worm` + the chummed size.
    Caught {
        seat: u8,
        fish: Fish,
        worm: u8,
        chum: Option<Fish>,
    },
    Escaped {
        seat: u8,
        fish: Fish,
        worm: u8,
        chum: Option<Fish>,
    },
    Kept {
        seat: u8,
        fish: Fish,
    },
    Released {
        seat: u8,
        fish: Fish,
    },
    /// An empty pond in the final round: nothing to fish.
    Skipped {
        seat: u8,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct State {
    pub players: u8,
    pub turn: u8,
    pub ponds: Vec<Vec<Fish>>,
    pub buckets: Vec<Vec<Fish>>,
    /// A fish just caught, waiting to be kept or released.
    pub caught: Option<Fish>,
    /// Seats in the order their pond emptied.
    pub emptied: Vec<u8>,
    /// Turns left once the final round has started (`None` before).
    pub final_turns: Option<u8>,
    /// Turns played.
    pub turns: u32,
    pub over: bool,
    pub last: Option<Event>,
    /// Seed of the rolls: never in a view.
    pub seed: u64,
    pub rolls: u32,
}

impl State {
    fn die(&mut self, sides: u8) -> u8 {
        let mut rng = ChaCha8Rng::seed_from_u64(
            self.seed ^ u64::from(self.rolls).wrapping_mul(0x9E37_79B9_7F4A_7C15),
        );
        self.rolls += 1;
        (rng.gen::<u32>() % u32::from(sides) + 1) as u8
    }

    pub fn score(&self, seat: usize) -> u32 {
        self.buckets[seat].iter().map(|f| u32::from(f.size)).sum()
    }

    /// Ends the turn of the seat to play and moves on.
    fn end_turn(&mut self) {
        let seat = self.turn;
        self.turns += 1;
        if self.ponds[usize::from(seat)].is_empty() && !self.emptied.contains(&seat) {
            self.emptied.push(seat);
        }
        match self.final_turns {
            Some(n) => self.final_turns = Some(n.saturating_sub(1)),
            // [R] The first empty pond: every other player has one last turn.
            None if !self.emptied.is_empty() => self.final_turns = Some(self.players - 1),
            None => {}
        }
        if self.final_turns == Some(0) || self.turns >= MAX_ROUNDS * u32::from(self.players) {
            self.over = true;
            return;
        }
        self.turn = (seat + 1) % self.players;
        // An empty pond in the final round: the turn is lost.
        while self.ponds[usize::from(self.turn)].is_empty() && !self.over {
            self.last = Some(Event::Skipped { seat: self.turn });
            let n = self.final_turns.unwrap_or(1).saturating_sub(1);
            self.final_turns = Some(n);
            if n == 0 {
                self.over = true;
            } else {
                self.turn = (self.turn + 1) % self.players;
            }
        }
    }
}

impl Game for Chum {
    type State = State;
    type Action = Action;
    type View = View;
    type Config = Config;

    fn meta() -> GameMeta {
        GameMeta {
            id: "chum",
            name: "Chum",
            min_players: 2,
            max_players: 6,
            hidden_info: true,
            clock: true,
        }
    }

    /// Only the rolls to come are hidden, from everyone alike.
    fn shared_screen() -> bool {
        true
    }

    fn new(_config: &Config, players: u8, seed: u64) -> State {
        let mut s = State {
            players,
            turn: 0,
            ponds: Vec::new(),
            buckets: vec![Vec::new(); usize::from(players)],
            caught: None,
            emptied: Vec::new(),
            final_turns: None,
            turns: 0,
            over: false,
            last: None,
            seed,
            rolls: 0,
        };
        for _ in 0..players {
            let pond = POND
                .iter()
                .map(|&sides| Fish {
                    sides,
                    size: s.die(sides),
                })
                .collect();
            s.ponds.push(pond);
        }
        s
    }

    fn pending(s: &State) -> Pending {
        if s.over {
            Pending::none()
        } else {
            Pending::one(Seat(s.turn))
        }
    }

    fn legal_actions(s: &State, seat: Seat) -> Vec<Action> {
        if s.over || seat.0 != s.turn {
            return Vec::new();
        }
        if s.caught.is_some() {
            return vec![Action::Keep, Action::Release];
        }
        let i = seat.index();
        let mut out = Vec::new();
        for fish in 0..s.ponds[i].len() as u8 {
            out.push(Action::Cast { fish, chum: None });
            for chum in 0..s.buckets[i].len() as u8 {
                out.push(Action::Cast {
                    fish,
                    chum: Some(chum),
                });
            }
        }
        out
    }

    fn apply(s: &mut State, seat: Seat, action: &Action) -> Result<(), Illegal> {
        if s.over {
            return Err(Illegal::new("La partie est terminée."));
        }
        if seat.0 != s.turn {
            return Err(Illegal::new("Ce n'est pas ton tour."));
        }
        let i = seat.index();
        match (*action, s.caught) {
            (Action::Cast { fish, chum }, None) => {
                let f = usize::from(fish);
                if f >= s.ponds[i].len() {
                    return Err(Illegal::new("Ce poisson n'est pas dans ton étang."));
                }
                if chum.is_some_and(|c| usize::from(c) >= s.buckets[i].len()) {
                    return Err(Illegal::new("Ce poisson n'est pas dans ton seau."));
                }
                // [R] Chum goes before the roll and is out of play.
                let chummed = chum.map(|c| s.buckets[i].remove(usize::from(c)));
                let target = s.ponds[i].remove(f);
                let worm = s.die(WORM);
                let bait = worm + chummed.map_or(0, |c| c.size);
                if bait >= target.need() {
                    s.caught = Some(target);
                    s.last = Some(Event::Caught {
                        seat: seat.0,
                        fish: target,
                        worm,
                        chum: chummed,
                    });
                } else {
                    // [R] The fish gets away, out of play.
                    s.last = Some(Event::Escaped {
                        seat: seat.0,
                        fish: target,
                        worm,
                        chum: chummed,
                    });
                    s.end_turn();
                }
            }
            (Action::Keep, Some(fish)) => {
                s.buckets[i].push(fish);
                s.caught = None;
                s.last = Some(Event::Kept { seat: seat.0, fish });
                s.end_turn();
            }
            (Action::Release, Some(fish)) => {
                let again = Fish {
                    sides: fish.sides,
                    size: s.die(fish.sides),
                };
                let pond = &mut s.ponds[i];
                let at = pond
                    .iter()
                    .position(|f| f.sides > again.sides)
                    .unwrap_or(pond.len());
                pond.insert(at, again);
                s.caught = None;
                s.last = Some(Event::Released {
                    seat: seat.0,
                    fish: again,
                });
                s.end_turn();
            }
            (Action::Cast { .. }, Some(_)) => {
                return Err(Illegal::new("Garde ce poisson ou relâche-le."));
            }
            (Action::Keep | Action::Release, None) => {
                return Err(Illegal::new("Choisis d'abord un poisson à pêcher."));
            }
        }
        Ok(())
    }

    fn view(s: &State, viewer: Viewer) -> View {
        View::of(s, viewer)
    }

    /// [R] The biggest bucket wins; at equal totals, whoever emptied their
    /// pond first; ❓ otherwise a tie.
    fn outcome(s: &State) -> Option<Outcome> {
        s.over.then(|| {
            let key = |seat: usize| {
                let first = s
                    .emptied
                    .iter()
                    .position(|&x| usize::from(x) == seat)
                    .unwrap_or(usize::MAX);
                (s.score(seat), std::cmp::Reverse(first))
            };
            let n = usize::from(s.players);
            Outcome::Ranked(
                (0..n)
                    .map(|i| (0..n).filter(|&j| key(j) > key(i)).count() as u8)
                    .collect(),
            )
        })
    }

    /// The surest catch without chum, and keep it.
    fn timeout_action(s: &State, seat: Seat) -> Option<Action> {
        if s.over || seat.0 != s.turn {
            return None;
        }
        Some(match s.caught {
            Some(_) => Action::Keep,
            None => {
                let pond = &s.ponds[seat.index()];
                let fish = (0..pond.len())
                    .min_by_key(|&k| pond[k].need())
                    .expect("a pond to fish in") as u8;
                Action::Cast { fish, chum: None }
            }
        })
    }
}

impl Determinize for Chum {
    /// Only the rolls to come are hidden: their seed is redrawn.
    fn determinize<R: Rng + ?Sized>(s: &State, _observer: Seat, rng: &mut R) -> State {
        let mut s = s.clone();
        s.seed = rng.gen();
        s
    }
}
