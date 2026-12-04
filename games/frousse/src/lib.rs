//! La Frousse: push-your-luck card game for 2 to 5 players. Three journeys
//! into a dungeon: draw cards from two piles for treasure, leave in time,
//! and do not be the one who reveals the third monster. Rules and their
//! sources: RULES.md.

mod heuristics;
pub mod testing;
mod view;

pub use view::{CardView, EventView, JourneyView, PileView, SeatView, View};

use ludo_core::{Determinize, Game, GameMeta, Illegal, Outcome, Pending, Seat, Viewer};
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

pub struct Frousse;

/// [R] Journeys in a game.
pub const JOURNEYS: u8 = 3;
/// [R] A journey ends when this many monsters have been revealed in it.
pub const MONSTERS_PER_JOURNEY: usize = 3;
/// Events kept for the table to read.
pub const RECENT: usize = 6;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {}

/// A card. Its back shows its stars, which everyone sees on top of a pile
/// and in front of a player; its face shows a monster or the points of a
/// treasure.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Card {
    /// 1 to 3.
    pub stars: u8,
    /// Points of a treasure; 0 for a monster.
    pub points: u8,
}

impl Card {
    pub fn monster(stars: u8) -> Self {
        Card { stars, points: 0 }
    }

    pub fn treasure(stars: u8, points: u8) -> Self {
        Card { stars, points }
    }

    pub fn is_monster(self) -> bool {
        self.points == 0
    }
}

