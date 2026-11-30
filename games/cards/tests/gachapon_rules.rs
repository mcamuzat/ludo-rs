use cards::gachapon::testing::{t, table};
use cards::gachapon::{
    hand_size, set_points, starting_money, toy, toys, Action, Card, Config, Gachapon, Phase, State,
    ROUNDS,
};
use ludo_core::{Game, Outcome, Seat, Viewer};

fn play(s: &mut State, seat: u8, card: Card) {
    Gachapon::apply(s, Seat(seat), &Action::Play { card }).unwrap();
}

fn act(s: &mut State, seat: u8, a: Action) {
    Gachapon::apply(s, Seat(seat), &a).unwrap();
}

#[test]
fn the_deck_chart_is_a_latin_square() {
    // [G] First row (red) from ¥800: boar, frog, moai, cat, motorbike, ghost, robot.
    assert_eq!(toy(0, 6), 0);
    assert_eq!(toy(0, 5), 1);
    assert_eq!(toy(0, 0), 6);
    // Green, ¥800: the robot; grey, ¥200: the boar.
    assert_eq!(toy(1, 6), 6);
    assert_eq!(toy(6, 0), 0);
    for x in 0..7 {
        let mut by_suit: Vec<u8> = (0..7).map(|r| toy(x, r)).collect();
        let mut by_rank: Vec<u8> = (0..7).map(|s| toy(s, x)).collect();
        by_suit.sort();
        by_rank.sort();
        assert_eq!(by_suit, (0..7).collect::<Vec<_>>());
        assert_eq!(by_rank, (0..7).collect::<Vec<_>>());
    }
}

#[test]
fn the_deal_follows_the_rules() {
    for players in 2..=4u8 {
        let s = Gachapon::new(&Config::default(), players, 3);
        let n = usize::from(players);
        assert!(s.hands.iter().all(|h| h.len() == hand_size(players)));
        assert_eq!(s.money, vec![starting_money(players); n]);
        let mut all: Vec<Card> = s.hands.concat();
        all.extend(s.piles.concat());
        all.extend(&s.deck);
        assert_eq!(all.len(), 50);
        assert_eq!(all.iter().filter(|&&c| c == Card::Refund).count(), 1);
        all.retain(|&c| c != Card::Refund);
        all.sort();
        let mut pack = toys();
        pack.sort();
        assert_eq!(all, pack);
        if players == 2 {
            assert!(s.piles.iter().all(|p| p.len() == 10));
            assert_eq!(s.deck.len(), 10);
        }
    }
    assert_eq!(starting_money(2), 80);
    assert_eq!(starting_money(4), 50);
    assert_eq!(hand_size(3), 12);
}

#[test]
fn players_follow_any_colour_already_played() {
    let mut s = table(
        4,
        vec![
            vec![t(0, 500)],
            vec![t(1, 300), t(2, 800)],
            vec![t(1, 200), t(0, 700), t(3, 400)],
            vec![t(4, 200)],
        ],
        vec![],
        0,
    );
    play(&mut s, 0, t(0, 500));
    // Seat 1 has no colour 0: anything.
    assert_eq!(Gachapon::legal_actions(&s, Seat(1)).len(), 2);
    play(&mut s, 1, t(1, 300));
    // Seat 2 must play colour 0 or 1.
    let legal = Gachapon::legal_actions(&s, Seat(2));
    assert_eq!(legal.len(), 2);
    assert!(!legal.contains(&Action::Play { card: t(3, 400) }));
}

#[test]
fn the_most_represented_colour_wins_then_rank_then_the_later_card() {
    let trick = [
        (Seat(0), t(0, 800)),
        (Seat(1), t(1, 300)),
        (Seat(2), t(1, 200)),
        (Seat(3), t(2, 700)),
    ];
    assert_eq!(State::trick_order(&trick)[0], (Seat(1), t(1, 300)));
    // A tie for the most represented colour: the higher rank.
    let trick = [
        (Seat(0), t(0, 300)),
        (Seat(1), t(1, 600)),
        (Seat(2), t(2, 500)),
    ];
    assert_eq!(State::trick_order(&trick)[0].0, Seat(1));
    // Still tied: the later card.
    let trick = [(Seat(0), t(0, 600)), (Seat(1), t(1, 600))];
    assert_eq!(State::trick_order(&trick)[0].0, Seat(1));
}

