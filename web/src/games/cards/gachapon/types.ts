// Mirrors games/cards/src/gachapon (View, Action).

/** `rank` 0 to 6: ¥200 to ¥800. */
export type GcCard = { kind: "Toy"; suit: number; rank: number } | { kind: "Refund" };

export type GcAction =
  | { Play: { card: GcCard } }
  | { Buy: { card: GcCard } }
  | "BuyTop"
  | "Done"
  | { Refund: { card: GcCard } }
  | "Keep";

export interface LastTrick {
  cards: [number, GcCard][];
  /** After any transfer; null when no one could pay. */
  buyer: number | null;
  bought: GcCard[];
  top: GcCard | null;
}

export interface RoundScore {
  sets: number;
  money: number;
  bonus: number;
  total: number;
  left: number;
}

export interface Buying {
  seat: number;
  offer: GcCard[];
  /** The only player left, buying from its hand. */
  last: boolean;
  bought: number;
  topBought: boolean;
}

export interface GcView {
  me: number | null;
  hand: GcCard[];
  handCounts: number[];
  pileCounts: number[];
  deck: number;
  /** In ¥100. */
  money: number[];
  spent: boolean[];
  active: boolean[];
  collections: GcCard[][];
  setPoints: number[];
  refund: boolean[];
  trick: [number, GcCard][];
  buying: Buying | null;
  refunds: boolean;
  lastTrick: LastTrick | null;
  totals: number[];
  history: RoundScore[][];
  /** From 1. */
  round: number;
  rounds: number;
  tricksPlayed: number;
  leader: number;
  topPrice: number;
  /** toys[suit][rank]. */
  toys: number[][];
  turn: number | null;
  legal: GcAction[];
}
