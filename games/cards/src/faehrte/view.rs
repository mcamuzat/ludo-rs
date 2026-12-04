use ludo_core::{Seat, Viewer};
use serde::Serialize;

use super::{minus_limit, Action, Card, Color, Phase, RoundLine, State, TakenTrick};

/// What one seat sees: its hand, its hidden card, the face-up part of the
/// pile, the table, tricks won and scores. Never another hand, another
/// hidden card, nor the seed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    pub me: Option<Seat>,
    pub players: u8,
    pub hand: Vec<Card>,
    pub hand_counts: Vec<u8>,
    /// The viewer's own hidden card.
    pub my_hidden: Option<Card>,
    /// Who has hidden a card already (during the hiding).
    pub has_hidden: Vec<bool>,
    pub set_aside: Vec<Card>,
    /// The hidden cards turned over so far, and how many there are.
    pub revealed: Vec<Card>,
    pub pile: u8,
    pub revealed_total: u32,
    /// The total above which the round is a Plus round.
    pub limit: u32,
    /// `Some` once every hidden card is face up.
    pub plus: Option<bool>,
    pub trump: Color,
    pub phase: Phase,
    pub turn: Seat,
    pub trick: Vec<(Seat, Card)>,
    pub last_trick: Option<TakenTrick>,
    pub tricks: Vec<u8>,
    pub scores: Vec<i32>,
    /// From 1, for display.
    pub round: u32,
    pub rounds: u32,
    pub dealer: Seat,
    pub jokers: bool,
    pub last_round: Option<RoundLine>,
    pub legal: Vec<Action>,
}

impl View {
    pub fn of(s: &State, viewer: Viewer) -> Self {
        let me = match viewer {
            Viewer::Seat(seat) if seat.index() < s.hands.len() => Some(seat),
            _ => None,
        };
        let revealed = s.pile[..s.revealed].to_vec();
        View {
            me,
            players: s.players,
            hand: me.map(|m| s.hands[m.index()].clone()).unwrap_or_default(),
            hand_counts: s.hands.iter().map(|h| h.len() as u8).collect(),
            my_hidden: me.and_then(|m| s.hidden[m.index()]),
            has_hidden: if s.phase == Phase::Hide {
                s.hidden.iter().map(Option::is_some).collect()
            } else {
                vec![true; usize::from(s.players)]
            },
            set_aside: s.set_aside.clone(),
            revealed_total: revealed.iter().map(|c| u32::from(c.value())).sum(),
            revealed,
            pile: if s.phase == Phase::Hide { 0 } else { s.players },
            limit: minus_limit(s.players),
            plus: s.plus(),
            trump: s.trump,
            phase: s.phase,
            turn: s.turn,
            trick: s.trick.clone(),
            last_trick: s.last_trick.clone(),
            tricks: s.tricks.clone(),
            scores: s.scores.clone(),
            round: s.round + 1,
            rounds: s.rounds(),
            dealer: s.dealer,
            jokers: s.config.jokers,
            last_round: s.last_round.clone(),
            legal: me.map(|m| s.moves(m)).unwrap_or_default(),
        }
    }
}
