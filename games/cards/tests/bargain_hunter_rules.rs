use cards::bargain_hunter::testing::{c, cards, table};
use cards::bargain_hunter::{
    deck, min_trash, rounds, Action, BargainHunter, Card, Color, Config, Phase, State,
};
use ludo_core::{Game, Outcome, Seat, Viewer};

fn act(s: &mut State, seat: u8, a: Action) {
    BargainHunter::apply(s, Seat(seat), &a).unwrap_or_else(|e| panic!("{a:?}: {e}"));
}

fn play(s: &mut State, seat: u8, name: &str) {
    let card = c(name);
    let (trump, higher) = s.declarations(card)[0];
    act(
        s,
        seat,
        Action::Play {
            card,
            trump,
            higher,
        },
    );
}

fn play_decl(s: &mut State, seat: u8, name: &str, trump: Option<bool>, higher: Option<bool>) {
    act(
        s,
        seat,
        Action::Play {
            card: c(name),
            trump,
            higher,
        },
    );
}

fn total(s: &State) -> usize {
    s.hands.iter().map(Vec::len).sum::<usize>()
        + s.stock.len()
        + s.trash.len()
        + s.bargain.iter().map(Vec::len).sum::<usize>()
        + s.junk.iter().map(Vec::len).sum::<usize>()
        + s.trick.len()
}

#[test]
fn the_deck_has_two_of_each_item_and_two_offers() {
    let d = deck();
    assert_eq!(d.len(), 110);
    assert_eq!(d.iter().filter(|x| **x == Card::Offer).count(), 2);
    assert_eq!(d.iter().filter(|x| **x == c("r5")).count(), 2);
    assert_eq!((rounds(3), rounds(4)), (6, 4));
    assert_eq!((min_trash(3), min_trash(4)), (3, 2));
}

#[test]
fn the_deal_gives_eight_cards_and_the_bargain_comes_first() {
    let mut s = BargainHunter::new(&Config::default(), 3, 5);
    assert!(s.hands.iter().all(|h| h.len() == 8));
    assert_eq!(s.stock.len(), 110 - 24);
    assert_eq!(s.phase, Phase::Bargain);
    // ❓ The last seat deals: seat 0 chooses first, then 1, then 2.
    assert_eq!(BargainHunter::pending(&s).0, vec![Seat(0)]);
    let first = s.hands[0][0];
    if first == Card::Offer {
        assert!(BargainHunter::apply(&mut s, Seat(0), &Action::Bargain(first)).is_err());
    }
    assert!(BargainHunter::apply(&mut s, Seat(1), &Action::Bargain(c("r1"))).is_err());
    for seat in 0..3u8 {
        let item = *s.hands[seat as usize]
            .iter()
            .find(|x| **x != Card::Offer)
            .unwrap();
        act(&mut s, seat, Action::Bargain(item));
    }
    // The first round has seven tricks; seat 0 leads.
    assert_eq!(s.phase, Phase::Trick);
    assert!(s.hands.iter().all(|h| h.len() == 7));
    assert_eq!(BargainHunter::pending(&s).0, vec![Seat(0)]);
    assert_eq!(total(&s), 110);
}

#[test]
fn the_color_led_must_be_followed_but_an_offer_is_always_allowed() {
    let mut s = table(3, &["r5 g2", "r1 O b3", "b9 y1"], &["r1", "r1", "r1"], 0);
    play(&mut s, 0, "r5");
    let moves = BargainHunter::legal_actions(&s, Seat(1));
    let cards_played: Vec<Card> = moves
        .iter()
        .map(|a| match a {
            Action::Play { card, .. } => *card,
            _ => panic!(),
        })
        .collect();
    assert_eq!(cards_played, vec![c("r1"), Card::Offer]);
    assert!(BargainHunter::apply(
        &mut s,
        Seat(1),
        &Action::Play {
            card: c("b3"),
            trump: Some(false),
            higher: None
        }
    )
    .is_err());
    // Seat 2 has no red: anything goes, with a trump declaration.
    play(&mut s, 1, "r1");
    assert_eq!(BargainHunter::legal_actions(&s, Seat(2)).len(), 4);
}

