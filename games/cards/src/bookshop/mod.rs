//! American Bookshop (Taiki Shinzawa): a trick-taker where the running sum
//! of the cards decides: whoever brings it to the limit takes the trick
//! there and then; otherwise the highest card of the lead colour does. Each
//! card won costs a point, unless one holds the most cards of its colour.
//! Rules and their source: RULES.md, where [B] is the rulebook.

mod determinize;
mod heuristics;
pub mod testing;
mod view;

pub use view::View;

use ludo_core::{Game, GameMeta, Illegal, Outcome, Pending, Seat, Viewer};
use serde::{Deserialize, Serialize};

use crate::deck::shuffled;
use crate::standings;

pub struct Bookshop;

pub const MIN_PLAYERS: u8 = 3;
pub const MAX_PLAYERS: u8 = 5;
/// [B] Beige, green, blue, red; the red goes at three players.
pub const SUITS: u8 = 4;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Config {}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Card {
    /// 0 beige, 1 green, 2 blue, 3 red.
    pub suit: u8,
    /// 0 to 11.
    pub value: u8,
}

/// [B] 13 cards a colour: two 0s, then 1 to 11. Three colours at three
/// players.
pub fn pack(players: u8) -> Vec<Card> {
    let suits = if players == 3 { 3 } else { SUITS };
    (0..suits)
        .flat_map(|suit| {
            std::iter::once(0)
                .chain(0..=11)
                .map(move |value| Card { suit, value })
        })
        .collect()
}

