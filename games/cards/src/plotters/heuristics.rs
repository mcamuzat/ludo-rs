use ludo_core::{Heuristics, Seat};
use rand::Rng;

use super::{pick_size, top_values, Action, Card, Color, Phase, Plotters, State};

/// How far apart two totals must be for the leader to be nearly sure.
const SPREAD: f64 = 10.0;
/// Candidate shares the search looks at.
const SHARES: usize = 6;
/// What a card nobody has played yet is worth to a pick.
const UNKNOWN: f64 = 0.3;

fn pick<T: Clone, R: Rng + ?Sized>(items: &[T], rng: &mut R) -> T {
    items[rng.gen::<u32>() as usize % items.len()].clone()
}

/// A smooth stand-in for the round score of piles of these sizes: the
/// score itself (without rounding), a taste for big piles, a distaste for
/// the others.
fn worth(sizes: [usize; 4], discard: usize) -> f64 {
    let mut s = sizes;
    s.sort_unstable_by(|a, b| b.cmp(a));
    let rest = s[2] + s[3] + discard;
    let score = (s[0] * s[1]) as f64 / rest.max(1) as f64;
    score + 0.05 * (s[0] + s[1]) as f64 - 0.02 * rest as f64
}

/// The worth of piles, once a seat with the four colours has chosen the
/// best two.
fn worth_choosing(sizes: [usize; 4], discard: usize, kept: Option<[Color; 2]>) -> f64 {
    match kept {
        Some(k) => {
            let mut open = sizes;
            let mut out = discard;
            for c in Color::ALL {
                if !k.contains(&c) {
                    out += open[c.index()];
                    open[c.index()] = 0;
                }
            }
            worth(open, out)
        }
        None if sizes.iter().all(|&n| n > 0) => best_keep(sizes, discard).1,
        None => worth(sizes, discard),
    }
}

/// The best two colours to keep among four open piles.
fn best_keep(sizes: [usize; 4], discard: usize) -> ([Color; 2], f64) {
    let mut best = ([Color::Blue, Color::Green], f64::MIN);
    for a in 0..4 {
        for b in a + 1..4 {
            let pair = [Color::ALL[a], Color::ALL[b]];
            let w = worth_choosing(sizes, discard, Some(pair));
            if w > best.1 {
                best = (pair, w);
            }
        }
    }
    best
}

/// What `seat` would be worth after receiving `cards`.
fn worth_after(s: &State, seat: Seat, cards: &[Card]) -> f64 {
    let i = seat.index();
    let mut sizes = s.sizes(seat);
    let mut discard = s.discards[i].len();
    for c in cards {
        match s.kept[i] {
            Some(k) if !k.contains(&c.color) => discard += 1,
            _ => sizes[c.color.index()] += 1,
        }
    }
    worth_choosing(sizes, discard, s.kept[i])
}

/// The colours `seat` is going for: the two it keeps, else the two biggest
/// piles (the hand breaks ties).
fn targets(s: &State, seat: Seat) -> [bool; 4] {
    let i = seat.index();
    if let Some(k) = s.kept[i] {
        return Color::ALL.map(|c| k.contains(&c));
    }
    let key = |c: Color| {
        let held = s.hands[i].iter().filter(|x| x.color == c).count();
        s.piles[i][c.index()].len() as f64 + 0.25 * held as f64 - 0.001 * c.index() as f64
    };
    let mut order = Color::ALL;
    order.sort_by(|&a, &b| key(b).total_cmp(&key(a)));
    Color::ALL.map(|c| c == order[0] || c == order[1])
}

/// Shares of the trick ranked by what they give the first winner.
fn ranked_shares(s: &State, seat: Seat) -> Vec<(f64, Vec<Card>)> {
    let mut shares: Vec<(f64, Vec<Card>)> = State::subsets(&s.trick_cards(), pick_size(s.players))
        .into_iter()
        .map(|cards| (worth_after(s, seat, &cards), cards))
        .collect();
    shares.sort_by(|a, b| b.0.total_cmp(&a.0));
    shares
}

fn keep_choice(s: &State, seat: Seat) -> [Color; 2] {
    best_keep(s.sizes(seat), s.discards[seat.index()].len()).0
}

