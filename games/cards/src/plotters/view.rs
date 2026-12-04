use ludo_core::{Seat, Viewer};
use serde::Serialize;

use super::{
    pick_size, Card, Color, LastTrick, Phase, Played, RoundResult, State, MAX_COLORS_IN_TRICK,
};

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerView {
    /// ❓ Everything collected is public: the open piles by colour.
    pub piles: [Vec<Card>; 4],
    pub discard: Vec<Card>,
    pub kept: Option<[Color; 2]>,
    /// Score of the round as it stands.
    pub score: u32,
    pub total: u32,
}

/// The two winners as far as the cards played tell.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ProvisionalWinners {
    pub first: Seat,
    pub second: Option<Seat>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    pub players: u8,
    pub round: u32,
    pub rounds: u32,
    pub dealer: u8,
    pub phase: Phase,
    /// Complete tricks of the round, of 14.
    pub tricks: u32,
    pub hand: Vec<Card>,
    pub hand_sizes: Vec<usize>,
    pub leader: u8,
    /// The seat to play, in a trick.
    pub turn: Option<u8>,
    pub trick: Vec<Played>,
    /// The trump of the trick: the colour led.
    pub trump: Option<Color>,
    pub colors_in_trick: Vec<Color>,
    /// Three colours are on the table: only they can be played.
    pub colors_full: bool,
    /// The viewer's playable cards (empty when it is not his turn).
    pub playable: Vec<Card>,
    pub pick_size: usize,
    pub rest_size: usize,
    pub provisional: Option<ProvisionalWinners>,
    /// The seat choosing its share of the trick.
    pub picker: Option<u8>,
    /// The seat choosing its colours.
    pub keeper: Option<u8>,
    pub last_trick: Option<LastTrick>,
    pub players_view: Vec<PlayerView>,
    pub history: Vec<RoundResult>,
    pub over: bool,
    pub winners: Vec<u8>,
}

impl View {
    pub fn of(s: &State, viewer: Viewer) -> Self {
        let over = s.phase == Phase::Over;
        let me = match viewer {
            Viewer::Seat(seat) => Some(seat),
            Viewer::Spectator => None,
        };
        let colors = s.colors_in_trick();
        let turn = (s.phase == Phase::Trick).then(|| s.to_play());
        let best = s.totals.iter().copied().max();
        let k = pick_size(s.players);
        View {
            players: s.players,
            round: s.round,
            rounds: u32::from(s.players),
            dealer: s.dealer.0,
            phase: s.phase,
            tricks: s.tricks,
            hand: me.map(|x| s.hands[x.index()].clone()).unwrap_or_default(),
            hand_sizes: s.hands.iter().map(Vec::len).collect(),
            leader: s.leader.0,
            turn: turn.map(|t| t.0),
            trick: s.trick.clone(),
            trump: s.led(),
            colors_full: colors.len() >= MAX_COLORS_IN_TRICK,
            colors_in_trick: colors,
            playable: match (me, turn) {
                (Some(x), Some(t)) if x == t => s.playable(x),
                _ => Vec::new(),
            },
            pick_size: k,
            rest_size: usize::from(s.players) - k,
            provisional: s.provisional().map(|t| ProvisionalWinners {
                first: t.first,
                second: t.second,
            }),
            picker: if s.phase == Phase::Pick {
                s.take.map(|t| t.first.0)
            } else {
                None
            },
            keeper: (s.phase == Phase::Keep).then(|| s.keeps[0].0),
            last_trick: s.last_trick.clone(),
            players_view: (0..s.players)
                .map(|x| {
                    let seat = Seat(x);
                    let i = seat.index();
                    PlayerView {
                        piles: s.piles[i].clone(),
                        discard: s.discards[i].clone(),
                        kept: s.kept[i],
                        score: s.score_now(seat),
                        total: s.totals[i],
                    }
                })
                .collect(),
            history: s.history.clone(),
            over,
            winners: if over {
                (0..s.players)
                    .filter(|&x| Some(s.totals[usize::from(x)]) == best)
                    .collect()
            } else {
                Vec::new()
            },
        }
    }
}
