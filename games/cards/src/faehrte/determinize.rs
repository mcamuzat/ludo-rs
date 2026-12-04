use ludo_core::{Determinize, Seat};
use rand::Rng;

use super::{Card, Faehrte, Phase, State};
use crate::deck::redeal_where;

impl Determinize for Faehrte {
    /// Redealt among the unknowns: the other hands (sizes kept, none getting
    /// a color it is known to lack) and the hidden cards of the others still
    /// face down (never a joker). The observer knows its own hidden card,
    /// not where it lies in the pile.
    fn determinize<R: Rng + ?Sized>(s: &State, observer: Seat, rng: &mut R) -> State {
        let mut d = s.clone();
        d.seed = rng.gen();
        if d.phase == Phase::Over {
            return d;
        }
        let me = observer.index();
        let n = d.hands.len();
        let others: Vec<usize> = (0..n).filter(|&i| i != me).collect();
        // The others' hidden cards still face down.
        let mut face_down: Vec<Card> = if d.pile.is_empty() {
            others.iter().filter_map(|&i| d.hidden[i]).collect()
        } else {
            let mut rest = d.pile[d.revealed..].to_vec();
            if let Some(mine) = d.hidden[me] {
                if let Some(at) = rest.iter().position(|&c| c == mine) {
                    rest.remove(at);
                }
            }
            rest
        };
        let voids: Vec<[bool; 4]> = others.iter().map(|&i| d.void[i]).collect();
        let k = others.len();
        let mut hands: Vec<Vec<Card>> = others.iter().map(|&i| d.hands[i].clone()).collect();
        {
            let mut targets: Vec<&mut Vec<Card>> = hands.iter_mut().collect();
            targets.push(&mut face_down);
            redeal_where(
                &mut targets,
                &|t, card: Card| {
                    if t == k {
                        card != Card::Joker
                    } else {
                        card.color().is_none_or(|c| !voids[t][c.index()])
                    }
                },
                rng,
            );
        }
        for (h, &i) in hands.into_iter().zip(&others) {
            let mut h = h;
            h.sort();
            d.hands[i] = h;
        }
        if d.pile.is_empty() {
            let mut it = face_down.into_iter();
            for &i in &others {
                if d.hidden[i].is_some() {
                    d.hidden[i] = it.next();
                }
            }
        } else {
            let mut rest = face_down;
            if let Some(mine) = d.hidden[me] {
                if !d.pile[..d.revealed].contains(&mine) {
                    rest.push(mine);
                }
            }
            for i in (1..rest.len()).rev() {
                let j = (rng.gen::<u32>() % (i as u32 + 1)) as usize;
                rest.swap(i, j);
            }
            d.pile.truncate(d.revealed);
            d.pile.extend(rest);
            // Who hid what among the others is unknown: only the pile counts.
            for &i in &others {
                d.hidden[i] = None;
            }
        }
        d
    }
}
