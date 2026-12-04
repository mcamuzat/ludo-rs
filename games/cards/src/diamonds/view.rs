use ludo_core::{Seat, Viewer};
use serde::Serialize;

use super::{rounds, Card, Phase, Played, State, Suit, SuitAction};

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamView {
    /// The seats of the team (one without partners).
    pub seats: Vec<u8>,
    pub showroom: u32,
    /// [D] Secret: the viewer's team's, everyone's once over.
    pub vault: Option<u32>,
    pub score: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TrickView {
    pub plays: Vec<Played>,
    pub winner: Seat,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    pub players: u8,
    pub partners: bool,
    pub round: u32,
    pub rounds: u32,
    pub dealer: u8,
    pub phase: Phase,
    /// Cards passed this round (once the dealer has chosen).
    pub pass_count: u8,
    /// The viewer's hand, sorted.
    pub hand: Vec<Card>,
    pub hand_sizes: Vec<usize>,
    /// The viewer's chosen cards while others still choose.
    pub chosen: Option<Vec<Card>>,
    /// What the viewer passed and received this round.
    pub passed: Vec<Card>,
    pub received: Vec<Card>,
    pub leader: u8,
    /// The seat to play, in a trick.
    pub turn: Option<u8>,
    pub trick: Vec<Played>,
    pub led: Option<Suit>,
    pub last_trick: Option<TrickView>,
    pub tricks: Vec<u32>,
    /// Cards taken this round, by seat and suit (♦ ♥ ♠ ♣).
    pub taken: Vec<[usize; 4]>,
    /// Seat index → team index.
    pub team_of: Vec<u8>,
    pub teams: Vec<TeamView>,
    /// A Club action waits for this seat to choose a Showroom.
    pub stealing: Option<u8>,
    pub recent: Vec<SuitAction>,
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
        let my_team = me.map(|x| s.team(x));
        let teams = usize::from(s.teams());
        let scores = s.seat_scores();
        let best = scores.iter().copied().max();
        let from = me.and_then(|x| (0..s.players).map(Seat).find(|&y| s.pass_target(y) == x));
        View {
            players: s.players,
            partners: s.partners(),
            round: s.round,
            rounds: rounds(s.players),
            dealer: s.dealer.0,
            phase: s.phase,
            pass_count: if s.phase == Phase::PassCount {
                0
            } else {
                s.pass_count
            },
            hand: me.map(|x| s.hands[x.index()].clone()).unwrap_or_default(),
            hand_sizes: s.hands.iter().map(Vec::len).collect(),
            chosen: me.and_then(|x| s.chosen.get(x.index()).cloned().flatten()),
            passed: me.map(|x| s.passed[x.index()].clone()).unwrap_or_default(),
            received: from
                .map(|y| s.passed[y.index()].clone())
                .unwrap_or_default(),
            leader: s.leader.0,
            turn: (s.phase == Phase::Trick && s.steal.is_none()).then(|| s.to_play().0),
            trick: s.trick.clone(),
            led: s.led(),
            last_trick: s.last_trick.as_ref().map(|(plays, winner)| TrickView {
                plays: plays.clone(),
                winner: *winner,
            }),
            tricks: s.tricks.clone(),
            taken: s
                .taken
                .iter()
                .map(|cards| Suit::ALL.map(|suit| cards.iter().filter(|c| c.suit == suit).count()))
                .collect(),
            team_of: (0..s.players).map(|x| s.team(Seat(x)) as u8).collect(),
            teams: (0..teams)
                .map(|t| {
                    let sees = over || my_team == Some(t);
                    TeamView {
                        seats: (0..s.players).filter(|&x| s.team(Seat(x)) == t).collect(),
                        showroom: s.showroom[t],
                        vault: sees.then_some(s.vault[t]),
                        score: sees.then(|| s.score(t)),
                    }
                })
                .collect(),
            stealing: s.steal.map(|(x, _)| x.0),
            recent: s.recent.clone(),
            over,
            winners: if over {
                (0..s.players)
                    .filter(|&x| Some(scores[usize::from(x)]) == best)
                    .collect()
            } else {
                Vec::new()
            },
        }
    }
}
