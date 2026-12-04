use ludo_core::{Game, Heuristics, Seat};
use rand::Rng;

use crate::{cart_sum, Action, MyCabbages, State, Step, SAFE_ABOVE};

/// How far apart two totals must be for the leader to be nearly sure.
const SPREAD: f64 = 10.0;
/// Turns of the table a simulation plays before it is scored.
const HORIZON_LAPS: u32 = 3;
/// Chance that a simulated player plays the sensible action.
const SENSIBLE: f64 = 0.8;

/// A reasonable action among `legal`: the highest cabbage in front, roll
/// a low cabbage again or grow the front one, hit the richest cart.
pub(crate) fn sensible(s: &State, seat: Seat, legal: &[Action]) -> Action {
    match s.step {
        Step::Arrange { .. } => legal[0].clone(),
        Step::Grow => {
            let cart = &s.carts[seat.index()];
            let (low_place, &low) = cart
                .iter()
                .enumerate()
                .min_by_key(|&(i, &d)| (d, std::cmp::Reverse(i)))
                .expect("a cart in play has cabbages");
            if low <= 2 {
                return Action::Reroll(low_place as u8);
            }
            if cart[0] < 6 {
                return Action::Grow(0);
            }
            legal
                .iter()
                .find(|a| matches!(a, Action::Grow(_)))
                .cloned()
                .unwrap_or(Action::Skip)
        }
        Step::Target { .. } => legal
            .iter()
            .max_by_key(|a| match a {
                Action::Target(t) => {
                    let t = usize::from(*t);
                    s.scores[t] + cart_sum(&s.carts[t])
                }
                _ => 0,
            })
            .cloned()
            .expect("a target is pending"),
    }
}

/// What a seat is worth: its total plus what its cart would add.
fn worth(s: &State, seat: usize) -> f64 {
    let cart = cart_sum(&s.carts[seat]);
    // A cart at 12 or less risks the gang every turn.
    let risk = if cart <= SAFE_ABOVE { 0.7 } else { 1.0 };
    f64::from(s.scores[seat]) + risk * f64::from(cart)
}

impl Heuristics for MyCabbages {
    fn rollout_action<R: Rng + ?Sized>(s: &State, seat: Seat, rng: &mut R) -> Action {
        let legal = Self::legal_actions(s, seat);
        if rng.gen_bool(SENSIBLE) {
            sensible(s, seat, &legal)
        } else {
            legal[rng.gen::<u32>() as usize % legal.len()].clone()
        }
    }

    /// After a few turns of the table, or once the round is over, each
    /// seat's total plus its cart.
    fn evaluate(root: &State, sim: &State) -> Option<Vec<f64>> {
        if sim.over() {
            return None;
        }
        let horizon = root.turns + HORIZON_LAPS * u32::from(sim.players);
        if sim.round == root.round && sim.turns < horizon {
            return None;
        }
        let n = usize::from(sim.players);
        Some(
            (0..n)
                .map(|i| {
                    let mine = worth(sim, i);
                    let sum: f64 = (0..n)
                        .filter(|&j| j != i)
                        .map(|j| 0.5 + 0.5 * ((mine - worth(sim, j)) / SPREAD).tanh())
                        .sum();
                    sum / (n - 1) as f64
                })
                .collect(),
        )
    }
}
