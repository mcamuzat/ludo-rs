use ducks_in_a_bucket::{Config, DucksInABucket};
use ludo_core::conformance::check;
use ludo_core::{Game, Seat, Viewer};

#[test]
fn every_table_size_conforms() {
    for players in 2..=6u8 {
        check::<DucksInABucket>(&Config::default(), players, 10, 70 + u64::from(players));
    }
}

#[test]
fn two_laps_conform() {
    check::<DucksInABucket>(&Config { laps: 2 }, 3, 8, 79);
}

#[test]
fn the_view_shows_the_roll_but_not_the_seed() {
    let s = DucksInABucket::new(&Config::default(), 3, 9);
    let view = serde_json::to_value(DucksInABucket::view(&s, Viewer::Seat(Seat(2)))).unwrap();
    let text = view.to_string();
    for hidden in ["seed", "rolls"] {
        assert!(!text.contains(hidden), "{hidden} in {text}");
    }
    assert_eq!(view["pool"].as_array().unwrap().len(), 5);
    assert_eq!(view["rounds"], 3);
    assert_eq!(view["step"], "Rolled");
}
