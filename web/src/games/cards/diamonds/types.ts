// Mirrors games/cards/src/diamonds (View, TeamView, TrickView, Played,
// SuitAction, Effect, Cause, Phase, Card, Suit, Action).

export type DmSuit = "Diamonds" | "Hearts" | "Spades" | "Clubs";

export interface DmCard {
  suit: DmSuit;
  /** 1 to 15. */
  value: number;
}

export type DmAction = { PassCount: number } | { Pass: DmCard[] } | { Play: DmCard } | { Steal: number };

export type DmPhase = "PassCount" | "Passing" | "Trick" | "Over";

export interface Played {
  seat: number;
  card: DmCard;
}

export type Effect = "ToVault" | "ToShowroom" | "Secured" | { Stole: number } | "Nothing";

export type Cause = "Discard" | "Trick" | "Majority" | "NoTrick";

export interface SuitAction {
  seat: number;
  suit: DmSuit;
  cause: Cause;
  effect: Effect;
}

export interface TeamView {
  seats: number[];
  showroom: number;
  /** Secret: the viewer's team's, everyone's once over. */
  vault: number | null;
  score: number | null;
}

export interface DmView {
  players: number;
  partners: boolean;
  round: number;
  rounds: number;
  dealer: number;
  phase: DmPhase;
  passCount: number;
  hand: DmCard[];
  handSizes: number[];
  chosen: DmCard[] | null;
  passed: DmCard[];
  received: DmCard[];
  leader: number;
  turn: number | null;
  trick: Played[];
  led: DmSuit | null;
  lastTrick: { plays: Played[]; winner: number } | null;
  tricks: number[];
  /** By seat, then ♦ ♥ ♠ ♣. */
  taken: number[][];
  teamOf: number[];
  teams: TeamView[];
  stealing: number | null;
  recent: SuitAction[];
  over: boolean;
  winners: number[];
}
