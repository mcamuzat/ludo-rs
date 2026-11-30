use cards::inflation::testing::table;
use cards::inflation::{number, pack, shown, Action, Config, Inflation, Phase, State, HAND};
use ludo_core::{Game, Outcome, Seat, Viewer};

fn play(s: &mut State, seat: u8, card: u8) {
    Inflation::apply(s, Seat(seat), &Action::Play { card }).unwrap();
}

#[test]
fn the_pack_holds_v_copies_of_v() {
    let p = pack();
    assert_eq!(p.len(), 55);
    assert_eq!(p.iter().filter(|&&c| c == 7).count(), 7);
}

#[test]
fn numbers_grow_to_the_left_and_a_ten_loses_its_one() {
    assert_eq!(number(&[7, 6]), 67);
    assert_eq!(number(&[7, 6, 3]), 367);
    assert_eq!(number(&[5, 10]), 105);
    assert_eq!(number(&[5, 10, 6]), 605);
    assert_eq!(shown(&[5, 10, 6]), "605");
    assert_eq!(shown(&[5, 10]), "105");
    assert!(number(&[1, 10]) > number(&[9, 9]));
}

#[test]
fn the_deal_and_the_bids_go_round_from_the_dealers_left() {
    let mut s = Inflation::new(&Config::default(), 3, 4);
    assert!(s.hands.iter().all(|h| h.len() == HAND));
    assert_eq!(s.aside.len(), 55 - 36);
    assert_eq!(s.phase, Phase::Bid);
    assert_eq!(s.turn, Some(Seat(0)));
    for seat in 0..3 {
        Inflation::apply(&mut s, Seat(seat), &Action::Bid { tricks: 2 }).unwrap();
    }
    assert_eq!(s.phase, Phase::Play);
    assert_eq!(s.turn, Some(Seat(0)), "the dealer's left leads");
}

#[test]
fn a_follower_holding_the_lead_number_must_play_it() {
    let mut s = table(3, vec![vec![4, 8], vec![4, 9], vec![2, 3]], &[1, 1, 1], 0);
    play(&mut s, 0, 4);
    assert_eq!(
        Inflation::legal_actions(&s, Seat(1)),
        vec![Action::Play { card: 4 }]
    );
    assert!(Inflation::apply(&mut s, Seat(1), &Action::Play { card: 9 }).is_err());
    play(&mut s, 1, 4);
    assert_eq!(Inflation::legal_actions(&s, Seat(2)).len(), 2);
}

#[test]
fn the_largest_number_wins_and_the_later_player_breaks_ties() {
    let mut s = table(
        3,
        vec![vec![4, 2, 5], vec![4, 1, 5], vec![3, 9, 5]],
        &[1, 1, 1],
        0,
    );
    play(&mut s, 0, 4);
    play(&mut s, 1, 4);
    play(&mut s, 2, 3);
    // 4, 4, 3: seat 1 played later than seat 0.
    assert_eq!(s.last_trick.as_ref().unwrap().1, Seat(1));
    assert_eq!(s.turn, Some(Seat(1)));
    // Second trick: 14 against 24 and 93.
    play(&mut s, 1, 1);
    play(&mut s, 2, 9);
    play(&mut s, 0, 2);
    assert_eq!(s.last_trick.as_ref().unwrap().1, Seat(2));
}

#[test]
fn scoring_doubles_exact_bids_and_busts_the_top_taker() {
    let mut s = table(3, vec![vec![], vec![], vec![]], &[2, 5, 3], 0);
    s.tricks = vec![2, 6, 4];
    s.last_win = vec![3, 12, 11];
    let sc = s.hand_scores();
    assert_eq!(
        sc.iter().map(|x| x.points).collect::<Vec<_>>(),
        vec![4, 0, 4]
    );
    assert!(sc[1].busted);
    // A tie for the most tricks: the later winner busts.
    s.tricks = vec![2, 5, 5];
    s.bids = vec![Some(2), Some(4), Some(4)];
    s.last_win = vec![3, 12, 11];
    let sc = s.hand_scores();
    assert_eq!(
        sc.iter().map(|x| x.points).collect::<Vec<_>>(),
        vec![4, 0, 5]
    );
    // The top taker hit the bid: no bust.
    s.tricks = vec![2, 6, 4];
    s.bids = vec![Some(0), Some(6), Some(0)];
    let sc = s.hand_scores();
    assert_eq!(
        sc.iter().map(|x| x.points).collect::<Vec<_>>(),
        vec![2, 12, 4]
    );
}

#[test]
fn as_many_hands_as_players_with_the_deal_passing_on() {
    for players in 3..=4u8 {
        let mut s = Inflation::new(&Config::default(), players, 9);
        let mut dealers = vec![s.dealer];
        while let Some(seat) = s.turn {
            let a = Inflation::legal_actions(&s, seat)[0];
            Inflation::apply(&mut s, seat, &a).unwrap();
            if dealers.last() != Some(&s.dealer) {
                dealers.push(s.dealer);
            }
        }
        assert_eq!(s.history.len(), usize::from(players));
        assert_eq!(dealers.len(), usize::from(players));
        assert!(matches!(Inflation::outcome(&s), Some(Outcome::Ranked(_))));
    }
}

#[test]
fn the_view_hides_the_other_hands() {
    let s = Inflation::new(&Config::default(), 4, 2);
    let v = Inflation::view(&s, Viewer::Seat(Seat(2)));
    assert_eq!(v.hand, s.hands[2]);
    let text = serde_json::to_string(&v).unwrap();
    assert!(!text.contains("seed") && !text.contains("aside"));
}
