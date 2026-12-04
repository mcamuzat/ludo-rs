//! Bargain Hunter (Uwe Rosenberg, Valley Games 2010): a trick-taking game
//! where every player hunts one item (a number): the tricks one wins give
//! points for the cards of that item and junk for all the others, and the
//! Spring Cleaning at the end of a round turns junk back into points.
//! Rules and their sources: RULES.md, where [R] is the rulebook.

mod determinize;
mod heuristics;
pub mod testing;
mod view;

pub use view::{BargainView, CleanOption, LastTrickView, PlayView, View};

use std::fmt;

use ludo_core::{Game, GameMeta, Illegal, Outcome, Pending, Seat, Viewer};
use serde::{Deserialize, Serialize};

use crate::deck::shuffled;
use crate::standings;

pub struct BargainHunter;

pub const MIN_PLAYERS: u8 = 3;
pub const MAX_PLAYERS: u8 = 4;
/// [R] Cards dealt to each player in a round.
pub const HAND: usize = 8;
/// [R] Items are numbered 1 to 9.
pub const ITEMS: u8 = 9;
/// Spring Cleanings kept for the table to read.
pub const RECENT: usize = 8;

/// No option: the rule has none.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Color {
    Red,
    Blue,
    Green,
    Yellow,
    Violet,
    Gray,
}

impl Color {
    pub const ALL: [Color; 6] = [
        Color::Red,
        Color::Blue,
        Color::Green,
        Color::Yellow,
        Color::Violet,
        Color::Gray,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    /// The letter of the short names (`r5`).
    pub fn letter(self) -> char {
        ['r', 'b', 'g', 'y', 'v', 'x'][self.index()]
    }
}

/// An item (a color and a number 1 to 9; two of each in the deck) or an
/// Irresistible Offer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Card {
    Item { color: Color, number: u8 },
    Offer,
}

impl Card {
    pub fn number(self) -> Option<u8> {
        match self {
            Card::Item { number, .. } => Some(number),
            Card::Offer => None,
        }
    }

    pub fn color(self) -> Option<Color> {
        match self {
            Card::Item { color, .. } => Some(color),
            Card::Offer => None,
        }
    }
}

impl fmt::Display for Card {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Card::Item { color, number } => write!(f, "{}{number}", color.letter()),
            Card::Offer => write!(f, "Offre"),
        }
    }
}

/// [R] The 110 cards: 6 colors of 1 to 9 twice, and 2 Offers.
pub fn deck() -> Vec<Card> {
    let mut cards = Vec::with_capacity(110);
    for color in Color::ALL {
        for number in 1..=ITEMS {
            cards.push(Card::Item { color, number });
            cards.push(Card::Item { color, number });
        }
    }
    cards.extend([Card::Offer, Card::Offer]);
    cards
}

/// [R] Rounds in a game.
pub fn rounds(players: u8) -> u32 {
    if players == 3 {
        6
    } else {
        4
    }
}

