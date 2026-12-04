use ludo_core::Viewer;
use serde::Serialize;

use crate::{best_hand, Category, Event, Inning, State, Step};

/// A finished inning, with the hand it makes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct InningView {
    pub bucket: Vec<u8>,
    pub lost: bool,
    /// `None` for a lost bucket.
    pub category: Option<Category>,
    /// The dice read as the hand, wild 2s turned into their best value.
    pub hand: Vec<u8>,
}

impl InningView {
    fn of(i: &Inning) -> Self {
        let hand = (!i.lost).then(|| best_hand(&i.bucket));
        InningView {
            bucket: i.bucket.clone(),
            lost: i.lost,
            category: hand.as_ref().map(|h| h.category),
            hand: hand.map(|h| h.dice).unwrap_or_default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RoundView {
    pub first: u8,
    pub innings: Vec<InningView>,
    pub points: Vec<u32>,
}

/// Everything but the rolls to come is public.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    pub players: u8,
    /// Rounds played, and in all.
    pub round: u32,
    pub rounds: u32,
    /// The seat holding the button this round.
    pub first: u8,
    /// The seat playing its inning (meaningless once over).
    pub turn: u8,
    pub step: Step,
    pub pool: Vec<u8>,
    pub boss: u8,
    pub bucket: Vec<u8>,
    /// The hand the bucket makes now (`None` while empty).
    pub bucket_category: Option<Category>,
    pub bucket_hand: Vec<u8>,
    /// This round's finished innings, by seat.
    pub innings: Vec<Option<InningView>>,
    pub scores: Vec<u32>,
    pub history: Vec<RoundView>,
    pub last: Option<Event>,
    pub over: bool,
    /// The seats with the highest total once the game is over.
    pub winners: Vec<u8>,
}

impl View {
    pub fn of(s: &State, _viewer: Viewer) -> Self {
        let over = s.over();
        let hand = (!s.bucket.is_empty()).then(|| best_hand(&s.bucket));
        let top = s.scores.iter().copied().max().unwrap_or(0);
        View {
            players: s.players,
            round: s.round,
            rounds: s.laps * u32::from(s.players),
            first: s.first(),
            turn: s.turn().0,
            step: s.step,
            pool: s.pool.clone(),
            boss: s.boss,
            bucket: s.bucket.clone(),
            bucket_category: hand.as_ref().map(|h| h.category),
            bucket_hand: hand.map(|h| h.dice).unwrap_or_default(),
            innings: s
                .innings
                .iter()
                .map(|i| i.as_ref().map(InningView::of))
                .collect(),
            scores: s.scores.clone(),
            history: s
                .history
                .iter()
                .map(|r| RoundView {
                    first: r.first,
                    innings: r.innings.iter().map(InningView::of).collect(),
                    points: r.points.clone(),
                })
                .collect(),
            last: s.last.clone(),
            over,
            winners: if over {
                (0..s.players)
                    .filter(|&i| s.scores[usize::from(i)] == top)
                    .collect()
            } else {
                Vec::new()
            },
        }
    }
}
