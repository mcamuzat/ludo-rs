use ludo_core::{Seat, Viewer};
use serde::Serialize;

use super::{shown, Action, Card, HandScore, Phase, State, HAND};

/// What one seat sees: its own hand, the bids, every row of played cards
/// and the number it shows, the tricks and the scores. Never another hand,
/// the cards set aside nor the seed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    pub me: Option<Seat>,
    /// Ascending (empty for a spectator).
    pub hand: Vec<Card>,
    pub hand_counts: Vec<u8>,
    pub bids: Vec<Option<u8>>,
    /// Oldest first.
    pub rows: Vec<Vec<Card>>,
    /// The number each row shows, as printed.
    pub numbers: Vec<String>,
    pub trick: Vec<(Seat, Card)>,
    pub last_trick: Option<(Vec<(Seat, Card)>, Seat)>,
    pub tricks: Vec<u8>,
    /// What the hand would score if it ended now.
    pub projected: Vec<HandScore>,
    pub totals: Vec<u32>,
    pub history: Vec<Vec<HandScore>>,
    pub dealer: Seat,
    /// From 1.
    pub hand_no: u8,
    pub hands: u8,
    pub trick_no: u8,
    pub bidding: bool,
    pub turn: Option<Seat>,
    pub legal: Vec<Action>,
}

impl View {
    pub fn of(s: &State, viewer: Viewer) -> Self {
        let me = match viewer {
            Viewer::Seat(seat) if seat.index() < s.hands.len() => Some(seat),
            _ => None,
        };
        let played: u8 = s.tricks.iter().sum();
        Self {
            me,
            hand: me.map(|m| s.hands[m.index()].clone()).unwrap_or_default(),
            hand_counts: s.hands.iter().map(|h| h.len() as u8).collect(),
            bids: s.bids.clone(),
            rows: s.rows.clone(),
            numbers: s.rows.iter().map(|r| shown(r)).collect(),
            trick: s.trick.clone(),
            last_trick: s.last_trick.clone(),
            tricks: s.tricks.clone(),
            projected: s.hand_scores(),
            totals: s.totals.clone(),
            history: s.history.clone(),
            dealer: s.dealer,
            hand_no: (s.hand_no + 1).min(s.players),
            hands: s.players,
            trick_no: (played + 1).min(HAND as u8),
            bidding: s.phase == Phase::Bid,
            turn: s.turn,
            legal: me.map(|m| s.moves(m)).unwrap_or_default(),
        }
    }
}
