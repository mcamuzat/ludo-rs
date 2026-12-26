use ludo_core::{Seat, Viewer};
use serde::Serialize;

use crate::duel::playable;
use crate::{Card, Phase, State, Stats, ROUNDS, TARGET};

/// A card with its printed values.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Face {
    pub card: Card,
    pub attack: i32,
    pub shield: i32,
}

impl From<Card> for Face {
    fn from(card: Card) -> Self {
        let Stats { attack, shield } = card.printed();
        Face {
            card,
            attack,
            shield,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct HandCard {
    pub face: Face,
    /// Its values if played now.
    pub now: Stats,
    pub playable: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct RoundView {
    pub cards: [Face; 2],
    pub stats: [Stats; 2],
    /// Lives after the round.
    pub lives: [i32; 2],
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    pub me: Option<u8>,
    pub phase: Phase,
    pub duel: u8,
    pub target: u8,
    pub wins: [u8; 2],
    pub chooser: u8,
    /// The round being played, from 1.
    pub round: u8,
    pub max_rounds: u8,
    pub lives: [i32; 2],
    pub offer: Vec<Face>,
    pub hand: Vec<HandCard>,
    /// What everybody knows of each deck; all of it once the duel is over.
    pub known: [Vec<Face>; 2],
    /// How many cards of each deck remain secret.
    pub secret: [usize; 2],
    pub previous: [Option<Face>; 2],
    /// Who has already chosen a card this round.
    pub played: [bool; 2],
    /// The chooser's face-up card of the first round.
    pub opened: Option<Face>,
    /// The viewer's own choice.
    pub my_choice: Option<Card>,
    pub rounds: Vec<RoundView>,
    pub duel_winner: Option<u8>,
    pub over: bool,
    /// The seats ranked first once the match is over.
    pub winners: Vec<u8>,
}

impl View {
    pub fn of(s: &State, viewer: Viewer) -> Self {
        let me = match viewer {
            Viewer::Seat(seat) => Some(seat),
            Viewer::Spectator => None,
        };
        let shown = matches!(s.phase, Phase::Review | Phase::Over);
        let over = s.phase == Phase::Over;
        let previous = s.previous();
        let faces = |cards: &[Card]| cards.iter().copied().map(Face::from).collect::<Vec<_>>();
        let known = [0, 1].map(|i| if shown { &s.decks[i] } else { &s.known[i] });
        let hand = |seat: Seat| {
            let (i, j) = (seat.index(), 1 - seat.index());
            let can = playable(&s.decks[i], previous[i]);
            s.decks[i]
                .iter()
                .map(|&card| HandCard {
                    face: card.into(),
                    now: card.in_play(previous[i], previous[j]),
                    playable: can.contains(&card),
                })
                .collect()
        };
        View {
            me: me.map(|seat| seat.0),
            phase: s.phase,
            duel: s.duel,
            target: TARGET,
            wins: s.wins,
            chooser: s.chooser.0,
            round: (s.rounds.len() as u8 + 1).min(ROUNDS),
            max_rounds: ROUNDS,
            lives: s.lives,
            offer: faces(&s.offer),
            hand: me.map_or_else(Vec::new, hand),
            known: known.map(|cards| faces(cards)),
            secret: [0, 1].map(|i| s.decks[i].len() - known[i].len()),
            previous: previous.map(|c| c.map(Face::from)),
            played: s.chosen.map(|c| c.is_some()),
            opened: (s.phase == Phase::Opening)
                .then(|| s.chosen[s.chooser.index()].map(Face::from))
                .flatten(),
            my_choice: me.and_then(|seat| s.chosen[seat.index()]),
            rounds: s
                .rounds
                .iter()
                .map(|r| RoundView {
                    cards: r.cards.map(Face::from),
                    stats: r.stats,
                    lives: r.lives,
                })
                .collect(),
            duel_winner: s.duel_winner().map(|seat| seat.0),
            over,
            winners: (0..2u8)
                .filter(|&i| over && s.wins[usize::from(i)] >= s.wins[usize::from(1 - i)])
                .collect(),
        }
    }
}
