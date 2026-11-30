use ludo_core::{Heuristics, Outcome, Seat};
use rand::seq::SliceRandom;
use rand::Rng;

use super::{match_chance, Action, Crisps, Phase, State};
use crate::standings;

impl Heuristics for Crisps {
    /// Leading: often the combination that sheds the most cards. Answering:
    /// usually the cheapest combination that beats, sometimes a pass.
    fn rollout_action<R: Rng + ?Sized>(s: &State, seat: Seat, rng: &mut R) -> Action {
        let moves = s.moves(seat);
        let plays: Vec<Action> = moves
            .iter()
            .copied()
            .filter(|a| matches!(a, Action::Play { .. }))
            .collect();
        if s.phase != Phase::Play || plays.is_empty() {
            return *moves.choose(rng).expect("a pending seat has a move");
        }
        let size = |a: &Action| match a {
            Action::Play { combo } => combo.size(),
            _ => 0,
        };
        if s.table.is_empty() {
            if rng.gen_bool(0.5) {
                return *plays.iter().max_by_key(|a| size(a)).expect("a play");
            }
            return *plays.choose(rng).expect("a play");
        }
        if rng.gen_bool(0.15) {
            return Action::Pass;
        }
        if rng.gen_bool(0.7) {
            // Ascending: the cheapest standard play first, specials last.
            return plays[0];
        }
        *plays.choose(rng).expect("a play")
    }

    /// A simulation stops at the end of the deal it started in: the next
    /// deal is chance. The scores then give each side's chance of the match.
    fn evaluate(root: &State, sim: &State) -> Option<Vec<f64>> {
        if sim.phase == Phase::Over {
            return Some(Outcome::Ranked(standings(&sim.scores)).rewards());
        }
        (sim.deal > root.deal).then(|| {
            let p = match_chance(sim.scores[0], sim.scores[1]);
            vec![p, 1.0 - p]
        })
    }
}
