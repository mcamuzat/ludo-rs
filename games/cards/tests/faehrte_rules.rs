use cards::faehrte::testing::{c, cards, table};
use cards::faehrte::{pack, round_points, Action, Card, Config, Faehrte, Phase, State};
use ludo_core::{Game, Seat};

fn play(s: &mut State, seat: u8, a: Action) {
    Faehrte::apply(s, Seat(seat), &a).unwrap_or_else(|e| panic!("{a:?}: {e}"));
}

fn p(s: &mut State, seat: u8, card: &str) {
    play(s, seat, Action::Play(c(card)));
}

#[test]
fn packs_deal_thirteen_cards() {
    assert_eq!(pack(4, false).len(), 52);
    assert_eq!(pack(3, false).len(), 40);
    assert_eq!(pack(4, true).len(), 56);
    let s = Faehrte::new(&Config::default(), 3, 1);
    assert!(s.hands.iter().all(|h| h.len() == 13));
    assert_eq!(s.set_aside.len(), 1);
    let s = Faehrte::new(&Config { jokers: true }, 4, 1);
    assert!(s.hands.iter().all(|h| h.len() == 14));
}

#[test]
fn everyone_hides_a_card_at_once_then_the_left_of_the_dealer_leads() {
    let mut s = Faehrte::new(&Config::default(), 4, 3);
    assert_eq!(Faehrte::pending(&s).0.len(), 4);
    for seat in 0..4u8 {
        let card = s.hands[usize::from(seat)][0];
        play(&mut s, seat, Action::Hide(card));
    }
    assert_eq!(s.phase, Phase::Tricks);
    assert_eq!(s.pile.len(), 4);
    assert_eq!(s.turn, Seat(1));
    assert!(s.hands.iter().all(|h| h.len() == 12));
}

#[test]
fn the_example_tricks_of_the_rules() {
    // Peter (0) leads, Sabine (1), Frank (2), Julia (3); red is trump.
    let mut s = table(
        Config::default(),
        &["y3 r0 b1", "y10 g12 b2", "b12 g2 b3", "y8 g5 b4"],
        "r1 b5 g6 y7",
        0,
    );
    p(&mut s, 0, "y3");
    p(&mut s, 1, "y10");
    // Frank has no yellow: any card.
    assert_eq!(Faehrte::legal_actions(&s, Seat(2)).len(), 3);
    p(&mut s, 2, "b12");
    p(&mut s, 3, "y8");
    assert_eq!(s.tricks, vec![0, 1, 0, 0]);
    assert_eq!(s.turn, Seat(1));
    p(&mut s, 1, "g12");
    p(&mut s, 2, "g2");
    p(&mut s, 3, "g5");
    p(&mut s, 0, "r0");
    assert_eq!(s.tricks, vec![1, 1, 0, 0], "a red 0 trumps");
    // After the second trick, the first hidden card is turned over.
    assert_eq!(s.revealed, 1);
    assert_eq!(s.turn, Seat(0));
}

#[test]
fn following_suit_is_required() {
    let s = table(
        Config::default(),
        &["y3 r0", "y10 g12", "b12 g2", "y8 g5"],
        "r1 b5 g6 y7",
        0,
    );
    let mut s = s;
    p(&mut s, 0, "y3");
    assert_eq!(
        Faehrte::legal_actions(&s, Seat(1)),
        vec![Action::Play(c("y10"))]
    );
    assert!(Faehrte::apply(&mut s, Seat(1), &Action::Play(c("g12"))).is_err());
}

#[test]
fn scoring_follows_the_examples() {
    // Plus: Peter 6, Julia 4, Sabine and Frank 1.
    assert_eq!(round_points(&[6, 1, 1, 4], true, 4), vec![4, 0, 0, 3]);
    // Minus: Sabine and Julia 2, Frank 3, Peter 5.
    assert_eq!(round_points(&[5, 2, 3, 2], false, 4), vec![0, 4, 2, 4]);
    // All equal: nobody scores.
    assert_eq!(round_points(&[3, 3, 3, 3], true, 4), vec![0, 0, 0, 0]);
    assert_eq!(round_points(&[6, 4, 2], true, 3), vec![3, 2, 0]);
}

