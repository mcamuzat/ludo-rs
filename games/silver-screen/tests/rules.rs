use ludo_core::{Game, Seat};
use silver_screen::testing::{card, making};
use silver_screen::{
    check_movie, earns_chip, titles_for, Action, Award, Config, Kind, Movie, Phase, SilverScreen,
    State, PRODUCTION, TITLES,
};

fn play(s: &mut State, seat: u8, a: Action) {
    SilverScreen::apply(s, Seat(seat), &a).unwrap_or_else(|e| panic!("{a:?}: {e}"));
}

fn title(name: &str) -> u8 {
    TITLES.iter().position(|t| t.name == name).unwrap() as u8
}

#[test]
fn the_box_has_68_production_cards_in_four_decks() {
    assert_eq!(PRODUCTION.len(), 68);
    assert_eq!(TITLES.len(), 24);
    let s = SilverScreen::new(&Config::default(), 4, 1);
    assert!(s.parties.iter().all(|p| p.len() == 4));
    // Season 1: 17 - 4 party cards - 3 turned up for the first auction.
    assert_eq!(
        s.decks.iter().map(Vec::len).collect::<Vec<_>>(),
        vec![10, 13, 13, 13]
    );
    assert!(matches!(
        s.phase,
        Phase::Auction {
            to_act: 0,
            opened: false,
            ..
        }
    ));
}

#[test]
fn a_movie_follows_the_making_rules() {
    let d = card("Fritz Lang", Kind::Director);
    let d2 = card("King Vidor", Kind::Director);
    let red = card("Hans Erdmann", Kind::Music);
    let blue = card("Hal Mohr", Kind::Camera);
    let star = card("Lon Chaney", Kind::Star);
    let star2 = card("Buster Keaton", Kind::Star);
    let star3 = card("Charlie Chaplin", Kind::Star);
    assert!(check_movie(&[d, red]).is_err(), "3 cards at least");
    assert!(check_movie(&[d, d2, red]).is_err(), "one director");
    assert!(check_movie(&[d, red, blue]).is_err(), "one color");
    assert!(check_movie(&[d, star, star2]).is_err(), "a colored card");
    assert!(
        check_movie(&[d, red, star, star2, star3]).is_err(),
        "two stars"
    );
    assert_eq!(check_movie(&[d, red, star]).unwrap().1, 9);
}

#[test]
fn titles_follow_the_example_of_the_rules() {
    // Only 4, 5, 6, 9, 9+, 13 and 14 are left.
    let left = [
        "Blackmail",
        "Nosferatu",
        "The Big Parade",
        "Sunrise",
        "The Jazz Singer",
        "Ben Hur",
        "Faust",
    ];
    let taken: Vec<bool> = TITLES.iter().map(|t| !left.contains(&t.name)).collect();
    assert_eq!(titles_for(14, &taken), vec![title("Faust")]);
    assert_eq!(titles_for(12, &taken), vec![title("The Jazz Singer")]);
    assert_eq!(
        titles_for(9, &taken),
        vec![title("Sunrise"), title("The Jazz Singer")]
    );
    assert!(titles_for(3, &taken).is_empty());
    assert_eq!(
        titles_for(25, &[false; 24]),
        vec![title("The Thief of Bagdad")]
    );
}

#[test]
fn the_golem_earns_a_chip_but_not_safety_last() {
    let cards = [
        card("Paul Wegener", Kind::Director),
        card("Albert Steinrück", Kind::Support),
        card("Betty Olivero", Kind::Music),
        card("Carl Boese", Kind::Effects),
    ];
    assert_eq!(check_movie(&cards).unwrap().1, 8);
    assert!(earns_chip(&cards, title("The Golem")));
    assert!(!earns_chip(&cards, title("Safety Last!")));
}

#[test]
fn a_top_hat_takes_a_star_or_a_supporting_actor() {
    let cards = [
        card("Fred Niblo", Kind::Director),
        card("Lon Chaney", Kind::Star),
        card("Tom Mix", Kind::Support),
    ];
    assert!(earns_chip(&cards, title("The Gold Rush")));
    let one = [cards[0], cards[2], card("Hal Mohr", Kind::Camera)];
    assert!(!earns_chip(&one, title("The Gold Rush")));
}

