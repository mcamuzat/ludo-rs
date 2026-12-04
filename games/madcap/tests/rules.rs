use ludo_core::{Game, Heuristics, Seat};
use madcap::testing::position;
use madcap::{destination, Action, Config, Madcap, State};
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

const RED: u8 = 0;
const BLACK: u8 = 1;
const BLUE: u8 = 2;

fn play(s: &mut State, colour: u8, pips: u8, to: u8) {
    let seat = s.turn;
    Madcap::apply(s, seat, &Action::Play { colour, pips, to }).unwrap();
}

#[test]
fn the_dice_are_rolled_once_four_of_each_colour() {
    let s = Madcap::new(&Config::default(), 2, 5);
    for colour in 0..3 {
        assert_eq!(s.dice.iter().filter(|d| d.colour == colour).count(), 4);
    }
    assert!(s.dice.iter().all(|d| (1..=6).contains(&d.pips) && !d.used));
    assert_eq!(s, Madcap::new(&Config::default(), 2, 5));
}

#[test]
fn a_barrel_outside_goes_to_the_level_of_its_die() {
    let s = position(&[(RED, 4), (BLACK, 2)], [None; 3], None, 0);
    let legal = Madcap::legal_actions(&s, Seat(0));
    assert!(legal.contains(&Action::Play {
        colour: RED,
        pips: 4,
        to: 4
    }));
    assert_eq!(
        legal
            .iter()
            .filter(|a| matches!(a, Action::Play { colour: RED, .. }))
            .count(),
        1
    );
}

#[test]
fn barrels_bounce_off_both_ends() {
    // [R] Level 6 down by 5: 7, 6, 5, 4, 3. Up by 5: level 1.
    assert_eq!(destination(Some(6), 5, false), 3);
    assert_eq!(destination(Some(6), 5, true), 1);
    // [R] Level 5 down by 4 bounces back to 5.
    assert_eq!(destination(Some(5), 4, false), 5);
    assert_eq!(destination(Some(5), 4, true), 1);
    assert_eq!(destination(Some(1), 3, true), 4);
    assert_eq!(destination(Some(2), 6, true), 6);
}

#[test]
fn a_barrel_must_change_level() {
    // [R] Black on 5 with a black 4: only up, to level 1.
    let s = position(&[(BLACK, 4)], [None, Some(5), None], None, 0);
    assert_eq!(
        Madcap::legal_actions(&s, Seat(0)),
        vec![Action::Play {
            colour: BLACK,
            pips: 4,
            to: 1
        }]
    );
}

#[test]
fn the_barrel_just_moved_is_off_limits_whenever_possible() {
    let s = position(&[(RED, 3), (BLUE, 2)], [Some(2), None, None], Some(RED), 1);
    let legal = Madcap::legal_actions(&s, Seat(1));
    assert!(legal
        .iter()
        .all(|a| matches!(a, Action::Play { colour: BLUE, .. })));
    assert_eq!(s.forbidden(), Some(RED));
    let mut t = s.clone();
    let err = Madcap::apply(
        &mut t,
        Seat(1),
        &Action::Play {
            colour: RED,
            pips: 3,
            to: 5,
        },
    );
    assert!(err.is_err());
    assert_eq!(t, s);
    // Only red dice left: red may move again.
    let s = position(&[(RED, 3)], [Some(2), None, None], Some(RED), 1);
    // Up 3 from level 2 bounces to level 3; down 3 reaches 5.
    assert_eq!(
        Madcap::legal_actions(&s, Seat(1)),
        vec![
            Action::Play {
                colour: RED,
                pips: 3,
                to: 3
            },
            Action::Play {
                colour: RED,
                pips: 3,
                to: 5
            }
        ]
    );
    assert_eq!(s.forbidden(), None);
}

#[test]
fn an_explosion_pays_the_level_and_double_with_both_barrels() {
    // [R] Red on 4, black sent to 4: 4 nuggets.
    let mut s = position(&[(BLACK, 4), (BLUE, 1)], [Some(4), None, None], None, 0);
    play(&mut s, BLACK, 4, 4);
    assert_eq!(s.gold, [4, 0]);
    // [R] Black and blue on 7, red sent to 7: 14 nuggets.
    let mut s = position(&[(RED, 3)], [Some(4), Some(7), Some(7)], None, 1);
    play(&mut s, RED, 3, 7);
    assert_eq!(s.gold, [0, 14]);
}

#[test]
fn a_player_without_a_move_discards_a_die() {
    // Every barrel on 4 and only sixes: nothing moves (❓ discard).
    let s = position(&[(RED, 6), (BLUE, 6)], [Some(4); 3], None, 0);
    let legal = Madcap::legal_actions(&s, Seat(0));
    assert_eq!(
        legal,
        vec![
            Action::Discard {
                colour: RED,
                pips: 6
            },
            Action::Discard {
                colour: BLUE,
                pips: 6
            }
        ]
    );
    let mut t = s.clone();
    Madcap::apply(&mut t, Seat(0), &legal[0]).unwrap();
    assert_eq!(t.barrels, [Some(4); 3]);
    assert_eq!(t.turn, Seat(1));
}

#[test]
fn the_game_ends_after_twelve_turns_and_more_gold_wins() {
    let mut s = Madcap::new(&Config::default(), 2, 3);
    let mut rng = ChaCha8Rng::seed_from_u64(3);
    for turn in 0..12 {
        assert!(Madcap::outcome(&s).is_none(), "turn {turn}");
        let seat = s.turn;
        assert_eq!(seat, Seat(turn % 2));
        let a = Madcap::rollout_action(&s, seat, &mut rng);
        Madcap::apply(&mut s, seat, &a).unwrap();
    }
    assert!(s.dice.iter().all(|d| d.used));
    let ludo_core::Outcome::Ranked(ranks) = Madcap::outcome(&s).unwrap();
    match s.gold[0].cmp(&s.gold[1]) {
        std::cmp::Ordering::Greater => assert_eq!(ranks, vec![0, 1]),
        std::cmp::Ordering::Less => assert_eq!(ranks, vec![1, 0]),
        std::cmp::Ordering::Equal => assert_eq!(ranks, vec![0, 0]),
    }
}

#[test]
fn timeout_takes_the_richest_explosion() {
    let s = position(
        &[(RED, 3), (RED, 1), (BLUE, 2)],
        [Some(4), Some(7), Some(7)],
        None,
        0,
    );
    assert_eq!(
        Madcap::timeout_action(&s, Seat(0)),
        Some(Action::Play {
            colour: RED,
            pips: 3,
            to: 7
        })
    );
}
