use ludo_core::{Heuristics, Outcome, Seat};
use rand::seq::SliceRandom;
use rand::Rng;

use super::{Action, Gachapon, Phase, State};
use crate::standings;

/// How much a toy adds to `seat`'s sets: (n+1)² − n².
fn gain(s: &State, seat: Seat, action: &Action) -> u32 {
    match action {
        Action::Buy { card } => card.toy().map_or(0, |t| {
            let n = s.collections[seat.index()]
                .iter()
                .filter(|c| c.toy() == Some(t))
                .count() as u32;
            2 * n + 1
        }),
        _ => 0,
    }
}

impl Heuristics for Gachapon {
    /// Plays at random; buys the toy that adds most to its sets, more when
    /// it completes a set cheaply; keeps the Refund card unused.
    fn rollout_action<R: Rng + ?Sized>(s: &State, seat: Seat, rng: &mut R) -> Action {
        let moves = Self::search_actions(s, seat);
        if let Phase::Buy { bought, .. } = s.phase {
            let buys: Vec<Action> = moves
                .iter()
                .copied()
                .filter(|a| matches!(a, Action::Buy { .. }))
                .collect();
            let best = buys.iter().copied().max_by_key(|a| {
                let price = match a {
                    Action::Buy { card } => card.price(),
                    _ => 0,
                };
                (gain(s, seat, a), std::cmp::Reverse(price))
            });
            let more = best.is_some_and(|a| gain(s, seat, &a) >= 3) || rng.gen_bool(0.2);
            if let Some(b) = best {
                if bought == 0 || more {
                    return b;
                }
            }
            if moves.contains(&Action::Done) {
                return Action::Done;
            }
        }
        *moves.choose(rng).expect("a pending seat has a move")
    }

    /// Refunds and blind draws only where they matter: refunds at the end
    /// of the round or when broke, never mid-trick.
    fn search_actions(s: &State, seat: Seat) -> Vec<Action> {
        let moves = s.moves(seat);
        let keep_refunds = s.phase == Phase::Refunds;
        let filtered: Vec<Action> = moves
            .iter()
            .copied()
            .filter(|a| keep_refunds || !matches!(a, Action::Refund { .. }))
            .collect();
        if filtered.is_empty() {
            moves
        } else {
            filtered
        }
    }

    fn random_actions(s: &State, seat: Seat) -> Vec<Action> {
        Self::search_actions(s, seat)
    }

    /// A simulation stops at the end of the round it started in: the next
    /// deal is chance.
    fn evaluate(root: &State, sim: &State) -> Option<Vec<f64>> {
        (sim.round > root.round || sim.phase == Phase::Over)
            .then(|| Outcome::Ranked(standings(&sim.totals)).rewards())
    }
}