/// [R] Cards of an item that must go to the trash in a Spring Cleaning.
pub fn min_trash(players: u8) -> usize {
    if players == 3 {
        3
    } else {
        2
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Action {
    /// [R] The first round: the item one hunts (a card of one's hand).
    Bargain(Card),
    /// A card of the trick with what has to be declared: whether its color
    /// is trump (a card of another color than the one led, while no trump
    /// is declared) and whether it is higher than its twin in the trick.
    Play {
        card: Card,
        trump: Option<bool>,
        higher: Option<bool>,
    },
    /// Spring Cleaning: empty one item of the Junk Pile.
    Clean(u8),
    /// Spring Cleaning: do nothing.
    Skip,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Played {
    pub seat: Seat,
    pub card: Card,
    /// What the player declared: was the color of the card trump?
    pub trump: Option<bool>,
    /// What the player declared: higher than the twin card of the trick?
    pub higher: Option<bool>,
}

/// The last trick, for the table to read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LastTrick {
    pub plays: Vec<Played>,
    pub winner: Seat,
    /// Cards that went to the Bargain Pile of the winner.
    pub kept: usize,
    pub lead: Option<Color>,
    pub trump: Option<Color>,
}

/// What a Spring Cleaning did.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cleaned {
    pub seat: Seat,
    /// `None`: the player passed.
    pub item: Option<u8>,
    pub trashed: u8,
    /// Cards put on the Bargain Pile.
    pub added: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Phase {
    /// [R] The first round: everyone chooses the item to hunt.
    Bargain,
    Trick,
    Cleaning,
    Over,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct State {
    pub config: Config,
    pub players: u8,
    /// Every shuffle comes from it: never in a view.
    pub seed: u64,
    /// From 0.
    pub round: u32,
    pub dealer: Seat,
    pub phase: Phase,
    pub hands: Vec<Vec<Card>>,
    /// The cards not dealt yet (the top is the last).
    pub stock: Vec<Card>,
    pub trash: Vec<Card>,
    /// [R] Face up, bottom first: the top card gives the item hunted.
    pub bargain: Vec<Vec<Card>>,
    /// [R] Face down.
    pub junk: Vec<Vec<Card>>,
    pub leader: Seat,
    pub trick: Vec<Played>,
    /// The color of the first item played in the trick.
    pub lead: Option<Color>,
    pub trump: Option<Color>,
    pub last_trick: Option<LastTrick>,
    /// [R] A seat known to lack a color in this round.
    pub void: Vec<[bool; 6]>,
    /// This round's Spring Cleaning (or the last one, twice) goes on.
    pub clean_start: Seat,
    pub clean_step: u32,
    pub clean_passes: u32,
    /// The Spring Cleaning of this round ends the game.
    pub final_round: bool,
    pub recent: Vec<Cleaned>,
}

impl State {
    pub fn n(&self) -> usize {
        usize::from(self.players)
    }

    /// [R] The item `seat` hunts: the number of the top of its Bargain Pile.
    pub fn item(&self, seat: Seat) -> Option<u8> {
        self.bargain[seat.index()].last().and_then(|c| c.number())
    }

    /// [R] The winner of `plays`: the last Offer, else the highest trump,
    /// else the highest card of the color led. Of two identical cards the
    /// second one played has declared which is higher. An index in `plays`.
    pub fn judge(plays: &[Played], lead: Option<Color>, trump: Option<Color>) -> Option<usize> {
        plays
            .iter()
            .enumerate()
            .filter_map(|(k, p)| {
                let key = match p.card {
                    Card::Offer => (3u8, k as u8, 0i8),
                    Card::Item { color, number } => {
                        let tier = if Some(color) == trump {
                            2
                        } else if Some(color) == lead {
                            1
                        } else {
                            return None;
                        };
                        let tie = match p.higher {
                            Some(true) => 1,
                            Some(false) => -1,
                            None => 0,
                        };
                        (tier, number, tie)
                    }
                };
                Some((key, k))
            })
            .max()
            .map(|(_, k)| k)
    }

    /// Who wins the trick as it stands.
    pub fn winning(&self) -> Option<Seat> {
        Self::judge(&self.trick, self.lead, self.trump).map(|k| self.trick[k].seat)
    }

    /// The seat to act now (None once over).
    pub fn to_act(&self) -> Option<Seat> {
        let n = self.players;
        match self.phase {
            Phase::Bargain => {
                let done = self.bargain.iter().filter(|b| !b.is_empty()).count() as u8;
                Some(Seat((self.leader.0 + done) % n))
            }
            Phase::Trick => Some(Seat((self.leader.0 + self.trick.len() as u8) % n)),
            Phase::Cleaning => Some(Seat(
                ((u32::from(self.clean_start.0) + self.clean_step) % u32::from(n)) as u8,
            )),
            Phase::Over => None,
        }
    }

    /// [R] The cards `seat` may play (distinct): the color led if it has one
    /// (an Offer is always allowed).
    pub fn playable(&self, seat: Seat) -> Vec<Card> {
        let hand = &self.hands[seat.index()];
        let mut out: Vec<Card> = match self.lead {
            Some(lead) if hand.iter().any(|c| c.color() == Some(lead)) => hand
                .iter()
                .copied()
                .filter(|c| c.color() == Some(lead) || *c == Card::Offer)
                .collect(),
            _ => hand.clone(),
        };
        out.sort_unstable();
        out.dedup();
        out
    }

    /// The declarations a play of `card` has to make: the trump color is
    /// declared by whoever plays another color than the one led while no
    /// trump is declared; a card equal to one of the trick says whether it
    /// is higher.
    pub fn declarations(&self, card: Card) -> Vec<(Option<bool>, Option<bool>)> {
        let Card::Item { color, .. } = card else {
            return vec![(None, None)];
        };
        let trumps: &[Option<bool>] =
            if self.lead.is_some_and(|l| l != color) && self.trump.is_none() {
                &[Some(false), Some(true)]
            } else {
                &[None]
            };
        let highers: &[Option<bool>] = if self.trick.iter().any(|p| p.card == card) {
            &[Some(false), Some(true)]
        } else {
            &[None]
        };
        trumps
            .iter()
            .flat_map(|&t| highers.iter().map(move |&h| (t, h)))
            .collect()
    }

    /// [R] Spring Cleaning: the items of the Junk Pile of `seat` as
    /// (number, cards, cards to the trash, cards to the Bargain Pile).
    pub fn clean_options(&self, seat: Seat) -> Vec<(u8, usize, usize, usize)> {
        let junk = &self.junk[seat.index()];
        (1..=ITEMS)
            .filter_map(|number| {
                let count = junk.iter().filter(|c| c.number() == Some(number)).count();
                (count > 0).then(|| {
                    let trashed = count.min(min_trash(self.players));
                    (number, count, trashed, count - trashed)
                })
            })
            .collect()
    }

    pub fn moves(&self, seat: Seat) -> Vec<Action> {
        if self.to_act() != Some(seat) {
            return Vec::new();
        }
        let i = seat.index();
        match self.phase {
            Phase::Bargain => {
                let mut items: Vec<Card> = self.hands[i]
                    .iter()
                    .copied()
                    .filter(|c| *c != Card::Offer)
                    .collect();
                items.sort_unstable();
                items.dedup();
                items.into_iter().map(Action::Bargain).collect()
            }
            Phase::Trick => self
                .playable(seat)
                .into_iter()
                .flat_map(|card| {
                    self.declarations(card)
                        .into_iter()
                        .map(move |(trump, higher)| Action::Play {
                            card,
                            trump,
                            higher,
                        })
                })
                .collect(),
            Phase::Cleaning => std::iter::once(Action::Skip)
                .chain(
                    self.clean_options(seat)
                        .into_iter()
                        .map(|(number, ..)| Action::Clean(number)),
                )
                .collect(),
            Phase::Over => Vec::new(),
        }
    }

    /// [R] +1 per card of the Bargain Pile, -1 per card of the Junk Pile.
    pub fn score(&self, seat: Seat) -> i32 {
        self.bargain[seat.index()].len() as i32 - self.junk[seat.index()].len() as i32
    }

    /// Score and, to break a tie, the opposite of the Junk Pile size.
    pub fn seat_scores(&self) -> Vec<(i32, i32)> {
        (0..self.players)
            .map(|x| {
                let seat = Seat(x);
                (self.score(seat), -(self.junk[seat.index()].len() as i32))
            })
            .collect()
    }

    fn note(&mut self, c: Cleaned) {
        self.recent.push(c);
        if self.recent.len() > RECENT {
            self.recent.remove(0);
        }
    }

    /// [R] Shuffles the trash under the stock and deals 8 cards each (as
    /// many as possible, the same number to all, when there are too few).
    fn start_round(&mut self) {
        let n = self.n();
        if self.round == 0 {
            self.stock = shuffled(deck(), self.seed);
        } else {
            let trash = std::mem::take(&mut self.trash);
            let mut under = shuffled(
                trash,
                self.seed ^ u64::from(self.round).wrapping_mul(0x9E37_79B9_7F4A_7C15),
            );
            under.append(&mut self.stock);
            self.stock = under;
        }
        let per = HAND.min(self.stock.len() / n);
        let mut hands = vec![Vec::new(); n];
        for _ in 0..per {
            for hand in hands.iter_mut() {
                hand.push(self.stock.pop().expect("enough cards"));
            }
        }
        for h in hands.iter_mut() {
            h.sort_unstable();
        }
        self.hands = hands;
        self.trick.clear();
        self.lead = None;
        self.trump = None;
        self.last_trick = None;
        self.void = vec![[false; 6]; n];
        self.leader = Seat((self.dealer.0 + 1) % self.players);
        self.final_round = self.round + 1 >= rounds(self.players) || per == 0;
        if self.round == 0 {
            self.phase = Phase::Bargain;
        } else if per == 0 {
            self.begin_cleaning(self.leader);
        } else {
            self.phase = Phase::Trick;
        }
    }

    /// [R] The Spring Cleaning starts with the winner of the last trick;
    /// at the end of the game everyone cleans twice.
    fn begin_cleaning(&mut self, start: Seat) {
        self.phase = Phase::Cleaning;
        self.clean_start = start;
        self.clean_step = 0;
        self.clean_passes = if self.final_round { 2 } else { 1 };
    }

    /// [R] The trick is complete: the winner keeps the cards of its item on
    /// its Bargain Pile and the others go face down to its Junk Pile.
    fn finish_trick(&mut self) {
        let k = Self::judge(&self.trick, self.lead, self.trump).expect("a winner");
        let winner = self.trick[k].seat;
        let w = winner.index();
        let item = self.item(winner);
        let plays = std::mem::take(&mut self.trick);
        let mut kept = 0;
        for p in &plays {
            if p.card.number().is_some() && p.card.number() == item {
                self.bargain[w].push(p.card);
                kept += 1;
            } else {
                self.junk[w].push(p.card);
            }
        }
        self.last_trick = Some(LastTrick {
            plays,
            winner,
            kept,
            lead: self.lead,
            trump: self.trump,
        });
        self.lead = None;
        self.trump = None;
        self.leader = winner;
        if self.hands.iter().all(Vec::is_empty) {
            self.begin_cleaning(winner);
        }
    }

    /// [R] Empties one item of `seat`'s Junk Pile: the minimum goes to the
    /// trash, the rest to its Bargain Pile (which then hunts the item).
    fn clean(&mut self, seat: Seat, number: u8) {
        let i = seat.index();
        let (_, _, trashed, added) = self
            .clean_options(seat)
            .into_iter()
            .find(|o| o.0 == number)
            .expect("a legal item");
        let (mut taken, kept): (Vec<Card>, Vec<Card>) = self.junk[i]
            .iter()
            .partition(|c| c.number() == Some(number));
        self.junk[i] = kept;
        let rest = taken.split_off(trashed);
        self.trash.extend(taken);
        self.bargain[i].extend(rest);
        self.note(Cleaned {
            seat,
            item: Some(number),
            trashed: trashed as u8,
            added: added as u8,
        });
    }

    fn end_cleaning(&mut self) {
        if self.final_round {
            self.phase = Phase::Over;
            return;
        }
        self.round += 1;
        self.dealer = Seat((self.dealer.0 + 1) % self.players);
        self.start_round();
    }
}

impl Game for BargainHunter {
    type State = State;
    type Action = Action;
    type View = View;
    type Config = Config;

    fn meta() -> GameMeta {
        GameMeta {
            id: "cards-bargain-hunter",
            name: "Bargain Hunter",
            min_players: MIN_PLAYERS,
            max_players: MAX_PLAYERS,
            hidden_info: true,
            clock: true,
        }
    }

    fn new(config: &Config, players: u8, seed: u64) -> State {
        let n = usize::from(players);
        let mut s = State {
            config: config.clone(),
            players,
            seed,
            round: 0,
            // ❓ The first dealer is the last seat: seat 0 chooses its item
            // first and leads.
            dealer: Seat(players - 1),
            phase: Phase::Bargain,
            hands: Vec::new(),
            stock: Vec::new(),
            trash: Vec::new(),
            bargain: vec![Vec::new(); n],
            junk: vec![Vec::new(); n],
            leader: Seat(0),
            trick: Vec::new(),
            lead: None,
            trump: None,
            last_trick: None,
            void: Vec::new(),
            clean_start: Seat(0),
            clean_step: 0,
            clean_passes: 1,
            final_round: false,
            recent: Vec::new(),
        };
        s.start_round();
        s
    }

    fn pending(s: &State) -> Pending {
        s.to_act().map_or_else(Pending::none, Pending::one)
    }

    fn legal_actions(s: &State, seat: Seat) -> Vec<Action> {
        if seat.index() >= s.hands.len() {
            return Vec::new();
        }
        s.moves(seat)
    }

    fn apply(s: &mut State, seat: Seat, action: &Action) -> Result<(), Illegal> {
        if s.phase == Phase::Over {
            return Err(Illegal::new("La partie est terminée."));
        }
        if s.to_act() != Some(seat) {
            return Err(Illegal::new("Ce n'est pas ton tour."));
        }
        let i = seat.index();
        match (s.phase, action) {
            (Phase::Bargain, Action::Bargain(card)) => {
                if *card == Card::Offer || !s.hands[i].contains(card) {
                    return Err(Illegal::new("Choisis un objet de ta main."));
                }
                let at = s.hands[i].iter().position(|c| c == card).expect("held");
                s.hands[i].remove(at);
                s.bargain[i].push(*card);
                if s.bargain.iter().all(|b| !b.is_empty()) {
                    s.phase = Phase::Trick;
                    if s.hands.iter().all(Vec::is_empty) {
                        s.begin_cleaning(s.leader);
                    }
                }
            }
            (
                Phase::Trick,
                Action::Play {
                    card,
                    trump,
                    higher,
                },
            ) => {
                if !s.hands[i].contains(card) {
                    return Err(Illegal::new("Cette carte n'est pas dans ta main."));
                }
                if !s.playable(seat).contains(card) {
                    return Err(Illegal::new("Il faut fournir la couleur demandée."));
                }
                let needed = s.declarations(*card);
                if !needed.contains(&(*trump, *higher)) {
                    let expects_trump = needed.iter().any(|d| d.0.is_some());
                    let expects_higher = needed.iter().any(|d| d.1.is_some());
                    return Err(Illegal::new(match (expects_trump, trump.is_some()) {
                        (true, false) => "Déclare si cette couleur est atout.",
                        (false, true) => "Aucun atout à déclarer avec cette carte.",
                        _ if expects_higher && higher.is_none() => {
                            "Déclare si cette carte est plus haute que la première."
                        }
                        _ => "Aucune comparaison à déclarer avec cette carte.",
                    }));
                }
                let at = s.hands[i].iter().position(|c| c == card).expect("held");
                s.hands[i].remove(at);
                if let Card::Item { color, .. } = card {
                    match s.lead {
                        None => s.lead = Some(*color),
                        Some(l) if l != *color => s.void[i][l.index()] = true,
                        _ => {}
                    }
                    if *trump == Some(true) {
                        s.trump = Some(*color);
                    }
                }
                s.trick.push(Played {
                    seat,
                    card: *card,
                    trump: *trump,
                    higher: *higher,
                });
                if s.trick.len() == s.n() {
                    s.finish_trick();
                }
            }
            (Phase::Cleaning, Action::Skip) => {
                s.note(Cleaned {
                    seat,
                    item: None,
                    trashed: 0,
                    added: 0,
                });
                s.clean_step += 1;
            }
            (Phase::Cleaning, Action::Clean(number)) => {
                if !s.clean_options(seat).iter().any(|o| o.0 == *number) {
                    return Err(Illegal::new("Ton rebut n'a aucune carte de cet objet."));
                }
                s.clean(seat, *number);
                s.clean_step += 1;
            }
            _ => {
                return Err(Illegal::new(match s.phase {
                    Phase::Bargain => "Choisis l'objet que tu chasses.",
                    Phase::Trick => "Joue une carte.",
                    _ => "Fais ton grand ménage, ou passe.",
                }));
            }
        }
        if s.phase == Phase::Cleaning && s.clean_step >= s.clean_passes * u32::from(s.players) {
            s.end_cleaning();
        }
        Ok(())
    }

    fn view(s: &State, viewer: Viewer) -> View {
        View::of(s, viewer)
    }

    /// [R] Most points; ties: the smallest Junk Pile; else shared.
    fn outcome(s: &State) -> Option<Outcome> {
        (s.phase == Phase::Over).then(|| Outcome::Ranked(standings(&s.seat_scores())))
    }

    /// The first choice: the first card, no cleaning.
    fn timeout_action(s: &State, seat: Seat) -> Option<Action> {
        s.moves(seat).into_iter().next()
    }
}
