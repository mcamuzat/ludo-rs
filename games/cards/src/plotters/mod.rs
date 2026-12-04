//! Plotters Inc. (Klaus Palesch, Gameology 2021): a trick-taking game with
//! two winners per trick (the highest card of the colour led picks, the
//! lowest card of another colour takes the rest). Each player keeps two
//! colours; a round scores the product of its two biggest open piles divided
//! by its other cards. Rules and their sources: RULES.md, where [R] is the
//! rulebook.

mod determinize;
mod heuristics;
pub mod testing;
mod view;

pub use view::{PlayerView, ProvisionalWinners, View};

use std::fmt;

use ludo_core::{Game, GameMeta, Illegal, Outcome, Pending, Seat, Viewer};
use serde::{Deserialize, Serialize};

use crate::deck::shuffled;
use crate::standings;

pub struct Plotters;

pub const MIN_PLAYERS: u8 = 4;
pub const MAX_PLAYERS: u8 = 6;
/// [R] Cards dealt to each player, and tricks in a round.
pub const HAND: usize = 14;
/// [R] A trick holds at most this many colours.
pub const MAX_COLORS_IN_TRICK: usize = 3;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Color {
    Blue,
    Green,
    Red,
    Yellow,
}

impl Color {
    pub const ALL: [Color; 4] = [Color::Blue, Color::Green, Color::Red, Color::Yellow];

