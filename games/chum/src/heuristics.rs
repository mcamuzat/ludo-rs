use ludo_core::{Heuristics, Seat};
use rand::Rng;

use crate::{Action, Chum, State, WORM};

/// Chance that a d6 reaches `need`.
fn chance(need: u8) -> f64 {
    f64::from(WORM.saturating_sub(need.saturating_sub(1))) / f64::from(WORM)
}

impl Heuristics for Chum {
    /// Cast for the best expected catch (chumming the smallest bucket fish
    /// when it pays); keep a fish worth at least half its die, else
    /// release it, unless the end is near.
    fn rollout_action<R: Rng + ?Sized>(s: &State, seat: Seat, rng: &mut R) -> Action {
        let i = seat.index();
        if let Some(f) = s.caught {
            let late = s.final_turns.is_some() || s.ponds[i].len() <= 1;
            let good = u32::from(f.size) * 2 >= u32::from(f.sides);
            return if late || good || rng.gen_bool(0.2) {
                Action::Keep
            } else {
                Action::Release
            };
        }
        let pond = &s.ponds[i];
        let bucket = &s.buckets[i];
        let smallest = (0..bucket.len()).min_by_key(|&k| bucket[k].size);
        let mut best = (
            f64::MIN,
            Action::Cast {
                fish: 0,
                chum: None,
            },
        );
        for (k, f) in pond.iter().enumerate() {
            let plain = chance(f.need()) * f64::from(f.size);
            if plain > best.0 {
                best = (
                    plain,
                    Action::Cast {
                        fish: k as u8,
                        chum: None,
                    },
                );
            }
            if let Some(c) = smallest {
                let boost = bucket[c].size;
                let v =
                    chance(f.need().saturating_sub(boost)) * f64::from(f.size) - f64::from(boost);
                if v > best.0 {
                    best = (
                        v,
                        Action::Cast {
                            fish: k as u8,
                            chum: Some(c as u8),
                        },
                    );
                }
            }
        }
        if rng.gen_bool(0.15) {
            let k = rng.gen::<u32>() as usize % pond.len();
            return Action::Cast {
                fish: k as u8,
                chum: None,
            };
        }
        best.1
    }
}
