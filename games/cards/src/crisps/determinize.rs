use ludo_core::{Determinize, Seat};
use rand::Rng;

use super::{other, Card, Crisps, State};
use crate::deck::redeal_where;

impl Determinize for Crisps {
    /// The other hand (bar the cards it is known to hold), the pile and the
    /// cards set aside are redealt among themselves, sizes kept; the seed of
    /// the deals to come is redrawn.
    fn determinize<R: Rng + ?Sized>(s: &State, observer: Seat, rng: &mut R) -> State {
        let mut d = s.clone();
        let opp = other(observer).index();
        let mut unknown = d.hands[opp].clone();
        for &card in &d.known[opp] {
            if let Some(at) = unknown.iter().position(|&c| c == card) {
                unknown.remove(at);
            }
        }
        {
            let mut piles: Vec<&mut Vec<Card>> = vec![&mut unknown, &mut d.pile, &mut d.set_aside];
            redeal_where(&mut piles, &|_, _| true, rng);
        }
        let mut hand = d.known[opp].clone();
        hand.extend(unknown);
        hand.sort_unstable();
        d.hands[opp] = hand;
        d.seed = rng.gen();
        d
    }
}

#[cfg(test)]
mod tests {
    use ludo_core::{Determinize, Game, Seat, Viewer};
    use rand::rngs::SmallRng;
    use rand::SeedableRng;

    use crate::crisps::{Config, Crisps};

    #[test]
    fn the_other_hand_moves_but_known_cards_stay() {
        let mut s = Crisps::new(&Config::default(), 2, 4);
        s.known[1] = vec![s.hands[1][0]];
        let view = Crisps::view(&s, Viewer::Seat(Seat(0)));
        let mut hands = Vec::new();
        for seed in 0..20 {
            let d = Crisps::determinize(&s, Seat(0), &mut SmallRng::seed_from_u64(seed));
            assert_eq!(Crisps::view(&d, Viewer::Seat(Seat(0))), view);
            assert_eq!(d.hands[0], s.hands[0]);
            assert!(d.hands[1].contains(&s.known[1][0]));
            assert_eq!(d.hands[1].len(), s.hands[1].len());
            hands.push(d.hands[1].clone());
        }
        hands.dedup();
        assert!(hands.len() > 1);
    }
}
