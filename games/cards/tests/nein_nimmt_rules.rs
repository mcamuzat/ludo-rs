use cards::deck::{pack_36, Card, Rank};
use cards::nein_nimmt::testing::{c, cards, table, with_strawmen};
use cards::nein_nimmt::{Action, Config, NeinNimmt, State, HAND, ROWS, STRAWMEN, TRICKS};
use ludo_core::{Game, Outcome, Seat, Viewer};

fn play(s: &mut State, seat: u8, card: &str) {
    NeinNimmt::apply(s, Seat(seat), &Action::Play { card: c(card) }).unwrap();
}

#[test]
fn the_deal_follows_the_sheet() {
    for seed in 0..50 {
        let s = NeinNimmt::new(&Config::default(), 2, seed);
        assert_eq!(s.rows.len(), ROWS);
        assert!(s
            .rows
            .iter()
            .all(|r| r.len() == 1 && r[0].rank() != Some(Rank::Nine)));
        assert!(s.nines_out.iter().all(|c| c.rank() == Some(Rank::Nine)));
        assert!(s.hands.iter().all(|h| h.len() == HAND));
        assert!(s
            .strawmen
            .iter()
            .all(|st| st.iter().all(|x| x.up.is_some() && x.down.is_some())));
        assert_eq!(s.unused.len() + s.nines_out.len(), 3);
        let mut all: Vec<Card> = s.rows.concat();
        all.extend(&s.nines_out);
        all.extend(&s.unused);
        all.extend(s.hands.concat());
        for st in &s.strawmen {
            all.extend(st.iter().flat_map(|x| [x.up.unwrap(), x.down.unwrap()]));
        }
        all.sort();
        let mut pack = pack_36();
        pack.sort();
        assert_eq!(all, pack);
        assert_eq!(s.turn, Some(Seat(0)), "the non-dealer leads");
        assert_eq!(2 * (HAND + 2 * STRAWMEN), 2 * usize::from(TRICKS));
    }
}

#[test]
fn suit_must_be_followed_from_hand_and_strawmen() {
    let s = table(&["6s", "7s", "8s"], ["Ah 7c", "6h Kd"], 0);
    let s = with_strawmen(s, 1, &[("Qh", "")]);
    let mut s = s;
    play(&mut s, 0, "Ah");
    let legal = NeinNimmt::legal_actions(&s, Seat(1));
    assert_eq!(legal.len(), 2);
    assert!(legal.contains(&Action::Play { card: c("6h") }));
    assert!(legal.contains(&Action::Play { card: c("Qh") }));
    assert!(NeinNimmt::apply(&mut s, Seat(1), &Action::Play { card: c("Kd") }).is_err());
}

#[test]
fn the_highest_rank_wins_whatever_the_suit_and_the_second_wins_ties() {
    let mut s = table(&["6s", "7s", "8s"], ["10h 6c", "Kd 10c"], 0);
    play(&mut s, 0, "10h");
    play(&mut s, 1, "Kd");
    assert_eq!(s.last_trick.as_ref().unwrap().winner, Seat(1));
    // The loser's 10 went first, then the king, both on the 8.
    assert_eq!(s.rows[2], cards("8s 10h Kd"));
    assert_eq!(s.turn, Some(Seat(1)));
    play(&mut s, 1, "10c");
    play(&mut s, 0, "6c");
    // Void in clubs? No: 6c follows. 10c beats 6c.
    assert_eq!(s.last_trick.as_ref().unwrap().winner, Seat(1));

    let mut s = table(&["6s", "7s", "8s"], ["10h 6c", "10d 6d"], 0);
    play(&mut s, 0, "10h");
    play(&mut s, 1, "10d");
    assert_eq!(s.last_trick.as_ref().unwrap().winner, Seat(1));
}

#[test]
fn a_fourth_card_busts_the_row() {
    let mut s = table(&["6s 7h 8d", "Js", "Qs"], ["9h 6c", "10h 6d"], 0);
    play(&mut s, 0, "9h");
    play(&mut s, 1, "10h");
    // 9h (loser) busts row 0 and takes 6s 7h 8d; 10h goes on the 9.
    assert_eq!(s.captured[0], cards("6s 7h 8d"));
    assert_eq!(s.rows[0], cards("9h 10h"));
    assert_eq!(s.points(), vec![3, 0]);
}

