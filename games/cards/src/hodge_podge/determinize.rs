use ludo_core::{Determinize, Seat};
use rand::seq::SliceRandom;
use rand::Rng;

use super::{Card, HodgePodge, Phase, State};

impl Determinize for HodgePodge {
    /// The other hands and their hidden choices are redealt among
    /// themselves, sizes kept. All-Stars stay where they are: they only
    /// ever move openly. What the observer passed its partner is forgotten.
    fn determinize<R: Rng + ?Sized>(s: &State, observer: Seat, rng: &mut R) -> State {
        let mut d = s.clone();
        let o = observer.index();
        let setup = matches!(d.phase, Phase::SetupBench | Phase::SetupPass);
        let others: Vec<usize> = (0..d.hands.len()).filter(|&i| i != o).collect();
        let mut pool: Vec<Card> = Vec::new();
        for &i in &others {
            pool.extend(d.hands[i].iter().copied().filter(|&c| c != Card::AllStar));
            // A face-down timeout card is out of the hand: redeal it too.
            if !setup {
                if let Some(c) = d.chosen[i] {
                    if c != Card::AllStar {
                        pool.push(c);
                    }
                }
            }
        }
        pool.shuffle(rng);
        for &i in &others {
            let stars = d.hands[i].iter().filter(|&&c| c == Card::AllStar).count();
            let size = d.hands[i].len() - stars;
            let mut hand: Vec<Card> = vec![Card::AllStar; stars];
            hand.extend(pool.drain(pool.len() - size..));
            hand.sort();
            d.hands[i] = hand;
            if !setup && d.chosen[i].is_some_and(|c| c != Card::AllStar) {
                d.chosen[i] = pool.pop();
            }
        }
        if setup {
            // A setup choice is still in the hand: pick another one there.
            for &i in &others {
                if d.chosen[i].is_some() {
                    let hand = &d.hands[i];
                    d.chosen[i] = Some(hand[rng.gen::<u32>() as usize % hand.len()]);
                }
            }
        }
        d.seed = rng.gen();
        d
    }
}
