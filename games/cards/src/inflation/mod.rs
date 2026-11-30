//! Inflation! (Taiki Shinzawa): a suitless trick-taker where every card a
//! player has played stays in front of them, each new one written to the
//! left of the number they show. Players bid their tricks: an exact bid
//! doubles them, and the one who takes the most without hitting the bid
//! scores nothing. Rules and their source: RULES.md, where [I] is the
//! rulebook.

mod determinize;
mod heuristics;
pub mod testing;
mod view;

pub use view::View;

use ludo_core::{Game, GameMeta, Illegal, Outcome, Pending, Seat, Viewer};
use serde::{Deserialize, Serialize};

use crate::deck::shuffled;
use crate::standings;

pub struct Inflation;

pub const MIN_PLAYERS: u8 = 3;
pub const MAX_PLAYERS: u8 = 4;
/// [I] Twelve cards each: twelve tricks.
pub const HAND: usize = 12;
/// [I] Cards go from 1 to 10.
pub const TOP: u8 = 10;

/// A card is its number, 1 to 10.
pub type Card = u8;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Config {}

/// [I] One 1, two 2s, … ten 10s: 55 cards.
pub fn pack() -> Vec<Card> {
    (1..=TOP)
        .flat_map(|v| std::iter::repeat_n(v, usize::from(v)))
        .collect()
}

/// [I] The number a row of cards shows, oldest first: each card written to
/// the left of the previous ones, a 10 showing its 1 only while it is the
/// newest.
pub fn number(row: &[Card]) -> u64 {
    let last = row.len().saturating_sub(1);
    row.iter()
        .enumerate()
        .map(|(i, &c)| {
            let digit = if i == last {
                u64::from(c)
            } else {
                u64::from(c % 10)
            };
            digit * 10u64.pow(i as u32)
        })
        .sum()
}

