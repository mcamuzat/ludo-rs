use ludo_core::{Determinize, Seat};
use rand::Rng;

use super::{sort_hand, Card, Gachapon, State, SUITS};
use crate::deck::redeal_where;

impl Determinize for Gachapon {
    /// The other hands, the deck, the draw piles (unseen by their owners
    /// too) and the discarded hands are redealt among themselves, sizes
    /// kept: no hand gets a colour its player failed to follow, and the
    /// Refund card stays in the deck. The seed of the rounds to come is
    /// redrawn.
    fn determinize<R: Rng + ?Sized>(s: &State, observer: Seat, rng: &mut R) -> State {
        let mut d = s.clone();
        let o = observer.index();
        let n = d.hands.len();
        // Bucket k: hands of the other seats (in seat order), then the deck,
        // the piles and the discards.
        let others: Vec<usize> = (0..n).filter(|&i| i != o).collect();
        let voids: Vec<[bool; SUITS as usize]> = others.iter().map(|&i| d.void[i]).collect();
        let deck_bucket = others.len();
        {
            let State {
                hands,
                deck,
                piles,
                discarded,
                ..
            } = &mut d;
            let mut buckets: Vec<&mut Vec<Card>> = hands
                .iter_mut()
                .enumerate()
                .filter(|(i, _)| *i != o)
                .map(|(_, h)| h)
                .collect();
            buckets.push(deck);
            buckets.extend(piles.iter_mut());
            buckets.push(discarded);
            redeal_where(
                &mut buckets,
                &|k, card: Card| match card {
                    Card::Refund => k == deck_bucket,
                    Card::Toy { suit, .. } => k >= voids.len() || !voids[k][usize::from(suit)],
                },
                rng,
            );
        }
        for &i in &others {
            sort_hand(&mut d.hands[i]);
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

    use crate::gachapon::{Card, Config, Gachapon};

    #[test]
    fn hidden_cards_move_but_not_what_the_observer_sees() {
        for players in 2..=4u8 {
            let s = Gachapon::new(&Config::default(), players, 5);
            let view = Gachapon::view(&s, Viewer::Seat(Seat(0)));
            let mut hands = Vec::new();
            for seed in 0..20 {
                let d = Gachapon::determinize(&s, Seat(0), &mut SmallRng::seed_from_u64(seed));
                assert_eq!(Gachapon::view(&d, Viewer::Seat(Seat(0))), view);
                assert!(d.deck.contains(&Card::Refund));
                hands.push(d.hands[1].clone());
            }
            hands.dedup();
            assert!(hands.len() > 1);
        }
    }

    #[test]
    fn a_known_void_is_kept() {
        let mut s = Gachapon::new(&Config::default(), 4, 9);
        // Seat 2 is void in colour 0: give its colour-0 cards to the deck.
        let reds: Vec<Card> = s.hands[2]
            .iter()
            .copied()
            .filter(|c| c.suit() == Some(0))
            .collect();
        for red in reds {
            let swap = s
                .deck
                .iter()
                .position(|c| c.suit().is_some_and(|x| x != 0))
                .unwrap();
            let other = s.deck[swap];
            s.deck[swap] = red;
            let at = s.hands[2].iter().position(|&c| c == red).unwrap();
            s.hands[2][at] = other;
        }
        s.void[2][0] = true;
        for seed in 0..20 {
            let d = Gachapon::determinize(&s, Seat(0), &mut SmallRng::seed_from_u64(seed));
            assert!(d.hands[2].iter().all(|c| c.suit() != Some(0)));
        }
    }
}
