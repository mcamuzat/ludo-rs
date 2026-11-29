use ludo_core::{Game, Seat, Viewer};
use texas_demons::testing::{t, table, tiles};
use texas_demons::{
    follows, led_suit, playing_tiles, Action, Config, Phase, Reason, State, Suit, TexasDemons, Tile,
};

fn play(s: &mut State, seat: u8, tile: &str) {
    TexasDemons::apply(s, Seat(seat), &Action::Play { tile: t(tile) })
        .unwrap_or_else(|e| panic!("{tile}: {e}"));
}

#[test]
fn the_playing_tiles_are_a_double_nine_set_without_the_single_blanks() {
    let all = playing_tiles();
    assert_eq!(all.len(), 46);
    assert!(all.contains(&Tile(0, 0)));
    assert!(!all.contains(&Tile(5, 0)));
}

#[test]
fn suits_follow_the_booklet_example() {
    // Trump threes: 5-3 is a trump only; 6-5 led is a six.
    assert_eq!(led_suit(t("5-3"), 3), Suit::Trump);
    assert_eq!(led_suit(t("6-5"), 3), Suit::Number(6));
    assert!(follows(t("6-5"), Suit::Number(5), 3));
    assert!(!follows(t("6-3"), Suit::Number(6), 3));
    assert!(follows(t("0-0"), Suit::Trump, 3));
}

#[test]
fn a_must_follow_from_the_booklet() {
    // 6-5 led: 6-3 (trump) and 5-9 (a nine when led, a five here) do not follow.
    let mut s = table(&["6-5", "6-3 9-5 6-1", "7-7", "8-8"], 3, 0);
    play(&mut s, 0, "6-5");
    assert_eq!(
        TexasDemons::legal_actions(&s, Seat(1)),
        vec![Action::Play { tile: t("6-1") }]
    );
    let mut s = table(&["6-5", "6-3 9-5", "7-7", "8-8"], 3, 0);
    play(&mut s, 0, "6-5");
    assert_eq!(TexasDemons::legal_actions(&s, Seat(1)).len(), 2);
}

#[test]
fn the_booklet_tricks_resolve() {
    // A: 6-5, B: 6-1, C: 6-7, D: 6-8 — D wins.
    let mut s = table(&["6-5 1-1", "6-1 2-2", "7-6 4-4", "8-6 9-9"], 3, 0);
    for (seat, tile) in [(0, "6-5"), (1, "6-1"), (2, "6-7"), (3, "6-8")] {
        play(&mut s, seat, tile);
    }
    assert_eq!(s.last_trick.as_ref().unwrap().winner, Seat(3));
    assert_eq!(s.tricks, vec![0, 1]);
    // A: 5-4, B: 5-5, C: 3-2, D: 5-9 — C trumps and A&C capture the 5-5.
    let mut s = table(&["5-4 1-1", "5-5 2-2", "3-2 4-4", "9-5 7-7"], 3, 0);
    for (seat, tile) in [(0, "5-4"), (1, "5-5"), (2, "3-2"), (3, "5-9")] {
        play(&mut s, seat, tile);
    }
    assert_eq!(s.last_trick.as_ref().unwrap().winner, Seat(2));
    assert_eq!(s.demons[0], vec![t("5-5")]);
    assert_eq!(s.turn, Some(Seat(2)));
}

#[test]
fn ranks_inside_a_suit_follow_the_table() {
    // Fives led, trump 1: 5-9 > 5-6 > 5-5 > 5-4.
    let mut s = table(&["5-4 2-2", "5-5 3-3", "6-5 4-4", "9-5 7-7"], 1, 0);
    for (seat, tile) in [(0, "5-4"), (1, "5-5"), (2, "6-5"), (3, "9-5")] {
        play(&mut s, seat, tile);
    }
    assert_eq!(s.last_trick.as_ref().unwrap().winner, Seat(3));
    // The double blank is the lowest trump.
    let mut s = table(&["0-0 2-2", "3-1 3-3", "5-5 4-4", "7-7 6-6"], 1, 0);
    for (seat, tile) in [(0, "0-0"), (1, "3-1")] {
        play(&mut s, seat, tile);
    }
    play(&mut s, 2, "5-5");
    play(&mut s, 3, "7-7");
    assert_eq!(s.last_trick.as_ref().unwrap().winner, Seat(1));
}

