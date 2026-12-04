use chum::{Chum, Config};
use ludo_core::conformance::check;
use ludo_core::{Game, Seat, Viewer};

#[test]
fn every_table_size_conforms() {
    for players in 2..=6u8 {
        check::<Chum>(&Config::default(), players, 10, 90 + u64::from(players));
    }
}

#[test]
fn the_view_shows_the_ponds_but_not_the_seed() {
    let s = Chum::new(&Config::default(), 3, 9);
    let view = serde_json::to_value(Chum::view(&s, Viewer::Seat(Seat(2)))).unwrap();
    let text = view.to_string();
    for hidden in ["seed", "rolls"] {
        assert!(!text.contains(hidden), "{hidden} in {text}");
    }
    assert_eq!(view["ponds"].as_array().unwrap().len(), 3);
    assert_eq!(view["ponds"][0].as_array().unwrap().len(), 6);
    assert_eq!(view["finalTurns"], serde_json::Value::Null);
}
