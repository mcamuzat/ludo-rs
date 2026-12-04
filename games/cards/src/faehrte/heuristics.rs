use ludo_core::{Heuristics, Outcome, Seat};
use rand::Rng;

use super::{Action, Faehrte, State};
use crate::standings;

impl Heuristics for Faehrte {
    fn rollout_action<R: Rng + ?Sized>(s: &State, seat: Seat, rng: &mut R) -> Action {
        let moves = s.moves(seat);
        moves[rng.gen::<u32>() as usize % moves.len()]
    }

    /// A simulation stops once the round it started in is scored: the next
    /// deal is chance.
    fn evaluate(root: &State, sim: &State) -> Option<Vec<f64>> {
        (sim.round > root.round || sim.phase == super::Phase::Over)
            .then(|| Outcome::Ranked(standings(&sim.scores)).rewards())
    }
}
