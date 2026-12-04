//! Ducks in a Bucket (James Ernest, Joe Kisenwether, John Kovalic): roll
//! five white dice and a Boss, promote the dice the Boss allows into your
//! bucket, and make the best hand. Rules and their sources: RULES.md.

mod hand;
mod heuristics;
pub mod testing;
mod view;

pub use hand::{best_hand, Category, Hand};
pub use view::{InningView, RoundView, View};

use ludo_core::{
    Determinize, Game, GameMeta, GameOption, Illegal, OptionKind, Outcome, Pending, Seat, Viewer,
};
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

pub struct DucksInABucket;

/// [R] White dice at the start of an inning.
pub const WHITE: usize = 5;
/// [R] Most times around the table offered (the rules suggest once or twice).
pub const MAX_LAPS: u32 = 3;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// [R] Times each player holds the button.
    pub laps: u32,
}

impl Default for Config {
    fn default() -> Self {
        Self { laps: 1 }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Action {
    /// [R] Move these white dice (sorted values) into the bucket: all equal
    /// to the Boss, or one set adding up to it.
    Promote(Vec<u8>),
    /// [R] Promote nothing: throw away a white die of this value, then
    /// re-roll the others and the Boss.
    Decline(u8),
    /// [R] After a promotion: keep the bucket as the final hand.
    Stop,
    /// [R] After a promotion: re-roll the free white dice and the Boss.
    Reroll,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Step {
    /// The dice are rolled: promote, or decline.
    Rolled,
    /// Something was promoted: stop or re-roll.
    Promoted,
}

/// A finished inning.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Inning {
    pub bucket: Vec<u8>,
    /// [R] The white dice ran out: no hand, no points (a goose egg).
    pub lost: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Round {
    /// The seat that held the button.
    pub first: u8,
    pub innings: Vec<Inning>,
    pub points: Vec<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Event {
    Promoted { seat: u8, dice: Vec<u8> },
    Declined { seat: u8, discard: u8 },
    Stopped { seat: u8 },
    Lost { seat: u8 },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct State {
    pub players: u8,
    pub laps: u32,
    /// Rounds played so far: the button is at seat `round % players`.
    pub round: u32,
    /// Innings finished in this round.
    pub inning: u8,
    /// Free white dice, sorted.
    pub pool: Vec<u8>,
    pub boss: u8,
    /// Promoted dice, sorted.
    pub bucket: Vec<u8>,
    pub step: Step,
    /// This round's finished innings, by seat.
    pub innings: Vec<Option<Inning>>,
    pub scores: Vec<u32>,
    pub history: Vec<Round>,
    pub last: Option<Event>,
    /// Seed of the rolls: never in a view.
    pub seed: u64,
    /// Dice rolled so far.
    pub rolls: u32,
}

/// Die number `k` of a game seeded with `seed`.
fn roll(seed: u64, k: u32) -> u8 {
    let mut rng =
        ChaCha8Rng::seed_from_u64(seed ^ u64::from(k).wrapping_mul(0x9E37_79B9_7F4A_7C15));
    (rng.gen::<u32>() % 6 + 1) as u8
}

/// [R] The distinct sets of `pool` the Boss lets one promote: any number of
/// dice equal to it, or one set adding up to it.
pub fn promotions(pool: &[u8], boss: u8) -> Vec<Vec<u8>> {
    let mut out: Vec<Vec<u8>> = Vec::new();
    for mask in 1u32..(1 << pool.len()) {
        let set: Vec<u8> = (0..pool.len())
            .filter(|&i| mask & (1 << i) != 0)
            .map(|i| pool[i])
            .collect();
        let sum: u32 = set.iter().map(|&d| u32::from(d)).sum();
        if (set.iter().all(|&d| d == boss) || sum == u32::from(boss)) && !out.contains(&set) {
            out.push(set);
        }
    }
    out.sort();
    out
}

/// Removes the values of `set` from the sorted `pool`; false if missing.
fn take(pool: &mut Vec<u8>, set: &[u8]) -> bool {
    let mut rest = pool.clone();
    for d in set {
        match rest.iter().position(|x| x == d) {
            Some(i) => {
                rest.remove(i);
            }
            None => return false,
        }
    }
    *pool = rest;
    true
}

impl State {
    pub fn over(&self) -> bool {
        self.round >= self.laps * u32::from(self.players)
    }

    /// The seat holding the button this round.
    pub fn first(&self) -> u8 {
        (self.round % u32::from(self.players)) as u8
    }

    /// The seat playing its inning.
    pub fn turn(&self) -> Seat {
        Seat((self.first() + self.inning) % self.players)
    }

    fn die(&mut self) -> u8 {
        let d = roll(self.seed, self.rolls);
        self.rolls += 1;
        d
    }

    /// [R] Re-rolls the free white dice and the Boss.
    fn reroll(&mut self) {
        for i in 0..self.pool.len() {
            self.pool[i] = self.die();
        }
        self.pool.sort_unstable();
        self.boss = self.die();
        self.step = Step::Rolled;
    }

    /// [R] An inning starts with all six dice rolled.
    fn start_inning(&mut self) {
        self.pool = vec![0; WHITE];
        self.bucket.clear();
        self.reroll();
    }

    fn finish_inning(&mut self, lost: bool) {
        let seat = self.turn();
        self.innings[seat.index()] = Some(Inning {
            bucket: if lost {
                Vec::new()
            } else {
                self.bucket.clone()
            },
            lost,
        });
        self.inning += 1;
        if self.inning < self.players {
            self.start_inning();
            return;
        }
        let points = round_points(&self.innings, self.first(), self.players);
        for (score, p) in self.scores.iter_mut().zip(&points) {
            *score += p;
        }
        self.history.push(Round {
            first: self.first(),
            innings: self
                .innings
                .iter()
                .map(|i| i.clone().expect("every inning played"))
                .collect(),
            points,
        });
        self.innings = vec![None; usize::from(self.players)];
        self.round += 1;
        self.inning = 0;
        if self.over() {
            self.pool.clear();
            self.bucket.clear();
        } else {
            self.start_inning();
        }
    }
}

/// [R] Points of a finished round: the best hand gets as many points as
/// there are players, the next one less, and so on; identical hands rank by
/// who played first in the round; a lost bucket scores nothing.
pub fn round_points(innings: &[Option<Inning>], first: u8, players: u8) -> Vec<u32> {
    let n = usize::from(players);
    let mut ranked: Vec<(usize, Hand)> = (0..n)
        .map(|k| (usize::from(first) + k) % n)
        .filter_map(|seat| match &innings[seat] {
            Some(i) if !i.lost => Some((seat, best_hand(&i.bucket))),
            _ => None,
        })
        .collect();
    // Stable: equal hands keep the order of play.
    ranked.sort_by(|a, b| b.1.cmp(&a.1));
    let mut points = vec![0; n];
    for (place, (seat, _)) in ranked.iter().enumerate() {
        points[*seat] = (n - place) as u32;
    }
    points
}

impl Game for DucksInABucket {
    type State = State;
    type Action = Action;
    type View = View;
    type Config = Config;

    fn meta() -> GameMeta {
        GameMeta {
            id: "ducks-in-a-bucket",
            name: "Ducks in a Bucket",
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

    fn options() -> Vec<GameOption> {
        vec![GameOption {
            key: "laps",
            kind: OptionKind::Number {
                min: 1,
                max: MAX_LAPS,
                default: 1,
            },
        }]
    }

    fn check_config(config: &Config, _players: u8) -> Result<(), Illegal> {
        if !(1..=MAX_LAPS).contains(&config.laps) {
            return Err(Illegal::new(format!(
                "Le bouton fait de 1 à {MAX_LAPS} tours de table."
            )));
        }
        Ok(())
    }

    fn new(config: &Config, players: u8, seed: u64) -> State {
        let mut s = State {
            players,
            laps: config.laps,
            round: 0,
            inning: 0,
            pool: Vec::new(),
            boss: 1,
            bucket: Vec::new(),
            step: Step::Rolled,
            innings: vec![None; usize::from(players)],
            scores: vec![0; usize::from(players)],
            history: Vec::new(),
            last: None,
            seed,
            rolls: 0,
        };
        s.start_inning();
        s
    }

    fn pending(s: &State) -> Pending {
        if s.over() {
            Pending::none()
        } else {
            Pending::one(s.turn())
        }
    }

    fn legal_actions(s: &State, seat: Seat) -> Vec<Action> {
        if s.over() || seat != s.turn() {
            return Vec::new();
        }
        match s.step {
            Step::Rolled => {
                let mut out: Vec<Action> = promotions(&s.pool, s.boss)
                    .into_iter()
                    .map(Action::Promote)
                    .collect();
                let mut values = s.pool.clone();
                values.dedup();
                out.extend(values.into_iter().map(Action::Decline));
                out
            }
            Step::Promoted => vec![Action::Stop, Action::Reroll],
        }
    }

    fn apply(s: &mut State, seat: Seat, action: &Action) -> Result<(), Illegal> {
        if s.over() {
            return Err(Illegal::new("La partie est terminée."));
        }
        if seat != s.turn() {
            return Err(Illegal::new("Ce n'est pas ton tour."));
        }
        match (action, s.step) {
            (Action::Promote(set), Step::Rolled) => {
                let mut sorted = set.clone();
                sorted.sort_unstable();
                if !promotions(&s.pool, s.boss).contains(&sorted) {
                    return Err(Illegal::new(
                        "Le Boss n'autorise que des dés égaux à lui, ou un groupe dont la somme l'égale.",
                    ));
                }
                take(&mut s.pool, &sorted);
                s.bucket.extend_from_slice(&sorted);
                s.bucket.sort_unstable();
                s.last = Some(Event::Promoted {
                    seat: seat.0,
                    dice: sorted,
                });
                if s.pool.is_empty() {
                    s.finish_inning(false);
                } else {
                    s.step = Step::Promoted;
                }
            }
            (Action::Decline(v), Step::Rolled) => {
                if !take(&mut s.pool, &[*v]) {
                    return Err(Illegal::new("Jette un de tes dés blancs libres."));
                }
                if s.pool.is_empty() {
                    s.last = Some(Event::Lost { seat: seat.0 });
                    s.finish_inning(true);
                } else {
                    s.last = Some(Event::Declined {
                        seat: seat.0,
                        discard: *v,
                    });
                    s.reroll();
                }
            }
            (Action::Stop, Step::Promoted) => {
                s.last = Some(Event::Stopped { seat: seat.0 });
                s.finish_inning(false);
            }
            (Action::Reroll, Step::Promoted) => s.reroll(),
            (Action::Promote(_) | Action::Decline(_), Step::Promoted) => {
                return Err(Illegal::new("Arrête-toi ou relance."));
            }
            (Action::Stop | Action::Reroll, Step::Rolled) => {
                return Err(Illegal::new(
                    "Fais d'abord entrer des dés dans le seau, ou jette un dé.",
                ));
            }
        }
        Ok(())
    }

    fn view(s: &State, viewer: Viewer) -> View {
        View::of(s, viewer)
    }

    /// [R] The highest total wins; ❓ equal totals tie.
    fn outcome(s: &State) -> Option<Outcome> {
        s.over().then(|| {
            Outcome::Ranked(
                s.scores
                    .iter()
                    .map(|&mine| s.scores.iter().filter(|&&o| o > mine).count() as u8)
                    .collect(),
            )
        })
    }

    /// The biggest promotion, else throw away the lowest die; stop after a
    /// promotion.
    fn timeout_action(s: &State, seat: Seat) -> Option<Action> {
        if s.over() || seat != s.turn() {
            return None;
        }
        Some(match s.step {
            Step::Rolled => promotions(&s.pool, s.boss)
                .into_iter()
                .max_by_key(|p| (p.len(), p.clone()))
                .map(Action::Promote)
                .unwrap_or(Action::Decline(s.pool[0])),
            Step::Promoted => Action::Stop,
        })
    }
}

impl Determinize for DucksInABucket {
    /// Only the rolls to come are hidden: their seed is redrawn.
    fn determinize<R: Rng + ?Sized>(s: &State, _observer: Seat, rng: &mut R) -> State {
        let mut s = s.clone();
        s.seed = rng.gen();
        s
    }
}
