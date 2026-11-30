use ludo_core::{Determinize, Seat};
use rand::Rng;

use super::{Card, Inflation, State};
use crate::deck::redeal_where;

impl Determinize for Inflation {
    /// The other hands and the cards set aside are redealt among
    /// themselves, sizes kept, no hand getting a number its player failed
    /// to follow; the seed of the hands to come is redrawn.
    fn determinize<R: Rng + ?Sized>(s: &State, observer: Seat, rng: &mut R) -> State {
        let mut d = s.clone();
        let o = observer.index();
        let others: Vec<usize> = (0..d.hands.len()).filter(|&i| i != o).collect();
        let voids: Vec<[bool; 11]> = others.iter().map(|&i| d.void[i]).collect();
        {
            let State { hands, aside, .. } = &mut d;
            let mut buckets: Vec<&mut Vec<Card>> = hands
                .iter_mut()
                .enumerate()
                .filter(|(i, _)| *i != o)
                .map(|(_, h)| h)
                .collect();
            buckets.push(aside);
            redeal_where(
                &mut buckets,
                &|k, card: Card| k >= voids.len() || !voids[k][usize::from(card)],
                rng,
            );
        }
        for &i in &others {
            d.hands[i].sort_unstable();
        }
        d.seed = rng.gen();
        d
    }
}

#[cfg(test)]
mod tests {
    use ludo_core::{Determinize, Game, Seat, Viewer};
    use rand::rngs::SmallRng;
    use rand::SeedableRng;

    use crate::inflation::{Config, Inflation};

    #[test]
    fn hidden_cards_move_but_not_what_the_observer_sees() {
        let s = Inflation::new(&Config::default(), 4, 5);
        let view = Inflation::view(&s, Viewer::Seat(Seat(0)));
        let mut hands = Vec::new();
        for seed in 0..20 {
            let d = Inflation::determinize(&s, Seat(0), &mut SmallRng::seed_from_u64(seed));
            assert_eq!(Inflation::view(&d, Viewer::Seat(Seat(0))), view);
            hands.push(d.hands[1].clone());
        }
        hands.dedup();
        assert!(hands.len() > 1);
    }
}
