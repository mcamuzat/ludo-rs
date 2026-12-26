use ludo_core::ai::Level;
use ludo_core::{Determinize, Game, Heuristics, Outcome, Seat, Viewer};
use rand::rngs::SmallRng;
use rand::SeedableRng;
use trois::duel::{finished, resolve};
use trois::testing::duel;
use trois::Card::*;
use trois::{Action, Card, Config, Phase, State, Trois, CARDS, MAX_DUELS};

const FULL: [i32; 2] = [10, 10];

fn lives(cards: [Card; 2], previous: [Option<Card>; 2], from: [i32; 2]) -> [i32; 2] {
    resolve(cards, previous, from).lives
}

fn first(a: Card, b: Card) -> [i32; 2] {
    lives([a, b], [None, None], FULL)
}

fn play(s: &mut State, seat: u8, card: Card) {
    Trois::apply(s, Seat(seat), &Action::Play { card }).unwrap();
}

#[test]
fn attack_minus_shield_on_both_sides() {
    assert_eq!(first(Brute, Sablier), [8, 8]);
    assert_eq!(first(Rempart, Elan), [10, 10]);
}

#[test]
fn elan_grows_after_a_weak_attack() {
    let after = |mine| lives([Elan, Brute], [Some(mine), None], FULL)[1];
    assert_eq!(after(Rempart), 7);
    assert_eq!(after(Sablier), 8);
    assert_eq!(first(Elan, Brute)[1], 8);
}

#[test]
fn riposte_strikes_only_when_nothing_gets_through() {
    assert_eq!(first(Riposte, Rempart), [10, 9]);
    assert_eq!(first(Riposte, Brute), [8, 10]);
    // Unblockable poison does not count as the attack.
    assert_eq!(first(Riposte, Poison), [8, 9]);
}

#[test]
fn echo_copies_printed_values_without_the_effect() {
    let r = resolve([Echo, Brute], [Some(Pacte), None], FULL);
    assert_eq!((r.stats[0].attack, r.stats[0].shield), (5, 2));
    assert_eq!(r.lives, [7, 5]);
    assert_eq!(first(Echo, Rempart), [9, 10]);
}

#[test]
fn sangsue_heals_when_it_hits_up_to_ten() {
    assert_eq!(lives([Sangsue, Esquive], [None, None], [5, 10]), [8, 9]);
    assert_eq!(first(Sangsue, Esquive), [10, 9]);
    assert_eq!(lives([Sangsue, Rempart], [None, None], [5, 10]), [5, 10]);
}

#[test]
fn voleur_copies_the_previous_enemy_attack() {
    assert_eq!(lives([Voleur, Poison], [None, Some(Brute)], FULL), [8, 5]);
    assert_eq!(first(Voleur, Brute), [8, 10]);
}

#[test]
fn pacte_costs_two_lives() {
    assert_eq!(first(Pacte, Rempart), [8, 9]);
}

#[test]
fn patience_adds_three_to_the_next_card() {
    assert_eq!(lives([Brute, Elan], [Some(Patience), None], FULL), [8, 4]);
    // Echo copies Patience (0/1), then gets the bonus.
    assert_eq!(lives([Echo, Poison], [Some(Patience), None], FULL), [7, 7]);
}

#[test]
fn esquive_cancels_strong_attacks_only() {
    assert_eq!(first(Esquive, Brute), [10, 8]);
    assert_eq!(first(Esquive, Sablier), [8, 10]);
}

#[test]
fn a_duel_stops_at_zero_or_after_eight_rounds() {
    assert!(finished([0, 4], 2));
    assert!(finished([3, 4], 8));
    assert!(!finished([1, 1], 7));
}

#[test]
fn the_chooser_takes_a_visible_card_and_the_other_gets_the_rest() {
    let mut s = Trois::new(&Config::default(), 2, 5);
    let (c, o) = (s.chooser.index(), 1 - s.chooser.index());
    let offer = s.offer.clone();
    assert_eq!((offer.len(), s.decks[c].len(), s.decks[o].len()), (2, 2, 2));
    assert!(Trois::legal_actions(&s, Seat(o as u8)).is_empty());
    let chooser = s.chooser;
    Trois::apply(&mut s, chooser, &Action::Take { card: offer[1] }).unwrap();
    assert!(s.decks[c].contains(&offer[1]) && s.decks[o].contains(&offer[0]));
    assert_eq!(s.known[c], [offer[1]]);
    assert_eq!(Trois::pending(&s).0, [s.chooser]);
}

#[test]
fn the_chooser_opens_face_up_then_rounds_are_secret() {
    let mut s = duel([[Rempart, Elan, Sablier], [Riposte, Sangsue, Voleur]]);
    play(&mut s, 0, Rempart);
    let view = Trois::view(&s, Viewer::Seat(Seat(1)));
    assert_eq!(view.opened.map(|f| f.card), Some(Rempart));
    assert_eq!(Trois::pending(&s).0, [Seat(1)]);
    play(&mut s, 1, Riposte);
    assert_eq!(Trois::pending(&s).0.len(), 2);
    play(&mut s, 0, Elan);
    let view = Trois::view(&s, Viewer::Seat(Seat(1)));
    assert!(view.played[0] && view.opened.is_none());
    let json = serde_json::to_string(&view).unwrap();
    assert!(!json.contains("Elan"), "{json}");
}

