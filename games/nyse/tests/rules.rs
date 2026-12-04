use ludo_core::{Game, Seat, Viewer};
use nyse::testing::table;
use nyse::{
    chips_of_a_color, spot_value, Action, Color, Config, Event, Kind, Nyse, Phase, State, GONE,
    RULE_BOARD,
};

use Color::{Black, Blue, Green, Red};
use Kind::{Aggressive, Plain, Speculation, Swap};

fn play(s: &mut State, seat: u8, action: Action) {
    Nyse::apply(s, Seat(seat), &action).unwrap_or_else(|e| panic!("{action:?}: {e}"));
}

#[test]
fn each_colour_has_eleven_chips_six_of_them_marked() {
    let chips = chips_of_a_color();
    assert_eq!(chips.len(), 11);
    assert_eq!(chips.iter().filter(|&&k| k == Plain).count(), 5);
    for kind in [Speculation, Aggressive, Swap] {
        assert_eq!(chips.iter().filter(|&&k| k == kind).count(), 2);
    }
}

#[test]
fn the_setup_takes_one_chip_of_each_colour_as_its_marker() {
    let s = Nyse::new(&Config::default(), 4, 7);
    assert_eq!(s.board, RULE_BOARD);
    assert_eq!(s.markers, [0; 4]);
    assert!(s.piles.iter().all(|p| p.len() == 10));
    assert_eq!(s.removed.len(), 4);
    assert!(s.removed.iter().all(|c| c.seen == 0));
    assert!(Color::ALL.iter().all(|&c| s.value(c) == 1));
}

#[test]
fn the_rulebook_example_scores_28_million() {
    // Green on J, blue on G, black on D, red gone.
    let andrea: Vec<(Color, Kind)> = [(Red, 4), (Blue, 4), (Black, 6)]
        .into_iter()
        .flat_map(|(c, n)| std::iter::repeat_n((c, Plain), n))
        .collect();
    let mut s = table(&[&andrea, &[]]);
    s.markers = [6, 3, GONE, 9];
    assert_eq!(s.value(Green), 5);
    assert_eq!(s.value(Blue), 4);
    assert_eq!(s.value(Black), 2);
    assert_eq!(s.value(Red), 0);
    assert_eq!(s.worth(Seat(0)), 28);
}

#[test]
fn spots_read_the_gray_chip_beside_them() {
    let values: Vec<u32> = (0..=GONE)
        .map(|spot| spot_value(&RULE_BOARD, spot))
        .collect();
    assert_eq!(values, vec![1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 2, 2, 0]);
}

#[test]
fn drawing_moves_the_marker_one_spot_and_past_l_crashes() {
    let mut s = table(&[&[], &[]]);
    play(&mut s, 0, Action::Draw { color: Red });
    assert_eq!(s.markers[Red.index()], 1);
    assert_eq!(s.hands[0].len(), 1);
    assert_eq!(s.turn, Seat(1));
    s.markers[Red.index()] = 11;
    play(&mut s, 1, Action::Draw { color: Red });
    assert_eq!(s.markers[Red.index()], GONE);
    assert_eq!(s.log.last(), Some(&Event::Crash { color: Red }));
    // A gone marker stays gone.
    play(&mut s, 0, Action::Draw { color: Red });
    assert_eq!(s.markers[Red.index()], GONE);
}

#[test]
fn discarding_from_the_supply_moves_no_marker() {
    let mut s = table(&[&[], &[]]);
    play(&mut s, 0, Action::Discard { color: Blue });
    assert_eq!(s.markers, [0; 4]);
    assert_eq!(s.piles[Blue.index()].len(), 9);
    assert!(s.hands[0].is_empty());
}

