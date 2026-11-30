//! Gachapon Trick (Daniel Newman): a trick-taker where the winner of each
//! trick buys toys from it with the round's money, for sets scored n². 49
//! toy cards, seven colours of seven prices, and a Refund card hidden in the
//! deck. Three rounds. Rules and their source: RULES.md, where [G] is the
//! rulebook.

mod determinize;
mod heuristics;
pub mod testing;
mod view;

pub use view::View;

use ludo_core::{Game, GameMeta, Illegal, Outcome, Pending, Seat, Viewer};
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

use crate::deck::shuffled;
use crate::standings;

pub struct Gachapon;

pub const MIN_PLAYERS: u8 = 2;
pub const MAX_PLAYERS: u8 = 4;
/// [G] Seven colours, seven prices (¥200 to ¥800), seven toys.
pub const SUITS: u8 = 7;
pub const RANKS: u8 = 7;
/// [G] Three rounds.
pub const ROUNDS: u8 = 3;
/// Money is counted in ¥100. [G] The top of the deck costs ¥500.
pub const TOP_PRICE: u32 = 5;
/// [G] ¥0 or ¥100 at the end of one's turn: out of the round.
pub const BROKE: u32 = 1;
/// [G] 5 points for a round without spending.
pub const THRIFT_BONUS: u32 = 5;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Config {}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(tag = "kind")]
pub enum Card {
    /// `rank` 0 to 6: ¥200 to ¥800.
    Toy { suit: u8, rank: u8 },
    /// [G] Shuffled into the deck; bought blind, it trades one toy of its
    /// holder's collection for its price.
    Refund,
}

impl Card {
    /// In ¥100.
    pub fn price(self) -> u32 {
        match self {
            Card::Toy { rank, .. } => 2 + u32::from(rank),
            Card::Refund => 0,
        }
    }

    pub fn suit(self) -> Option<u8> {
        match self {
            Card::Toy { suit, .. } => Some(suit),
            Card::Refund => None,
        }
    }

    pub fn toy(self) -> Option<u8> {
        match self {
            Card::Toy { suit, rank } => Some(toy(suit, rank)),
            Card::Refund => None,
        }
    }
}

/// [G] The deck chart: each toy once per colour and once per price, the
/// toys shifting one column per colour. Toys, in the chart's first row
/// from ¥800: 0 boar, 1 frog, 2 moai, 3 cat, 4 motorbike, 5 ghost,
/// 6 robot; colours from the top: red, green, blue, yellow, cyan, magenta,
/// grey.
pub fn toy(suit: u8, rank: u8) -> u8 {
    let column = RANKS - 1 - rank;
    (column + SUITS - suit) % SUITS
}

pub fn toys() -> Vec<Card> {
    (0..SUITS)
        .flat_map(|suit| (0..RANKS).map(move |rank| Card::Toy { suit, rank }))
        .collect()
}

/// [G] n toys of a kind score n².
pub fn set_points(collection: &[Card]) -> u32 {
    let mut count = [0u32; SUITS as usize];
    for c in collection {
        if let Some(t) = c.toy() {
            count[usize::from(t)] += 1;
        }
    }
    count.iter().map(|n| n * n).sum()
}

/// [G] ¥5000 each, ¥8000 at two players. In ¥100.
pub fn starting_money(players: u8) -> u32 {
    if players == 2 {
        80
    } else {
        50
    }
}