#[test]
fn a_card_of_another_color_declares_the_trump_once_per_trick() {
    let mut s = table(
        4,
        &["r5 g2", "b3 y2", "y9 v1", "x7 x2"],
        &["r1", "r1", "r1", "r1"],
        0,
    );
    play(&mut s, 0, "r5");
    // A declaration is required...
    assert!(BargainHunter::apply(
        &mut s,
        Seat(1),
        &Action::Play {
            card: c("b3"),
            trump: None,
            higher: None
        }
    )
    .is_err());
    // ... and refused where it is not asked (a card of the color led).
    assert!(BargainHunter::apply(
        &mut s,
        Seat(0),
        &Action::Play {
            card: c("g2"),
            trump: Some(true),
            higher: None
        }
    )
    .is_err());
    play_decl(&mut s, 1, "b3", Some(false), None);
    assert_eq!(s.trump, None);
    // Not trump yet: the next one may still make a color trump, even one
    // already played.
    play_decl(&mut s, 2, "y9", Some(true), None);
    assert_eq!(s.trump, Some(Color::Yellow));
    // A trump is declared: nothing to say for seat 3.
    assert!(BargainHunter::apply(
        &mut s,
        Seat(3),
        &Action::Play {
            card: c("x7"),
            trump: Some(false),
            higher: None
        }
    )
    .is_err());
    play(&mut s, 3, "x7");
    // The trump wins; the trump does not carry over.
    assert_eq!(s.leader, Seat(2));
    assert_eq!(s.trump, None);
    assert_eq!(s.lead, None);
}

#[test]
fn a_color_played_earlier_can_become_trump() {
    let mut s = table(
        4,
        &["r5 g2", "b3 y2", "b9 v1", "x7 x2"],
        &["r1", "r1", "r1", "r1"],
        0,
    );
    play(&mut s, 0, "r5");
    play_decl(&mut s, 1, "b3", Some(false), None);
    play_decl(&mut s, 2, "b9", Some(true), None);
    play(&mut s, 3, "x7");
    // Both blue cards are trump: the 9 wins.
    assert_eq!(s.last_trick.as_ref().unwrap().winner, Seat(2));
    assert_eq!(s.last_trick.as_ref().unwrap().trump, Some(Color::Blue));
}

#[test]
fn the_highest_card_of_the_color_led_wins_without_trump() {
    let mut s = table(3, &["r5 g2", "r7 g1", "b9 y1"], &["r1", "r1", "r1"], 0);
    play(&mut s, 0, "r5");
    play(&mut s, 1, "r7");
    play_decl(&mut s, 2, "b9", Some(false), None);
    assert_eq!(s.last_trick.as_ref().unwrap().winner, Seat(1));
    assert_eq!(s.leader, Seat(1));
}

#[test]
fn a_twin_card_declares_whether_it_is_higher_or_lower() {
    let mut s = table(3, &["r5 g2", "r5 g1", "r2 y1"], &["r1", "r1", "r1"], 0);
    play(&mut s, 0, "r5");
    let moves = BargainHunter::legal_actions(&s, Seat(1));
    assert_eq!(moves.len(), 2);
    assert!(BargainHunter::apply(
        &mut s,
        Seat(1),
        &Action::Play {
            card: c("r5"),
            trump: None,
            higher: None
        }
    )
    .is_err());
    play_decl(&mut s, 1, "r5", None, Some(false));
    play(&mut s, 2, "r2");
    assert_eq!(s.last_trick.as_ref().unwrap().winner, Seat(0));

    let mut s = table(3, &["r5 g2", "r5 g1", "r2 y1"], &["r1", "r1", "r1"], 0);
    play(&mut s, 0, "r5");
    play_decl(&mut s, 1, "r5", None, Some(true));
    play(&mut s, 2, "r2");
    assert_eq!(s.last_trick.as_ref().unwrap().winner, Seat(1));
}

