use ludo_core::{Determinize, Seat};
use rand::Rng;

use super::{Bookshop, Card, State, SUITS};
use crate::deck::redeal_where;

impl Determinize for Bookshop {
    /// The other hands (with whatever they are adding face down) and the
    /// cards set aside are redealt among themselves, sizes kept, no hand
    /// getting a colour its player failed to follow; the others are taken
    /// to add nothing. The seed of the rounds to come is redrawn.
    fn determinize<R: Rng + ?Sized>(s: &State, observer: Seat, rng: &mut R) -> State {
        let mut d = s.clone();
        let o = observer.index();
        let others: Vec<usize> = (0..d.hands.len()).filter(|&i| i != o).collect();
        for &i in &others {
            let dump = std::mem::take(&mut d.dumps[i]);
            d.hands[i].extend(dump);
        }
        let voids: Vec<[bool; SUITS as usize]> = others.iter().map(|&i| d.void[i]).collect();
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
                &|k, card: Card| k >= voids.len() || !voids[k][usize::from(card.suit)],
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

    use crate::bookshop::{Bookshop, Config};

    #[test]
    fn hidden_cards_move_but_not_what_the_observer_sees() {
        for players in 3..=5u8 {
            let s = Bookshop::new(&Config::default(), players, 5);
            let view = Bookshop::view(&s, Viewer::Seat(Seat(0)));
            let mut hands = Vec::new();
            for seed in 0..20 {
                let d = Bookshop::determinize(&s, Seat(0), &mut SmallRng::seed_from_u64(seed));
                assert_eq!(Bookshop::view(&d, Viewer::Seat(Seat(0))), view);
                hands.push(d.hands[1].clone());
            }
            hands.dedup();
            assert!(hands.len() > 1);
        }
    }
}