/// The number as printed: "105", "605".
pub fn shown(row: &[Card]) -> String {
    let last = row.len().saturating_sub(1);
    row.iter()
        .enumerate()
        .rev()
        .map(|(i, &c)| {
            if i == last {
                c.to_string()
            } else {
                (c % 10).to_string()
            }
        })
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Action {
    Bid { tricks: u8 },
    Play { card: Card },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Phase {
    Bid,
    Play,
    Over,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HandScore {
    pub bid: u8,
    pub tricks: u8,
    pub points: u32,
    /// Took the most tricks without hitting the bid: nothing.
    pub busted: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct State {
    pub config: Config,
    /// The deals come from it: never in a view.
    pub seed: u64,
    pub players: u8,
    /// From 0.
    pub hand_no: u8,
    pub dealer: Seat,
    pub hands: Vec<Vec<Card>>,
    /// Out of the hand, face down.
    pub aside: Vec<Card>,
    pub bids: Vec<Option<u8>>,
    /// The cards each player has played this hand, oldest first.
    pub rows: Vec<Vec<Card>>,
    /// The trick being played, in order.
    pub trick: Vec<(Seat, Card)>,
    pub tricks: Vec<u8>,
    /// The trick number (from 1) of each player's latest win, 0 if none.
    pub last_win: Vec<u8>,
    /// `void[seat][v]`: did not follow a lead of `v`, so holds none.
    pub void: Vec<[bool; 11]>,
    pub leader: Seat,
    pub last_trick: Option<(Vec<(Seat, Card)>, Seat)>,
    pub totals: Vec<u32>,
    pub history: Vec<Vec<HandScore>>,
    pub phase: Phase,
    /// `None` once the game is over.
    pub turn: Option<Seat>,
}

impl State {
    fn n(&self) -> u8 {
        self.players
    }

    fn next(&self, seat: Seat) -> Seat {
        Seat((seat.0 + 1) % self.n())
    }

    fn tricks_played(&self) -> u8 {
        self.tricks.iter().sum()
    }

    /// [I] A follower holding the lead's number must play it.
    pub fn playable(&self, seat: Seat) -> Vec<Card> {
        let hand = &self.hands[seat.index()];
        let mut out: Vec<Card> = match self.trick.first() {
            Some(&(_, lead)) if hand.contains(&lead) => vec![lead],
            _ => hand.clone(),
        };
        out.dedup();
        out
    }

    pub fn moves(&self, seat: Seat) -> Vec<Action> {
        if self.turn != Some(seat) {
            return Vec::new();
        }
        match self.phase {
            Phase::Bid => (0..=HAND as u8)
                .map(|tricks| Action::Bid { tricks })
                .collect(),
            Phase::Play => self
                .playable(seat)
                .into_iter()
                .map(|card| Action::Play { card })
                .collect(),
            Phase::Over => Vec::new(),
        }
    }

    /// [I] Twelve each, the rest aside; the player left of the dealer bids
    /// first and leads.
    fn deal(&mut self) {
        let n = usize::from(self.n());
        let seed = self.seed ^ u64::from(self.hand_no).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let mut pack = shuffled(pack(), seed);
        self.hands = (0..n)
            .map(|_| {
                let mut h = pack.split_off(pack.len() - HAND);
                h.sort_unstable();
                h
            })
            .collect();
        self.aside = pack;
        self.bids = vec![None; n];
        self.rows = vec![Vec::new(); n];
        self.trick.clear();
        self.tricks = vec![0; n];
        self.last_win = vec![0; n];
        self.void = vec![[false; 11]; n];
        self.last_trick = None;
        let first = self.next(self.dealer);
        self.leader = first;
        self.phase = Phase::Bid;
        self.turn = Some(first);
    }

    fn bid(&mut self, seat: Seat, tricks: u8) {
        self.bids[seat.index()] = Some(tricks);
        let next = self.next(seat);
        if self.bids[next.index()].is_some() {
            self.phase = Phase::Play;
            self.turn = Some(self.leader);
        } else {
            self.turn = Some(next);
        }
    }

    fn play(&mut self, seat: Seat, card: Card) {
        let i = seat.index();
        if let Some(&(_, lead)) = self.trick.first() {
            if card != lead {
                self.void[i][usize::from(lead)] = true;
            }
        }
        if let Some(at) = self.hands[i].iter().position(|&c| c == card) {
            self.hands[i].remove(at);
        }
        self.rows[i].push(card);
        self.trick.push((seat, card));
        if self.trick.len() < usize::from(self.n()) {
            self.turn = Some(self.next(seat));
            return;
        }
        // [I] The largest number wins; on a tie, the later player.
        let winner = self
            .trick
            .iter()
            .enumerate()
            .max_by_key(|&(k, &(s, _))| (number(&self.rows[s.index()]), k))
            .map(|(_, &(s, _))| s)
            .expect("a full trick");
        self.tricks[winner.index()] += 1;
        self.last_win[winner.index()] = self.tricks_played();
        self.last_trick = Some((std::mem::take(&mut self.trick), winner));
        if self.hands.iter().all(Vec::is_empty) {
            self.score_hand();
        } else {
            self.leader = winner;
            self.turn = Some(winner);
        }
    }

    /// [I] An exact bid: 2 points a trick. The player with the most tricks
    /// who missed the bid: nothing (❓ among several such, the one who won
    /// a trick last; the others score as below). Everyone else: 1 a trick.
    pub fn hand_scores(&self) -> Vec<HandScore> {
        let n = usize::from(self.n());
        let most = self.tricks.iter().copied().max().unwrap_or(0);
        let missed = |i: usize| self.bids[i] != Some(self.tricks[i]);
        let busted = (0..n)
            .filter(|&i| self.tricks[i] == most && missed(i))
            .max_by_key(|&i| self.last_win[i]);
        (0..n)
            .map(|i| {
                let bid = self.bids[i].unwrap_or(0);
                let tricks = self.tricks[i];
                let points = if !missed(i) {
                    2 * u32::from(tricks)
                } else if busted == Some(i) {
                    0
                } else {
                    u32::from(tricks)
                };
                HandScore {
                    bid,
                    tricks,
                    points,
                    busted: busted == Some(i),
                }
            })
            .collect()
    }

    /// [I] As many hands as players, the deal passing clockwise.
    fn score_hand(&mut self) {
        let scores = self.hand_scores();
        for (t, s) in self.totals.iter_mut().zip(&scores) {
            *t += s.points;
        }
        self.history.push(scores);
        self.hand_no += 1;
        if self.hand_no >= self.n() {
            self.phase = Phase::Over;
            self.turn = None;
            return;
        }
        self.dealer = self.next(self.dealer);
        self.deal();
    }
}

impl Game for Inflation {
    type State = State;
    type Action = Action;
    type View = View;
    type Config = Config;

    fn meta() -> GameMeta {
        GameMeta {
            id: "cards-inflation",
            name: "Inflation!",
            min_players: MIN_PLAYERS,
            max_players: MAX_PLAYERS,
            hidden_info: true,
            clock: true,
        }
    }

    /// ❓ [I] does not say who deals first: the last seat, so that seat 0
    /// bids first and leads.
    fn new(config: &Config, players: u8, seed: u64) -> State {
        let n = usize::from(players);
        let mut s = State {
            config: config.clone(),
            seed,
            players,
            hand_no: 0,
            dealer: Seat(players - 1),
            hands: Vec::new(),
            aside: Vec::new(),
            bids: Vec::new(),
            rows: Vec::new(),
            trick: Vec::new(),
            tricks: Vec::new(),
            last_win: Vec::new(),
            void: Vec::new(),
            leader: Seat(0),
            last_trick: None,
            totals: vec![0; n],
            history: Vec::new(),
            phase: Phase::Bid,
            turn: None,
        };
        s.deal();
        s
    }

    fn pending(s: &State) -> Pending {
        s.turn.map_or_else(Pending::none, Pending::one)
    }

    fn legal_actions(s: &State, seat: Seat) -> Vec<Action> {
        s.moves(seat)
    }

    fn apply(s: &mut State, seat: Seat, action: &Action) -> Result<(), Illegal> {
        if s.phase == Phase::Over {
            return Err(Illegal::new("La partie est terminée."));
        }
        if s.turn != Some(seat) {
            return Err(Illegal::new("Ce n'est pas ton tour."));
        }
        if !s.moves(seat).contains(action) {
            return Err(Illegal::new(match action {
                Action::Bid { .. } if s.phase == Phase::Bid => "Annonce entre 0 et 12 plis.",
                Action::Play { card } if s.phase == Phase::Play => {
                    if s.hands[seat.index()].contains(card) {
                        "Tu dois jouer le même nombre que l'entame."
                    } else {
                        "Tu n'as pas cette carte."
                    }
                }
                _ => "Ce coup n'est pas possible maintenant.",
            }));
        }
        match *action {
            Action::Bid { tricks } => s.bid(seat, tricks),
            Action::Play { card } => s.play(seat, card),
        }
        Ok(())
    }

    fn view(s: &State, viewer: Viewer) -> View {
        View::of(s, viewer)
    }

    fn outcome(s: &State) -> Option<Outcome> {
        (s.phase == Phase::Over).then(|| Outcome::Ranked(standings(&s.totals)))
    }

    fn timeout_action(s: &State, seat: Seat) -> Option<Action> {
        s.moves(seat).into_iter().next()
    }
}
