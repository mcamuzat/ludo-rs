use ludo_core::conformance::check;
use nyse::{BoardOrder, Config, Nyse};

#[test]
fn nyse_conforms_at_every_table_size() {
    for players in 2..=10u8 {
        check::<Nyse>(&Config::default(), players, 12, 900 + u64::from(players));
    }
}

#[test]
fn nyse_conforms_on_a_random_board() {
    let config = Config {
        board: BoardOrder::Random,
    };
    check::<Nyse>(&config, 4, 12, 977);
}
