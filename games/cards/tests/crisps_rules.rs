use cards::crisps::testing::{cards, table};
use cards::crisps::{
    combos, match_chance, pack, Action, Combo, Config, Crisps, Kind, Phase, State, C, HAND,
    SET_ASIDE, TARGET,
};
use ludo_core::{Game, Outcome, Seat, Viewer};

fn combo(kind: Kind, low: u8, len: u8) -> Combo {
    Combo { kind, low, len }
}

fn play(s: &mut State, seat: u8, kind: Kind, low: u8, len: u8) {
    Crisps::apply(
        s,
        Seat(seat),
        &Action::Play {
            combo: combo(kind, low, len),
        },
    )
    .unwrap();
}

#[test]
fn the_deal_follows_the_rules() {
    for seed in 0..30 {
        let s = Crisps::new(&Config::default(), 2, seed);
        assert!(s.hands.iter().all(|h| h.len() == HAND));
        assert_eq!(s.set_aside.len(), SET_ASIDE);
        assert!(s.face_up.is_some());
        assert_eq!(s.pile.len(), 40 - 2 * HAND - SET_ASIDE - 1);
        let mut all: Vec<u8> = s.hands.concat();
        all.extend(&s.pile);
        all.extend(&s.set_aside);
        all.push(s.face_up.unwrap());
        all.sort_unstable();
        assert_eq!(all, pack());
        assert_eq!(s.turn, Some(Seat(0)));
    }
}

#[test]
fn combinations_follow_the_rules() {
    let all = combos(&cards("1 2 3 3 4 4 8 9 C C C"));
    assert!(all.contains(&combo(Kind::Straight, 1, 4)));
    assert!(all.contains(&combo(Kind::Straight, 2, 3)));
    assert!(all.contains(&combo(Kind::Stair, 3, 2)));
    assert!(all.contains(&combo(Kind::Triple, C, 1)));
    // No C in a straight: 8 9 C is not one.
    assert!(!all.contains(&combo(Kind::Straight, 8, 3)));
    assert!(!all.iter().any(|c| c.kind == Kind::Quad));
}

#[test]
fn a_standard_combination_needs_same_type_length_and_equal_or_higher_rank() {
    let pair5 = combo(Kind::Pair, 5, 1);
    assert!(combo(Kind::Pair, 5, 1).beats(pair5));
    assert!(combo(Kind::Pair, 7, 1).beats(pair5));
    assert!(!combo(Kind::Pair, 4, 1).beats(pair5));
    assert!(!combo(Kind::Single, 9, 1).beats(pair5));
    let run = combo(Kind::Straight, 3, 4);
    assert!(combo(Kind::Straight, 3, 4).beats(run));
    assert!(!combo(Kind::Straight, 4, 3).beats(run));
    assert!(!combo(Kind::Straight, 4, 5).beats(run));
}

#[test]
fn a_special_combination_beats_a_c_or_a_pair_of_cs_or_a_smaller_special() {
    let triple1 = combo(Kind::Triple, 1, 1);
    assert!(triple1.beats(combo(Kind::Single, C, 1)));
    assert!(triple1.beats(combo(Kind::Pair, C, 1)));
    assert!(!triple1.beats(combo(Kind::Single, 9, 1)));
    assert!(!triple1.beats(combo(Kind::Straight, 1, 5)));
    assert!(!triple1.beats(combo(Kind::Triple, 1, 1)));
    assert!(combo(Kind::Triple, 2, 1).beats(triple1));
    assert!(combo(Kind::Quad, 1, 1).beats(combo(Kind::Triple, C, 1)));
    // Nothing standard follows a special.
    assert!(!combo(Kind::Single, C, 1).beats(triple1));
    // The start player may open with a special.
    let s = table(["2 2 2 5", "1"], "", None, 0);
    assert!(Crisps::legal_actions(&s, Seat(0)).contains(&Action::Play {
        combo: combo(Kind::Triple, 2, 1)
    }));
}

#[test]
fn the_start_player_must_play() {
    let mut s = table(["2 5", "3 6"], "1 4", Some(7), 0);
    assert!(!Crisps::legal_actions(&s, Seat(0)).contains(&Action::Pass));
    assert!(Crisps::apply(&mut s, Seat(0), &Action::Pass).is_err());
    play(&mut s, 0, Kind::Single, 2, 1);
    assert!(Crisps::legal_actions(&s, Seat(1)).contains(&Action::Pass));
}

