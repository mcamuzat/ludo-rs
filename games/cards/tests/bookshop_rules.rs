use cards::bookshop::testing::{c, table};
use cards::bookshop::{limit, pack, Action, Bookshop, Config, Phase, State};
use ludo_core::{Game, Outcome, Seat, Viewer};

fn play(s: &mut State, seat: u8, suit: u8, value: u8) {
    Bookshop::apply(
        s,
        Seat(seat),
        &Action::Play {
            card: c(suit, value),
        },
    )
    .unwrap();
}

#[test]
fn the_pack_and_the_deal_follow_the_rules() {
    assert_eq!(pack(4).len(), 52);
    assert_eq!(pack(3).len(), 39);
    assert!(pack(3).iter().all(|c| c.suit < 3));
    assert_eq!(
        pack(4)
            .iter()
            .filter(|c| c.suit == 0 && c.value == 0)
            .count(),
        2
    );
    assert_eq!((limit(3), limit(4), limit(5)), (14, 16, 17));
    let s = Bookshop::new(&Config::default(), 5, 1);
    assert!(s.hands.iter().all(|h| h.len() == 10));
    assert_eq!(s.aside.len(), 2);
    assert_eq!(s.turn, Some(Seat(0)));
}

#[test]
fn reaching_the_limit_takes_the_trick_at_once() {
    // [B] example: beige 8 then beige 7 at three players.
    let mut s = table(
        3,
        vec![
            vec![c(0, 8), c(1, 1)],
            vec![c(0, 7), c(2, 3)],
            vec![c(0, 1), c(1, 2)],
        ],
        0,
    );
    play(&mut s, 0, 0, 8);
    play(&mut s, 1, 0, 7);
    let t = s.last_trick.as_ref().unwrap();
    assert_eq!((t.winner, t.by_limit), (Seat(1), true));
    assert_eq!(s.won[1].len(), 2);
    assert_eq!(s.hands[2].len(), 2, "seat 2 did not play");
    assert_eq!(s.turn, Some(Seat(1)), "the winner deals next");
}

#[test]
fn below_the_limit_the_highest_card_of_the_lead_colour_wins() {
    // [B] example: beige 2, green 6, beige 5 → 13 at three players.
    let mut s = table(
        3,
        vec![
            vec![c(0, 2), c(1, 1)],
            vec![c(1, 6), c(2, 3)],
            vec![c(0, 5), c(1, 2)],
        ],
        0,
    );
    play(&mut s, 0, 0, 2);
    // Seat 1 has no beige: anything.
    assert_eq!(Bookshop::legal_actions(&s, Seat(1)).len(), 2);
    play(&mut s, 1, 1, 6);
    play(&mut s, 2, 0, 5);
    let t = s.last_trick.as_ref().unwrap();
    assert_eq!((t.winner, t.by_limit), (Seat(2), false));
}

#[test]
fn colour_must_be_followed_and_zeros_tie_to_the_first() {
    let mut s = table(
        3,
        vec![
            vec![c(0, 0), c(1, 1)],
            vec![c(0, 0), c(2, 3)],
            vec![c(1, 5), c(1, 2)],
        ],
        0,
    );
    play(&mut s, 0, 0, 0);
    assert_eq!(
        Bookshop::legal_actions(&s, Seat(1)),
        vec![Action::Play { card: c(0, 0) }]
    );
    play(&mut s, 1, 0, 0);
    play(&mut s, 2, 1, 5);
    assert_eq!(s.last_trick.as_ref().unwrap().winner, Seat(0));
}

#[test]
fn the_last_card_ends_the_round_after_the_trick_and_the_others_may_add_cards() {
    let mut s = table(
        3,
        vec![
            vec![c(0, 1)],
            vec![c(0, 2), c(1, 4)],
            vec![c(0, 3), c(2, 9), c(2, 8)],
        ],
        0,
    );
    play(&mut s, 0, 0, 1);
    assert!(s.final_trick);
    play(&mut s, 1, 0, 2);
    play(&mut s, 2, 0, 3);
    assert_eq!(s.phase, Phase::Dump);
    assert_eq!(Bookshop::pending(&s).0, vec![Seat(1), Seat(2)]);
    Bookshop::apply(&mut s, Seat(2), &Action::Add { card: c(2, 9) }).unwrap();
    // Hidden from the others until revealed.
    let v = Bookshop::view(&s, Viewer::Seat(Seat(1)));
    assert_eq!(v.hand_counts[2], 2);
    assert!(v.adding.is_empty());
    Bookshop::apply(&mut s, Seat(2), &Action::Done).unwrap();
    Bookshop::apply(&mut s, Seat(1), &Action::Done).unwrap();
    // Seat 2: beige 1 2 3 and blue 9 — beige majority +3, blue majority +1.
    assert_eq!(s.history[0][2].points, 4);
    assert_eq!(s.history[0][2].added, 1);
}

#[test]
fn scoring_rewards_strict_majorities_only() {
    let mut s = table(3, vec![vec![], vec![], vec![]], 0);
    s.won = vec![
        vec![c(0, 1), c(0, 2), c(1, 3)],
        vec![c(0, 4), c(1, 5), c(1, 6), c(2, 7)],
        vec![c(2, 8)],
    ];
    let sc = s.round_scores();
    // Beige: seat 0 has 2 (most); green: seat 1 has 2 (most); blue tied 1-1.
    assert_eq!(sc[0].points, 2 - 1);
    assert_eq!(sc[1].points, -1 + 2 - 1);
    assert_eq!(sc[2].points, -1);
}

#[test]
fn the_best_scorer_chooses_the_next_dealer() {
    let mut s = table(3, vec![vec![c(0, 1)], vec![c(0, 2)], vec![c(0, 9)]], 0);
    play(&mut s, 0, 0, 1);
    play(&mut s, 1, 0, 2);
    play(&mut s, 2, 0, 9);
    // Seat 2 won three beige: +3, the others 0.
    assert_eq!(s.phase, Phase::ChooseDealer);
    assert_eq!(s.turn, Some(Seat(2)));
    Bookshop::apply(&mut s, Seat(2), &Action::ChooseDealer { seat: 1 }).unwrap();
    assert_eq!((s.round, s.dealer, s.turn), (1, Seat(1), Some(Seat(1))));
}

#[test]
fn as_many_rounds_as_players() {
    for players in 3..=5u8 {
        let mut s = Bookshop::new(&Config::default(), players, 3);
        let mut steps = 0;
        while let Some(&seat) = Bookshop::pending(&s).0.first() {
            let a = Bookshop::timeout_action(&s, seat).unwrap();
            Bookshop::apply(&mut s, seat, &a).unwrap();
            steps += 1;
            assert!(steps < 5000);
        }
        assert_eq!(s.history.len(), usize::from(players));
        assert!(matches!(Bookshop::outcome(&s), Some(Outcome::Ranked(_))));
    }
}