#[test]
fn five_demons_win_and_score_only_non_trump_demons() {
    let mut s = table(&["5-5 2-1", "5-2 6-2", "5-3 6-3", "5-4 6-4"], 1, 0);
    s.demons[0] = tiles("2-2 3-3 0-0 4-4");
    for (seat, tile) in [(0, "5-5"), (1, "5-2"), (2, "5-3"), (3, "5-4")] {
        play(&mut s, seat, tile);
    }
    let end = s.last_round.clone().expect("the round is over");
    assert_eq!(end.winner, 0);
    assert_eq!(end.reason, Reason::Demons);
    // 2-2, 3-3, 4-4, 5-5 score; 0-0 does not.
    assert_eq!(end.points, 4);
    assert_eq!(s.scores, vec![4, 0]);
    assert_eq!(s.round, 1);
}

#[test]
fn a_sixth_trick_loses_and_hands_over_the_losers_demons() {
    let mut s = table(&["9-2 8-8", "2-3 7-7", "2-4 6-6", "2-5 3-3"], 1, 0);
    s.tricks = vec![5, 0];
    for (seat, tile) in [(0, "9-2"), (1, "3-2"), (2, "4-2"), (3, "5-2")] {
        play(&mut s, seat, tile);
    }
    let end = s.last_round.clone().expect("the round is over");
    assert_eq!(end.winner, 1);
    assert_eq!(end.reason, Reason::Tricks);
    // The losers' hands held 8-8 and 6-6.
    assert_eq!(end.from_hands, tiles("8-8 6-6"));
    assert_eq!(s.scores, vec![0, 2]);
}

#[test]
fn the_leftovers_are_shared_when_all_tiles_are_played() {
    let mut s = table(&["9-2", "2-3", "2-4", "2-5"], 1, 0);
    s.tricks = vec![5, 5];
    s.leftovers = vec![tiles("4-4 8-8")];
    s.demons = vec![tiles("6-6"), tiles("7-7")];
    for (seat, tile) in [(0, "9-2"), (1, "3-2"), (2, "4-2"), (3, "5-2")] {
        play(&mut s, seat, tile);
    }
    let end = s.last_round.clone().unwrap();
    // A&C took the 6th trick and lose; each side got a leftover Demon.
    assert_eq!(end.leftovers, tiles("4-4 8-8"));
    assert_eq!(end.demons[0].len(), 2);
    assert_eq!(end.demons[1].len(), 2);
    assert_eq!(end.winner, 1);
}

#[test]
fn four_players_pass_two_tiles_to_their_partner() {
    let mut s = TexasDemons::new(&Config::default(), 4, 5);
    assert_eq!(s.phase, Phase::Pass);
    assert_eq!(TexasDemons::pending(&s).0.len(), 4);
    let before: Vec<Vec<Tile>> = s.hands.clone();
    for seat in 0..4 {
        let a = TexasDemons::legal_actions(&s, Seat(seat))[0];
        TexasDemons::apply(&mut s, Seat(seat), &a).unwrap();
        if seat < 3 {
            assert_eq!(s.hands, before, "nothing moves before all have chosen");
            let v = TexasDemons::view(&s, Viewer::Seat(Seat(3)));
            assert!(v.my_pass.is_none());
        }
    }
    assert_eq!(s.phase, Phase::Lead);
    assert!(s.hands.iter().all(|h| h.len() == 11));
    let given = s.gave[0].unwrap();
    assert!(given.iter().all(|t| s.hands[2].contains(t)));
    let v = TexasDemons::view(&s, Viewer::Seat(Seat(2)));
    assert_eq!(v.received, Some(given));
    // The Picker names the leader.
    assert_eq!(TexasDemons::pending(&s).0, vec![Seat(0)]);
    TexasDemons::apply(&mut s, Seat(0), &Action::Lead { seat: Seat(3) }).unwrap();
    assert_eq!(s.turn, Some(Seat(3)));
}

