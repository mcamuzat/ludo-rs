use ludo_core::{Seat, Viewer};
use serde::Serialize;

use super::{rounds, Card, Cleaned, Color, Phase, Played, State};

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PlayView {
    pub seat: Seat,
    pub card: Card,
    pub trump: Option<bool>,
    pub higher: Option<bool>,
}

impl From<&Played> for PlayView {
    fn from(p: &Played) -> Self {
        PlayView {
            seat: p.seat,
            card: p.card,
            trump: p.trump,
            higher: p.higher,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LastTrickView {
    pub plays: Vec<PlayView>,
    pub winner: Seat,
    /// Cards that went to the winner's Bargain Pile.
    pub kept: usize,
    pub lead: Option<Color>,
    pub trump: Option<Color>,
}

/// A Bargain Pile (public).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct BargainView {
    /// Bottom first.
    pub cards: Vec<Card>,
    /// The item hunted: the number of the top card.
    pub item: Option<u8>,
}

/// An item of the viewer's Junk Pile and what a Spring Cleaning would do.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CleanOption {
    pub number: u8,
    pub count: usize,
    /// Cards that would go to the trash.
    pub trashed: usize,
    /// Cards that would go to the Bargain Pile (the item is then hunted).
    pub added: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    pub players: u8,
    pub round: u32,
    pub rounds: u32,
    pub dealer: u8,
    pub phase: Phase,
    pub leader: u8,
    /// The seat to act now.
    pub turn: Option<u8>,
    /// The viewer's hand, sorted.
    pub hand: Vec<Card>,
    pub hand_sizes: Vec<usize>,
    pub trick: Vec<PlayView>,
    /// The color of the first item of the trick.
    pub lead: Option<Color>,
    pub trump: Option<Color>,
    /// The seat winning the trick as it stands.
    pub winning: Option<u8>,
    pub last_trick: Option<LastTrickView>,
    pub bargain: Vec<BargainView>,
    /// Cards in each Junk Pile (face down).
    pub junk_sizes: Vec<usize>,
    /// The viewer's own Junk Pile, sorted.
    pub my_junk: Vec<Card>,
    /// What a Spring Cleaning could take from the viewer's Junk Pile.
    pub clean_options: Vec<CleanOption>,
    /// Cards not dealt yet, and in the trash.
    pub stock: usize,
    pub trash: usize,
    /// Cards of an item that must be trashed in a Spring Cleaning.
    pub min_trash: usize,
    /// Which Spring Cleaning of the current phase (1 or 2), and how many.
    pub clean_pass: u32,
    pub clean_passes: u32,
    pub final_round: bool,
    /// Bargain Pile minus Junk Pile, by seat.
    pub scores: Vec<i32>,
    pub recent: Vec<Cleaned>,
    pub over: bool,
    pub winners: Vec<u8>,
}

impl View {
    pub fn of(s: &State, viewer: Viewer) -> Self {
        let me = match viewer {
            Viewer::Seat(seat) => Some(seat),
            Viewer::Spectator => None,
        };
        let over = s.phase == Phase::Over;
        let scores = s.seat_scores();
        let best = scores.iter().copied().max();
        let mut my_junk = me.map(|x| s.junk[x.index()].clone()).unwrap_or_default();
        my_junk.sort_unstable();
        View {
            players: s.players,
            round: s.round,
            rounds: rounds(s.players),
            dealer: s.dealer.0,
            phase: s.phase,
            leader: s.leader.0,
            turn: s.to_act().map(|x| x.0),
            hand: me.map(|x| s.hands[x.index()].clone()).unwrap_or_default(),
            hand_sizes: s.hands.iter().map(Vec::len).collect(),
            trick: s.trick.iter().map(PlayView::from).collect(),
            lead: s.lead,
            trump: s.trump,
            winning: s.winning().map(|x| x.0),
            last_trick: s.last_trick.as_ref().map(|t| LastTrickView {
                plays: t.plays.iter().map(PlayView::from).collect(),
                winner: t.winner,
                kept: t.kept,
                lead: t.lead,
                trump: t.trump,
            }),
            bargain: (0..s.players)
                .map(|x| BargainView {
                    cards: s.bargain[usize::from(x)].clone(),
                    item: s.item(Seat(x)),
                })
                .collect(),
            junk_sizes: s.junk.iter().map(Vec::len).collect(),
            my_junk,
            clean_options: me
                .map(|x| {
                    s.clean_options(x)
                        .into_iter()
                        .map(|(number, count, trashed, added)| CleanOption {
                            number,
                            count,
                            trashed,
                            added,
                        })
                        .collect()
                })
                .unwrap_or_default(),
            stock: s.stock.len(),
            trash: s.trash.len(),
            min_trash: super::min_trash(s.players),
            clean_pass: s.clean_step / u32::from(s.players) + 1,
            clean_passes: s.clean_passes,
            final_round: s.final_round,
            scores: scores.iter().map(|&(p, _)| p).collect(),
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
