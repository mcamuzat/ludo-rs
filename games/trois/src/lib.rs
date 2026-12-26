//! Trois (prototype): duels between secret decks of three cards, one of
//! which was drafted in the open. Rules: RULES.md.

pub mod duel;
mod heuristics;
pub mod testing;
mod view;

pub use duel::{Card, Stats, CARDS, LIVES, ROUNDS};
pub use view::{Face, HandCard, RoundView, View};

use duel::{finished, playable, resolve};
use ludo_core::{Determinize, Game, GameMeta, Illegal, Outcome, Pending, Seat, Viewer};
use rand::seq::SliceRandom;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

pub struct Trois;

/// Duels to win.
pub const TARGET: u8 = 2;
/// ❓ Drawn duels count for nobody; the match stops after this many duels.
pub const MAX_DUELS: u8 = 5;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Action {
    /// The chooser takes one of the two visible cards.
    Take {
        card: Card,
    },
    Play {
        card: Card,
    },
    /// On to the next duel.
    Next,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Phase {
    Draft,
    /// First round: the chooser plays face up, then the other answers.
    Opening,
    /// Both choose in secret.
    Round,
    /// The duel is over and both decks are shown.
    Review,
    Over,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Played {
    pub cards: [Card; 2],
    pub stats: [Stats; 2],
    pub lives: [i32; 2],
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct State {
    /// Draws the deals to come: never in a view.
    pub seed: u64,
    /// From 1.
    pub duel: u8,
    pub wins: [u8; 2],
    pub chooser: Seat,
    pub phase: Phase,
    /// The two visible cards, during the draft.
    pub offer: Vec<Card>,
    /// Sorted, so that their order says nothing.
    pub decks: [Vec<Card>; 2],
    /// The cards of each deck everybody knows: drafted or already played.
    pub known: [Vec<Card>; 2],
    pub lives: [i32; 2],
    pub chosen: [Option<Card>; 2],
    pub rounds: Vec<Played>,
    /// Marked ready for the next duel.
    pub ready: [bool; 2],
}

impl State {
    fn deal(&mut self) {
        let mut rng = ChaCha8Rng::seed_from_u64(self.seed);
        rng.set_stream(u64::from(self.duel));
        let mut pack = CARDS;
        pack.shuffle(&mut rng);
        self.decks = [pack[0..2].to_vec(), pack[2..4].to_vec()];
        self.offer = pack[4..6].to_vec();
        self.decks.iter_mut().for_each(|d| d.sort_unstable());
        self.offer.sort_unstable();
        self.known = [Vec::new(), Vec::new()];
        self.lives = [LIVES; 2];
        self.chosen = [None; 2];
        self.rounds.clear();
        self.ready = [false; 2];
        self.phase = Phase::Draft;
    }

    /// Each side's card of the last round, still on the table.
    pub fn previous(&self) -> [Option<Card>; 2] {
        self.rounds.last().map_or([None; 2], |r| r.cards.map(Some))
    }

    /// Who won the finished duel (`None` on a draw or while it goes on).
    pub fn duel_winner(&self) -> Option<Seat> {
        if !matches!(self.phase, Phase::Review | Phase::Over) || self.lives[0] == self.lives[1] {
            return None;
        }
        Some(Seat(u8::from(self.lives[1] > self.lives[0])))
    }

    fn reveal(&mut self, seat: Seat, card: Card) {
        let known = &mut self.known[seat.index()];
        if !known.contains(&card) {
            known.push(card);
        }
    }

    fn take(&mut self, card: Card) {
        for taken in std::mem::take(&mut self.offer) {
            let seat = if taken == card {
                self.chooser
            } else {
                Seat(1 - self.chooser.0)
            };
            self.reveal(seat, taken);
            let deck = &mut self.decks[seat.index()];
            deck.push(taken);
            deck.sort_unstable();
        }
        self.phase = Phase::Opening;
    }

    fn play(&mut self, seat: Seat, card: Card) {
        self.chosen[seat.index()] = Some(card);
        if self.phase == Phase::Opening {
            self.reveal(seat, card);
        }
        let [Some(a), Some(b)] = self.chosen else {
            return;
        };
        let cards = [a, b];
        let done = resolve(cards, self.previous(), self.lives);
        self.reveal(Seat(0), a);
        self.reveal(Seat(1), b);
        self.chosen = [None; 2];
        self.lives = done.lives;
        self.rounds.push(Played {
            cards,
            stats: done.stats,
            lives: done.lives,
        });
        self.phase = Phase::Round;
        if finished(self.lives, self.rounds.len() as u8) {
            self.end_duel();
        }
    }

    fn end_duel(&mut self) {
        self.phase = Phase::Review;
        if let Some(winner) = self.duel_winner() {
            self.wins[winner.index()] += 1;
        }
        if self.wins.contains(&TARGET) || self.duel >= MAX_DUELS {
            self.phase = Phase::Over;
        }
    }

    /// The loser chooses next; ❓ after a draw, the choice changes hands.
    fn next_duel(&mut self) {
        self.chooser = Seat(1 - self.duel_winner().unwrap_or(self.chooser).0);
        self.duel += 1;
        self.deal();
    }
}

impl Game for Trois {
    type State = State;
    type Action = Action;
    type View = View;
    type Config = Config;

    fn meta() -> GameMeta {
        GameMeta {
            id: "trois",
            name: "Trois",
            min_players: 2,
            max_players: 2,
            hidden_info: true,
            clock: true,
        }
    }

    fn new(_config: &Config, _players: u8, seed: u64) -> State {
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        let mut s = State {
            seed,
            duel: 1,
            wins: [0; 2],
            chooser: Seat((rng.gen::<u32>() % 2) as u8),
            phase: Phase::Draft,
            offer: Vec::new(),
            decks: [Vec::new(), Vec::new()],
            known: [Vec::new(), Vec::new()],
            lives: [LIVES; 2],
            chosen: [None; 2],
            rounds: Vec::new(),
            ready: [false; 2],
        };
        s.deal();
        s
    }

    fn pending(s: &State) -> Pending {
        let both = |keep: &dyn Fn(usize) -> bool| {
            Pending((0..2u8).map(Seat).filter(|x| keep(x.index())).collect())
        };
        match s.phase {
            Phase::Draft => Pending::one(s.chooser),
            Phase::Opening if s.chosen[s.chooser.index()].is_none() => Pending::one(s.chooser),
            Phase::Opening => Pending::one(Seat(1 - s.chooser.0)),
            Phase::Round => both(&|i| s.chosen[i].is_none()),
            Phase::Review => both(&|i| !s.ready[i]),
            Phase::Over => Pending::none(),
        }
    }

    fn legal_actions(s: &State, seat: Seat) -> Vec<Action> {
        if !Self::pending(s).contains(seat) {
            return Vec::new();
        }
        match s.phase {
            Phase::Draft => s.offer.iter().map(|&card| Action::Take { card }).collect(),
            Phase::Opening | Phase::Round => {
                playable(&s.decks[seat.index()], s.previous()[seat.index()])
                    .into_iter()
                    .map(|card| Action::Play { card })
                    .collect()
            }
            Phase::Review => vec![Action::Next],
            Phase::Over => Vec::new(),
        }
    }

    fn apply(s: &mut State, seat: Seat, action: &Action) -> Result<(), Illegal> {
        if s.phase == Phase::Over {
            return Err(Illegal::new("La partie est terminée."));
        }
        if !Self::pending(s).contains(seat) {
            return Err(Illegal::new("Ce n'est pas à toi de jouer."));
        }
        if !Self::legal_actions(s, seat).contains(action) {
            return Err(Illegal::new(match (s.phase, action) {
                (Phase::Draft, _) => "Prends d'abord une des deux cartes visibles.",
                (Phase::Review, _) => "Le duel est fini : passe au suivant.",
                (_, Action::Play { card }) if s.decks[seat.index()].contains(card) => {
                    "Cette carte est encore sur la table : joues-en une autre."
                }
                _ => "Joue une carte de ta main.",
            }));
        }
        match *action {
            Action::Take { card } => s.take(card),
            Action::Play { card } => s.play(seat, card),
            Action::Next => {
                s.ready[seat.index()] = true;
                if s.ready == [true; 2] {
                    s.next_duel();
                }
            }
        }
        Ok(())
    }

    fn view(s: &State, viewer: Viewer) -> View {
        View::of(s, viewer)
    }

    fn outcome(s: &State) -> Option<Outcome> {
        (s.phase == Phase::Over).then(|| {
            Outcome::Ranked(vec![
                u8::from(s.wins[0] < s.wins[1]),
                u8::from(s.wins[1] < s.wins[0]),
            ])
        })
    }

    fn timeout_action(s: &State, seat: Seat) -> Option<Action> {
        Self::legal_actions(s, seat).first().copied()
    }
}

impl Determinize for Trois {
    /// Redraws the deals to come and, until the decks are shown, the cards of
    /// the opponent nobody has seen and the card they have just chosen.
    fn determinize<R: Rng + ?Sized>(s: &State, observer: Seat, rng: &mut R) -> State {
        let mut d = s.clone();
        d.seed = rng.gen();
        if matches!(s.phase, Phase::Review | Phase::Over) {
            return d;
        }
        let (me, other) = (observer.index(), 1 - observer.index());
        let mut unseen = unseen_by(s, me);
        unseen.shuffle(rng);
        let missing = s.decks[other].len() - s.known[other].len();
        let mut deck = s.known[other].clone();
        deck.extend(unseen.into_iter().take(missing));
        deck.sort_unstable();
        if s.phase == Phase::Round && s.chosen[other].is_some() {
            d.chosen[other] = playable(&deck, s.previous()[other]).choose(rng).copied();
        }
        d.decks[other] = deck;
        d
    }
}

/// The cards seat `me` cannot place: in the other deck or set aside.
pub(crate) fn unseen_by(s: &State, me: usize) -> Vec<Card> {
    CARDS
        .into_iter()
        .filter(|c| {
            !s.decks[me].contains(c) && !s.offer.contains(c) && !s.known[1 - me].contains(c)
        })
        .collect()
}
