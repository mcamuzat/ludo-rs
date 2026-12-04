//! Hodge Podge Dodgeball (Daniel Kenel, Taylor Reiner): a trick-avoidance,
//! must-not-follow team game for 4 players. Play the highest card alone and
//! you are hit: a card of yours goes to the bench. A player who cannot play
//! loses the round for the team; two round wins take the game. Rules and
//! their sources: RULES.md.

mod determinize;
mod heuristics;
pub mod testing;
mod view;

pub use crate::deck::Suit;
pub use view::View;

use ludo_core::{Game, GameMeta, GameOption, Illegal, OptionKind, Outcome, Pending, Seat, Viewer};
use serde::{Deserialize, Serialize};

use crate::deck::shuffled;

pub struct HodgePodge;

pub const PLAYERS: u8 = 4;
/// Events kept for the table to read.
pub const RECENT: usize = 10;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// [D] The Ringer variant: four 0/14 cards, one more card each.
    pub ringers: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(tag = "kind")]
pub enum Card {
    /// 1 to 13.
    Number { suit: Suit, rank: u8 },
    /// [D] Rank 0 or 14, chosen when played.
    Ringer { suit: Suit },
    /// [D] Any rank in any suit, both declared when played.
    AllStar,
}

impl Card {
    /// The rank that decides which card goes to the bench (a Ringer counts
    /// as 0, ❓); `None` for an All-Star, never sent there.
    fn bench_rank(self) -> Option<(Suit, u8)> {
        match self {
            Card::Number { suit, rank } => Some((suit, rank)),
            Card::Ringer { suit } => Some((suit, 0)),
            Card::AllStar => None,
        }
    }
}

