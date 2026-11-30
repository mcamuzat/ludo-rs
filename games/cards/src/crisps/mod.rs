//! Crisps! (Shreesh Bhat, v1.0): a two-player climbing-shedding game on 40
//! cards, 1 to 9 and C four times each. A round ends at the first pass; the
//! players then draw, the one who did not pass choosing between the face-up
//! card and the top of the pile. Emptying one's hand scores a point; three
//! points win. Rules and their source: RULES.md, where [X] is the rulebook.

mod determinize;
mod heuristics;
pub mod testing;
mod view;

pub use view::View;

use ludo_core::{Game, GameMeta, Illegal, Outcome, Pending, Seat, Viewer};
use serde::{Deserialize, Serialize};

use crate::deck::shuffled;
use crate::standings;

pub struct Crisps;

/// A card is its rank, 1 to 10; 10 is the C, the highest.
pub type Card = u8;
/// [X] The C, highest rank, kept out of straights and stairs.
pub const C: Card = 10;
/// [X] Twelve cards each.
pub const HAND: usize = 12;
/// [X] Four cards set aside face down at each deal.
pub const SET_ASIDE: usize = 4;
/// [X] The first to three points wins.
pub const TARGET: u8 = 3;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Config {}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Kind {
    Single,
    Pair,
    /// [X] Three or more consecutive singles, no C.
    Straight,
    /// [X] Two or more consecutive pairs, no C.
    Stair,
    /// [X] Special.
    Triple,
    /// [X] Special.
    Quad,
}

/// A combination: cards have no suit, so its kind, lowest rank and length
/// say which cards it takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Combo {
    pub kind: Kind,
    pub low: Card,
    /// Ranks in a straight or a stair; 1 otherwise.
    pub len: u8,
}

impl Combo {
    pub fn special(self) -> bool {
        matches!(self.kind, Kind::Triple | Kind::Quad)
    }

    /// How many of each rank it takes.
    fn copies(self) -> u8 {
        match self.kind {
            Kind::Single | Kind::Straight => 1,
            Kind::Pair | Kind::Stair => 2,
            Kind::Triple => 3,
            Kind::Quad => 4,
        }
    }

    pub fn size(self) -> usize {
        usize::from(self.copies()) * usize::from(self.len)
    }

    pub fn cards(self) -> Vec<Card> {
        (self.low..self.low + self.len)
            .flat_map(|r| std::iter::repeat_n(r, usize::from(self.copies())))
            .collect()
    }

    /// [X] Whether it may follow `prev`. A standard combination: same type
    /// and length, same or higher rank. A special one: on a single C or a
    /// pair of Cs, or on a shorter special, or on a special of the same
    /// length and a lower rank.
    pub fn beats(self, prev: Combo) -> bool {
        match (prev.special(), self.special()) {
            (false, false) => {
                self.kind == prev.kind && self.len == prev.len && self.low >= prev.low
            }
            (false, true) => matches!(prev.kind, Kind::Single | Kind::Pair) && prev.low == C,
            (true, true) => {
                self.size() > prev.size() || (self.size() == prev.size() && self.low > prev.low)
            }
            (true, false) => false,
        }
    }
}

