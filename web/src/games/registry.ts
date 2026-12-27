import { CollusionBoard } from "./cards/collusion/Board";
import { COLLUSION_RULES } from "./cards/collusion/rules";
import { DavidGoliathBoard } from "./cards/david-goliath/Board";
import { DAVID_GOLIATH_RULES } from "./cards/david-goliath/rules";
import { CobrasBoard } from "./cards/cobras/Board";
import { NeinNimmtBoard } from "./cards/nein-nimmt/Board";
import { TexasDemonsBoard } from "./texas-demons/Board";
import { TEXAS_DEMONS_RULES } from "./texas-demons/rules";
import { NyseBoard } from "./nyse/Board";
import { MadcapBoard } from "./madcap/Board";
import { MADCAP_RULES } from "./madcap/rules";
import { DucksInABucketBoard } from "./ducks-in-a-bucket/Board";
import { DUCKS_RULES } from "./ducks-in-a-bucket/rules";
import { MyCabbagesBoard } from "./my-cabbages/Board";
import { MY_CABBAGES_RULES } from "./my-cabbages/rules";
import { FrousseBoard } from "./frousse/Board";
import { FROUSSE_RULES } from "./frousse/rules";
import { TroisBoard } from "./trois/Board";
import { TROIS_RULES } from "./trois/rules";
import { SilverScreenBoard } from "./silver-screen/Board";
import { SILVER_SCREEN_RULES } from "./silver-screen/rules";
import { ChumBoard } from "./chum/Board";
import { CHUM_RULES } from "./chum/rules";
import { HodgePodgeBoard } from "./cards/hodge-podge/Board";
import { HODGE_PODGE_RULES } from "./cards/hodge-podge/rules";
import { FaehrteBoard } from "./cards/faehrte/Board";
import { FAEHRTE_RULES } from "./cards/faehrte/rules";
import { SisyphusBoard } from "./sisyphus/Board";
import { SISYPHUS_RULES } from "./sisyphus/rules";
import { DiamondsBoard } from "./cards/diamonds/Board";
import { DIAMONDS_RULES } from "./cards/diamonds/rules";
import { ParadeBoard } from "./cards/parade/Board";
import { PARADE_RULES } from "./cards/parade/rules";
import { BargainHunterBoard } from "./cards/bargain-hunter/Board";
import { BARGAIN_HUNTER_RULES } from "./cards/bargain-hunter/rules";
import { PlottersBoard } from "./cards/plotters/Board";
import { PLOTTERS_RULES } from "./cards/plotters/rules";
import { NYSE_RULES } from "./nyse/rules";
import { NEIN_NIMMT_RULES } from "./cards/nein-nimmt/rules";
import { CrispsBoard } from "./cards/crisps/Board";
import { CRISPS_RULES } from "./cards/crisps/rules";
import { GachaponBoard } from "./cards/gachapon/Board";
import { GACHAPON_RULES } from "./cards/gachapon/rules";
import { InflationBoard } from "./cards/inflation/Board";
import { INFLATION_RULES } from "./cards/inflation/rules";
import { BookshopBoard } from "./cards/bookshop/Board";
import { BOOKSHOP_RULES } from "./cards/bookshop/rules";
import { COBRAS_RULES } from "./cards/cobras/rules";
import { HattrickBoard } from "./cards/hattrick/Board";
import { HATTRICK_RULES } from "./cards/hattrick/rules";
import { LamarckianBoard } from "./cards/lamarckian/Board";
import { LAMARCKIAN_RULES } from "./cards/lamarckian/rules";
import { BantuBoard } from "./bantu/Board";
import { BANTU_RULES } from "./bantu/rules";
import { BlackPotBoard } from "./black-pot/Board";
import { BLACK_POT_RULES } from "./black-pot/rules";
import { ManoeverBoard } from "./manoever/Board";
import { MANOEVER_RULES } from "./manoever/rules";
import { PresidentBoard } from "./cards/president/Board";
import { PRESIDENT_RULES } from "./cards/president/rules";
import type { ComponentType } from "react";
import type { Seat } from "../engine/types";
import { AubergeBoard } from "./pairs/auberge/Board";
import { BlackstoneBoard } from "./pairs/blackstone/Board";
import { CaptainsOrdersBoard } from "./pairs/captains-orders/Board";
import { ContinuousBoard } from "./pairs/continuous/Board";
import { DeadfallBoard } from "./pairs/deadfall/Board";
import { GhostTownBoard } from "./pairs/ghost-town/Board";
import { GoblinPokerBoard } from "./pairs/goblin-poker/Board";
import { HornOfPlentyBoard } from "./pairs/horn-of-plenty/Board";
import { KittyBoard } from "./pairs/kitty/Board";
import { MonsterBoard } from "./pairs/monster/Board";
import { OctopusBoard } from "./pairs/octopus/Board";
import { PendletonBoard } from "./pairs/pendleton/Board";
import { PortBoard } from "./pairs/port/Board";
import { RocketBoard } from "./pairs/rocket/Board";
import { StarboardBoard } from "./pairs/starboard/Board";
import { SweepBoard } from "./pairs/sweep/Board";
import { TheJudgeBoard } from "./pairs/the-judge/Board";
import { BreadBasketBoard } from "./pairs/bread-basket/Board";
import { TheCaveBoard } from "./pairs/the-cave/Board";
import { PickupBoard } from "./pairs/pickup/Board";
import { MarketDayBoard } from "./pairs/market-day/Board";
import { ToTheMoonBoard } from "./pairs/to-the-moon/Board";
import { TrollGutsBoard } from "./pairs/troll-guts/Board";
import {
  AUBERGE_RULES,
  BLACKSTONE_RULES,
  CAPTAINS_ORDERS_RULES,
  CONTINUOUS_RULES,
  DEADFALL_RULES,
  GHOST_TOWN_RULES,
  GOBLIN_POKER_RULES,
  HORN_OF_PLENTY_RULES,
  KITTY_RULES,
  MONSTER_RULES,
  OCTOPUS_RULES,
  PENDLETON_RULES,
  PORT_RULES,
  ROCKET_RULES,
  STARBOARD_RULES,
  SWEEP_RULES,
  THE_JUDGE_RULES,
  BREAD_BASKET_RULES,
  THE_CAVE_RULES,
  PICKUP_RULES,
  MARKET_DAY_RULES,
  TO_THE_MOON_RULES,
  TROLL_GUTS_RULES,
  ZOMBIE_LIFE_RULES,
} from "./pairs/rules";
import { ZombieLifeBoard } from "./pairs/zombie-life/Board";
import { PennywiseBoard } from "./pennywise/Board";
import { PENNYWISE_RULES } from "./pennywise/rules";
import { MonadBoard } from "./monad/Board";
import { MONAD_RULES } from "./monad/rules";
import { RiichiBoard } from "./riichi/Board";
import { BlackViennaBoard } from "./black-vienna/Board";
import { BLACK_VIENNA_RULES } from "./black-vienna/rules";
import { CryptideBoard } from "./cryptide/Board";
import { CRYPTIDE_RULES } from "./cryptide/rules";
import { VolltrefferBoard } from "./volltreffer/Board";
import { VOLLTREFFER_RULES } from "./volltreffer/rules";
import { SiberianDiceBoard } from "./siberian-dice/Board";
import { BlackHoleBoard } from "./black-hole/Board";
import { BLACK_HOLE_RULES } from "./black-hole/rules";
import { KuroteBoard } from "./kurote/Board";
import { KUROTE_RULES } from "./kurote/rules";
import { TwixtBoard } from "./twixt/Board";
import { TWIXT_RULES } from "./twixt/rules";
import { CorporationBoard } from "./corporation/Board";
import { TigreEuphrateBoard } from "./tigre-euphrate/Board";
import { TIGRE_EUPHRATE_RULES } from "./tigre-euphrate/rules";
import { TigreEuphrateCartesBoard } from "./tigre-euphrate-cartes/Board";
import { TIGRE_EUPHRATE_CARTES_RULES } from "./tigre-euphrate-cartes/rules";
import { EnemyChocolatierBoard } from "./enemy-chocolatier/Board";
import { ENEMY_CHOCOLATIER_RULES } from "./enemy-chocolatier/rules";
import { CORPORATION_RULES } from "./corporation/rules";
import { SIBERIAN_DICE_RULES } from "./siberian-dice/rules";
import { YavalathBoard } from "./yavalath/Board";
import { ClochesSiffletsBoard } from "./cloches-sifflets/Board";
import { CLOCHES_SIFFLETS_RULES } from "./cloches-sifflets/rules";
import { RenardsMenteursBoard } from "./renards-menteurs/Board";
import { RENARDS_MENTEURS_RULES } from "./renards-menteurs/rules";
import { TatamidokuBoard } from "./tatamidoku/Board";
import { TATAMIDOKU_RULES } from "./tatamidoku/rules";
import { FiveByFifteenBoard } from "./five-by-fifteen/Board";
import { FIVE_BY_FIFTEEN_RULES } from "./five-by-fifteen/rules";
import { WuHsingBoard } from "./wu-hsing/Board";
import { WU_HSING_RULES } from "./wu-hsing/rules";

