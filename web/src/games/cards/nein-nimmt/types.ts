// Mirrors games/cards/src/nein_nimmt (View, Action).
import type { Card } from "../types";

export type NnAction = { Play: { card: Card } } | { Place: { row: number } };

export interface StrawmanView {
  up: Card | null;
  /** A face-down card lies under it, or lies uncovered until the turn ends. */
  faceDown: boolean;
}

export interface LastTrick {
  cards: [number, Card][];
  winner: number;
}

export interface Placing {
  seat: number;
  card: Card;
  rows: number[];
  /** Below every row: the row chosen is taken. */
  takes: boolean;
}

export interface NnView {
  me: number | null;
  /** By suit, highest first. */
  hand: Card[];
  handCounts: number[];
  strawmen: StrawmanView[][];
  rows: Card[][];
  ninesOut: Card[];
  unused: number;
  trick: [number, Card][];
  lastTrick: LastTrick | null;
  placing: Placing | null;
  captured: Card[][];
  points: number[];
  dealer: number;
  /** From 1. */
  trickNumber: number;
  tricks: number;
  turn: number | null;
  legal: NnAction[];
}
