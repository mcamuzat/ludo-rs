//! Nein Nimmt! (John Owen, v1.3): a two-player trick-taker on a 36-card
//! pack whose tricks feed three rows in the manner of 6 nimmt!. Each card
//! taken costs a point, each nine earns three. Rules and their source:
//! RULES.md, where [N] is the rule sheet.

mod determinize;
mod heuristics;
pub mod testing;
mod view;

pub use view::View;

use ludo_core::{Game, GameMeta, Illegal, Outcome, Pending, Seat, Viewer};
use serde::{Deserialize, Serialize};

use crate::deck::{pack_36, shuffled, Card, Rank, Suit};
use crate::standings;

pub struct NeinNimmt;

/// [N] Three rows in the centre.
pub const ROWS: usize = 3;
/// [N] Four strawmen each.
pub const STRAWMEN: usize = 4;
/// [N] Seven cards in hand.
pub const HAND: usize = 7;
/// [N] Fifteen tricks: seven in hand and eight strawman cards each.
pub const TRICKS: u8 = 15;
/// [N] A fourth card busts a row.
pub const ROW_LIMIT: usize = 3;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Config {}

/// [N] A face-down card with a face-up card on it: the face-up one extends
/// its owner's hand, the other is turned up at the end of the turn in which
/// it is uncovered.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Strawman {
    pub up: Option<Card>,
    /// Seen by no one until turned up.
    pub down: Option<Card>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Action {
    /// From the hand or a face-up strawman.
    Play { card: Card },
    /// Where the card being placed goes, when the rules leave a choice.
    Place { row: u8 },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LastTrick {
    pub cards: Vec<(Seat, Card)>,
    pub winner: Seat,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct State {
    pub config: Config,
    /// The deal comes from it: never in a view.
    pub seed: u64,
    pub dealer: Seat,
    pub rows: Vec<Vec<Card>>,
    /// [N] Nines dealt to the centre at setup, out of the game, face up.
    pub nines_out: Vec<Card>,
    /// [N] The undealt cards, out of the game, face down.
    pub unused: Vec<Card>,
    pub hands: Vec<Vec<Card>>,
    pub strawmen: Vec<[Strawman; STRAWMEN]>,
    /// The trick being played, in order.
    pub trick: Vec<(Seat, Card)>,
    /// The cards of the finished trick still to be placed, the loser's
    /// first ([N]); the first one waits for its owner's choice of row.
    pub to_place: Vec<(Seat, Card)>,
    pub last_trick: Option<LastTrick>,
    /// Cards captured from the rows, by seat (public: everyone saw the rows).
    pub captured: Vec<Vec<Card>>,
    /// `void[seat][suit]`: the seat did not follow this suit, so its hand
    /// holds none (public).
    pub void: Vec<[bool; 4]>,
    pub tricks: u8,
    /// `None` once the game is over.
    pub turn: Option<Seat>,
}

/// [N] Nines are worth −3, every other card +1.
pub fn card_points(card: Card) -> i32 {
    if card.rank() == Some(Rank::Nine) {
        -3
    } else {
        1
    }
}

pub fn points(cards: &[Card]) -> i32 {
    cards.iter().map(|&c| card_points(c)).sum()
}

fn suit_index(suit: Suit) -> usize {
    Suit::ALL.iter().position(|&s| s == suit).expect("a suit")
}

fn rank(card: Card) -> Rank {
    card.rank().expect("no joker in the stripped pack")
}

fn other(seat: Seat) -> Seat {
    Seat(1 - seat.0)
}

impl State {
    /// The cards `seat` may play from: its hand and its face-up strawmen.
    pub fn available(&self, seat: Seat) -> Vec<Card> {
        let mut cards = self.hands[seat.index()].clone();
        cards.extend(self.strawmen[seat.index()].iter().filter_map(|s| s.up));
        cards
    }

    /// [N] The rows a card may go to. Above some rightmost card: the rows
    /// whose rightmost card is the closest below it (a choice only when two
    /// tie). Otherwise any row, which it takes.
    pub fn rows_for(&self, card: Card) -> Vec<u8> {
        let r = rank(card);
        let best = self
            .rows
            .iter()
            .filter_map(|row| row.last().map(|&c| rank(c)))
            .filter(|&last| last < r)
            .max();
        (0..ROWS as u8)
            .filter(|&i| match best {
                Some(b) => self.rows[usize::from(i)].last().map(|&c| rank(c)) == Some(b),
                None => true,
            })
            .collect()
    }

    pub fn moves(&self, seat: Seat) -> Vec<Action> {
        if self.turn != Some(seat) {
            return Vec::new();
        }
        if let Some(&(_, card)) = self.to_place.first() {
            return self
                .rows_for(card)
                .into_iter()
                .map(|row| Action::Place { row })
                .collect();
        }
        let available = self.available(seat);
        let led = self.trick.first().map(|&(_, c)| c.suit());
        let follows = |c: &Card| led.is_none_or(|suit| c.suit() == suit);
        let can_follow = available.iter().any(follows);
        available
            .into_iter()
            .filter(|c| !can_follow || follows(c))
            .map(|card| Action::Play { card })
            .collect()
    }

    pub fn points(&self) -> Vec<i32> {
        self.captured.iter().map(|c| points(c)).collect()
    }

    fn play(&mut self, seat: Seat, card: Card) {
        if let Some(&(_, led)) = self.trick.first() {
            if card.suit() != led.suit() {
                let suit = led.suit().expect("a suit");
                self.void[seat.index()][suit_index(suit)] = true;
            }
        }
        let i = seat.index();
        if let Some(at) = self.hands[i].iter().position(|&c| c == card) {
            self.hands[i].remove(at);
        } else if let Some(stack) = self.strawmen[i].iter_mut().find(|s| s.up == Some(card)) {
            // [N] The card uncovered stays face down until the turn ends.
            stack.up = None;
        }
        self.trick.push((seat, card));
        if self.trick.len() < 2 {
            self.turn = Some(other(seat));
            return;
        }
        // [N] The highest rank wins whatever the suit; on equal ranks, the
        // second card.
        let (first, second) = (self.trick[0], self.trick[1]);
        let winner = if rank(second.1) >= rank(first.1) {
            second.0
        } else {
            first.0
        };
        let (loser_card, winner_card) = if winner == second.0 {
            (first, second)
        } else {
            (second, first)
        };
        self.last_trick = Some(LastTrick {
            cards: std::mem::take(&mut self.trick),
            winner,
        });
        self.to_place = vec![loser_card, winner_card];
        self.place_forced();
    }

    /// Places the waiting cards that have one row only; stops at a choice.
    fn place_forced(&mut self) {
        while let Some(&(seat, card)) = self.to_place.first() {
            let rows = self.rows_for(card);
            if rows.len() > 1 {
                self.turn = Some(seat);
                return;
            }
            self.place(rows[0]);
        }
        self.end_turn();
    }

    /// [N] Above the rightmost card, the card is added, a fourth card
    /// taking the three before it; at or below every rightmost card, it
    /// takes the whole row. Either way a taken row restarts with it.
    fn place(&mut self, row: u8) {
        let (seat, card) = self.to_place.remove(0);
        let row = &mut self.rows[usize::from(row)];
        let above = row.last().is_some_and(|&last| rank(last) < rank(card));
        if !above || row.len() >= ROW_LIMIT {
            self.captured[seat.index()].append(row);
        }
        row.push(card);
    }

    /// [N] Uncovered strawmen are turned up; the winner leads, or the game
    /// ends after the fifteenth trick.
    fn end_turn(&mut self) {
        for stacks in &mut self.strawmen {
            for stack in stacks.iter_mut() {
                if stack.up.is_none() {
                    stack.up = stack.down.take();
                }
            }
        }
        self.tricks += 1;
        self.turn = if self.tricks >= TRICKS {
            None
        } else {
            self.last_trick.as_ref().map(|t| t.winner)
        };
    }
}

/// [N] Three rows of one card from the top of the pack, nines set aside
/// until three cards stand; four face-down cards each, a face-up one on
/// each, then seven in hand. The rest is out of the game.
#[allow(clippy::needless_range_loop)] // Dealt one card a seat in turn.
fn deal(seed: u64, dealer: Seat) -> State {
    let mut pack = shuffled(pack_36(), seed).into_iter();
    let mut rows = Vec::new();
    let mut nines_out = Vec::new();
    while rows.len() < ROWS {
        let card = pack.next().expect("enough cards");
        if card.rank() == Some(Rank::Nine) {
            nines_out.push(card);
        } else {
            rows.push(vec![card]);
        }
    }
    let mut strawmen = vec![[Strawman::default(); STRAWMEN]; 2];
    // The non-dealer is dealt first.
    let order = [other(dealer), dealer];
    for k in 0..STRAWMEN {
        for seat in order {
            strawmen[seat.index()][k].down = pack.next();
        }
    }
    for k in 0..STRAWMEN {
        for seat in order {
            strawmen[seat.index()][k].up = pack.next();
        }
    }
    let mut hands = vec![Vec::new(); 2];
    for _ in 0..HAND {
        for seat in order {
            hands[seat.index()].push(pack.next().expect("enough cards"));
        }
    }
    State {
        config: Config::default(),
        seed,
        dealer,
        rows,
        nines_out,
        unused: pack.collect(),
        hands,
        strawmen,
        trick: Vec::new(),
        to_place: Vec::new(),
        last_trick: None,
        captured: vec![Vec::new(); 2],
        void: vec![[false; 4]; 2],
        tricks: 0,
        // [N] The non-dealer leads.
        turn: Some(other(dealer)),
    }
}

impl Game for NeinNimmt {
    type State = State;
    type Action = Action;
    type View = View;
    type Config = Config;

    fn meta() -> GameMeta {
        GameMeta {
            id: "cards-nein-nimmt",
            name: "Nein Nimmt!",
            min_players: 2,
            max_players: 2,
            hidden_info: true,
            clock: true,
        }
    }

    fn check_config(_config: &Config, players: u8) -> Result<(), Illegal> {
        if players != 2 {
            return Err(Illegal::new("Nein Nimmt! se joue à 2 joueurs."));
        }
        Ok(())
    }

    /// ❓ [N] lets the players pick the dealer: seat 1 deals, seat 0 leads.
    fn new(config: &Config, _players: u8, seed: u64) -> State {
        let mut s = deal(seed, Seat(1));
        s.config = config.clone();
        s
    }

    fn pending(s: &State) -> Pending {
        s.turn.map_or_else(Pending::none, Pending::one)
    }

    fn legal_actions(s: &State, seat: Seat) -> Vec<Action> {
        s.moves(seat)
    }

    fn apply(s: &mut State, seat: Seat, action: &Action) -> Result<(), Illegal> {
        if s.turn.is_none() {
            return Err(Illegal::new("La partie est terminée."));
        }
        if s.turn != Some(seat) {
            return Err(Illegal::new("Ce n'est pas ton tour."));
        }
        match *action {
            Action::Play { card } => {
                if !s.to_place.is_empty() {
                    return Err(Illegal::new("Choisis d'abord la rangée de ta carte."));
                }
                if !s.available(seat).contains(&card) {
                    return Err(Illegal::new("Tu n'as pas cette carte."));
                }
                if !s.moves(seat).contains(action) {
                    return Err(Illegal::new("Il faut fournir la couleur demandée."));
                }
                s.play(seat, card);
            }
            Action::Place { row } => {
                if s.to_place.is_empty() {
                    return Err(Illegal::new("Aucune carte à placer."));
                }
                if !s.moves(seat).contains(action) {
                    return Err(Illegal::new(
                        "Ta carte ne peut pas aller dans cette rangée.",
                    ));
                }
                s.place(row);
                s.place_forced();
            }
        }
        Ok(())
    }

    fn view(s: &State, viewer: Viewer) -> View {
        View::of(s, viewer)
    }

    /// [N] The lower score wins; equal scores draw.
    fn outcome(s: &State) -> Option<Outcome> {
        s.turn.is_none().then(|| {
            let negated: Vec<i32> = s.points().iter().map(|p| -p).collect();
            Outcome::Ranked(standings(&negated))
        })
    }

    fn timeout_action(s: &State, seat: Seat) -> Option<Action> {
        s.moves(seat).into_iter().next()
    }
}