/** What every game board receives. It displays and submits; it computes nothing. */
export interface BoardProps {
  view: unknown;
  legalActions: unknown[];
  pending: Seat[];
  me: Seat | null;
  seatNames: string[];
  submit(action: unknown): void;
  /** Only in a game played on this device (against the AI or same screen). */
  assist?: LocalAssist;
}

/** What a local game offers its board. */
export interface LocalAssist {
  /** An AI sits at the table. */
  vsAi: boolean;
  /** Takes back the local player's last move (and the replies after it). */
  takeBack(): void;
}

/** How the home screen groups and illustrates a game. */
export type GameFamily = "board" | "tiles" | "pairs" | "cards" | "modern" | "coins" | "trade" | "prototype";

export interface GameUi {
  id: string;
  family: GameFamily;
  Board: ComponentType<BoardProps>;
  /** Left off the home screen; a shared link still opens it. */
  hidden?: boolean;
  /** A short reminder shown at the table. */
  rules?: string[];
  /** A one-player game, shown on the Solo tab: against an automaton, or a puzzle. */
  solo?: "automaton" | "puzzle";
}

/** Adding a game: one entry here (and one in crates/ludo-registry). */
export const GAME_UIS: GameUi[] = [
  { id: "yavalath", family: "board", Board: YavalathBoard },
  { id: "five-by-fifteen", family: "tiles", solo: "puzzle", Board: FiveByFifteenBoard, rules: FIVE_BY_FIFTEEN_RULES },
  { id: "cloches-sifflets", family: "board", solo: "puzzle", Board: ClochesSiffletsBoard, rules: CLOCHES_SIFFLETS_RULES },
  { id: "renards-menteurs", family: "board", solo: "puzzle", Board: RenardsMenteursBoard, rules: RENARDS_MENTEURS_RULES },
  { id: "tatamidoku", family: "tiles", solo: "puzzle", Board: TatamidokuBoard, rules: TATAMIDOKU_RULES },
  { id: "bantu", family: "board", Board: BantuBoard, rules: BANTU_RULES },
  { id: "black-pot", family: "board", Board: BlackPotBoard, rules: BLACK_POT_RULES },
  { id: "manoever", family: "board", Board: ManoeverBoard, rules: MANOEVER_RULES },
  { id: "siberian-dice", family: "board", Board: SiberianDiceBoard, rules: SIBERIAN_DICE_RULES },
  { id: "madcap", family: "board", Board: MadcapBoard, rules: MADCAP_RULES },
  { id: "black-hole", family: "board", Board: BlackHoleBoard, rules: BLACK_HOLE_RULES },
  { id: "twixt", family: "board", Board: TwixtBoard, rules: TWIXT_RULES },
  { id: "corporation", family: "board", Board: CorporationBoard, rules: CORPORATION_RULES },
  { id: "tigre-euphrate", family: "board", Board: TigreEuphrateBoard, rules: TIGRE_EUPHRATE_RULES },
  { id: "enemy-chocolatier", family: "board", Board: EnemyChocolatierBoard, rules: ENEMY_CHOCOLATIER_RULES },
  { id: "kurote", family: "board", Board: KuroteBoard, rules: KUROTE_RULES },
  { id: "wu-hsing", family: "board", Board: WuHsingBoard, rules: WU_HSING_RULES },
  { id: "riichi", family: "tiles", Board: RiichiBoard, hidden: true },
  { id: "pairs-continuous", family: "pairs", Board: ContinuousBoard, rules: CONTINUOUS_RULES },
  { id: "pairs-auberge", family: "pairs", Board: AubergeBoard, rules: AUBERGE_RULES },
  { id: "pairs-ghost-town", family: "pairs", Board: GhostTownBoard, rules: GHOST_TOWN_RULES },
  { id: "pairs-zombie-life", family: "pairs", Board: ZombieLifeBoard, rules: ZOMBIE_LIFE_RULES },
  { id: "pairs-goblin-poker", family: "pairs", Board: GoblinPokerBoard, rules: GOBLIN_POKER_RULES },
  { id: "pairs-to-the-moon", family: "pairs", Board: ToTheMoonBoard, rules: TO_THE_MOON_RULES },
  { id: "pairs-deadfall", family: "pairs", Board: DeadfallBoard, rules: DEADFALL_RULES },
  { id: "pairs-captains-orders", family: "pairs", Board: CaptainsOrdersBoard, rules: CAPTAINS_ORDERS_RULES },
  { id: "pairs-pendleton", family: "pairs", Board: PendletonBoard, rules: PENDLETON_RULES },
  { id: "pairs-kitty", family: "pairs", Board: KittyBoard, rules: KITTY_RULES },
  { id: "pairs-octopus", family: "pairs", Board: OctopusBoard, rules: OCTOPUS_RULES },
  { id: "pairs-port", family: "pairs", Board: PortBoard, rules: PORT_RULES },
  { id: "pairs-starboard", family: "pairs", Board: StarboardBoard, rules: STARBOARD_RULES },
  { id: "pairs-sweep", family: "pairs", Board: SweepBoard, rules: SWEEP_RULES },
  { id: "pairs-rocket", family: "pairs", Board: RocketBoard, rules: ROCKET_RULES },
  { id: "pairs-monster", family: "pairs", Board: MonsterBoard, rules: MONSTER_RULES },
  { id: "pairs-troll-guts", family: "pairs", Board: TrollGutsBoard, rules: TROLL_GUTS_RULES },
  { id: "pairs-blackstone", family: "pairs", Board: BlackstoneBoard, rules: BLACKSTONE_RULES },
  { id: "pairs-horn-of-plenty", family: "pairs", Board: HornOfPlentyBoard, rules: HORN_OF_PLENTY_RULES },
  { id: "pairs-the-judge", family: "pairs", Board: TheJudgeBoard, rules: THE_JUDGE_RULES },
  { id: "pairs-bread-basket", family: "pairs", Board: BreadBasketBoard, rules: BREAD_BASKET_RULES },
  { id: "pairs-the-cave", family: "pairs", Board: TheCaveBoard, rules: THE_CAVE_RULES },
  { id: "pairs-pickup", family: "pairs", Board: PickupBoard, rules: PICKUP_RULES },
  { id: "pairs-market-day", family: "pairs", Board: MarketDayBoard, rules: MARKET_DAY_RULES },
  { id: "cards-president", family: "cards", Board: PresidentBoard, rules: PRESIDENT_RULES },
  { id: "cards-collusion", family: "cards", Board: CollusionBoard, rules: COLLUSION_RULES },
  { id: "pennywise", family: "coins", Board: PennywiseBoard, rules: PENNYWISE_RULES },
  { id: "monad", family: "trade", Board: MonadBoard, rules: MONAD_RULES },
  { id: "nyse", family: "trade", Board: NyseBoard, rules: NYSE_RULES },
  { id: "volltreffer", family: "modern", Board: VolltrefferBoard, rules: VOLLTREFFER_RULES },
  { id: "black-vienna", family: "modern", Board: BlackViennaBoard, rules: BLACK_VIENNA_RULES },
  { id: "cryptide", family: "modern", Board: CryptideBoard, rules: CRYPTIDE_RULES },
  { id: "cards-lamarckian", family: "modern", Board: LamarckianBoard, rules: LAMARCKIAN_RULES },
  { id: "cards-hattrick", family: "modern", Board: HattrickBoard, rules: HATTRICK_RULES },
  { id: "cards-david-goliath", family: "modern", Board: DavidGoliathBoard, rules: DAVID_GOLIATH_RULES },
  { id: "cards-cobras", family: "modern", Board: CobrasBoard, rules: COBRAS_RULES },
  { id: "cards-nein-nimmt", family: "modern", Board: NeinNimmtBoard, rules: NEIN_NIMMT_RULES },
  { id: "cards-crisps", family: "modern", Board: CrispsBoard, rules: CRISPS_RULES },
  { id: "cards-gachapon-trick", family: "modern", Board: GachaponBoard, rules: GACHAPON_RULES },
  { id: "cards-inflation", family: "modern", Board: InflationBoard, rules: INFLATION_RULES },
  { id: "cards-american-bookshop", family: "modern", Board: BookshopBoard, rules: BOOKSHOP_RULES },
  { id: "texas-demons", family: "modern", Board: TexasDemonsBoard, rules: TEXAS_DEMONS_RULES },
  { id: "ducks-in-a-bucket", family: "modern", Board: DucksInABucketBoard, rules: DUCKS_RULES },
  { id: "my-cabbages", family: "modern", Board: MyCabbagesBoard, rules: MY_CABBAGES_RULES },
  { id: "frousse", family: "modern", Board: FrousseBoard, rules: FROUSSE_RULES },
  { id: "silver-screen", family: "modern", Board: SilverScreenBoard, rules: SILVER_SCREEN_RULES },
  { id: "chum", family: "modern", Board: ChumBoard, rules: CHUM_RULES },
  { id: "cards-hodge-podge", family: "modern", Board: HodgePodgeBoard, rules: HODGE_PODGE_RULES },
  { id: "cards-faehrte", family: "modern", Board: FaehrteBoard, rules: FAEHRTE_RULES },
  { id: "sisyphus", family: "modern", Board: SisyphusBoard, rules: SISYPHUS_RULES },
  { id: "cards-diamonds", family: "modern", Board: DiamondsBoard, rules: DIAMONDS_RULES },
  { id: "cards-parade", family: "modern", Board: ParadeBoard, rules: PARADE_RULES },
  { id: "cards-bargain-hunter", family: "modern", Board: BargainHunterBoard, rules: BARGAIN_HUNTER_RULES },
  { id: "cards-plotters", family: "modern", Board: PlottersBoard, rules: PLOTTERS_RULES },
  { id: "sisyphus-solo", family: "modern", solo: "puzzle", Board: SisyphusBoard, rules: SISYPHUS_RULES },
  { id: "tigre-euphrate-cartes", family: "modern", Board: TigreEuphrateCartesBoard, rules: TIGRE_EUPHRATE_CARTES_RULES },
  { id: "trois", family: "prototype", Board: TroisBoard, rules: TROIS_RULES },
];

export function gameUi(id: string): GameUi | undefined {
  return GAME_UIS.find((g) => g.id === id);
}