#[test]
fn the_winner_must_buy_one_card_and_may_buy_more_and_the_top() {
    let mut s = table(
        3,
        vec![
            vec![t(0, 500), t(0, 200)],
            vec![t(0, 300), t(1, 200)],
            vec![t(2, 800), t(2, 200)],
        ],
        vec![t(5, 400)],
        0,
    );
    play(&mut s, 0, t(0, 500));
    play(&mut s, 1, t(0, 300));
    play(&mut s, 2, t(2, 800));
    assert!(matches!(s.phase, Phase::Buy { .. }));
    assert_eq!(s.turn, Some(Seat(0)));
    assert!(!Gachapon::legal_actions(&s, Seat(0)).contains(&Action::Done));
    assert!(Gachapon::apply(&mut s, Seat(0), &Action::Done).is_err());
    act(&mut s, 0, Action::Buy { card: t(2, 800) });
    act(&mut s, 0, Action::BuyTop);
    assert!(!Gachapon::legal_actions(&s, Seat(0)).contains(&Action::BuyTop));
    act(&mut s, 0, Action::Done);
    assert_eq!(s.money[0], 50 - 8 - 5);
    assert_eq!(s.collections[0], vec![t(2, 800), t(5, 400)]);
    // The winner leads the next trick.
    assert_eq!(s.phase, Phase::Play);
    assert_eq!(s.turn, Some(Seat(0)));
}

#[test]
fn a_winner_who_cannot_pay_passes_the_win_down() {
    let mut s = table(
        3,
        vec![
            vec![t(0, 800), t(0, 200)],
            vec![t(0, 700), t(1, 200)],
            vec![t(2, 800), t(2, 200)],
        ],
        vec![],
        0,
    );
    s.money[0] = 3; // ¥300: cannot buy ¥700 or more.
    play(&mut s, 0, t(0, 800));
    play(&mut s, 1, t(0, 700));
    play(&mut s, 2, t(2, 800));
    assert_eq!(s.turn, Some(Seat(1)));
    assert_eq!(s.last_trick.as_ref().unwrap().buyer, Some(Seat(1)));
}

#[test]
fn a_broke_player_is_out_and_the_last_one_buys_from_its_hand() {
    let mut s = table(
        2,
        vec![
            vec![t(0, 800), t(0, 600), t(3, 200)],
            vec![t(0, 200), t(1, 300), t(5, 200)],
        ],
        vec![t(4, 400)],
        0,
    );
    s.money = vec![9, 20];
    play(&mut s, 0, t(0, 800));
    play(&mut s, 1, t(0, 200));
    play(&mut s, 0, t(0, 600));
    play(&mut s, 1, t(1, 300));
    assert_eq!(s.turn, Some(Seat(0)));
    act(&mut s, 0, Action::Buy { card: t(0, 800) });
    act(&mut s, 0, Action::Done);
    // ¥100 left: out; seat 1 is the only one left and buys from its hand.
    assert!(!s.active[0]);
    assert!(s.hands[0].is_empty());
    assert_eq!(
        s.phase,
        Phase::Buy {
            last: true,
            bought: 0,
            top: false
        }
    );
    assert_eq!(s.turn, Some(Seat(1)));
    assert!(Gachapon::legal_actions(&s, Seat(1)).contains(&Action::Done));
    act(&mut s, 1, Action::Buy { card: t(5, 200) });
    act(&mut s, 1, Action::Done);
    // The round is scored and the next one dealt.
    assert_eq!(s.round, 1);
    assert_eq!(s.history[0][0].sets, 1);
    assert_eq!(s.history[0][1].money, (20 - 2) / 2);
}

#[test]
fn two_players_alternate_the_lead_and_draw_two_each() {
    let mut s = Gachapon::new(&Config::default(), 2, 11);
    assert_eq!(s.turn, Some(Seat(0)));
    for _ in 0..4 {
        let seat = s.turn.unwrap();
        let a = Gachapon::legal_actions(&s, seat)[0];
        Gachapon::apply(&mut s, seat, &a).unwrap();
    }
    let buyer = s.turn.unwrap();
    let a = Gachapon::legal_actions(&s, buyer)[0];
    Gachapon::apply(&mut s, buyer, &a).unwrap();
    Gachapon::apply(&mut s, buyer, &Action::Done).unwrap();
    assert_eq!(s.turn, Some(Seat(1)), "the lead alternates");
    assert!(s.hands.iter().all(|h| h.len() == 10));
    assert!(s.piles.iter().all(|p| p.len() == 8));
}

