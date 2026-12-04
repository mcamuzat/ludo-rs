use ducks_in_a_bucket::testing::rolled;
use ducks_in_a_bucket::{
    best_hand, promotions, round_points, Action, Category, Config, DucksInABucket, Inning, State,
    Step,
};
use ludo_core::{Game, Heuristics, Outcome, Seat};
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

fn act(s: &mut State, a: Action) {
    let seat = s.turn();
    DucksInABucket::apply(s, seat, &a).unwrap();
}

#[test]
fn an_inning_starts_with_five_white_dice_and_the_boss() {
    let s = DucksInABucket::new(&Config::default(), 3, 4);
    assert_eq!(s.pool.len(), 5);
    assert!((1..=6).contains(&s.boss));
    assert!(s.bucket.is_empty());
    assert_eq!(s.turn(), Seat(0));
}

#[test]
fn the_boss_allows_matching_dice_or_one_set_adding_up() {
    // [R] Boss 5 over 2, 3, 5, 5: 2 + 3, or one or both 5s, never all four.
    assert_eq!(
        promotions(&[2, 3, 5, 5, 6], 5),
        vec![vec![2, 3], vec![5], vec![5, 5]]
    );
    // [R] Boss 2 over 1, 1, 2: 1 + 1, or the 2, not both.
    assert_eq!(promotions(&[1, 1, 2, 4, 6], 2), vec![vec![1, 1], vec![2]]);
    // [R] Boss 6: any one set adding up to 6, such as 1 + 1 + 2 + 2.
    assert!(promotions(&[1, 1, 2, 2, 5], 6).contains(&vec![1, 1, 2, 2]));
    // [R] Nothing equal to or adding up to the Boss.
    assert!(promotions(&[3, 4, 4, 5, 6], 1).is_empty());
}

#[test]
fn promoting_then_stopping_ends_the_inning() {
    let mut s = rolled(2, &[2, 3, 5, 5, 6], 5, &[]);
    act(&mut s, Action::Promote(vec![5, 5]));
    assert_eq!(s.bucket, vec![5, 5]);
    assert_eq!(s.pool, vec![2, 3, 6]);
    assert_eq!(s.step, Step::Promoted);
    assert_eq!(
        DucksInABucket::legal_actions(&s, Seat(0)),
        vec![Action::Stop, Action::Reroll]
    );
    act(&mut s, Action::Stop);
    assert_eq!(s.turn(), Seat(1));
    assert_eq!(
        s.innings[0],
        Some(Inning {
            bucket: vec![5, 5],
            lost: false
        })
    );
}

#[test]
fn a_reroll_after_a_promotion_keeps_every_free_die() {
    let mut s = rolled(2, &[2, 3, 5, 5, 6], 5, &[]);
    act(&mut s, Action::Promote(vec![2, 3]));
    act(&mut s, Action::Reroll);
    assert_eq!(s.pool.len(), 3);
    assert_eq!(s.bucket, vec![2, 3]);
    assert_eq!(s.step, Step::Rolled);
}

#[test]
fn declining_throws_away_a_die_and_rerolls() {
    let mut s = rolled(2, &[3, 4, 4, 5, 6], 1, &[6]);
    let legal = DucksInABucket::legal_actions(&s, Seat(0));
    assert!(legal.iter().all(|a| matches!(a, Action::Decline(_))));
    assert_eq!(legal.len(), 4);
    act(&mut s, Action::Decline(4));
    assert_eq!(s.pool.len(), 4);
    assert_eq!(s.bucket, vec![6]);
    assert_eq!(s.turn(), Seat(0));
    // Stopping is only allowed right after a promotion.
    let t = s.clone();
    assert!(DucksInABucket::apply(&mut s, Seat(0), &Action::Stop).is_err());
    assert_eq!(s, t);
}

#[test]
fn running_out_of_white_dice_loses_the_bucket() {
    let mut s = rolled(2, &[4], 1, &[6, 6, 6, 6]);
    act(&mut s, Action::Decline(4));
    assert_eq!(
        s.innings[0],
        Some(Inning {
            bucket: vec![],
            lost: true
        })
    );
    assert_eq!(s.turn(), Seat(1));
}

#[test]
fn promoting_the_last_white_die_ends_the_inning() {
    let mut s = rolled(2, &[3], 3, &[3, 3, 3, 3]);
    act(&mut s, Action::Promote(vec![3]));
    assert_eq!(s.turn(), Seat(1));
    assert_eq!(s.innings[0].as_ref().unwrap().bucket, vec![3, 3, 3, 3, 3]);
}