#[test]
fn an_offer_beats_everything_and_the_second_one_beats_the_first() {
    let mut s = table(
        4,
        &["y4 g2", "b9 g1", "O g3", "O g4"],
        &["r1", "r1", "r1", "r1"],
        0,
    );
    play(&mut s, 0, "y4");
    // No yellow: seat 1 plays another color without being trump.
    play_decl(&mut s, 1, "b9", Some(true), None);
    play(&mut s, 2, "O");
    assert_eq!(s.winning(), Some(Seat(2)));
    play(&mut s, 3, "O");
    assert_eq!(s.last_trick.as_ref().unwrap().winner, Seat(3));
}

#[test]
fn an_offer_may_lead_and_the_next_item_gives_the_color() {
    let mut s = table(3, &["O g2", "r4 g1", "r9 g3"], &["r1", "r1", "r1"], 0);
    play(&mut s, 0, "O");
    assert_eq!(s.lead, None);
    // Seat 1 has red and green and may play either: it gives the color.
    assert_eq!(BargainHunter::legal_actions(&s, Seat(1)).len(), 2);
    play(&mut s, 1, "r4");
    assert_eq!(s.lead, Some(Color::Red));
    // Seat 2 must follow red now.
    assert_eq!(BargainHunter::legal_actions(&s, Seat(2)).len(), 1);
    play(&mut s, 2, "r9");
    assert_eq!(s.last_trick.as_ref().unwrap().winner, Seat(0));
}

#[test]
fn the_winner_keeps_the_cards_of_its_item_and_the_rest_is_junk() {
    // Seat 1 hunts 7s and wins with a red 7 (the twin declared lower).
    let mut s = table(3, &["r5 g2", "r7 g1", "r7 y1"], &["r1", "g7", "r6"], 0);
    play(&mut s, 0, "r5");
    play(&mut s, 1, "r7");
    play_decl(&mut s, 2, "r7", None, Some(false));
    let t = s.last_trick.as_ref().unwrap();
    assert_eq!(t.winner, Seat(1));
    assert_eq!(t.kept, 2);
    assert_eq!(s.bargain[1], cards("g7 r7 r7"));
    assert_eq!(s.junk[1], cards("r5"));
    assert_eq!(s.score(Seat(1)), 3 - 1);
    // Only the card on top counts: a new item changes what is kept.
    assert_eq!(s.item(Seat(1)), Some(7));
}

#[test]
fn tricks_end_in_a_spring_cleaning_that_starts_with_the_winner() {
    let mut s = table(3, &["r5", "r7", "r2"], &["r1", "g7", "r6"], 0);
    play(&mut s, 0, "r5");
    play(&mut s, 1, "r7");
    play(&mut s, 2, "r2");
    assert_eq!(s.phase, Phase::Cleaning);
    assert_eq!(BargainHunter::pending(&s).0, vec![Seat(1)]);
    assert_eq!(s.junk[1], cards("r5 r2"));
    // Seat 1 hunts 7: a 7 went to the Bargain Pile (a 7 of red).
    assert_eq!(s.bargain[1], cards("g7 r7"));
}

fn cleaning(players: u8, junk: &[&str]) -> State {
    let mut s = table(
        players,
        &vec![""; players as usize],
        &vec!["r1"; players as usize],
        0,
    );
    s.junk = junk.iter().map(|j| cards(j)).collect();
    s.phase = Phase::Cleaning;
    s.clean_start = Seat(0);
    s.clean_step = 0;
    s.clean_passes = 1;
    s
}

