use cards::plotters::testing::{c, trick};
use cards::plotters::{
    deck, pick_size, round_score, Action, Card, Color, Phase, Plotters, State, HAND,
};
use ludo_core::{Game, Outcome, Seat, Viewer};

use Color::{Blue as B, Green as G, Red as R, Yellow as Y};

fn play(s: &mut State, seat: u8, a: Action) {
    Plotters::apply(s, Seat(seat), &a).unwrap_or_else(|e| panic!("{a:?}: {e}"));
}

fn card(s: &mut State, seat: u8, color: Color, value: u8) {
    play(s, seat, Action::Play(c(color, value)));
}

fn pick(s: &mut State, seat: u8, cards: &[Card]) {
    play(
        s,
        seat,
        Action::Pick {
            cards: cards.to_vec(),
        },
    );
}

#[test]
fn the_pack_and_the_deal_follow_the_player_count() {
    for (players, size) in [(4, 56), (5, 70), (6, 84)] {
        assert_eq!(deck(players).len(), size, "{players} players");
        let s = Plotters::new(&Default::default(), players, 3);
        assert!(s.hands.iter().all(|h| h.len() == HAND));
    }
    // Five players: 1–17 in blue and green, 1–18 in red and yellow.
    let five = deck(5);
    let top = |color: Color| five.iter().filter(|x| x.color == color).count();
    assert_eq!((top(B), top(G), top(R), top(Y)), (17, 17, 18, 18));
    assert_eq!((4..=6).map(pick_size).collect::<Vec<_>>(), vec![2, 3, 3]);
}

#[test]
fn a_game_starts_with_seat_zero_and_lasts_as_many_rounds_as_players() {
    let s = Plotters::new(&Default::default(), 5, 9);
    assert_eq!(s.dealer, Seat(4));
    assert_eq!(s.leader, Seat(0));
    assert_eq!(Plotters::pending(&s).0, vec![Seat(0)]);
    assert!(Plotters::check_config(&Default::default(), 3).is_err());
    assert!(Plotters::check_config(&Default::default(), 7).is_err());
}

#[test]
fn the_examples_of_the_rules_score_as_printed() {
    // A: 5 green, 6 red, 3 yellow.
    assert_eq!(round_score([0, 5, 6, 3], 0), 10);
    // B: 5 red, 4 blue, 3 yellow: 20 / 3 = 6.
    assert_eq!(round_score([4, 0, 5, 3], 0), 6);
    // C: 7 blue, 8 green and 4 discarded.
    assert_eq!(round_score([7, 8, 0, 0], 4), 14);
    // D: 7 yellow, 1 red, 1 blue.
    assert_eq!(round_score([1, 0, 1, 7], 0), 7);
    // E: 3 green, 5 blue, nothing to divide by.
    assert_eq!(round_score([5, 3, 0, 0], 0), 15);
    // One colour only: nothing.
    assert_eq!(round_score([9, 0, 0, 0], 0), 0);
    assert_eq!(round_score([9, 0, 0, 0], 3), 0);
}

#[test]
fn the_example_trick_of_the_rules() {
    // Five players: A red 10 (led), B yellow 6, C red 14, D blue 2, E yellow 16
    // (E has no card in red, blue or yellow but a green one).
    let mut s = trick(
        5,
        vec![
            vec![c(R, 10)],
            vec![c(Y, 6)],
            vec![c(R, 14)],
            vec![c(B, 2)],
            vec![c(G, 5), c(Y, 16)],
        ],
    );
    card(&mut s, 0, R, 10);
    card(&mut s, 1, Y, 6);
    card(&mut s, 2, R, 14);
    card(&mut s, 3, B, 2);
    // Three colours are on the table: E cannot play green.
    assert_eq!(s.playable(Seat(4)), vec![c(Y, 16)]);
    assert!(Plotters::apply(&mut s, Seat(4), &Action::Play(c(G, 5))).is_err());
    card(&mut s, 4, Y, 16);
    assert_eq!(s.phase, Phase::Pick);
    assert_eq!(Plotters::pending(&s).0, vec![Seat(2)]);
    // C takes 3 cards, not 2 or 4.
    assert!(Plotters::apply(
        &mut s,
        Seat(2),
        &Action::Pick {
            cards: vec![c(R, 14)]
        }
    )
    .is_err());
    let rest_is_not_picked = [c(R, 14), c(R, 10), c(Y, 16)];
    pick(&mut s, 2, &rest_is_not_picked);
    // D (blue 2, the lowest other colour) gets the two others and leads.
    assert_eq!(s.piles[2][R.index()].len(), 2);
    assert_eq!(s.piles[2][Y.index()].len(), 1);
    assert_eq!(s.piles[3][Y.index()], vec![c(Y, 6)]);
    assert_eq!(s.piles[3][B.index()], vec![c(B, 2)]);
    assert_eq!(s.phase, Phase::Trick);
    assert_eq!(s.leader, Seat(3));
    assert_eq!(s.tricks, 1);
}

