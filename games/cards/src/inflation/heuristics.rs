use ludo_core::{Heuristics, Outcome, Seat};
use rand::seq::SliceRandom;
use rand::Rng;

use super::{Action, Inflation, Phase, State};
use crate::standings;

impl Heuristics for Inflation {
    /// Bids its tens and half its nines, give or take one; plays at random.
    fn rollout_action<R: Rng + ?Sized>(s: &State, seat: Seat, rng: &mut R) -> Action {
        if s.phase == Phase::Bid {
            let hand = &s.hands[seat.index()];
            let tens = hand.iter().filter(|&&c| c == 10).count() as i32;
            let nines = hand.iter().filter(|&&c| c == 9).count() as i32;
            let guess = (tens + nines / 2 + rng.gen_range(-1..=1)).clamp(0, 12);
            return Action::Bid {
                tricks: guess as u8,
            };
        }
        *s.moves(seat)
            .choose(rng)
            .expect("a pending seat has a move")
    }

    /// A simulation stops at the end of the hand it started in: the next
    /// deal is chance.
    fn evaluate(root: &State, sim: &State) -> Option<Vec<f64>> {
        (sim.hand_no > root.hand_no || sim.phase == Phase::Over)
            .then(|| Outcome::Ranked(standings(&sim.totals)).rewards())
    }
}
