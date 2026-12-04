use ludo_core::{Heuristics, Seat};
use rand::Rng;

use crate::{Action, Frousse, State};

impl Heuristics for Frousse {
    /// Draw while the journey is calm; the more monsters out and the more
    /// treasure in hand, the likelier to go home.
    fn rollout_action<R: Rng + ?Sized>(s: &State, seat: Seat, rng: &mut R) -> Action {
        let hand: u32 = s.hands[seat.index()]
            .iter()
            .map(|c| u32::from(c.points))
            .sum();
        let leave = match (s.monsters.len(), hand) {
            (_, 0) => 0.02,
            (0, h) if h >= 15 => 0.2,
            (0, _) => 0.03,
            (1, h) if h >= 12 => 0.5,
            (1, h) if h >= 6 => 0.2,
            (1, _) => 0.08,
            _ => 0.75,
        };
        let piles: Vec<u8> = (0..2u8)
            .filter(|&p| !s.piles[usize::from(p)].is_empty())
            .collect();
        if piles.is_empty() || rng.gen_bool(leave) {
            return Action::Leave;
        }
        let pile = piles[rng.gen::<u32>() as usize % piles.len()];
        if s.may_draw_both() && s.monsters.len() < 2 && rng.gen_bool(0.5) {
            Action::DrawBoth(pile)
        } else {
            Action::Draw(pile)
        }
    }
}
