//! A duel between known decks is small enough to solve exactly, round by
//! round. The AI does it against every deck the opponent may hold, then looks
//! for the mix of cards that does best against all of them.

use std::collections::HashMap;

use ludo_core::ai::{Budget, Level};
use ludo_core::{Game, Heuristics, Seat};
use rand::seq::SliceRandom;
use rand::Rng;

use crate::duel::{finished, playable, resolve};
use crate::{unseen_by, Action, Card, Phase, State, Trois};

/// Regret-matching steps at the root, where the opponent's deck is unknown.
const STEPS: u32 = 2000;

type Matrix = Vec<Vec<f64>>;

/// How far each level reads, in rounds, and how often it plays at random.
fn depth(level: Level) -> (u8, f64) {
    match level {
        Level::Easy => (1, 0.35),
        Level::Medium => (2, 0.0),
        Level::Hard => (u8::MAX, 0.0),
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Position {
    lives: [i32; 2],
    previous: [Option<Card>; 2],
    rounds: u8,
}

/// Values are the first side's chances to win the duel.
struct Solver<'a> {
    decks: [&'a [Card]; 2],
    /// The round at which reading stops.
    horizon: u8,
    memo: HashMap<Position, f64>,
}

impl Solver<'_> {
    fn after(&mut self, p: Position, cards: [Card; 2]) -> f64 {
        let next = Position {
            lives: resolve(cards, p.previous, p.lives).lives,
            previous: cards.map(Some),
            rounds: p.rounds + 1,
        };
        let gap = f64::from(next.lives[0] - next.lives[1]);
        if finished(next.lives, next.rounds) {
            return (gap.signum() * f64::from(u8::from(gap != 0.0)) + 1.0) / 2.0;
        }
        if next.rounds >= self.horizon {
            return 0.5 + gap / 40.0;
        }
        if let Some(&v) = self.memo.get(&next) {
            return v;
        }
        let matrix = self.matrix(next);
        let v = solve(&matrix);
        self.memo.insert(next, v);
        v
    }

    fn matrix(&mut self, p: Position) -> Matrix {
        let [mine, theirs] = [0, 1].map(|i| playable(self.decks[i], p.previous[i]));
        mine.iter()
            .map(|&x| theirs.iter().map(|&y| self.after(p, [x, y])).collect())
            .collect()
    }
}

/// What mix `x` of the rows guarantees.
fn guarantee(m: &Matrix, x: &[f64]) -> f64 {
    (0..m[0].len())
        .map(|j| x.iter().zip(m).map(|(p, row)| p * row[j]).sum::<f64>())
        .fold(f64::INFINITY, f64::min)
}

/// Value of a zero-sum matrix of at most 3 × 3 for the row player.
fn solve(m: &Matrix) -> f64 {
    let (rows, cols) = (m.len(), m[0].len());
    let low = m
        .iter()
        .map(|r| r.iter().copied().fold(f64::INFINITY, f64::min))
        .fold(f64::NEG_INFINITY, f64::max);
    let high = (0..cols)
        .map(|j| m.iter().map(|r| r[j]).fold(f64::NEG_INFINITY, f64::max))
        .fold(f64::INFINITY, f64::min);
    if high - low < 1e-9 {
        return low;
    }
    // An optimal mix equalises some square sub-matrix: try them all.
    let mut best = low;
    for i in 0..rows {
        for k in i + 1..rows {
            for j in 0..cols {
                for l in j + 1..cols {
                    let den = m[i][j] - m[i][l] - m[k][j] + m[k][l];
                    let p = (m[k][l] - m[k][j]) / den;
                    if (0.0..=1.0).contains(&p) {
                        let mut x = vec![0.0; rows];
                        x[i] = p;
                        x[k] = 1.0 - p;
                        best = best.max(guarantee(m, &x));
                    }
                }
            }
        }
    }
    if rows == 3 && cols == 3 {
        let [a, b, c] = [0, 1, 2].map(|i| [m[i][0] - m[i][1], m[i][0] - m[i][2]]);
        let cross = |u: [f64; 2], v: [f64; 2]| u[0] * v[1] - u[1] * v[0];
        let w = [cross(b, c), cross(c, a), cross(a, b)];
        let total: f64 = w.iter().sum();
        let x = w.map(|v| v / total);
        if x.iter().all(|p| (0.0..=1.0).contains(p)) {
            best = best.max(guarantee(m, &x));
        }
    }
    best
}

/// The mix of rows that does best when the opponent, who knows which matrix
/// is played, answers each as well as possible.
fn mix(matrices: &[Matrix]) -> Vec<f64> {
    fn strategy(regret: &[f64]) -> Vec<f64> {
        let total: f64 = regret.iter().sum();
        let n = regret.len() as f64;
        regret
            .iter()
            .map(|r| if total > 0.0 { r / total } else { 1.0 / n })
            .collect()
    }
    let rows = matrices[0].len();
    let mut mine = vec![0.0; rows];
    let mut theirs: Vec<Vec<f64>> = matrices.iter().map(|m| vec![0.0; m[0].len()]).collect();
    let mut sum = vec![0.0; rows];
    for step in 1..=STEPS {
        let p = strategy(&mine);
        let mut gain = vec![0.0; rows];
        for (m, regret) in matrices.iter().zip(&mut theirs) {
            let q = strategy(regret);
            for (g, row) in gain.iter_mut().zip(m) {
                *g += row.iter().zip(&q).map(|(v, w)| v * w).sum::<f64>();
            }
            let cost: Vec<f64> = (0..q.len())
                .map(|j| p.iter().zip(m).map(|(w, row)| w * row[j]).sum())
                .collect();
            let value: f64 = cost.iter().zip(&q).map(|(c, w)| c * w).sum();
            for (r, c) in regret.iter_mut().zip(&cost) {
                *r = (*r + value - c).max(0.0);
            }
        }
        let value: f64 = gain.iter().zip(&p).map(|(g, w)| g * w).sum();
        for i in 0..rows {
            mine[i] = (mine[i] + gain[i] - value).max(0.0);
            sum[i] += p[i] * f64::from(step);
        }
    }
    strategy(&sum)
}

/// Every deck made of `known` and cards from `unseen`.
fn completions(known: &[Card], unseen: &[Card]) -> Vec<Vec<Card>> {
    let mut decks = vec![(known.to_vec(), 0)];
    for _ in known.len()..3 {
        decks = decks
            .into_iter()
            .flat_map(|(deck, from)| {
                (from..unseen.len()).map(move |i| {
                    let mut deck = deck.clone();
                    deck.push(unseen[i]);
                    (deck, i + 1)
                })
            })
            .collect();
    }
    decks.into_iter().map(|(deck, _)| deck).collect()
}

/// For each deck the opponent may hold, the value of each of my cards (rows)
/// against each of theirs. Uses only what seat `me` can see.
fn matrices(s: &State, me: usize, mine: &[Card], theirs: &[Card], depth: u8) -> Vec<Matrix> {
    let unseen: Vec<Card> = unseen_by(s, me)
        .into_iter()
        .filter(|c| !mine.contains(c) && !theirs.contains(c))
        .collect();
    let rounds = s.rounds.len() as u8;
    let previous = s.previous();
    let position = Position {
        lives: [s.lives[me], s.lives[1 - me]],
        previous: [previous[me], previous[1 - me]],
        rounds,
    };
    completions(theirs, &unseen)
        .iter()
        .map(|deck| {
            Solver {
                decks: [mine, deck],
                horizon: rounds.saturating_add(depth),
                memo: HashMap::new(),
            }
            .matrix(position)
        })
        .collect()
}

/// Per row, the average over the opponent's decks of `value(row)`.
fn averages(matrices: &[Matrix], value: impl Fn(&[f64]) -> f64) -> Vec<f64> {
    (0..matrices[0].len())
        .map(|i| matrices.iter().map(|m| value(&m[i])).sum::<f64>() / matrices.len() as f64)
        .collect()
}

fn worst(row: &[f64]) -> f64 {
    row.iter().copied().fold(f64::INFINITY, f64::min)
}

fn best_index(values: &[f64]) -> usize {
    (0..values.len())
        .max_by(|&a, &b| values[a].total_cmp(&values[b]))
        .unwrap_or(0)
}

/// The chooser's chances after taking `card`, playing first and face up.
fn draft_value(s: &State, me: usize, card: Card, depth: u8) -> f64 {
    let mut mine = s.decks[me].clone();
    mine.push(card);
    let left: Vec<Card> = s.offer.iter().copied().filter(|&c| c != card).collect();
    averages(&matrices(s, me, &mine, &left, depth), worst)
        .into_iter()
        .fold(0.0, f64::max)
}

impl Heuristics for Trois {
    fn rollout_action<R: Rng + ?Sized>(s: &State, seat: Seat, rng: &mut R) -> Action {
        *Self::legal_actions(s, seat)
            .choose(rng)
            .expect("a pending seat has a legal action")
    }

    fn budget(_level: Level, _timed: bool) -> Option<Budget> {
        None
    }

    fn policy_action<R: Rng + ?Sized>(
        s: &State,
        seat: Seat,
        level: Level,
        rng: &mut R,
    ) -> Option<Action> {
        let legal = Self::legal_actions(s, seat);
        let (depth, random) = depth(level);
        if legal.len() < 2 || rng.gen_bool(random) {
            return legal.choose(rng).copied();
        }
        let me = seat.index();
        if s.phase == Phase::Draft {
            let values: Vec<f64> = s
                .offer
                .iter()
                .map(|&card| draft_value(s, me, card, depth))
                .collect();
            return Some(legal[best_index(&values)]);
        }
        let all = matrices(s, me, &s.decks[me], &s.known[1 - me], depth);
        if s.phase == Phase::Round {
            let p = mix(&all);
            let mut draw = rng.gen::<f64>();
            let pick = p.iter().position(|w| {
                draw -= w;
                draw < 0.0
            });
            return Some(legal[pick.unwrap_or_else(|| best_index(&p))]);
        }
        let values = match s.chosen[1 - me] {
            // I play first: they will answer at best.
            None => averages(&all, worst),
            // Their card is on the table.
            Some(card) => {
                let answers: Vec<f64> = (0..legal.len())
                    .map(|i| {
                        completions(&s.known[1 - me], &unseen_by(s, me))
                            .iter()
                            .zip(&all)
                            .map(|(deck, m)| {
                                let j = deck.iter().position(|&c| c == card);
                                m[i][j.expect("an opened card is known")]
                            })
                            .sum()
                    })
                    .collect();
                answers
            }
        };
        Some(legal[best_index(&values)])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solves_known_matrices() {
        assert!((solve(&vec![vec![1.0, 0.0], vec![0.0, 1.0]]) - 0.5).abs() < 1e-9);
        assert!((solve(&vec![vec![0.7, 0.4], vec![0.3, 0.1]]) - 0.4).abs() < 1e-9);
        let rps = vec![
            vec![0.5, 0.0, 1.0],
            vec![1.0, 0.5, 0.0],
            vec![0.0, 1.0, 0.5],
        ];
        assert!((solve(&rps) - 0.5).abs() < 1e-9);
        assert!(mix(&[rps]).iter().all(|p| (p - 1.0 / 3.0).abs() < 0.02));
    }

    #[test]
    fn completes_a_deck_in_every_way() {
        assert_eq!(
            completions(&[Card::Brute], &crate::CARDS[1..9]).len(),
            8 * 7 / 2
        );
        assert_eq!(completions(&crate::CARDS[..3], &crate::CARDS[3..]).len(), 1);
    }
}