#[test]
fn a_speculative_market_moves_any_marker_two_spots() {
    let mut s = table(&[&[(Red, Speculation)], &[]]);
    s.markers[Green.index()] = 10;
    play(
        &mut s,
        0,
        Action::Speculate {
            chip: 0,
            color: Blue,
        },
    );
    assert_eq!(s.markers[Blue.index()], 2);
    assert!(s.hands[0].is_empty());
    // From K, two spots is past L.
    let mut s = table(&[&[(Red, Speculation)], &[]]);
    s.markers[Green.index()] = 10;
    play(
        &mut s,
        0,
        Action::Speculate {
            chip: 0,
            color: Green,
        },
    );
    assert_eq!(s.markers[Green.index()], GONE);
    // A gone marker cannot be pushed, nor a plain chip played.
    let mut s = table(&[&[(Red, Speculation), (Red, Plain)], &[]]);
    s.markers[Green.index()] = GONE;
    assert!(Nyse::apply(
        &mut s,
        Seat(0),
        &Action::Speculate {
            chip: 0,
            color: Green
        }
    )
    .is_err());
    assert!(Nyse::apply(
        &mut s,
        Seat(0),
        &Action::Speculate {
            chip: 1,
            color: Red
        }
    )
    .is_err());
    assert!(
        !Nyse::legal_actions(&s, Seat(0)).contains(&Action::Speculate {
            chip: 0,
            color: Green
        })
    );
}

#[test]
fn an_aggressive_investment_draws_twice() {
    let mut s = table(&[&[(Black, Aggressive)], &[]]);
    play(&mut s, 0, Action::Aggressive { chip: 0 });
    assert_eq!(s.phase, Phase::Draws { left: 2 });
    assert!(!Nyse::legal_actions(&s, Seat(0)).contains(&Action::Discard { color: Red }));
    play(&mut s, 0, Action::Draw { color: Red });
    assert_eq!(s.turn, Seat(0));
    play(&mut s, 0, Action::Draw { color: Red });
    assert_eq!(s.markers[Red.index()], 2);
    assert_eq!(s.hands[0].len(), 2);
    assert_eq!(s.turn, Seat(1));
}

#[test]
fn the_game_ends_with_the_supply_even_mid_investment() {
    let mut s = table(&[&[(Black, Aggressive)], &[]]);
    s.piles = [vec![Plain], vec![], vec![], vec![]];
    play(&mut s, 0, Action::Aggressive { chip: 0 });
    play(&mut s, 0, Action::Draw { color: Blue });
    assert!(s.is_over());
    assert!(Nyse::outcome(&s).is_some());
}

#[test]
fn a_swap_with_a_single_chip_of_the_colour_is_immediate() {
    let mut s = table(&[
        &[(Red, Swap), (Blue, Speculation)],
        &[(Green, Aggressive), (Red, Plain)],
    ]);
    play(
        &mut s,
        0,
        Action::Swap {
            chip: 0,
            give: 1,
            target: Seat(1),
            color: Green,
        },
    );
    assert_eq!(s.turn, Seat(1));
    assert_eq!(s.hands[0].len(), 1);
    assert_eq!(s.hands[0][0].color, Green);
    assert_eq!(s.hands[0][0].kind, Aggressive);
    // Both players now know both markings; the markers did not move.
    assert!(s.hands[0][0].seen_by(Seat(0)) && s.hands[0][0].seen_by(Seat(1)));
    let given = s.hands[1].last().unwrap();
    assert_eq!((given.color, given.kind), (Blue, Speculation));
    assert!(given.seen_by(Seat(0)) && given.seen_by(Seat(1)));
    assert_eq!(s.markers, [0; 4]);
}

