use ludo_core::conformance::check;
use ludo_core::{Game, Seat, Viewer};
use silver_screen::{Config, SilverScreen};

#[test]
fn every_table_size_conforms() {
    for players in 2..=4u8 {
        check::<SilverScreen>(&Config::default(), players, 6, 30 + u64::from(players));
    }
}

#[test]
fn the_view_hides_the_money_of_the_others_and_the_seed() {
    let s = SilverScreen::new(&Config::default(), 3, 9);
    let view = serde_json::to_value(SilverScreen::view(&s, Viewer::Seat(Seat(1)))).unwrap();
    assert!(!view.to_string().contains("seed"));
    assert_eq!(view["seats"][1]["money"], 12);
    assert_eq!(view["seats"][0]["money"], serde_json::Value::Null);
    assert_eq!(view["decks"], serde_json::json!([11, 14, 14, 14]));
    assert_eq!(view["parties"][3].as_array().unwrap().len(), 3);
}

#[test]
fn the_phase_reads_in_camel_case() {
    let s = SilverScreen::new(&Config::default(), 2, 9);
    let view = serde_json::to_value(SilverScreen::view(&s, Viewer::Spectator)).unwrap();
    assert_eq!(view["phase"]["Auction"]["toAct"], 0);
    assert_eq!(view["phase"]["Auction"]["lot"].as_array().unwrap().len(), 3);
    assert_eq!(view["cards"][0]["kind"], "Director");
    assert_eq!(view["titles"][23]["value"], 18);
}
