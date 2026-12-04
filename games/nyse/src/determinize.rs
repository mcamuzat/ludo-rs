use ludo_core::{Determinize, Seat};
use rand::seq::SliceRandom;
use rand::Rng;

use crate::{Kind, Nyse, State};

impl Determinize for Nyse {
    /// Colours are public: only markings are hidden. Every marking
    /// `observer` has not seen (other hands, the offered chip, the supply
    /// piles, the valuation markers, the discards) is shuffled among the
    /// unseen chips of the same colour.
    fn determinize<R: Rng + ?Sized>(s: &State, observer: Seat, rng: &mut R) -> State {
        let mut d = s.clone();
        for color in 0..4 {
            let mut slots: Vec<&mut Kind> = Vec::new();
            for hand in d.hands.iter_mut() {
                slots.extend(
                    hand.iter_mut()
                        .filter(|c| c.color.index() == color && !c.seen_by(observer))
                        .map(|c| &mut c.kind),
                );
            }
            slots.extend(
                d.offered
                    .iter_mut()
                    .map(|(_, c)| c)
                    .chain(d.removed.iter_mut())
                    .filter(|c| c.color.index() == color && !c.seen_by(observer))
                    .map(|c| &mut c.kind),
            );
            slots.extend(d.piles[color].iter_mut());
            let mut kinds: Vec<Kind> = slots.iter().map(|k| **k).collect();
            kinds.shuffle(rng);
            for (slot, kind) in slots.into_iter().zip(kinds) {
                *slot = kind;
            }
        }
        d
    }
}