/// [R] The 36 cards: per star level s, 3 treasures of each of 2s-1, 2s,
/// 2s+1 points, and s+1 monsters.
pub fn full_deck() -> Vec<Card> {
    let mut out = Vec::new();
    for stars in 1..=3u8 {
        for points in 2 * stars - 1..=2 * stars + 1 {
            for _ in 0..3 {
                out.push(Card::treasure(stars, points));
            }
        }
        for _ in 0..=stars {
            out.push(Card::monster(stars));
        }
    }
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Action {
    /// [R] Take the top card of a pile (0 or 1).
    Draw(u8),
    /// [R] Both tops show one star: take this pile's card, then, unless it
    /// is a monster, the other pile's.
    DrawBoth(u8),
    /// [R] Go home with this journey's treasures.
    Leave,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Event {
    Drew {
        seat: u8,
        pile: u8,
        card: Card,
    },
    Left {
        seat: u8,
        cards: u8,
    },
    /// [R] This seat revealed the third monster and loses its treasures.
    Ambushed {
        seat: u8,
        lost: Vec<Card>,
    },
    /// [R] Still in the dungeon at the third monster: keeps one treasure.
    Fled {
        seat: u8,
        kept: Card,
        lost: Vec<Card>,
    },
    /// [R] A journey is over; `first` starts the next one.
    JourneyOver {
        journey: u8,
        first: u8,
    },
}

/// How a seat's journey ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Fate {
    /// Left with every treasure.
    Home,
    /// Revealed the third monster: lost everything.
    Ambushed,
    /// Still inside at the third monster: kept one treasure.
    Fled,
}

/// A finished journey: what each seat brought home.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Journey {
    pub fates: Vec<Fate>,
    pub gains: Vec<Vec<Card>>,
    pub monsters: Vec<Card>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct State {
    pub players: u8,
    /// Journeys finished; the game is over at `JOURNEYS`.
    pub journey: u8,
    pub turn: u8,
    /// The two draw piles; the top is the last card.
    pub piles: [Vec<Card>; 2],
    pub inside: Vec<bool>,
    /// This journey's treasures, by seat (face down).
    pub hands: Vec<Vec<Card>>,
    pub fates: Vec<Option<Fate>>,
    /// Treasures brought home in earlier journeys, by seat (face down).
    pub safe: Vec<Vec<Card>>,
    /// Monsters revealed in this journey.
    pub monsters: Vec<Card>,
    /// Monsters of earlier journeys, out of the game.
    pub banished: Vec<Card>,
    /// The last seat to leave this journey.
    pub last_out: u8,
    pub history: Vec<Journey>,
    /// The last events, oldest first (at most `RECENT`).
    pub recent: Vec<Event>,
    /// Seed of the shuffles: never in a view.
    pub seed: u64,
    pub shuffles: u32,
}

/// Fisher–Yates drawing `u32`s, so that wasm32 and native agree.
fn shuffle<R: Rng + ?Sized>(cards: &mut [Card], rng: &mut R) {
    for i in (1..cards.len()).rev() {
        let j = (rng.gen::<u32>() % (i as u32 + 1)) as usize;
        cards.swap(i, j);
    }
}

/// [R] The best treasure to keep: most points, then most stars (it breaks
/// ties at the end).
pub fn best_treasure(cards: &[Card]) -> Option<Card> {
    cards.iter().copied().max_by_key(|c| (c.points, c.stars))
}

/// [R] What decides the winner: points, then three-, two- and one-star
/// treasures.
pub fn standing(cards: &[Card]) -> (u32, usize, usize, usize) {
    let count = |s: u8| cards.iter().filter(|c| c.stars == s).count();
    (
        cards.iter().map(|c| u32::from(c.points)).sum(),
        count(3),
        count(2),
        count(1),
    )
}

impl State {
    pub fn over(&self) -> bool {
        self.journey >= JOURNEYS
    }

    /// Records an event, forgetting the oldest beyond `RECENT`.
    fn note(&mut self, event: Event) {
        self.recent.push(event);
        if self.recent.len() > RECENT {
            self.recent.remove(0);
        }
    }

    pub fn top(&self, pile: usize) -> Option<Card> {
        self.piles[pile].last().copied()
    }

    /// [R] Both tops show one star: one may take both.
    pub fn may_draw_both(&self) -> bool {
        self.top(0).is_some_and(|c| c.stars == 1) && self.top(1).is_some_and(|c| c.stars == 1)
    }

    fn rng(&mut self) -> ChaCha8Rng {
        let k = self.shuffles;
        self.shuffles += 1;
        ChaCha8Rng::seed_from_u64(self.seed ^ u64::from(k).wrapping_mul(0x9E37_79B9_7F4A_7C15))
    }

    /// [R] Shuffles `cards` and splits them into two piles.
    fn deal(&mut self, mut cards: Vec<Card>) {
        let mut rng = self.rng();
        shuffle(&mut cards, &mut rng);
        let second = cards.split_off(cards.len().div_ceil(2));
        self.piles = [cards, second];
    }

    /// The next seat after `seat` still inside, clockwise.
    fn next_inside(&self, seat: u8) -> Option<u8> {
        (1..=self.players)
            .map(|k| (seat + k) % self.players)
            .find(|&x| self.inside[usize::from(x)])
    }

    /// Takes the top of `pile` for the seat to play; true if that revealed
    /// the third monster (the journey is then over).
    fn draw(&mut self, pile: usize) -> bool {
        let seat = self.turn;
        let card = self.piles[pile].pop().expect("pile checked");
        self.note(Event::Drew {
            seat,
            pile: pile as u8,
            card,
        });
        if card.is_monster() {
            self.monsters.push(card);
            if self.monsters.len() >= MONSTERS_PER_JOURNEY {
                self.ambush(seat);
                return true;
            }
        } else {
            self.hands[usize::from(seat)].push(card);
        }
        false
    }

    /// [R] The third monster: the revealer loses everything, the others
    /// still inside keep their best treasure; lost treasures go back.
    fn ambush(&mut self, revealer: u8) {
        let mut back = Vec::new();
        for seat in 0..self.players {
            let i = usize::from(seat);
            if !self.inside[i] {
                continue;
            }
            let hand = std::mem::take(&mut self.hands[i]);
            if seat == revealer {
                self.fates[i] = Some(Fate::Ambushed);
                self.note(Event::Ambushed {
                    seat,
                    lost: hand.clone(),
                });
                back.extend(hand);
            } else {
                self.fates[i] = Some(Fate::Fled);
                let mut lost = hand;
                if let Some(kept) = best_treasure(&lost) {
                    let at = lost.iter().position(|&c| c == kept).expect("in hand");
                    lost.remove(at);
                    self.hands[i].push(kept);
                    self.note(Event::Fled {
                        seat,
                        kept,
                        lost: lost.clone(),
                    });
                }
                back.extend(lost);
            }
            self.inside[i] = false;
        }
        self.end_journey(revealer, back);
    }

    /// [R] Treasures go home; the piles and `returned` are shuffled
    /// together and split again; `first` starts the next journey.
    fn end_journey(&mut self, first: u8, returned: Vec<Card>) {
        let n = usize::from(self.players);
        let gains: Vec<Vec<Card>> = self.hands.iter_mut().map(std::mem::take).collect();
        for (safe, gain) in self.safe.iter_mut().zip(&gains) {
            safe.extend(gain);
        }
        let monsters = std::mem::take(&mut self.monsters);
        self.history.push(Journey {
            fates: self.fates.iter().map(|f| f.unwrap_or(Fate::Home)).collect(),
            gains,
            monsters: monsters.clone(),
        });
        self.banished.extend(monsters);
        self.note(Event::JourneyOver {
            journey: self.journey,
            first,
        });
        self.journey += 1;
        self.fates = vec![None; n];
        let mut cards: Vec<Card> = self.piles.iter_mut().flat_map(std::mem::take).collect();
        cards.extend(returned);
        if self.over() {
            self.piles = [cards, Vec::new()];
            self.inside = vec![false; n];
            return;
        }
        self.inside = vec![true; n];
        self.turn = first;
        self.deal(cards);
    }

    /// After the seat to play acted: the next one inside, or the journey
    /// ends when everyone has left.
    fn pass(&mut self) {
        match self.next_inside(self.turn) {
            Some(next) => self.turn = next,
            None => self.end_journey(self.last_out, Vec::new()),
        }
    }

    /// Every card of `seat` (home and this journey).
    pub fn cards_of(&self, seat: usize) -> Vec<Card> {
        let mut all = self.safe[seat].clone();
        all.extend(&self.hands[seat]);
        all
    }
}

impl Game for Frousse {
    type State = State;
    type Action = Action;
    type View = View;
    type Config = Config;

    fn meta() -> GameMeta {
        GameMeta {
            id: "frousse",
            name: "La Frousse",
            min_players: 2,
            max_players: 5,
            hidden_info: true,
            clock: true,
        }
    }

    fn new(_config: &Config, players: u8, seed: u64) -> State {
        let n = usize::from(players);
        let mut s = State {
            players,
            journey: 0,
            turn: 0,
            piles: [Vec::new(), Vec::new()],
            inside: vec![true; n],
            hands: vec![Vec::new(); n],
            fates: vec![None; n],
            safe: vec![Vec::new(); n],
            monsters: Vec::new(),
            banished: Vec::new(),
            last_out: 0,
            history: Vec::new(),
            recent: Vec::new(),
            seed,
            shuffles: 0,
        };
        s.deal(full_deck());
        s
    }

    fn pending(s: &State) -> Pending {
        if s.over() {
            Pending::none()
        } else {
            Pending::one(Seat(s.turn))
        }
    }

    fn legal_actions(s: &State, seat: Seat) -> Vec<Action> {
        if s.over() || seat.0 != s.turn {
            return Vec::new();
        }
        let mut out: Vec<Action> = (0..2u8)
            .filter(|&p| !s.piles[usize::from(p)].is_empty())
            .map(Action::Draw)
            .collect();
        if s.may_draw_both() {
            out.extend([Action::DrawBoth(0), Action::DrawBoth(1)]);
        }
        out.push(Action::Leave);
        out
    }

    fn apply(s: &mut State, seat: Seat, action: &Action) -> Result<(), Illegal> {
        if s.over() {
            return Err(Illegal::new("La partie est terminée."));
        }
        if seat.0 != s.turn {
            return Err(Illegal::new("Ce n'est pas ton tour."));
        }
        match *action {
            Action::Draw(p) | Action::DrawBoth(p) if p > 1 => {
                return Err(Illegal::new("Il n'y a que deux pioches."));
            }
            Action::Draw(p) if s.piles[usize::from(p)].is_empty() => {
                return Err(Illegal::new("Cette pioche est vide."));
            }
            Action::DrawBoth(_) if !s.may_draw_both() => {
                return Err(Illegal::new(
                    "On ne prend les deux cartes que si elles montrent toutes deux une étoile.",
                ));
            }
            _ => {}
        }
        match *action {
            Action::Draw(p) => {
                if !s.draw(usize::from(p)) {
                    s.pass();
                }
            }
            Action::DrawBoth(p) => {
                let first = usize::from(p);
                let monster = s.top(first).is_some_and(Card::is_monster);
                if s.draw(first) {
                    return Ok(());
                }
                if !monster && s.draw(1 - first) {
                    return Ok(());
                }
                s.pass();
            }
            Action::Leave => {
                let i = usize::from(seat.0);
                s.inside[i] = false;
                s.fates[i] = Some(Fate::Home);
                s.last_out = seat.0;
                s.note(Event::Left {
                    seat: seat.0,
                    cards: s.hands[i].len() as u8,
                });
                s.pass();
            }
        }
        Ok(())
    }

    fn view(s: &State, viewer: Viewer) -> View {
        View::of(s, viewer)
    }

    /// [R] Most points, then most three-, two-, one-star treasures; else a
    /// tie.
    fn outcome(s: &State) -> Option<Outcome> {
        s.over().then(|| {
            let keys: Vec<_> = (0..usize::from(s.players))
                .map(|i| standing(&s.safe[i]))
                .collect();
            Outcome::Ranked(
                keys.iter()
                    .map(|mine| keys.iter().filter(|o| *o > mine).count() as u8)
                    .collect(),
            )
        })
    }

    /// Going home is always safe.
    fn timeout_action(s: &State, seat: Seat) -> Option<Action> {
        (!s.over() && seat.0 == s.turn).then_some(Action::Leave)
    }
}

impl Determinize for Frousse {
    /// The observer knows its own treasures, the monsters revealed, the
    /// backs (stars) of every treasure in front of a player and of each
    /// pile's top, and the size of the piles. Everything else is redrawn:
    /// the other seats' treasures keep their stars, the tops keep theirs.
    fn determinize<R: Rng + ?Sized>(s: &State, observer: Seat, rng: &mut R) -> State {
        let mut d = s.clone();
        d.seed = rng.gen();
        let others: Vec<usize> = (0..usize::from(s.players))
            .filter(|&i| i != observer.index() && !s.over())
            .collect();
        let mut pool: Vec<Card> = d.piles.iter().flatten().copied().collect();
        for &i in &others {
            pool.extend(&d.hands[i]);
            pool.extend(&d.safe[i]);
        }
        shuffle(&mut pool, rng);
        for &i in &others {
            for slot in d.hands[i].iter_mut().chain(d.safe[i].iter_mut()) {
                let stars = slot.stars;
                *slot = take(&mut pool, &|c: Card| !c.is_monster() && c.stars == stars);
            }
        }
        let tops: Vec<Option<u8>> = (0..2).map(|p| s.top(p).map(|c| c.stars)).collect();
        let mut new_tops = Vec::new();
        for stars in &tops {
            new_tops.push(stars.map(|st| take(&mut pool, &|c: Card| c.stars == st)));
        }
        shuffle(&mut pool, rng);
        for (p, top) in new_tops.into_iter().enumerate() {
            let len = s.piles[p].len();
            let mut pile: Vec<Card> = pool.drain(..len.saturating_sub(1)).collect();
            pile.extend(top);
            d.piles[p] = pile;
        }
        d
    }
}

/// Removes from `pool` the first card that `ok` accepts.
fn take(pool: &mut Vec<Card>, ok: &dyn Fn(Card) -> bool) -> Card {
    let at = pool.iter().position(|&c| ok(c)).expect("consistent state");
    pool.swap_remove(at)
}
