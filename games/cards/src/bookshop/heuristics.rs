use ludo_core::{Heuristics, Outcome, Seat};
use rand::seq::SliceRandom;
use rand::Rng;

use super::{Action, Bookshop, Phase, State};
use crate::standings;

impl Heuristics for Bookshop {
    /// Plays at random; adds a few cards at random at the end.
    fn rollout_action<R: Rng + ?Sized>(s: &State, seat: Seat, rng: &mut R) -> Action {
        let moves = s.moves(seat);
        if s.phase == Phase::Dump && rng.gen_bool(0.5) {
            return Action::Done;
        }
        *moves.choose(rng).expect("a pending seat has a move")
    }

    /// A simulation stops at the end of the round it started in: the next
    /// deal is chance.
    fn evaluate(root: &State, sim: &State) -> Option<Vec<f64>> {
        (sim.round > root.round || sim.phase == Phase::Over)
            .then(|| Outcome::Ranked(standings(&sim.totals)).rewards())
    }
}
