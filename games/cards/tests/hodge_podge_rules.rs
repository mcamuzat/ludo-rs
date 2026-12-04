use cards::hodge_podge::testing::{c, cards, table};
use cards::hodge_podge::{
    lowest_cards, Action, Card, Config, Event, HodgePodge, MatchPoint, Phase, Resolution, State,
    Suit,
};
use ludo_core::{Game, Outcome, Seat, Viewer};

fn play(s: &mut State, seat: u8, a: Action) {
    HodgePodge::apply(s, Seat(seat), &a).unwrap_or_else(|e| panic!("{a:?}: {e}"));
}

fn card(s: &mut State, seat: u8, name: &str) {
    let card = c(name);
    let (suit, rank) = match card {
        Card::Number { suit, rank } => (suit, rank),
        _ => panic!("a number card"),
    };
    play(s, seat, Action::Play { card, suit, rank });
}

#[test]
fn a_new_game_deals_thirteen_each_and_an_all_star_per_bench() {
    let s = HodgePodge::new(&Config::default(), 4, 1);
    assert!(s.hands.iter().all(|h| h.len() == 13));
    assert_eq!(s.benches[0], vec![Card::AllStar]);
    assert_eq!(s.phase, Phase::SetupBench);
    let r = HodgePodge::new(&Config { ringers: true }, 4, 1);
    assert!(r.hands.iter().all(|h| h.len() == 14));
}

#[test]
fn setup_choices_stay_hidden_until_everyone_chose() {
    let mut s = HodgePodge::new(&Config::default(), 4, 3);
    let first = s.hands[0][0];
    play(&mut s, 0, Action::Bench { card: first });
    let theirs = serde_json::to_value(HodgePodge::view(&s, Viewer::Seat(Seat(1)))).unwrap();
    assert_eq!(theirs["myChoice"], serde_json::Value::Null);
    assert_eq!(
        theirs["decided"],
        serde_json::json!([true, false, false, false])
    );
    assert_eq!(s.benches[0].len(), 1);
    for seat in 1..4 {
        let card = s.hands[usize::from(seat)][0];
        play(&mut s, seat, Action::Bench { card });
    }
    assert_eq!(s.benches[0].len(), 3);
    assert!(s.benches[0].contains(&first));
    assert_eq!(s.phase, Phase::SetupPass);
    // Partners swap one card each.
    let given: Vec<Card> = (0..4).map(|i| s.hands[i][0]).collect();
    for seat in 0..4u8 {
        play(
            &mut s,
            seat,
            Action::Pass {
                card: given[usize::from(seat)],
            },
        );
    }
    assert!(s.hands[2].contains(&given[0]));
    assert_eq!(s.received[2], Some(given[0]));
    assert!(s.hands.iter().all(|h| h.len() == 12));
    assert_eq!(s.phase, Phase::Lead);
}

#[test]
fn one_must_not_follow_a_suit_already_played() {
    let mut s = table(["s5 h2", "s6 c4", "h7 d3", "c9 d8"], ["*", "*"], 0);
    card(&mut s, 0, "s5");
    let legal = HodgePodge::legal_actions(&s, Seat(1));
    assert_eq!(legal.len(), 1, "{legal:?}");
    assert!(HodgePodge::apply(
        &mut s,
        Seat(1),
        &Action::Play {
            card: c("s6"),
            suit: Suit::Spades,
            rank: 6
        }
    )
    .is_err());
}

#[test]
fn the_lone_highest_card_is_hit_and_sends_a_lowest_card() {
    // The rule's example: Blazer (seat 3) plays the highest card.
    let mut s = table(
        ["s5 s1", "c6 c1", "d3 d1", "h7 c3 c5 c7 s9 s10 h8 d4 d9"],
        ["*", "*"],
        0,
    );
    card(&mut s, 0, "s5");
    card(&mut s, 1, "c6");
    card(&mut s, 2, "d3");
    card(&mut s, 3, "h7");
    assert_eq!(
        s.phase,
        Phase::SendToBench {
            seat: 3,
            catcher: None
        }
    );
    let mut options = lowest_cards(&s.hands[3]);
    options.sort();
    assert_eq!(options, cards("c3 s9 h8 d4"));
    assert!(HodgePodge::apply(&mut s, Seat(3), &Action::SendToBench { card: c("c5") }).is_err());
    play(&mut s, 3, Action::SendToBench { card: c("c3") });
    assert!(s.benches[1].contains(&c("c3")));
    assert_eq!(s.phase, Phase::Lead);
    assert_eq!(s.turn, 3, "the hit player leads");
}