#[test]
fn the_victim_picks_which_chip_of_the_colour_to_hand_over() {
    let mut s = table(&[
        &[(Red, Swap), (Blue, Plain)],
        &[],
        &[(Green, Speculation), (Green, Plain), (Red, Plain)],
    ]);
    play(
        &mut s,
        0,
        Action::Swap {
            chip: 0,
            give: 1,
            target: Seat(2),
            color: Green,
        },
    );
    assert_eq!(
        s.phase,
        Phase::Surrender {
            victim: Seat(2),
            color: Green
        }
    );
    assert_eq!(
        Nyse::legal_actions(&s, Seat(2)),
        vec![Action::Surrender { chip: 0 }, Action::Surrender { chip: 1 }]
    );
    assert!(Nyse::apply(&mut s, Seat(2), &Action::Surrender { chip: 2 }).is_err());
    play(&mut s, 2, Action::Surrender { chip: 1 });
    assert_eq!(s.hands[0][0].kind, Plain);
    assert_eq!(
        s.hands[2].iter().map(|c| c.color).collect::<Vec<_>>(),
        vec![Green, Red, Blue]
    );
    assert_eq!(s.turn, Seat(1));
}

#[test]
fn a_swap_needs_another_chip_and_a_colour_the_target_holds() {
    let s = table(&[&[(Red, Swap)], &[(Green, Plain)]]);
    assert!(!Nyse::legal_actions(&s, Seat(0))
        .iter()
        .any(|a| matches!(a, Action::Swap { .. })));
    let mut s = table(&[&[(Red, Swap), (Red, Plain)], &[(Green, Plain)]]);
    assert!(Nyse::apply(
        &mut s,
        Seat(0),
        &Action::Swap {
            chip: 0,
            give: 1,
            target: Seat(1),
            color: Blue
        }
    )
    .is_err());
}

#[test]
fn ties_go_to_more_chips_then_to_the_next_player() {
    // Equal worth (3 each): seat 1 holds more chips.
    let mut s = table(&[
        &[(Red, Plain)],
        &[(Blue, Plain), (Blue, Plain), (Blue, Plain)],
        &[],
    ]);
    s.markers[Red.index()] = 4; // worth 3
    s.piles = [vec![Plain], vec![], vec![], vec![]];
    play(&mut s, 0, Action::Discard { color: Blue });
    assert!(s.is_over());
    assert_eq!(s.ranks(), vec![1, 0, 2]);
    // Fully tied: whoever would have played next wins.
    let mut s = table(&[&[(Red, Plain)], &[(Red, Plain)], &[(Red, Plain)]]);
    s.turn = Seat(1);
    s.piles = [vec![Plain], vec![], vec![], vec![]];
    play(&mut s, 1, Action::Discard { color: Blue });
    assert_eq!(s.ranks(), vec![1, 2, 0]);
}

#[test]
fn a_view_shows_colours_but_only_markings_its_seat_has_seen() {
    let mut s = table(&[
        &[(Red, Swap), (Blue, Speculation)],
        &[(Green, Aggressive)],
        &[(Black, Swap)],
    ]);
    let v = Nyse::view(&s, Viewer::Seat(Seat(0)));
    assert_eq!(v.hands[0][0].kind, Some(Swap));
    assert_eq!(v.hands[1][0].color, Green);
    assert_eq!(v.hands[1][0].kind, None);
    play(
        &mut s,
        0,
        Action::Swap {
            chip: 0,
            give: 1,
            target: Seat(1),
            color: Green,
        },
    );
    let v = Nyse::view(&s, Viewer::Seat(Seat(0)));
    assert_eq!(v.hands[1][0].kind, Some(Speculation));
    let v = Nyse::view(&s, Viewer::Seat(Seat(2)));
    assert_eq!(v.hands[1][0].kind, None);
    assert_eq!(v.hands[0][0].kind, None);
    let spectator = Nyse::view(&s, Viewer::Spectator);
    assert!(spectator.hands.iter().flatten().all(|c| c.kind.is_none()));
}

#[test]
fn a_random_board_uses_the_same_gray_chips() {
    let config = Config {
        board: nyse::BoardOrder::Random,
    };
    let mut seen_other = false;
    for seed in 0..20 {
        let s = Nyse::new(&config, 3, seed);
        let mut b = s.board;
        b.sort();
        assert_eq!(b, [1, 2, 2, 3, 4, 5]);
        seen_other |= s.board != RULE_BOARD;
    }
    assert!(seen_other);
}
