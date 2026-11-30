use ludo_core::{Seat, Viewer};
use serde::Serialize;

use super::{Action, Card, Combo, LastDeal, LastDraw, LastRound, Phase, State, TARGET};

/// What one seat sees: its own hand, the cards each hand is known to hold,
/// the face-up card, the round and the scores. Never the other hand, the
/// pile, the cards set aside nor the seed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    pub me: Option<Seat>,
    /// Ascending (empty for a spectator).
    pub hand: Vec<Card>,
    pub hand_counts: Vec<u8>,
    /// By seat, the cards known to be in that hand (face-up cards drawn).
    pub known: Vec<Vec<Card>>,
    pub pile: u8,
    pub set_aside: u8,
    pub face_up: Option<Card>,
    pub table: Vec<(Seat, Combo)>,
    pub last_round: Option<LastRound>,
    pub last_draw: Option<LastDraw>,
    pub last_deal: Option<LastDeal>,
    pub scores: Vec<u8>,
    pub target: u8,
    /// From 1.
    pub deal: u8,
    pub drawing: bool,
    pub turn: Option<Seat>,
    pub legal: Vec<Action>,
}

impl View {
    pub fn of(s: &State, viewer: Viewer) -> Self {
        let me = match viewer {
            Viewer::Seat(seat) if seat.index() < s.hands.len() => Some(seat),
            _ => None,
        };
        Self {
            me,
            hand: me.map(|m| s.hands[m.index()].clone()).unwrap_or_default(),
            hand_counts: s.hands.iter().map(|h| h.len() as u8).collect(),
            known: s.known.clone(),
            pile: s.pile.len() as u8,
            set_aside: s.set_aside.len() as u8,
            face_up: s.face_up,
            table: s.table.clone(),
            last_round: s.last_round.clone(),
            last_draw: s.last_draw,
            last_deal: s.last_deal.clone(),
            scores: s.scores.clone(),
            target: TARGET,
            deal: s.deal + 1,
            drawing: s.phase == Phase::Draw,
            turn: s.turn,
            legal: me.map(|m| s.moves(m)).unwrap_or_default(),
        }
    }
}
