use cards::president::{Config, Jokers, President};
use ludo_core::conformance::check;

#[test]
fn president_conforms_at_every_table_size() {
    for players in 4..=7u8 {
        check::<President>(&Config::default(), players, 20, 100 + u64::from(players));
    }
}

#[test]
fn president_conforms_with_every_variant() {
    let all = Config {
        rounds: 3,
        revolution: true,
        no_finish_on_two: true,
        jokers: Jokers::Wild,
    };
    check::<President>(&all, 4, 20, 7);
    check::<President>(&all, 5, 15, 8);
    let strong = Config {
        jokers: Jokers::High,
        revolution: true,
        ..Config::default()
    };
    check::<President>(&strong, 6, 15, 9);
}

#[test]
fn collusion_conforms() {
    use cards::collusion::{Collusion, Config as CollusionConfig};
    check::<Collusion>(&CollusionConfig::default(), 4, 10, 21);
    check::<Collusion>(&CollusionConfig { target: 50 }, 4, 10, 22);
}

#[test]
fn lamarckian_conforms_at_every_table_size() {
    use cards::lamarckian::{Config as LamarckianConfig, Lamarckian};
    for players in 2..=6u8 {
        check::<Lamarckian>(
            &LamarckianConfig::default(),
            players,
            8,
            30 + u64::from(players),
        );
    }
    check::<Lamarckian>(&LamarckianConfig { competitions: 1 }, 3, 10, 41);
}

#[test]
fn hattrick_conforms_at_every_table_size() {
    use cards::hattrick::{Config as HattrickConfig, Hattrick};
    for players in 4..=6u8 {
        check::<Hattrick>(
            &HattrickConfig::default(),
            players,
            6,
            50 + u64::from(players),
        );
    }
}

#[test]
fn david_goliath_conforms_at_every_table_size() {
    use cards::david_goliath::{Config as DavidGoliathConfig, DavidGoliath};
    for players in 3..=6u8 {
        check::<DavidGoliath>(
            &DavidGoliathConfig::default(),
            players,
            4,
            60 + u64::from(players),
        );
    }
}

#[test]
fn cobras_conforms_at_every_table_size() {
    use cards::cobras::{Cobras, Config as CobrasConfig, DummyPile};
    for players in 2..=5u8 {
        check::<Cobras>(
            &CobrasConfig::default(),
            players,
            3,
            70 + u64::from(players),
        );
    }
    let hidden = CobrasConfig {
        dummy: DummyPile::Hidden,
    };
    check::<Cobras>(&hidden, 2, 3, 79);
}

#[test]
fn nein_nimmt_conforms() {
    use cards::nein_nimmt::{Config as NeinConfig, NeinNimmt};
    check::<NeinNimmt>(&NeinConfig::default(), 2, 30, 61);
}

#[test]
fn crisps_conforms() {
    use cards::crisps::{Config as CrispsConfig, Crisps};
    check::<Crisps>(&CrispsConfig::default(), 2, 30, 83);
}

#[test]
fn gachapon_conforms_at_every_table_size() {
    use cards::gachapon::{Config as GachaConfig, Gachapon};
    for players in 2..=4u8 {
        check::<Gachapon>(
            &GachaConfig::default(),
            players,
            10,
            90 + u64::from(players),
        );
    }
}

#[test]
fn inflation_conforms_at_every_table_size() {
    use cards::inflation::{Config as InflationConfig, Inflation};
    for players in 3..=4u8 {
        check::<Inflation>(
            &InflationConfig::default(),
            players,
            8,
            110 + u64::from(players),
        );
    }
}

#[test]
fn american_bookshop_conforms_at_every_table_size() {
    use cards::bookshop::{Bookshop, Config as BookshopConfig};
    for players in 3..=5u8 {
        check::<Bookshop>(
            &BookshopConfig::default(),
            players,
            8,
            120 + u64::from(players),
        );
    }
}

#[test]
fn hodge_podge_conforms() {
    use cards::hodge_podge::{Config as HpConfig, HodgePodge};
    check::<HodgePodge>(&HpConfig::default(), 4, 20, 41);
    check::<HodgePodge>(&HpConfig { ringers: true }, 4, 15, 42);
}

#[test]
fn faehrte_conforms_at_every_table_size_and_with_jokers() {
    use cards::faehrte::{Config as FaehrteConfig, Faehrte};
    for players in 3..=4u8 {
        for jokers in [false, true] {
            check::<Faehrte>(
                &FaehrteConfig { jokers },
                players,
                4,
                90 + u64::from(players),
            );
        }
    }
}

#[test]
fn diamonds_conforms_at_every_table_size() {
    use cards::diamonds::{Config as DConfig, Diamonds};
    for players in 2..=6u8 {
        check::<Diamonds>(&DConfig::default(), players, 4, 130 + u64::from(players));
    }
}

#[test]
fn diamonds_conforms_with_its_variants() {
    use cards::diamonds::{Config as DConfig, Diamonds};
    for players in 2..=5u8 {
        let config = DConfig {
            perfect: true,
            partners: false,
        };
        check::<Diamonds>(&config, players, 3, 140 + u64::from(players));
    }
    for players in [4u8, 6] {
        let config = DConfig {
            perfect: false,
            partners: true,
        };
        check::<Diamonds>(&config, players, 3, 150 + u64::from(players));
    }
    let config = DConfig {
        perfect: true,
        partners: true,
    };
    check::<Diamonds>(&config, 4, 3, 160);
}

#[test]
fn parade_conforms_at_every_table_size() {
    use cards::parade::{Config as PConfig, Parade};
    for players in 2..=6u8 {
        check::<Parade>(&PConfig::default(), players, 6, 170 + u64::from(players));
    }
}

#[test]
fn bargain_hunter_conforms_at_every_table_size() {
    use cards::bargain_hunter::{BargainHunter, Config as BhConfig};
    for players in 3..=4u8 {
        check::<BargainHunter>(&BhConfig::default(), players, 4, 170 + u64::from(players));
    }
}

#[test]
fn plotters_conforms_at_every_table_size() {
    use cards::plotters::{Config as PConfig, Plotters};
    for players in 4..=6u8 {
        check::<Plotters>(&PConfig::default(), players, 4, 170 + u64::from(players));
    }
}
