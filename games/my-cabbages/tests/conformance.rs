use ludo_core::conformance::check;
use ludo_core::{Game, Seat, Viewer};
use my_cabbages::{Config, MyCabbages};

#[test]
fn every_table_size_conforms() {
    for players in 2..=6u8 {
        check::<MyCabbages>(&Config::default(), players, 10, 30 + u64::from(players));
    }
}

#[test]
fn one_round_conforms() {
    check::<MyCabbages>(&Config { rounds: 1 }, 3, 10, 39);
}

#[test]
fn the_view_shows_the_rolled_dice_but_not_the_seed() {
    let s = MyCabbages::new(&Config::default(), 3, 9);
    let view = serde_json::to_value(MyCabbages::view(&s, Viewer::Seat(Seat(2)))).unwrap();
    let text = view.to_string();
    for hidden in ["seed", "rolls"] {
        assert!(!text.contains(hidden), "{hidden} in {text}");
    }
    assert_eq!(view["rolled"].as_array().unwrap().len(), 3);
    assert_eq!(view["step"], serde_json::json!({"Arrange": {"seat": 0}}));
}
