use ludo_core::{Seat, Viewer};
use serde::Serialize;

use super::{leaders, removal, Action, Card, Phase, State};

/// What one seat sees: its own hand, the parade, the cards everyone has
/// taken, the score as it stands and what each of my cards would take. Never
/// another hand, the drawing pile's order, what the others throw away
/// before all have decided, nor the seed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    pub me: Option<Seat>,
    /// By colour then value (empty for a spectator).
    pub hand: Vec<Card>,
    /// For each card of `hand`, the cards of the parade it would take.
    pub preview: Vec<Vec<Card>>,
    /// Mine, while discarding.
    pub discarding: Vec<Card>,
    /// Cards still held, those being thrown away included.
    pub hand_counts: Vec<u8>,
    /// Head first, tail last.
    pub parade: Vec<Card>,
    pub draw_count: u8,
    /// By seat, sorted by colour then value.
    pub taken: Vec<Vec<Card>>,
    /// By seat, the number of colours taken.
    pub colors: Vec<u8>,
    /// By seat and colour: leading it now.
    pub leads: Vec<Vec<bool>>,
    /// By seat, minus the penalties as things stand.
    pub scores: Vec<i32>,
    pub last_round: bool,
    pub turns_left: u8,
    /// The end: everyone throws away two cards at once.
    pub discarding_phase: bool,
    /// Discarding: who has decided.
    pub done: Vec<bool>,
    /// Once the game is over: what each threw away.
    pub discarded: Vec<Vec<Card>>,
    pub over: bool,
    pub turn: Option<Seat>,
    pub legal: Vec<Action>,
}

impl View {
    pub fn of(s: &State, viewer: Viewer) -> Self {
        let me = match viewer {
            Viewer::Seat(seat) if seat.index() < s.hands.len() => Some(seat),
            _ => None,
        };
        let hand: Vec<Card> = me.map(|m| s.hands[m.index()].clone()).unwrap_or_default();
        let preview = hand
            .iter()
            .map(|&card| {
                removal(&s.parade, card)
                    .into_iter()
                    .map(|k| s.parade[k])
                    .collect()
            })
            .collect();
        let over = s.phase == Phase::Over;
        Self {
            me,
            hand,
            preview,
            discarding: me
                .map(|m| s.discards[m.index()].clone())
                .unwrap_or_default(),
            hand_counts: s
                .hands
                .iter()
                .zip(&s.discards)
                .map(|(h, d)| (h.len() + d.len()) as u8)
                .collect(),
            parade: s.parade.clone(),
            draw_count: s.draw.len() as u8,
            taken: s.taken.clone(),
            colors: (0..s.hands.len()).map(|i| s.colors_taken(i)).collect(),
            leads: leaders(&s.taken),
            scores: s.scores(),
            last_round: s.last_round,
            turns_left: s.turns_left,
            discarding_phase: s.phase == Phase::Discard,
            done: s.done.clone(),
            discarded: if over {
                s.discards.clone()
            } else {
                vec![Vec::new(); s.hands.len()]
            },
            over,
            turn: s.turn,
            legal: me.map(|m| s.moves(m)).unwrap_or_default(),
        }
    }
}
