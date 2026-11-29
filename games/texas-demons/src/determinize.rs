use cards::deck::redeal_where;
use ludo_core::{Determinize, Seat};
use rand::Rng;

use super::{void_excludes, State, TexasDemons, Tile};

impl Determinize for TexasDemons {
    /// Every tile the observer cannot see is redealt: the other hands
    /// (except the tiles it gave its partner), the Leftovers and every
    /// face-down bone (unseen by its owner too). A hand gets no tile of a
    /// suit its seat failed to follow. Secret passes are chosen again.
    fn determinize<R: Rng + ?Sized>(s: &State, observer: Seat, rng: &mut R) -> State {
        let mut d = s.clone();
        let o = observer.index();
        let trump = d.trump;
        let fixed: Vec<Tile> = match (d.partner(observer), d.gave[o]) {
            (Some(_), Some(gave)) => gave.to_vec(),
            _ => Vec::new(),
        };
        let others: Vec<usize> = (0..d.hands.len()).filter(|&i| i != o).collect();
        let mut kept: Vec<Vec<Tile>> = Vec::new();
        let mut buckets: Vec<Vec<Tile>> = Vec::new();
        for &i in &others {
            let (k, b): (Vec<Tile>, Vec<Tile>) = d.hands[i].iter().partition(|t| fixed.contains(t));
            kept.push(k);
            buckets.push(b);
        }
        let voids: Vec<[bool; 10]> = others.iter().map(|&i| d.void[i]).collect();
        let mut downs: Vec<Tile> = d.bones.iter().flatten().filter_map(|b| b.down).collect();
        let sizes: Vec<usize> = d.leftovers.iter().map(Vec::len).collect();
        let mut leftovers: Vec<Tile> = d.leftovers.concat();
        {
            let mut refs: Vec<&mut Vec<Tile>> = buckets.iter_mut().collect();
            refs.push(&mut downs);
            refs.push(&mut leftovers);
            let hands = others.len();
            redeal_where(
                &mut refs,
                &|k, t: Tile| k >= hands || !void_excludes(&voids[k], t, trump),
                rng,
            );
        }
        for ((&i, k), b) in others.iter().zip(kept).zip(buckets) {
            d.hands[i] = k.into_iter().chain(b).collect();
            if d.passes[i].is_some() {
                d.passes[i] = Some([d.hands[i][0], d.hands[i][1]]);
            }
        }
        let mut downs = downs.into_iter();
        for b in d.bones.iter_mut().flatten() {
            if b.down.is_some() {
                b.down = downs.next();
            }
        }
        let mut leftovers = leftovers.into_iter();
        d.leftovers = sizes
            .iter()
            .map(|&n| leftovers.by_ref().take(n).collect())
            .collect();
        d.seed = rng.gen();
        d
    }
}
