use cards::diamonds::testing::{c, trick};
use cards::diamonds::{
    deck, rounds, Action, Card, Cause, Config, Diamonds, Effect, Phase, State, Suit,
};
use ludo_core::{Game, Outcome, Seat, Viewer};

use Suit::{Clubs as C, Diamonds as D, Hearts as H, Spades as S};

fn play(s: &mut State, seat: u8, a: Action) {
    Diamonds::apply(s, Seat(seat), &a).unwrap_or_else(|e| panic!("{a:?}: {e}"));
}

fn card(s: &mut State, seat: u8, suit: Suit, value: u8) {
    play(s, seat, Action::Play(c(suit, value)));
}

#[test]
fn decks_and_rounds_follow_the_player_count() {
    let (cards, hand) = deck(4, false);
    assert_eq!((cards.len(), hand), (60, 10));
    for (players, size, hand_size) in [(2, 32, 16), (3, 36, 12), (4, 52, 13), (5, 60, 12)] {
        let (cards, hand) = deck(players, true);
        assert_eq!((cards.len(), hand), (size, hand_size), "{players} players");
    }
    assert_eq!((2..=6).map(rounds).collect::<Vec<_>>(), vec![4, 6, 4, 5, 6]);
}

#[test]
fn a_new_round_deals_and_lets_the_dealer_choose_the_pass() {
    let s = Diamonds::new(&Config::default(), 4, 6);
    assert!(s.hands.iter().all(|h| h.len() == 10));
    assert_eq!(s.set_aside.len(), 20);
    assert_eq!(s.showroom, vec![3; 4]);
    assert_eq!(s.phase, Phase::PassCount);
    assert_eq!(Diamonds::pending(&s).0, vec![s.dealer]);
    assert_eq!(s.leader, Seat((s.dealer.0 + 1) % 4));
}

#[test]
fn passed_cards_go_to_the_left() {
    let mut s = Diamonds::new(&Config::default(), 3, 2);
    let dealer = s.dealer.0;
    play(&mut s, dealer, Action::PassCount(2));
    let picks: Vec<Vec<Card>> = (0..3).map(|i| s.hands[i][..2].to_vec()).collect();
    for (i, p) in picks.iter().enumerate() {
        play(&mut s, i as u8, Action::Pass(p.clone()));
    }
    assert_eq!(s.phase, Phase::Trick);
    for (i, p) in picks.iter().enumerate() {
        let left = (i + 1) % 3;
        assert!(p.iter().all(|x| s.hands[left].contains(x)));
        assert!(p.iter().all(|x| !s.hands[i].contains(x)));
        assert_eq!(s.hands[i].len(), 10);
    }
}

#[test]
fn partners_pass_to_each_other_and_share_a_vault() {
    let config = Config {
        perfect: false,
        partners: true,
    };
    let mut s = Diamonds::new(&config, 4, 2);
    assert_eq!(s.showroom, vec![3, 3]);
    let dealer = s.dealer.0;
    play(&mut s, dealer, Action::PassCount(1));
    let picks: Vec<Card> = (0..4).map(|i| s.hands[i][0]).collect();
    for (i, p) in picks.iter().enumerate() {
        play(&mut s, i as u8, Action::Pass(vec![*p]));
    }
    for (i, p) in picks.iter().enumerate() {
        assert!(s.hands[(i + 2) % 4].contains(p));
    }
}

#[test]
fn one_must_follow_suit_and_a_discard_gives_its_suit_action() {
    let mut s = trick(
        3,
        Config::default(),
        vec![vec![c(S, 5)], vec![c(S, 2), c(D, 9)], vec![c(D, 3)]],
    );
    card(&mut s, 0, S, 5);
    assert!(Diamonds::apply(&mut s, Seat(1), &Action::Play(c(D, 9))).is_err());
    card(&mut s, 1, S, 2);
    card(&mut s, 2, D, 3);
    // Seat 2 could not follow: a Diamond action, into its Vault.
    assert_eq!(s.vault[2], 1);
    assert!(s.void[2][S.index()]);
    // Seat 0 won the spade trick: Showroom → Vault.
    assert_eq!((s.showroom[0], s.vault[0]), (2, 1));
    assert_eq!(s.leader, Seat(0));
}

#[test]
fn the_two_player_example_of_the_rules() {
    // Chad (0) leads the 4 of Diamonds, Mike (1) follows with the 3; Chad,
    // out of Diamonds, plays a Heart; Mike plays the 8 of Diamonds and wins.
    let mut s = trick(
        2,
        Config::default(),
        vec![
            vec![c(D, 4), c(H, 7), c(S, 1)],
            vec![c(D, 3), c(D, 8), c(S, 2)],
        ],
    );
    card(&mut s, 0, D, 4);
    card(&mut s, 1, D, 3);
    card(&mut s, 0, H, 7);
    assert_eq!(s.showroom[0], 4, "Chad's Heart action");
    card(&mut s, 1, D, 8);
    assert_eq!(s.vault[1], 1, "Mike's Diamond action");
    assert_eq!(s.leader, Seat(1));
    assert_eq!(s.tricks, vec![0, 1]);
}

