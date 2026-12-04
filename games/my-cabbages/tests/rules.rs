use ludo_core::{Game, Heuristics, Outcome, Seat};
use my_cabbages::testing::{mischief, position};
use my_cabbages::{orders, Action, Config, Event, MyCabbages, State, Step};
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

fn act(s: &mut State, seat: u8, a: Action) {
    MyCabbages::apply(s, Seat(seat), &a).unwrap();
}

#[test]
fn each_player_arranges_four_rolled_dice_and_the_lowest_cart_starts() {
    let mut s = MyCabbages::new(&Config::default(), 3, 5);
    for seat in 0..3u8 {
        assert_eq!(s.step, Step::Arrange { seat });
        assert_eq!(s.rolled[usize::from(seat)].len(), 4);
        let legal = MyCabbages::legal_actions(&s, Seat(seat));
        assert_eq!(legal.len(), orders(&s.rolled[usize::from(seat)]).len());
        let mut wrong = s.rolled[usize::from(seat)].clone();
        wrong[0] = if wrong[0] == 6 { 5 } else { wrong[0] + 1 };
        assert!(MyCabbages::apply(&mut s.clone(), Seat(seat), &Action::Arrange(wrong)).is_err());
        let a = legal.last().unwrap().clone();
        act(&mut s, seat, a);
    }
    assert_eq!(s.step, Step::Grow);
    let sums: Vec<u32> = s
        .carts
        .iter()
        .map(|c| c.iter().map(|&d| u32::from(d)).sum())
        .collect();
    let low = *sums.iter().min().unwrap();
    assert_eq!(s.turn.index(), sums.iter().position(|&x| x == low).unwrap());
}

#[test]
fn orders_are_distinct() {
    assert_eq!(orders(&[1, 2, 3, 4]).len(), 24);
    assert_eq!(orders(&[5, 5, 1, 1]).len(), 6);
    assert_eq!(orders(&[6, 6, 6, 6]), vec![vec![6, 6, 6, 6]]);
}

#[test]
fn growing_adds_one_but_never_past_six() {
    let s = position(&[&[6, 3, 4, 5], &[6, 6, 6, 6]], 0, None);
    let legal = MyCabbages::legal_actions(&s, Seat(0));
    assert!(!legal.contains(&Action::Grow(0)));
    assert!(legal.contains(&Action::Grow(1)));
    assert!(legal.contains(&Action::Reroll(0)));
    assert!(legal.contains(&Action::Skip));
    let mut t = s.clone();
    act(&mut t, 0, Action::Grow(1));
    assert_eq!(&t.carts[0][..2], &[6, 4]);
    assert!(matches!(t.events[1], Event::Mischief { .. }));
}

#[test]
fn mischief_lowers_a_front_cabbage_up_to_the_high_die() {
    // [R] High 4, low 2: fronts 3 and 5; only the 3 can be hit, down to 1.
    let mut s = position(&[&[6, 6, 6, 6], &[3, 4, 4, 4], &[5, 1, 1, 1]], 0, None);
    mischief(&mut s, 4, 2);
    assert_eq!(
        MyCabbages::legal_actions(&s, Seat(0)),
        vec![Action::Target(1)]
    );
    act(&mut s, 0, Action::Target(1));
    assert_eq!(s.carts[1], vec![1, 4, 4, 4]);
    // Player 0's cart is worth 24: the gang passes by.
    assert!(s.events.contains(&Event::NoVisit { seat: 0 }));
    assert_eq!(s.turn, Seat(1));
    assert_eq!(s.protected, Some(1));
}

#[test]
fn a_cabbage_brought_to_zero_or_less_is_destroyed() {
    let mut s = position(&[&[6, 6, 6, 6], &[2, 4, 4, 4]], 0, None);
    mischief(&mut s, 5, 3);
    act(&mut s, 0, Action::Target(1));
    assert_eq!(s.carts[1], vec![4, 4, 4]);
}

#[test]
fn doubles_destroy_any_front_cabbage() {
    let mut s = position(&[&[6, 6, 6, 6], &[6, 5, 4, 4], &[6, 1, 1, 1]], 0, None);
    mischief(&mut s, 1, 1);
    assert_eq!(
        MyCabbages::legal_actions(&s, Seat(0)),
        vec![Action::Target(1), Action::Target(2)]
    );
    act(&mut s, 0, Action::Target(2));
    assert_eq!(s.carts[2], vec![1, 1, 1]);
}

#[test]
fn the_player_aimed_at_last_turn_is_spared() {
    let mut s = position(&[&[6, 6, 6, 6], &[1, 5, 5, 5], &[1, 5, 5, 5]], 0, Some(1));
    mischief(&mut s, 3, 1);
    assert_eq!(
        MyCabbages::legal_actions(&s, Seat(0)),
        vec![Action::Target(2)]
    );
    let mut t = s.clone();
    assert!(MyCabbages::apply(&mut t, Seat(0), &Action::Target(1)).is_err());
    assert_eq!(t, s);
}

#[test]
fn the_gang_wipes_a_cart_at_or_below_its_roll() {
    // A cart worth 2 always falls: two dice roll at least 2.
    let mut s = position(&[&[1, 1], &[6, 6, 6, 6], &[6, 6, 6, 6]], 0, None);
    act(&mut s, 0, Action::Skip);
    if let Step::Target { .. } = s.step {
        act(&mut s, 0, Action::Target(1));
    }
    // The round is over: carts are scored and a new round is rolled.
    assert_eq!(s.round, 1);
    assert_eq!(s.history.len(), 1);
    assert_eq!(s.history[0][0], 0);
    assert!(s
        .events
        .iter()
        .any(|e| matches!(e, Event::Visit { wiped: true, .. })));
    assert!(s
        .events
        .iter()
        .any(|e| matches!(e, Event::RoundOver { .. })));
    assert_eq!(s.step, Step::Arrange { seat: 0 });
}

#[test]
fn emptying_a_cart_ends_the_round_and_scores_every_cart() {
    let mut s = position(&[&[6, 6, 6, 6], &[3], &[5, 5, 5]], 0, None);
    mischief(&mut s, 5, 5);
    act(&mut s, 0, Action::Target(1));
    assert_eq!(s.history, vec![vec![24, 0, 15]]);
    assert_eq!(s.scores, vec![24, 0, 15]);
}

#[test]
fn a_whole_game_ends_after_the_set_rounds_and_the_best_total_wins() {
    let mut s = MyCabbages::new(&Config { rounds: 2 }, 4, 8);
    let mut rng = ChaCha8Rng::seed_from_u64(8);
    let mut steps = 0;
    while !s.over() {
        let seat = MyCabbages::pending(&s).0[0];
        let a = MyCabbages::rollout_action(&s, seat, &mut rng);
        assert!(MyCabbages::legal_actions(&s, seat).contains(&a));
        MyCabbages::apply(&mut s, seat, &a).unwrap();
        steps += 1;
        assert!(steps < 10_000);
    }
    assert_eq!(s.history.len(), 2);
    let Some(Outcome::Ranked(ranks)) = MyCabbages::outcome(&s) else {
        panic!()
    };
    let best = *s.scores.iter().max().unwrap();
    for i in 0..4 {
        assert_eq!(ranks[i] == 0, s.scores[i] == best);
    }
}