#[test]
fn the_first_of_two_equal_lowest_cards_takes_the_rest() {
    let mut s = trick(
        4,
        vec![vec![c(R, 9)], vec![c(B, 3)], vec![c(G, 3)], vec![c(R, 2)]],
    );
    card(&mut s, 0, R, 9);
    card(&mut s, 1, B, 3);
    card(&mut s, 2, G, 3);
    card(&mut s, 3, R, 2);
    let take = s.take.unwrap();
    assert_eq!((take.first, take.second), (Seat(0), Some(Seat(1))));
}

#[test]
fn a_trick_of_one_colour_drops_the_second_half() {
    let mut s = trick(
        4,
        vec![vec![c(R, 9)], vec![c(R, 3)], vec![c(R, 12)], vec![c(R, 2)]],
    );
    for (seat, v) in [(0, 9), (1, 3), (2, 12), (3, 2)] {
        card(&mut s, seat, R, v);
    }
    assert_eq!(s.take.unwrap().second, None);
    pick(&mut s, 2, &[c(R, 12), c(R, 9)]);
    assert_eq!(s.piles[2][R.index()].len(), 2);
    assert!(s.piles.iter().skip(3).all(|p| p[R.index()].is_empty()));
    let last = s.last_trick.as_ref().unwrap();
    assert_eq!(last.discarded.len(), 2);
    // The highest trump leads the next trick.
    assert_eq!(s.leader, Seat(2));
}

#[test]
fn a_player_who_cannot_play_ends_the_round() {
    let mut s = trick(
        4,
        vec![
            vec![c(R, 1)],
            vec![c(B, 1)],
            vec![c(G, 1)],
            vec![c(Y, 5), c(Y, 6)],
        ],
    );
    s.piles[1][B.index()] = vec![c(B, 7), c(B, 8)];
    s.piles[1][G.index()] = vec![c(G, 7), c(G, 8), c(G, 9)];
    card(&mut s, 0, R, 1);
    card(&mut s, 1, B, 1);
    assert_eq!(s.round, 0);
    card(&mut s, 2, G, 1);
    // Seat 3 holds yellow only: the trick and the round stop.
    assert_eq!(s.round, 1);
    assert_eq!(s.history.len(), 1);
    assert_eq!(s.history[0].blocked, Some(Seat(3)));
    // Seat 1: 3 green × 2 blue = 6.
    assert_eq!(s.history[0].scores[1], 6);
    assert_eq!(s.totals[1], 6);
    // A new deal: fresh piles, the dealer moved on.
    assert!(s.hands.iter().all(|h| h.len() == HAND));
    assert!(s.piles[1].iter().all(Vec::is_empty));
    assert_eq!(s.dealer, Seat(0));
    assert_eq!(s.leader, Seat(1));
    assert_eq!(s.phase, Phase::Trick);
}

