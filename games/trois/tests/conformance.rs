use ludo_core::conformance::check;
use trois::{Config, Trois};

#[test]
fn two_players_conform() {
    check::<Trois>(&Config::default(), 2, 60, 3);
}
