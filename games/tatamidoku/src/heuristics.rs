use ludo_core::ai::{Budget, Level};
use ludo_core::{Game, Heuristics, Seat};
use rand::Rng;

use crate::{Action, State, Tatamidoku};

/// A solo game: no AI seat plays it, but the platform wants a policy.
impl Heuristics for Tatamidoku {
    fn budget(_level: Level, _timed: bool) -> Option<Budget> {
        None
    }

    /// Anything but giving up, until a game drags on.
    fn rollout_action<R: Rng + ?Sized>(s: &State, seat: Seat, rng: &mut R) -> Action {
        let mut actions = Self::legal_actions(s, seat);
        actions.retain(|a| *a != Action::GiveUp);
        if actions.is_empty() || s.moves >= 400 {
            return Action::GiveUp;
        }
        actions.swap_remove(rng.gen_range(0..actions.len() as u32) as usize)
    }
}
