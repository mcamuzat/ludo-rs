use frousse::{Config, Frousse};
use ludo_core::conformance::check;
use ludo_core::{Game, Seat, Viewer};

#[test]
fn every_table_size_conforms() {
    for players in 2..=5u8 {
        check::<Frousse>(&Config::default(), players, 12, 40 + u64::from(players));
    }
}

#[test]
fn the_view_shows_backs_but_not_the_seed() {
    let s = Frousse::new(&Config::default(), 3, 9);
    let view = serde_json::to_value(Frousse::view(&s, Viewer::Seat(Seat(2)))).unwrap();
    let text = view.to_string();
    for hidden in ["seed", "shuffles"] {
        assert!(!text.contains(hidden), "{hidden} in {text}");
    }
    assert_eq!(view["piles"][0]["size"], 18);
    assert_eq!(view["piles"][1]["size"], 18);
    assert_eq!(view["journeys"], 3);
}
