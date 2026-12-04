use ludo_core::ai::{Budget, Level};
use ludo_core::{Heuristics, Seat};
use rand::Rng;

use super::{Action, BargainHunter, Card, Phase, Played, State};

/// How far apart two scores must be for the leader to be nearly sure.
const SPREAD: f64 = 8.0;
/// Chance that a card unseen is of the item one hunts.
const HIT: f64 = 1.0 / 9.0;

fn pick<T: Clone, R: Rng + ?Sized>(items: &[T], rng: &mut R) -> T {
    items[rng.gen::<u32>() as usize % items.len()].clone()
}

/// What a Spring Cleaning of an item with `count` cards gains: the cards
/// leave the Junk Pile (-1 each), the ones beyond the minimum score.
fn clean_gain(count: usize, trashed: usize) -> usize {
    count + (count - trashed)
}

/// The best items to clean, most gainful first.
fn clean_ranking(s: &State, seat: Seat) -> Vec<(u8, usize)> {
    let mut options: Vec<(u8, usize)> = s
        .clean_options(seat)
        .into_iter()
        .map(|(number, count, trashed, _)| {
            // A new item to hunt is a bonus when it is large.
            let new_item = usize::from(s.item(seat) != Some(number) && count > trashed);
            (number, 2 * clean_gain(count, trashed) + new_item)
        })
        .collect();
    options.sort_by_key(|&(number, gain)| (std::cmp::Reverse(gain), number));
    options
}

/// The expected worth to `seat` of playing this way, in points.
fn play_value<R: Rng + ?Sized>(
    s: &State,
    seat: Seat,
    card: Card,
    trump: Option<bool>,
    higher: Option<bool>,
    rng: &mut R,
) -> f64 {
    let mut plays: Vec<Played> = s.trick.clone();
    plays.push(Played {
        seat,
        card,
        trump,
        higher,
    });
    let mut lead = s.lead;
    let mut trumps = s.trump;
    if let Some(color) = card.color() {
        lead = lead.or(Some(color));
        if trump == Some(true) {
            trumps = Some(color);
        }
    }
    let winner = State::judge(&plays, lead, trumps).map(|k| plays[k].seat);
    let n = s.n() as f64;
    let remaining = (s.n() - plays.len()) as f64;
    let mine = s.item(seat);
    let matches = |item: Option<u8>| {
        plays
            .iter()
            .filter(|p| p.card.number().is_some() && p.card.number() == item)
            .count() as f64
    };
    // What the card is worth when it goes to someone else's piles.
    let mut elsewhere = 0.0;
    if winner != Some(seat) {
        if let Some(w) = winner {
            if card.number().is_some() && card.number() == s.item(w) {
                elsewhere -= 0.8;
            } else {
                elsewhere += 0.3;
            }
        }
        if card.number().is_some() && card.number() == mine {
            // A card of my item wasted.
            elsewhere -= 0.7;
        }
        // Shed the high cards one cannot win with; an Offer one cannot use.
        elsewhere += match card {
            Card::Offer => 0.6,
            Card::Item { number, .. } => 0.06 * f64::from(number),
        };
    }
    let value = if winner == Some(seat) {
        let gain = 2.0 * (matches(mine) + remaining * HIT) - n;
        let hold = if remaining == 0.0 {
            1.0
        } else {
            match card {
                Card::Offer => 0.9,
                Card::Item { number, .. } => {
                    (f64::from(number) / 10.0).powf(remaining)
                        * if trump == Some(true) { 1.0 } else { 0.9 }
                }
            }
        };
        hold * gain + (1.0 - hold) * elsewhere
    } else {
        elsewhere
    };
    value + 0.05 * (rng.gen::<u32>() % 100) as f64 / 100.0
}

/// The move the policy prefers: the item one holds most of, the trick play
/// worth most, the most gainful Spring Cleaning. Only what `seat` sees.
fn best_action<R: Rng + ?Sized>(s: &State, seat: Seat, rng: &mut R) -> Action {
    let moves = s.moves(seat);
    match s.phase {
        Phase::Bargain => {
            // The item one holds most of.
            let hand = &s.hands[seat.index()];
            let held = |c: &Card| hand.iter().filter(|x| x.number() == c.number()).count();
            let most = moves
                .iter()
                .map(|a| match a {
                    Action::Bargain(c) => held(c),
                    _ => 0,
                })
                .max()
                .unwrap_or(0);
            let best: Vec<Action> = moves
                .into_iter()
                .filter(|a| matches!(a, Action::Bargain(c) if held(c) == most))
                .collect();
            pick(&best, rng)
        }
        Phase::Cleaning => match clean_ranking(s, seat).first() {
            Some(&(number, _)) => Action::Clean(number),
            None => Action::Skip,
        },
        _ => {
            moves
                .into_iter()
                .map(|a| {
                    let v = match &a {
                        Action::Play {
                            card,
                            trump,
                            higher,
                        } => play_value(s, seat, *card, *trump, *higher, rng),
                        _ => 0.0,
                    };
                    (v, a)
                })
                .max_by(|x, y| x.0.total_cmp(&y.0))
                .expect("a move")
                .1
        }
    }
}

impl Heuristics for BargainHunter {
    /// The policy decides every move: the game is too noisy for a search to
    /// add to it. The levels differ by how often a move is drawn at random.
    fn budget(_level: Level, _timed: bool) -> Option<Budget> {
        None
    }

    fn rollout_action<R: Rng + ?Sized>(s: &State, seat: Seat, rng: &mut R) -> Action {
        best_action(s, seat, rng)
    }

    fn policy_action<R: Rng + ?Sized>(
        s: &State,
        seat: Seat,
        level: Level,
        rng: &mut R,
    ) -> Option<Action> {
        let blunder = match level {
            Level::Easy => 0.45,
            Level::Medium => 0.15,
            Level::Hard => 0.0,
        };
        if blunder > 0.0 && rng.gen_bool(blunder) {
            return Some(pick(&s.moves(seat), rng));
        }
        Some(best_action(s, seat, rng))
    }

    /// Once the round the search started in is cleaned, the scores.
    fn evaluate(root: &State, sim: &State) -> Option<Vec<f64>> {
        if sim.round == root.round && sim.phase != Phase::Over {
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
                    let sum: f64 = (0..n)
                        .filter(|&j| j != i)
                        .map(|j| 0.5 + 0.5 * ((scores[i] - scores[j]) / SPREAD).tanh())
                        .sum();
                    sum / (n - 1) as f64
                })
                .collect(),
        )
    }

    /// Cleaning: the three most gainful items (passing never pays).
    fn search_actions(s: &State, seat: Seat) -> Vec<Action> {
        if s.phase == Phase::Cleaning && s.to_act() == Some(seat) {
            let best: Vec<Action> = clean_ranking(s, seat)
                .into_iter()
                .take(3)
                .map(|(number, _)| Action::Clean(number))
                .collect();
            if !best.is_empty() {
                return best;
            }
        }
        s.moves(seat)
    }

    fn random_actions(s: &State, seat: Seat) -> Vec<Action> {
        Self::search_actions(s, seat)
    }
}
