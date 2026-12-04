use ludo_core::{Outcome, Viewer};
use serde::Serialize;

use crate::{pairs_in, Event, State, MAX_WEIGHT};

/// Everything but the rolls to come is public.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    pub players: u8,
    pub solo: bool,
    pub turn: u8,
    /// Boulder weights, by seat.
    pub weights: Vec<u8>,
    pub max_weight: u8,
    /// Dice still in play, by seat (the pair included).
    pub dice: Vec<Vec<u8>>,
    /// The pair each seat is stuck with.
    pub pairs: Vec<Option<(u8, u8)>>,
    /// The pairs the seat to play may pick (empty when it has one).
    pub choices: Vec<(u8, u8)>,
    /// The seat to play missed: harder (if allowed) or smarter.
    pub missed: bool,
    pub may_work_harder: bool,
    /// Seats in the order they were exhausted.
    pub exhausted: Vec<u8>,
    /// Solo score.
    pub scores: Vec<u32>,
    pub last: Vec<Event>,
    pub over: bool,
    /// The winning seats once the game is over (multiplayer).
    pub winners: Vec<u8>,
}

impl View {
    pub fn of(s: &State, _viewer: Viewer) -> Self {
        let t = usize::from(s.turn);
        View {
            players: s.players,
            solo: s.solo,
            turn: s.turn,
            weights: s.weights.clone(),
            max_weight: MAX_WEIGHT,
            dice: s.dice.clone(),
            pairs: s.pairs.clone(),
            choices: if s.over || s.pairs[t].is_some() {
                Vec::new()
            } else {
                pairs_in(&s.dice[t])
            },
            missed: s.missed,
            may_work_harder: !s.over && s.missed && s.may_work_harder(),
            exhausted: s.exhausted.clone(),
            scores: s.scores.clone(),
            last: s.last.clone(),
            over: s.over,
            winners: match s.outcome() {
                Some(Outcome::Ranked(ranks)) if !s.solo => (0..s.players)
                    .filter(|&i| ranks[usize::from(i)] == 0)
                    .collect(),
                _ => Vec::new(),
            },
        }
    }
}
