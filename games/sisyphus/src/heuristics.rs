use ludo_core::{Heuristics, Seat};
use rand::Rng;

use crate::{chance, pairs_in, Action, Sisyphus, SisyphusSolo, State, HARDER, MAX_WEIGHT};

/// Pick the weakest pair still likely to push the boulder (the strong dice
/// are kept for heavier boulders); after a miss, work harder while the
/// pair can still cope with 3 more, never drop the last pair by choice.
fn rollout<R: Rng + ?Sized>(s: &State, seat: Seat, rng: &mut R) -> Action {
    let i = seat.index();
    let weight = s.weights[i];
    match (s.pairs[i], s.missed) {
        (None, _) => {
            let mut pairs = pairs_in(&s.dice[i]);
            if rng.gen_bool(0.15) {
                let (a, b) = pairs[rng.gen::<u32>() as usize % pairs.len()];
                return Action::Pick(a, b);
            }
            pairs.sort_by_key(|&(a, b)| u16::from(a) + u16::from(b));
            let (a, b) = pairs
                .iter()
                .copied()
                .find(|&p| chance(p, weight) >= 0.5)
                .unwrap_or(*pairs.last().expect("pairs left"));
            Action::Pick(a, b)
        }
        (Some(_), false) => Action::Roll,
        (Some(pair), true) => {
            if weight >= MAX_WEIGHT {
                return Action::Smarter;
            }
            if s.dice[i].len() <= 2 {
                return Action::Harder;
            }
            let heavier = (weight + HARDER).min(MAX_WEIGHT);
            let keep = chance(pair, heavier) >= 0.35;
            if keep != rng.gen_bool(0.1) {
                Action::Harder
            } else {
                Action::Smarter
            }
        }
    }
}

impl Heuristics for Sisyphus {
    fn rollout_action<R: Rng + ?Sized>(s: &State, seat: Seat, rng: &mut R) -> Action {
        rollout(s, seat, rng)
    }
}

impl Heuristics for SisyphusSolo {
    fn rollout_action<R: Rng + ?Sized>(s: &State, seat: Seat, rng: &mut R) -> Action {
        rollout(s, seat, rng)
    }
}
