//! Hand-built tables for tests.

use ludo_core::{Game, Seat};

use super::{Card, Config, Inflation, Phase, State};

/// A hand in play at `players` with these hands, everyone having bid
/// `bids`, `leader` to lead.
pub fn table(players: u8, hands: Vec<Vec<Card>>, bids: &[u8], leader: u8) -> State {
    let mut s = Inflation::new(&Config::default(), players, 0);
    s.hands = hands;
    for h in &mut s.hands {
        h.sort_unstable();
    }
    s.aside.clear();
    s.bids = bids.iter().map(|&b| Some(b)).collect();
    s.leader = Seat(leader);
    s.phase = Phase::Play;
    s.turn = Some(Seat(leader));
    s
}
