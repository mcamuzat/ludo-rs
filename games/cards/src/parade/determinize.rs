use ludo_core::{Determinize, Seat};
use rand::Rng;

use super::{Card, Parade, Phase, State};
use crate::deck::redeal_where;

impl Determinize for Parade {
    /// The other hands (with what they have thrown away so far) and the
    /// drawing pile are redealt among themselves, sizes kept; players who had
    /// decided throw away as many cards again, at random.
    fn determinize<R: Rng + ?Sized>(s: &State, observer: Seat, rng: &mut R) -> State {
        let mut d = s.clone();
        if s.phase == Phase::Over {
            // What was thrown away is shown once the game is over.
            return d;
        }
        let o = observer.index();
        let others: Vec<usize> = (0..d.hands.len()).filter(|&i| i != o).collect();
        let thrown: Vec<usize> = others.iter().map(|&i| d.discards[i].len()).collect();
        for &i in &others {
            let dump = std::mem::take(&mut d.discards[i]);
            d.hands[i].extend(dump);
        }
        {
            let State { hands, draw, .. } = &mut d;
            let mut buckets: Vec<&mut Vec<Card>> = hands
                .iter_mut()
                .enumerate()
                .filter(|(i, _)| *i != o)
                .map(|(_, h)| h)
                .collect();
            buckets.push(draw);
            redeal_where(&mut buckets, &|_, _| true, rng);
        }
        for (&i, &n) in others.iter().zip(&thrown) {
            for _ in 0..n {
                let k = rng.gen_range(0..d.hands[i].len() as u32) as usize;
                let card = d.hands[i].remove(k);
                d.discards[i].push(card);
            }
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

    use crate::parade::{Config, Parade};

    #[test]
    fn hidden_cards_move_but_not_what_the_observer_sees() {
        for players in 2..=6u8 {
            let s = Parade::new(&Config::default(), players, 5);
            let view = Parade::view(&s, Viewer::Seat(Seat(0)));
            let mut hands = Vec::new();
            for seed in 0..20 {
                let d = Parade::determinize(&s, Seat(0), &mut SmallRng::seed_from_u64(seed));
                assert_eq!(Parade::view(&d, Viewer::Seat(Seat(0))), view);
                hands.push(d.hands[1].clone());
            }
            hands.dedup();
            assert!(hands.len() > 1);
        }
    }
}
