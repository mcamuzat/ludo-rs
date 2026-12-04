//! [R] Hand ranks: like poker, but a straight beats a full house; 2s in the
//! bucket are wild.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Category {
    NoPair,
    OnePair,
    TwoPair,
    ThreeOfAKind,
    FullHouse,
    Straight,
    FourOfAKind,
    FiveOfAKind,
}

/// A hand as scored: its category, then the values that break ties (the
/// groups by size, then the kickers, highest first). A longer key wins on an
/// equal prefix: a kicker is better than nothing [R].
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Hand {
    pub category: Category,
    pub key: Vec<u8>,
    /// The dice with each wild 2 turned into the value chosen for it,
    /// ordered as read (groups first).
    pub dice: Vec<u8>,
}

/// The rank of `dice` taken at face value.
fn plain(dice: &[u8]) -> Hand {
    let mut counts = [0u8; 7];
    for &d in dice {
        counts[usize::from(d)] += 1;
    }
    // Groups: (size, value), biggest then highest first.
    let mut groups: Vec<(u8, u8)> = (1..=6u8)
        .filter(|&v| counts[usize::from(v)] > 0)
        .map(|v| (counts[usize::from(v)], v))
        .collect();
    groups.sort_unstable_by(|a, b| b.cmp(a));
    let ordered: Vec<u8> = groups
        .iter()
        .flat_map(|&(n, v)| std::iter::repeat_n(v, usize::from(n)))
        .collect();
    let key: Vec<u8> = groups.iter().map(|g| g.1).collect();
    let sizes: Vec<u8> = groups.iter().map(|g| g.0).collect();
    let straight = dice.len() == 5 && groups.len() == 5 && groups[0].1 - groups[4].1 == 4;
    let category = match sizes.as_slice() {
        [5] => Category::FiveOfAKind,
        [4, ..] => Category::FourOfAKind,
        _ if straight => Category::Straight,
        [3, 2] => Category::FullHouse,
        [3, ..] => Category::ThreeOfAKind,
        [2, 2, ..] => Category::TwoPair,
        [2, ..] => Category::OnePair,
        _ => Category::NoPair,
    };
    Hand {
        category,
        key,
        dice: ordered,
    }
}

/// [R] The best hand `bucket` makes, each 2 standing for any value.
pub fn best_hand(bucket: &[u8]) -> Hand {
    let fixed: Vec<u8> = bucket.iter().copied().filter(|&d| d != 2).collect();
    let wilds = bucket.len() - fixed.len();
    let mut best: Option<Hand> = None;
    // Values for the wilds, non-decreasing: combinations with repetition.
    let mut values = vec![1u8; wilds];
    loop {
        let mut dice = fixed.clone();
        dice.extend_from_slice(&values);
        let hand = plain(&dice);
        if best.as_ref().is_none_or(|b| hand > *b) {
            best = Some(hand);
        }
        // Next combination.
        let Some(i) = (0..wilds).rev().find(|&i| values[i] < 6) else {
            break;
        };
        let v = values[i] + 1;
        for value in &mut values[i..] {
            *value = v;
        }
    }
    best.expect("at least one assignment")
}
