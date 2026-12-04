use ludo_core::{Heuristics, Outcome, Seat};
use rand::seq::SliceRandom;
use rand::Rng;

use super::{penalties, removal, Action, Card, Parade, Phase, State, DISCARDS};
use crate::standings;

/// What playing `card` would cost at once: the values of the cards it takes,
/// each counting a little more than its face; cheap when I already lead the
/// colour.
fn play_cost(s: &State, seat: Seat, card: Card) -> f64 {
    let i = seat.index();
    removal(&s.parade, card)
        .into_iter()
        .map(|k| {
            let c = s.parade[k];
            let count = |j: usize| s.taken[j].iter().filter(|x| x.color == c.color).count();
            let others = (0..s.taken.len())
                .filter(|&j| j != i)
                .map(count)
                .max()
                .unwrap_or(0);
            if count(i) > others {
                1.0
            } else {
                f64::from(c.value) + 2.0
            }
        })
        .sum()
}

/// The cards to throw away: those that leave me the smallest penalty, the
/// others taken as they stand.
fn best_discards(s: &State, seat: Seat) -> Vec<Card> {
    let i = seat.index();
    let hand = &s.hands[i];
    let need = DISCARDS.saturating_sub(s.discards[i].len()).min(hand.len());
    let mut best: Option<(i32, Vec<Card>)> = None;
    let mut pick: Vec<usize> = Vec::new();
    choose(s, i, need, 0, &mut pick, &mut best);
    best.map(|(_, cards)| cards).unwrap_or_default()
}

fn choose(
    s: &State,
    i: usize,
    need: usize,
    from: usize,
    pick: &mut Vec<usize>,
    best: &mut Option<(i32, Vec<Card>)>,
) {
    let hand = &s.hands[i];
    if pick.len() == need {
        let mut taken = s.taken.clone();
        taken[i].extend(
            hand.iter()
                .enumerate()
                .filter(|(k, _)| !pick.contains(k))
                .map(|(_, &c)| c),
        );
        let cost = penalties(&taken)[i];
        if best.as_ref().is_none_or(|(b, _)| cost < *b) {
            *best = Some((cost, pick.iter().map(|&k| hand[k]).collect()));
        }
        return;
    }
    for k in from..hand.len() {
        pick.push(k);
        choose(s, i, need, k + 1, pick, best);
        pick.pop();
    }
}

impl Heuristics for Parade {
    /// Plays the card that takes the least, now and then another; throws away
    /// what costs most.
    fn rollout_action<R: Rng + ?Sized>(s: &State, seat: Seat, rng: &mut R) -> Action {
        let moves = s.moves(seat);
        if s.phase == Phase::Discard {
            let best = best_discards(s, seat);
            if let Some(a) = moves
                .iter()
                .find(|a| matches!(a, Action::Discard { card } if best.contains(card)))
            {
                return *a;
            }
        } else if rng.gen_bool(0.85) {
            let costs: Vec<f64> = moves
                .iter()
                .map(|a| match a {
                    Action::Play { card } => play_cost(s, seat, *card) + rng.gen::<f64>() * 0.5,
                    Action::Discard { .. } => 0.0,
                })
                .collect();
            let at = (0..moves.len())
                .min_by(|&a, &b| costs[a].total_cmp(&costs[b]))
                .expect("a pending seat has a move");
            return moves[at];
        }
        *moves.choose(rng).expect("a pending seat has a move")
    }

    /// Throwing away is nearly decided by the cards alone.
    fn search_actions(s: &State, seat: Seat) -> Vec<Action> {
        let moves = s.moves(seat);
        if s.phase == Phase::Discard {
            let best = best_discards(s, seat);
            if let Some(&first) = moves
                .iter()
                .find(|a| matches!(a, Action::Discard { card } if best.contains(card)))
            {
                return vec![first];
            }
        }
        moves
    }

    fn evaluate(_root: &State, sim: &State) -> Option<Vec<f64>> {
        (sim.phase == Phase::Over).then(|| Outcome::Ranked(standings(&sim.ranking())).rewards())
    }
}
