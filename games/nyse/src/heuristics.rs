use ludo_core::{Game, Heuristics, Seat};
use rand::seq::SliceRandom;
use rand::Rng;

use crate::{Action, Color, Kind, Nyse, Phase, State};

/// The first chip of `kind` in `seat`'s hand.
fn first_of(s: &State, seat: Seat, kind: Kind) -> Option<u8> {
    s.hands[seat.index()]
        .iter()
        .position(|c| c.kind == kind)
        .map(|i| i as u8)
}

/// The chip `seat` would rather part with among those of `color` (a plain
/// one if any), skipping place `skip`.
fn cheapest_of(s: &State, seat: Seat, color: Color, skip: Option<u8>) -> Option<u8> {
    let hand = &s.hands[seat.index()];
    let of_color = |i: &usize| hand[*i].color == color && Some(*i as u8) != skip;
    (0..hand.len())
        .filter(of_color)
        .find(|&i| hand[i].kind == Kind::Plain)
        .or_else(|| (0..hand.len()).find(of_color))
        .map(|i| i as u8)
}

/// My worth minus the best other worth.
fn lead(s: &State, seat: Seat) -> i64 {
    let mine = i64::from(s.worth(seat));
    let best = (0..s.players)
        .map(Seat)
        .filter(|&x| x != seat)
        .map(|x| i64::from(s.worth(x)))
        .max()
        .unwrap_or(0);
    mine - best
}

impl Heuristics for Nyse {
    /// Often the move that best improves the seat's lead right away,
    /// otherwise any sensible move.
    fn rollout_action<R: Rng + ?Sized>(s: &State, seat: Seat, rng: &mut R) -> Action {
        let moves = Self::search_actions(s, seat);
        if moves.len() > 1 && rng.gen_bool(0.7) {
            let scored: Vec<(i64, &Action)> = moves
                .iter()
                .map(|a| {
                    let mut next = s.clone();
                    Self::apply(&mut next, seat, a).expect("a searched move is legal");
                    (lead(&next, seat), a)
                })
                .collect();
            let best = scored.iter().map(|(v, _)| *v).max().expect("moves");
            let top: Vec<&Action> = scored
                .iter()
                .filter(|(v, _)| *v == best)
                .map(|(_, a)| *a)
                .collect();
            return **top.choose(rng).expect("a best move");
        }
        *moves.choose(rng).expect("a pending seat has a move")
    }

    /// One chip of each marking stands for the others; a swap gives the
    /// cheapest chip held, a victim hands over a plain chip if it can.
    fn search_actions(s: &State, seat: Seat) -> Vec<Action> {
        let all = s.moves(seat);
        if let Phase::Surrender { color, .. } = s.phase {
            let mut kinds = Vec::new();
            return all
                .into_iter()
                .filter(|a| {
                    let Action::Surrender { chip } = a else {
                        return false;
                    };
                    let c = s.hands[seat.index()][usize::from(*chip)];
                    c.color == color && !kinds.contains(&c.kind) && {
                        kinds.push(c.kind);
                        true
                    }
                })
                .collect();
        }
        let speculation = first_of(s, seat, Kind::Speculation);
        let aggressive = first_of(s, seat, Kind::Aggressive);
        let swap = first_of(s, seat, Kind::Swap);
        let give = swap.and_then(|chip| {
            let hand = &s.hands[seat.index()];
            Color::ALL
                .into_iter()
                .filter(|&c| {
                    hand.iter()
                        .enumerate()
                        .any(|(i, h)| h.color == c && i as u8 != chip)
                })
                .min_by_key(|&c| s.value(c))
                .and_then(|c| cheapest_of(s, seat, c, Some(chip)))
        });
        all.into_iter()
            .filter(|a| match *a {
                Action::Speculate { chip, .. } => Some(chip) == speculation,
                Action::Aggressive { chip } => Some(chip) == aggressive,
                Action::Swap { chip, give: g, .. } => Some(chip) == swap && Some(g) == give,
                _ => true,
            })
            .collect()
    }
}