#[test]
fn two_players_get_bone_stacks_and_may_turn_a_demon_under() {
    for seed in 0..40 {
        let s = TexasDemons::new(&Config::default(), 2, seed);
        assert_eq!(s.leftovers.iter().map(Vec::len).sum::<usize>(), 4);
        assert!(s.hands.iter().all(|h| h.len() == 9));
        assert!(s.bones.iter().all(|b| b.len() == 6));
        let swappable = s.bones[0].iter().any(|b| b.up.is_some_and(Tile::is_double));
        if !swappable {
            continue;
        }
        let mut s = s;
        assert_eq!(s.phase, Phase::Swap);
        assert_eq!(s.turn, Some(Seat(0)));
        let k = s.bones[0]
            .iter()
            .position(|b| b.up.is_some_and(Tile::is_double))
            .unwrap();
        let (up, down) = (s.bones[0][k].up, s.bones[0][k].down);
        TexasDemons::apply(&mut s, Seat(0), &Action::Swap { stack: k as u8 }).unwrap();
        assert_eq!((s.bones[0][k].up, s.bones[0][k].down), (down, up));
        assert!(TexasDemons::apply(&mut s, Seat(0), &Action::Swap { stack: k as u8 }).is_err());
        return;
    }
    panic!("no seed with a Demon on a stack");
}

#[test]
fn bones_extend_the_hand_and_turn_up_after_the_trick() {
    let mut s = table(&["9-2", "2-3"], 1, 0);
    s.bones[1][0] = texas_demons::Bone {
        up: Some(t("8-2")),
        down: Some(t("7-7")),
    };
    play(&mut s, 0, "9-2");
    assert_eq!(TexasDemons::legal_actions(&s, Seat(1)).len(), 2);
    play(&mut s, 1, "8-2");
    assert_eq!(s.bones[1][0].up, Some(t("7-7")));
    assert_eq!(s.bones[1][0].down, None);
}

#[test]
fn two_players_lose_on_the_eleventh_trick() {
    let mut s = table(&["9-2 8-8", "2-3 7-7"], 1, 0);
    s.tricks = vec![10, 0];
    play(&mut s, 0, "9-2");
    play(&mut s, 1, "3-2");
    let end = s.last_round.clone().unwrap();
    assert_eq!(end.winner, 1);
    assert_eq!(end.from_hands, tiles("8-8"));
}

#[test]
fn the_game_ends_at_eleven_points() {
    let mut s = table(&["5-5 2-1", "5-2 6-2", "5-3 6-3", "5-4 6-4"], 1, 0);
    s.demons[0] = tiles("2-2 3-3 7-7 4-4");
    s.scores = vec![7, 9];
    for (seat, tile) in [(0, "5-5"), (1, "5-2"), (2, "5-3"), (3, "5-4")] {
        play(&mut s, seat, tile);
    }
    assert_eq!(s.scores, vec![12, 9]);
    assert_eq!(s.phase, Phase::Over);
    assert!(TexasDemons::outcome(&s).is_some());
}

/// The board reads the round's end in camelCase (`fromHands`): a
/// snake_case field crashed the page once the first round was over.
#[test]
fn the_round_end_reaches_the_board_in_camel_case() {
    let mut s = table(&["9-2 8-8", "2-3 7-7", "2-4 6-6", "2-5 3-3"], 1, 0);
    s.tricks = vec![5, 0];
    for (seat, tile) in [(0, "9-2"), (1, "3-2"), (2, "4-2"), (3, "5-2")] {
        play(&mut s, seat, tile);
    }
    let view = serde_json::to_value(TexasDemons::view(&s, Viewer::Seat(Seat(0)))).unwrap();
    let end = &view["lastRound"];
    assert!(end["fromHands"].is_array(), "{end}");
    assert!(end.get("from_hands").is_none(), "{end}");
}
