// Mirrors games/texas-demons (View, Action).

/** A domino, higher number first. */
export type Tile = [number, number];

export type TdPhase = "Swap" | "Pass" | "Lead" | "Play" | "Over";

export type TdAction =
  | { Swap: { stack: number } }
  | "Ready"
  | { Pass: { tiles: [Tile, Tile] } }
  | { Lead: { seat: number } }
  | { Play: { tile: Tile } };

export interface BoneView {
  up: Tile | null;
  faceDown: boolean;
}

export interface LastTrick {
  tiles: [number, Tile][];
  winner: number;
}

export interface RoundEnd {
  /** Side 0 (seats 0, 2) or 1 (seats 1, 3). */
  winner: number;
  reason: "Demons" | "Tricks";
  points: number;
  demons: Tile[][];
  leftovers: Tile[];
  fromHands: Tile[];
}

export interface TdView {
  me: number | null;
  players: number;
  trump: number;
  phase: TdPhase;
  picker: number;
  /** Trumps first, then by higher number. */
  hand: Tile[];
  handCounts: number[];
  /** Two players only. */
  bones: BoneView[][];
  leftovers: number;
  /** Four players, while passing: who has chosen. */
  passed: boolean[];
  myPass: [Tile, Tile] | null;
  received: [Tile, Tile] | null;
  trick: [number, Tile][];
  lastTrick: LastTrick | null;
  /** By side. */
  tricks: number[];
  tooManyTricks: number;
  demons: Tile[][];
  scores: number[];
  target: number;
  /** From 1. */
  round: number;
  turn: number | null;
  pending: number[];
  lastRound: RoundEnd | null;
  legal: TdAction[];
}
