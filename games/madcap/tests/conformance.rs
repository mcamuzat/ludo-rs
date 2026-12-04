use ludo_core::conformance::check;
use ludo_core::{Game, Seat, Viewer};
use madcap::{Config, Madcap};

#[test]
fn two_players_conform() {
    check::<Madcap>(&Config::default(), 2, 40, 61);
}

#[test]
fn the_view_starts_with_twelve_dice_and_the_barrels_outside() {
    let s = Madcap::new(&Config::default(), 2, 9);
    let view = serde_json::to_value(Madcap::view(&s, Viewer::Seat(Seat(1)))).unwrap();
    assert_eq!(view["dice"].as_array().unwrap().len(), 12);
    assert_eq!(view["barrels"], serde_json::json!([null, null, null]));
    assert_eq!(view["turnsLeft"], 12);
    assert_eq!(view["winners"], serde_json::json!([]));
}
