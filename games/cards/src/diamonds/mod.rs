//! Diamonds (Mike Fitzgerald, Stronghold Games 2014): a trick-taking game
//! where winning a trick, failing to follow suit and the round's majorities
//! give Suit Actions that move diamond crystals between the supply, one's
//! Showroom, one's secret Vault and the other Showrooms. Rules and their
//! sources: RULES.md, where [D] is the rulebook.

mod determinize;
mod heuristics;
pub mod testing;
mod view;

pub use view::{TeamView, TrickView, View};

use std::collections::VecDeque;
use std::fmt;

use ludo_core::{Game, GameMeta, GameOption, Illegal, OptionKind, Outcome, Pending, Seat, Viewer};
use serde::{Deserialize, Serialize};

use crate::deck::shuffled;
use crate::standings;

pub struct Diamonds;

pub const MIN_PLAYERS: u8 = 2;
pub const MAX_PLAYERS: u8 = 6;
/// [D] Cards dealt to each player in the standard game.
pub const HAND: usize = 10;
/// [D] Crystals each Showroom starts with.
pub const START_SHOWROOM: u32 = 3;
/// [D] Most cards the dealer may have passed.
pub const MAX_PASS: u8 = 3;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// [D] "Perfect Diamonds": a reduced deck, every card dealt. Only used
    /// from 2 to 5 players.
    pub perfect: bool,
    /// [D] Partnerships: partners sit opposite and share a Vault and a
    /// Showroom. Only used at 4 or 6 players.
    pub partners: bool,
}

/// In the order of the end-of-round Suit Actions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Suit {
    Diamonds,
    Hearts,
    Spades,
    Clubs,
}

impl Suit {
    pub const ALL: [Suit; 4] = [Suit::Diamonds, Suit::Hearts, Suit::Spades, Suit::Clubs];

