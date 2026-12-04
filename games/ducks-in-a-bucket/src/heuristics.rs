use ludo_core::{Heuristics, Seat};
use rand::Rng;

use crate::{best_hand, promotions, Action, Category, DucksInABucket, State, Step};

/// How far apart two totals must be for the leader to be nearly sure.
const SPREAD: f64 = 6.0;

fn pick<T: Clone, R: Rng + ?Sized>(items: &[T], rng: &mut R) -> T {
    items[rng.gen::<u32>() as usize % items.len()].clone()
}

/// A rough worth of a promotion: dice kept, 2s (wild) and high values.
fn worth(set: &[u8]) -> u32 {
    set.iter()
        .map(|&d| if d == 2 { 9 } else { 2 + u32::from(d) })
        .sum()
}

impl Heuristics for DucksInABucket {
    /// Promote the most valuable set; stop once the hand is decent or few
    /// dice are left; throw away a die that is not a 2 when declining.
    fn rollout_action<R: Rng + ?Sized>(s: &State, _seat: Seat, rng: &mut R) -> Action {
        match s.step {
            Step::Rolled => {
                let options = promotions(&s.pool, s.boss);
                if let Some(best) = options.iter().max_by_key(|p| worth(p)) {
                    if rng.gen_bool(0.85) {
                        return Action::Promote(best.clone());
                    }
                    if rng.gen_bool(0.7) {
                        return Action::Promote(pick(&options, rng));
                    }
                }
                let others: Vec<u8> = s.pool.iter().copied().filter(|&d| d != 2).collect();
                Action::Decline(if others.is_empty() {
                    s.pool[0]
                } else {
                    pick(&others, rng)
                })
            }
            Step::Promoted => {
                let hand = best_hand(&s.bucket);
                let stop = match s.pool.len() {
                    0 | 1 => 0.9,
                    2 => 0.6,
                    _ => 0.25,
                } + if hand.category >= Category::ThreeOfAKind {
                    0.3
                } else {
                    0.0
                };
                if rng.gen_bool(f64::min(stop, 0.97)) {
                    Action::Stop
                } else {
                    Action::Reroll
                }
            }
        }
    }

    /// Once the round the search started in is scored, the totals.
    fn evaluate(root: &State, sim: &State) -> Option<Vec<f64>> {
        if sim.round == root.round || sim.over() {
            return None;
        }
        let n = sim.scores.len();
        Some(
            (0..n)
                .map(|i| {
                    let mine = f64::from(sim.scores[i]);
                    let sum: f64 = (0..n)
                        .filter(|&j| j != i)
                        .map(|j| 0.5 + 0.5 * ((mine - f64::from(sim.scores[j])) / SPREAD).tanh())
                        .sum();
                    sum / (n - 1) as f64
                })
                .collect(),
        )
    }
}
