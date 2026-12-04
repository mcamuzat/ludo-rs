//! Parade (Naoki Homma): each turn a card goes to the tail of the parade, and
//! the cards it pushes out of the parade (its colour, or a value no higher)
//! are taken and scored against the player: the one with the most cards of a
//! colour pays one point a card, the others the sum of their values. Rules and
//! their source: RULES.md, where [R] is the rulebook.

mod determinize;
mod heuristics;
pub mod testing;
mod view;

pub use view::View;

use ludo_core::{Game, GameMeta, Illegal, Outcome, Pending, Seat, Viewer};
use serde::{Deserialize, Serialize};

use crate::deck::shuffled;
use crate::standings;

pub struct Parade;

pub const MIN_PLAYERS: u8 = 2;
pub const MAX_PLAYERS: u8 = 6;
/// [R] Six colours, in the order of the cards: red, blue, green, yellow,
/// purple, grey.
pub const COLORS: u8 = 6;
/// [R] Cards held between two turns.
pub const HAND: usize = 5;
/// [R] Cards of the parade at the start.
pub const PARADE: usize = 6;
/// [R] Cards a player discards at the end.
pub const DISCARDS: usize = 2;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Config {}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Card {
    /// 0 red, 1 blue, 2 green, 3 yellow, 4 purple, 5 grey.
    pub color: u8,
    /// 0 to 10.
    pub value: u8,
}

