use ludo_core::{Determinize, Seat};
use rand::Rng;

use super::{BargainHunter, Card, State};
use crate::deck::redeal_where;

impl Determinize for BargainHunter {
    /// What the observer has not seen is redealt among itself, sizes kept:
    /// the other hands (no hand gets a color its player is known to lack),
    /// the Junk Piles of the others (the game is one of memory, the AI does
    /// not remember what went where), the stock and the trash. The
    /// Bargain Piles are public and kept. The seed of the next shuffles is
    /// redrawn.
    fn determinize<R: Rng + ?Sized>(s: &State, observer: Seat, rng: &mut R) -> State {
        let mut d = s.clone();
        let o = observer.index();
        let voids: Vec<[bool; 6]> = (0..d.hands.len())
            .filter(|&i| i != o)
            .map(|i| d.void[i])
            .collect();
        let hands = voids.len();
        {
            let mut piles: Vec<&mut Vec<Card>> = d
                .hands
                .iter_mut()
                .enumerate()
                .filter(|(i, _)| *i != o)
                .map(|(_, h)| h)
                .collect();
            piles.extend(
                d.junk
                    .iter_mut()
                    .enumerate()
                    .filter(|(i, _)| *i != o)
                    .map(|(_, j)| j),
            );
            piles.push(&mut d.stock);
            piles.push(&mut d.trash);
            redeal_where(
                &mut piles,
                &|k, card: Card| k >= hands || card.color().is_none_or(|c| !voids[k][c.index()]),
                rng,
            );
        }
        for h in d.hands.iter_mut() {
            h.sort_unstable();
        }
        d.seed = rng.gen();
        d
    }
}
