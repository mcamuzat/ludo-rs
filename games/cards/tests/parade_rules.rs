use cards::parade::testing::{c, table};
use cards::parade::{pack, penalties, removal, Action, Card, Parade, Phase, State, COLORS};
use ludo_core::{Game, Outcome, Seat, Viewer};

// Colours: 0 red, 1 blue, 2 green, 3 yellow, 4 purple, 5 grey (the rulebook's
// sixth colour is the yellow here).

fn cards(color: u8, values: &[u8]) -> Vec<Card> {
    values.iter().map(|&v| c(color, v)).collect()
}

fn play(s: &mut State, seat: u8, color: u8, value: u8) {
    Parade::apply(
        s,
        Seat(seat),
        &Action::Play {
            card: c(color, value),
        },
    )
    .unwrap();
}

fn discard(s: &mut State, seat: u8, color: u8, value: u8) {
    Parade::apply(
        s,
        Seat(seat),
        &Action::Discard {
            card: c(color, value),
        },
    )
    .unwrap();
}

#[test]
fn the_pack_and_the_deal_follow_the_rules() {
    assert_eq!(pack().len(), 66);
    for players in 2..=6u8 {
        let s = Parade::new(&Default::default(), players, 1);
        assert!(s.hands.iter().all(|h| h.len() == 5));
        assert_eq!(s.parade.len(), 6);
        assert_eq!(s.draw.len(), 66 - 6 - 5 * usize::from(players));
        assert_eq!(s.turn, Some(Seat(0)));
    }
}

#[test]
fn the_deal_of_a_seed_is_fixed() {
    let a = Parade::new(&Default::default(), 3, 7);
    let b = Parade::new(&Default::default(), 3, 7);
    assert_eq!(a, b);
    assert_ne!(a.parade, Parade::new(&Default::default(), 3, 8).parade);
}

#[test]
fn the_rulebook_removal_example() {
    // [R] Blue-5 Green-0 Green-7 Red-3 Blue-7 Red-1 Green-4, Green-3 played:
    // Green-0, Green-7 and Red-3 are taken.
    let parade = vec![
        c(1, 5),
        c(2, 0),
        c(2, 7),
        c(0, 3),
        c(1, 7),
        c(0, 1),
        c(2, 4),
    ];
    assert_eq!(removal(&parade, c(2, 3)), vec![1, 2, 3]);
    let mut s = table(
        2,
        parade,
        vec![vec![c(2, 3), c(5, 9)], vec![c(4, 4), c(4, 5)]],
        cards(3, &[1, 2, 3, 4, 5, 6]),
        0,
    );
    play(&mut s, 0, 2, 3);
    assert_eq!(s.taken[0], vec![c(0, 3), c(2, 0), c(2, 7)]);
    assert_eq!(
        s.parade,
        vec![c(1, 5), c(1, 7), c(0, 1), c(2, 4), c(2, 3)],
        "the rest closes up, the played card at the tail"
    );
    assert_eq!(s.hands[0].len(), 5, "drew back to five");
    assert_eq!(s.turn, Some(Seat(1)));
}

#[test]
fn a_zero_takes_everything_and_a_high_card_nothing() {
    let parade = vec![c(1, 5), c(2, 9), c(3, 10)];
    // A zero puts every card in removal mode, but it takes only those of its
    // colour or of value 0.
    assert!(removal(&parade, c(0, 0)).is_empty());
    assert_eq!(removal(&parade, c(2, 0)), vec![1]);
    assert_eq!(removal(&[c(1, 0), c(2, 9), c(3, 10)], c(0, 0)), vec![0]);
    assert!(
        removal(&parade, c(0, 3)).is_empty(),
        "as many cards as its value"
    );
    assert!(removal(&parade, c(0, 10)).is_empty());
    // Value 1: only the cards beyond the last one are in removal mode.
    assert_eq!(removal(&parade, c(1, 1)), vec![0]);
}

#[test]
fn the_rulebook_scoring_examples() {
    let mut a = cards(0, &[10, 8, 3]);
    a.extend(cards(1, &[9, 7, 6, 5, 0]));
    a.extend(cards(4, &[0]));
    a.extend(cards(2, &[4, 2]));
    a.extend(cards(5, &[7, 4, 0]));
    let mut b = cards(0, &[1, 0]);
    b.extend(cards(1, &[8]));
    b.extend(cards(4, &[8, 7, 5, 3]));
    b.extend(cards(5, &[9, 8, 1]));
    b.extend(cards(3, &[10, 1]));
    let mut cc = cards(0, &[7, 6, 5, 2]);
    cc.extend(cards(1, &[4, 3]));
    cc.extend(cards(4, &[2, 1]));
    cc.extend(cards(2, &[9, 8, 7, 6]));
    cc.extend(cards(5, &[10]));
    cc.extend(cards(3, &[3, 2, 0]));
    assert_eq!(penalties(&[a, b, cc]), vec![35, 27, 31]);
}