/// [R] 66 cards: six colours, values 0 to 10.
pub fn pack() -> Vec<Card> {
    (0..COLORS)
        .flat_map(|color| (0..=10).map(move |value| Card { color, value }))
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Action {
    /// A card from the hand to the tail of the parade.
    Play { card: Card },
    /// The end: a card of the hand to throw away, face down. Everyone
    /// decides at once.
    Discard { card: Card },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Phase {
    Play,
    Discard,
    Over,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct State {
    pub config: Config,
    /// The deal comes from it: never in a view.
    pub seed: u64,
    pub players: u8,
    /// Head of the parade first, tail last.
    pub parade: Vec<Card>,
    /// Face down; the next card is the last.
    pub draw: Vec<Card>,
    pub hands: Vec<Vec<Card>>,
    /// Cards taken, public.
    pub taken: Vec<Vec<Card>>,
    /// The end: cards thrown away, secret until all are decided.
    pub discards: Vec<Vec<Card>>,
    pub done: Vec<bool>,
    /// The last round has begun.
    pub last_round: bool,
    /// Turns still to play in the last round.
    pub turns_left: u8,
    pub phase: Phase,
    /// The seat to play; `None` while discarding and at the end.
    pub turn: Option<Seat>,
}

/// [R] The cards of the parade (by index from the head) that `card` pushes
/// out when it joins the tail of `parade`: of those farther from the tail
/// than its value, the ones of its colour and the ones of a value no higher.
pub fn removal(parade: &[Card], card: Card) -> Vec<usize> {
    let n = parade.len();
    let v = usize::from(card.value);
    if n <= v {
        return Vec::new();
    }
    (0..n - v)
        .filter(|&i| parade[i].color == card.color || parade[i].value <= card.value)
        .collect()
}

/// Whether `counts[i]` leads its colour: the most cards (all of them on a
/// tie), and at two only with at least two cards more than the other.
fn leads(counts: &[i32], i: usize) -> bool {
    if counts.len() == 2 {
        counts[i] - counts[1 - i] >= 2
    } else {
        counts[i] > 0 && counts.iter().all(|&c| c <= counts[i])
    }
}

fn color_counts(taken: &[Vec<Card>], color: u8) -> Vec<i32> {
    taken
        .iter()
        .map(|t| t.iter().filter(|c| c.color == color).count() as i32)
        .collect()
}

/// [R] The points each player loses, from the cards taken. For each colour
/// whoever has the most cards (all of them on a tie) loses one a card, the
/// others the sum of their values. At two, the most counts only with at least
/// two cards more than the other.
pub fn penalties(taken: &[Vec<Card>]) -> Vec<i32> {
    let mut out = vec![0i32; taken.len()];
    for color in 0..COLORS {
        let counts = color_counts(taken, color);
        for (i, total) in out.iter_mut().enumerate() {
            *total += if leads(&counts, i) {
                counts[i]
            } else {
                taken[i]
                    .iter()
                    .filter(|c| c.color == color)
                    .map(|c| i32::from(c.value))
                    .sum()
            };
        }
    }
    out
}

/// Who leads each colour, for the table (same rule as `penalties`).
pub fn leaders(taken: &[Vec<Card>]) -> Vec<Vec<bool>> {
    let mut out = vec![vec![false; usize::from(COLORS)]; taken.len()];
    for color in 0..COLORS {
        let counts = color_counts(taken, color);
        for (i, row) in out.iter_mut().enumerate() {
            row[usize::from(color)] = leads(&counts, i);
        }
    }
    out
}

impl State {
    fn n(&self) -> usize {
        usize::from(self.players)
    }

    fn next(&self, seat: Seat) -> Seat {
        Seat((seat.0 + 1) % self.players)
    }

    /// The colours a player has taken at least one card of.
    pub fn colors_taken(&self, seat: usize) -> u8 {
        (0..COLORS)
            .filter(|&c| self.taken[seat].iter().any(|x| x.color == c))
            .count() as u8
    }

    /// Scores as the game would pay them now: minus the penalties.
    pub fn scores(&self) -> Vec<i32> {
        penalties(&self.taken).into_iter().map(|p| -p).collect()
    }

    /// What a player ends the game with, to rank by: the score, then the
    /// fewer cards taken.
    pub fn ranking(&self) -> Vec<(i32, i32)> {
        let scores = self.scores();
        (0..self.n())
            .map(|i| (scores[i], -(self.taken[i].len() as i32)))
            .collect()
    }

    pub fn moves(&self, seat: Seat) -> Vec<Action> {
        let i = seat.index();
        match self.phase {
            Phase::Play if self.turn == Some(seat) => self.hands[i]
                .iter()
                .map(|&card| Action::Play { card })
                .collect(),
            Phase::Discard if !self.done[i] => self.hands[i]
                .iter()
                .map(|&card| Action::Discard { card })
                .collect(),
            _ => Vec::new(),
        }
    }

    fn deal(&mut self) {
        let n = self.n();
        let mut cards = shuffled(pack(), self.seed);
        self.hands = (0..n)
            .map(|_| {
                let mut h = cards.split_off(cards.len() - HAND);
                h.sort_unstable();
                h
            })
            .collect();
        self.parade = cards.split_off(cards.len() - PARADE);
        self.draw = cards;
    }

    fn play(&mut self, seat: Seat, card: Card) {
        let i = seat.index();
        if let Some(at) = self.hands[i].iter().position(|&c| c == card) {
            self.hands[i].remove(at);
        }
        // [R] Taken from the parade as it stood, the played card excluded.
        let out = removal(&self.parade, card);
        for &k in out.iter().rev() {
            let c = self.parade.remove(k);
            self.taken[i].push(c);
        }
        self.taken[i].sort_unstable();
        self.parade.push(card);
        if self.last_round {
            self.turns_left -= 1;
            if self.turns_left == 0 {
                self.start_discard();
            } else {
                self.turn = Some(self.next(seat));
            }
            return;
        }
        while self.hands[i].len() < HAND {
            match self.draw.pop() {
                Some(c) => self.hands[i].push(c),
                None => break,
            }
        }
        self.hands[i].sort_unstable();
        // [R] The 6th colour or the empty pile: everyone plays once more,
        // from the next seat, without drawing.
        if self.colors_taken(i) == COLORS || self.draw.is_empty() {
            self.last_round = true;
            self.turns_left = self.players;
        }
        self.turn = Some(self.next(seat));
    }

    fn start_discard(&mut self) {
        self.turn = None;
        self.done = self.hands.iter().map(Vec::is_empty).collect();
        self.phase = Phase::Discard;
        if self.done.iter().all(|&d| d) {
            self.finish();
        }
    }

    fn discard(&mut self, seat: Seat, card: Card) {
        let i = seat.index();
        if let Some(at) = self.hands[i].iter().position(|&c| c == card) {
            self.hands[i].remove(at);
        }
        self.discards[i].push(card);
        if self.discards[i].len() == DISCARDS || self.hands[i].is_empty() {
            self.done[i] = true;
            if self.done.iter().all(|&d| d) {
                self.finish();
            }
        }
    }

    /// [R] What is left in the hand joins the cards taken.
    fn finish(&mut self) {
        for i in 0..self.n() {
            let rest = std::mem::take(&mut self.hands[i]);
            self.taken[i].extend(rest);
            self.taken[i].sort_unstable();
        }
        self.phase = Phase::Over;
        self.turn = None;
    }
}

impl Game for Parade {
    type State = State;
    type Action = Action;
    type View = View;
    type Config = Config;

    fn meta() -> GameMeta {
        GameMeta {
            id: "cards-parade",
            name: "Parade",
            min_players: MIN_PLAYERS,
            max_players: MAX_PLAYERS,
            hidden_info: true,
            clock: true,
        }
    }

    /// ❓ [R] leaves the first player to the table: seat 0.
    fn new(config: &Config, players: u8, seed: u64) -> State {
        let n = usize::from(players);
        let mut s = State {
            config: config.clone(),
            seed,
            players,
            parade: Vec::new(),
            draw: Vec::new(),
            hands: Vec::new(),
            taken: vec![Vec::new(); n],
            discards: vec![Vec::new(); n],
            done: vec![false; n],
            last_round: false,
            turns_left: 0,
            phase: Phase::Play,
            turn: Some(Seat(0)),
        };
        s.deal();
        s
    }

    fn pending(s: &State) -> Pending {
        match s.phase {
            Phase::Discard => Pending(
                (0..s.players)
                    .map(Seat)
                    .filter(|seat| !s.done[seat.index()])
                    .collect(),
            ),
            _ => s.turn.map_or_else(Pending::none, Pending::one),
        }
    }

    fn legal_actions(s: &State, seat: Seat) -> Vec<Action> {
        s.moves(seat)
    }

    fn apply(s: &mut State, seat: Seat, action: &Action) -> Result<(), Illegal> {
        if s.phase == Phase::Over {
            return Err(Illegal::new("La partie est terminée."));
        }
        if seat.index() >= s.n() || !s.moves(seat).contains(action) {
            return Err(Illegal::new(match (action, s.phase) {
                (_, Phase::Play) if s.turn != Some(seat) => "Ce n'est pas ton tour.",
                _ => "Ce coup n'est pas possible maintenant.",
            }));
        }
        match *action {
            Action::Play { card } => s.play(seat, card),
            Action::Discard { card } => s.discard(seat, card),
        }
        Ok(())
    }

    fn view(s: &State, viewer: Viewer) -> View {
        View::of(s, viewer)
    }

    /// ❓ [R] names no tie-break: the fewer cards taken, then a shared rank.
    fn outcome(s: &State) -> Option<Outcome> {
        (s.phase == Phase::Over).then(|| Outcome::Ranked(standings(&s.ranking())))
    }

    fn timeout_action(s: &State, seat: Seat) -> Option<Action> {
        s.moves(seat).into_iter().next()
    }
}