#[test]
fn a_team_mate_with_the_same_card_blocks() {
    let mut s = table(["c3 h1", "d9 h2", "s8 h3", "h9 c1"], ["*", "*"], 0);
    card(&mut s, 0, "c3");
    card(&mut s, 1, "d9");
    card(&mut s, 2, "s8");
    card(&mut s, 3, "h9");
    assert_eq!(s.phase, Phase::Block { chooser: 1 });
    assert!(s.recent.contains(&Event::Trick {
        plays: s_plays(&s),
        resolution: Resolution::Block { seats: [1, 3] }
    }));
    assert!(s.benches.iter().all(|b| b.len() == 1), "nobody is hit");
    play(&mut s, 1, Action::LeadBy { seat: 3 });
    assert_eq!((s.phase.clone(), s.turn), (Phase::Lead, 3));
}

fn s_plays(s: &State) -> Vec<cards::hodge_podge::Play> {
    s.recent
        .iter()
        .find_map(|e| match e {
            Event::Trick { plays, .. } => Some(plays.clone()),
            _ => None,
        })
        .expect("a trick")
}

#[test]
fn the_last_of_the_highest_catches_from_the_other_teams_last() {
    // The rule's second example: Patches 3♥, Cotton 5♦, Me'Shell 5♣, Pepper 5♠.
    let mut s = table(["h3 c1", "d5 c2", "c5 d1 h9", "s5 c3"], ["* s12", "*"], 0);
    card(&mut s, 0, "h3");
    card(&mut s, 1, "d5");
    card(&mut s, 2, "c5");
    card(&mut s, 3, "s5");
    assert_eq!(
        s.phase,
        Phase::SendToBench {
            seat: 2,
            catcher: Some(3)
        }
    );
    play(&mut s, 2, Action::SendToBench { card: c("d1") });
    assert_eq!(
        s.phase,
        Phase::Catch {
            catcher: 3,
            next: 2
        }
    );
    play(
        &mut s,
        3,
        Action::Retrieve {
            card: Card::AllStar,
            to: 1,
        },
    );
    assert!(s.hands[1].contains(&Card::AllStar));
    assert!(s.benches[1].is_empty());
    assert_eq!(
        (s.phase.clone(), s.turn),
        (Phase::Lead, 2),
        "the caught player leads"
    );
}

#[test]
fn an_all_star_takes_any_free_suit_and_rank() {
    let mut s = table(["s7 c1", "d11 c2", "* c3", "c5 d1"], ["", ""], 0);
    card(&mut s, 0, "s7");
    card(&mut s, 1, "d11");
    let legal = HodgePodge::legal_actions(&s, Seat(2));
    assert!(legal.contains(&Action::Play {
        card: Card::AllStar,
        suit: Suit::Hearts,
        rank: 11
    }));
    assert!(!legal.contains(&Action::Play {
        card: Card::AllStar,
        suit: Suit::Spades,
        rank: 11
    }));
    play(
        &mut s,
        2,
        Action::Play {
            card: Card::AllStar,
            suit: Suit::Hearts,
            rank: 11,
        },
    );
    card(&mut s, 3, "c5");
    // Seat 2 (team 0) played the last 11: it catches seat 1.
    assert_eq!(
        s.phase,
        Phase::SendToBench {
            seat: 1,
            catcher: Some(2)
        }
    );
}

#[test]
fn a_ringer_counts_as_0_or_14() {
    let mut s = table(["rs c1", "d2", "h3", "c4"], ["", ""], 0);
    s.config.ringers = true;
    let legal = HodgePodge::legal_actions(&s, Seat(0));
    for rank in [0, 14] {
        assert!(legal.contains(&Action::Play {
            card: c("rs"),
            suit: Suit::Spades,
            rank
        }));
    }
}

#[test]
fn a_player_who_cannot_play_loses_the_round() {
    // Seat 2 only holds spades and hearts after ♠ and ♥ are played.
    let mut s = table(["s5 c1", "h6 c2", "s1 h2", "c9 d8"], ["*", "*"], 0);
    card(&mut s, 0, "s5");
    card(&mut s, 1, "h6");
    assert_eq!(s.match_point, MatchPoint::Team(1));
    assert_eq!(s.round, 1);
    assert!(s.recent.contains(&Event::RoundLost { seat: 2 }));
    assert_eq!(s.phase, Phase::SetupBench, "a new round is dealt");
    assert_eq!(s.starter, 2, "the player who ended the round starts");
}