#[test]
fn the_last_card_stays_on_the_table_except_sablier() {
    let mut s = duel([[Rempart, Elan, Sablier], [Riposte, Sangsue, Voleur]]);
    play(&mut s, 0, Sablier);
    play(&mut s, 1, Riposte);
    assert_eq!(Trois::legal_actions(&s, Seat(0)).len(), 3);
    assert_eq!(Trois::legal_actions(&s, Seat(1)).len(), 2);
    let before = s.clone();
    let refused = Trois::apply(&mut s, Seat(1), &Action::Play { card: Riposte });
    assert!(refused.unwrap_err().0.contains("encore sur la table"));
    assert_eq!(s, before);
}

#[test]
fn the_loser_chooses_next_and_two_duels_win_the_match() {
    let mut s = duel([[Brute, Patience, Elan], [Rempart, Riposte, Echo]]);
    s.lives = [10, 1];
    play(&mut s, 0, Brute);
    play(&mut s, 1, Echo);
    assert_eq!((s.phase, s.wins), (Phase::Review, [1, 0]));
    // Both decks are shown.
    assert_eq!(Trois::view(&s, Viewer::Spectator).known[1].len(), 3);
    Trois::apply(&mut s, Seat(0), &Action::Next).unwrap();
    Trois::apply(&mut s, Seat(1), &Action::Next).unwrap();
    assert_eq!((s.phase, s.duel, s.chooser), (Phase::Draft, 2, Seat(1)));
    assert_eq!(s.lives, FULL);

    let mut last = duel([[Brute, Patience, Elan], [Rempart, Riposte, Echo]]);
    last.wins = [1, 1];
    last.lives = [10, 1];
    play(&mut last, 0, Brute);
    play(&mut last, 1, Echo);
    assert_eq!(Trois::outcome(&last), Some(Outcome::Ranked(vec![0, 1])));
}

#[test]
fn a_drawn_duel_counts_for_nobody_and_the_match_is_bounded() {
    let mut s = duel([[Brute, Patience, Elan], [Pacte, Riposte, Echo]]);
    s.lives = [5, 7];
    play(&mut s, 0, Brute);
    play(&mut s, 1, Pacte);
    // 5 - 5 = 0 and 7 - 3 - 2 = 2: not a draw; both falling level is.
    assert_eq!(s.wins, [0, 1]);
    let mut s = duel([[Brute, Patience, Elan], [Pacte, Riposte, Echo]]);
    s.lives = [5, 5];
    s.duel = MAX_DUELS;
    play(&mut s, 0, Brute);
    play(&mut s, 1, Pacte);
    assert_eq!((s.lives, s.wins), ([0, 0], [0, 0]));
    assert_eq!(Trois::outcome(&s), Some(Outcome::Ranked(vec![0, 0])));
}

#[test]
fn the_ai_answers_a_killing_blow() {
    // Seat 1 has 5 lives: only Esquive survives Brute.
    let mut s = duel([[Elan, Patience, Brute], [Poison, Echo, Esquive]]);
    s.lives = [10, 5];
    play(&mut s, 0, Brute);
    let mut rng = SmallRng::seed_from_u64(1);
    for level in [Level::Medium, Level::Hard] {
        assert_eq!(
            Trois::policy_action(&s, Seat(1), level, &mut rng),
            Some(Action::Play { card: Esquive })
        );
    }
}

#[test]
fn the_ai_ignores_what_it_cannot_see() {
    let mut s = duel([[Rempart, Elan, Sablier], [Riposte, Sangsue, Voleur]]);
    play(&mut s, 0, Rempart);
    play(&mut s, 1, Riposte);
    play(&mut s, 1, Voleur);
    let act = |s: &State| {
        let mut rng = SmallRng::seed_from_u64(9);
        Trois::policy_action(s, Seat(0), Level::Hard, &mut rng)
    };
    let mut rng = SmallRng::seed_from_u64(4);
    for _ in 0..10 {
        assert_eq!(act(&Trois::determinize(&s, Seat(0), &mut rng)), act(&s));
    }
}

/// A replayed log must redo the same deals, in the browser as here.
#[test]
fn the_deal_of_a_seed_is_pinned() {
    let s = Trois::new(&Config::default(), 2, 42);
    let mut all: Vec<Card> = s.decks.concat();
    all.extend(&s.offer);
    all.sort_unstable();
    all.dedup();
    assert_eq!(all.len(), 6);
    assert!(all.iter().all(|c| CARDS.contains(c)));
    assert_eq!(
        format!("{} {:?} {:?}", s.chooser.0, s.decks, s.offer),
        "1 [[Echo, Esquive], [Elan, Riposte]] [Sangsue, Patience]"
    );
}