/// How good playing `card` looks for `seat`: the chance to be first (with
/// the best share) or second (with the rest) times what that is worth.
fn card_worth(s: &State, card: Card, target: &[bool; 4]) -> f64 {
    let n = usize::from(s.players);
    let k = pick_size(s.players);
    let remaining = (n - s.trick.len() - 1) as f64;
    let top = top_values(s.players);
    let val = |c: Card| if target[c.color.index()] { 1.0 } else { -0.6 };
    let mut values: Vec<f64> = s.trick.iter().map(|p| val(p.card)).collect();
    values.push(val(card));
    let trump = s.led().unwrap_or(card.color);
    let high = s
        .trick
        .iter()
        .filter(|p| p.card.color == trump)
        .map(|p| p.card.value)
        .max()
        .unwrap_or(0);
    let low = s
        .trick
        .iter()
        .filter(|p| p.card.color != trump)
        .map(|p| p.card.value)
        .min();
    let unknown = remaining as usize;
    values.extend(std::iter::repeat_n(UNKNOWN, unknown));
    let tie = if target[card.color.index()] {
        0.0
    } else {
        0.01
    } + 0.0005 * f64::from(card.value);
    if card.color == trump {
        if card.value < high {
            return tie;
        }
        let chance = (f64::from(card.value) / f64::from(top[trump.index()])).powf(remaining);
        values.sort_by(|a, b| b.total_cmp(a));
        chance * values.iter().take(k).sum::<f64>() + tie
    } else {
        if low.is_some_and(|l| card.value >= l) {
            return tie;
        }
        let vm = f64::from(top[card.color.index()]);
        let chance = (1.0 - f64::from(card.value) / vm)
            .max(0.0)
            .powf(remaining * 0.7);
        values.sort_by(|a, b| a.total_cmp(b));
        chance * values.iter().take(n - k).sum::<f64>() + tie
    }
}

fn play_choice(s: &State, seat: Seat) -> Card {
    let target = targets(s, seat);
    s.playable(seat)
        .into_iter()
        .max_by(|&a, &b| card_worth(s, a, &target).total_cmp(&card_worth(s, b, &target)))
        .expect("a card to play")
}

impl Heuristics for Plotters {
    fn rollout_action<R: Rng + ?Sized>(s: &State, seat: Seat, rng: &mut R) -> Action {
        match s.phase {
            Phase::Pick => {
                let shares = ranked_shares(s, seat);
                // Mostly the best share, sometimes the next.
                let at = usize::from(rng.gen_bool(0.15) && shares.len() > 1);
                Action::Pick {
                    cards: shares[at].1.clone(),
                }
            }
            Phase::Keep => Action::Keep {
                colors: keep_choice(s, seat),
            },
            _ => {
                let playable = s.playable(seat);
                if rng.gen_bool(0.15) {
                    return Action::Play(pick(&playable, rng));
                }
                Action::Play(play_choice(s, seat))
            }
        }
    }

    /// Once the round the search started in is scored, the totals.
    fn evaluate(root: &State, sim: &State) -> Option<Vec<f64>> {
        if sim.round == root.round || sim.phase == Phase::Over {
            return None;
        }
        let totals: Vec<f64> = sim.totals.iter().map(|&t| f64::from(t)).collect();
        let n = totals.len();
        Some(
            (0..n)
                .map(|i| {
                    let sum: f64 = (0..n)
                        .filter(|&j| j != i)
                        .map(|j| 0.5 + 0.5 * ((totals[i] - totals[j]) / SPREAD).tanh())
                        .sum();
                    sum / (n - 1) as f64
                })
                .collect(),
        )
    }

    /// Picking: the best few shares rather than every combination.
    fn search_actions(s: &State, seat: Seat) -> Vec<Action> {
        if s.phase == Phase::Pick {
            return ranked_shares(s, seat)
                .into_iter()
                .take(SHARES)
                .map(|(_, cards)| Action::Pick { cards })
                .collect();
        }
        s.moves(seat)
    }

    fn random_actions(s: &State, seat: Seat) -> Vec<Action> {
        Self::search_actions(s, seat)
    }
}
