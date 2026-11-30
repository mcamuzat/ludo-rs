// Mirrors games/cards/src/crisps (View, Action).

/** 1 to 9, and 10 for the C. */
export type CrCard = number;

export type CrKind = "Single" | "Pair" | "Straight" | "Stair" | "Triple" | "Quad";

export interface Combo {
  kind: CrKind;
  low: CrCard;
  /** Ranks in a straight or a stair; 1 otherwise. */
  len: number;
}

export type CrAction = { Play: { combo: Combo } } | "Pass" | "TakeFaceUp" | "TakeTop";

export interface LastRound {
  plays: [number, Combo][];
  passer: number;
}

export interface LastDraw {
  chooser: number;
  faceUp: CrCard;
  tookFaceUp: boolean;
}

export interface LastDeal {
  winner: number;
  plays: [number, Combo][];
}

export interface CrView {
  me: number | null;
  /** Ascending. */
  hand: CrCard[];
  handCounts: number[];
  /** By seat: cards known to be in that hand (face-up cards drawn). */
  known: CrCard[][];
  pile: number;
  setAside: number;
  faceUp: CrCard | null;
  table: [number, Combo][];
  lastRound: LastRound | null;
  lastDraw: LastDraw | null;
  lastDeal: LastDeal | null;
  scores: number[];
  target: number;
  /** From 1. */
  deal: number;
  drawing: boolean;
  turn: number | null;
  legal: CrAction[];
}
