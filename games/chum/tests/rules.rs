use chum::testing::{fish, with_ponds};
use chum::{Action, Chum, Config, Event, State, POND};
use ludo_core::{Game, Outcome, Seat};

fn play(s: &mut State, seat: u8, a: Action) {
    Chum::apply(s, Seat(seat), &a).unwrap_or_else(|e| panic!("{a:?}: {e}"));
}

fn cast(fish: u8, chum: Option<u8>) -> Action {
    Action::Cast { fish, chum }
}

#[test]
fn each_pond_holds_the_six_fish_dice() {
    let s = Chum::new(&Config::default(), 3, 5);
    for pond in &s.ponds {
        let sides: Vec<u8> = pond.iter().map(|f| f.sides).collect();
        assert_eq!(sides, POND.to_vec());
        assert!(pond.iter().all(|f| (1..=f.sides).contains(&f.size)));
    }
}

#[test]
fn the_bait_needed_is_half_the_size_rounded_up() {
    assert_eq!(fish(8, 8).need(), 4);
    assert_eq!(fish(12, 11).need(), 6);
    assert_eq!(fish(4, 1).need(), 1);
}

#[test]
fn a_small_fry_is_always_caught_and_can_be_kept() {
    let mut s = with_ponds(&[&[fish(4, 1), fish(8, 3)], &[fish(4, 2)]]);
    play(&mut s, 0, cast(0, None));
    assert_eq!(s.caught, Some(fish(4, 1)));
    assert!(Chum::apply(&mut s, Seat(0), &cast(0, None)).is_err());
    play(&mut s, 0, Action::Keep);
    assert_eq!(s.buckets[0], vec![fish(4, 1)]);
    assert_eq!(s.ponds[0], vec![fish(8, 3)]);
    assert_eq!(s.turn, 1);
}

#[test]
fn a_fish_out_of_reach_gets_away_for_good() {
    let mut s = with_ponds(&[&[fish(20, 20), fish(8, 3)], &[fish(4, 2)]]);
    play(&mut s, 0, cast(0, None));
    assert!(matches!(s.last, Some(Event::Escaped { .. })));
    assert_eq!(s.ponds[0], vec![fish(8, 3)]);
    assert!(s.buckets[0].is_empty());
    assert_eq!(s.turn, 1);
}

#[test]
fn chum_adds_to_the_worms_and_is_gone() {
    let mut s = with_ponds(&[&[fish(8, 3), fish(20, 20)], &[fish(4, 2)]]);
    s.buckets[0] = vec![fish(12, 9), fish(4, 2)];
    play(&mut s, 0, cast(1, Some(0)));
    assert_eq!(s.caught, Some(fish(20, 20)));
    assert_eq!(s.buckets[0], vec![fish(4, 2)]);
}

#[test]
fn a_released_fish_is_rerolled_into_the_pond() {
    let mut s = with_ponds(&[&[fish(4, 1), fish(20, 2)], &[fish(4, 2)]]);
    play(&mut s, 0, cast(1, None));
    play(&mut s, 0, Action::Release);
    assert_eq!(s.ponds[0].len(), 2);
    assert_eq!(s.ponds[0][1].sides, 20);
    assert!(s.buckets[0].is_empty());
    assert_eq!(s.turn, 1);
}

#[test]
fn an_empty_pond_gives_everyone_else_one_last_turn() {
    let mut s = with_ponds(&[
        &[fish(4, 1)],
        &[fish(4, 1), fish(8, 1), fish(8, 2)],
        &[fish(4, 1), fish(8, 1), fish(8, 2)],
    ]);
    s.turn = 1;
    play(&mut s, 1, cast(0, None));
    play(&mut s, 1, Action::Keep);
    play(&mut s, 2, cast(0, None));
    play(&mut s, 2, Action::Keep);
    play(&mut s, 0, cast(0, None));
    play(&mut s, 0, Action::Keep);
    assert_eq!(s.emptied, vec![0]);
    assert_eq!(s.final_turns, Some(2));
    play(&mut s, 1, cast(0, None));
    play(&mut s, 1, Action::Keep);
    assert!(!s.over);
    play(&mut s, 2, cast(0, None));
    play(&mut s, 2, Action::Keep);
    assert!(s.over);
    assert_eq!(s.buckets[1].len(), 2);
    assert_eq!(Chum::outcome(&s), Some(Outcome::Ranked(vec![2, 0, 0])));
}

#[test]
fn an_empty_pond_in_the_final_round_loses_its_turn() {
    let mut s = with_ponds(&[&[fish(4, 1)], &[], &[fish(4, 1), fish(8, 1)]]);
    play(&mut s, 0, cast(0, None));
    play(&mut s, 0, Action::Keep);
    assert_eq!(s.turn, 2, "seat 1 has nothing to fish");
    play(&mut s, 2, cast(0, None));
    play(&mut s, 2, Action::Keep);
    assert!(s.over);
}

#[test]
fn equal_buckets_go_to_whoever_emptied_first() {
    let mut s = with_ponds(&[&[], &[], &[fish(4, 1)]]);
    s.over = true;
    s.buckets = vec![vec![fish(8, 6)], vec![fish(8, 6)], vec![fish(8, 6)]];
    s.emptied = vec![1, 0];
    assert_eq!(Chum::outcome(&s), Some(Outcome::Ranked(vec![1, 0, 2])));
}