/// [B] The sum that takes a trick: 14, 16, 17 at three, four, five players.
pub fn limit(players: u8) -> u32 {
    match players {
        3 => 14,
        4 => 16,
        _ => 17,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Action {
    Play {
        card: Card,
    },
    /// [B] After the last trick: one more card from hand, face down, to
    /// one's winnings.
    Add {
        card: Card,
    },
    Done,
    /// [B] The round's best scorer names the next dealer.
    ChooseDealer {
        seat: u8,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Phase {
    Play,
    /// Everyone with cards left decides at once.
    Dump,
    ChooseDealer,
    Over,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LastTrick {
    pub cards: Vec<(Seat, Card)>,
    pub winner: Seat,
    /// Taken by reaching the limit.
    pub by_limit: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundScore {
    /// Cards won by colour.
    pub counts: Vec<u8>,
    /// The colours where this player holds strictly the most.
    pub majority: Vec<bool>,
    /// The cards added face down at the end.
    pub added: u8,
    pub points: i32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct State {
    pub config: Config,
    /// The deals come from it: never in a view.
    pub seed: u64,
    pub players: u8,
    /// From 0.
    pub round: u8,
    /// Who dealt (led first) this round.
    pub dealer: Seat,
    pub hands: Vec<Vec<Card>>,
    /// Out of the round, face down.
    pub aside: Vec<Card>,
    /// Cards won, public.
    pub won: Vec<Vec<Card>>,
    /// Cards added face down at the end, hidden until all are done.
    pub dumps: Vec<Vec<Card>>,
    pub done: Vec<bool>,
    pub trick: Vec<(Seat, Card)>,
    pub leader: Seat,
    /// Someone has played their last card: this trick is the last.
    pub final_trick: bool,
    pub last_trick: Option<LastTrick>,
    /// `void[seat][suit]`: failed to follow this colour.
    pub void: Vec<[bool; SUITS as usize]>,
    pub totals: Vec<i32>,
    pub history: Vec<Vec<RoundScore>>,
    pub phase: Phase,
    /// The seat to play or to choose; `None` while adding and at the end.
    pub turn: Option<Seat>,
}

impl State {
    fn n(&self) -> usize {
        usize::from(self.players)
    }

    fn next(&self, seat: Seat) -> Seat {
        Seat((seat.0 + 1) % self.players)
    }

    pub fn sum(&self) -> u32 {
        self.trick.iter().map(|(_, c)| u32::from(c.value)).sum()
    }

    /// [B] Follow the dealer's colour if one can.
    pub fn playable(&self, seat: Seat) -> Vec<Card> {
        let hand = &self.hands[seat.index()];
        let mut out: Vec<Card> = match self.trick.first() {
            Some(&(_, lead)) if hand.iter().any(|c| c.suit == lead.suit) => hand
                .iter()
                .copied()
                .filter(|c| c.suit == lead.suit)
                .collect(),
            _ => hand.clone(),
        };
        out.dedup();
        out
    }

    pub fn moves(&self, seat: Seat) -> Vec<Action> {
        let i = seat.index();
        match self.phase {
            Phase::Play if self.turn == Some(seat) => self
                .playable(seat)
                .into_iter()
                .map(|card| Action::Play { card })
                .collect(),
            Phase::Dump if !self.done[i] => {
                let mut cards = self.hands[i].clone();
                cards.dedup();
                let mut out: Vec<Action> =
                    cards.into_iter().map(|card| Action::Add { card }).collect();
                out.push(Action::Done);
                out
            }
            Phase::ChooseDealer if self.turn == Some(seat) => (0..self.players)
                .map(|seat| Action::ChooseDealer { seat })
                .collect(),
            _ => Vec::new(),
        }
    }

    /// [B] Shuffle and deal evenly; what does not divide is set aside.
    fn deal(&mut self, dealer: Seat) {
        let n = self.n();
        let seed = self.seed ^ u64::from(self.round).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let mut cards = shuffled(pack(self.players), seed);
        let each = cards.len() / n;
        self.hands = (0..n)
            .map(|_| {
                let mut h = cards.split_off(cards.len() - each);
                h.sort_unstable();
                h
            })
            .collect();
        self.aside = cards;
        self.won = vec![Vec::new(); n];
        self.dumps = vec![Vec::new(); n];
        self.done = vec![false; n];
        self.trick.clear();
        self.final_trick = false;
        self.last_trick = None;
        self.void = vec![[false; SUITS as usize]; n];
        self.dealer = dealer;
        self.leader = dealer;
        self.phase = Phase::Play;
        self.turn = Some(dealer);
    }

    fn play(&mut self, seat: Seat, card: Card) {
        let i = seat.index();
        if let Some(&(_, lead)) = self.trick.first() {
            if card.suit != lead.suit {
                self.void[i][usize::from(lead.suit)] = true;
            }
        }
        if let Some(at) = self.hands[i].iter().position(|&c| c == card) {
            self.hands[i].remove(at);
        }
        self.trick.push((seat, card));
        if self.hands[i].is_empty() {
            self.final_trick = true;
        }
        let by_limit = self.sum() >= limit(self.players);
        let winner = if by_limit {
            seat
        } else if self.trick.len() < self.n() {
            self.turn = Some(self.next(seat));
            return;
        } else {
            // [B] The highest card of the dealer's colour; on a tie (two
            // 0s), the first placed.
            let lead = self.trick[0].1.suit;
            let mut best = self.trick[0];
            for &(s, c) in &self.trick[1..] {
                if c.suit == lead && c.value > best.1.value {
                    best = (s, c);
                }
            }
            best.0
        };
        let cards = std::mem::take(&mut self.trick);
        self.won[winner.index()].extend(cards.iter().map(|&(_, c)| c));
        self.last_trick = Some(LastTrick {
            cards,
            winner,
            by_limit,
        });
        if self.final_trick {
            self.start_dump();
        } else {
            self.leader = winner;
            self.turn = Some(winner);
        }
    }

    /// [B] The others may add any cards of their hand, face down, revealed
    /// together.
    fn start_dump(&mut self) {
        self.turn = None;
        self.done = self.hands.iter().map(Vec::is_empty).collect();
        if self.done.iter().all(|&d| d) {
            self.score_round();
        } else {
            self.phase = Phase::Dump;
        }
    }

    fn add(&mut self, seat: Seat, card: Card) {
        let i = seat.index();
        if let Some(at) = self.hands[i].iter().position(|&c| c == card) {
            self.hands[i].remove(at);
        }
        self.dumps[i].push(card);
        if self.hands[i].is_empty() {
            self.finish_dump(seat);
        }
    }

    fn finish_dump(&mut self, seat: Seat) {
        self.done[seat.index()] = true;
        if self.done.iter().all(|&d| d) {
            self.score_round();
        }
    }

    /// [B] −1 a card won, but +1 a card in each colour where one holds
    /// strictly the most.
    pub fn round_scores(&self) -> Vec<RoundScore> {
        let n = self.n();
        let all: Vec<Vec<Card>> = (0..n)
            .map(|i| {
                let mut c = self.won[i].clone();
                c.extend(&self.dumps[i]);
                c
            })
            .collect();
        let counts: Vec<Vec<u8>> = all
            .iter()
            .map(|cards| {
                (0..SUITS)
                    .map(|s| cards.iter().filter(|c| c.suit == s).count() as u8)
                    .collect()
            })
            .collect();
        (0..n)
            .map(|i| {
                let majority: Vec<bool> = (0..usize::from(SUITS))
                    .map(|s| {
                        counts[i][s] > 0 && (0..n).all(|j| j == i || counts[j][s] < counts[i][s])
                    })
                    .collect();
                let points = (0..usize::from(SUITS))
                    .map(|s| {
                        let c = i32::from(counts[i][s]);
                        if majority[s] {
                            c
                        } else {
                            -c
                        }
                    })
                    .sum();
                RoundScore {
                    counts: counts[i].clone(),
                    majority,
                    added: self.dumps[i].len() as u8,
                    points,
                }
            })
            .collect()
    }

    fn score_round(&mut self) {
        let scores = self.round_scores();
        for i in 0..self.n() {
            let dump = std::mem::take(&mut self.dumps[i]);
            self.won[i].extend(dump);
            self.totals[i] += scores[i].points;
        }
        let best = scores.iter().map(|s| s.points).max().unwrap_or(0);
        self.history.push(scores);
        self.round += 1;
        if self.round >= self.players {
            self.phase = Phase::Over;
            self.turn = None;
            return;
        }
        let last = self.history.last().expect("just pushed");
        let tops: Vec<usize> = (0..self.n()).filter(|&i| last[i].points == best).collect();
        if let [only] = tops[..] {
            self.phase = Phase::ChooseDealer;
            self.turn = Some(Seat(only as u8));
        } else {
            // [B] A tie: the tied player closest clockwise to the dealer
            // deals (❓ the dealer itself counting first).
            let dealer = (0..self.players)
                .map(|k| Seat((self.dealer.0 + k) % self.players))
                .find(|s| tops.contains(&s.index()))
                .expect("a top scorer");
            self.deal(dealer);
        }
    }
}

impl Game for Bookshop {
    type State = State;
    type Action = Action;
    type View = View;
    type Config = Config;

    fn meta() -> GameMeta {
        GameMeta {
            id: "cards-american-bookshop",
            name: "American Bookshop",
            min_players: MIN_PLAYERS,
            max_players: MAX_PLAYERS,
            hidden_info: true,
            clock: true,
        }
    }

    /// ❓ [B] lets the players choose the first dealer: seat 0.
    fn new(config: &Config, players: u8, seed: u64) -> State {
        let n = usize::from(players);
        let mut s = State {
            config: config.clone(),
            seed,
            players,
            round: 0,
            dealer: Seat(0),
            hands: Vec::new(),
            aside: Vec::new(),
            won: Vec::new(),
            dumps: Vec::new(),
            done: Vec::new(),
            trick: Vec::new(),
            leader: Seat(0),
            final_trick: false,
            last_trick: None,
            void: Vec::new(),
            totals: vec![0; n],
            history: Vec::new(),
            phase: Phase::Play,
            turn: None,
        };
        s.deal(Seat(0));
        s
    }

    fn pending(s: &State) -> Pending {
        match s.phase {
            Phase::Dump => Pending(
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
                (Action::Play { card }, Phase::Play)
                    if s.turn == Some(seat) && s.hands[seat.index()].contains(card) =>
                {
                    "Tu dois fournir la couleur du donneur."
                }
                (_, Phase::Play | Phase::ChooseDealer) if s.turn != Some(seat) => {
                    "Ce n'est pas ton tour."
                }
                _ => "Ce coup n'est pas possible maintenant.",
            }));
        }
        match *action {
            Action::Play { card } => s.play(seat, card),
            Action::Add { card } => s.add(seat, card),
            Action::Done => s.finish_dump(seat),
            Action::ChooseDealer { seat: dealer } => s.deal(Seat(dealer)),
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
        let moves = s.moves(seat);
        if moves.contains(&Action::Done) {
            return Some(Action::Done);
        }
        if s.phase == Phase::ChooseDealer {
            return Some(Action::ChooseDealer { seat: seat.0 });
        }
        moves.into_iter().next()
    }
}