#[test]
fn spring_cleaning_trashes_the_minimum_and_keeps_the_rest() {
    // Three players: three cards go to the trash, the other two score.
    let mut s = cleaning(3, &["r3 g3 b3 y3 v3 r8 r9", "x1", "x2"]);
    assert_eq!(s.score(Seat(0)), 1 - 7);
    act(&mut s, 0, Action::Clean(3));
    assert_eq!(s.trash.len(), 3);
    assert_eq!(s.bargain[0].len(), 3);
    assert_eq!(s.junk[0], cards("r8 r9"));
    // The new item is hunted: the top card is a 3.
    assert_eq!(s.item(Seat(0)), Some(3));
    assert_eq!(s.score(Seat(0)), 3 - 2);
    assert_eq!(s.recent.last().unwrap().added, 2);
}

#[test]
fn spring_cleaning_below_the_minimum_trashes_all_and_keeps_the_item() {
    let mut s = cleaning(4, &["r3 g3", "x1", "x2", "x4"]);
    act(&mut s, 0, Action::Clean(3));
    assert_eq!(s.trash.len(), 2);
    assert_eq!(s.bargain[0].len(), 1);
    assert_eq!(s.item(Seat(0)), Some(1));
    // Exactly the minimum: the item does not change either (❓).
    let mut s = cleaning(3, &["r3 g3 b3", "x1", "x2"]);
    act(&mut s, 0, Action::Clean(3));
    assert_eq!(s.bargain[0].len(), 1);
    assert_eq!(s.item(Seat(0)), Some(1));
    // Fewer: all of them.
    let mut s = cleaning(3, &["r3 g3", "x1", "x2"]);
    act(&mut s, 0, Action::Clean(3));
    assert_eq!((s.trash.len(), s.junk[0].len()), (2, 0));
}

#[test]
fn offers_stay_in_the_junk_pile_and_one_may_skip() {
    let mut s = cleaning(3, &["O r4", "x1", "x2"]);
    let moves = BargainHunter::legal_actions(&s, Seat(0));
    assert_eq!(moves, vec![Action::Skip, Action::Clean(4)]);
    assert!(BargainHunter::apply(&mut s, Seat(0), &Action::Clean(5)).is_err());
    act(&mut s, 0, Action::Skip);
    assert_eq!(s.junk[0].len(), 2);
    assert_eq!(BargainHunter::pending(&s).0, vec![Seat(1)]);
}

#[test]
fn the_next_round_deals_from_the_stock_with_the_trash_under_it() {
    let mut s = cleaning(3, &["r3 g3 b3 y3", "x1", "x2"]);
    s.stock = cards("r1 r2 r3");
    s.round = 0;
    s.dealer = Seat(2);
    for seat in 0..3u8 {
        act(&mut s, seat, Action::Skip);
    }
    assert_eq!(s.round, 1);
    assert_eq!(s.dealer, Seat(0));
    assert_eq!(s.phase, Phase::Trick);
    // Seat 1 leads (left of the dealer).
    assert_eq!(BargainHunter::pending(&s).0, vec![Seat(1)]);
    // Three cards in the stock: one each.
    assert!(s.hands.iter().all(|h| h.len() == 1));
    assert!(s.stock.is_empty());
}

#[test]
fn the_trash_is_shuffled_under_the_stock_when_dealing() {
    let mut s = cleaning(3, &["r3 g3 b3 y3", "x1", "x2"]);
    s.round = 0;
    s.dealer = Seat(2);
    s.stock = cards("r1 r2 r4 r5 r6 r7 r8 r9 g1");
    act(&mut s, 0, Action::Clean(3));
    for seat in 1..3u8 {
        act(&mut s, seat, Action::Skip);
    }
    // 9 cards of stock and 3 of trash: 12 cards, 4 each.
    assert_eq!(s.hands[0].len(), 4);
    assert_eq!(s.stock.len() + s.trash.len(), 0);
    // The top of the stock was dealt first: the trash is dealt last.
    let dealt: usize = s.hands.iter().map(Vec::len).sum();
    assert_eq!(dealt, 12);
}

