use ludo_core::Viewer;
use serde::Serialize;

use crate::{standing, Card, Event, Fate, State, JOURNEYS};

/// A card as a seat sees it: always its stars; its face if it is a
/// monster, if it is the viewer's, or once the game is over.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct CardView {
    pub stars: u8,
    pub monster: bool,
    /// Points of a treasure whose face the viewer sees.
    pub points: Option<u8>,
}

impl CardView {
    fn of(card: Card, face: bool) -> Self {
        CardView {
            stars: card.stars,
            monster: card.is_monster(),
            points: (face && !card.is_monster()).then_some(card.points),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct PileView {
    pub size: u8,
    /// Stars on the back of the top card.
    pub top: Option<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SeatView {
    pub inside: bool,
    /// How this journey ended for the seat, once it has.
    pub fate: Option<Fate>,
    /// This journey's treasures.
    pub hand: Vec<CardView>,
    /// Treasures brought home.
    pub safe: Vec<CardView>,
    /// Points of `safe`, when the viewer sees them all.
    pub points: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub enum EventView {
    Drew {
        seat: u8,
        pile: u8,
        card: CardView,
    },
    Left {
        seat: u8,
        cards: u8,
    },
    Ambushed {
        seat: u8,
        lost: Vec<CardView>,
    },
    Fled {
        seat: u8,
        kept: CardView,
        lost: Vec<CardView>,
    },
    JourneyOver {
        journey: u8,
        first: u8,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct JourneyView {
    pub fates: Vec<Fate>,
    pub gains: Vec<Vec<CardView>>,
    pub monsters: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    pub players: u8,
    /// Journeys finished (the current one is `journey + 1`), and in all.
    pub journey: u8,
    pub journeys: u8,
    pub turn: u8,
    pub piles: [PileView; 2],
    pub may_draw_both: bool,
    /// Stars of the monsters revealed in this journey.
    pub monsters: Vec<u8>,
    /// Stars of the monsters of earlier journeys, out of the game.
    pub banished: Vec<u8>,
    pub seats: Vec<SeatView>,
    pub history: Vec<JourneyView>,
    /// The last events, oldest first.
    pub recent: Vec<EventView>,
    pub over: bool,
    /// The winning seats once the game is over (several on a draw).
    pub winners: Vec<u8>,
}

impl View {
    pub fn of(s: &State, viewer: Viewer) -> Self {
        let over = s.over();
        let sees = |seat: u8| over || viewer == Viewer::Seat(ludo_core::Seat(seat));
        let cards = |seat: u8, cards: &[Card]| -> Vec<CardView> {
            cards.iter().map(|&c| CardView::of(c, sees(seat))).collect()
        };
        let pile = |p: usize| PileView {
            size: s.piles[p].len() as u8,
            top: s.top(p).map(|c| c.stars),
        };
        let event = |e: &Event| match e {
            Event::Drew { seat, pile, card } => EventView::Drew {
                seat: *seat,
                pile: *pile,
                card: CardView::of(*card, sees(*seat)),
            },
            Event::Left { seat, cards } => EventView::Left {
                seat: *seat,
                cards: *cards,
            },
            Event::Ambushed { seat, lost } => EventView::Ambushed {
                seat: *seat,
                lost: cards(*seat, lost),
            },
            Event::Fled { seat, kept, lost } => EventView::Fled {
                seat: *seat,
                kept: CardView::of(*kept, sees(*seat)),
                lost: cards(*seat, lost),
            },
            Event::JourneyOver { journey, first } => EventView::JourneyOver {
                journey: *journey,
                first: *first,
            },
        };
        let best = (0..usize::from(s.players))
            .map(|i| standing(&s.safe[i]))
            .max();
        View {
            players: s.players,
            journey: s.journey,
            journeys: JOURNEYS,
            turn: s.turn,
            piles: [pile(0), pile(1)],
            may_draw_both: !over && s.may_draw_both(),
            monsters: s.monsters.iter().map(|c| c.stars).collect(),
            banished: s.banished.iter().map(|c| c.stars).collect(),
            seats: (0..s.players)
                .map(|seat| {
                    let i = usize::from(seat);
                    SeatView {
                        inside: s.inside[i],
                        fate: s.fates[i],
                        hand: cards(seat, &s.hands[i]),
                        safe: cards(seat, &s.safe[i]),
                        points: sees(seat).then(|| standing(&s.safe[i]).0),
                    }
                })
                .collect(),
            history: s
                .history
                .iter()
                .map(|j| JourneyView {
                    fates: j.fates.clone(),
                    gains: (0..s.players)
                        .map(|seat| cards(seat, &j.gains[usize::from(seat)]))
                        .collect(),
                    monsters: j.monsters.iter().map(|c| c.stars).collect(),
                })
                .collect(),
            recent: s.recent.iter().map(event).collect(),
            over,
            winners: if over {
                (0..s.players)
                    .filter(|&seat| Some(standing(&s.safe[usize::from(seat)])) == best)
                    .collect()
            } else {
                Vec::new()
            },
        }
    }
}
