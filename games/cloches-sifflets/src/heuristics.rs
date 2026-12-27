use ludo_core::ai::{Budget, Level};
use ludo_core::{Game, Heuristics, Seat};
use rand::Rng;

use crate::{Action, ClochesSifflets, State};

/// A solo game: no AI seat plays it, but the platform wants a policy.
impl Heuristics for ClochesSifflets {
    fn budget(_level: Level, _timed: bool) -> Option<Budget> {
        None
    }

    /// Any mark (or a hint, or a filled line), until a game drags on.
    fn rollout_action<R: Rng + ?Sized>(s: &State, seat: Seat, rng: &mut R) -> Action {
        let marks: Vec<Action> = Self::legal_actions(s, seat)
            .into_iter()
            .filter(|a| *a != Action::GiveUp)
            .collect();
        if marks.is_empty() || s.moves >= 600 {
            return Action::GiveUp;
        }
        marks[rng.gen_range(0..marks.len() as u32) as usize].clone()
    }
}