    pub fn index(self) -> usize {
        self as usize
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Card {
    pub suit: Suit,
    /// 1 to 15.
    pub value: u8,
}

impl fmt::Display for Card {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let letter = ['d', 'h', 's', 'c'][self.suit.index()];
        write!(f, "{letter}{}", self.value)
    }
}

/// [D] The deck for `players`: 4 suits of 1 to 15, reduced by Perfect
/// Diamonds; and the cards each player is dealt.
pub fn deck(players: u8, perfect: bool) -> (Vec<Card>, usize) {
    let (top, hand) = if perfect {
        match players {
            2 => (8, 16),
            3 => (9, 12),
            4 => (13, 13),
            _ => (15, 12),
        }
    } else {
        (15, HAND)
    };
    let cards = Suit::ALL
        .iter()
        .flat_map(|&suit| (1..=top).map(move |value| Card { suit, value }))
        .collect();
    (cards, hand)
}

/// [D] Rounds in a game.
pub fn rounds(players: u8) -> u32 {
    match players {
        2 | 4 => 4,
        5 => 5,
        _ => 6,
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Action {
    /// [D] The dealer: how many cards everyone passes (1 to 3).
    PassCount(u8),
    /// [D] The cards one passes (sorted).
    Pass(Vec<Card>),
    Play(Card),
    /// [D] A Club action: take a crystal from this player's Showroom.
    Steal(Seat),
}

/// What a Suit Action did.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Effect {
    /// ♦: supply → Vault.
    ToVault,
    /// ♥: supply → Showroom.
    ToShowroom,
    /// ♠: Showroom → Vault.
    Secured,
    /// ♣: another Showroom → own Showroom.
    Stole(Seat),
    /// Nothing to move.
    Nothing,
}

/// Why a Suit Action happened.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Cause {
    /// Could not follow suit.
    Discard,
    /// Won a trick.
    Trick,
    /// Most cards of the suit at the end of the round.
    Majority,
    /// No trick in the round.
    NoTrick,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SuitAction {
    pub seat: Seat,
    pub suit: Suit,
    pub cause: Cause,
    pub effect: Effect,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Played {
    pub seat: Seat,
    pub card: Card,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Phase {
    /// The dealer chooses how many cards are passed.
    PassCount,
    /// Everyone chooses the cards it passes.
    Passing,
    Trick,
    Over,
}

/// What is left to resolve, in order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Task {
    Act {
        seat: Seat,
        suit: Suit,
        cause: Cause,
    },
    /// The round is over once the earlier tasks are done.
    EndRound,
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
    pub pass_count: u8,
    pub hands: Vec<Vec<Card>>,
    /// Dealt to nobody this round.
    pub set_aside: Vec<Card>,
    /// The cards each seat chose to pass (before the exchange).
    pub chosen: Vec<Option<Vec<Card>>>,
    /// The cards each seat passed this round (after the exchange).
    pub passed: Vec<Vec<Card>>,
    pub leader: Seat,
    pub trick: Vec<Played>,
    pub last_trick: Option<(Vec<Played>, Seat)>,
    /// Cards taken this round, by seat.
    pub taken: Vec<Vec<Card>>,
    pub tricks: Vec<u32>,
    /// [D] A seat known to lack a suit this round.
    pub void: Vec<[bool; 4]>,
    /// By team.
    pub vault: Vec<u32>,
    pub showroom: Vec<u32>,
    /// Suit Actions waiting.
    pub tasks: VecDeque<Task>,
    /// A Club action waiting for its player to choose a Showroom.
    pub steal: Option<(Seat, Cause)>,
    /// The Suit Actions of the last action and the ones before (a few).
    pub recent: Vec<SuitAction>,
}

/// Suit Actions kept for the table to read.
pub const RECENT: usize = 8;

impl State {
    /// Partnerships are played (the option, at 4 or 6).
    pub fn partners(&self) -> bool {
        self.config.partners && (self.players == 4 || self.players == 6)
    }

    /// Perfect Diamonds is played (the option, from 2 to 5).
    pub fn perfect(&self) -> bool {
        self.config.perfect && self.players <= 5
    }

    pub fn teams(&self) -> u8 {
        if self.partners() {
            self.players / 2
        } else {
            self.players
        }
    }

    /// A seat's team (its own index without partners).
    pub fn team(&self, seat: Seat) -> usize {
        usize::from(seat.0 % self.teams())
    }

    /// [D] Where a seat's cards go: to the left, or to the partner.
    pub fn pass_target(&self, seat: Seat) -> Seat {
        if self.partners() {
            Seat((seat.0 + self.players / 2) % self.players)
        } else {
            Seat((seat.0 + 1) % self.players)
        }
    }

    /// [D] Cards each player plays to a trick: two at two players.
    pub fn plays_per_trick(&self) -> usize {
        if self.players == 2 {
            2
        } else {
            1
        }
    }

    pub fn led(&self) -> Option<Suit> {
        self.trick.first().map(|p| p.card.suit)
    }

    /// The seat to play now, in a trick.
    pub fn to_play(&self) -> Seat {
        Seat(((self.leader.index() + self.trick.len()) % usize::from(self.players)) as u8)
    }

    /// [D] Vault ×2 plus Showroom, by team.
    pub fn score(&self, team: usize) -> u32 {
        2 * self.vault[team] + self.showroom[team]
    }

    /// The other teams' Showrooms a Club action may take from.
    pub fn victims(&self, seat: Seat) -> Vec<Seat> {
        let mine = self.team(seat);
        (0..self.teams())
            .filter(|&t| usize::from(t) != mine && self.showroom[usize::from(t)] > 0)
            .map(Seat)
            .collect()
    }

    fn note(&mut self, a: SuitAction) {
        self.recent.push(a);
        if self.recent.len() > RECENT {
            self.recent.remove(0);
        }
    }

    fn start_round(&mut self) {
        let (cards, hand) = deck(self.players, self.perfect());
        let mut cards = shuffled(
            cards,
            self.seed ^ u64::from(self.round).wrapping_mul(0x9E37_79B9_7F4A_7C15),
        );
        let n = usize::from(self.players);
        let mut hands = vec![Vec::new(); n];
        for (i, c) in cards.drain(..hand * n).enumerate() {
            hands[i % n].push(c);
        }
        for h in hands.iter_mut() {
            h.sort_unstable();
        }
        self.hands = hands;
        self.set_aside = cards;
        self.chosen = vec![None; n];
        self.passed = vec![Vec::new(); n];
        self.trick.clear();
        self.last_trick = None;
        self.taken = vec![Vec::new(); n];
        self.tricks = vec![0; n];
        self.void = vec![[false; 4]; n];
        self.leader = Seat((self.dealer.0 + 1) % self.players);
        self.phase = Phase::PassCount;
    }

    /// [D] Everyone has chosen: the cards change hands.
    fn exchange(&mut self) {
        let n = usize::from(self.players);
        let chosen: Vec<Vec<Card>> = self
            .chosen
            .iter()
            .map(|c| c.clone().unwrap_or_default())
            .collect();
        for (i, cards) in chosen.iter().enumerate() {
            self.hands[i].retain(|c| !cards.contains(c));
        }
        for (i, cards) in chosen.into_iter().enumerate() {
            let to = self.pass_target(Seat(i as u8)).index();
            self.hands[to].extend(&cards);
            self.passed[i] = cards;
        }
        for h in self.hands.iter_mut().take(n) {
            h.sort_unstable();
        }
        self.chosen = vec![None; n];
        self.phase = Phase::Trick;
    }

    /// Does one Suit Action; false if it waits for a Club choice.
    fn act(&mut self, seat: Seat, suit: Suit, cause: Cause) -> bool {
        let t = self.team(seat);
        let effect = match suit {
            Suit::Diamonds => {
                self.vault[t] += 1;
                Effect::ToVault
            }
            Suit::Hearts => {
                self.showroom[t] += 1;
                Effect::ToShowroom
            }
            // ❓ An empty Showroom: nothing to secure.
            Suit::Spades if self.showroom[t] == 0 => Effect::Nothing,
            Suit::Spades => {
                self.showroom[t] -= 1;
                self.vault[t] += 1;
                Effect::Secured
            }
            Suit::Clubs => {
                let victims = self.victims(seat);
                match victims.as_slice() {
                    // ❓ No crystal in any other Showroom: nothing.
                    [] => Effect::Nothing,
                    [v] => {
                        self.take_from(seat, *v);
                        Effect::Stole(*v)
                    }
                    _ => {
                        self.steal = Some((seat, cause));
                        return false;
                    }
                }
            }
        };
        self.note(SuitAction {
            seat,
            suit,
            cause,
            effect,
        });
        true
    }

    /// Moves a crystal from team `victim`'s Showroom to `seat`'s team.
    fn take_from(&mut self, seat: Seat, victim: Seat) {
        let t = self.team(seat);
        self.showroom[victim.index()] -= 1;
        self.showroom[t] += 1;
    }

    /// Runs the waiting tasks until one needs a decision or none is left.
    fn run(&mut self) {
        while self.steal.is_none() {
            let Some(task) = self.tasks.pop_front() else {
                return;
            };
            match task {
                Task::Act { seat, suit, cause } => {
                    self.act(seat, suit, cause);
                }
                Task::EndRound => self.end_round(),
            }
        }
    }

    /// [D] The trick is complete: the highest card of the suit led wins.
    fn finish_trick(&mut self) {
        let led = self.led().expect("a full trick");
        let winner = self
            .trick
            .iter()
            .filter(|p| p.card.suit == led)
            .max_by_key(|p| p.card.value)
            .expect("the leader followed")
            .seat;
        let trick = std::mem::take(&mut self.trick);
        self.taken[winner.index()].extend(trick.iter().map(|p| p.card));
        self.tricks[winner.index()] += 1;
        self.last_trick = Some((trick, winner));
        self.leader = winner;
        self.tasks.push_back(Task::Act {
            seat: winner,
            suit: led,
            cause: Cause::Trick,
        });
        if self.hands.iter().all(Vec::is_empty) {
            self.queue_round_end();
        }
    }

    /// [D] Majorities in ♦ ♥ ♠ ♣ order (a tie: nobody), then two ♦ for
    /// every player without a trick.
    fn queue_round_end(&mut self) {
        let teams = usize::from(self.teams());
        for suit in Suit::ALL {
            let mut counts = vec![0usize; teams];
            for (i, cards) in self.taken.iter().enumerate() {
                counts[self.team(Seat(i as u8))] += cards.iter().filter(|c| c.suit == suit).count();
            }
            let top = counts.iter().copied().max().unwrap_or(0);
            let leaders: Vec<usize> = (0..teams).filter(|&t| counts[t] == top).collect();
            if top > 0 && leaders.len() == 1 {
                // In a team, the partner who took the most acts (the team acts).
                let t = leaders[0];
                let seat = (0..self.players)
                    .map(Seat)
                    .filter(|&x| self.team(x) == t)
                    .max_by_key(|&x| {
                        let n = self.taken[x.index()]
                            .iter()
                            .filter(|c| c.suit == suit)
                            .count();
                        (n, std::cmp::Reverse(x.0))
                    })
                    .expect("a team has a seat");
                self.tasks.push_back(Task::Act {
                    seat,
                    suit,
                    cause: Cause::Majority,
                });
            }
        }
        for seat in (0..self.players).map(Seat) {
            if self.tricks[seat.index()] == 0 {
                for _ in 0..2 {
                    self.tasks.push_back(Task::Act {
                        seat,
                        suit: Suit::Diamonds,
                        cause: Cause::NoTrick,
                    });
                }
            }
        }
        self.tasks.push_back(Task::EndRound);
    }

    fn end_round(&mut self) {
        self.round += 1;
        if self.round >= rounds(self.players) {
            self.phase = Phase::Over;
            return;
        }
        self.dealer = Seat((self.dealer.0 + 1) % self.players);
        self.start_round();
    }

    /// Every choice of `k` cards of `hand`.
    fn subsets(hand: &[Card], k: usize) -> Vec<Vec<Card>> {
        let mut out = Vec::new();
        let mut pick = Vec::new();
        fn rec(
            hand: &[Card],
            k: usize,
            from: usize,
            pick: &mut Vec<Card>,
            out: &mut Vec<Vec<Card>>,
        ) {
            if pick.len() == k {
                out.push(pick.clone());
                return;
            }
            for i in from..hand.len() {
                pick.push(hand[i]);
                rec(hand, k, i + 1, pick, out);
                pick.pop();
            }
        }
        rec(hand, k, 0, &mut pick, &mut out);
        out
    }

    /// The cards `seat` may play: the suit led if it has one.
    pub fn playable(&self, seat: Seat) -> Vec<Card> {
        let hand = &self.hands[seat.index()];
        match self.led() {
            Some(led) if hand.iter().any(|c| c.suit == led) => {
                hand.iter().copied().filter(|c| c.suit == led).collect()
            }
            _ => hand.clone(),
        }
    }

    pub fn moves(&self, seat: Seat) -> Vec<Action> {
        if let Some((s, _)) = self.steal {
            return if s == seat {
                self.victims(seat).into_iter().map(Action::Steal).collect()
            } else {
                Vec::new()
            };
        }
        let i = seat.index();
        match self.phase {
            Phase::PassCount if seat == self.dealer => {
                (1..=MAX_PASS).map(Action::PassCount).collect()
            }
            Phase::Passing if self.chosen[i].is_none() => {
                Self::subsets(&self.hands[i], usize::from(self.pass_count))
                    .into_iter()
                    .map(Action::Pass)
                    .collect()
            }
            Phase::Trick if seat == self.to_play() => {
                self.playable(seat).into_iter().map(Action::Play).collect()
            }
            _ => Vec::new(),
        }
    }

    /// Final score and Vault of every seat (its team's).
    pub fn seat_scores(&self) -> Vec<(u32, u32)> {
        (0..self.players)
            .map(|x| {
                let t = self.team(Seat(x));
                (self.score(t), self.vault[t])
            })
            .collect()
    }
}

impl Game for Diamonds {
    type State = State;
    type Action = Action;
    type View = View;
    type Config = Config;

    fn meta() -> GameMeta {
        GameMeta {
            id: "cards-diamonds",
            name: "Diamonds",
            min_players: MIN_PLAYERS,
            max_players: MAX_PLAYERS,
            hidden_info: true,
            clock: true,
        }
    }

    fn options() -> Vec<GameOption> {
        vec![
            GameOption {
                key: "perfect",
                kind: OptionKind::Toggle { default: false },
            },
            GameOption {
                key: "partners",
                kind: OptionKind::Toggle { default: false },
            },
        ]
    }

    fn new(config: &Config, players: u8, seed: u64) -> State {
        let n = usize::from(players);
        let teams = if config.partners && (players == 4 || players == 6) {
            n / 2
        } else {
            n
        };
        let mut s = State {
            config: config.clone(),
            players,
            seed,
            round: 0,
            // [D] A random dealer.
            dealer: Seat((seed % u64::from(players)) as u8),
            phase: Phase::PassCount,
            pass_count: 1,
            hands: Vec::new(),
            set_aside: Vec::new(),
            chosen: Vec::new(),
            passed: Vec::new(),
            leader: Seat(0),
            trick: Vec::new(),
            last_trick: None,
            taken: Vec::new(),
            tricks: Vec::new(),
            void: Vec::new(),
            vault: vec![0; teams],
            showroom: vec![START_SHOWROOM; teams],
            tasks: VecDeque::new(),
            steal: None,
            recent: Vec::new(),
        };
        s.start_round();
        s
    }

    fn pending(s: &State) -> Pending {
        if let Some((seat, _)) = s.steal {
            return Pending::one(seat);
        }
        match s.phase {
            Phase::PassCount => Pending::one(s.dealer),
            Phase::Passing => Pending(
                (0..s.players)
                    .map(Seat)
                    .filter(|x| s.chosen[x.index()].is_none())
                    .collect(),
            ),
            Phase::Trick => Pending::one(s.to_play()),
            Phase::Over => Pending::none(),
        }
    }

    /// While cards are chosen nobody learns who has already chosen.
    fn visible_pending(s: &State, viewer: Viewer) -> Pending {
        if s.phase != Phase::Passing || s.steal.is_some() {
            return Self::pending(s);
        }
        match viewer {
            Viewer::Seat(seat) if Self::pending(s).contains(seat) => Pending::one(seat),
            _ => Pending::none(),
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
        if let Some((_, cause)) = s.steal {
            let Action::Steal(victim) = action else {
                return Err(Illegal::new("Choisis la vitrine où prendre un diamant."));
            };
            if !s.victims(seat).contains(victim) {
                return Err(Illegal::new("Cette vitrine est vide, ou c'est la tienne."));
            }
            s.take_from(seat, *victim);
            s.steal = None;
            s.note(SuitAction {
                seat,
                suit: Suit::Clubs,
                cause,
                effect: Effect::Stole(*victim),
            });
            s.run();
            return Ok(());
        }
        match (s.phase, action) {
            (Phase::PassCount, Action::PassCount(k)) => {
                if !(1..=MAX_PASS).contains(k) {
                    return Err(Illegal::new("On passe 1, 2 ou 3 cartes."));
                }
                s.pass_count = *k;
                s.phase = Phase::Passing;
            }
            (Phase::Passing, Action::Pass(cards)) => {
                let mut sorted = cards.clone();
                sorted.sort_unstable();
                sorted.dedup();
                if sorted.len() != usize::from(s.pass_count)
                    || sorted.iter().any(|c| !s.hands[i].contains(c))
                {
                    return Err(Illegal::new(format!(
                        "Choisis {} carte(s) de ta main à passer.",
                        s.pass_count
                    )));
                }
                s.chosen[i] = Some(sorted);
                if s.chosen.iter().all(Option::is_some) {
                    s.exchange();
                }
            }
            (Phase::Trick, Action::Play(card)) => {
                if !s.playable(seat).contains(card) {
                    return Err(Illegal::new(if s.hands[i].contains(card) {
                        "Il faut fournir la couleur demandée."
                    } else {
                        "Cette carte n'est pas dans ta main."
                    }));
                }
                s.hands[i].retain(|c| c != card);
                if let Some(led) = s.led() {
                    if card.suit != led {
                        s.void[i][led.index()] = true;
                        // [D] Could not follow: the Suit Action of the card.
                        s.tasks.push_back(Task::Act {
                            seat,
                            suit: card.suit,
                            cause: Cause::Discard,
                        });
                    }
                }
                s.trick.push(Played { seat, card: *card });
                if s.trick.len() == usize::from(s.players) * s.plays_per_trick() {
                    s.finish_trick();
                }
                s.run();
            }
            _ => {
                return Err(Illegal::new(match s.phase {
                    Phase::PassCount => "Le donneur choisit combien de cartes passer.",
                    Phase::Passing => "Choisis les cartes à passer.",
                    _ => "Joue une carte.",
                }));
            }
        }
        Ok(())
    }

    fn view(s: &State, viewer: Viewer) -> View {
        View::of(s, viewer)
    }

    /// [D] Most points; ties: most in the Vault; else shared.
    fn outcome(s: &State) -> Option<Outcome> {
        (s.phase == Phase::Over).then(|| Outcome::Ranked(standings(&s.seat_scores())))
    }

    /// Pass one card, the lowest cards, the lowest playable card, the
    /// first Showroom.
    fn timeout_action(s: &State, seat: Seat) -> Option<Action> {
        s.moves(seat).into_iter().next()
    }
}
