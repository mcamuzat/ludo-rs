//! Madcap (Steve and Will Erickson, nestorgames): send dynamite barrels up
//! and down a seven-level mine with twelve dice rolled once.
//! Rules and their sources: RULES.md.

mod heuristics;
pub mod testing;
mod view;

pub use heuristics::gain;
pub use view::{DieView, View};

use ludo_core::{Determinize, Game, GameMeta, Illegal, Outcome, Pending, Seat, Viewer};
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

pub struct Madcap;

/// [R] Barrels: 0 red, 1 black, 2 blue.
pub const BARRELS: u8 = 3;
/// [R] Dice of each colour.
pub const DICE_PER_COLOUR: u8 = 4;
/// [R] Levels of the mine, 1 at the top.
pub const LEVELS: u8 = 7;
/// [R] One die per turn: the game lasts this many turns.
pub const TURNS: u8 = BARRELS * DICE_PER_COLOUR;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Die {
    /// The barrel it moves: 0 red, 1 black, 2 blue.
    pub colour: u8,
    pub pips: u8,
    pub used: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Action {
    /// [R] Use a die of colour `colour` showing `pips` to send that barrel to
    /// level `to` (up or down, bouncing at the ends).
    Play { colour: u8, pips: u8, to: u8 },
    /// ❓ No die can move any barrel: discard one without moving.
    Discard { colour: u8, pips: u8 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LastMove {
    pub seat: u8,
    pub colour: u8,
    pub pips: u8,
    /// Level before the move (`None`: outside the mine).
    pub from: Option<u8>,
    /// `None` for a discard.
    pub to: Option<u8>,
    pub gold: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct State {
    pub dice: Vec<Die>,
    /// Level of each barrel, `None` while outside the mine.
    pub barrels: [Option<u8>; 3],
    pub gold: [u32; 2],
    pub turn: Seat,
    /// The barrel moved (or die colour discarded) on the previous turn.
    pub previous: Option<u8>,
    pub played: u8,
    pub last: Option<LastMove>,
}

/// [R] Where a barrel at `from` stops when sent `pips` levels up or down.
/// Outside the mine it goes to level `pips`. It bounces back from levels 1
/// and 7, the trip never cut short.
pub fn destination(from: Option<u8>, pips: u8, up: bool) -> u8 {
    let Some(level) = from else {
        return pips;
    };
    // Levels 0..=6 unfold onto a circle of 12 positions.
    let y = i32::from(level) - 1;
    let d = i32::from(pips);
    let t = (if up { y - d } else { y + d }).rem_euclid(12);
    let t = if t > 6 { 12 - t } else { t };
    (t + 1) as u8
}

/// [R] The gold an explosion on `level` brings when `others` other barrels
/// are already there: the level number, doubled with both.
pub fn explosion(level: u8, others: usize) -> u32 {
    u32::from(level) * others as u32
}

impl State {
    /// The levels a barrel may reach with `pips`: different from its own.
    fn targets(&self, colour: u8, pips: u8) -> Vec<u8> {
        let from = self.barrels[usize::from(colour)];
        let mut out = Vec::new();
        for up in [true, false] {
            let to = destination(from, pips, up);
            if Some(to) != from && !out.contains(&to) {
                out.push(to);
            }
        }
        out
    }

    /// Distinct unused dice, as (colour, pips).
    fn faces(&self) -> Vec<(u8, u8)> {
        let mut faces: Vec<(u8, u8)> = self
            .dice
            .iter()
            .filter(|d| !d.used)
            .map(|d| (d.colour, d.pips))
            .collect();
        faces.sort_unstable();
        faces.dedup();
        faces
    }

    /// Every move, and those that leave alone the barrel moved last turn.
    fn all_and_fresh(&self) -> (Vec<Action>, Vec<Action>) {
        let all: Vec<Action> = self
            .faces()
            .into_iter()
            .flat_map(|(colour, pips)| {
                self.targets(colour, pips)
                    .into_iter()
                    .map(move |to| Action::Play { colour, pips, to })
            })
            .collect();
        let fresh = all
            .iter()
            .copied()
            .filter(|a| !matches!(a, Action::Play { colour, .. } if Some(*colour) == self.previous))
            .collect();
        (all, fresh)
    }

    /// [R] Every move, without the barrel moved last turn whenever another
    /// barrel can move.
    pub fn moves(&self) -> Vec<Action> {
        let (all, fresh) = self.all_and_fresh();
        if fresh.is_empty() {
            all
        } else {
            fresh
        }
    }

    /// The barrel the player may not move this turn, when the rule bites.
    pub fn forbidden(&self) -> Option<u8> {
        let (all, fresh) = self.all_and_fresh();
        (!fresh.is_empty() && fresh.len() < all.len())
            .then_some(self.previous)
            .flatten()
    }

    fn use_die(&mut self, colour: u8, pips: u8) -> bool {
        match self
            .dice
            .iter_mut()
            .find(|d| !d.used && d.colour == colour && d.pips == pips)
        {
            Some(d) => {
                d.used = true;
                true
            }
            None => false,
        }
    }

    pub fn over(&self) -> bool {
        self.played >= TURNS
    }
}

impl Game for Madcap {
    type State = State;
    type Action = Action;
    type View = View;
    type Config = Config;

    fn meta() -> GameMeta {
        GameMeta {
            id: "madcap",
            name: "Madcap",
            min_players: 2,
            max_players: 2,
            hidden_info: false,
            clock: true,
        }
    }

    fn check_config(_config: &Config, players: u8) -> Result<(), Illegal> {
        if players != 2 {
            return Err(Illegal::new("Madcap se joue à 2."));
        }
        Ok(())
    }

    /// [R] All twelve dice are rolled once, before the first turn.
    fn new(_config: &Config, _players: u8, seed: u64) -> State {
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        let dice = (0..BARRELS)
            .flat_map(|colour| std::iter::repeat_n(colour, usize::from(DICE_PER_COLOUR)))
            .map(|colour| Die {
                colour,
                pips: (rng.gen::<u32>() % 6 + 1) as u8,
                used: false,
            })
            .collect::<Vec<_>>();
        let mut dice = dice;
        dice.sort_by_key(|d| (d.colour, d.pips));
        State {
            dice,
            barrels: [None; 3],
            gold: [0; 2],
            turn: Seat(0),
            previous: None,
            played: 0,
            last: None,
        }
    }

    fn pending(s: &State) -> Pending {
        if s.over() {
            Pending::none()
        } else {
            Pending::one(s.turn)
        }
    }

    fn legal_actions(s: &State, seat: Seat) -> Vec<Action> {
        if s.over() || seat != s.turn {
            return Vec::new();
        }
        let moves = s.moves();
        if !moves.is_empty() {
            return moves;
        }
        s.faces()
            .into_iter()
            .map(|(colour, pips)| Action::Discard { colour, pips })
            .collect()
    }

    fn apply(s: &mut State, seat: Seat, action: &Action) -> Result<(), Illegal> {
        if s.over() {
            return Err(Illegal::new("La partie est terminée."));
        }
        if seat != s.turn {
            return Err(Illegal::new("Ce n'est pas ton tour."));
        }
        if !Self::legal_actions(s, seat).contains(action) {
            return Err(Illegal::new(match *action {
                Action::Play { colour, .. } if Some(colour) == s.forbidden() => {
                    "Ce baril vient d'être déplacé : choisis-en un autre."
                }
                Action::Play { .. } => "Ce dé n'envoie pas ce baril à ce niveau.",
                Action::Discard { .. } => "Un dé peut encore déplacer un baril.",
            }));
        }
        let (colour, pips, to) = match *action {
            Action::Play { colour, pips, to } => (colour, pips, Some(to)),
            Action::Discard { colour, pips } => (colour, pips, None),
        };
        s.use_die(colour, pips);
        let from = s.barrels[usize::from(colour)];
        let mut gold = 0;
        if let Some(to) = to {
            let others = (0..BARRELS)
                .filter(|&b| b != colour && s.barrels[usize::from(b)] == Some(to))
                .count();
            gold = explosion(to, others);
            s.barrels[usize::from(colour)] = Some(to);
            s.gold[seat.index()] += gold;
        }
        s.last = Some(LastMove {
            seat: seat.0,
            colour,
            pips,
            from,
            to,
            gold,
        });
        s.previous = Some(colour);
        s.played += 1;
        s.turn = Seat(1 - s.turn.0);
        Ok(())
    }

    fn view(s: &State, viewer: Viewer) -> View {
        View::of(s, viewer)
    }

    /// [R] More gold wins; equal gold is a draw.
    fn outcome(s: &State) -> Option<Outcome> {
        s.over().then(|| {
            Outcome::Ranked(vec![
                u8::from(s.gold[0] < s.gold[1]),
                u8::from(s.gold[1] < s.gold[0]),
            ])
        })
    }

    /// The move that brings the most gold (the first on a tie).
    fn timeout_action(s: &State, seat: Seat) -> Option<Action> {
        Self::legal_actions(s, seat)
            .into_iter()
            .rev()
            .max_by_key(|a| gain(s, a))
    }
}

impl Determinize for Madcap {
    /// Nothing is hidden once the dice are rolled.
    fn determinize<R: Rng + ?Sized>(s: &State, _observer: Seat, _rng: &mut R) -> State {
        s.clone()
    }
}
