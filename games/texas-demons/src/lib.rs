//! Texas Demons (Sean Ross, v1.0.0): a must-follow trick-taker with
//! double-nine dominoes, Texas 42's tricks with Yokai Septet's scoring.
//! Capture five Demons (doubles) before taking too many tricks. Four
//! players in fixed partnerships, or two with bone stacks. Rules and their
//! source: RULES.md, where [T] is the rule booklet.

mod determinize;
mod heuristics;
pub mod testing;
mod view;

pub use view::View;

use std::fmt;

use cards::deck::shuffled;
use ludo_core::{Game, GameMeta, Illegal, Outcome, Pending, Seat, Viewer};
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

pub struct TexasDemons;

/// [T] The first partnership to 11 VPs wins.
pub const TARGET: u32 = 11;
/// [T] Five Demons win a round.
pub const DEMONS_TO_WIN: usize = 5;
/// [T] Bone stacks at two players.
pub const BONES: usize = 6;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Config {}

/// A domino, the higher number first. Serialized `[hi, lo]`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Tile(pub u8, pub u8);

impl Tile {
    pub fn new(a: u8, b: u8) -> Self {
        Tile(a.max(b), a.min(b))
    }

    pub fn is_double(self) -> bool {
        self.0 == self.1
    }

    fn has(self, n: u8) -> bool {
        self.0 == n || self.1 == n
    }

    /// The number paired with `n` on the tile (`n` itself on its double).
    fn other(self, n: u8) -> u8 {
        if self.0 == n {
            self.1
        } else {
            self.0
        }
    }
}

impl fmt::Display for Tile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}-{}", self.0, self.1)
    }
}

/// [T] The 46 Playing Tiles: a double-nine set without the single blanks
/// (1-0 to 9-0, the Suit Tiles). The double blank stays.
pub fn playing_tiles() -> Vec<Tile> {
    (0..=9u8)
        .flat_map(|a| (0..=a).map(move |b| Tile(a, b)))
        .filter(|t| t.1 != 0 || t.0 == 0)
        .collect()
}

/// A suit: the trump suit, or one of the numbers 1 to 9.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Suit {
    Trump,
    Number(u8),
}

impl Suit {
    /// 0 for trumps, else the number: an index into `void`.
    fn index(self) -> usize {
        match self {
            Suit::Trump => 0,
            Suit::Number(n) => usize::from(n),
        }
    }
}

/// [T] Every tile holding the trump number is a trump, and only a trump;
/// so is the double blank.
pub fn is_trump(tile: Tile, trump: u8) -> bool {
    tile.has(trump) || tile == Tile(0, 0)
}

/// [T] A led tile's suit: trumps, or its higher number.
pub fn led_suit(tile: Tile, trump: u8) -> Suit {
    if is_trump(tile, trump) {
        Suit::Trump
    } else {
        Suit::Number(tile.0)
    }
}

/// Whether a hand known void in the suits of `void` (0: trumps) cannot
/// hold `tile`: a trump would have followed trumps, any other tile either
/// of its numbers.
pub(crate) fn void_excludes(void: &[bool; 10], tile: Tile, trump: u8) -> bool {
    if is_trump(tile, trump) {
        void[0]
    } else {
        void[usize::from(tile.0)] || void[usize::from(tile.1)]
    }
}

/// [T] Whether `tile` follows `suit`.
pub fn follows(tile: Tile, suit: Suit, trump: u8) -> bool {
    match suit {
        Suit::Trump => is_trump(tile, trump),
        Suit::Number(n) => !is_trump(tile, trump) && tile.has(n),
    }
}

/// [T] Rank inside a suit: the other number, highest first (a double
/// ranks as its own number); the double blank is the lowest trump.
pub fn rank_in(tile: Tile, suit: Suit, trump: u8) -> i8 {
    match suit {
        Suit::Trump if tile == Tile(0, 0) => -1,
        Suit::Trump => tile.other(trump) as i8,
        Suit::Number(n) => tile.other(n) as i8,
    }
}

