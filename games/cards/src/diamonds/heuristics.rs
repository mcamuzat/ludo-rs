use ludo_core::{Heuristics, Seat};
use rand::Rng;

use super::{Action, Card, Diamonds, Phase, State, Suit};

/// How far apart two scores must be for the leader to be nearly sure.
const SPREAD: f64 = 6.0;

fn pick<T: Clone, R: Rng + ?Sized>(items: &[T], rng: &mut R) -> T {
    items[rng.gen::<u32>() as usize % items.len()].clone()
}

/// What a discard's Suit Action is worth to `seat`.
fn discard_worth(s: &State, seat: Seat, suit: Suit) -> u32 {
    let t = s.team(seat);
    match suit {
        Suit::Diamonds => 4,
        Suit::Spades if s.showroom[t] > 0 => 3,
        Suit::Clubs if !s.victims(seat).is_empty() => 3,
        Suit::Hearts => 2,
        _ => 0,
    }
}

/// Sensible sets of cards to pass: the lowest, the highest, a short suit,
/// the lowest keeping the Diamonds.
fn pass_candidates(s: &State, seat: Seat) -> Vec<Vec<Card>> {
    let hand = &s.hands[seat.index()];
    let k = usize::from(s.pass_count);
    let mut by_value = hand.clone();
    by_value.sort_by_key(|c| (c.value, c.suit));
    let mut out: Vec<Vec<Card>> = vec![
        by_value[..k].to_vec(),
        by_value[by_value.len() - k..].to_vec(),
    ];
    let mut by_length = hand.clone();
    by_length.sort_by_key(|c| {
        (
            hand.iter().filter(|x| x.suit == c.suit).count(),
            c.suit,
            c.value,
        )
    });
    out.push(by_length[..k].to_vec());
    let mut others: Vec<Card> = by_value
        .iter()
        .copied()
        .filter(|c| c.suit != Suit::Diamonds)
        .collect();
    others.extend(
        by_value
            .iter()
            .copied()
            .filter(|c| c.suit == Suit::Diamonds),
    );
    out.push(others[..k].to_vec());
    for set in out.iter_mut() {
        set.sort_unstable();
    }
    out.sort();
    out.dedup();
    out
}

impl Heuristics for Diamonds {
    fn rollout_action<R: Rng + ?Sized>(s: &State, seat: Seat, rng: &mut R) -> Action {
        if s.steal.is_some() {
            let victims = s.victims(seat);
            return Action::Steal(
                *victims
                    .iter()
                    .max_by_key(|v| (s.score(v.index()), v.0))
                    .expect("a choice"),
            );
        }
        match s.phase {
            Phase::PassCount => Action::PassCount(1 + (rng.gen::<u32>() % 3) as u8),
            Phase::Passing => Action::Pass(pick(&pass_candidates(s, seat), rng)),
            _ => {
                let playable = s.playable(seat);
                if rng.gen_bool(0.25) {
                    return Action::Play(pick(&playable, rng));
                }
                match s.led() {
                    // Off-suit: the best Suit Action, lowest card.
                    Some(led) if playable.iter().all(|c| c.suit != led) => Action::Play(
                        *playable
                            .iter()
                            .max_by_key(|c| {
                                (discard_worth(s, seat, c.suit), std::cmp::Reverse(c.value))
                            })
                            .expect("a card"),
                    ),
                    // Following: the highest if it beats the trick, else
                    // the lowest.
                    Some(led) => {
                        let best = s
                            .trick
                            .iter()
                            .filter(|p| p.card.suit == led)
                            .map(|p| p.card.value)
                            .max()
                            .unwrap_or(0);
                        let high = *playable.iter().max_by_key(|c| c.value).expect("a card");
                        if high.value > best {
                            Action::Play(high)
                        } else {
                            Action::Play(*playable.iter().min_by_key(|c| c.value).expect("a card"))
                        }
                    }
                    // Leading: a high card.
                    None => Action::Play(
                        *playable
                            .iter()
                            .max_by_key(|c| (c.value, discard_worth(s, seat, c.suit)))
                            .expect("a card"),
                    ),
                }
            }
        }
    }

    /// Once the round the search started in is scored, the scores.
    fn evaluate(root: &State, sim: &State) -> Option<Vec<f64>> {
        if sim.round == root.round || sim.phase == Phase::Over {
            return None;
        }
        let scores: Vec<f64> = sim
            .seat_scores()
            .iter()
            .map(|&(p, _)| f64::from(p))
            .collect();
        let n = scores.len();
        Some(
            (0..n)
                .map(|i| {
                    let others: Vec<usize> = (0..n)
                        .filter(|&j| sim.team(Seat(j as u8)) != sim.team(Seat(i as u8)))
                        .collect();
                    let sum: f64 = others
                        .iter()
                        .map(|&j| 0.5 + 0.5 * ((scores[i] - scores[j]) / SPREAD).tanh())
                        .sum();
                    sum / others.len() as f64
                })
                .collect(),
        )
    }

    /// Passing: a few sensible sets rather than every combination.
    fn search_actions(s: &State, seat: Seat) -> Vec<Action> {
        if s.phase == Phase::Passing && s.steal.is_none() {
            return pass_candidates(s, seat)
                .into_iter()
                .map(Action::Pass)
                .collect();
        }
        s.moves(seat)
    }

    fn random_actions(s: &State, seat: Seat) -> Vec<Action> {
        Self::search_actions(s, seat)
    }
}
