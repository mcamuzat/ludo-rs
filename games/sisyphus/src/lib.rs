//! Sisyphus (Erik Charbonneau): a polyhedral dice endurance game. Each
//! player pushes a boulder (a d20 showing its weight) by rolling a pair of
//! dice at least as high as the weight; on a miss, work harder (+3 weight)
//! or work smarter (drop the pair). Out of pairs, you are exhausted; the
//! last one standing wins. Rules and their sources: RULES.md.

mod heuristics;
pub mod testing;
mod view;

pub use view::View;

use ludo_core::{Determinize, Game, GameMeta, Illegal, Outcome, Pending, Seat, Viewer};
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

/// The multiplayer game: last one standing.
pub struct Sisyphus;
/// [R] The single-player game: score the heaviest boulder pushed.
pub struct SisyphusSolo;

/// [R] The dice of a set besides the boulder: d4, d6, d8, two d10 (both read
/// 1 to 10), d12.
pub const DICE: [u8; 6] = [4, 6, 8, 10, 10, 12];
/// [R] The boulder's starting weight.
pub const START: u8 = 5;
/// [R] The boulder is a d20: its weight never goes past 20.
pub const MAX_WEIGHT: u8 = 20;
/// [R] Weight added by working harder.
pub const HARDER: u8 = 3;
/// Site limit: the game stops after this many turns per player (❓ the
/// rules have none; it is almost never reached).
pub const MAX_TURNS: u32 = 120;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Action {
    /// [R] Take these two dice (sides, smaller first) as one's pair, and
    /// roll them.
    Pick(u8, u8),
    /// [R] Roll one's pair against the boulder.
    Roll,
    /// [R] After a miss: keep the pair, the boulder gains 3.
    Harder,
    /// [R] After a miss: drop the pair, the boulder keeps its weight.
    Smarter,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Event {
    Picked {
        seat: u8,
        pair: (u8, u8),
    },
    /// A roll of `pair` showing `faces` against `weight`.
    Rolled {
        seat: u8,
        pair: (u8, u8),
        faces: (u8, u8),
        weight: u8,
        success: bool,
    },
    Harder {
        seat: u8,
        weight: u8,
    },
    Smarter {
        seat: u8,
        pair: (u8, u8),
    },
    Exhausted {
        seat: u8,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct State {
    pub players: u8,
    /// The single-player game.
    pub solo: bool,
    pub turn: u8,
    pub weights: Vec<u8>,
    /// Dice still in play, by seat (the pair included), sorted.
    pub dice: Vec<Vec<u8>>,
    /// The pair each seat is stuck with.
    pub pairs: Vec<Option<(u8, u8)>>,
    /// The seat to play missed: harder or smarter.
    pub missed: bool,
    /// Seats in the order they were exhausted.
    pub exhausted: Vec<u8>,
    /// [R] Solo score: the heaviest boulder pushed below 20; once a 20
    /// boulder is pushed, 20 for each push of it.
    pub scores: Vec<u32>,
    pub turns: u32,
    pub over: bool,
    /// What the last action did.
    pub last: Vec<Event>,
    /// Seed of the rolls: never in a view.
    pub seed: u64,
    pub rolls: u32,
}

/// [R] The pairs one can take from `dice` (sides, smaller first), distinct.
pub fn pairs_in(dice: &[u8]) -> Vec<(u8, u8)> {
    let mut out = Vec::new();
    for i in 0..dice.len() {
        for j in i + 1..dice.len() {
            let p = (dice[i].min(dice[j]), dice[i].max(dice[j]));
            if !out.contains(&p) {
                out.push(p);
            }
        }
    }
    out
}

/// Chance that `pair` rolls at least `weight`.
pub fn chance(pair: (u8, u8), weight: u8) -> f64 {
    let (a, b) = pair;
    let mut hits = 0u32;
    for x in 1..=a {
        for y in 1..=b {
            if x + y >= weight {
                hits += 1;
            }
        }
    }
    f64::from(hits) / f64::from(u32::from(a) * u32::from(b))
}

impl State {
    fn start(players: u8, solo: bool, seed: u64) -> Self {
        let n = usize::from(players);
        State {
            players,
            solo,
            turn: 0,
            weights: vec![START; n],
            dice: vec![DICE.to_vec(); n],
            pairs: vec![None; n],
            missed: false,
            exhausted: Vec::new(),
            scores: vec![0; n],
            turns: 0,
            over: false,
            last: Vec::new(),
            seed,
            rolls: 0,
        }
    }

    fn die(&mut self, sides: u8) -> u8 {
        let mut rng = ChaCha8Rng::seed_from_u64(
            self.seed ^ u64::from(self.rolls).wrapping_mul(0x9E37_79B9_7F4A_7C15),
        );
        self.rolls += 1;
        (rng.gen::<u32>() % u32::from(sides) + 1) as u8
    }

    pub fn standing(&self, seat: u8) -> bool {
        !self.exhausted.contains(&seat)
    }

    /// [R] Working harder adds weight: ❓ not possible once the boulder
    /// weighs 20, so a miss at 20 drops the pair.
    pub fn may_work_harder(&self) -> bool {
        self.weights[usize::from(self.turn)] < MAX_WEIGHT
    }

    /// Ends the turn and passes to the next seat still standing.
    fn end_turn(&mut self) {
        self.missed = false;
        self.turns += 1;
        let standing = (0..self.players).filter(|&s| self.standing(s)).count();
        let limit = self.turns >= MAX_TURNS * u32::from(self.players);
        if standing == 0 || (!self.solo && standing <= 1) || limit {
            self.over = true;
            return;
        }
        let mut next = (self.turn + 1) % self.players;
        while !self.standing(next) {
            next = (next + 1) % self.players;
        }
        self.turn = next;
    }

    fn act(&mut self, seat: Seat, action: Action) -> Result<(), Illegal> {
        if self.over {
            return Err(Illegal::new("La partie est terminée."));
        }
        if seat.0 != self.turn {
            return Err(Illegal::new("Ce n'est pas ton tour."));
        }
        let i = seat.index();
        match (action, self.pairs[i], self.missed) {
            (Action::Pick(a, b), None, false) => {
                if !pairs_in(&self.dice[i]).contains(&(a, b)) {
                    return Err(Illegal::new("Tu n'as plus ces deux dés."));
                }
                self.pairs[i] = Some((a, b));
                self.last = vec![Event::Picked {
                    seat: seat.0,
                    pair: (a, b),
                }];
                self.roll(seat.0);
            }
            (Action::Roll, Some(_), false) => {
                self.last.clear();
                self.roll(seat.0);
            }
            (Action::Harder, Some(_), true) => {
                if !self.may_work_harder() {
                    return Err(Illegal::new(
                        "Le rocher pèse déjà 20 : il faut travailler plus malin.",
                    ));
                }
                let w = &mut self.weights[i];
                *w = (*w + HARDER).min(MAX_WEIGHT);
                let weight = *w;
                self.last.push(Event::Harder {
                    seat: seat.0,
                    weight,
                });
                self.end_turn();
            }
            (Action::Smarter, Some(pair), true) => {
                for d in [pair.0, pair.1] {
                    let k = self.dice[i].iter().position(|&x| x == d).expect("pair");
                    self.dice[i].remove(k);
                }
                self.pairs[i] = None;
                self.last.push(Event::Smarter { seat: seat.0, pair });
                if self.dice[i].len() < 2 {
                    self.exhausted.push(seat.0);
                    self.last.push(Event::Exhausted { seat: seat.0 });
                }
                self.end_turn();
            }
            (_, None, _) => return Err(Illegal::new("Choisis d'abord deux dés.")),
            (_, Some(_), false) => return Err(Illegal::new("Lance tes dés.")),
            (_, Some(_), true) => {
                return Err(Illegal::new("Travaille plus dur ou plus malin."));
            }
        }
        Ok(())
    }

    /// [R] Rolls the pair: at least the weight, a step (+1); else the seat
    /// must choose how to work.
    fn roll(&mut self, seat: u8) {
        let i = usize::from(seat);
        let pair = self.pairs[i].expect("a pair");
        let faces = (self.die(pair.0), self.die(pair.1));
        let weight = self.weights[i];
        let success = faces.0 + faces.1 >= weight;
        self.last.push(Event::Rolled {
            seat,
            pair,
            faces,
            weight,
            success,
        });
        if success {
            self.scores[i] = if weight >= MAX_WEIGHT {
                // [R] Every push of a 20 boulder adds 20.
                let base = if self.scores[i] >= u32::from(MAX_WEIGHT) {
                    self.scores[i]
                } else {
                    0
                };
                base + u32::from(MAX_WEIGHT)
            } else {
                self.scores[i].max(u32::from(weight))
            };
            self.weights[i] = (weight + 1).min(MAX_WEIGHT);
            self.end_turn();
        } else {
            self.missed = true;
        }
    }

    fn pending(&self) -> Pending {
        if self.over {
            Pending::none()
        } else {
            Pending::one(Seat(self.turn))
        }
    }

    pub fn legal(&self, seat: Seat) -> Vec<Action> {
        if self.over || seat.0 != self.turn {
            return Vec::new();
        }
        let i = seat.index();
        match (self.pairs[i], self.missed) {
            (None, _) => pairs_in(&self.dice[i])
                .into_iter()
                .map(|(a, b)| Action::Pick(a, b))
                .collect(),
            (Some(_), false) => vec![Action::Roll],
            (Some(_), true) if self.may_work_harder() => vec![Action::Harder, Action::Smarter],
            (Some(_), true) => vec![Action::Smarter],
        }
    }

    /// Default plays: the strongest pair; work harder when one can.
    fn timeout(&self, seat: Seat) -> Option<Action> {
        if self.over || seat.0 != self.turn {
            return None;
        }
        Some(match (self.pairs[seat.index()], self.missed) {
            (None, _) => {
                let (a, b) = pairs_in(&self.dice[seat.index()])
                    .into_iter()
                    .max_by_key(|&(a, b)| u16::from(a) + u16::from(b))
                    .expect("pairs left");
                Action::Pick(a, b)
            }
            (Some(_), false) => Action::Roll,
            (Some(_), true) if self.may_work_harder() => Action::Harder,
            (Some(_), true) => Action::Smarter,
        })
    }

    /// Multiplayer: the last one standing wins, the others rank by how long
    /// they lasted (❓ seats still standing at the site limit tie first).
    /// Solo: one seat.
    fn outcome(&self) -> Option<Outcome> {
        if !self.over {
            return None;
        }
        if self.solo {
            return Some(Outcome::Ranked(vec![0]));
        }
        let n = usize::from(self.players);
        let standing = n - self.exhausted.len();
        Some(Outcome::Ranked(
            (0..self.players)
                .map(
                    |seat| match self.exhausted.iter().position(|&x| x == seat) {
                        None => 0,
                        // Exhausted later = ahead of those exhausted before.
                        Some(k) => (standing + self.exhausted.len() - 1 - k) as u8,
                    },
                )
                .collect(),
        ))
    }
}

impl Game for Sisyphus {
    type State = State;
    type Action = Action;
    type View = View;
    type Config = Config;

    fn meta() -> GameMeta {
        GameMeta {
            id: "sisyphus",
            name: "Sisyphus",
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
        State::start(players, false, seed)
    }

    fn pending(s: &State) -> Pending {
        s.pending()
    }

    fn legal_actions(s: &State, seat: Seat) -> Vec<Action> {
        s.legal(seat)
    }

    fn apply(s: &mut State, seat: Seat, action: &Action) -> Result<(), Illegal> {
        s.act(seat, *action)
    }

    fn view(s: &State, viewer: Viewer) -> View {
        View::of(s, viewer)
    }

    fn outcome(s: &State) -> Option<Outcome> {
        s.outcome()
    }

    fn timeout_action(s: &State, seat: Seat) -> Option<Action> {
        s.timeout(seat)
    }
}

impl Game for SisyphusSolo {
    type State = State;
    type Action = Action;
    type View = View;
    type Config = Config;

    fn meta() -> GameMeta {
        GameMeta {
            id: "sisyphus-solo",
            name: "Sisyphus (solo)",
            min_players: 1,
            max_players: 1,
            hidden_info: true,
            clock: false,
        }
    }

    fn shared_screen() -> bool {
        true
    }

    fn new(_config: &Config, _players: u8, seed: u64) -> State {
        State::start(1, true, seed)
    }

    fn pending(s: &State) -> Pending {
        s.pending()
    }

    fn legal_actions(s: &State, seat: Seat) -> Vec<Action> {
        s.legal(seat)
    }

    fn apply(s: &mut State, seat: Seat, action: &Action) -> Result<(), Illegal> {
        s.act(seat, *action)
    }

    fn view(s: &State, viewer: Viewer) -> View {
        View::of(s, viewer)
    }

    fn outcome(s: &State) -> Option<Outcome> {
        s.outcome()
    }
}

/// Only the rolls to come are hidden: their seed is redrawn.
fn redraw<R: Rng + ?Sized>(s: &State, rng: &mut R) -> State {
    let mut s = s.clone();
    s.seed = rng.gen();
    s
}

impl Determinize for Sisyphus {
    fn determinize<R: Rng + ?Sized>(s: &State, _observer: Seat, rng: &mut R) -> State {
        redraw(s, rng)
    }
}

impl Determinize for SisyphusSolo {
    fn determinize<R: Rng + ?Sized>(s: &State, _observer: Seat, rng: &mut R) -> State {
        redraw(s, rng)
    }
}