#[test]
fn at_two_players_a_majority_needs_two_cards_more() {
    // Three reds against one: the leader pays three, the other 4.
    let leader = cards(0, &[9, 8, 7]);
    let other = cards(0, &[4]);
    assert_eq!(penalties(&[leader.clone(), other]), vec![3, 4]);
    // One card more is not enough: both count their values.
    let other = cards(0, &[4, 3]);
    assert_eq!(penalties(&[leader, other]), vec![24, 7]);
    // Nobody leads on a tie.
    assert_eq!(penalties(&[cards(0, &[9]), cards(0, &[2])]), vec![9, 2]);
}

#[test]
fn a_tie_at_three_is_a_majority_for_everyone() {
    let t = [cards(0, &[9, 8]), cards(0, &[1, 2]), cards(0, &[5])];
    assert_eq!(penalties(&t), vec![2, 2, 5]);
}

#[test]
fn a_sixth_colour_starts_the_last_round() {
    // Seat 0 holds five colours and takes the sixth.
    let mut s = table(
        3,
        vec![c(5, 6), c(1, 9)],
        vec![
            vec![c(5, 0), c(2, 8)],
            vec![c(1, 2), c(2, 3)],
            vec![c(1, 4), c(2, 5)],
        ],
        cards(3, &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]),
        0,
    );
    s.taken[0] = vec![c(0, 1), c(1, 1), c(2, 1), c(3, 1), c(4, 1)];
    play(&mut s, 0, 5, 0);
    assert!(s.last_round);
    assert_eq!(s.hands[0].len(), 5, "this turn he still draws");
    assert_eq!(s.turns_left, 3);
    // Everyone plays once more, without drawing, the 6th-colour player too.
    play(&mut s, 1, 1, 2);
    play(&mut s, 2, 1, 4);
    assert_eq!(s.hands[1].len(), 1);
    assert_eq!(s.draw.len(), 6, "nobody draws any more");
    assert_eq!(s.phase, Phase::Play);
    play(&mut s, 0, 2, 8);
    assert_eq!(s.phase, Phase::Discard);
    assert_eq!(s.turn, None);
}

#[test]
fn the_empty_pile_starts_the_last_round_with_the_next_seat() {
    let mut s = table(
        3,
        vec![c(5, 6), c(1, 9)],
        vec![
            vec![c(0, 10), c(2, 8)],
            vec![c(1, 2), c(2, 3)],
            vec![c(1, 4), c(2, 5)],
        ],
        vec![c(3, 1)],
        0,
    );
    play(&mut s, 0, 0, 10);
    assert!(s.draw.is_empty());
    assert!(s.last_round);
    assert_eq!(s.turn, Some(Seat(1)));
    play(&mut s, 1, 1, 2);
    play(&mut s, 2, 1, 4);
    assert_eq!(s.phase, Phase::Play);
    assert_eq!(
        s.turn,
        Some(Seat(0)),
        "the one who emptied the pile plays last"
    );
    play(&mut s, 0, 2, 8);
    assert_eq!(s.phase, Phase::Discard);
}

#[test]
fn a_sixth_colour_in_the_last_round_changes_nothing() {
    let mut s = table(
        2,
        vec![c(5, 6), c(1, 9)],
        vec![vec![c(5, 0), c(2, 8)], vec![c(1, 2), c(2, 3)]],
        vec![c(3, 1)],
        0,
    );
    s.last_round = true;
    s.turns_left = 2;
    s.taken[0] = vec![c(0, 1), c(1, 1), c(2, 1), c(3, 1), c(4, 1)];
    play(&mut s, 0, 5, 0);
    assert_eq!(s.turns_left, 1);
    assert_eq!(s.turn, Some(Seat(1)));
}

fn endgame() -> State {
    let mut s = table(
        2,
        vec![c(1, 9)],
        vec![
            vec![c(0, 1), c(0, 2), c(0, 3), c(0, 4)],
            vec![c(1, 1), c(1, 2), c(2, 3), c(2, 4)],
        ],
        vec![],
        0,
    );
    s.last_round = false;
    s.start_discard_for_test();
    s
}

trait Fixture {
    fn start_discard_for_test(&mut self);
}

impl Fixture for State {
    fn start_discard_for_test(&mut self) {
        self.turn = None;
        self.phase = Phase::Discard;
        self.done = vec![false; self.players as usize];
    }
}

