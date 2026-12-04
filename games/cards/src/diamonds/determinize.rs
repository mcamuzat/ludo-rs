use ludo_core::{Determinize, Seat};
use rand::Rng;

use super::{Card, Diamonds, State};
use crate::deck::redeal_where;

impl Determinize for Diamonds {
    /// The other hands and the undealt cards are redealt among themselves,
    /// sizes kept: no hand gets a suit its player is known to lack, and the
    /// cards the observer passed stay with whoever received them (until
    /// played). The others' chosen cards are forgotten and the seed of the
    /// next deals is redrawn. The Vaults only change through public actions:
    /// they are kept.
    fn determinize<R: Rng + ?Sized>(s: &State, observer: Seat, rng: &mut R) -> State {
        let mut d = s.clone();
        let o = observer.index();
        for (i, chosen) in d.chosen.iter_mut().enumerate() {
            if i != o {
                *chosen = None;
            }
        }
        let target = s.pass_target(observer).index();
        let pinned: Vec<Card> = if target != o {
            d.hands[target]
                .iter()
                .copied()
                .filter(|c| s.passed[o].contains(c))
                .collect()
        } else {
            Vec::new()
        };
        d.hands[target].retain(|c| !pinned.contains(c));
        let voids: Vec<Option<[bool; 4]>> = (0..d.hands.len())
            .filter(|&i| i != o)
            .map(|i| Some(d.void[i]))
            .chain([None])
            .collect();
        {
            let mut piles: Vec<&mut Vec<Card>> = d
                .hands
                .iter_mut()
                .enumerate()
                .filter(|(i, _)| *i != o)
                .map(|(_, h)| h)
                .collect();
            piles.push(&mut d.set_aside);
            redeal_where(
                &mut piles,
                &|k, card: Card| voids[k].is_none_or(|v| !v[card.suit.index()]),
                rng,
            );
        }
        d.hands[target].extend(pinned);
        for h in d.hands.iter_mut() {
            h.sort_unstable();
        }
        d.seed = rng.gen();
        d
    }
}