    pub fn index(self) -> usize {
        self as usize
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Card {
    pub color: Color,
    /// 1 to 21.
    pub value: u8,
}

impl fmt::Display for Card {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let letter = ['b', 'g', 'r', 'y'][self.color.index()];
        write!(f, "{letter}{}", self.value)
    }
}

/// [R] The highest value of each colour (blue, green, red, yellow) for
/// `players`: 21 at six, 17/17/18/18 at five, 14 at four.
pub fn top_values(players: u8) -> [u8; 4] {
    match players {
        6 => [21; 4],
        5 => [17, 17, 18, 18],
        _ => [14; 4],
    }
}

/// [R] The pack for `players`.
pub fn deck(players: u8) -> Vec<Card> {
    let top = top_values(players);
    Color::ALL
        .iter()
        .flat_map(|&color| (1..=top[color.index()]).map(move |value| Card { color, value }))
        .collect()
}

/// [R] The cards the first winner of a trick picks (half, rounded up).
pub fn pick_size(players: u8) -> usize {
    usize::from(players).div_ceil(2)
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Action {
    Play(Card),
    /// [R] The first winner's share: exactly `pick_size` cards of the
    /// trick (sorted).
    Pick {
        cards: Vec<Card>,
    },
    /// [R] The two colours a player counts (in colour order).
    Keep {
        colors: [Color; 2],
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Played {
    pub seat: Seat,
    pub card: Card,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Phase {
    Trick,
    /// The first winner picks from the trick.
    Pick,
    /// A player with the four colours chooses the two he counts.
    Keep,
    Over,
}

/// Who wins the two parts of a complete trick.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Take {
    pub first: Seat,
    /// None when every card has the colour led.
    pub second: Option<Seat>,
}

/// What the last trick gave.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LastTrick {
    pub plays: Vec<Played>,
    pub first: Seat,
    pub first_cards: Vec<Card>,
    pub second: Option<Seat>,
    pub second_cards: Vec<Card>,
    /// [R] Cards nobody took (every card had the colour led).
    pub discarded: Vec<Card>,
}

/// How a round ended.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoundResult {
    pub scores: Vec<u32>,
    /// [R] The player who could not play, if the round stopped early.
    pub blocked: Option<Seat>,
    /// Complete tricks.
    pub tricks: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct State {
    pub config: Config,
    pub players: u8,
    /// Every deal comes from it: never in a view.
    pub seed: u64,
    /// From 0.
    pub round: u32,
    pub dealer: Seat,
    pub phase: Phase,
    pub hands: Vec<Vec<Card>>,
    pub leader: Seat,
    pub trick: Vec<Played>,
    /// Complete tricks of this round.
    pub tricks: u32,
    pub take: Option<Take>,
    /// Who plays the next trick, once the current one is shared out.
    pub next_leader: Seat,
    /// Seats waiting to choose their colours, the first one now.
    pub keeps: Vec<Seat>,
    /// The open piles of each seat, by colour.
    pub piles: Vec<[Vec<Card>; 4]>,
    /// The face-down personal discard of each seat.
    pub discards: Vec<Vec<Card>>,
    /// The two colours each seat counts, once it has chosen.
    pub kept: Vec<Option<[Color; 2]>>,
    pub totals: Vec<u32>,
    pub history: Vec<RoundResult>,
    pub last_trick: Option<LastTrick>,
}

/// [R] Product of the two biggest open piles divided (whole division) by
/// the other cards; 0 with one colour only.
pub fn round_score(sizes: [usize; 4], discard: usize) -> u32 {
    let mut s = sizes;
    s.sort_unstable_by(|a, b| b.cmp(a));
    if s[1] == 0 {
        return 0;
    }
    let rest = s[2] + s[3] + discard;
    let product = (s[0] * s[1]) as u32;
    if rest == 0 {
        product
    } else {
        product / rest as u32
    }
}

impl State {
    pub fn led(&self) -> Option<Color> {
        self.trick.first().map(|p| p.card.color)
    }

    /// The seat to play now, in a trick.
    pub fn to_play(&self) -> Seat {
        Seat(((self.leader.index() + self.trick.len()) % usize::from(self.players)) as u8)
    }

    /// The colours on the table.
    pub fn colors_in_trick(&self) -> Vec<Color> {
        let mut colors: Vec<Color> = self.trick.iter().map(|p| p.card.color).collect();
        colors.sort_unstable();
        colors.dedup();
        colors
    }

    /// [R] The cards `seat` may play: any, unless three colours are already
    /// on the table (then one of them).
    pub fn playable(&self, seat: Seat) -> Vec<Card> {
        let hand = &self.hands[seat.index()];
        let colors = self.colors_in_trick();
        if colors.len() >= MAX_COLORS_IN_TRICK {
            hand.iter()
                .copied()
                .filter(|c| colors.contains(&c.color))
                .collect()
        } else {
            hand.clone()
        }
    }

    /// The highest card of the colour led and the lowest of another colour
    /// (the first one played if equal) among the cards played so far.
    pub fn provisional(&self) -> Option<Take> {
        let led = self.led()?;
        let first = self
            .trick
            .iter()
            .filter(|p| p.card.color == led)
            .max_by_key(|p| p.card.value)?
            .seat;
        let second = self
            .trick
            .iter()
            .filter(|p| p.card.color != led)
            .min_by_key(|p| p.card.value)
            .map(|p| p.seat);
        Some(Take { first, second })
    }

    pub fn sizes(&self, seat: Seat) -> [usize; 4] {
        std::array::from_fn(|c| self.piles[seat.index()][c].len())
    }

    /// The round's score of `seat` as it stands.
    pub fn score_now(&self, seat: Seat) -> u32 {
        round_score(self.sizes(seat), self.discards[seat.index()].len())
    }

    /// Totals plus the round in progress, by seat (what the game would
    /// give if the round ended now).
    pub fn totals_now(&self) -> Vec<u32> {
        (0..self.players)
            .map(|x| self.totals[usize::from(x)] + self.score_now(Seat(x)))
            .collect()
    }

    fn start_round(&mut self) {
        let n = usize::from(self.players);
        let cards = shuffled(
            deck(self.players),
            self.seed ^ u64::from(self.round).wrapping_mul(0x9E37_79B9_7F4A_7C15),
        );
        let mut hands = vec![Vec::new(); n];
        for (i, c) in cards.into_iter().enumerate() {
            hands[i % n].push(c);
        }
        for h in hands.iter_mut() {
            h.sort_unstable();
        }
        self.hands = hands;
        self.leader = Seat((self.dealer.0 + 1) % self.players);
        self.next_leader = self.leader;
        self.trick.clear();
        self.tricks = 0;
        self.take = None;
        self.keeps.clear();
        self.piles = vec![Default::default(); n];
        self.discards = vec![Vec::new(); n];
        self.kept = vec![None; n];
        self.last_trick = None;
        self.phase = Phase::Trick;
    }

    /// [R] The round is over (after the last trick or because a player
    /// cannot play): the piles are scored, the rest is dropped.
    fn end_round(&mut self, blocked: Option<Seat>) {
        let scores: Vec<u32> = (0..self.players).map(|x| self.score_now(Seat(x))).collect();
        for (t, s) in self.totals.iter_mut().zip(&scores) {
            *t += s;
        }
        self.history.push(RoundResult {
            scores,
            blocked,
            tricks: self.tricks,
        });
        self.trick.clear();
        self.take = None;
        self.round += 1;
        if self.round >= u32::from(self.players) {
            self.phase = Phase::Over;
            self.hands.iter_mut().for_each(Vec::clear);
            return;
        }
        self.dealer = Seat((self.dealer.0 + 1) % self.players);
        self.start_round();
    }

    /// Cards go to the open pile of their colour, or to the personal
    /// discard if the seat has chosen its colours and this is not one.
    fn receive(&mut self, seat: Seat, cards: &[Card]) {
        let i = seat.index();
        for &card in cards {
            match self.kept[i] {
                Some(k) if !k.contains(&card.color) => self.discards[i].push(card),
                _ => self.piles[i][card.color.index()].push(card),
            }
        }
    }

    /// [R] A seat with cards in the four colours must choose two.
    fn must_keep(&self, seat: Seat) -> bool {
        self.kept[seat.index()].is_none() && self.piles[seat.index()].iter().all(|p| !p.is_empty())
    }

    /// [R] The trick is complete: its two winners.
    fn finish_trick(&mut self) {
        let take = self.provisional().expect("a full trick");
        self.take = Some(take);
        self.phase = Phase::Pick;
    }

    /// Every choice of `k` cards among `cards`.
    pub fn subsets(cards: &[Card], k: usize) -> Vec<Vec<Card>> {
        fn rec(
            cards: &[Card],
            k: usize,
            from: usize,
            pick: &mut Vec<Card>,
            out: &mut Vec<Vec<Card>>,
        ) {
            if pick.len() == k {
                out.push(pick.clone());
                return;
            }
            for i in from..cards.len() {
                pick.push(cards[i]);
                rec(cards, k, i + 1, pick, out);
                pick.pop();
            }
        }
        let mut out = Vec::new();
        rec(cards, k, 0, &mut Vec::new(), &mut out);
        out
    }

    pub fn trick_cards(&self) -> Vec<Card> {
        let mut cards: Vec<Card> = self.trick.iter().map(|p| p.card).collect();
        cards.sort_unstable();
        cards
    }

    /// After the first winner picked: the rest goes to the second winner
    /// (or is dropped), then the colour choices, then the next trick.
    fn share_out(&mut self, picked: Vec<Card>) {
        let take = self.take.expect("a trick to share");
        let rest: Vec<Card> = self
            .trick_cards()
            .into_iter()
            .filter(|c| !picked.contains(c))
            .collect();
        self.receive(take.first, &picked);
        let mut second_cards = Vec::new();
        let mut discarded = Vec::new();
        match take.second {
            Some(second) => {
                self.receive(second, &rest);
                second_cards = rest;
            }
            None => discarded = rest,
        }
        self.last_trick = Some(LastTrick {
            plays: self.trick.clone(),
            first: take.first,
            first_cards: picked,
            second: take.second,
            second_cards,
            discarded,
        });
        self.next_leader = take.second.unwrap_or(take.first);
        self.tricks += 1;
        // ❓ The first winner chooses his colours first.
        self.keeps = [Some(take.first), take.second]
            .into_iter()
            .flatten()
            .filter(|&x| self.must_keep(x))
            .collect();
        if self.keeps.is_empty() {
            self.next_trick();
        } else {
            self.phase = Phase::Keep;
        }
    }

    fn next_trick(&mut self) {
        self.trick.clear();
        self.take = None;
        if self.tricks as usize >= HAND {
            self.end_round(None);
        } else {
            self.leader = self.next_leader;
            self.phase = Phase::Trick;
        }
    }

    pub fn moves(&self, seat: Seat) -> Vec<Action> {
        match self.phase {
            Phase::Trick if seat == self.to_play() => {
                self.playable(seat).into_iter().map(Action::Play).collect()
            }
            Phase::Pick if self.take.is_some_and(|t| t.first == seat) => {
                Self::subsets(&self.trick_cards(), pick_size(self.players))
                    .into_iter()
                    .map(|cards| Action::Pick { cards })
                    .collect()
            }
            Phase::Keep if self.keeps.first() == Some(&seat) => {
                let mut out = Vec::new();
                for a in 0..4 {
                    for b in a + 1..4 {
                        out.push(Action::Keep {
                            colors: [Color::ALL[a], Color::ALL[b]],
                        });
                    }
                }
                out
            }
            _ => Vec::new(),
        }
    }
}

impl Game for Plotters {
    type State = State;
    type Action = Action;
    type View = View;
    type Config = Config;

    fn meta() -> GameMeta {
        GameMeta {
            id: "cards-plotters",
            name: "Plotters Inc.",
            min_players: MIN_PLAYERS,
            max_players: MAX_PLAYERS,
            hidden_info: true,
            clock: true,
        }
    }

    fn check_config(_config: &Config, players: u8) -> Result<(), Illegal> {
        if !(MIN_PLAYERS..=MAX_PLAYERS).contains(&players) {
            return Err(Illegal::new("Plotters Inc. se joue de 4 à 6 joueurs."));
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
            // ❓ The first dealer is the last seat: seat 0 leads.
            dealer: Seat(players - 1),
            phase: Phase::Trick,
            hands: Vec::new(),
            leader: Seat(0),
            trick: Vec::new(),
            tricks: 0,
            take: None,
            next_leader: Seat(0),
            keeps: Vec::new(),
            piles: Vec::new(),
            discards: Vec::new(),
            kept: Vec::new(),
            totals: vec![0; n],
            history: Vec::new(),
            last_trick: None,
        };
        s.start_round();
        s
    }

    fn pending(s: &State) -> Pending {
        match s.phase {
            Phase::Trick => Pending::one(s.to_play()),
            Phase::Pick => Pending::one(s.take.expect("a trick to share").first),
            Phase::Keep => Pending::one(s.keeps[0]),
            Phase::Over => Pending::none(),
        }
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
        if !Self::pending(s).contains(seat) {
            return Err(Illegal::new("Ce n'est pas ton tour."));
        }
        let i = seat.index();
        match (s.phase, action) {
            (Phase::Trick, Action::Play(card)) => {
                if !s.playable(seat).contains(card) {
                    return Err(Illegal::new(if s.hands[i].contains(card) {
                        "Le pli contient déjà trois couleurs : joue l'une d'elles."
                    } else {
                        "Cette carte n'est pas dans ta main."
                    }));
                }
                s.hands[i].retain(|c| c != card);
                s.trick.push(Played { seat, card: *card });
                if s.trick.len() == usize::from(s.players) {
                    s.finish_trick();
                } else {
                    let next = s.to_play();
                    // [R] A player who cannot play ends the round at once.
                    if s.playable(next).is_empty() {
                        s.end_round(Some(next));
                    }
                }
            }
            (Phase::Pick, Action::Pick { cards }) => {
                let mut sorted = cards.clone();
                sorted.sort_unstable();
                sorted.dedup();
                let all = s.trick_cards();
                let k = pick_size(s.players);
                if sorted.len() != k || sorted.iter().any(|c| !all.contains(c)) {
                    return Err(Illegal::new(format!(
                        "Choisis exactement {k} cartes du pli."
                    )));
                }
                s.share_out(sorted);
            }
            (Phase::Keep, Action::Keep { colors }) => {
                if colors[0] == colors[1] {
                    return Err(Illegal::new("Choisis deux couleurs différentes."));
                }
                let mut kept = *colors;
                kept.sort_unstable();
                for color in Color::ALL {
                    if !kept.contains(&color) {
                        let dropped = std::mem::take(&mut s.piles[i][color.index()]);
                        s.discards[i].extend(dropped);
                    }
                }
                s.kept[i] = Some(kept);
                s.keeps.remove(0);
                if s.keeps.is_empty() {
                    s.next_trick();
                }
            }
            _ => {
                return Err(Illegal::new(match s.phase {
                    Phase::Pick => "Choisis ta part du pli.",
                    Phase::Keep => "Choisis les deux couleurs que tu gardes.",
                    _ => "Joue une carte.",
                }));
            }
        }
        Ok(())
    }

    fn view(s: &State, viewer: Viewer) -> View {
        View::of(s, viewer)
    }

    /// [R] The highest total wins; ❓ equal totals share the victory.
    fn outcome(s: &State) -> Option<Outcome> {
        (s.phase == Phase::Over).then(|| Outcome::Ranked(standings(&s.totals)))
    }

    /// The lowest card, the first share, the first two colours.
    fn timeout_action(s: &State, seat: Seat) -> Option<Action> {
        s.moves(seat).into_iter().next()
    }
}
