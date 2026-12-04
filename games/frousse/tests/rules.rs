use frousse::testing::{m, t, with_piles};
use frousse::{full_deck, Action, Card, Config, Fate, Frousse, State};
use ludo_core::{Game, Outcome, Seat, Viewer};

fn play(s: &mut State, seat: u8, a: Action) {
    Frousse::apply(s, Seat(seat), &a).unwrap_or_else(|e| panic!("{a:?}: {e}"));
}

#[test]
fn the_deck_has_36_cards_of_three_levels() {
    let deck = full_deck();
    assert_eq!(deck.len(), 36);
    let monsters: Vec<u8> = deck
        .iter()
        .filter(|c| c.is_monster())
        .map(|c| c.stars)
        .collect();
    assert_eq!(monsters.iter().filter(|&&s| s == 1).count(), 2);
    assert_eq!(monsters.iter().filter(|&&s| s == 2).count(), 3);
    assert_eq!(monsters.iter().filter(|&&s| s == 3).count(), 4);
    for (stars, lo, hi) in [(1, 1, 3), (2, 3, 5), (3, 5, 7)] {
        let points: Vec<u8> = deck
            .iter()
            .filter(|c| !c.is_monster() && c.stars == stars)
            .map(|c| c.points)
            .collect();
        assert_eq!(points.len(), 9);
        assert!(points.iter().all(|&p| (lo..=hi).contains(&p)));
        assert_eq!(
            points.iter().map(|&p| u32::from(p)).sum::<u32>(),
            9 * u32::from(lo + 1)
        );
    }
}

#[test]
fn a_new_game_splits_the_deck_in_two_piles() {
    let s = Frousse::new(&Config::default(), 4, 3);
    assert_eq!(s.piles[0].len() + s.piles[1].len(), 36);
    assert_eq!(s.piles[0].len(), 18);
    assert_eq!(s.turn, 0);
}

#[test]
fn a_treasure_goes_to_the_hand_and_the_turn_passes() {
    let mut s = with_piles(3, &[t(4)], &[t(6)]);
    play(&mut s, 0, Action::Draw(1));
    assert_eq!(s.hands[0], vec![t(6)]);
    assert_eq!(s.turn, 1);
    assert!(Frousse::apply(&mut s, Seat(0), &Action::Draw(0)).is_err());
}

#[test]
fn an_empty_pile_cannot_be_drawn() {
    let mut s = with_piles(2, &[t(4)], &[]);
    assert_eq!(
        Frousse::legal_actions(&s, Seat(0)),
        vec![Action::Draw(0), Action::Leave]
    );
    let before = s.clone();
    assert!(Frousse::apply(&mut s, Seat(0), &Action::Draw(1)).is_err());
    assert_eq!(s, before);
}

#[test]
fn players_who_left_are_skipped_and_the_last_out_starts_next() {
    let mut s = with_piles(3, &[t(1), t(2), t(3), t(4)], &[t(5), t(6), t(7)]);
    play(&mut s, 0, Action::Draw(0)); // 4
    play(&mut s, 1, Action::Leave);
    play(&mut s, 2, Action::Draw(1)); // 7
    assert_eq!(s.turn, 0);
    play(&mut s, 0, Action::Leave);
    assert_eq!(s.turn, 2);
    play(&mut s, 2, Action::Draw(1)); // 6
    assert_eq!(s.turn, 2, "alone inside, seat 2 plays again");
    play(&mut s, 2, Action::Leave);
    assert_eq!(s.journey, 1);
    assert_eq!(s.turn, 2, "the last to leave starts");
    assert_eq!(s.safe[0], vec![t(4)]);
    assert_eq!(s.safe[2], vec![t(7), t(6)]);
    assert!(s.hands.iter().all(Vec::is_empty));
    assert!(s.inside.iter().all(|&x| x));
    assert_eq!(s.piles[0].len() + s.piles[1].len(), 4);
}

#[test]
fn the_third_monster_ends_the_journey() {
    // Seat 1 left with its 5; seat 2 holds 7 and 2; seat 0 reveals the third monster.
    let mut s = with_piles(3, &[m(3), t(1), m(1), t(2), t(7)], &[m(2), t(5), t(4)]);
    play(&mut s, 0, Action::Draw(1)); // 4
    play(&mut s, 1, Action::Draw(1)); // 5
    play(&mut s, 2, Action::Draw(0)); // 7
    play(&mut s, 0, Action::Draw(1)); // monster 1
    assert_eq!(s.monsters, vec![m(2)]);
    play(&mut s, 1, Action::Leave);
    play(&mut s, 2, Action::Draw(0)); // 2
    play(&mut s, 0, Action::Draw(0)); // monster 2
    play(&mut s, 2, Action::Draw(0)); // 1
    play(&mut s, 0, Action::Draw(0)); // monster 3
    assert_eq!(s.journey, 1);
    let j = &s.history[0];
    assert_eq!(j.fates, vec![Fate::Ambushed, Fate::Home, Fate::Fled]);
    assert_eq!(j.gains, vec![vec![], vec![t(5)], vec![t(7)]]);
    assert_eq!(s.banished.len(), 3);
    assert_eq!(s.turn, 0, "the revealer starts the next journey");
    // Seat 0's 4 and seat 2's 2 and 1 go back into the piles.
    let mut rest: Vec<Card> = s.piles.iter().flatten().copied().collect();
    rest.sort();
    let mut expected = vec![t(4), t(2), t(1)];
    expected.sort();
    assert_eq!(rest, expected);
}