#[test]
fn hands_rank_like_poker_but_a_straight_beats_a_full_house() {
    let c = |dice: &[u8]| best_hand(dice).category;
    assert_eq!(c(&[6, 6, 6, 6, 6]), Category::FiveOfAKind);
    assert_eq!(c(&[5, 5, 5, 5, 1]), Category::FourOfAKind);
    assert_eq!(c(&[1, 3, 4, 5, 6]), Category::NoPair);
    assert!(best_hand(&[3, 4, 5, 6, 1]) < best_hand(&[1, 1, 1, 3, 3]));
    assert!(best_hand(&[3, 3, 3, 1, 1]) < best_hand(&[3, 4, 5, 6, 2]));
    assert_eq!(c(&[3, 4, 5, 6, 2]), Category::Straight);
    assert_eq!(c(&[4, 4, 3, 3]), Category::TwoPair);
    assert_eq!(c(&[3, 3, 1]), Category::OnePair);
}

#[test]
fn twos_are_wild_in_the_bucket() {
    let h = best_hand(&[2, 6, 6]);
    assert_eq!(h.category, Category::ThreeOfAKind);
    assert_eq!(h.dice, vec![6, 6, 6]);
    assert_eq!(best_hand(&[2, 2, 2, 2, 2]).category, Category::FiveOfAKind);
    assert_eq!(best_hand(&[2, 2, 2, 2, 2]).dice, vec![6; 5]);
    assert_eq!(best_hand(&[2, 3, 4, 6, 6]).category, Category::ThreeOfAKind);
    assert_eq!(best_hand(&[2, 3, 4, 5, 1]).category, Category::Straight);
    // The wild 2 can stay a 2: 1-2-3-4-5.
    assert_eq!(best_hand(&[2, 3, 4, 5, 1]).dice, vec![5, 4, 3, 2, 1]);
}

#[test]
fn higher_dice_and_kickers_break_ties_and_a_kicker_beats_nothing() {
    assert!(best_hand(&[4, 4]) > best_hand(&[3, 3, 6]));
    assert!(best_hand(&[3, 3, 1]) > best_hand(&[3, 3]));
    assert!(best_hand(&[6, 5, 4, 4]) > best_hand(&[4, 4, 3]));
}

#[test]
fn the_example_round_of_the_rules() {
    // [R] May 3-3-1, Kent 4-4-3, Will lost, Barry 6-5-4-4, Dwana 5-6-6.
    let hand = |bucket: &[u8]| {
        Some(Inning {
            bucket: bucket.to_vec(),
            lost: false,
        })
    };
    let innings = vec![
        hand(&[3, 3, 1]),
        hand(&[4, 4, 3]),
        Some(Inning {
            bucket: vec![],
            lost: true,
        }),
        hand(&[6, 5, 4, 4]),
        hand(&[5, 6, 6]),
    ];
    assert_eq!(round_points(&innings, 0, 5), vec![2, 3, 0, 4, 5]);
}

#[test]
fn identical_hands_favour_who_played_first_in_the_round() {
    let hand = |bucket: &[u8]| {
        Some(Inning {
            bucket: bucket.to_vec(),
            lost: false,
        })
    };
    let innings = vec![hand(&[5, 5]), hand(&[5, 5]), hand(&[5, 5])];
    assert_eq!(round_points(&innings, 0, 3), vec![3, 2, 1]);
    assert_eq!(round_points(&innings, 1, 3), vec![1, 3, 2]);
}

#[test]
fn the_button_goes_round_once_per_lap_and_the_best_total_wins() {
    let mut s = DucksInABucket::new(&Config { laps: 2 }, 3, 11);
    let mut rng = ChaCha8Rng::seed_from_u64(11);
    while !s.over() {
        let seat = s.turn();
        let a = DucksInABucket::rollout_action(&s, seat, &mut rng);
        assert!(DucksInABucket::legal_actions(&s, seat).contains(&a));
        DucksInABucket::apply(&mut s, seat, &a).unwrap();
    }
    assert_eq!(s.history.len(), 6);
    assert_eq!(
        s.history.iter().map(|r| r.first).collect::<Vec<_>>(),
        vec![0, 1, 2, 0, 1, 2]
    );
    let totals: Vec<u32> = (0..3)
        .map(|i| s.history.iter().map(|r| r.points[i]).sum())
        .collect();
    assert_eq!(totals, s.scores);
    let Some(Outcome::Ranked(ranks)) = DucksInABucket::outcome(&s) else {
        panic!()
    };
    let best = *s.scores.iter().max().unwrap();
    for i in 0..3 {
        assert_eq!(ranks[i] == 0, s.scores[i] == best);
    }
}