#[test]
fn four_colours_force_the_choice_of_two() {
    let mut s = trick(
        4,
        vec![vec![c(R, 14)], vec![c(Y, 3)], vec![c(R, 2)], vec![c(B, 1)]],
    );
    s.piles[0][B.index()] = vec![c(B, 5), c(B, 6)];
    s.piles[0][G.index()] = vec![c(G, 5), c(G, 6), c(G, 7)];
    s.piles[0][R.index()] = vec![c(R, 5), c(R, 6), c(R, 7), c(R, 8)];
    card(&mut s, 0, R, 14);
    card(&mut s, 1, Y, 3);
    card(&mut s, 2, R, 2);
    card(&mut s, 3, B, 1);
    // Seat 0 picks the yellow 3 and the red 2: four colours.
    pick(&mut s, 0, &[c(Y, 3), c(R, 2)]);
    assert_eq!(s.phase, Phase::Keep);
    assert_eq!(Plotters::pending(&s).0, vec![Seat(0)]);
    assert_eq!(Plotters::legal_actions(&s, Seat(0)).len(), 6);
    assert!(Plotters::apply(&mut s, Seat(0), &Action::Keep { colors: [R, R] }).is_err());
    assert_eq!(s.phase, Phase::Keep);
    play(&mut s, 0, Action::Keep { colors: [G, R] });
    assert_eq!(s.kept[0], Some([G, R]));
    // Blue (2) and yellow (1) go to the personal discard.
    assert_eq!(s.discards[0].len(), 3);
    assert!(s.piles[0][B.index()].is_empty() && s.piles[0][Y.index()].is_empty());
    assert_eq!(s.score_now(Seat(0)), 3 * 5 / 3);
    assert_eq!(s.phase, Phase::Trick);
    assert_eq!(s.leader, Seat(3));
}

#[test]
fn cards_of_a_dropped_colour_go_to_the_personal_discard() {
    let mut s = trick(
        4,
        vec![vec![c(R, 14)], vec![c(Y, 3)], vec![c(R, 2)], vec![c(B, 1)]],
    );
    s.kept[0] = Some([G, R]);
    s.piles[0][G.index()] = vec![c(G, 1)];
    for (seat, color, v) in [(0, R, 14), (1, Y, 3), (2, R, 2), (3, B, 1)] {
        card(&mut s, seat, color, v);
    }
    pick(&mut s, 0, &[c(Y, 3), c(R, 14)]);
    assert_eq!(s.discards[0], vec![c(Y, 3)]);
    assert_eq!(s.piles[0][R.index()], vec![c(R, 14)]);
    assert_eq!(s.phase, Phase::Trick);
}

#[test]
fn the_view_hides_the_other_hands_and_marks_what_can_be_played() {
    let mut s = trick(
        4,
        vec![
            vec![c(R, 1)],
            vec![c(B, 1)],
            vec![c(G, 1), c(Y, 2)],
            vec![c(Y, 5), c(R, 4)],
        ],
    );
    card(&mut s, 0, R, 1);
    card(&mut s, 1, B, 1);
    let v = Plotters::view(&s, Viewer::Seat(Seat(2)));
    assert_eq!(v.hand.len(), 2);
    assert_eq!(v.turn, Some(2));
    assert_eq!(v.trump, Some(R));
    assert_eq!(v.playable.len(), 2);
    assert_eq!(v.provisional.unwrap().first, Seat(0));
    assert_eq!(v.provisional.unwrap().second, Some(Seat(1)));
    let other = Plotters::view(&s, Viewer::Seat(Seat(0)));
    assert!(other.playable.is_empty());
    assert_eq!(other.hand.len(), 0);
    card(&mut s, 2, G, 1);
    let v = Plotters::view(&s, Viewer::Seat(Seat(3)));
    assert!(v.colors_full);
}

#[test]
fn a_whole_game_ends_with_ranked_totals() {
    for players in 4..=6u8 {
        let mut s = Plotters::new(&Default::default(), players, 11);
        let mut guard = 0;
        while Plotters::outcome(&s).is_none() {
            let seat = Plotters::pending(&s).0[0];
            let moves = Plotters::legal_actions(&s, seat);
            assert!(!moves.is_empty());
            let a = moves[guard % moves.len()].clone();
            play(&mut s, seat.0, a);
            guard += 1;
            assert!(guard < 5000);
        }
        assert_eq!(s.round, u32::from(players));
        assert_eq!(s.history.len(), usize::from(players));
        let Some(Outcome::Ranked(ranks)) = Plotters::outcome(&s) else {
            panic!("ranked");
        };
        let best = *s.totals.iter().max().unwrap();
        for (i, r) in ranks.iter().enumerate() {
            assert_eq!(*r == 0, s.totals[i] == best);
        }
    }
}

#[test]
fn the_deal_of_a_seed_is_pinned() {
    let s = Plotters::new(&Default::default(), 4, 42);
    assert_eq!(
        s.hands[0][..3],
        [c(B, 1), c(B, 3), c(B, 12)],
        "the shuffle must not change between platforms"
    );
}
