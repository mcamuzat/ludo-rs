//! My Cabbages! (dice game): grow the cabbages of your cart, send mischief
//! to the other carts, and hope the gang of teens passes you by.
//! Rules and their sources: RULES.md.

mod heuristics;
pub mod testing;
mod view;

pub use view::View;

use ludo_core::{
    Determinize, Game, GameMeta, GameOption, Illegal, OptionKind, Outcome, Pending, Seat, Viewer,
};
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

pub struct MyCabbages;

/// [R] Cabbages (dice) in a cart at the start of a round.
pub const CART: usize = 4;
/// [R] The gang skips a cart worth more than this.
pub const SAFE_ABOVE: u32 = 12;
/// Most rounds offered by the lobby.
pub const MAX_ROUNDS: u32 = 10;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// [R] The game lasts a set number of rounds.
    pub rounds: u32,
}

impl Default for Config {
    fn default() -> Self {
        Self { rounds: 3 }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Action {
    /// [R] Set up: one's four rolled dice, front first.
    Arrange(Vec<u8>),
    /// [R] Grow: add 1 to the cabbage at this place (0 = front).
    Grow(u8),
    /// [R] Grow: roll the cabbage at this place again.
    Reroll(u8),
    /// [R] Grow nothing.
    Skip,
    /// [R] Mischief: aim at this seat's front cabbage.
    Target(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Step {
    /// Seat `seat` puts its rolled dice in order.
    Arrange { seat: u8 },
    /// The player to move may grow a cabbage.
    Grow,
    /// The Mischief dice are rolled: choose whose front cabbage they hit.
    Target { high: u8, low: u8 },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Event {
    Grew {
        seat: u8,
        place: u8,
        value: u8,
    },
    Rerolled {
        seat: u8,
        place: u8,
        from: u8,
        to: u8,
    },
    Skipped {
        seat: u8,
    },
    Mischief {
        seat: u8,
        high: u8,
        low: u8,
    },
    /// [R] No front cabbage can be hit: nothing happens.
    Eclipse {
        seat: u8,
    },
    /// The front cabbage of `target` went from `from` to `to` (0: destroyed).
    Hit {
        seat: u8,
        target: u8,
        from: u8,
        to: u8,
    },
    /// [R] The gang rolled `a` and `b` against a cart worth `cart`.
    Visit {
        seat: u8,
        a: u8,
        b: u8,
        cart: u32,
        wiped: bool,
    },
    /// [R] The cart is worth more than 12: the gang passes by.
    NoVisit {
        seat: u8,
    },
    RoundOver {
        sums: Vec<u32>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct State {
    pub players: u8,
    pub rounds: u32,
    /// Rounds finished.
    pub round: u32,
    /// Each seat's cart, front first.
    pub carts: Vec<Vec<u8>>,
    /// The dice each seat rolled for its cart, while it has not arranged them.
    pub rolled: Vec<Vec<u8>>,
    pub step: Step,
    pub turn: Seat,
    /// [R] The seat aimed at on the previous turn may not be aimed at now.
    pub protected: Option<u8>,
    /// The seat aimed at during this turn.
    pub aimed: Option<u8>,
    pub scores: Vec<u32>,
    /// Cart sums of each finished round.
    pub history: Vec<Vec<u32>>,
    /// What happened since the previous turn began.
    pub events: Vec<Event>,
    /// Turns played since the game began.
    pub turns: u32,
    /// Seed of the rolls: never in a view.
    pub seed: u64,
    pub rolls: u32,
}

/// Die number `k` of a game seeded with `seed`.
fn roll(seed: u64, k: u32) -> u8 {
    let mut rng =
        ChaCha8Rng::seed_from_u64(seed ^ u64::from(k).wrapping_mul(0x9E37_79B9_7F4A_7C15));
    (rng.gen::<u32>() % 6 + 1) as u8
}

pub fn cart_sum(cart: &[u8]) -> u32 {
    cart.iter().map(|&d| u32::from(d)).sum()
}

/// The distinct orders of `dice`.
pub fn orders(dice: &[u8]) -> Vec<Vec<u8>> {
    fn go(rest: &mut Vec<u8>, now: &mut Vec<u8>, out: &mut Vec<Vec<u8>>) {
        if rest.is_empty() {
            out.push(now.clone());
            return;
        }
        let mut seen = Vec::new();
        for i in 0..rest.len() {
            let d = rest[i];
            if seen.contains(&d) {
                continue;
            }
            seen.push(d);
            rest.remove(i);
            now.push(d);
            go(rest, now, out);
            now.pop();
            rest.insert(i, d);
        }
    }
    let mut sorted = dice.to_vec();
    sorted.sort_unstable_by(|a, b| b.cmp(a));
    let mut out = Vec::new();
    go(&mut sorted, &mut Vec::new(), &mut out);
    out
}

impl State {
    pub fn over(&self) -> bool {
        self.round >= self.rounds
    }

    fn die(&mut self) -> u8 {
        let d = roll(self.seed, self.rolls);
        self.rolls += 1;
        d
    }

    /// [R] Every player rolls four dice; then each puts them in order.
    fn start_round(&mut self) {
        let n = usize::from(self.players);
        self.carts = vec![Vec::new(); n];
        self.rolled = (0..n)
            .map(|_| (0..CART).map(|_| self.die()).collect())
            .collect();
        self.protected = None;
        self.aimed = None;
        self.step = Step::Arrange { seat: 0 };
    }

    /// The seats `seat`'s Mischief may aim at: other carts with cabbages,
    /// not aimed at on the previous turn, and (unless doubles) whose front
    /// cabbage is at most `high`.
    pub fn targets(&self, high: u8, low: u8) -> Vec<u8> {
        let doubles = high == low;
        (0..self.players)
            .filter(|&t| t != self.turn.0 && Some(t) != self.protected)
            .filter(|&t| {
                self.carts[usize::from(t)]
                    .first()
                    .is_some_and(|&front| doubles || front <= high)
            })
            .collect()
    }

    /// [R] Phase 2: roll the two Mischief dice.
    fn mischief(&mut self) {
        let (a, b) = (self.die(), self.die());
        let (high, low) = (a.max(b), a.min(b));
        let seat = self.turn.0;
        self.events.push(Event::Mischief { seat, high, low });
        if self.targets(high, low).is_empty() {
            self.events.push(Event::Eclipse { seat });
            self.visit();
        } else {
            self.step = Step::Target { high, low };
        }
    }

    /// [R] Phase 3: the gang visits a cart worth 12 or less.
    fn visit(&mut self) {
        let seat = self.turn.0;
        let cart = cart_sum(&self.carts[self.turn.index()]);
        if cart > SAFE_ABOVE {
            self.events.push(Event::NoVisit { seat });
        } else {
            let (a, b) = (self.die(), self.die());
            let wiped = u32::from(a + b) >= cart;
            if wiped {
                self.carts[self.turn.index()].clear();
            }
            self.events.push(Event::Visit {
                seat,
                a,
                b,
                cart,
                wiped,
            });
        }
        self.end_turn();
    }

    fn end_turn(&mut self) {
        self.turns += 1;
        if self.carts.iter().any(|c| c.is_empty()) {
            self.end_round();
            return;
        }
        self.protected = self.aimed.take();
        self.turn = Seat((self.turn.0 + 1) % self.players);
        self.step = Step::Grow;
    }

    /// [R] A cart is empty: everyone scores what is left in their cart.
    fn end_round(&mut self) {
        let sums: Vec<u32> = self.carts.iter().map(|c| cart_sum(c)).collect();
        for (score, s) in self.scores.iter_mut().zip(&sums) {
            *score += s;
        }
        self.history.push(sums.clone());
        self.events.push(Event::RoundOver { sums });
        self.round += 1;
        if !self.over() {
            self.start_round();
        }
    }

    /// [R] Lowest cart starts; ❓ the first seat in order among equals.
    fn first_player(&self) -> Seat {
        let first = (0..self.players)
            .min_by_key(|&s| cart_sum(&self.carts[usize::from(s)]))
            .unwrap_or(0);
        Seat(first)
    }
}

impl Game for MyCabbages {
    type State = State;
    type Action = Action;
    type View = View;
    type Config = Config;

    fn meta() -> GameMeta {
        GameMeta {
            id: "my-cabbages",
            name: "My Cabbages!",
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
            key: "rounds",
            kind: OptionKind::Number {
                min: 1,
                max: MAX_ROUNDS,
                default: 3,
            },
        }]
    }

    fn check_config(config: &Config, _players: u8) -> Result<(), Illegal> {
        if !(1..=MAX_ROUNDS).contains(&config.rounds) {
            return Err(Illegal::new(format!(
                "Une partie dure de 1 à {MAX_ROUNDS} manches."
            )));
        }
        Ok(())
    }

    fn new(config: &Config, players: u8, seed: u64) -> State {
        let mut s = State {
            players,
            rounds: config.rounds,
            round: 0,
            carts: Vec::new(),
            rolled: Vec::new(),
            step: Step::Grow,
            turn: Seat(0),
            protected: None,
            aimed: None,
            scores: vec![0; usize::from(players)],
            history: Vec::new(),
            events: Vec::new(),
            turns: 0,
            seed,
            rolls: 0,
        };
        s.start_round();
        s
    }

    fn pending(s: &State) -> Pending {
        if s.over() {
            return Pending::none();
        }
        match s.step {
            Step::Arrange { seat } => Pending::one(Seat(seat)),
            Step::Grow | Step::Target { .. } => Pending::one(s.turn),
        }
    }

    fn legal_actions(s: &State, seat: Seat) -> Vec<Action> {
        if !Self::pending(s).contains(seat) {
            return Vec::new();
        }
        match s.step {
            Step::Arrange { seat } => orders(&s.rolled[usize::from(seat)])
                .into_iter()
                .map(Action::Arrange)
                .collect(),
            Step::Grow => {
                let cart = &s.carts[seat.index()];
                let mut out: Vec<Action> = (0..cart.len() as u8)
                    .filter(|&p| cart[usize::from(p)] < 6)
                    .map(Action::Grow)
                    .collect();
                out.extend((0..cart.len() as u8).map(Action::Reroll));
                out.push(Action::Skip);
                out
            }
            Step::Target { high, low } => s
                .targets(high, low)
                .into_iter()
                .map(Action::Target)
                .collect(),
        }
    }

    fn apply(s: &mut State, seat: Seat, action: &Action) -> Result<(), Illegal> {
        if s.over() {
            return Err(Illegal::new("La partie est terminée."));
        }
        if !Self::pending(s).contains(seat) {
            return Err(Illegal::new("Ce n'est pas ton tour."));
        }
        if !Self::legal_actions(s, seat).contains(action) {
            return Err(Illegal::new(match (action, s.step) {
                (Action::Arrange(_), Step::Arrange { .. }) => {
                    "Range dans ton chariot les quatre dés que tu as lancés."
                }
                (Action::Grow(_), Step::Grow) => "Un chou à 6 ne pousse plus.",
                (Action::Reroll(_), Step::Grow) => "Choisis un de tes choux.",
                (Action::Target(_), Step::Target { .. }) => {
                    "Vise le premier chou d'un adversaire qui n'était pas visé au tour précédent, et pas plus haut que le grand dé (sauf double)."
                }
                (_, Step::Arrange { .. }) => "Range d'abord tes dés.",
                (_, Step::Grow) => "Fais d'abord pousser un chou, ou passe.",
                (_, Step::Target { .. }) => "Choisis d'abord la cible des bêtises.",
            }));
        }
        if !matches!(action, Action::Arrange(_)) && s.step == Step::Grow {
            s.events.clear();
        }
        match (action, s.step) {
            (Action::Arrange(order), Step::Arrange { seat: who }) => {
                s.carts[usize::from(who)] = order.clone();
                s.rolled[usize::from(who)].clear();
                if who + 1 < s.players {
                    s.step = Step::Arrange { seat: who + 1 };
                } else {
                    s.turn = s.first_player();
                    s.step = Step::Grow;
                }
            }
            (Action::Grow(place), Step::Grow) => {
                let d = &mut s.carts[seat.index()][usize::from(*place)];
                *d += 1;
                let value = *d;
                s.events.push(Event::Grew {
                    seat: seat.0,
                    place: *place,
                    value,
                });
                s.mischief();
            }
            (Action::Reroll(place), Step::Grow) => {
                let to = s.die();
                let d = &mut s.carts[seat.index()][usize::from(*place)];
                let from = *d;
                *d = to;
                s.events.push(Event::Rerolled {
                    seat: seat.0,
                    place: *place,
                    from,
                    to,
                });
                s.mischief();
            }
            (Action::Skip, Step::Grow) => {
                s.events.push(Event::Skipped { seat: seat.0 });
                s.mischief();
            }
            (Action::Target(target), Step::Target { high, low }) => {
                let cart = &mut s.carts[usize::from(*target)];
                let from = cart[0];
                let to = if high == low {
                    0
                } else {
                    from.saturating_sub(low)
                };
                if to == 0 {
                    cart.remove(0);
                } else {
                    cart[0] = to;
                }
                s.events.push(Event::Hit {
                    seat: seat.0,
                    target: *target,
                    from,
                    to,
                });
                s.aimed = Some(*target);
                if s.carts[usize::from(*target)].is_empty() {
                    // ❓ The round ends at once: no visit.
                    s.end_turn();
                } else {
                    s.visit();
                }
            }
            _ => unreachable!("checked by legal_actions"),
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

    /// Highest cabbage in front; grow the lowest cabbage; hit the richest
    /// cart.
    fn timeout_action(s: &State, seat: Seat) -> Option<Action> {
        let legal = Self::legal_actions(s, seat);
        if legal.is_empty() {
            return None;
        }
        Some(heuristics::sensible(s, seat, &legal))
    }
}

impl Determinize for MyCabbages {
    /// Only the rolls to come are hidden: their seed is redrawn.
    fn determinize<R: Rng + ?Sized>(s: &State, _observer: Seat, rng: &mut R) -> State {
        let mut s = s.clone();
        s.seed = rng.gen();
        s
    }
}
