use ludo_core::{Seat, Viewer};
use serde::Serialize;

use super::{
    set_points, toy, Action, Card, LastTrick, Phase, RoundScore, State, RANKS, ROUNDS, SUITS,
    TOP_PRICE,
};

/// What one seat sees: its own hand, everyone's money, collections and
/// Refund card, the trick and the scores. Never another hand, the deck, the
/// draw piles, the discarded hands nor the seed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    pub me: Option<Seat>,
    /// By colour, then price (empty for a spectator).
    pub hand: Vec<Card>,
    pub hand_counts: Vec<u8>,
    /// Two players: the cards left in each draw pile.
    pub pile_counts: Vec<u8>,
    pub deck: u8,
    /// In ¥100.
    pub money: Vec<u32>,
    pub spent: Vec<bool>,
    pub active: Vec<bool>,
    /// By toy, then colour.
    pub collections: Vec<Vec<Card>>,
    /// Points the collections would score now.
    pub set_points: Vec<u32>,
    pub refund: Vec<bool>,
    pub trick: Vec<(Seat, Card)>,
    /// The buying phase: who buys, what is for sale.
    pub buying: Option<Buying>,
    pub refunds: bool,
    pub last_trick: Option<LastTrick>,
    pub totals: Vec<u32>,
    pub history: Vec<Vec<RoundScore>>,
    /// From 1.
    pub round: u8,
    pub rounds: u8,
    pub tricks_played: u8,
    pub leader: Seat,
    pub top_price: u32,
    /// [G] The deck chart: `toys[suit][rank]`.
    pub toys: Vec<Vec<u8>>,
    pub turn: Option<Seat>,
    pub legal: Vec<Action>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Buying {
    pub seat: Seat,
    pub offer: Vec<Card>,
    /// The only player left, buying from its hand.
    pub last: bool,
    pub bought: u8,
    pub top_bought: bool,
}

impl View {
    pub fn of(s: &State, viewer: Viewer) -> Self {
        let me = match viewer {
            Viewer::Seat(seat) if seat.index() < s.hands.len() => Some(seat),
            _ => None,
        };
        let buying = match (s.phase, s.turn) {
            (Phase::Buy { last, bought, top }, Some(seat)) => Some(Buying {
                seat,
                offer: s.offer.clone(),
                last,
                bought,
                top_bought: top,
            }),
            _ => None,
        };
        Self {
            me,
            hand: me.map(|m| s.hands[m.index()].clone()).unwrap_or_default(),
            hand_counts: s.hands.iter().map(|h| h.len() as u8).collect(),
            pile_counts: s.piles.iter().map(|p| p.len() as u8).collect(),
            deck: s.deck.len() as u8,
            money: s.money.clone(),
            spent: s.spent.clone(),
            active: s.active.clone(),
            collections: s
                .collections
                .iter()
                .map(|c| {
                    let mut c = c.clone();
                    c.sort_by_key(|x| (x.toy(), x.suit()));
                    c
                })
                .collect(),
            set_points: s.collections.iter().map(|c| set_points(c)).collect(),
            refund: s.refund.clone(),
            trick: s.trick.clone(),
            buying,
            refunds: s.phase == Phase::Refunds,
            last_trick: s.last_trick.clone(),
            totals: s.totals.clone(),
            history: s.history.clone(),
            round: (s.round + 1).min(ROUNDS),
            rounds: ROUNDS,
            tricks_played: s.tricks_played,
            leader: s.leader,
            top_price: TOP_PRICE,
            toys: (0..SUITS)
                .map(|suit| (0..RANKS).map(|rank| toy(suit, rank)).collect())
                .collect(),
            turn: s.turn,
            legal: me.map(|m| s.moves(m)).unwrap_or_default(),
        }
    }
}
