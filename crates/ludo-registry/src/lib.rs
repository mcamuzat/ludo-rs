//! Every game of the platform. Adding a game: one `static` and one entry in `GAMES`.

use ludo_core::{AnyGame, GameEntry, LudoError};

static YAVALATH: GameEntry<yavalath::Yavalath> = GameEntry::new();
static RIICHI: GameEntry<riichi::Riichi> = GameEntry::new();
static PAIRS_CONTINUOUS: GameEntry<pairs::ContinuousPairs> = GameEntry::new();
static PAIRS_AUBERGE: GameEntry<pairs::Auberge> = GameEntry::new();
static PAIRS_GHOST_TOWN: GameEntry<pairs::GhostTown> = GameEntry::new();
static PAIRS_ZOMBIE_LIFE: GameEntry<pairs::ZombieLife> = GameEntry::new();
static PAIRS_GOBLIN_POKER: GameEntry<pairs::GoblinPoker> = GameEntry::new();
static PAIRS_TO_THE_MOON: GameEntry<pairs::ToTheMoon> = GameEntry::new();
static PAIRS_DEADFALL: GameEntry<pairs::Deadfall> = GameEntry::new();
static PAIRS_CAPTAINS_ORDERS: GameEntry<pairs::CaptainsOrders> = GameEntry::new();
static PAIRS_PENDLETON: GameEntry<pairs::Pendleton> = GameEntry::new();
static PAIRS_KITTY: GameEntry<pairs::Kitty> = GameEntry::new();
static PAIRS_OCTOPUS: GameEntry<pairs::Octopus> = GameEntry::new();
static PAIRS_PORT: GameEntry<pairs::Port> = GameEntry::new();
static PAIRS_STARBOARD: GameEntry<pairs::Starboard> = GameEntry::new();
static PAIRS_SWEEP: GameEntry<pairs::Sweep> = GameEntry::new();
static PAIRS_ROCKET: GameEntry<pairs::Rocket> = GameEntry::new();
static PAIRS_MONSTER: GameEntry<pairs::Monster> = GameEntry::new();
static PAIRS_TROLL_GUTS: GameEntry<pairs::TrollGuts> = GameEntry::new();
static PAIRS_BLACKSTONE: GameEntry<pairs::Blackstone> = GameEntry::new();
static PAIRS_HORN_OF_PLENTY: GameEntry<pairs::HornOfPlenty> = GameEntry::new();
static PAIRS_THE_JUDGE: GameEntry<pairs::TheJudge> = GameEntry::new();
static PAIRS_BREAD_BASKET: GameEntry<pairs::BreadBasket> = GameEntry::new();
static PAIRS_THE_CAVE: GameEntry<pairs::TheCave> = GameEntry::new();
static PAIRS_PICKUP: GameEntry<pairs::Pickup> = GameEntry::new();
static PAIRS_MARKET_DAY: GameEntry<pairs::MarketDay> = GameEntry::new();
static CARDS_PRESIDENT: GameEntry<cards::President> = GameEntry::new();
static CARDS_COLLUSION: GameEntry<cards::Collusion> = GameEntry::new();
static CARDS_LAMARCKIAN: GameEntry<cards::Lamarckian> = GameEntry::new();
static CARDS_HATTRICK: GameEntry<cards::Hattrick> = GameEntry::new();
static CARDS_DAVID_GOLIATH: GameEntry<cards::DavidGoliath> = GameEntry::new();
static CARDS_COBRAS: GameEntry<cards::Cobras> = GameEntry::new();
static CARDS_NEIN_NIMMT: GameEntry<cards::NeinNimmt> = GameEntry::new();
static CARDS_CRISPS: GameEntry<cards::Crisps> = GameEntry::new();
static CARDS_GACHAPON: GameEntry<cards::Gachapon> = GameEntry::new();
static CARDS_INFLATION: GameEntry<cards::Inflation> = GameEntry::new();
static CARDS_BOOKSHOP: GameEntry<cards::Bookshop> = GameEntry::new();
static PENNYWISE: GameEntry<pennywise::Pennywise> = GameEntry::new();
static BANTU: GameEntry<bantu::Bantu> = GameEntry::new();
static MONAD: GameEntry<monad::Monad> = GameEntry::new();
static VOLLTREFFER: GameEntry<volltreffer::Volltreffer> = GameEntry::new();
static BLACK_VIENNA: GameEntry<black_vienna::BlackVienna> = GameEntry::new();
static CRYPTIDE: GameEntry<cryptide::Cryptide> = GameEntry::new();
static BLACK_POT: GameEntry<black_pot::BlackPot> = GameEntry::new();
static MANOEVER: GameEntry<manoever::Manoever> = GameEntry::new();
static SIBERIAN_DICE: GameEntry<siberian_dice::SiberianDice> = GameEntry::new();
static BLACK_HOLE: GameEntry<black_hole::BlackHole> = GameEntry::new();
static CORPORATION: GameEntry<corporation::Corporation> = GameEntry::new();
static TWIXT: GameEntry<twixt::Twixt> = GameEntry::new();
static TIGRE_EUPHRATE: GameEntry<tigre_euphrate::TigreEuphrate> = GameEntry::new();
static TIGRE_EUPHRATE_CARTES: GameEntry<tigre_euphrate_cartes::TigreEuphrateCartes> =
    GameEntry::new();
