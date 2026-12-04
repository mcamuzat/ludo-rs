use ludo_core::{Game, Heuristics, Seat};
use rand::Rng;

use crate::{Action, Kind, Phase, SilverScreen, State, PRODUCTION, TITLES};

/// Movies the search looks at, besides making none.
const MOVIES: usize = 8;
/// Up to this many cards in hand, the search ranks every movie; beyond,
/// only the best of each color.
const FULL_SEARCH: usize = 8;
/// How far apart two estimated scores must be for the leader to be nearly
/// sure.
const SPREAD: f64 = 8.0;

/// A seat's score, plus a share of what its hand may still make.
fn estimate(s: &State, seat: usize) -> f64 {
    let hand: f64 = s.hands[seat]
        .iter()
        .map(|&c| worth(c, &s.hands[seat]))
        .sum();
    f64::from(crate::score(s, seat)) + 0.4 * hand
}

/// A rough worth of a card for `hand`: its value, more for the first
/// director and for stars.
fn worth(card: u8, hand: &[u8]) -> f64 {
    let p = PRODUCTION[usize::from(card)];
    let directors = hand
        .iter()
        .filter(|&&c| PRODUCTION[usize::from(c)].kind == Kind::Director)
        .count();
    f64::from(p.value)
        + match p.kind {
            Kind::Director if directors == 0 => 3.0,
            Kind::Director => 0.0,
            Kind::Star => 1.0,
            _ => 0.5,
        }
}

/// What `seat` would pay at most for `lot`. With two players a payment also
/// goes to the opponent, so it counts double.
fn limit(s: &State, seat: usize, lot: &[u8]) -> f64 {
    let w: f64 = lot.iter().map(|&c| worth(c, &s.hands[seat])).sum();
    let factor = if s.players == 2 { 0.3 } else { 0.45 };
    (w * factor).min(f64::from(s.money[seat]))
}

/// The movies worth considering, best first: title, chip, fewest cards.
fn ranked_movies(s: &State, seat: Seat) -> Vec<Action> {
    let mut makes: Vec<(u8, bool, usize, Action)> = SilverScreen::legal_actions(s, seat)
        .into_iter()
        .filter_map(|a| match &a {
            Action::Make { cards, title } => Some((
                TITLES[usize::from(*title)].key(),
                s.chips_left > 0 && crate::earns_chip(cards, *title),
                cards.len(),
                a.clone(),
            )),
            _ => None,
        })
        .collect();
    makes.sort_by(|a, b| (b.0, b.1, a.2).cmp(&(a.0, a.1, b.2)));
    makes.into_iter().map(|m| m.3).collect()
}

/// The movie of highest sum `hand` can make (its best card of each slot,
/// for each color), with its best title: the title only grows with the
/// sum, so it is the best title at reach.
fn greedy_movie(s: &State, hand: &[u8]) -> Option<Action> {
    greedy_movies(s, hand)
        .into_iter()
        .max_by_key(|(k, _)| *k)
        .map(|(_, a)| a)
}

/// For each color, the movie of highest sum and its best title (title key
/// first).
fn greedy_movies(s: &State, hand: &[u8]) -> Vec<(u8, Action)> {
    let best_of = |k: Kind, color: Option<crate::Color>| -> Option<u8> {
        hand.iter()
            .copied()
            .filter(|&c| {
                let p = PRODUCTION[usize::from(c)];
                p.kind == k && color.is_none_or(|col| p.color == col)
            })
            .max_by_key(|&c| PRODUCTION[usize::from(c)].value)
    };
    let Some(director) = best_of(Kind::Director, None) else {
        return Vec::new();
    };
    let mut stars: Vec<u8> = hand
        .iter()
        .copied()
        .filter(|&c| PRODUCTION[usize::from(c)].kind == Kind::Star)
        .collect();
    stars.sort_by_key(|&c| std::cmp::Reverse(PRODUCTION[usize::from(c)].value));
    stars.truncate(2);
    let mut out: Vec<(u8, Action)> = Vec::new();
    for color in [crate::Color::Red, crate::Color::Blue, crate::Color::Green] {
        let colored: Vec<u8> = [Kind::Support, Kind::Effects, Kind::Music, Kind::Camera]
            .into_iter()
            .filter_map(|k| best_of(k, Some(color)))
            .collect();
        if colored.is_empty() {
            continue;
        }
        let mut cards = vec![director];
        cards.extend(&colored);
        cards.extend(&stars);
        if cards.len() < 3 {
            continue;
        }
        cards.sort_unstable();
        let sum = cards
            .iter()
            .map(|&c| u32::from(PRODUCTION[usize::from(c)].value))
            .sum();
        if let Some(&title) = crate::titles_for(sum, &s.titles_taken)
            .iter()
            .max_by_key(|&&t| TITLES[usize::from(t)].key())
        {
            let key = TITLES[usize::from(title)].key();
            out.push((key, Action::Make { cards, title }));
        }
    }
    out
}

