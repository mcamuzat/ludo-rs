use ludo_core::conformance::check;
use ludo_core::{Game, Seat, Viewer};
use sisyphus::{Config, Sisyphus, SisyphusSolo};

#[test]
fn every_table_size_conforms() {
    for players in 2..=6u8 {
        check::<Sisyphus>(&Config::default(), players, 10, 60 + u64::from(players));
    }
}

#[test]
fn the_solo_game_conforms() {
    check::<SisyphusSolo>(&Config::default(), 1, 20, 59);
}

#[test]
fn the_view_shows_the_boulders_but_not_the_seed() {
    let s = Sisyphus::new(&Config::default(), 3, 9);
    let view = serde_json::to_value(Sisyphus::view(&s, Viewer::Seat(Seat(2)))).unwrap();
    let text = view.to_string();
    for hidden in ["seed", "rolls"] {
        assert!(!text.contains(hidden), "{hidden} in {text}");
    }
    assert_eq!(view["weights"], serde_json::json!([5, 5, 5]));
    assert_eq!(view["choices"].as_array().unwrap().len(), 11);
    assert_eq!(view["mayWorkHarder"], false);
}
