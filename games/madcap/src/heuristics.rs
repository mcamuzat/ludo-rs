use ludo_core::{Game, Heuristics, Seat};
use rand::Rng;

use crate::{explosion, Action, Madcap, State, BARRELS};

/// Chance that a simulated player takes the richest explosion.
const GREEDY: f64 = 0.75;

/// The gold `action` brings at once.
pub fn gain(s: &State, action: &Action) -> u32 {
    match *action {
        Action::Play { colour, to, .. } => explosion(
            to,
            (0..BARRELS)
                .filter(|&b| b != colour && s.barrels[usize::from(b)] == Some(to))
                .count(),
        ),
        Action::Discard { .. } => 0,
    }
}

impl Heuristics for Madcap {
    /// Mostly the richest explosion at hand, else any move.
    fn rollout_action<R: Rng + ?Sized>(s: &State, seat: Seat, rng: &mut R) -> Action {
        let legal = Self::legal_actions(s, seat);
        if rng.gen_bool(GREEDY) {
            let best = legal.iter().map(|a| gain(s, a)).max().unwrap_or(0);
            if best > 0 {
                let top: Vec<&Action> = legal.iter().filter(|a| gain(s, a) == best).collect();
                return *top[rng.gen::<u32>() as usize % top.len()];
            }
        }
        legal[rng.gen::<u32>() as usize % legal.len()]
    }
}
