// Mirrors games/cards/src/bookshop (View, Action).

export interface BkCard {
  /** 0 beige, 1 green, 2 blue, 3 red. */
  suit: number;
  /** 0 to 11. */
  value: number;
}

export type BkAction = { Play: { card: BkCard } } | { Add: { card: BkCard } } | "Done" | { ChooseDealer: { seat: number } };

export interface LastTrick {
  cards: [number, BkCard][];
  winner: number;
  byLimit: boolean;
}

export interface RoundScore {
  counts: number[];
  majority: boolean[];
  added: number;
  points: number;
}

export interface BkView {
  me: number | null;
  hand: BkCard[];
  /** Mine, while adding. */
  adding: BkCard[];
  /** Cards still held, those being added included. */
  handCounts: number[];
  suits: number;
  won: BkCard[][];
  counts: number[][];
  trick: [number, BkCard][];
  sum: number;
  limit: number;
  lastTrick: LastTrick | null;
  finalTrick: boolean;
  dumping: boolean;
  done: boolean[];
  choosing: boolean;
  totals: number[];
  history: RoundScore[][];
  dealer: number;
  leader: number;
  /** From 1. */
  round: number;
  rounds: number;
  turn: number | null;
  legal: BkAction[];
}
