use ludo_core::{Determinize, Seat};
use rand::Rng;

use super::{Card, Plotters, State};
use crate::deck::redeal_where;

impl Determinize for Plotters {
    /// Only the hands are hidden (everything collected is public): the
    /// other hands are redealt among themselves, sizes kept, and the seed of
    /// the next deals is redrawn.
    fn determinize<R: Rng + ?Sized>(s: &State, observer: Seat, rng: &mut R) -> State {
        let mut d = s.clone();
        let o = observer.index();
        {
            let mut piles: Vec<&mut Vec<Card>> = d
                .hands
                .iter_mut()
                .enumerate()
                .filter(|(i, _)| *i != o)
                .map(|(_, h)| h)
                .collect();
            redeal_where(&mut piles, &|_, _| true, rng);
        }
        for h in d.hands.iter_mut() {
            h.sort_unstable();
        }
        d.seed = rng.gen();
        d
    }
}