#[test]
fn a_club_action_takes_from_another_showroom() {
    // Seat 0 wins a club trick: seats 1 and 2 both have crystals, so it chooses.
    let mut s = trick(
        3,
        Config::default(),
        vec![
            vec![c(C, 9), c(H, 1)],
            vec![c(C, 2), c(C, 4)],
            vec![c(C, 3), c(H, 3)],
        ],
    );
    card(&mut s, 0, C, 9);
    card(&mut s, 1, C, 2);
    card(&mut s, 2, C, 3);
    assert_eq!(Diamonds::pending(&s).0, vec![Seat(0)]);
    assert_eq!(
        Diamonds::legal_actions(&s, Seat(0)),
        vec![Action::Steal(Seat(1)), Action::Steal(Seat(2))]
    );
    play(&mut s, 0, Action::Steal(Seat(2)));
    assert_eq!(s.showroom, vec![4, 3, 2]);
    assert_eq!(s.recent.last().unwrap().effect, Effect::Stole(Seat(2)));
    // Only one Showroom left with crystals: no choice.
    s.showroom = vec![0, 0, 1];
    card(&mut s, 0, H, 1);
    card(&mut s, 1, C, 4);
    assert_eq!(
        s.showroom,
        vec![0, 1, 0],
        "seat 1's discard took seat 2's crystal"
    );
}

#[test]
fn a_spade_action_with_an_empty_showroom_does_nothing() {
    let mut s = trick(
        2,
        Config::default(),
        vec![vec![c(H, 9), c(H, 8)], vec![c(S, 1), c(S, 2)]],
    );
    s.showroom = vec![3, 0];
    card(&mut s, 0, H, 9);
    card(&mut s, 1, S, 1);
    assert_eq!((s.showroom[1], s.vault[1]), (0, 0));
    assert_eq!(s.recent.last().unwrap().effect, Effect::Nothing);
}

#[test]
fn the_end_of_round_majorities_and_the_players_without_tricks() {
    // Three one-card hands: seat 0 takes all the diamonds, seat 1 nothing.
    let mut s = trick(
        3,
        Config::default(),
        vec![vec![c(D, 9)], vec![c(H, 1)], vec![c(D, 2)]],
    );
    let round = s.round;
    card(&mut s, 0, D, 9);
    card(&mut s, 1, H, 1);
    card(&mut s, 2, D, 2);
    assert_eq!(s.round, round + 1);
    // Seat 0: trick (♦) + ♦ majority; ♥ majority too (one heart, alone).
    // Seat 1: discard ♥ + two ♦ for no trick. Seat 2: two ♦ for no trick.
    assert_eq!(s.vault, vec![2, 2, 2]);
    assert_eq!(s.showroom, vec![4, 4, 3]);
    let causes: Vec<Cause> = s.recent.iter().map(|a| a.cause).collect();
    assert!(causes.contains(&Cause::Majority) && causes.contains(&Cause::NoTrick));
}

#[test]
fn a_tied_majority_gives_nothing() {
    // Seats 0 and 1 take three spades each; seat 2 takes nothing.
    let mut s = trick(
        3,
        Config::default(),
        vec![
            vec![c(S, 9), c(S, 1)],
            vec![c(S, 2), c(S, 10)],
            vec![c(S, 3), c(S, 4)],
        ],
    );
    card(&mut s, 0, S, 9);
    card(&mut s, 1, S, 2);
    card(&mut s, 2, S, 3);
    card(&mut s, 0, S, 1);
    card(&mut s, 1, S, 10);
    card(&mut s, 2, S, 4);
    // One spade action per trick won; no majority; two ♦ for seat 2.
    assert_eq!(s.showroom, vec![2, 2, 3]);
    assert_eq!(s.vault, vec![1, 1, 2]);
    assert!(s.recent.iter().all(|a| a.cause != Cause::Majority));
}

#[test]
fn the_score_doubles_the_vault_and_ties_go_to_the_vault() {
    let mut s = Diamonds::new(&Config::default(), 2, 1);
    s.vault = vec![21, 20];
    s.showroom = vec![5, 7];
    assert_eq!(s.score(0), 47);
    assert_eq!(s.score(1), 47);
    s.phase = Phase::Over;
    assert_eq!(Diamonds::outcome(&s), Some(Outcome::Ranked(vec![0, 1])));
}

#[test]
fn the_vault_is_secret() {
    let mut s = Diamonds::new(&Config::default(), 3, 1);
    s.vault = vec![4, 5, 6];
    let view = serde_json::to_value(Diamonds::view(&s, Viewer::Seat(Seat(1)))).unwrap();
    assert_eq!(view["teams"][1]["vault"], 5);
    assert_eq!(view["teams"][0]["vault"], serde_json::Value::Null);
    assert_eq!(view["teams"][0]["showroom"], 3);
    assert!(!view.to_string().contains("seed"));
    assert_eq!(view["hand"].as_array().unwrap().len(), 10);
}
