use ludo_core::conformance::check;
use texas_demons::{Config, TexasDemons};

#[test]
fn conforms_at_two_players() {
    check::<TexasDemons>(&Config::default(), 2, 15, 1);
}

#[test]
fn conforms_at_four_players() {
    check::<TexasDemons>(&Config::default(), 4, 10, 2);
}