#[test]
fn both_cards_only_when_both_tops_show_one_star() {
    let mut s = with_piles(2, &[t(3)], &[t(4)]);
    assert!(!Frousse::legal_actions(&s, Seat(0)).contains(&Action::DrawBoth(0)));
    assert!(Frousse::apply(&mut s, Seat(0), &Action::DrawBoth(0)).is_err());
    let mut s = with_piles(2, &[t(3)], &[t(1)]);
    play(&mut s, 0, Action::DrawBoth(1));
    assert_eq!(s.hands[0], vec![t(1), t(3)]);
    assert_eq!(s.turn, 1);
}

#[test]
fn a_monster_first_stops_the_double_draw() {
    let mut s = with_piles(2, &[t(2), m(1)], &[t(4), t(1)]);
    play(&mut s, 0, Action::DrawBoth(0));
    assert_eq!(s.monsters, vec![m(1)]);
    assert!(s.hands[0].is_empty());
    assert_eq!(s.piles[1].len(), 2);
    assert_eq!(s.turn, 1);
}

#[test]
fn the_second_card_of_a_double_draw_can_be_the_third_monster() {
    let mut s = with_piles(2, &[t(2)], &[m(1)]);
    s.monsters = vec![m(2), m(3)];
    play(&mut s, 0, Action::DrawBoth(0));
    assert_eq!(s.history[0].fates[0], Fate::Ambushed);
    assert!(s.safe[0].is_empty());
}

#[test]
fn others_see_the_stars_of_a_treasure_but_not_its_points() {
    let mut s = with_piles(2, &[t(4)], &[t(6)]);
    play(&mut s, 0, Action::Draw(1));
    let mine = serde_json::to_value(Frousse::view(&s, Viewer::Seat(Seat(0)))).unwrap();
    let theirs = serde_json::to_value(Frousse::view(&s, Viewer::Seat(Seat(1)))).unwrap();
    assert_eq!(mine["seats"][0]["hand"][0]["points"], 6);
    assert_eq!(
        theirs["seats"][0]["hand"][0]["points"],
        serde_json::Value::Null
    );
    assert_eq!(theirs["seats"][0]["hand"][0]["stars"], 3);
    assert_eq!(theirs["recent"][0]["Drew"]["card"]["stars"], 3);
    assert_eq!(theirs["piles"][0]["top"], 2);
}

#[test]
fn ties_break_on_three_then_two_star_treasures() {
    let mut s = with_piles(3, &[], &[]);
    s.journey = 3;
    s.safe = vec![
        vec![t(5), t(5)],                 // 10: two 2-stars
        vec![Card::treasure(3, 5), t(5)], // 10: one 3-star
        vec![t(7), t(1), t(1), t(1)],     // 10: one 3-star, three 1-stars
    ];
    assert_eq!(Frousse::outcome(&s), Some(Outcome::Ranked(vec![2, 0, 1])));
    s.safe[2] = vec![Card::treasure(3, 5), t(5)];
    assert_eq!(Frousse::outcome(&s), Some(Outcome::Ranked(vec![2, 0, 0])));
}

#[test]
fn a_whole_game_takes_three_journeys() {
    let mut s = Frousse::new(&Config::default(), 2, 11);
    let mut steps = 0;
    while !s.over() {
        let seat = s.turn;
        let a = if s.hands[usize::from(seat)].len() >= 2 {
            Action::Leave
        } else {
            Frousse::legal_actions(&s, Seat(seat))[0]
        };
        play(&mut s, seat, a);
        steps += 1;
        assert!(steps < 500);
    }
    assert_eq!(s.history.len(), 3);
    assert!(s.banished.len() <= 9);
    assert!(Frousse::pending(&s).is_empty());
}

#[test]
fn the_table_keeps_the_last_six_events() {
    let mut s = with_piles(2, &[t(1); 10], &[t(2); 10]);
    for k in 0..8 {
        play(&mut s, k % 2, Action::Draw(0));
    }
    assert_eq!(s.recent.len(), frousse::RECENT);
}