/// Every combination `hand` can make.
pub fn combos(hand: &[Card]) -> Vec<Combo> {
    let mut count = [0u8; 11];
    for &c in hand {
        count[usize::from(c)] += 1;
    }
    let mut out = Vec::new();
    for low in 1..=C {
        let n = count[usize::from(low)];
        for (kind, need) in [
            (Kind::Single, 1),
            (Kind::Pair, 2),
            (Kind::Triple, 3),
            (Kind::Quad, 4),
        ] {
            if n >= need {
                out.push(Combo { kind, low, len: 1 });
            }
        }
        for (kind, need, min) in [(Kind::Straight, 1, 3), (Kind::Stair, 2, 2)] {
            let mut len = 0u8;
            while low + len < C && count[usize::from(low + len)] >= need {
                len += 1;
                if len >= min {
                    out.push(Combo { kind, low, len });
                }
            }
        }
    }
    out.sort();
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Action {
    Play {
        combo: Combo,
    },
    Pass,
    /// [X] The player who did not pass takes the face-up card; the other
    /// gets the top of the pile.
    TakeFaceUp,
    /// The player who did not pass takes the top of the pile; the other
    /// gets the face-up card.
    TakeTop,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Phase {
    Play,
    /// The player who did not pass chooses its card.
    Draw,
    Over,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LastRound {
    pub plays: Vec<(Seat, Combo)>,
    pub passer: Seat,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LastDraw {
    pub chooser: Seat,
    /// The face-up card, which went to the chooser or to the other.
    pub face_up: Card,
    pub took_face_up: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LastDeal {
    pub winner: Seat,
    /// The final round, its last combination emptying the winner's hand.
    pub plays: Vec<(Seat, Combo)>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct State {
    pub config: Config,
    /// The deals come from it: never in a view.
    pub seed: u64,
    /// From 0.
    pub deal: u8,
    pub scores: Vec<u8>,
    /// Sorted.
    pub hands: Vec<Vec<Card>>,
    /// Cards each hand is known to hold (face-up cards drawn, not played
    /// since): public.
    pub known: Vec<Vec<Card>>,
    /// The draw pile, its top last: seen by no one.
    pub pile: Vec<Card>,
    /// Seen by no one.
    pub set_aside: Vec<Card>,
    pub face_up: Option<Card>,
    /// The combinations of the round, in order.
    pub table: Vec<(Seat, Combo)>,
    pub phase: Phase,
    /// `None` once the game is over.
    pub turn: Option<Seat>,
    /// Who started the current deal.
    pub deal_starter: Seat,
    pub last_round: Option<LastRound>,
    pub last_draw: Option<LastDraw>,
    pub last_deal: Option<LastDeal>,
}

pub fn other(seat: Seat) -> Seat {
    Seat(1 - seat.0)
}

/// [X] 1 to 9 and C, four of each.
pub fn pack() -> Vec<Card> {
    (1..=C).flat_map(|r| [r; 4]).collect()
}

fn remove_one(cards: &mut Vec<Card>, card: Card) -> bool {
    match cards.iter().position(|&c| c == card) {
        Some(at) => {
            cards.remove(at);
            true
        }
        None => false,
    }
}

fn insert_sorted(cards: &mut Vec<Card>, card: Card) {
    let at = cards.partition_point(|&c| c <= card);
    cards.insert(at, card);
}

impl State {
    /// [X] Shuffle, twelve cards each, four set aside from the pile, one
    /// turned face up.
    fn deal_cards(&mut self, starter: Seat) {
        let seed = self.seed ^ u64::from(self.deal).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let mut pack = shuffled(pack(), seed);
        let mut hands = vec![Vec::new(); 2];
        for k in 0..2 * HAND {
            let seat = if k % 2 == 0 { starter } else { other(starter) };
            hands[seat.index()].push(pack.pop().expect("40 cards"));
        }
        for h in &mut hands {
            h.sort_unstable();
        }
        self.hands = hands;
        self.known = vec![Vec::new(); 2];
        self.set_aside = pack.split_off(pack.len() - SET_ASIDE);
        self.face_up = pack.pop();
        self.pile = pack;
        self.table.clear();
        self.phase = Phase::Play;
        self.turn = Some(starter);
        self.deal_starter = starter;
    }

    /// The combination to beat, if the round has begun.
    pub fn to_beat(&self) -> Option<Combo> {
        self.table.last().map(|&(_, c)| c)
    }

    /// Plays first (ascending), then the pass when it is allowed.
    pub fn moves(&self, seat: Seat) -> Vec<Action> {
        if self.turn != Some(seat) {
            return Vec::new();
        }
        match self.phase {
            Phase::Over => Vec::new(),
            Phase::Draw => vec![Action::TakeFaceUp, Action::TakeTop],
            Phase::Play => {
                let prev = self.to_beat();
                let mut out: Vec<Action> = combos(&self.hands[seat.index()])
                    .into_iter()
                    .filter(|c| prev.is_none_or(|p| c.beats(p)))
                    .map(|combo| Action::Play { combo })
                    .collect();
                // [X] The start player must play.
                if prev.is_some() {
                    out.push(Action::Pass);
                }
                out
            }
        }
    }

    fn play(&mut self, seat: Seat, combo: Combo) {
        let i = seat.index();
        for card in combo.cards() {
            remove_one(&mut self.hands[i], card);
            remove_one(&mut self.known[i], card);
        }
        self.table.push((seat, combo));
        if !self.hands[i].is_empty() {
            self.turn = Some(other(seat));
            return;
        }
        // [X] The deal ends at once; no draw.
        self.scores[i] += 1;
        self.last_deal = Some(LastDeal {
            winner: seat,
            plays: std::mem::take(&mut self.table),
        });
        self.last_round = None;
        self.last_draw = None;
        if self.scores[i] >= TARGET {
            self.phase = Phase::Over;
            self.turn = None;
            return;
        }
        // [X] The lower score starts; on a tie, the one who did not start
        // the deal just played.
        let starter = match self.scores[0].cmp(&self.scores[1]) {
            std::cmp::Ordering::Less => Seat(0),
            std::cmp::Ordering::Greater => Seat(1),
            std::cmp::Ordering::Equal => other(self.deal_starter),
        };
        self.deal += 1;
        self.deal_cards(starter);
    }

    /// [X] A pass ends the round; the other player starts the next one,
    /// after the draw if cards remain.
    fn pass(&mut self, seat: Seat) {
        let chooser = other(seat);
        self.last_round = Some(LastRound {
            plays: std::mem::take(&mut self.table),
            passer: seat,
        });
        self.last_draw = None;
        self.turn = Some(chooser);
        self.phase = match (self.face_up, self.pile.is_empty()) {
            (Some(_), false) => Phase::Draw,
            (Some(card), true) => {
                // Not reached with 40 cards (the pile holds an odd number);
                // the chooser takes the last card.
                self.give(chooser, card, true);
                self.face_up = None;
                Phase::Play
            }
            (None, _) => Phase::Play,
        };
    }

    fn give(&mut self, seat: Seat, card: Card, public: bool) {
        insert_sorted(&mut self.hands[seat.index()], card);
        if public {
            insert_sorted(&mut self.known[seat.index()], card);
        }
    }

    /// [X] The chooser's card, the other one to the passer, then a new
    /// face-up card if the pile has one.
    fn draw(&mut self, chooser: Seat, face_up: bool) {
        let up = self.face_up.take().expect("a face-up card");
        let top = self.pile.pop().expect("a pile");
        let passer = other(chooser);
        if face_up {
            self.give(chooser, up, true);
            self.give(passer, top, false);
        } else {
            self.give(chooser, top, false);
            self.give(passer, up, true);
        }
        self.last_draw = Some(LastDraw {
            chooser,
            face_up: up,
            took_face_up: face_up,
        });
        self.face_up = self.pile.pop();
        self.phase = Phase::Play;
    }
}

/// [X] The chance of winning the match from these scores if each deal is a
/// coin flip.
pub fn match_chance(mine: u8, theirs: u8) -> f64 {
    let (a, b) = (TARGET.saturating_sub(mine), TARGET.saturating_sub(theirs));
    fn f(a: u8, b: u8) -> f64 {
        match (a, b) {
            (0, _) => 1.0,
            (_, 0) => 0.0,
            _ => 0.5 * f(a - 1, b) + 0.5 * f(a, b - 1),
        }
    }
    f(a, b)
}

impl Game for Crisps {
    type State = State;
    type Action = Action;
    type View = View;
    type Config = Config;

    fn meta() -> GameMeta {
        GameMeta {
            id: "cards-crisps",
            name: "Crisps!",
            min_players: 2,
            max_players: 2,
            hidden_info: true,
            clock: true,
        }
    }

    fn check_config(_config: &Config, players: u8) -> Result<(), Illegal> {
        if players != 2 {
            return Err(Illegal::new("Crisps! se joue à 2 joueurs."));
        }
        Ok(())
    }

    /// ❓ [X] lets the hungrier player start the first deal: seat 0.
    fn new(config: &Config, _players: u8, seed: u64) -> State {
        let mut s = State {
            config: config.clone(),
            seed,
            deal: 0,
            scores: vec![0; 2],
            hands: Vec::new(),
            known: Vec::new(),
            pile: Vec::new(),
            set_aside: Vec::new(),
            face_up: None,
            table: Vec::new(),
            phase: Phase::Play,
            turn: None,
            deal_starter: Seat(0),
            last_round: None,
            last_draw: None,
            last_deal: None,
        };
        s.deal_cards(Seat(0));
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
        match (*action, s.phase) {
            (Action::Play { combo }, Phase::Play) => {
                if !combos(&s.hands[seat.index()]).contains(&combo) {
                    return Err(Illegal::new("Tu n'as pas ces cartes."));
                }
                if s.to_beat().is_some_and(|p| !combo.beats(p)) {
                    return Err(Illegal::new("Cette combinaison ne bat pas la précédente."));
                }
                s.play(seat, combo);
            }
            (Action::Pass, Phase::Play) => {
                if s.table.is_empty() {
                    return Err(Illegal::new(
                        "Tu commences la manche : joue une combinaison.",
                    ));
                }
                s.pass(seat);
            }
            (Action::TakeFaceUp | Action::TakeTop, Phase::Draw) => {
                s.draw(seat, *action == Action::TakeFaceUp);
            }
            (Action::TakeFaceUp | Action::TakeTop, _) => {
                return Err(Illegal::new("Ce n'est pas le moment de piocher."));
            }
            _ => return Err(Illegal::new("Choisis d'abord ta carte.")),
        }
        Ok(())
    }

    fn view(s: &State, viewer: Viewer) -> View {
        View::of(s, viewer)
    }

    fn outcome(s: &State) -> Option<Outcome> {
        (s.phase == Phase::Over).then(|| Outcome::Ranked(standings(&s.scores)))
    }

    fn timeout_action(s: &State, seat: Seat) -> Option<Action> {
        let moves = s.moves(seat);
        if moves.contains(&Action::Pass) {
            return Some(Action::Pass);
        }
        moves.into_iter().next()
    }
}
