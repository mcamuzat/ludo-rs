use ludo_core::Viewer;
use serde::Serialize;

use super::{team, Card, Event, MatchPoint, Phase, Play, State, PLAYERS};

/// What one seat sees: its own hand, the sizes of the others, the benches,
/// the trick. Other seats' hidden choices (setup cards, face-down timeout
/// cards) only show as decided.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    pub ringers: bool,
    /// Rounds finished.
    pub round: u32,
    pub phase: Phase,
    pub turn: u8,
    pub starter: u8,
    /// The viewer's hand (empty for a spectator).
    pub hand: Vec<Card>,
    pub hand_sizes: Vec<u8>,
    /// Face up, by team (seats 0 and 2, seats 1 and 3).
    pub benches: [Vec<Card>; 2],
    /// Who has decided in a simultaneous step.
    pub decided: Vec<bool>,
    /// Who has a card face down on the bench (timeout).
    pub face_down: Vec<bool>,
    /// The viewer's own hidden choice (setup card, face-down card).
    pub my_choice: Option<Card>,
    /// The card the viewer received from its partner this round.
    pub received: Option<Card>,
    pub timeouts: [bool; 2],
    pub trick: Vec<Play>,
    pub match_point: MatchPoint,
    pub recent: Vec<Event>,
    pub over: bool,
    /// Seats of the winning team once over.
    pub winners: Vec<u8>,
}

impl View {
    pub fn of(s: &State, viewer: Viewer) -> Self {
        let me = match viewer {
            Viewer::Seat(seat) => Some(seat.index()),
            Viewer::Spectator => None,
        };
        let timeout = matches!(
            s.phase,
            Phase::TimeoutPlace { .. } | Phase::TimeoutPick { .. }
        );
        View {
            ringers: s.config.ringers,
            round: s.round,
            phase: s.phase.clone(),
            turn: s.turn,
            starter: s.starter,
            hand: me.map(|i| s.hands[i].clone()).unwrap_or_default(),
            hand_sizes: s.hands.iter().map(|h| h.len() as u8).collect(),
            benches: s.benches.clone(),
            decided: s.decided.clone(),
            face_down: s.chosen.iter().map(|c| timeout && c.is_some()).collect(),
            my_choice: me.and_then(|i| s.chosen[i]),
            received: me.and_then(|i| s.received[i]),
            timeouts: s.timeouts,
            trick: s.trick.clone(),
            match_point: s.match_point,
            recent: s.recent.clone(),
            over: s.over(),
            winners: s
                .winner
                .map(|w| (0..PLAYERS).filter(|&seat| team(seat) == w).collect())
                .unwrap_or_default(),
        }
    }
}
