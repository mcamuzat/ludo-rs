// Mirrors games/cards/src/inflation (View, Action).

/** 1 to 10. */
export type InCard = number;

export type InAction = { Bid: { tricks: number } } | { Play: { card: InCard } };

export interface HandScore {
  bid: number;
  tricks: number;
  points: number;
  /** Took the most tricks without hitting the bid: nothing. */
  busted: boolean;
}

export interface InView {
  me: number | null;
  hand: InCard[];
  handCounts: number[];
  bids: (number | null)[];
  /** Oldest first. */
  rows: InCard[][];
  /** As printed. */
  numbers: string[];
  trick: [number, InCard][];
  lastTrick: [[number, InCard][], number] | null;
  tricks: number[];
  projected: HandScore[];
  totals: number[];
  history: HandScore[][];
  dealer: number;
  /** From 1. */
  handNo: number;
  hands: number;
  trickNo: number;
  bidding: boolean;
  turn: number | null;
  legal: InAction[];
}