#[test]
fn the_last_round_has_two_spring_cleanings_and_ends_the_game() {
    let mut s = cleaning(3, &["r3 g3 b3 y3 v3 r8 r8 r8 r8 r9", "x1 x1 x1 x1", "x2"]);
    s.final_round = true;
    s.clean_passes = 2;
    act(&mut s, 0, Action::Clean(3));
    act(&mut s, 1, Action::Skip);
    act(&mut s, 2, Action::Skip);
    assert_eq!(s.phase, Phase::Cleaning);
    // Second pass, same order: another item.
    assert_eq!(BargainHunter::pending(&s).0, vec![Seat(0)]);
    assert!(BargainHunter::apply(&mut s, Seat(0), &Action::Clean(3)).is_err());
    act(&mut s, 0, Action::Clean(8));
    act(&mut s, 1, Action::Clean(1));
    act(&mut s, 2, Action::Skip);
    assert_eq!(s.phase, Phase::Over);
    // Seat 0: bargain 1 + 2 (3s) + 1 (8s) = 4, junk 1: 3.
    assert_eq!(s.score(Seat(0)), 4 - 1);
    assert!(BargainHunter::legal_actions(&s, Seat(0)).is_empty());
}

#[test]
fn most_points_win_and_the_smallest_junk_pile_breaks_a_tie() {
    let mut s = cleaning(3, &["", "", ""]);
    s.phase = Phase::Over;
    // Seat 0: 4 - 2 = 2; seat 1: 3 - 1 = 2; seat 2: 1.
    s.bargain = vec![cards("r1 r1 r1 r1"), cards("r1 r1 r1"), cards("r1")];
    s.junk = vec![cards("r2 r2"), cards("r2"), Vec::new()];
    assert_eq!(
        BargainHunter::outcome(&s),
        Some(Outcome::Ranked(vec![1, 0, 2]))
    );
    // A tie in both: shared.
    s.junk = vec![cards("r2 r2"), cards("r2 r2"), Vec::new()];
    s.bargain = vec![cards("r1 r1 r1 r1"), cards("r1 r1 r1 r1"), cards("r1")];
    assert_eq!(
        BargainHunter::outcome(&s),
        Some(Outcome::Ranked(vec![0, 0, 2]))
    );
}

#[test]
fn a_view_hides_hands_and_other_junk_piles() {
    let mut s = table(3, &["r5 g2", "r7 g1", "r2 y1"], &["r1", "g7", "r6"], 0);
    s.junk = vec![cards("r2 r3"), cards("x4"), Vec::new()];
    let v = BargainHunter::view(&s, Viewer::Seat(Seat(0)));
    assert_eq!(v.hand, cards("r5 g2"));
    assert_eq!(v.my_junk, cards("r2 r3"));
    assert_eq!(v.junk_sizes, vec![2, 1, 0]);
    let json = serde_json::to_string(&BargainHunter::view(&s, Viewer::Seat(Seat(1)))).unwrap();
    assert!(!json.contains("seed"));
    let spectator = BargainHunter::view(&s, Viewer::Spectator);
    assert!(spectator.hand.is_empty() && spectator.my_junk.is_empty());
    assert_eq!(spectator.clean_options, vec![]);
}

#[test]
fn a_whole_game_keeps_all_110_cards_and_ends() {
    for players in 3..=4u8 {
        let mut s = BargainHunter::new(&Config::default(), players, 9);
        let mut steps = 0;
        while let Some(&seat) = BargainHunter::pending(&s).0.first() {
            let moves = BargainHunter::legal_actions(&s, seat);
            assert!(!moves.is_empty());
            // A varied but deterministic choice.
            let a = moves[(steps * 7 + 3) % moves.len()].clone();
            act(&mut s, seat.0, a);
            assert_eq!(total(&s), 110);
            steps += 1;
            assert!(steps < 5000);
        }
        assert_eq!(s.phase, Phase::Over);
        assert_eq!(s.round + 1, rounds(players));
    }
}