#[test]
fn the_refund_card_trades_a_toy_for_its_price() {
    let mut s = table(
        3,
        vec![
            vec![t(0, 500), t(0, 200)],
            vec![t(0, 300), t(1, 200)],
            vec![t(2, 800), t(2, 200)],
        ],
        vec![Card::Refund],
        0,
    );
    play(&mut s, 0, t(0, 500));
    play(&mut s, 1, t(0, 300));
    play(&mut s, 2, t(2, 800));
    act(&mut s, 0, Action::Buy { card: t(0, 300) });
    act(&mut s, 0, Action::BuyTop);
    assert!(s.refund[0]);
    act(&mut s, 0, Action::Refund { card: t(0, 300) });
    assert!(!s.refund[0]);
    assert!(s.collections[0].is_empty());
    assert_eq!(s.money[0], 50 - 3 - 5 + 3);
}

#[test]
fn round_scoring_counts_sets_money_and_thrift() {
    // Boar: red ¥800, green ¥700.
    assert_eq!(set_points(&[t(0, 800), t(1, 700), t(0, 200)]), 4 + 1);
    let mut s = table(3, vec![vec![], vec![], vec![]], vec![], 0);
    s.collections[0] = vec![t(0, 800), t(1, 700)];
    s.spent = vec![true, false, true];
    s.money = vec![35, 50, 1];
    // Ends the round: nobody has cards.
    s.phase = Phase::Buy {
        last: true,
        bought: 0,
        top: false,
    };
    act(&mut s, 0, Action::Done);
    let r = &s.history[0];
    assert_eq!((r[0].sets, r[0].money, r[0].bonus), (4, 17, 0));
    assert_eq!((r[1].sets, r[1].money, r[1].bonus), (0, 25, 5));
    assert_eq!(r[2].total, 0);
    // The most points lead the next round.
    assert_eq!(s.turn, Some(Seat(1)));
}

#[test]
fn the_game_lasts_three_rounds() {
    for players in 2..=4u8 {
        for seed in 0..5 {
            let mut s = Gachapon::new(&Config::default(), players, seed);
            let mut steps = 0;
            while let Some(seat) = s.turn {
                let a = Gachapon::timeout_action(&s, seat).unwrap();
                Gachapon::apply(&mut s, seat, &a).unwrap();
                steps += 1;
                assert!(steps < 5000);
            }
            assert_eq!(s.history.len(), usize::from(ROUNDS));
            assert!(matches!(Gachapon::outcome(&s), Some(Outcome::Ranked(_))));
        }
    }
}

#[test]
fn the_view_hides_hands_deck_and_piles() {
    let s = Gachapon::new(&Config::default(), 2, 3);
    let v = Gachapon::view(&s, Viewer::Seat(Seat(0)));
    assert_eq!(v.hand, s.hands[0]);
    let text = serde_json::to_string(&v).unwrap();
    assert!(!text.contains("seed"));
    assert!(!text.contains("Refund"));
    assert_eq!(v.pile_counts, vec![10, 10]);
}

#[test]
fn the_top_card_cannot_leave_the_winner_unable_to_buy_from_the_trick() {
    let mut s = table(
        3,
        vec![
            vec![t(0, 500), t(0, 200)],
            vec![t(0, 300), t(1, 200)],
            vec![t(2, 800), t(2, 200)],
        ],
        vec![t(5, 400)],
        0,
    );
    s.money[0] = 7;
    play(&mut s, 0, t(0, 500));
    play(&mut s, 1, t(0, 300));
    play(&mut s, 2, t(2, 800));
    // ¥700: the top (¥500) would leave less than the cheapest card (¥300).
    assert!(!Gachapon::legal_actions(&s, Seat(0)).contains(&Action::BuyTop));
    act(&mut s, 0, Action::Buy { card: t(0, 300) });
    assert!(!Gachapon::legal_actions(&s, Seat(0)).contains(&Action::BuyTop));
    s.money[0] = 5;
    assert!(Gachapon::legal_actions(&s, Seat(0)).contains(&Action::BuyTop));
}
