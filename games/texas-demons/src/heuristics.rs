use ludo_core::{Heuristics, Outcome, Seat};
use rand::seq::SliceRandom;
use rand::Rng;

use super::{seat_ranks, Action, State, TexasDemons};

impl Heuristics for TexasDemons {
    fn rollout_action<R: Rng + ?Sized>(s: &State, seat: Seat, rng: &mut R) -> Action {
        *s.moves(seat)
            .choose(rng)
            .expect("a pending seat has a move")
    }

    /// A simulation stops once the round it started in is scored: the next
    /// deal is chance. Winning the round counts even when it scores nothing.
    fn evaluate(root: &State, sim: &State) -> Option<Vec<f64>> {
        if sim.round == root.round && sim.turn.is_some() {
            return None;
        }
        let won = sim.last_round.as_ref().map(|r| usize::from(r.winner));
        let keys: Vec<u32> = (0..2)
            .map(|side| 2 * sim.scores[side] + u32::from(won == Some(side)))
            .collect();
        Some(Outcome::Ranked(seat_ranks(sim, &keys)).rewards())
    }
}