/// A card in a trick, with the suit and rank it counts as.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Play {
    pub seat: u8,
    pub card: Card,
    pub suit: Suit,
    pub rank: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MatchPoint {
    Nobody,
    /// This team won a round.
    Team(u8),
    /// [D] Each team won a round: the next one decides.
    SuddenDeath,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Action {
    /// Setup: this card goes to the team's bench (revealed once all chose).
    Bench { card: Card },
    /// Setup: this card goes to the partner (swapped once all chose).
    Pass { card: Card },
    /// Into the trick, counting as `suit` and `rank`.
    Play { card: Card, suit: Suit, rank: u8 },
    /// Before leading: the team's timeout.
    Timeout,
    /// Hit or caught: this card, the lowest of its suit, goes to the bench.
    SendToBench { card: Card },
    /// After a block: this team mate leads the next trick.
    LeadBy { seat: u8 },
    /// After a catch: this bench card goes to this team mate's hand.
    Retrieve { card: Card, to: u8 },
    /// After a catch: nothing is taken back.
    NoRetrieve,
    /// Timeout: put this card face down on the bench, to exchange it.
    Exchange { card: Card },
    /// Timeout: no exchange.
    Keep,
    /// Timeout: take this face-up bench card.
    Take { card: Card },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Phase {
    /// Everyone puts a card on the team's bench (simultaneous).
    SetupBench,
    /// Partners pass each other a card (simultaneous).
    SetupPass,
    /// `turn` leads, or calls the team's timeout.
    Lead,
    /// `turn` plays to the trick.
    Follow,
    /// `seat` sends one of its lowest cards to the bench; `catcher` then
    /// takes a card back, if this was a catch.
    SendToBench {
        seat: u8,
        catcher: Option<u8>,
    },
    /// `chooser`'s team picks the next leader.
    Block {
        chooser: u8,
    },
    /// `catcher`'s team may take a card back; `next` then leads.
    Catch {
        catcher: u8,
        next: u8,
    },
    /// Timeout: everyone decides to exchange or not (simultaneous).
    TimeoutPlace {
        caller: u8,
    },
    /// Timeout: who exchanged takes a bench card, in this order.
    TimeoutPick {
        queue: Vec<u8>,
    },
    Over,
}

/// How a trick ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Resolution {
    Hit { seat: u8 },
    Block { seats: [u8; 2] },
    Catch { catcher: u8, caught: u8 },
}

/// What happened, for the table to read. All of it is public.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Event {
    Benched {
        seat: u8,
        card: Card,
    },
    Passed,
    Trick {
        plays: Vec<Play>,
        resolution: Resolution,
    },
    SentToBench {
        seat: u8,
        card: Card,
    },
    LedBy {
        seat: u8,
    },
    Retrieved {
        seat: u8,
        card: Card,
    },
    TimeoutCalled {
        seat: u8,
    },
    /// Timeout: took this bench card.
    Took {
        seat: u8,
        card: Card,
    },
    /// Timeout over: the card this seat had put face down is turned up.
    Revealed {
        seat: u8,
        card: Card,
    },
    /// `seat` could not play: the other team wins the round.
    RoundLost {
        seat: u8,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct State {
    pub config: Config,
    pub seed: u64,
    /// Rounds finished.
    pub round: u32,
    pub hands: Vec<Vec<Card>>,
    /// Face-up benches, by team (seats 0 and 2, seats 1 and 3).
    pub benches: [Vec<Card>; 2],
    /// Hidden choices of a simultaneous step, by seat.
    pub chosen: Vec<Option<Card>>,
    /// Who has decided in a simultaneous step.
    pub decided: Vec<bool>,
    /// Timeout available, by team.
    pub timeouts: [bool; 2],
    pub phase: Phase,
    pub turn: u8,
    pub trick: Vec<Play>,
    /// The seat that starts the round's play.
    pub starter: u8,
    pub match_point: MatchPoint,
    pub winner: Option<u8>,
    /// The card each seat received from its partner this round.
    pub received: Vec<Option<Card>>,
    pub recent: Vec<Event>,
}

pub fn team(seat: u8) -> u8 {
    seat % 2
}

pub fn partner(seat: u8) -> u8 {
    (seat + 2) % PLAYERS
}

/// The whole pack: 1–13 in four suits, and the Ringers in the variant.
pub fn pack(ringers: bool) -> Vec<Card> {
    let mut out: Vec<Card> = Suit::ALL
        .iter()
        .flat_map(|&suit| (1..=13).map(move |rank| Card::Number { suit, rank }))
        .collect();
    if ringers {
        out.extend(Suit::ALL.iter().map(|&suit| Card::Ringer { suit }));
    }
    out
}

/// [D] The cards one may send to the bench: the lowest of each suit held.
pub fn lowest_cards(hand: &[Card]) -> Vec<Card> {
    let mut out: Vec<Card> = Vec::new();
    for suit in Suit::ALL {
        let low = hand
            .iter()
            .copied()
            .filter_map(|c| {
                c.bench_rank()
                    .filter(|(s, _)| *s == suit)
                    .map(|(_, r)| (r, c))
            })
            .min_by_key(|(r, _)| *r);
        if let Some((_, card)) = low {
            out.push(card);
        }
    }
    out
}

fn unique(cards: &[Card]) -> Vec<Card> {
    let mut out: Vec<Card> = Vec::new();
    for &c in cards {
        if !out.contains(&c) {
            out.push(c);
        }
    }
    out
}

/// [D] What `hand` may play to a trick whose suits are `used`: a suit not
/// played yet (must not follow).
pub fn plays(hand: &[Card], used: &[Suit]) -> Vec<Action> {
    let free = |s: Suit| !used.contains(&s);
    let mut out = Vec::new();
    for card in unique(hand) {
        match card {
            Card::Number { suit, rank } if free(suit) => {
                out.push(Action::Play { card, suit, rank });
            }
            Card::Ringer { suit } if free(suit) => {
                for rank in [0, 14] {
                    out.push(Action::Play { card, suit, rank });
                }
            }
            Card::AllStar => {
                for suit in Suit::ALL.into_iter().filter(|&s| free(s)) {
                    for rank in 1..=13 {
                        out.push(Action::Play { card, suit, rank });
                    }
                }
            }
            _ => {}
        }
    }
    out
}

fn remove(cards: &mut Vec<Card>, card: Card) -> bool {
    match cards.iter().position(|&c| c == card) {
        Some(i) => {
            cards.remove(i);
            true
        }
        None => false,
    }
}

impl State {
    pub fn over(&self) -> bool {
        self.phase == Phase::Over
    }

    fn note(&mut self, event: Event) {
        self.recent.push(event);
        if self.recent.len() > RECENT {
            self.recent.remove(0);
        }
    }

    pub fn used_suits(&self) -> Vec<Suit> {
        self.trick.iter().map(|p| p.suit).collect()
    }

    /// [D] Deals a round: shuffle, deal evenly, an All-Star on each bench.
    fn deal(&mut self, starter: u8) {
        let cards = shuffled(
            pack(self.config.ringers),
            self.seed ^ u64::from(self.round).wrapping_mul(0x9E37_79B9_7F4A_7C15),
        );
        let n = usize::from(PLAYERS);
        self.hands = vec![Vec::new(); n];
        for (i, c) in cards.into_iter().enumerate() {
            self.hands[i % n].push(c);
        }
        for hand in &mut self.hands {
            hand.sort();
        }
        self.benches = [vec![Card::AllStar], vec![Card::AllStar]];
        self.chosen = vec![None; n];
        self.decided = vec![false; n];
        self.received = vec![None; n];
        self.timeouts = [true, true];
        self.trick.clear();
        self.starter = starter;
        self.turn = starter;
        self.phase = Phase::SetupBench;
    }

    /// Who must decide now.
    pub fn waiting(&self) -> Vec<u8> {
        match &self.phase {
            Phase::SetupBench | Phase::SetupPass | Phase::TimeoutPlace { .. } => (0..PLAYERS)
                .filter(|&s| !self.decided[usize::from(s)])
                .collect(),
            Phase::Lead | Phase::Follow => vec![self.turn],
            Phase::SendToBench { seat, .. } => vec![*seat],
            Phase::Block { chooser } => vec![*chooser],
            Phase::Catch { catcher, .. } => vec![*catcher],
            Phase::TimeoutPick { queue } => vec![queue[0]],
            Phase::Over => Vec::new(),
        }
    }

    /// Starts a trick with `leader`, or ends the round if it cannot lead.
    fn lead(&mut self, leader: u8) {
        self.trick.clear();
        self.turn = leader;
        self.phase = Phase::Lead;
        self.check_stuck();
    }

    /// [D] A player who cannot play loses the round for the team.
    fn check_stuck(&mut self) {
        let hand = &self.hands[usize::from(self.turn)];
        if plays(hand, &self.used_suits()).is_empty() {
            self.end_round(self.turn);
        }
    }

    /// [D] `loser` could not play: the other team wins the round.
    fn end_round(&mut self, loser: u8) {
        self.note(Event::RoundLost { seat: loser });
        let won = 1 - team(loser);
        self.round += 1;
        self.match_point = match self.match_point {
            MatchPoint::Nobody => MatchPoint::Team(won),
            MatchPoint::Team(t) if t == won => {
                self.winner = Some(won);
                MatchPoint::Team(t)
            }
            MatchPoint::Team(_) => MatchPoint::SuddenDeath,
            MatchPoint::SuddenDeath => {
                self.winner = Some(won);
                MatchPoint::SuddenDeath
            }
        };
        if self.winner.is_some() {
            self.phase = Phase::Over;
            self.trick.clear();
        } else {
            // [D] The player who ended the round starts the next.
            self.deal(loser);
        }
    }

    /// All four cards are in: hit, block or catch.
    fn resolve(&mut self) {
        let top = self.trick.iter().map(|p| p.rank).max().expect("full trick");
        let maxers: Vec<u8> = self
            .trick
            .iter()
            .filter(|p| p.rank == top)
            .map(|p| p.seat)
            .collect();
        let plays = self.trick.clone();
        let resolution = if maxers.len() == 1 {
            Resolution::Hit { seat: maxers[0] }
        } else if maxers.iter().all(|&s| team(s) == team(maxers[0])) {
            Resolution::Block {
                seats: [maxers[0], maxers[1]],
            }
        } else {
            let catcher = *maxers.last().expect("several");
            let caught = *maxers
                .iter()
                .rev()
                .find(|&&s| team(s) != team(catcher))
                .expect("mixed teams");
            Resolution::Catch { catcher, caught }
        };
        self.note(Event::Trick { plays, resolution });
        self.trick.clear();
        match resolution {
            Resolution::Hit { seat } => self.send_to_bench(seat, None),
            Resolution::Block { seats } => {
                self.phase = Phase::Block { chooser: seats[0] };
            }
            Resolution::Catch { catcher, caught } => self.send_to_bench(caught, Some(catcher)),
        }
    }

    /// [D] A hit or caught player sends a lowest card to the bench; with
    /// none left (only All-Stars, or no card), ❓ nothing is sent.
    fn send_to_bench(&mut self, seat: u8, catcher: Option<u8>) {
        if lowest_cards(&self.hands[usize::from(seat)]).is_empty() {
            self.after_bench(seat, catcher);
        } else {
            self.phase = Phase::SendToBench { seat, catcher };
        }
    }

    fn after_bench(&mut self, seat: u8, catcher: Option<u8>) {
        match catcher {
            Some(catcher) if !self.benches[usize::from(team(catcher))].is_empty() => {
                self.phase = Phase::Catch {
                    catcher,
                    next: seat,
                };
            }
            _ => self.lead(seat),
        }
    }

    /// The timeout's exchanges are all decided: who placed a card picks, in
    /// order from the caller.
    fn start_picks(&mut self, caller: u8) {
        let queue: Vec<u8> = (0..PLAYERS)
            .map(|k| (caller + k) % PLAYERS)
            .filter(|&s| self.chosen[usize::from(s)].is_some())
            .collect();
        self.phase = Phase::TimeoutPick { queue };
        self.settle_picks();
    }

    /// Skips pickers whose bench has no face-up card (❓ they take their own
    /// card back); once the queue is empty, the face-down cards are turned
    /// face up on the benches and the leader leads.
    fn settle_picks(&mut self) {
        loop {
            let Phase::TimeoutPick { queue } = &self.phase else {
                return;
            };
            match queue.first() {
                Some(&seat) if self.benches[usize::from(team(seat))].is_empty() => {
                    let card = self.chosen[usize::from(seat)].take().expect("placed");
                    self.hands[usize::from(seat)].push(card);
                    self.hands[usize::from(seat)].sort();
                    if let Phase::TimeoutPick { queue } = &mut self.phase {
                        queue.remove(0);
                    }
                }
                Some(_) => return,
                None => {
                    for seat in 0..PLAYERS {
                        if let Some(card) = self.chosen[usize::from(seat)].take() {
                            self.benches[usize::from(team(seat))].push(card);
                            self.note(Event::Revealed { seat, card });
                        }
                    }
                    let leader = self.turn;
                    self.lead(leader);
                    return;
                }
            }
        }
    }

    fn simultaneous_done(&self) -> bool {
        self.decided.iter().all(|&d| d)
    }
}

impl Game for HodgePodge {
    type State = State;
    type Action = Action;
    type View = View;
    type Config = Config;

    fn meta() -> GameMeta {
        GameMeta {
            id: "cards-hodge-podge",
            name: "Hodge Podge Dodgeball",
            min_players: PLAYERS,
            max_players: PLAYERS,
            hidden_info: true,
            clock: true,
        }
    }

    fn options() -> Vec<GameOption> {
        vec![GameOption {
            key: "ringers",
            kind: OptionKind::Toggle { default: false },
        }]
    }

    fn new(config: &Config, _players: u8, seed: u64) -> State {
        let mut s = State {
            config: config.clone(),
            seed,
            round: 0,
            hands: Vec::new(),
            benches: [Vec::new(), Vec::new()],
            chosen: Vec::new(),
            decided: Vec::new(),
            timeouts: [true, true],
            phase: Phase::SetupBench,
            turn: 0,
            trick: Vec::new(),
            starter: 0,
            match_point: MatchPoint::Nobody,
            winner: None,
            received: Vec::new(),
            recent: Vec::new(),
        };
        // ❓ Seat 0 starts the first round.
        s.deal(0);
        s
    }

    fn pending(s: &State) -> Pending {
        Pending(s.waiting().into_iter().map(Seat).collect())
    }

    fn legal_actions(s: &State, seat: Seat) -> Vec<Action> {
        if !s.waiting().contains(&seat.0) {
            return Vec::new();
        }
        let me = seat.0;
        let hand = &s.hands[seat.index()];
        match &s.phase {
            Phase::SetupBench => unique(hand)
                .into_iter()
                .map(|card| Action::Bench { card })
                .collect(),
            Phase::SetupPass => unique(hand)
                .into_iter()
                .map(|card| Action::Pass { card })
                .collect(),
            Phase::Lead => {
                let mut out = plays(hand, &[]);
                if s.timeouts[usize::from(team(me))] {
                    out.push(Action::Timeout);
                }
                out
            }
            Phase::Follow => plays(hand, &s.used_suits()),
            Phase::SendToBench { .. } => lowest_cards(hand)
                .into_iter()
                .map(|card| Action::SendToBench { card })
                .collect(),
            Phase::Block { .. } => [me, partner(me)]
                .into_iter()
                .map(|seat| Action::LeadBy { seat })
                .collect(),
            Phase::Catch { .. } => {
                let mut out: Vec<Action> = unique(&s.benches[usize::from(team(me))])
                    .into_iter()
                    .flat_map(|card| {
                        [me, partner(me)]
                            .into_iter()
                            .map(move |to| Action::Retrieve { card, to })
                    })
                    .collect();
                out.push(Action::NoRetrieve);
                out
            }
            Phase::TimeoutPlace { .. } => {
                let mut out: Vec<Action> = unique(hand)
                    .into_iter()
                    .map(|card| Action::Exchange { card })
                    .collect();
                out.push(Action::Keep);
                out
            }
            Phase::TimeoutPick { .. } => unique(&s.benches[usize::from(team(me))])
                .into_iter()
                .map(|card| Action::Take { card })
                .collect(),
            Phase::Over => Vec::new(),
        }
    }

    fn apply(s: &mut State, seat: Seat, action: &Action) -> Result<(), Illegal> {
        if s.over() {
            return Err(Illegal::new("La partie est terminée."));
        }
        if !s.waiting().contains(&seat.0) {
            return Err(Illegal::new("Ce n'est pas à toi de jouer."));
        }
        if !Self::legal_actions(s, seat).contains(action) {
            return Err(Illegal::new(match &s.phase {
                Phase::Follow => {
                    "Joue une couleur qui n'est pas encore dans le pli (interdit de fournir)."
                }
                Phase::SendToBench { .. } => "Envoie au banc la plus petite carte d'une couleur.",
                _ => "Ce coup n'est pas permis maintenant.",
            }));
        }
        let me = seat.0;
        let i = seat.index();
        match (s.phase.clone(), action.clone()) {
            (Phase::SetupBench, Action::Bench { card }) => {
                s.chosen[i] = Some(card);
                s.decided[i] = true;
                if s.simultaneous_done() {
                    for seat in 0..PLAYERS {
                        let k = usize::from(seat);
                        let card = s.chosen[k].take().expect("chosen");
                        remove(&mut s.hands[k], card);
                        s.benches[usize::from(team(seat))].push(card);
                        s.note(Event::Benched { seat, card });
                    }
                    s.decided = vec![false; usize::from(PLAYERS)];
                    s.phase = Phase::SetupPass;
                }
            }
            (Phase::SetupPass, Action::Pass { card }) => {
                s.chosen[i] = Some(card);
                s.decided[i] = true;
                if s.simultaneous_done() {
                    let given: Vec<Card> = s
                        .chosen
                        .iter_mut()
                        .map(|c| c.take().expect("chosen"))
                        .collect();
                    for seat in 0..PLAYERS {
                        remove(&mut s.hands[usize::from(seat)], given[usize::from(seat)]);
                    }
                    for seat in 0..PLAYERS {
                        let card = given[usize::from(partner(seat))];
                        s.hands[usize::from(seat)].push(card);
                        s.hands[usize::from(seat)].sort();
                        s.received[usize::from(seat)] = Some(card);
                    }
                    s.decided = vec![false; usize::from(PLAYERS)];
                    s.note(Event::Passed);
                    let starter = s.starter;
                    s.lead(starter);
                }
            }
            (Phase::Lead, Action::Timeout) => {
                s.timeouts[usize::from(team(me))] = false;
                s.note(Event::TimeoutCalled { seat: me });
                s.decided = s.hands.iter().map(Vec::is_empty).collect();
                s.chosen = vec![None; usize::from(PLAYERS)];
                s.phase = Phase::TimeoutPlace { caller: me };
                if s.simultaneous_done() {
                    s.start_picks(me);
                }
            }
            (Phase::Lead | Phase::Follow, Action::Play { card, suit, rank }) => {
                remove(&mut s.hands[i], card);
                s.trick.push(Play {
                    seat: me,
                    card,
                    suit,
                    rank,
                });
                if s.trick.len() == usize::from(PLAYERS) {
                    s.resolve();
                } else {
                    s.turn = (me + 1) % PLAYERS;
                    s.phase = Phase::Follow;
                    s.check_stuck();
                }
            }
            (Phase::SendToBench { catcher, .. }, Action::SendToBench { card }) => {
                remove(&mut s.hands[i], card);
                s.benches[usize::from(team(me))].push(card);
                s.note(Event::SentToBench { seat: me, card });
                s.after_bench(me, catcher);
            }
            (Phase::Block { .. }, Action::LeadBy { seat }) => {
                s.note(Event::LedBy { seat });
                s.lead(seat);
            }
            (Phase::Catch { next, .. }, Action::Retrieve { card, to }) => {
                remove(&mut s.benches[usize::from(team(me))], card);
                s.hands[usize::from(to)].push(card);
                s.hands[usize::from(to)].sort();
                s.note(Event::Retrieved { seat: to, card });
                s.lead(next);
            }
            (Phase::Catch { next, .. }, Action::NoRetrieve) => s.lead(next),
            (Phase::TimeoutPlace { caller }, Action::Exchange { card }) => {
                remove(&mut s.hands[i], card);
                s.chosen[i] = Some(card);
                s.decided[i] = true;
                if s.simultaneous_done() {
                    s.start_picks(caller);
                }
            }
            (Phase::TimeoutPlace { caller }, Action::Keep) => {
                s.decided[i] = true;
                if s.simultaneous_done() {
                    s.start_picks(caller);
                }
            }
            (Phase::TimeoutPick { .. }, Action::Take { card }) => {
                remove(&mut s.benches[usize::from(team(me))], card);
                s.hands[i].push(card);
                s.hands[i].sort();
                s.note(Event::Took { seat: me, card });
                if let Phase::TimeoutPick { queue } = &mut s.phase {
                    queue.remove(0);
                }
                s.settle_picks();
            }
            _ => return Err(Illegal::new("Ce coup n'est pas permis maintenant.")),
        }
        Ok(())
    }

    fn view(s: &State, viewer: Viewer) -> View {
        View::of(s, viewer)
    }

    /// The team with two match points ranks first.
    fn outcome(s: &State) -> Option<Outcome> {
        s.winner
            .map(|w| Outcome::Ranked((0..PLAYERS).map(|seat| u8::from(team(seat) != w)).collect()))
    }

    /// The first legal action: a card to the bench or partner, the lowest
    /// play, no exchange, no card back, oneself to lead.
    fn timeout_action(s: &State, seat: Seat) -> Option<Action> {
        let legal = Self::legal_actions(s, seat);
        if legal.contains(&Action::Keep) {
            return Some(Action::Keep);
        }
        if legal.contains(&Action::NoRetrieve) {
            return Some(Action::NoRetrieve);
        }
        legal
            .iter()
            .filter(|a| matches!(a, Action::Play { .. }))
            .min_by_key(|a| match a {
                Action::Play { rank, .. } => *rank,
                _ => u8::MAX,
            })
            .or(legal.first())
            .cloned()
    }
}