static ENEMY_CHOCOLATIER: GameEntry<enemy_chocolatier::EnemyChocolatier> = GameEntry::new();
static KUROTE: GameEntry<kurote::Kurote> = GameEntry::new();
static FIVE_BY_FIFTEEN: GameEntry<five_by_fifteen::FiveByFifteen> = GameEntry::new();
static CLOCHES_SIFFLETS: GameEntry<cloches_sifflets::ClochesSifflets> = GameEntry::new();
static RENARDS_MENTEURS: GameEntry<renards_menteurs::RenardsMenteurs> = GameEntry::new();
static TATAMIDOKU: GameEntry<tatamidoku::Tatamidoku> = GameEntry::new();
static WU_HSING: GameEntry<wu_hsing::WuHsing> = GameEntry::new();
static TEXAS_DEMONS: GameEntry<texas_demons::TexasDemons> = GameEntry::new();
static NYSE: GameEntry<nyse::Nyse> = GameEntry::new();
static MADCAP: GameEntry<madcap::Madcap> = GameEntry::new();
static DUCKS_IN_A_BUCKET: GameEntry<ducks_in_a_bucket::DucksInABucket> = GameEntry::new();
static MY_CABBAGES: GameEntry<my_cabbages::MyCabbages> = GameEntry::new();
static FROUSSE: GameEntry<frousse::Frousse> = GameEntry::new();
static TROIS: GameEntry<trois::Trois> = GameEntry::new();
static SILVER_SCREEN: GameEntry<silver_screen::SilverScreen> = GameEntry::new();
static CHUM: GameEntry<chum::Chum> = GameEntry::new();
static CARDS_HODGE_PODGE: GameEntry<cards::HodgePodge> = GameEntry::new();
static CARDS_DIAMONDS: GameEntry<cards::Diamonds> = GameEntry::new();
static CARDS_PARADE: GameEntry<cards::Parade> = GameEntry::new();
static CARDS_BARGAIN_HUNTER: GameEntry<cards::BargainHunter> = GameEntry::new();
static CARDS_PLOTTERS: GameEntry<cards::Plotters> = GameEntry::new();
static CARDS_FAEHRTE: GameEntry<cards::Faehrte> = GameEntry::new();
static SISYPHUS: GameEntry<sisyphus::Sisyphus> = GameEntry::new();
static SISYPHUS_SOLO: GameEntry<sisyphus::SisyphusSolo> = GameEntry::new();

