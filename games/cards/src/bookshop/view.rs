use ludo_core::{Seat, Viewer};
use serde::Serialize;

use super::{limit, Action, Card, LastTrick, Phase, RoundScore, State, SUITS};

/// What one seat sees: its own hand and the cards it is adding, the cards
/// everyone has won, the trick and its sum, the scores. Never another
/// hand, what the others add before it is revealed, the cards set aside
/// nor the seed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    pub me: Option<Seat>,
    /// By colour, then value (empty for a spectator).
    pub hand: Vec<Card>,
    /// Mine, while adding.
    pub adding: Vec<Card>,
    /// Cards still held, those being added included.
    pub hand_counts: Vec<u8>,
    /// The colours in play: 3 at three players, else 4.
    pub suits: u8,
    /// By seat, sorted by colour then value.
    pub won: Vec<Vec<Card>>,
    /// By seat and colour.
    pub counts: Vec<Vec<u8>>,
    pub trick: Vec<(Seat, Card)>,
    pub sum: u32,
    pub limit: u32,
    pub last_trick: Option<LastTrick>,
    pub final_trick: bool,
    /// Adding phase: who has decided.
    pub dumping: bool,
    pub done: Vec<bool>,
    pub choosing: bool,
    pub totals: Vec<i32>,
    pub history: Vec<Vec<RoundScore>>,
    pub dealer: Seat,
    pub leader: Seat,
    /// From 1.
    pub round: u8,
    pub rounds: u8,
    pub turn: Option<Seat>,
    pub legal: Vec<Action>,
}

impl View {
    pub fn of(s: &State, viewer: Viewer) -> Self {
        let me = match viewer {
            Viewer::Seat(seat) if seat.index() < s.hands.len() => Some(seat),
            _ => None,
        };
        let won: Vec<Vec<Card>> = s
            .won
            .iter()
            .map(|w| {
                let mut w = w.clone();
                w.sort_unstable();
                w
            })
            .collect();
        let suits = if s.players == 3 { 3 } else { SUITS };
        Self {
            me,
            hand: me.map(|m| s.hands[m.index()].clone()).unwrap_or_default(),
            adding: me.map(|m| s.dumps[m.index()].clone()).unwrap_or_default(),
            hand_counts: s
                .hands
                .iter()
                .zip(&s.dumps)
                .map(|(h, d)| (h.len() + d.len()) as u8)
                .collect(),
            suits,
            counts: won
                .iter()
                .map(|w| {
                    (0..suits)
                        .map(|x| w.iter().filter(|c| c.suit == x).count() as u8)
                        .collect()
                })
                .collect(),
            won,
            trick: s.trick.clone(),
            sum: s.sum(),
            limit: limit(s.players),
            last_trick: s.last_trick.clone(),
            final_trick: s.final_trick,
            dumping: s.phase == Phase::Dump,
            done: s.done.clone(),
            choosing: s.phase == Phase::ChooseDealer,
            totals: s.totals.clone(),
            history: s.history.clone(),
            dealer: s.dealer,
            leader: s.leader,
            round: (s.round + 1).min(s.players),
            rounds: s.players,
            turn: s.turn,
            legal: me.map(|m| s.moves(m)).unwrap_or_default(),
        }
    }
}
