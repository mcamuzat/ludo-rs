//! Auf falscher Fährte (Jürgen Kraal, Berliner Spielkarten 2001): each
//! player hides a card; their total, revealed trick after trick, decides
//! whether the round rewards the most or the fewest tricks. Rules and their
//! sources: RULES.md, where [F] is the English translation.

mod determinize;
mod heuristics;
pub mod testing;
mod view;

pub use view::View;

use ludo_core::{Game, GameMeta, GameOption, Illegal, OptionKind, Outcome, Pending, Seat, Viewer};
use serde::{Deserialize, Serialize};

use crate::deck::deal_evenly;
use crate::standings;

pub struct Faehrte;

pub const MIN_PLAYERS: u8 = 3;
pub const MAX_PLAYERS: u8 = 4;
/// [F] Cards left in each hand when the worst player may change trump.
pub const TRUMP_CHANGE_AT: usize = 4;
/// [F] Only the first two jokers of a hand change trump.
pub const JOKER_CHANGES: u8 = 2;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// [F] The joker variant.
    pub jokers: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Color {
    Red,
    Yellow,
    Green,
    Blue,
}

impl Color {
    pub const ALL: [Color; 4] = [Color::Red, Color::Yellow, Color::Green, Color::Blue];

    pub fn index(self) -> usize {
        self as usize
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Card {
    /// [F] Variant: no value, never wins a trick.
    Joker,
    Suit {
        color: Color,
        value: u8,
    },
}

impl Card {
    pub fn color(self) -> Option<Color> {
        match self {
            Card::Suit { color, .. } => Some(color),
            Card::Joker => None,
        }
    }

    pub fn value(self) -> u8 {
        match self {
            Card::Suit { value, .. } => value,
            Card::Joker => 0,
        }
    }
}

/// [F] 0–12 in four colors with four players, 0–9 with three; one joker per
/// player in the variant.
pub fn pack(players: u8, jokers: bool) -> Vec<Card> {
    let top = if players == 3 { 9 } else { 12 };
    let mut out: Vec<Card> = Color::ALL
        .iter()
        .flat_map(|&color| (0..=top).map(move |value| Card::Suit { color, value }))
        .collect();
    if jokers {
        out.extend(std::iter::repeat_n(Card::Joker, usize::from(players)));
    }
    out
}

/// [F] The total above which the round is a Plus round: 13 with three
/// players, 23 with four.
pub fn minus_limit(players: u8) -> u32 {
    if players == 3 {
        13
    } else {
        23
    }
}

/// [F] Points by place: 4-3-2-0, or 3-2-0 with three players.
pub fn place_points(players: u8) -> &'static [i32] {
    if players == 3 {
        &[3, 2, 0]
    } else {
        &[4, 3, 2, 0]
    }
}

/// [F] After which tricks (1-based) a hidden card is turned over.
pub fn reveal_after(players: u8) -> &'static [usize] {
    if players == 3 {
        &[3, 4, 5]
    } else {
        &[2, 3, 4, 5]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Action {
    /// [F] Hide this card for the total.
    Hide(Card),
    Play(Card),
    /// [F] Replace the trump chip with this color.
    Trump(Color),
    /// [F] Leave the trump as it is.
    KeepTrump,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Phase {
    /// [F] Everyone hides a card at once.
    Hide,
    Tricks,
    /// [F] `seat` may change trump.
    Trump {
        seat: Seat,
    },
    Over,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TakenTrick {
    pub cards: Vec<(Seat, Card)>,
    pub winner: Seat,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoundLine {
    pub plus: bool,
    pub total: u32,
    pub tricks: Vec<u8>,
    pub points: Vec<i32>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct State {
    pub config: Config,
    pub players: u8,
    /// Every deal and the order of the hidden pile: never in a view.
    pub seed: u64,
    pub round: u32,
    pub dealer: Seat,
    pub hands: Vec<Vec<Card>>,
    /// [F] The card left over with three players, shown to everyone.
    pub set_aside: Vec<Card>,
    /// The card each seat hid (seen by its owner only).
    pub hidden: Vec<Option<Card>>,
    /// The hidden cards, shuffled; the first `revealed` are face up.
    pub pile: Vec<Card>,
    pub revealed: usize,
    pub trump: Color,
    pub phase: Phase,
    /// Whose turn it is in a trick.
    pub turn: Seat,
    pub trick: Vec<(Seat, Card)>,
    pub last_trick: Option<TakenTrick>,
    pub tricks: Vec<u8>,
    /// Jokers played this hand.
    pub jokers_played: u8,
    /// `void[seat][color]`: the seat did not follow this color (public).
    pub void: Vec<[bool; 4]>,
    pub scores: Vec<i32>,
    pub last_round: Option<RoundLine>,
}

impl State {
    pub fn next(&self, seat: Seat) -> Seat {
        Seat((seat.0 + 1) % self.players)
    }

    /// [F] Twice as many rounds as players.
    pub fn rounds(&self) -> u32 {
        2 * u32::from(self.players)
    }

    pub fn tricks_played(&self) -> usize {
        self.tricks.iter().map(|&t| usize::from(t)).sum()
    }

    /// The round's kind once every hidden card is face up.
    pub fn plus(&self) -> Option<bool> {
        (self.revealed == self.pile.len() && !self.pile.is_empty())
            .then(|| self.total() > minus_limit(self.players))
    }

    pub fn total(&self) -> u32 {
        self.pile.iter().map(|c| u32::from(c.value())).sum()
    }

    /// The color led: the first non-joker card of the trick.
    pub fn led(&self) -> Option<Color> {
        self.trick.iter().find_map(|&(_, c)| c.color())
    }

    /// [F] Follow suit if you can; a joker may always be played, but not a
    /// second one in a trick, except in the last trick.
    pub fn moves(&self, seat: Seat) -> Vec<Action> {
        if self.phase == Phase::Hide {
            if self.hidden[seat.index()].is_some() {
                return Vec::new();
            }
            let mut out: Vec<Action> = self.hands[seat.index()]
                .iter()
                .filter(|c| **c != Card::Joker)
                .map(|&c| Action::Hide(c))
                .collect();
            out.dedup();
            return out;
        }
        if let Phase::Trump { seat: who } = self.phase {
            if who != seat {
                return Vec::new();
            }
            let mut out = vec![Action::KeepTrump];
            out.extend(
                Color::ALL
                    .iter()
                    .filter(|&&c| c != self.trump)
                    .map(|&c| Action::Trump(c)),
            );
            return out;
        }
        if self.phase != Phase::Tricks || self.turn != seat {
            return Vec::new();
        }
        let hand = &self.hands[seat.index()];
        let led = self.led();
        let follows = |c: &Card| led.is_none_or(|l| c.color() == Some(l));
        let can_follow = hand.iter().any(|c| c.color().is_some() && follows(c));
        let last = hand.len() == 1;
        let joker_in_trick = self.trick.iter().any(|&(_, c)| c == Card::Joker);
        let mut out: Vec<Action> = hand
            .iter()
            .filter(|&&c| match c {
                Card::Joker => last || !joker_in_trick,
                _ => !can_follow || follows(&c),
            })
            .map(|&c| Action::Play(c))
            .collect();
        out.dedup();
        if out.is_empty() {
            // Only jokers left and one is already in the trick: play one.
            out = hand.iter().take(1).map(|&c| Action::Play(c)).collect();
        }
        out
    }

    fn start_round(&mut self) {
        let stream = self.seed ^ u64::from(self.round + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let deal = deal_evenly(pack(self.players, self.config.jokers), self.players, stream);
        self.hands = deal.hands;
        for h in self.hands.iter_mut() {
            h.sort();
        }
        self.set_aside = deal.set_aside;
        let n = usize::from(self.players);
        self.hidden = vec![None; n];
        self.pile.clear();
        self.revealed = 0;
        self.trick.clear();
        self.last_trick = None;
        self.tricks = vec![0; n];
        self.jokers_played = 0;
        self.void = vec![[false; 4]; n];
        self.turn = self.next(self.dealer);
        self.phase = Phase::Hide;
    }

    /// [F] Once all have hidden a card, they are shuffled into a pile.
    fn hide(&mut self, seat: Seat, card: Card) {
        let hand = &mut self.hands[seat.index()];
        let at = hand.iter().position(|&c| c == card).expect("checked");
        hand.remove(at);
        self.hidden[seat.index()] = Some(card);
        if self.hidden.iter().all(Option::is_some) {
            let stream = self.seed ^ u64::from(self.round + 1).wrapping_mul(0xD1B5_4A32_D192_ED03);
            self.pile =
                crate::deck::shuffled(self.hidden.iter().flatten().copied().collect(), stream);
            self.phase = Phase::Tricks;
        }
    }

    fn play(&mut self, seat: Seat, card: Card) {
        if let (Some(led), Some(color)) = (self.led(), card.color()) {
            if color != led {
                self.void[seat.index()][led.index()] = true;
            }
        }
        let hand = &mut self.hands[seat.index()];
        let at = hand.iter().position(|&c| c == card).expect("checked");
        hand.remove(at);
        self.trick.push((seat, card));
        if self.trick.len() < usize::from(self.players) {
            self.turn = self.next(seat);
        } else {
            self.end_trick();
        }
    }

    /// [F] The highest trump wins, else the highest card of the color led;
    /// a joker never wins. ❓ A trick of jokers only goes to its leader.
    fn end_trick(&mut self) {
        let cards = std::mem::take(&mut self.trick);
        let led = cards.iter().find_map(|&(_, c)| c.color());
        let trump = self.trump;
        let rank = |c: Card| match c.color() {
            Some(col) if col == trump => Some((2, c.value())),
            Some(col) if Some(col) == led => Some((1, c.value())),
            _ => None,
        };
        let winner = cards
            .iter()
            .filter_map(|&(s, c)| rank(c).map(|r| (r, s)))
            .max_by_key(|&(r, _)| r)
            .map_or(cards[0].0, |(_, s)| s);
        self.tricks[winner.index()] += 1;
        let joker_player = cards
            .iter()
            .find(|&&(_, c)| c == Card::Joker)
            .map(|&(s, _)| s);
        let jokers = cards.iter().filter(|&&(_, c)| c == Card::Joker).count() as u8;
        let changes_left = JOKER_CHANGES.saturating_sub(self.jokers_played);
        self.jokers_played += jokers;
        self.last_trick = Some(TakenTrick { cards, winner });
        let played = self.tricks_played();
        if reveal_after(self.players).contains(&played) {
            self.revealed = (self.revealed + 1).min(self.pile.len());
        }
        if self.hands.iter().all(Vec::is_empty) {
            self.end_round();
            return;
        }
        self.turn = winner;
        self.phase = Phase::Tricks;
        if self.config.jokers {
            // [F] The joker's player may change trump after the trick.
            if let Some(seat) = joker_player.filter(|_| changes_left > 0) {
                self.phase = Phase::Trump { seat };
            }
        } else if self.hands[0].len() == TRUMP_CHANGE_AT {
            if let Some(seat) = self.worst() {
                self.phase = Phase::Trump { seat };
            }
        }
    }

    /// [F] The one player doing worst (fewest tricks in a Plus round, most
    /// in a Minus round); nobody on a tie.
    pub fn worst(&self) -> Option<Seat> {
        let plus = self.plus()?;
        let key = |t: u8| if plus { -i32::from(t) } else { i32::from(t) };
        let top = self.tricks.iter().map(|&t| key(t)).max()?;
        let worst: Vec<usize> = (0..self.tricks.len())
            .filter(|&i| key(self.tricks[i]) == top)
            .collect();
        (worst.len() == 1).then(|| Seat(worst[0] as u8))
    }

    fn end_round(&mut self) {
        self.revealed = self.pile.len();
        let plus = self.total() > minus_limit(self.players);
        let points = round_points(&self.tricks, plus, self.players);
        for (s, p) in self.scores.iter_mut().zip(&points) {
            *s += p;
        }
        self.last_round = Some(RoundLine {
            plus,
            total: self.total(),
            tricks: self.tricks.clone(),
            points,
        });
        if self.round + 1 >= self.rounds() {
            self.phase = Phase::Over;
            return;
        }
        self.round += 1;
        // [F] The start player of the round becomes the dealer.
        self.dealer = self.next(self.dealer);
        self.start_round();
    }
}

/// [F] Points of a round: places by tricks (most first in a Plus round,
/// fewest first in a Minus round); tied players share the place; anyone
/// tied for last, or last, scores 0.
pub fn round_points(tricks: &[u8], plus: bool, players: u8) -> Vec<i32> {
    let key = |t: u8| if plus { i32::from(t) } else { -i32::from(t) };
    let table = place_points(players);
    tricks
        .iter()
        .map(|&mine| {
            let better = tricks.iter().filter(|&&o| key(o) > key(mine)).count();
            let worse = tricks.iter().filter(|&&o| key(o) < key(mine)).count();
            if worse == 0 {
                0
            } else {
                table[better]
            }
        })
        .collect()
}

impl Game for Faehrte {
    type State = State;
    type Action = Action;
    type View = View;
    type Config = Config;

    fn meta() -> GameMeta {
        GameMeta {
            id: "cards-faehrte",
            name: "Auf falscher Fährte",
            min_players: MIN_PLAYERS,
            max_players: MAX_PLAYERS,
            hidden_info: true,
            clock: true,
        }
    }

    fn options() -> Vec<GameOption> {
        vec![GameOption {
            key: "jokers",
            kind: OptionKind::Toggle { default: false },
        }]
    }

    fn check_config(_config: &Config, players: u8) -> Result<(), Illegal> {
        if !(MIN_PLAYERS..=MAX_PLAYERS).contains(&players) {
            return Err(Illegal::new(
                "Auf falscher Fährte se joue à 3 ou 4 joueurs.",
            ));
        }
        Ok(())
    }

    fn new(config: &Config, players: u8, seed: u64) -> State {
        let n = usize::from(players);
        let mut s = State {
            config: config.clone(),
            players,
            seed,
            round: 0,
            // ❓ [F] does not say who deals first: seat 0.
            dealer: Seat(0),
            hands: vec![Vec::new(); n],
            set_aside: Vec::new(),
            hidden: vec![None; n],
            pile: Vec::new(),
            revealed: 0,
            // [F] Red is trump at the start.
            trump: Color::Red,
            phase: Phase::Hide,
            turn: Seat(0),
            trick: Vec::new(),
            last_trick: None,
            tricks: vec![0; n],
            jokers_played: 0,
            void: vec![[false; 4]; n],
            scores: vec![0; n],
            last_round: None,
        };
        s.start_round();
        s
    }

    fn pending(s: &State) -> Pending {
        match s.phase {
            Phase::Hide => Pending(
                (0..s.players)
                    .map(Seat)
                    .filter(|x| s.hidden[x.index()].is_none())
                    .collect(),
            ),
            Phase::Tricks => Pending::one(s.turn),
            Phase::Trump { seat } => Pending::one(seat),
            Phase::Over => Pending::none(),
        }
    }

    fn legal_actions(s: &State, seat: Seat) -> Vec<Action> {
        s.moves(seat)
    }

    fn apply(s: &mut State, seat: Seat, action: &Action) -> Result<(), Illegal> {
        if s.phase == Phase::Over {
            return Err(Illegal::new("La partie est terminée."));
        }
        if !Self::pending(s).contains(seat) {
            return Err(Illegal::new("Ce n'est pas ton tour."));
        }
        if !s.moves(seat).contains(action) {
            return Err(Illegal::new(match (s.phase, action) {
                (Phase::Hide, _) => "Cache une carte de ta main (pas un joker).",
                (Phase::Trump { .. }, _) => "Choisis un autre atout, ou garde celui-ci.",
                (_, Action::Play(Card::Joker)) => "Un seul joker par pli, sauf au dernier.",
                (_, Action::Play(c)) if !s.hands[seat.index()].contains(c) => {
                    "Cette carte n'est pas dans ta main."
                }
                _ => "Il faut fournir la couleur demandée.",
            }));
        }
        match *action {
            Action::Hide(card) => s.hide(seat, card),
            Action::Play(card) => s.play(seat, card),
            Action::Trump(color) => {
                s.trump = color;
                s.phase = Phase::Tricks;
            }
            Action::KeepTrump => s.phase = Phase::Tricks,
        }
        Ok(())
    }

    fn view(s: &State, viewer: Viewer) -> View {
        View::of(s, viewer)
    }

    fn outcome(s: &State) -> Option<Outcome> {
        (s.phase == Phase::Over).then(|| Outcome::Ranked(standings(&s.scores)))
    }

    /// The lowest legal card; keep the trump.
    fn timeout_action(s: &State, seat: Seat) -> Option<Action> {
        let moves = s.moves(seat);
        if moves.contains(&Action::KeepTrump) {
            return Some(Action::KeepTrump);
        }
        moves.into_iter().min_by_key(|a| match a {
            Action::Hide(c) | Action::Play(c) => (c.value(), c.color()),
            _ => (0, None),
        })
    }
}
