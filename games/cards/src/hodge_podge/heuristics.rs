use ludo_core::{Game, Heuristics, Seat};
use rand::Rng;

use super::{team, Action, Card, HodgePodge, MatchPoint, Phase, State, PLAYERS};

fn pick<T: Clone, R: Rng + ?Sized>(items: &[T], rng: &mut R) -> T {
    items[rng.gen::<u32>() as usize % items.len()].clone()
}

/// How good it is for `me` to put `rank` into the current trick: lower is
/// safer; as the last card, a catch is best and a lone highest card worst.
fn play_score(s: &State, me: u8, rank: u8) -> f64 {
    let top = s.trick.iter().map(|p| p.rank).max();
    let last = s.trick.len() + 1 == usize::from(PLAYERS);
    match top {
        Some(top) if last => {
            if rank < top {
                10.0 - f64::from(rank) * 0.1
            } else if rank == top {
                let opponent = s
                    .trick
                    .iter()
                    .any(|p| p.rank == top && team(p.seat) != team(me));
                if opponent {
                    20.0
                } else {
                    8.0
                }
            } else {
                -10.0
            }
        }
        _ => -f64::from(rank),
    }
}

impl Heuristics for HodgePodge {
    fn rollout_action<R: Rng + ?Sized>(s: &State, seat: Seat, rng: &mut R) -> Action {
        let legal = Self::legal_actions(s, seat);
        let me = seat.0;
        match &s.phase {
            Phase::SetupBench if rng.gen_bool(0.6) => legal
                .iter()
                .max_by_key(|a| match a {
                    Action::Bench {
                        card: Card::Number { rank, .. },
                    } => *rank,
                    _ => 0,
                })
                .cloned()
                .unwrap_or_else(|| pick(&legal, rng)),
            Phase::Lead | Phase::Follow => {
                if legal.contains(&Action::Timeout) && rng.gen_bool(0.03) {
                    return Action::Timeout;
                }
                let plays = Self::search_actions(s, seat);
                if rng.gen_bool(0.15) {
                    return pick(&plays, rng);
                }
                plays
                    .iter()
                    .filter(|a| matches!(a, Action::Play { .. }))
                    .map(|a| {
                        let Action::Play { rank, .. } = a else {
                            unreachable!()
                        };
                        (play_score(s, me, *rank) + rng.gen::<f64>(), a)
                    })
                    .max_by(|x, y| x.0.total_cmp(&y.0))
                    .map(|(_, a)| a.clone())
                    .unwrap_or_else(|| pick(&legal, rng))
            }
            Phase::Catch { .. } => legal
                .iter()
                .find(|a| {
                    matches!(
                        a,
                        Action::Retrieve {
                            card: Card::AllStar,
                            ..
                        }
                    )
                })
                .or_else(|| legal.iter().find(|a| matches!(a, Action::Retrieve { .. })))
                .cloned()
                .unwrap_or(Action::NoRetrieve),
            Phase::TimeoutPlace { .. } if rng.gen_bool(0.8) => Action::Keep,
            Phase::TimeoutPick { .. } => legal
                .iter()
                .find(|a| {
                    matches!(
                        a,
                        Action::Take {
                            card: Card::AllStar
                        }
                    )
                })
                .cloned()
                .unwrap_or_else(|| pick(&legal, rng)),
            _ => pick(&legal, rng),
        }
    }

    /// An All-Star is searched as a 1, a 13, or a rank already in the trick.
    fn search_actions(s: &State, seat: Seat) -> Vec<Action> {
        let ranks: Vec<u8> = s.trick.iter().map(|p| p.rank).collect();
        Self::legal_actions(s, seat)
            .into_iter()
            .filter(|a| match a {
                Action::Play {
                    card: Card::AllStar,
                    rank,
                    ..
                } => *rank == 1 || *rank == 13 || ranks.contains(rank),
                _ => true,
            })
            .collect()
    }

    /// Once a round has been decided since the search started, the match
    /// point tells how close each team is.
    fn evaluate(root: &State, sim: &State) -> Option<Vec<f64>> {
        if sim.round == root.round || sim.over() {
            return None;
        }
        Some(
            (0..PLAYERS)
                .map(|seat| match sim.match_point {
                    MatchPoint::Team(t) if t == team(seat) => 0.7,
                    MatchPoint::Team(_) => 0.3,
                    _ => 0.5,
                })
                .collect(),
        )
    }
}