pub static GAMES: &[&dyn AnyGame] = &[
    &YAVALATH,
    &RIICHI,
    &PAIRS_CONTINUOUS,
    &PAIRS_AUBERGE,
    &PAIRS_GHOST_TOWN,
    &PAIRS_ZOMBIE_LIFE,
    &PAIRS_GOBLIN_POKER,
    &PAIRS_TO_THE_MOON,
    &PAIRS_DEADFALL,
    &PAIRS_CAPTAINS_ORDERS,
    &PAIRS_PENDLETON,
    &PAIRS_KITTY,
    &PAIRS_OCTOPUS,
    &PAIRS_PORT,
    &PAIRS_STARBOARD,
    &PAIRS_SWEEP,
    &PAIRS_ROCKET,
    &PAIRS_MONSTER,
    &PAIRS_TROLL_GUTS,
    &PAIRS_BLACKSTONE,
    &PAIRS_HORN_OF_PLENTY,
    &PAIRS_THE_JUDGE,
    &PAIRS_BREAD_BASKET,
    &PAIRS_THE_CAVE,
    &PAIRS_PICKUP,
    &PAIRS_MARKET_DAY,
    &CARDS_PRESIDENT,
    &CARDS_COLLUSION,
    &CARDS_LAMARCKIAN,
    &CARDS_HATTRICK,
    &CARDS_DAVID_GOLIATH,
    &CARDS_COBRAS,
    &CARDS_NEIN_NIMMT,
    &CARDS_CRISPS,
    &CARDS_GACHAPON,
    &CARDS_INFLATION,
    &CARDS_BOOKSHOP,
    &PENNYWISE,
    &BANTU,
    &MONAD,
    &VOLLTREFFER,
    &BLACK_VIENNA,
    &CRYPTIDE,
    &BLACK_POT,
    &MANOEVER,
    &SIBERIAN_DICE,
    &BLACK_HOLE,
    &CORPORATION,
    &TWIXT,
    &TIGRE_EUPHRATE,
    &TIGRE_EUPHRATE_CARTES,
    &ENEMY_CHOCOLATIER,
    &KUROTE,
    &FIVE_BY_FIFTEEN,
    &RENARDS_MENTEURS,
    &CLOCHES_SIFFLETS,
    &TATAMIDOKU,
    &WU_HSING,
    &TEXAS_DEMONS,
    &NYSE,
    &MADCAP,
    &DUCKS_IN_A_BUCKET,
    &MY_CABBAGES,
    &FROUSSE,
    &SILVER_SCREEN,
    &CHUM,
    &CARDS_HODGE_PODGE,
    &CARDS_FAEHRTE,
    &SISYPHUS,
    &SISYPHUS_SOLO,
    &CARDS_DIAMONDS,
    &CARDS_PARADE,
    &CARDS_BARGAIN_HUNTER,
    &CARDS_PLOTTERS,
    &TROIS,
];