#[test]
fn a_card_below_every_row_takes_the_row_its_player_chooses() {
    let mut s = table(&["9s Ks", "Js", "Qs"], ["6h 7c", "7h 8d"], 0);
    play(&mut s, 0, "6h");
    play(&mut s, 1, "7h");
    // The loser chooses first, among all three rows.
    assert_eq!(s.turn, Some(Seat(0)));
    assert_eq!(NeinNimmt::legal_actions(&s, Seat(0)).len(), 3);
    NeinNimmt::apply(&mut s, Seat(0), &Action::Place { row: 0 }).unwrap();
    assert_eq!(s.captured[0], cards("9s Ks"));
    assert_eq!(s.points(), vec![-2, 0]);
    // The 7 then goes on the 6, closest below it.
    assert_eq!(s.rows[0], cards("6h 7h"));
    assert_eq!(s.turn, Some(Seat(1)));
}

#[test]
fn equal_rows_leave_the_choice() {
    let mut s = table(&["8s", "8h", "Qs"], ["10h 7c", "6h 8d"], 0);
    play(&mut s, 0, "10h");
    play(&mut s, 1, "6h");
    // 6h (loser) is below everything: choice of three rows.
    assert_eq!(s.turn, Some(Seat(1)));
    NeinNimmt::apply(&mut s, Seat(1), &Action::Place { row: 2 }).unwrap();
    // 10h may go on either 8: choice of two.
    assert_eq!(s.turn, Some(Seat(0)));
    assert_eq!(
        NeinNimmt::legal_actions(&s, Seat(0)),
        vec![Action::Place { row: 0 }, Action::Place { row: 1 }]
    );
    assert!(NeinNimmt::apply(&mut s, Seat(0), &Action::Place { row: 2 }).is_err());
}

#[test]
fn an_uncovered_strawman_turns_up_after_the_turn() {
    let s = table(&["6s", "7s", "8s"], ["", "Kd 7c"], 0);
    let mut s = with_strawmen(s, 0, &[("Ah", "Jh")]);
    play(&mut s, 0, "Ah");
    // The jack is uncovered but still face down.
    let v = NeinNimmt::view(&s, Viewer::Seat(Seat(1)));
    assert!(v.strawmen[0][0].up.is_none() && v.strawmen[0][0].face_down);
    play(&mut s, 1, "Kd");
    assert_eq!(s.strawmen[0][0].up, Some(c("Jh")));
    assert_eq!(s.strawmen[0][0].down, None);
}

#[test]
fn nines_are_worth_minus_three_and_the_lower_score_wins() {
    let mut s = table(&["6s", "7s", "8s"], ["", ""], 0);
    s.captured = vec![cards("9s 9h 6c"), cards("7c 8c")];
    s.turn = None;
    s.tricks = TRICKS;
    assert_eq!(s.points(), vec![-5, 2]);
    assert_eq!(NeinNimmt::outcome(&s), Some(Outcome::Ranked(vec![0, 1])));
    s.captured = vec![cards("6c"), cards("7c")];
    assert_eq!(NeinNimmt::outcome(&s), Some(Outcome::Ranked(vec![0, 0])));
}

#[test]
fn the_game_ends_after_fifteen_tricks() {
    let mut s = NeinNimmt::new(&Config::default(), 2, 7);
    let mut steps = 0;
    while let Some(seat) = s.turn {
        let a = NeinNimmt::legal_actions(&s, seat)[0];
        NeinNimmt::apply(&mut s, seat, &a).unwrap();
        steps += 1;
    }
    assert_eq!(s.tricks, TRICKS);
    assert!(s.hands.iter().all(Vec::is_empty));
    assert!(steps >= 30);
}

#[test]
fn the_view_hides_the_other_hand_and_the_face_down_cards() {
    let s = NeinNimmt::new(&Config::default(), 2, 3);
    let text = serde_json::to_string(&NeinNimmt::view(&s, Viewer::Seat(Seat(0)))).unwrap();
    for card in &s.hands[1] {
        let v = NeinNimmt::view(&s, Viewer::Seat(Seat(0)));
        assert!(!v.hand.contains(card));
    }
    assert!(!text.contains("seed"));
    assert!(!text.contains("down\""));
}
