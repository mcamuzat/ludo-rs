// Mirrors games/ducks-in-a-bucket/src (View, InningView, RoundView, Step,
// Event, Category, Action).

export type DucksAction = { Promote: number[] } | { Decline: number } | "Stop" | "Reroll";

export type Step = "Rolled" | "Promoted";

export type Category =
  | "NoPair"
  | "OnePair"
  | "TwoPair"
  | "ThreeOfAKind"
  | "FullHouse"
  | "Straight"
  | "FourOfAKind"
  | "FiveOfAKind";

export interface InningView {
  bucket: number[];
  lost: boolean;
  category: Category | null;
  /** The dice read as the hand, wild 2s turned into their best value. */
  hand: number[];
}

export interface RoundView {
  first: number;
  innings: InningView[];
  points: number[];
}

export type Event =
  | { Promoted: { seat: number; dice: number[] } }
  | { Declined: { seat: number; discard: number } }
  | { Stopped: { seat: number } }
  | { Lost: { seat: number } };

export interface DucksView {
  players: number;
  round: number;
  rounds: number;
  first: number;
  turn: number;
  step: Step;
  pool: number[];
  boss: number;
  bucket: number[];
  bucketCategory: Category | null;
  bucketHand: number[];
  innings: (InningView | null)[];
  scores: number[];
  history: RoundView[];
  last: Event | null;
  over: boolean;
  winners: number[];
}