pub fn find(id: &str) -> Result<&'static dyn AnyGame, LudoError> {
    ludo_core::find(GAMES, id)
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use serde_json::Value;

    use super::*;

    #[test]
    fn five_by_fifteen_is_solo() {
        assert_eq!(find("five-by-fifteen").unwrap().player_counts(), vec![1]);
    }

    #[test]
    fn renards_menteurs_is_solo() {
        assert_eq!(find("renards-menteurs").unwrap().player_counts(), vec![1]);
    }

    #[test]
    fn cloches_sifflets_is_solo() {
        assert_eq!(find("cloches-sifflets").unwrap().player_counts(), vec![1]);
    }

    #[test]
    fn tatamidoku_is_solo() {
        assert_eq!(find("tatamidoku").unwrap().player_counts(), vec![1]);
    }

    #[test]
    fn david_goliath_is_for_three_to_six() {
        assert_eq!(
            find("cards-david-goliath").unwrap().player_counts(),
            vec![3, 4, 5, 6]
        );
    }

    #[test]
    fn cobras_is_for_two_to_five() {
        assert_eq!(
            find("cards-cobras").unwrap().player_counts(),
            vec![2, 3, 4, 5]
        );
    }

    #[test]
    fn tigre_euphrate_is_for_two_to_four() {
        assert_eq!(
            find("tigre-euphrate").unwrap().player_counts(),
            vec![2, 3, 4]
        );
    }

    #[test]
    fn enemy_chocolatier_is_for_two_to_six() {
        assert_eq!(
            find("enemy-chocolatier").unwrap().player_counts(),
            vec![2, 3, 4, 5, 6]
        );
    }

    #[test]
    fn twixt_is_for_two() {
        assert_eq!(find("twixt").unwrap().player_counts(), vec![2]);
    }

    #[test]
    fn corporation_is_for_two_to_four() {
        assert_eq!(find("corporation").unwrap().player_counts(), vec![2, 3, 4]);
    }

    #[test]
    fn tigre_euphrate_cartes_is_for_two_to_four() {
        assert_eq!(
            find("tigre-euphrate-cartes").unwrap().player_counts(),
            vec![2, 3, 4]
        );
    }

    #[test]
    fn nyse_is_for_two_to_ten() {
        assert_eq!(
            find("nyse").unwrap().player_counts(),
            (2..=10).collect::<Vec<u8>>()
        );
    }

    #[test]
    fn madcap_is_for_two() {
        assert_eq!(find("madcap").unwrap().player_counts(), vec![2]);
    }

    #[test]
    fn dice_games_are_for_two_to_six() {
        for id in ["ducks-in-a-bucket", "my-cabbages"] {
            assert_eq!(
                find(id).unwrap().player_counts(),
                (2..=6).collect::<Vec<u8>>()
            );
        }
    }

    #[test]
    fn texas_demons_is_for_two_or_four() {
        assert_eq!(find("texas-demons").unwrap().player_counts(), vec![2, 4]);
    }

    #[test]
    fn gachapon_is_for_two_to_four() {
        assert_eq!(
            find("cards-gachapon-trick").unwrap().player_counts(),
            vec![2, 3, 4]
        );
    }

    #[test]
    fn inflation_is_for_three_or_four() {
        assert_eq!(find("cards-inflation").unwrap().player_counts(), vec![3, 4]);
    }

    #[test]
    fn american_bookshop_is_for_three_to_five() {
        assert_eq!(
            find("cards-american-bookshop").unwrap().player_counts(),
            vec![3, 4, 5]
        );
    }

    #[test]
    fn parade_is_for_two_to_six() {
        assert_eq!(
            find("cards-parade").unwrap().player_counts(),
            vec![2, 3, 4, 5, 6]
        );
    }

    #[test]
    fn bargain_hunter_is_for_three_or_four() {
        assert_eq!(
            find("cards-bargain-hunter").unwrap().player_counts(),
            vec![3, 4]
        );
    }

    #[test]
    fn crisps_is_for_two() {
        assert_eq!(find("cards-crisps").unwrap().player_counts(), vec![2]);
    }

    #[test]
    fn nein_nimmt_is_for_two() {
        assert_eq!(find("cards-nein-nimmt").unwrap().player_counts(), vec![2]);
    }

    #[test]
    fn wu_hsing_is_for_two_to_four() {
        assert_eq!(find("wu-hsing").unwrap().player_counts(), vec![2, 3, 4]);
    }

    #[test]
    fn black_hole_is_for_two() {
        assert_eq!(find("black-hole").unwrap().player_counts(), vec![2]);
    }

    #[test]
    fn siberian_dice_is_for_two() {
        assert_eq!(find("siberian-dice").unwrap().player_counts(), vec![2]);
    }

    #[test]
    fn black_pot_offers_two_or_four_players() {
        assert_eq!(find("black-pot").unwrap().player_counts(), vec![2, 4]);
        assert_eq!(find("bantu").unwrap().player_counts(), vec![2, 3, 4]);
        assert_eq!(find("manoever").unwrap().player_counts(), vec![2, 3, 4]);
    }

    #[test]
    fn ids_are_unique_and_every_game_starts() {
        let ids: HashSet<&str> = GAMES.iter().map(|g| g.meta().id).collect();
        assert_eq!(ids.len(), GAMES.len());
        for game in GAMES {
            let meta = game.meta();
            assert!(!game.player_counts().is_empty(), "{}", meta.id);
            for players in game.player_counts() {
                let m = game.new_match(Value::Null, players, 1).unwrap();
                assert!(!m.pending().is_empty(), "{} à {players}", meta.id);
            }
        }
    }
}
