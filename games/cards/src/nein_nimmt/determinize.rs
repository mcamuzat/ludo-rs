use ludo_core::{Determinize, Seat};
use rand::Rng;

use super::{other, suit_index, NeinNimmt, State};
use crate::deck::{redeal_where, Card};

impl Determinize for NeinNimmt {
    /// The other hand, every face-down strawman (unseen by their owner too)
    /// and the undealt cards are redealt among themselves, the other hand
    /// getting no card of a suit it failed to follow.
    fn determinize<R: Rng + ?Sized>(s: &State, observer: Seat, rng: &mut R) -> State {
        let mut d = s.clone();
        let opp = other(observer);
        let void = d.void[opp.index()];
        let mut downs: Vec<Card> = d
            .strawmen
            .iter()
            .flat_map(|stacks| stacks.iter().filter_map(|st| st.down))
            .collect();
        {
            let (hands, unused) = (&mut d.hands, &mut d.unused);
            let mut buckets: Vec<&mut Vec<Card>> =
                vec![&mut hands[opp.index()], &mut downs, unused];
            redeal_where(
                &mut buckets,
                &|k, card: Card| k != 0 || !void[suit_index(card.suit().expect("a suit"))],
                rng,
            );
        }
        let mut downs = downs.into_iter();
        for stacks in &mut d.strawmen {
            for st in stacks.iter_mut() {
                if st.down.is_some() {
                    st.down = downs.next();
                }
            }
        }
        d.seed = rng.gen();
        d
    }
}
