use ludo_core::{Game, Outcome, Seat};
use sisyphus::testing::pushing;
use sisyphus::{pairs_in, Action, Config, Sisyphus, SisyphusSolo, State, DICE};

fn play(s: &mut State, seat: u8, a: Action) {
    Sisyphus::apply(s, Seat(seat), &a).unwrap_or_else(|e| panic!("{a:?}: {e}"));
}

#[test]
fn a_set_offers_eleven_pairs_and_starts_at_five() {
    assert_eq!(pairs_in(&DICE).len(), 11);
    let s = Sisyphus::new(&Config::default(), 2, 1);
    assert_eq!(s.weights, vec![5, 5]);
    assert_eq!(Sisyphus::legal_actions(&s, Seat(0)).len(), 11);
}

#[test]
fn picking_a_pair_rolls_it() {
    let mut s = Sisyphus::new(&Config::default(), 2, 1);
    play(&mut s, 0, Action::Pick(4, 6));
    assert_eq!(s.pairs[0], Some((4, 6)));
    assert!(s.missed || s.turn == 1, "a roll was made");
    let mut t = Sisyphus::new(&Config::default(), 2, 1);
    assert!(Sisyphus::apply(&mut t, Seat(0), &Action::Pick(4, 4)).is_err());
}

#[test]
fn a_step_adds_one_and_passes_the_turn() {
    let mut s = pushing(2, 2, (4, 6), &DICE);
    play(&mut s, 0, Action::Roll);
    assert_eq!(s.weights[0], 3);
    assert_eq!(s.turn, 1);
    assert_eq!(s.pairs[0], Some((4, 6)), "stuck with the pair");
}

#[test]
fn working_harder_adds_three_and_keeps_the_pair() {
    let mut s = pushing(2, 15, (4, 6), &DICE);
    play(&mut s, 0, Action::Roll);
    assert!(s.missed);
    assert_eq!(
        Sisyphus::legal_actions(&s, Seat(0)),
        vec![Action::Harder, Action::Smarter]
    );
    play(&mut s, 0, Action::Harder);
    assert_eq!(s.weights[0], 18);
    assert_eq!(s.pairs[0], Some((4, 6)));
    assert_eq!(s.turn, 1);
}

#[test]
fn the_boulder_stops_at_twenty_and_then_one_must_work_smarter() {
    let mut s = pushing(2, 19, (4, 6), &DICE);
    play(&mut s, 0, Action::Roll);
    play(&mut s, 0, Action::Harder);
    assert_eq!(s.weights[0], 20);
    s.turn = 0;
    play(&mut s, 0, Action::Roll);
    assert_eq!(Sisyphus::legal_actions(&s, Seat(0)), vec![Action::Smarter]);
    let before = s.clone();
    assert!(Sisyphus::apply(&mut s, Seat(0), &Action::Harder).is_err());
    assert_eq!(s, before);
}

#[test]
fn working_smarter_drops_the_pair_and_keeps_the_weight() {
    let mut s = pushing(2, 15, (4, 6), &DICE);
    play(&mut s, 0, Action::Roll);
    play(&mut s, 0, Action::Smarter);
    assert_eq!(s.weights[0], 15);
    assert_eq!(s.dice[0], vec![8, 10, 10, 12]);
    assert_eq!(s.pairs[0], None);
    s.turn = 0;
    assert_eq!(Sisyphus::legal_actions(&s, Seat(0)).len(), 4);
}

#[test]
fn the_last_one_standing_wins() {
    let mut s = pushing(3, 20, (4, 6), &[4, 6]);
    s.exhausted = vec![2];
    play(&mut s, 0, Action::Roll);
    play(&mut s, 0, Action::Smarter);
    assert_eq!(s.exhausted, vec![2, 0]);
    assert!(s.over);
    assert_eq!(Sisyphus::outcome(&s), Some(Outcome::Ranked(vec![1, 0, 2])));
}

#[test]
fn exhausted_seats_are_skipped() {
    let mut s = pushing(3, 2, (4, 6), &DICE);
    s.exhausted = vec![1];
    play(&mut s, 0, Action::Roll);
    assert_eq!(s.turn, 2);
}

#[test]
fn solo_scores_the_heaviest_boulder_then_twenty_a_push() {
    let mut s = SisyphusSolo::new(&Config::default(), 1, 0);
    s.weights[0] = 14;
    s.pairs[0] = Some((4, 12));
    s.weights[0] = 2;
    SisyphusSolo::apply(&mut s, Seat(0), &Action::Roll).unwrap();
    assert_eq!(s.scores[0], 2);
    assert!(!s.over, "solo goes on alone");
    // Find a seed where (10, 12) pushes a 20 boulder twice in a row.
    let twice = (0..2000u64).find_map(|seed| {
        let mut t = SisyphusSolo::new(&Config::default(), 1, seed);
        t.weights[0] = 20;
        t.scores[0] = 14;
        t.pairs[0] = Some((10, 12));
        t.dice[0] = vec![10, 12];
        SisyphusSolo::apply(&mut t, Seat(0), &Action::Roll).ok()?;
        if t.missed {
            return None;
        }
        SisyphusSolo::apply(&mut t, Seat(0), &Action::Roll).ok()?;
        (!t.missed).then_some(t)
    });
    let t = twice.expect("a lucky seed");
    assert_eq!(t.scores[0], 40);
    assert_eq!(t.weights[0], 20);
}