/// [G] Ten cards each, twelve at three players.
pub fn hand_size(players: u8) -> usize {
    if players == 3 {
        12
    } else {
        10
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Action {
    Play {
        card: Card,
    },
    /// A card of the trick (or, last one standing, of one's hand).
    Buy {
        card: Card,
    },
    /// [G] The top of the deck, for ¥500, once per trick.
    BuyTop,
    Done,
    /// [G] Discards the Refund card and this toy of one's collection for
    /// its price.
    Refund {
        card: Card,
    },
    /// At the end of the round, keeps the Refund card unused.
    Keep,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Phase {
    Play,
    /// `last`: the only player left buys from its own hand ([G]), all
    /// optional.
    Buy {
        last: bool,
        bought: u8,
        top: bool,
    },
    /// The holders of an unused Refund card decide, one after the other.
    Refunds,
    Over,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LastTrick {
    pub cards: Vec<(Seat, Card)>,
    /// Who bought (after any transfer); `None` when no one could.
    pub buyer: Option<Seat>,
    pub bought: Vec<Card>,
    /// The card drawn from the top of the deck, if bought.
    pub top: Option<Card>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundScore {
    pub sets: u32,
    pub money: u32,
    pub bonus: u32,
    pub total: u32,
    /// Left at the end of the round, in ¥100 (breaks the final tie).
    pub left: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct State {
    pub config: Config,
    /// The deals come from it: never in a view.
    pub seed: u64,
    pub players: u8,
    /// From 0.
    pub round: u8,
    pub totals: Vec<u32>,
    pub history: Vec<Vec<RoundScore>>,
    /// In ¥100, public.
    pub money: Vec<u32>,
    pub spent: Vec<bool>,
    pub active: Vec<bool>,
    pub hands: Vec<Vec<Card>>,
    /// [G] At two players, each one's draw pile (seen by no one).
    pub piles: Vec<Vec<Card>>,
    /// Top last; seen by no one.
    pub deck: Vec<Card>,
    /// Hands discarded face down by players out of the round.
    pub discarded: Vec<Card>,
    pub collections: Vec<Vec<Card>>,
    /// Holds the unused Refund card (public: bought cards are shown).
    pub refund: Vec<bool>,
    pub trick: Vec<(Seat, Card)>,
    /// Cards still for sale in the buying phase.
    pub offer: Vec<Card>,
    /// `void[seat][suit]`: failed to follow a colour already played.
    pub void: Vec<[bool; SUITS as usize]>,
    /// Who led the current trick.
    pub leader: Seat,
    pub tricks_played: u8,
    pub phase: Phase,
    /// `None` once the game is over.
    pub turn: Option<Seat>,
    pub last_trick: Option<LastTrick>,
}

impl State {
    fn n(&self) -> usize {
        usize::from(self.players)
    }

    /// The next seat clockwise after `seat` still in the round.
    fn next_active(&self, seat: Seat) -> Seat {
        let n = self.players;
        (1..=n)
            .map(|k| Seat((seat.0 + k) % n))
            .find(|s| self.active[s.index()])
            .unwrap_or(seat)
    }

    fn active_count(&self) -> usize {
        self.active.iter().filter(|&&a| a).count()
    }

    /// [G] Four cards at two players; otherwise one per player in.
    fn trick_size(&self) -> usize {
        if self.players == 2 {
            4
        } else {
            self.active_count()
        }
    }

    /// [G] The lead is free; then a card of a colour already in the trick
    /// if one can.
    pub fn playable(&self, seat: Seat) -> Vec<Card> {
        let hand = &self.hands[seat.index()];
        let follows = |c: &Card| self.trick.iter().any(|(_, t)| t.suit() == c.suit());
        if hand.iter().any(follows) {
            hand.iter().copied().filter(follows).collect()
        } else {
            hand.clone()
        }
    }

    fn refunds(&self, seat: Seat) -> Vec<Action> {
        if !self.refund[seat.index()] {
            return Vec::new();
        }
        self.collections[seat.index()]
            .iter()
            .map(|&card| Action::Refund { card })
            .collect()
    }

    pub fn moves(&self, seat: Seat) -> Vec<Action> {
        if self.turn != Some(seat) {
            return Vec::new();
        }
        let i = seat.index();
        let mut out: Vec<Action> = match self.phase {
            Phase::Over => return Vec::new(),
            Phase::Play => self
                .playable(seat)
                .into_iter()
                .map(|card| Action::Play { card })
                .collect(),
            Phase::Buy { last, bought, top } => {
                let mut out: Vec<Action> = self
                    .offer
                    .iter()
                    .filter(|c| c.price() <= self.money[i])
                    .map(|&card| Action::Buy { card })
                    .collect();
                // The compulsory card of the trick must stay affordable.
                let reserve = if last || bought > 0 {
                    0
                } else {
                    self.offer.iter().map(|c| c.price()).min().unwrap_or(0)
                };
                if !top && !self.deck.is_empty() && self.money[i] >= TOP_PRICE + reserve {
                    out.push(Action::BuyTop);
                }
                if last || bought > 0 {
                    out.push(Action::Done);
                }
                out
            }
            Phase::Refunds => vec![Action::Keep],
        };
        out.extend(self.refunds(seat));
        out
    }

    /// [G] The trick's cards from the winner down: the most represented
    /// colour first (on a tie for it, every tied colour), higher rank
    /// first, the later card first on equal rank. The win passes down this
    /// order to the first player who can afford a card. ❓ After the
    /// winning colour, the other cards follow by rank.
    pub fn trick_order(trick: &[(Seat, Card)]) -> Vec<(Seat, Card)> {
        let mut count = [0usize; SUITS as usize];
        for (_, c) in trick {
            if let Some(s) = c.suit() {
                count[usize::from(s)] += 1;
            }
        }
        let most = count.iter().copied().max().unwrap_or(0);
        let mut order: Vec<(usize, Seat, Card)> = trick
            .iter()
            .enumerate()
            .map(|(k, &(s, c))| (k, s, c))
            .collect();
        order.sort_by_key(|&(k, _, c)| {
            let leading = c.suit().is_some_and(|s| count[usize::from(s)] == most);
            std::cmp::Reverse((leading, c.price(), k))
        });
        order.into_iter().map(|(_, s, c)| (s, c)).collect()
    }

    fn play(&mut self, seat: Seat, card: Card) {
        let i = seat.index();
        if !self.trick.is_empty() && !self.trick.iter().any(|(_, t)| t.suit() == card.suit()) {
            for (_, t) in &self.trick {
                if let Some(s) = t.suit() {
                    self.void[i][usize::from(s)] = true;
                }
            }
        }
        if let Some(at) = self.hands[i].iter().position(|&c| c == card) {
            self.hands[i].remove(at);
        }
        self.trick.push((seat, card));
        if self.trick.len() < self.trick_size() {
            self.turn = Some(if self.players == 2 {
                Seat(1 - seat.0)
            } else {
                self.next_active(seat)
            });
            return;
        }
        let order = State::trick_order(&self.trick);
        let cheapest = self.trick.iter().map(|(_, c)| c.price()).min().unwrap_or(0);
        let buyer = order
            .iter()
            .map(|&(s, _)| s)
            .find(|s| self.money[s.index()] >= cheapest);
        self.last_trick = Some(LastTrick {
            cards: self.trick.clone(),
            buyer,
            bought: Vec::new(),
            top: None,
        });
        match buyer {
            Some(b) => {
                self.offer = self.trick.iter().map(|&(_, c)| c).collect();
                self.phase = Phase::Buy {
                    last: false,
                    bought: 0,
                    top: false,
                };
                self.turn = Some(b);
            }
            // ❓ No one can afford a card: the trick is discarded and its
            // winner leads.
            None => self.end_trick(order[0].0),
        }
    }

    fn buy(&mut self, seat: Seat, card: Card) {
        let i = seat.index();
        if let Some(at) = self.offer.iter().position(|&c| c == card) {
            self.offer.remove(at);
        }
        self.money[i] -= card.price();
        self.spent[i] = true;
        self.collections[i].push(card);
        if let Some(t) = &mut self.last_trick {
            t.bought.push(card);
        }
        if let Phase::Buy { bought, .. } = &mut self.phase {
            *bought += 1;
        }
    }

    fn buy_top(&mut self, seat: Seat) {
        let i = seat.index();
        let card = self.deck.pop().expect("a deck");
        self.money[i] -= TOP_PRICE;
        self.spent[i] = true;
        match card {
            Card::Refund => self.refund[i] = true,
            toy => self.collections[i].push(toy),
        }
        if let Some(t) = &mut self.last_trick {
            t.top = Some(card);
        }
        if let Phase::Buy { top, .. } = &mut self.phase {
            *top = true;
        }
    }

    fn refund(&mut self, seat: Seat, card: Card) {
        let i = seat.index();
        if let Some(at) = self.collections[i].iter().position(|&c| c == card) {
            self.collections[i].remove(at);
        }
        self.money[i] += card.price();
        self.refund[i] = false;
    }

    fn done(&mut self, seat: Seat) {
        let last = matches!(self.phase, Phase::Buy { last: true, .. });
        self.offer.clear();
        if last {
            self.end_round();
            return;
        }
        let i = seat.index();
        // [G] Broke at the end of one's turn: out, hand discarded.
        if self.money[i] <= BROKE {
            self.go_out(seat);
        }
        self.end_trick(seat);
    }

    fn go_out(&mut self, seat: Seat) {
        let i = seat.index();
        self.active[i] = false;
        let mut hand = std::mem::take(&mut self.hands[i]);
        self.discarded.append(&mut hand);
        let mut pile = std::mem::take(&mut self.piles[i]);
        self.discarded.append(&mut pile);
    }

    /// The next trick, the last player's purchase, or the end of the round.
    fn end_trick(&mut self, winner: Seat) {
        self.trick.clear();
        self.tricks_played += 1;
        // [G] Two players draw two each from their own pile.
        if self.players == 2 {
            for i in 0..2 {
                for _ in 0..2 {
                    if let Some(c) = self.piles[i].pop() {
                        self.hands[i].push(c);
                    }
                }
                sort_hand(&mut self.hands[i]);
            }
        }
        if self.active_count() <= 1 {
            // [G] The only player left may buy from its hand, and the top
            // of the deck.
            if let Some(last) = (0..self.players).map(Seat).find(|s| self.active[s.index()]) {
                self.offer = std::mem::take(&mut self.hands[last.index()]);
                self.phase = Phase::Buy {
                    last: true,
                    bought: 0,
                    top: false,
                };
                self.turn = Some(last);
                return;
            }
            self.end_round();
            return;
        }
        if (0..self.n()).all(|i| !self.active[i] || self.hands[i].is_empty()) {
            self.end_round();
            return;
        }
        // [G] At two players the lead alternates; otherwise the winner
        // leads, or the next player in if the winner is out.
        let leader = if self.players == 2 {
            Seat(1 - self.leader.0)
        } else if self.active[winner.index()] {
            winner
        } else {
            self.next_active(winner)
        };
        self.leader = leader;
        self.phase = Phase::Play;
        self.turn = Some(leader);
    }

    fn refund_holders_from(&self, from: usize) -> Option<Seat> {
        (from..self.n())
            .find(|&i| self.refund[i] && !self.collections[i].is_empty())
            .map(|i| Seat(i as u8))
    }

    fn end_round(&mut self) {
        self.trick.clear();
        self.offer.clear();
        match self.refund_holders_from(0) {
            Some(seat) => {
                self.phase = Phase::Refunds;
                self.turn = Some(seat);
            }
            None => self.score_round(),
        }
    }

    fn next_refund(&mut self, seat: Seat) {
        match self.refund_holders_from(seat.index() + 1) {
            Some(next) => self.turn = Some(next),
            None => self.score_round(),
        }
    }

    /// [G] Sets n², a point per ¥200 left, 5 for spending nothing.
    fn score_round(&mut self) {
        let scores: Vec<RoundScore> = (0..self.n())
            .map(|i| {
                let sets = set_points(&self.collections[i]);
                let money = self.money[i] / 2;
                let bonus = if self.spent[i] { 0 } else { THRIFT_BONUS };
                RoundScore {
                    sets,
                    money,
                    bonus,
                    total: sets + money + bonus,
                    left: self.money[i],
                }
            })
            .collect();
        for (t, s) in self.totals.iter_mut().zip(&scores) {
            *t += s.total;
        }
        self.history.push(scores);
        self.round += 1;
        if self.round >= ROUNDS {
            self.phase = Phase::Over;
            self.turn = None;
            return;
        }
        // [G] The most points lead; a tie is settled by rock-paper-scissors
        // (here, at random from the seed).
        let best = self.totals.iter().copied().max().unwrap_or(0);
        let tied: Vec<u8> = (0..self.players)
            .filter(|&i| self.totals[usize::from(i)] == best)
            .collect();
        let mut rng = ChaCha8Rng::seed_from_u64(self.round_seed() ^ 0x5bd1_e995);
        let pick = rng.gen_range(0..tied.len() as u32) as usize;
        self.deal(Seat(tied[pick]));
    }

    fn round_seed(&self) -> u64 {
        self.seed ^ u64::from(self.round).wrapping_mul(0x9E37_79B9_7F4A_7C15)
    }

    /// [G] Hands dealt, the Refund card shuffled into the rest; two players
    /// also get a draw pile of ten each.
    fn deal(&mut self, leader: Seat) {
        let n = self.n();
        let size = hand_size(self.players);
        let mut pack = shuffled(toys(), self.round_seed());
        self.hands = (0..n)
            .map(|_| {
                let mut h = pack.split_off(pack.len() - size);
                sort_hand(&mut h);
                h
            })
            .collect();
        self.piles = if self.players == 2 {
            (0..n).map(|_| pack.split_off(pack.len() - size)).collect()
        } else {
            vec![Vec::new(); n]
        };
        pack.push(Card::Refund);
        self.deck = shuffled(pack, self.round_seed().rotate_left(17));
        self.discarded.clear();
        self.money = vec![starting_money(self.players); n];
        self.spent = vec![false; n];
        self.active = vec![true; n];
        self.collections = vec![Vec::new(); n];
        self.refund = vec![false; n];
        self.trick.clear();
        self.offer.clear();
        self.void = vec![[false; SUITS as usize]; n];
        self.leader = leader;
        self.tricks_played = 0;
        self.phase = Phase::Play;
        self.turn = Some(leader);
        self.last_trick = None;
    }
}

pub fn sort_hand(hand: &mut [Card]) {
    hand.sort_unstable();
}

impl Game for Gachapon {
    type State = State;
    type Action = Action;
    type View = View;
    type Config = Config;

    fn meta() -> GameMeta {
        GameMeta {
            id: "cards-gachapon-trick",
            name: "Gachapon Trick",
            min_players: MIN_PLAYERS,
            max_players: MAX_PLAYERS,
            hidden_info: true,
            clock: true,
        }
    }

    /// ❓ [G] does not say who leads the first round: seat 0.
    fn new(config: &Config, players: u8, seed: u64) -> State {
        let n = usize::from(players);
        let mut s = State {
            config: config.clone(),
            seed,
            players,
            round: 0,
            totals: vec![0; n],
            history: Vec::new(),
            money: Vec::new(),
            spent: Vec::new(),
            active: Vec::new(),
            hands: Vec::new(),
            piles: Vec::new(),
            deck: Vec::new(),
            discarded: Vec::new(),
            collections: Vec::new(),
            refund: Vec::new(),
            trick: Vec::new(),
            offer: Vec::new(),
            void: Vec::new(),
            leader: Seat(0),
            tricks_played: 0,
            phase: Phase::Play,
            turn: None,
            last_trick: None,
        };
        s.deal(Seat(0));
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
            return Err(Illegal::new(match (action, s.phase) {
                (Action::Play { .. }, Phase::Play) => {
                    "Joue une couleur déjà posée dans le pli si tu en as."
                }
                (Action::Buy { .. } | Action::BuyTop, Phase::Buy { .. }) => {
                    "Tu ne peux pas acheter cette carte."
                }
                (Action::Done, Phase::Buy { .. }) => "Achète au moins une carte du pli.",
                (Action::Refund { .. }, _) => "Tu ne peux pas te faire rembourser ce jouet.",
                _ => "Ce coup n'est pas possible maintenant.",
            }));
        }
        match *action {
            Action::Play { card } => s.play(seat, card),
            Action::Buy { card } => s.buy(seat, card),
            Action::BuyTop => s.buy_top(seat),
            Action::Done => s.done(seat),
            Action::Refund { card } => {
                s.refund(seat, card);
                if s.phase == Phase::Refunds {
                    s.next_refund(seat);
                }
            }
            Action::Keep => {
                s.refund[seat.index()] = false;
                s.next_refund(seat);
            }
        }
        Ok(())
    }

    fn view(s: &State, viewer: Viewer) -> View {
        View::of(s, viewer)
    }

    /// [G] The most points; on a tie, the most money left.
    fn outcome(s: &State) -> Option<Outcome> {
        (s.phase == Phase::Over).then(|| {
            let left = s
                .history
                .last()
                .map(|r| r.iter().map(|x| x.left).collect::<Vec<_>>());
            let keys: Vec<(u32, u32)> = (0..s.n())
                .map(|i| (s.totals[i], left.as_ref().map_or(0, |l| l[i])))
                .collect();
            Outcome::Ranked(standings(&keys))
        })
    }

    fn timeout_action(s: &State, seat: Seat) -> Option<Action> {
        let moves = s.moves(seat);
        for wanted in [Action::Done, Action::Keep] {
            if moves.contains(&wanted) {
                return Some(wanted);
            }
        }
        moves
            .into_iter()
            .find(|a| !matches!(a, Action::Refund { .. } | Action::BuyTop))
    }
}
