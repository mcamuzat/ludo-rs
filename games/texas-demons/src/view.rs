use ludo_core::{Seat, Viewer};
use serde::Serialize;

use super::{is_trump, rank_key, Action, LastTrick, Phase, RoundEnd, State, Tile, TARGET};

/// A bone stack as everyone sees it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BoneView {
    pub up: Option<Tile>,
    pub face_down: bool,
}

/// What one seat sees: its own hand, the face-up bones, the trick, the
/// Demons and tricks of each side, the scores. Never another hand, a
/// face-down tile, another seat's secret pass nor the seed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    pub me: Option<Seat>,
    pub players: u8,
    pub trump: u8,
    pub phase: Phase,
    pub picker: Seat,
    /// Trumps first (highest first), then by higher number.
    pub hand: Vec<Tile>,
    pub hand_counts: Vec<u8>,
    /// Two players only.
    pub bones: Vec<Vec<BoneView>>,
    pub leftovers: u8,
    /// Four players, while passing: who has chosen.
    pub passed: Vec<bool>,
    /// The viewer's own pass: chosen (while passing) or given.
    pub my_pass: Option<[Tile; 2]>,
    /// What the viewer's partner gave it.
    pub received: Option<[Tile; 2]>,
    pub trick: Vec<(Seat, Tile)>,
    pub last_trick: Option<LastTrick>,
    /// By side (seat % 2).
    pub tricks: Vec<u8>,
    pub too_many_tricks: u8,
    pub demons: Vec<Vec<Tile>>,
    pub scores: Vec<u32>,
    pub target: u32,
    /// From 1.
    pub round: u32,
    pub turn: Option<Seat>,
    pub pending: Vec<Seat>,
    pub last_round: Option<RoundEnd>,
    pub legal: Vec<Action>,
}

impl View {
    pub fn of(s: &State, viewer: Viewer) -> Self {
        let me = match viewer {
            Viewer::Seat(seat) if seat.index() < s.hands.len() => Some(seat),
            _ => None,
        };
        let trump = s.trump;
        let mut hand = me.map(|m| s.hands[m.index()].clone()).unwrap_or_default();
        hand.sort_by_key(|&t| std::cmp::Reverse((is_trump(t, trump), rank_key(t, trump), t)));
        let my_pass = me.and_then(|m| {
            if s.phase == Phase::Pass {
                s.passes[m.index()]
            } else {
                s.gave[m.index()]
            }
        });
        let received = me.and_then(|m| s.partner(m)).and_then(|p| {
            if s.phase == Phase::Pass {
                None
            } else {
                s.gave[p.index()]
            }
        });
        Self {
            me,
            players: s.players,
            trump,
            phase: s.phase,
            picker: s.picker,
            hand,
            hand_counts: s.hands.iter().map(|h| h.len() as u8).collect(),
            bones: s
                .bones
                .iter()
                .map(|bs| {
                    bs.iter()
                        .map(|b| BoneView {
                            up: b.up,
                            face_down: b.down.is_some(),
                        })
                        .collect()
                })
                .collect(),
            leftovers: s.leftovers.iter().map(Vec::len).sum::<usize>() as u8,
            passed: if s.phase == Phase::Pass {
                s.passes.iter().map(Option::is_some).collect()
            } else {
                Vec::new()
            },
            my_pass,
            received,
            trick: s.trick.clone(),
            last_trick: s.last_trick.clone(),
            tricks: s.tricks.clone(),
            too_many_tricks: s.too_many_tricks(),
            demons: s.demons.clone(),
            scores: s.scores.clone(),
            target: TARGET,
            round: s.round + 1,
            turn: s.turn,
            pending: s.pending_seats(),
            last_round: s.last_round.clone(),
            legal: me.map(|m| s.moves(m)).unwrap_or_default(),
        }
    }
}
