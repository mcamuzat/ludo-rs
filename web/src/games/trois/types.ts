// Mirrors games/trois/src (View, Face, HandCard, RoundView, Action, Card).

export type TroisCard =
  | "Brute"
  | "Rempart"
  | "Elan"
  | "Riposte"
  | "Echo"
  | "Sangsue"
  | "Poison"
  | "Voleur"
  | "Pacte"
  | "Patience"
  | "Esquive"
  | "Sablier";

export type TroisAction = { Take: { card: TroisCard } } | { Play: { card: TroisCard } } | "Next";

export interface Stats {
  attack: number;
  shield: number;
}

/** A card with its printed values. */
export interface Face extends Stats {
  card: TroisCard;
}

export interface HandCard {
  face: Face;
  /** Its values if played now. */
  now: Stats;
  playable: boolean;
}

export interface TroisRound {
  cards: Face[];
  stats: Stats[];
  /** Lives after the round. */
  lives: number[];
}

export interface TroisView {
  me: number | null;
  phase: "Draft" | "Opening" | "Round" | "Review" | "Over";
  duel: number;
  target: number;
  wins: number[];
  chooser: number;
  round: number;
  maxRounds: number;
  lives: number[];
  offer: Face[];
  hand: HandCard[];
  /** What everybody knows of each deck; all of it once the duel is over. */
  known: Face[][];
  secret: number[];
  previous: (Face | null)[];
  played: boolean[];
  /** The chooser's face-up card of the first round. */
  opened: Face | null;
  myChoice: TroisCard | null;
  rounds: TroisRound[];
  duelWinner: number | null;
  over: boolean;
  winners: number[];
}