/// Bids the search considers: a few steps above the current one.
fn bids(s: &State, seat: usize, bid: u32, opened: bool) -> Vec<Action> {
    let steps: &[u32] = if opened {
        &[1, 2, 3, 5]
    } else {
        &[0, 1, 2, 3, 5]
    };
    let mut out: Vec<Action> = if opened {
        vec![Action::Pass]
    } else {
        Vec::new()
    };
    for &k in steps {
        let x = if opened { bid + k } else { k };
        if x <= s.money[seat] && !out.contains(&Action::Bid(x)) {
            out.push(Action::Bid(x));
        }
    }
    if out.is_empty() {
        out.push(Action::Bid(0));
    }
    out
}

impl Heuristics for SilverScreen {
    /// Bid up to a rough worth of the lot; make the best movie once it is
    /// decent; pick the most useful party card.
    fn rollout_action<R: Rng + ?Sized>(s: &State, seat: Seat, rng: &mut R) -> Action {
        let i = seat.index();
        match &s.phase {
            Phase::Auction {
                lot, bid, opened, ..
            } => {
                let max = limit(s, i, lot) * (0.7 + 0.6 * rng.gen::<f64>());
                if !*opened {
                    return Action::Bid((max * 0.6).floor().max(0.0) as u32);
                }
                let next = bid + 1 + u32::from(rng.gen_bool(0.3));
                if f64::from(next) <= max && next <= s.money[i] {
                    Action::Bid(next)
                } else {
                    Action::Pass
                }
            }
            Phase::Movie { party, .. } => {
                let Some(best) = greedy_movie(s, &s.hands[i]) else {
                    return Action::Skip;
                };
                let Action::Make { title, .. } = &best else {
                    unreachable!()
                };
                let value = TITLES[usize::from(*title)].value;
                let late = party.is_some() || s.decks[usize::from(s.season)].len() < 3;
                let many = s.hands[i].len() >= 7;
                if value >= 7 || late || many || rng.gen_bool(0.25) {
                    best
                } else {
                    Action::Skip
                }
            }
            Phase::Party { .. } => {
                let cards = &s.parties[usize::from(s.season)];
                let best = cards
                    .iter()
                    .copied()
                    .max_by(|&a, &b| worth(a, &s.hands[i]).total_cmp(&worth(b, &s.hands[i])))
                    .expect("party cards");
                Action::Pick(best)
            }
            Phase::Over => unreachable!(),
        }
    }

    /// Once the season the search started in is over, the estimated scores.
    fn evaluate(root: &State, sim: &State) -> Option<Vec<f64>> {
        if sim.season == root.season || sim.over() {
            return None;
        }
        let n = usize::from(sim.players);
        let est: Vec<f64> = (0..n).map(|i| estimate(sim, i)).collect();
        Some(
            (0..n)
                .map(|i| {
                    let sum: f64 = (0..n)
                        .filter(|&j| j != i)
                        .map(|j| 0.5 + 0.5 * ((est[i] - est[j]) / SPREAD).tanh())
                        .sum();
                    sum / (n - 1) as f64
                })
                .collect(),
        )
    }

    fn search_actions(s: &State, seat: Seat) -> Vec<Action> {
        let i = seat.index();
        match &s.phase {
            Phase::Auction { bid, opened, .. } => bids(s, i, *bid, *opened),
            Phase::Movie { .. } => {
                let mut out = vec![Action::Skip];
                if s.hands[i].len() <= FULL_SEARCH {
                    out.extend(ranked_movies(s, seat).into_iter().take(MOVIES));
                } else {
                    out.extend(greedy_movies(s, &s.hands[i]).into_iter().map(|(_, a)| a));
                }
                out
            }
            _ => SilverScreen::legal_actions(s, seat),
        }
    }

    fn random_actions(s: &State, seat: Seat) -> Vec<Action> {
        Self::search_actions(s, seat)
    }
}