#[test]
fn the_worst_player_may_change_trump_with_four_cards_left() {
    // Five cards each; the pile is all revealed (Plus round: 24+).
    let hands = [
        "r1 r2 r3 r4 r5",
        "y1 y2 y3 y4 y5",
        "g1 g2 g3 g4 g5",
        "b1 b2 b3 b4 b5",
    ];
    let mut s = table(Config::default(), &hands, "r12 y12 g0 b0", 0);
    s.revealed = 4;
    s.tricks = vec![3, 2, 2, 1];
    p(&mut s, 0, "r5");
    p(&mut s, 1, "y5");
    p(&mut s, 2, "g5");
    p(&mut s, 3, "b5");
    // Seat 0 won: 4, 2, 2, 1 tricks; seat 3 is worst in a Plus round.
    assert_eq!(s.phase, Phase::Trump { seat: Seat(3) });
    assert!(Faehrte::legal_actions(&s, Seat(3)).contains(&Action::KeepTrump));
    play(&mut s, 3, Action::Trump(cards::faehrte::Color::Blue));
    assert_eq!(s.trump, cards::faehrte::Color::Blue);
    assert_eq!(s.phase, Phase::Tricks);
    assert_eq!(s.turn, Seat(0));
}

#[test]
fn a_tie_for_worst_skips_the_trump_change() {
    let hands = [
        "r1 r2 r3 r4 r5",
        "y1 y2 y3 y4 y5",
        "g1 g2 g3 g4 g5",
        "b1 b2 b3 b4 b5",
    ];
    let mut s = table(Config::default(), &hands, "r12 y12 g0 b0", 0);
    s.revealed = 4;
    s.tricks = vec![3, 2, 1, 1];
    for (seat, card) in [(0, "r5"), (1, "y5"), (2, "g5"), (3, "b5")] {
        p(&mut s, seat, card);
    }
    assert_eq!(s.phase, Phase::Tricks);
}

#[test]
fn a_joker_never_wins_and_lets_its_player_change_trump() {
    let config = Config { jokers: true };
    let mut s = table(
        config,
        &["y9 b1", "J y2", "y5 b3", "y1 b4"],
        "r1 b5 g6 y7",
        0,
    );
    p(&mut s, 0, "y9");
    // A joker may be played even when holding yellow.
    p(&mut s, 1, "J");
    p(&mut s, 2, "y5");
    p(&mut s, 3, "y1");
    assert_eq!(s.tricks, vec![1, 0, 0, 0]);
    assert_eq!(s.phase, Phase::Trump { seat: Seat(1) });
    play(&mut s, 1, Action::KeepTrump);
    assert_eq!(s.turn, Seat(0));
}

#[test]
fn only_one_joker_per_trick_except_the_last() {
    let config = Config { jokers: true };
    let mut s = table(
        config.clone(),
        &["J y9", "J y2", "y5 b3", "y1 b4"],
        "r1 b5 g6 y7",
        0,
    );
    p(&mut s, 0, "J");
    assert!(!Faehrte::legal_actions(&s, Seat(1)).contains(&Action::Play(Card::Joker)));
    let mut s = table(config, &["J", "J", "y5", "y1"], "r1 b5 g6 y7", 0);
    p(&mut s, 0, "J");
    assert!(Faehrte::legal_actions(&s, Seat(1)).contains(&Action::Play(Card::Joker)));
}

#[test]
fn hidden_cards_are_not_jokers() {
    let s = Faehrte::new(&Config { jokers: true }, 3, 2);
    for seat in 0..3u8 {
        assert!(!Faehrte::legal_actions(&s, Seat(seat)).contains(&Action::Hide(Card::Joker)));
    }
    let _ = cards("r1");
}