#[test]
fn the_auction_of_the_rules() {
    // Buster (0) has the camera, Charlie (1), Lon (2).
    let mut s = SilverScreen::new(&Config::default(), 3, 5);
    assert!(SilverScreen::apply(&mut s, Seat(0), &Action::Pass).is_err());
    play(&mut s, 0, Action::Bid(3));
    play(&mut s, 1, Action::Bid(4));
    assert!(SilverScreen::apply(&mut s, Seat(2), &Action::Bid(4)).is_err());
    play(&mut s, 2, Action::Bid(6));
    play(&mut s, 0, Action::Pass);
    play(&mut s, 1, Action::Bid(7));
    play(&mut s, 2, Action::Pass);
    assert_eq!(s.money, vec![15, 5, 15]);
    assert_eq!(s.pot, 1);
    assert_eq!(s.camera, 1);
    assert_eq!(s.hands[1].len(), 3);
    play(&mut s, 1, Action::Skip);
    // Next round: Charlie opens, wins at 3; the middle holds 4.
    play(&mut s, 1, Action::Bid(3));
    play(&mut s, 2, Action::Pass);
    play(&mut s, 0, Action::Pass);
    assert_eq!(s.money, vec![17, 2, 17]);
    assert_eq!(s.pot, 0);
}

#[test]
fn with_two_players_the_whole_bid_goes_to_the_other() {
    let mut s = SilverScreen::new(&Config::default(), 2, 5);
    play(&mut s, 0, Action::Bid(5));
    play(&mut s, 1, Action::Pass);
    assert_eq!(s.money, vec![7, 17]);
    assert_eq!(s.pot, 0);
}

#[test]
fn making_a_movie_takes_its_title_and_a_chip() {
    let cards = vec![
        card("Paul Wegener", Kind::Director),
        card("Albert Steinrück", Kind::Support),
        card("Carl Boese", Kind::Effects),
        card("Betty Olivero", Kind::Music),
    ];
    let mut hand = cards.clone();
    hand.push(card("Lon Chaney", Kind::Star));
    let mut s = making(2, 0, &hand);
    let golem = title("The Golem");
    let mut sorted = cards.clone();
    sorted.sort_unstable();
    assert!(
        SilverScreen::legal_actions(&s, Seat(0)).contains(&Action::Make {
            cards: sorted.clone(),
            title: golem
        })
    );
    // Worth exactly 8: Safety Last! (8) is the other choice.
    assert!(
        SilverScreen::legal_actions(&s, Seat(0)).contains(&Action::Make {
            cards: sorted.clone(),
            title: title("Safety Last!")
        })
    );
    assert!(SilverScreen::apply(
        &mut s,
        Seat(0),
        &Action::Make {
            cards: sorted.clone(),
            title: title("Sunrise")
        }
    )
    .is_err());
    play(
        &mut s,
        0,
        Action::Make {
            cards: sorted,
            title: golem,
        },
    );
    assert_eq!(s.hands[0], vec![card("Lon Chaney", Kind::Star)]);
    assert!(s.titles_taken[usize::from(golem)]);
    assert!(s.movies[0][0].chip);
    assert_eq!(s.chips_left, 15);
    assert!(
        matches!(s.phase, Phase::Auction { .. }),
        "the auctions go on"
    );
}

fn movie(cards: &[(&str, Kind)], name: &str, chip: bool) -> Movie {
    Movie {
        cards: cards.iter().map(|(n, k)| card(n, *k)).collect(),
        title: title(name),
        chip,
    }
}

#[test]
fn the_last_season_hands_out_six_awards() {
    let mut s = making(3, 0, &[]);
    s.season = 3;
    s.decks[3].clear();
    s.parties[3].clear();
    s.camera = 2;
    s.movies[0] = vec![
        movie(
            &[
                ("Buster Keaton", Kind::Director),
                ("Hans Erdmann", Kind::Music),
                ("Lon Chaney", Kind::Star),
            ],
            "Sunrise",
            false,
        ),
        movie(
            &[
                ("Frank Lloyd", Kind::Director),
                ("Tom Mix", Kind::Support),
                ("Reiner Knizia", Kind::Star),
            ],
            "Nanook of the North",
            true,
        ),
    ];
    s.movies[1] = vec![movie(
        &[
            ("Raoul Walsh", Kind::Director),
            ("Carli Elinor", Kind::Music),
            ("Elgin Lessley", Kind::Camera),
        ],
        "Safety Last!",
        true,
    )];
    play(&mut s, 0, Action::Skip);
    assert!(s.over());
    assert_eq!(
        s.awards[0],
        vec![
            Award::BestHorror,
            Award::BestDrama,
            Award::WorstMovie,
            Award::BestDirectors,
            Award::MostHistorical
        ]
    );
    // Seats 0 and 1 have one chip each: seat 0 comes first clockwise from the camera (2).
    assert_eq!(s.awards[1], vec![Award::BestComedy]);
    assert!(s.awards[2].is_empty());
    assert_eq!(s.awards[0].len() + s.awards[1].len(), 6);
}