#[test]
fn a_pass_ends_the_round_and_the_other_player_chooses_first() {
    // Pile top is 4 (last).
    let mut s = table(["2 5 8", "3 6 9"], "1 4", Some(7), 0);
    play(&mut s, 0, Kind::Single, 2, 1);
    play(&mut s, 1, Kind::Single, 3, 1);
    Crisps::apply(&mut s, Seat(0), &Action::Pass).unwrap();
    assert_eq!(s.phase, Phase::Draw);
    assert_eq!(s.turn, Some(Seat(1)));
    assert!(s.table.is_empty());
    assert_eq!(s.last_round.as_ref().unwrap().passer, Seat(0));
    Crisps::apply(&mut s, Seat(1), &Action::TakeTop).unwrap();
    assert_eq!(s.hands[1], cards("4 6 9"));
    assert_eq!(s.hands[0], cards("5 7 8"));
    assert_eq!(s.known[0], cards("7"));
    assert!(s.known[1].is_empty());
    // A new face-up card from the pile; the chooser starts.
    assert_eq!(s.face_up, Some(1));
    assert!(s.pile.is_empty());
    assert_eq!(s.turn, Some(Seat(1)));
    assert_eq!(s.phase, Phase::Play);
}

#[test]
fn no_draw_once_the_pile_is_out() {
    let mut s = table(["2 5", "3 6"], "", None, 0);
    play(&mut s, 0, Kind::Single, 2, 1);
    Crisps::apply(&mut s, Seat(1), &Action::Pass).unwrap();
    assert_eq!(s.phase, Phase::Play);
    assert_eq!(s.turn, Some(Seat(0)));
    assert_eq!(s.hands[0], cards("5"));
}

#[test]
fn emptying_a_hand_scores_and_the_lower_score_starts_the_next_deal() {
    let mut s = table(["4", "3 6"], "1 2", Some(7), 1);
    play(&mut s, 1, Kind::Single, 3, 1);
    play(&mut s, 0, Kind::Single, 4, 1);
    assert_eq!(s.scores, vec![1, 0]);
    assert_eq!(s.deal, 1);
    assert_eq!(s.last_deal.as_ref().unwrap().winner, Seat(0));
    assert!(s.hands.iter().all(|h| h.len() == HAND));
    assert_eq!(s.turn, Some(Seat(1)), "the lower score starts");
    // A tie: the one who did not start the last deal starts.
    let mut s = table(["4", "3 6"], "1 2", Some(7), 1);
    s.scores = vec![0, 1];
    play(&mut s, 1, Kind::Single, 3, 1);
    play(&mut s, 0, Kind::Single, 4, 1);
    assert_eq!(s.scores, vec![1, 1]);
    assert_eq!(s.turn, Some(Seat(0)));
}

#[test]
fn three_points_win() {
    let mut s = table(["4", "3 6"], "", None, 1);
    s.scores = vec![TARGET - 1, 1];
    play(&mut s, 1, Kind::Single, 3, 1);
    play(&mut s, 0, Kind::Single, 4, 1);
    assert_eq!(s.phase, Phase::Over);
    assert_eq!(Crisps::outcome(&s), Some(Outcome::Ranked(vec![0, 1])));
    assert!(Crisps::legal_actions(&s, Seat(1)).is_empty());
}

#[test]
fn a_known_card_is_forgotten_once_played() {
    let mut s = table(["7 7 2", "3"], "", None, 0);
    s.known[0] = cards("7");
    play(&mut s, 0, Kind::Single, 7, 1);
    assert!(s.known[0].is_empty());
    assert_eq!(s.hands[0], cards("2 7"));
}

#[test]
fn random_games_end() {
    for seed in 0..20 {
        let mut s = Crisps::new(&Config::default(), 2, seed);
        let mut steps = 0;
        while let Some(seat) = s.turn {
            let a = Crisps::legal_actions(&s, seat)[0];
            Crisps::apply(&mut s, seat, &a).unwrap();
            steps += 1;
            assert!(steps < 10_000);
        }
        assert!(s.scores.contains(&TARGET));
    }
}

#[test]
fn the_view_hides_the_other_hand_and_the_pile() {
    let s = Crisps::new(&Config::default(), 2, 3);
    let v = Crisps::view(&s, Viewer::Seat(Seat(0)));
    assert_eq!(v.hand, s.hands[0]);
    assert_eq!(v.hand_counts, vec![12, 12]);
    let text = serde_json::to_string(&v).unwrap();
    assert!(!text.contains("seed"));
    assert!(!text.contains("\"pile\":["));
    assert!(Crisps::view(&s, Viewer::Spectator).hand.is_empty());
}

#[test]
fn match_chance_is_a_coin_race() {
    assert_eq!(match_chance(0, 0), 0.5);
    assert_eq!(match_chance(TARGET, 0), 1.0);
    assert!(match_chance(2, 0) > match_chance(1, 0));
}