#[test]
fn the_end_throws_away_two_cards_in_secret_then_scores_the_rest() {
    let mut s = endgame();
    assert_eq!(Parade::pending(&s).0.len(), 2);
    discard(&mut s, 1, 1, 1);
    discard(&mut s, 1, 1, 2);
    // Seat 1 has decided; seat 0 sees nothing of it but its card count.
    let v = Parade::view(&s, Viewer::Seat(Seat(0)));
    assert!(v.discarding.is_empty() && v.discarded.iter().all(Vec::is_empty));
    assert_eq!(v.hand_counts, vec![4, 4]);
    assert_eq!(v.done, vec![false, true]);
    assert_eq!(Parade::pending(&s).0, vec![Seat(0)]);
    assert!(Parade::legal_actions(&s, Seat(1)).is_empty());
    discard(&mut s, 0, 0, 4);
    assert_eq!(s.phase, Phase::Discard, "one card is not enough");
    discard(&mut s, 0, 0, 3);
    assert_eq!(s.phase, Phase::Over);
    assert_eq!(s.taken[0], vec![c(0, 1), c(0, 2)]);
    assert_eq!(s.taken[1], vec![c(2, 3), c(2, 4)]);
    // Two cards against none is a lead at two players: two points each.
    assert_eq!(s.scores(), vec![-2, -2]);
    assert_eq!(Parade::outcome(&s), Some(Outcome::Ranked(vec![0, 0])));
    let v = Parade::view(&s, Viewer::Seat(Seat(0)));
    assert_eq!(v.discarded[1], vec![c(1, 1), c(1, 2)]);
}

#[test]
fn a_tie_goes_to_the_one_with_fewer_cards() {
    let mut s = endgame();
    s.phase = Phase::Over;
    s.hands = vec![Vec::new(); 2];
    s.taken = vec![vec![c(0, 1), c(1, 2), c(2, 3)], vec![c(0, 6), c(0, 0)]];
    // 6 points each; the second took fewer cards.
    assert_eq!(s.scores(), vec![-6, -6]);
    assert_eq!(Parade::outcome(&s), Some(Outcome::Ranked(vec![1, 0])));
    s.taken[0] = vec![c(0, 6), c(1, 0)];
    assert_eq!(Parade::outcome(&s), Some(Outcome::Ranked(vec![0, 0])));
}

#[test]
fn the_view_previews_what_each_card_takes_and_hides_the_rest() {
    let s = table(
        2,
        vec![
            c(1, 5),
            c(2, 0),
            c(2, 7),
            c(0, 3),
            c(1, 7),
            c(0, 1),
            c(2, 4),
        ],
        vec![vec![c(2, 3), c(5, 9)], vec![c(4, 4), c(4, 5)]],
        vec![c(3, 1)],
        0,
    );
    let v = Parade::view(&s, Viewer::Seat(Seat(0)));
    assert_eq!(v.hand, vec![c(2, 3), c(5, 9)]);
    assert_eq!(v.preview[0], vec![c(2, 0), c(2, 7), c(0, 3)]);
    assert!(v.preview[1].is_empty());
    assert_eq!(v.draw_count, 1);
    let json = serde_json::to_string(&v).unwrap();
    assert!(!json.contains("seed"));
    let spectator = Parade::view(&s, Viewer::Spectator);
    assert!(spectator.hand.is_empty());
}

#[test]
fn illegal_moves_leave_the_state_alone() {
    let mut s = Parade::new(&Default::default(), 3, 4);
    let before = s.clone();
    let card = s.hands[0][0];
    assert!(Parade::apply(&mut s, Seat(1), &Action::Play { card }).is_err());
    assert!(Parade::apply(&mut s, Seat(0), &Action::Discard { card }).is_err());
    let foreign = s.hands[1][0];
    assert!(Parade::apply(&mut s, Seat(0), &Action::Play { card: foreign }).is_err());
    assert_eq!(s, before);
}

#[test]
fn random_games_end_with_four_cards_in_hand() {
    use rand::rngs::SmallRng;
    use rand::seq::SliceRandom;
    use rand::SeedableRng;
    let mut rng = SmallRng::seed_from_u64(3);
    for players in 2..=6u8 {
        let mut s = Parade::new(&Default::default(), players, u64::from(players));
        let mut at_discard = None;
        while Parade::outcome(&s).is_none() {
            if s.phase == Phase::Discard && at_discard.is_none() {
                at_discard = Some(s.hands.iter().map(Vec::len).collect::<Vec<_>>());
            }
            let seat = Parade::pending(&s).0[0];
            let moves = Parade::legal_actions(&s, seat);
            Parade::apply(&mut s, seat, moves.choose(&mut rng).unwrap()).unwrap();
        }
        let hands = at_discard.expect("reached the end");
        assert!(hands.iter().all(|&n| (3..=4).contains(&n)), "{hands:?}");
        let total: usize = s.taken.iter().map(Vec::len).sum::<usize>()
            + s.discards.iter().map(Vec::len).sum::<usize>()
            + s.parade.len()
            + s.draw.len();
        assert_eq!(total, 66, "no card lost");
        assert!(s.colors_taken(0) <= COLORS);
    }
}