/// Sorting key for display: trumps by rank, other tiles by their higher
/// number then the lower.
pub(crate) fn rank_key(tile: Tile, trump: u8) -> i8 {
    if is_trump(tile, trump) {
        rank_in(tile, Suit::Trump, trump)
    } else {
        tile.0 as i8
    }
}

/// [T] The trump Demons (the double blank and the trump double) are worth
/// nothing, every other Demon one VP.
pub fn demon_points(demons: &[Tile], trump: u8) -> u32 {
    demons
        .iter()
        .filter(|t| t.is_double() && !is_trump(**t, trump))
        .count() as u32
}

/// [T] At two players: a face-down tile under a face-up one; the face-up
/// tile can be played as from the hand, the other is turned up after the
/// trick.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bone {
    pub up: Option<Tile>,
    pub down: Option<Tile>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Action {
    /// Two players, before play: turn a bone stack over (a Demon on top).
    Swap {
        stack: u8,
    },
    /// Done turning stacks over.
    Ready,
    /// Four players, before play: the two tiles given to the partner.
    Pass {
        tiles: [Tile; 2],
    },
    /// The Picker names who leads the first trick.
    Lead {
        seat: Seat,
    },
    Play {
        tile: Tile,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Phase {
    Swap,
    Pass,
    Lead,
    Play,
    Over,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LastTrick {
    pub tiles: Vec<(Seat, Tile)>,
    pub winner: Seat,
}

/// How a round was won.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Reason {
    /// Five Demons or more.
    Demons,
    /// The other side took too many tricks.
    Tricks,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundEnd {
    /// The winning side (0 or 1).
    pub winner: u8,
    pub reason: Reason,
    pub points: u32,
    /// Demons of each side at the end.
    pub demons: Vec<Vec<Tile>>,
    /// The Leftovers, when turned up.
    pub leftovers: Vec<Tile>,
    /// Demons taken from the losers' hands.
    pub from_hands: Vec<Tile>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct State {
    pub config: Config,
    pub players: u8,
    /// Every deal comes from it: never in a view.
    pub seed: u64,
    /// From 0.
    pub round: u32,
    pub trump: u8,
    pub picker: Seat,
    pub phase: Phase,
    pub hands: Vec<Vec<Tile>>,
    /// Two players only, six each.
    pub bones: Vec<Vec<Bone>>,
    /// One stack of two at four players, two at two. Face down.
    pub leftovers: Vec<Vec<Tile>>,
    /// Two players: stacks already turned over this round.
    pub swapped: Vec<Vec<bool>>,
    /// Four players: the choice of each seat, secret until all have chosen.
    pub passes: Vec<Option<[Tile; 2]>>,
    /// Four players: what each seat gave its partner this round.
    pub gave: Vec<Option<[Tile; 2]>>,
    /// The trick being played, in order.
    pub trick: Vec<(Seat, Tile)>,
    pub last_trick: Option<LastTrick>,
    /// By side: tricks taken this round.
    pub tricks: Vec<u8>,
    /// By side: Demons captured this round, face up.
    pub demons: Vec<Vec<Tile>>,
    /// By side.
    pub scores: Vec<u32>,
    /// `void[seat][suit]` (0: trumps): the seat did not follow, so its hand
    /// holds none (public).
    pub void: Vec<[bool; 10]>,
    /// Who must act in the swap, lead and play phases.
    pub turn: Option<Seat>,
    pub last_round: Option<RoundEnd>,
}

impl State {
    /// [T] Partners sit across: seats 0 and 2 against 1 and 3. At two
    /// players each seat is its own side.
    pub fn side(&self, seat: Seat) -> usize {
        seat.index() % 2
    }

    pub fn partner(&self, seat: Seat) -> Option<Seat> {
        (self.players == 4).then(|| Seat((seat.0 + 2) % 4))
    }

    fn next(&self, seat: Seat) -> Seat {
        Seat((seat.0 + 1) % self.players)
    }

    /// [T] The round is lost on the sixth trick at four players, the
    /// eleventh at two.
    pub fn too_many_tricks(&self) -> u8 {
        if self.players == 4 {
            6
        } else {
            11
        }
    }

    /// The tiles `seat` may play from: its hand and face-up bones.
    pub fn available(&self, seat: Seat) -> Vec<Tile> {
        let mut tiles = self.hands[seat.index()].clone();
        if let Some(bones) = self.bones.get(seat.index()) {
            tiles.extend(bones.iter().filter_map(|b| b.up));
        }
        tiles
    }

    fn swappable(&self, seat: Seat) -> Vec<u8> {
        let i = seat.index();
        (0..self.bones[i].len() as u8)
            .filter(|&k| {
                let b = self.bones[i][usize::from(k)];
                !self.swapped[i][usize::from(k)]
                    && b.down.is_some()
                    && b.up.is_some_and(Tile::is_double)
            })
            .collect()
    }

    pub fn pending_seats(&self) -> Vec<Seat> {
        match self.phase {
            Phase::Over => Vec::new(),
            Phase::Pass => (0..self.players)
                .map(Seat)
                .filter(|s| self.passes[s.index()].is_none())
                .collect(),
            _ => self.turn.into_iter().collect(),
        }
    }

    pub fn moves(&self, seat: Seat) -> Vec<Action> {
        if !self.pending_seats().contains(&seat) {
            return Vec::new();
        }
        match self.phase {
            Phase::Over => Vec::new(),
            Phase::Swap => {
                let mut v: Vec<Action> = self
                    .swappable(seat)
                    .into_iter()
                    .map(|stack| Action::Swap { stack })
                    .collect();
                v.push(Action::Ready);
                v
            }
            Phase::Pass => {
                let mut hand = self.hands[seat.index()].clone();
                hand.sort_unstable_by(|a, b| b.cmp(a));
                let mut v = Vec::new();
                for i in 0..hand.len() {
                    for j in i + 1..hand.len() {
                        v.push(Action::Pass {
                            tiles: [hand[i], hand[j]],
                        });
                    }
                }
                v
            }
            Phase::Lead => (0..self.players)
                .map(|s| Action::Lead { seat: Seat(s) })
                .collect(),
            Phase::Play => {
                let available = self.available(seat);
                let suit = self.trick.first().map(|&(_, t)| led_suit(t, self.trump));
                let ok = |t: &Tile| suit.is_none_or(|s| follows(*t, s, self.trump));
                let can_follow = available.iter().any(ok);
                available
                    .into_iter()
                    .filter(|t| !can_follow || ok(t))
                    .map(|tile| Action::Play { tile })
                    .collect()
            }
        }
    }

    /// A fresh round from the round's own stream of the seed, so that a log
    /// replays identically. [T] The trump is the Suit Tile left after two
    /// stacks of four; at four players two Leftovers, then eleven tiles
    /// each; at two players two Leftover stacks of two, six face-down
    /// tiles each, six face-up on them, then nine in hand.
    fn start_round(&mut self) {
        let stream = self.seed ^ u64::from(self.round + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let mut rng = ChaCha8Rng::seed_from_u64(stream);
        self.trump = 1 + rng.gen_range(0..9u32) as u8;
        let mut tiles = shuffled(playing_tiles(), rng.gen()).into_iter();
        let mut take = |k: usize| -> Vec<Tile> { tiles.by_ref().take(k).collect() };
        let n = usize::from(self.players);
        if self.players == 4 {
            self.leftovers = vec![take(2)];
            self.hands = (0..n).map(|_| take(11)).collect();
            self.bones = Vec::new();
            self.swapped = Vec::new();
            self.phase = Phase::Pass;
            self.turn = None;
        } else {
            self.leftovers = vec![take(2), take(2)];
            let downs: Vec<Vec<Tile>> = (0..n).map(|_| take(BONES)).collect();
            let ups: Vec<Vec<Tile>> = (0..n).map(|_| take(BONES)).collect();
            self.bones = downs
                .iter()
                .zip(&ups)
                .map(|(d, u)| {
                    d.iter()
                        .zip(u)
                        .map(|(&down, &up)| Bone {
                            up: Some(up),
                            down: Some(down),
                        })
                        .collect()
                })
                .collect();
            self.hands = (0..n).map(|_| take(9)).collect();
            self.swapped = vec![vec![false; BONES]; n];
            self.phase = Phase::Swap;
            self.turn = Some(Seat(0));
        }
        self.passes = vec![None; n];
        self.gave = vec![None; n];
        self.trick.clear();
        self.last_trick = None;
        self.tricks = vec![0; 2];
        self.demons = vec![Vec::new(); 2];
        self.void = vec![[false; 10]; n];
        if self.phase == Phase::Swap {
            self.advance_swap(None);
        }
    }

    /// The next seat with a stack to turn over, from after `done`, else
    /// the Picker names the leader.
    fn advance_swap(&mut self, done: Option<Seat>) {
        let from = done.map_or(0, |s| s.0 + 1);
        match (from..self.players)
            .map(Seat)
            .find(|&s| !self.swappable(s).is_empty())
        {
            Some(seat) => self.turn = Some(seat),
            None => {
                self.phase = Phase::Lead;
                self.turn = Some(self.picker);
            }
        }
    }

    /// [T] Passing is simultaneous: the tiles change hands once all have
    /// chosen.
    fn pass(&mut self, seat: Seat, tiles: [Tile; 2]) {
        self.passes[seat.index()] = Some(tiles);
        if self.passes.iter().any(Option::is_none) {
            return;
        }
        for s in 0..self.players {
            let tiles = self.passes[usize::from(s)].take().expect("all chose");
            let to = Seat((s + 2) % 4);
            self.hands[usize::from(s)].retain(|t| !tiles.contains(t));
            self.hands[to.index()].extend(tiles);
            self.gave[usize::from(s)] = Some(tiles);
        }
        self.phase = Phase::Lead;
        self.turn = Some(self.picker);
    }

    fn play(&mut self, seat: Seat, tile: Tile) {
        if let Some(&(_, led)) = self.trick.first() {
            let suit = led_suit(led, self.trump);
            if !follows(tile, suit, self.trump) {
                self.void[seat.index()][suit.index()] = true;
            }
        }
        let i = seat.index();
        if let Some(at) = self.hands[i].iter().position(|&t| t == tile) {
            self.hands[i].remove(at);
        } else if let Some(b) = self.bones[i].iter_mut().find(|b| b.up == Some(tile)) {
            b.up = None;
        }
        self.trick.push((seat, tile));
        if self.trick.len() < usize::from(self.players) {
            self.turn = Some(self.next(seat));
        } else {
            self.end_trick();
        }
    }

    /// [T] The highest trump wins, else the highest tile of the led suit.
    fn trick_winner(&self) -> Seat {
        let suit = led_suit(self.trick[0].1, self.trump);
        let key = |t: Tile| -> (u8, i8) {
            if is_trump(t, self.trump) {
                (2, rank_in(t, Suit::Trump, self.trump))
            } else if follows(t, suit, self.trump) {
                (1, rank_in(t, suit, self.trump))
            } else {
                (0, 0)
            }
        };
        self.trick
            .iter()
            .max_by_key(|&&(_, t)| key(t))
            .expect("a full trick")
            .0
    }

    fn end_trick(&mut self) {
        let winner = self.trick_winner();
        let side = self.side(winner);
        self.tricks[side] += 1;
        let tiles = std::mem::take(&mut self.trick);
        self.demons[side].extend(tiles.iter().map(|&(_, t)| t).filter(|t| t.is_double()));
        self.last_trick = Some(LastTrick { tiles, winner });
        // [T] Uncovered bones are turned up after the trick.
        for bones in &mut self.bones {
            for b in bones.iter_mut() {
                if b.up.is_none() {
                    b.up = b.down.take();
                }
            }
        }
        let all_played = self.hands.iter().all(Vec::is_empty)
            && self.bones.iter().flatten().all(|b| b.up.is_none());
        let mut leftovers = Vec::new();
        if all_played {
            leftovers = self.leftovers.concat();
            self.share_leftovers(side);
        }
        let five: Vec<usize> = (0..2)
            .filter(|&s| self.demons[s].len() >= DEMONS_TO_WIN)
            .collect();
        let (win, reason) = match five.len() {
            // [T] Both reach five on the final trick: its winner.
            2 => (side, Reason::Demons),
            1 => (five[0], Reason::Demons),
            _ => match (0..2).find(|&s| self.tricks[s] >= self.too_many_tricks()) {
                Some(loser) => (1 - loser, Reason::Tricks),
                None => {
                    self.turn = Some(winner);
                    return;
                }
            },
        };
        let mut from_hands = Vec::new();
        if reason == Reason::Tricks {
            // [T] The winners capture the Demons left in the losers' hands
            // (and bone stacks), not in the Leftovers.
            for s in (0..self.players).map(Seat).filter(|&s| self.side(s) != win) {
                from_hands.extend(self.hands[s.index()].iter().filter(|t| t.is_double()));
                if let Some(bones) = self.bones.get(s.index()) {
                    from_hands.extend(
                        bones
                            .iter()
                            .flat_map(|b| [b.up, b.down])
                            .flatten()
                            .filter(|t| t.is_double()),
                    );
                }
            }
            self.demons[win].extend(&from_hands);
        }
        self.end_round(win, reason, leftovers, from_hands);
    }

    /// [T] All tiles played: the Leftovers are turned up. At four players,
    /// one Demon goes to the last trick's winners, two go one to each side
    /// (❓ the winners keep the better: a non-trump one). At two players,
    /// the last trick's winner takes the Demons of one stack, the other
    /// player those of the other (❓ the winner takes the better stack:
    /// more VPs, then more Demons).
    fn share_leftovers(&mut self, side: usize) {
        let trump = self.trump;
        let value = |d: &[Tile]| (demon_points(d, trump), d.len());
        let demons_of = |stack: &[Tile]| -> Vec<Tile> {
            stack.iter().copied().filter(|t| t.is_double()).collect()
        };
        if self.players == 4 {
            let mut d = demons_of(&self.leftovers.concat());
            d.sort_by_key(|&t| std::cmp::Reverse(value(&[t])));
            match d.len() {
                1 => self.demons[side].push(d[0]),
                2 => {
                    self.demons[side].push(d[0]);
                    self.demons[1 - side].push(d[1]);
                }
                _ => {}
            }
        } else {
            let a = demons_of(&self.leftovers[0]);
            let b = demons_of(&self.leftovers[1]);
            let (best, rest) = if value(&b) > value(&a) {
                (b, a)
            } else {
                (a, b)
            };
            self.demons[side].extend(best);
            self.demons[1 - side].extend(rest);
        }
    }

    /// [T] Only the winners score: a VP per non-trump Demon. The game ends
    /// once they reach 11.
    fn end_round(
        &mut self,
        win: usize,
        reason: Reason,
        leftovers: Vec<Tile>,
        from_hands: Vec<Tile>,
    ) {
        let points = demon_points(&self.demons[win], self.trump);
        self.scores[win] += points;
        self.last_round = Some(RoundEnd {
            winner: win as u8,
            reason,
            points,
            demons: self.demons.clone(),
            leftovers,
            from_hands,
        });
        if self.scores[win] >= TARGET {
            self.phase = Phase::Over;
            self.turn = None;
            return;
        }
        self.picker = self.next_picker();
        self.round += 1;
        self.start_round();
    }

    /// [T] The next player of the side with fewer points; on a tie, the
    /// player left of the previous Picker. ❓ "Next" read clockwise from
    /// the previous Picker.
    fn next_picker(&self) -> Seat {
        let left = self.next(self.picker);
        if self.scores[0] == self.scores[1] {
            return left;
        }
        let trailing = if self.scores[0] < self.scores[1] {
            0
        } else {
            1
        };
        let mut s = left;
        while self.side(s) != trailing {
            s = self.next(s);
        }
        s
    }
}

impl Game for TexasDemons {
    type State = State;
    type Action = Action;
    type View = View;
    type Config = Config;

    fn meta() -> GameMeta {
        GameMeta {
            id: "texas-demons",
            name: "Texas Demons",
            min_players: 2,
            max_players: 4,
            hidden_info: true,
            clock: true,
        }
    }

    fn check_config(_config: &Config, players: u8) -> Result<(), Illegal> {
        if players != 2 && players != 4 {
            return Err(Illegal::new("Texas Demons se joue à 2 ou à 4 joueurs."));
        }
        Ok(())
    }

    /// ❓ [T] lets the players choose the first Picker: seat 0.
    fn new(config: &Config, players: u8, seed: u64) -> State {
        let n = usize::from(players);
        let mut s = State {
            config: config.clone(),
            players,
            seed,
            round: 0,
            trump: 1,
            picker: Seat(0),
            phase: Phase::Lead,
            hands: vec![Vec::new(); n],
            bones: Vec::new(),
            leftovers: Vec::new(),
            swapped: Vec::new(),
            passes: vec![None; n],
            gave: vec![None; n],
            trick: Vec::new(),
            last_trick: None,
            tricks: vec![0; 2],
            demons: vec![Vec::new(); 2],
            scores: vec![0; 2],
            void: vec![[false; 10]; n],
            turn: None,
            last_round: None,
        };
        s.start_round();
        s
    }

    fn pending(s: &State) -> Pending {
        Pending(s.pending_seats())
    }

    fn legal_actions(s: &State, seat: Seat) -> Vec<Action> {
        s.moves(seat)
    }

    fn apply(s: &mut State, seat: Seat, action: &Action) -> Result<(), Illegal> {
        if s.phase == Phase::Over {
            return Err(Illegal::new("La partie est terminée."));
        }
        if !s.pending_seats().contains(&seat) {
            return Err(Illegal::new("Ce n'est pas ton tour."));
        }
        match (*action, s.phase) {
            (Action::Swap { stack }, Phase::Swap) => {
                if !s.swappable(seat).contains(&stack) {
                    return Err(Illegal::new(
                        "On ne retourne qu'une pile coiffée d'un démon, une fois.",
                    ));
                }
                let b = &mut s.bones[seat.index()][usize::from(stack)];
                std::mem::swap(&mut b.up, &mut b.down);
                s.swapped[seat.index()][usize::from(stack)] = true;
                if s.swappable(seat).is_empty() {
                    s.advance_swap(Some(seat));
                }
            }
            (Action::Ready, Phase::Swap) => s.advance_swap(Some(seat)),
            (Action::Pass { tiles: [a, b] }, Phase::Pass) => {
                let hand = &s.hands[seat.index()];
                if a == b || !hand.contains(&a) || !hand.contains(&b) {
                    return Err(Illegal::new("Donne deux tuiles de ta main."));
                }
                s.pass(seat, [a.max(b), a.min(b)]);
            }
            (Action::Lead { seat: leader }, Phase::Lead) => {
                if leader.0 >= s.players {
                    return Err(Illegal::new("Ce siège n'existe pas."));
                }
                s.phase = Phase::Play;
                s.turn = Some(leader);
            }
            (Action::Play { tile }, Phase::Play) => {
                if !s.available(seat).contains(&tile) {
                    return Err(Illegal::new("Tu n'as pas cette tuile."));
                }
                if !s.moves(seat).contains(action) {
                    return Err(Illegal::new("Il faut fournir la couleur demandée."));
                }
                s.play(seat, tile);
            }
            _ => return Err(Illegal::new("Ce n'est pas le moment.")),
        }
        Ok(())
    }

    fn view(s: &State, viewer: Viewer) -> View {
        View::of(s, viewer)
    }

    fn outcome(s: &State) -> Option<Outcome> {
        (s.phase == Phase::Over).then(|| Outcome::Ranked(seat_ranks(s, &s.scores)))
    }

    fn timeout_action(s: &State, seat: Seat) -> Option<Action> {
        let moves = s.moves(seat);
        // Keep the stacks as dealt.
        moves
            .iter()
            .copied()
            .find(|a| *a == Action::Ready)
            .or_else(|| moves.into_iter().next())
    }
}

/// Each seat ranked by its side's key, higher first.
pub(crate) fn seat_ranks<T: PartialOrd + Copy>(s: &State, by_side: &[T]) -> Vec<u8> {
    let sides = cards::standings(by_side);
    (0..s.players).map(|i| sides[usize::from(i % 2)]).collect()
}