#[test]
fn an_empty_hand_cannot_lead() {
    let mut s = table(["d2", "h6", "s1", "c9"], ["*", "*"], 1);
    card(&mut s, 1, "h6");
    card(&mut s, 2, "s1");
    card(&mut s, 3, "c9");
    card(&mut s, 0, "d2");
    // Seat 3 is hit, sends nothing (empty hand) and cannot lead.
    assert!(s.recent.contains(&Event::RoundLost { seat: 3 }));
    assert_eq!(s.match_point, MatchPoint::Team(0));
}

#[test]
fn sudden_death_then_the_next_round_decides() {
    let mut s = table(["s5", "h6", "s1", "c9"], ["", ""], 0);
    s.match_point = MatchPoint::Team(0);
    card(&mut s, 0, "s5");
    card(&mut s, 1, "h6");
    assert_eq!(s.match_point, MatchPoint::SuddenDeath);
    assert!(!s.over());
    let mut s = table(["s5", "h6", "s1", "c9"], ["", ""], 0);
    s.match_point = MatchPoint::SuddenDeath;
    card(&mut s, 0, "s5");
    card(&mut s, 1, "h6");
    assert!(s.over());
    assert_eq!(
        HodgePodge::outcome(&s),
        Some(Outcome::Ranked(vec![1, 0, 1, 0]))
    );
    let mut s = table(["s5", "h6", "s1", "c9"], ["", ""], 0);
    s.match_point = MatchPoint::Team(1);
    card(&mut s, 0, "s5");
    card(&mut s, 1, "h6");
    assert_eq!(
        HodgePodge::outcome(&s),
        Some(Outcome::Ranked(vec![1, 0, 1, 0]))
    );
}

#[test]
fn a_timeout_exchanges_with_the_bench() {
    let mut s = table(["s5 h11", "h6 c2", "s1 h2", "c9 d8"], ["* d4", "c12"], 0);
    play(&mut s, 0, Action::Timeout);
    assert_eq!(s.timeouts, [false, true]);
    assert!(!HodgePodge::legal_actions(&s, Seat(0)).contains(&Action::Timeout));
    play(&mut s, 0, Action::Exchange { card: c("h11") });
    play(&mut s, 2, Action::Exchange { card: c("s1") });
    play(&mut s, 1, Action::Keep);
    // Seat 3's face-down card is hidden from seat 0.
    play(&mut s, 3, Action::Exchange { card: c("d8") });
    assert_eq!(
        s.phase,
        Phase::TimeoutPick {
            queue: vec![0, 2, 3]
        }
    );
    let seen = serde_json::to_value(HodgePodge::view(&s, Viewer::Seat(Seat(0)))).unwrap();
    assert_eq!(
        seen["faceDown"],
        serde_json::json!([true, false, true, true])
    );
    assert!(!seen.to_string().contains("\"rank\":8"));
    // The face-down cards cannot be taken.
    assert!(HodgePodge::apply(&mut s, Seat(0), &Action::Take { card: c("s1") }).is_err());
    play(
        &mut s,
        0,
        Action::Take {
            card: Card::AllStar,
        },
    );
    play(&mut s, 2, Action::Take { card: c("d4") });
    play(&mut s, 3, Action::Take { card: c("c12") });
    s.benches[0].sort();
    assert_eq!(s.benches[0], cards("h11 s1"));
    assert_eq!(s.benches[1], cards("d8"));
    assert!(s.hands[0].contains(&Card::AllStar));
    assert_eq!((s.phase.clone(), s.turn), (Phase::Lead, 0));
}

#[test]
fn whole_games_end_with_a_team_on_two_points() {
    for seed in 0..20 {
        let mut s = HodgePodge::new(&Config::default(), 4, seed);
        let mut steps = 0;
        while !s.over() {
            let seat = HodgePodge::pending(&s).0[0];
            let a = HodgePodge::timeout_action(&s, seat).expect("an action");
            HodgePodge::apply(&mut s, seat, &a).unwrap();
            steps += 1;
            assert!(steps < 2000);
        }
        assert!(s.round <= 3);
    }
}
