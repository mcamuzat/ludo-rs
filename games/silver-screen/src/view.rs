use ludo_core::{Seat, Viewer};
use serde::Serialize;

use crate::{
    best_movie, score, Award, Color, Event, Movie, Phase, Production, State, Title, PRODUCTION,
    SEASONS, TITLES,
};

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MovieView {
    pub cards: Vec<u8>,
    pub title: u8,
    pub chip: bool,
    pub color: Color,
}

impl MovieView {
    fn of(m: &Movie) -> Self {
        MovieView {
            cards: m.cards.clone(),
            title: m.title,
            chip: m.chip,
            color: m.color(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SeatView {
    /// Production cards in hand (won in public, so public).
    pub hand: Vec<u8>,
    pub movies: Vec<MovieView>,
    pub awards: Vec<Award>,
    /// [R] Money is secret: the viewer's own, everyone's once over.
    pub money: Option<u32>,
    /// Points everyone sees: titles, awards and chips.
    pub public_points: u32,
    /// The whole score, when the money is seen.
    pub score: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all_fields = "camelCase")]
pub enum PhaseView {
    Auction {
        lot: Vec<u8>,
        bid: u32,
        leader: u8,
        bidding: Vec<bool>,
        to_act: u8,
        opened: bool,
    },
    Movie {
        seat: u8,
        at_party: bool,
    },
    Party {
        order: Vec<u8>,
        at: usize,
    },
    Over,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    pub players: u8,
    /// Season being played (0-based), and in all.
    pub season: u8,
    pub seasons: u8,
    pub camera: u8,
    /// Cards left in each season deck.
    pub decks: Vec<u8>,
    /// Face-up party cards of each season.
    pub parties: Vec<Vec<u8>>,
    pub pot: u32,
    pub seats: Vec<SeatView>,
    pub titles_taken: Vec<bool>,
    pub chips_left: u8,
    pub phase: PhaseView,
    pub recent: Vec<Event>,
    pub over: bool,
    pub winners: Vec<u8>,
    /// The cards of the game, by id.
    pub cards: &'static [Production],
    pub titles: &'static [Title],
}

impl View {
    pub fn of(s: &State, viewer: Viewer) -> Self {
        let over = s.over();
        let sees = |seat: usize| over || viewer == Viewer::Seat(Seat(seat as u8));
        let n = usize::from(s.players);
        let key = |i: usize| (score(s, i), best_movie(s, i));
        let best = (0..n).map(key).max();
        View {
            players: s.players,
            season: s.season,
            seasons: SEASONS as u8,
            camera: s.camera,
            decks: s.decks.iter().map(|d| d.len() as u8).collect(),
            parties: s.parties.clone(),
            pot: s.pot,
            seats: (0..n)
                .map(|i| {
                    let public = score(s, i) - s.money[i];
                    SeatView {
                        hand: s.hands[i].clone(),
                        movies: s.movies[i].iter().map(MovieView::of).collect(),
                        awards: s.awards[i].clone(),
                        money: sees(i).then_some(s.money[i]),
                        public_points: public,
                        score: sees(i).then(|| score(s, i)),
                    }
                })
                .collect(),
            titles_taken: s.titles_taken.clone(),
            chips_left: s.chips_left,
            phase: match &s.phase {
                Phase::Auction {
                    lot,
                    bid,
                    leader,
                    in_,
                    to_act,
                    opened,
                } => PhaseView::Auction {
                    lot: lot.clone(),
                    bid: *bid,
                    leader: *leader,
                    bidding: in_.clone(),
                    to_act: *to_act,
                    opened: *opened,
                },
                Phase::Movie { seat, party } => PhaseView::Movie {
                    seat: *seat,
                    at_party: party.is_some(),
                },
                Phase::Party { order, at } => PhaseView::Party {
                    order: order.clone(),
                    at: *at,
                },
                Phase::Over => PhaseView::Over,
            },
            recent: s.recent.clone(),
            over,
            winners: if over {
                (0..n)
                    .filter(|&i| Some(key(i)) == best)
                    .map(|i| i as u8)
                    .collect()
            } else {
                Vec::new()
            },
            cards: &PRODUCTION,
            titles: &TITLES,
        }
    }
}
