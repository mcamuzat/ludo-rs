// Mirrors games/cards/src/faehrte (View, Card, Color, Phase, Action,
// TakenTrick, RoundLine).

export type FaColor = "Red" | "Yellow" | "Green" | "Blue";

export type FaCard = "Joker" | { Suit: { color: FaColor; value: number } };

export type FaAction = { Hide: FaCard } | { Play: FaCard } | { Trump: FaColor } | "KeepTrump";

export type FaPhase = "Hide" | "Tricks" | { Trump: { seat: number } } | "Over";

export interface FaTakenTrick {
  cards: [number, FaCard][];
  winner: number;
}

export interface FaRoundLine {
  plus: boolean;
  total: number;
  tricks: number[];
  points: number[];
}

export interface FaView {
  me: number | null;
  players: number;
  hand: FaCard[];
  handCounts: number[];
  myHidden: FaCard | null;
  hasHidden: boolean[];
  setAside: FaCard[];
  revealed: FaCard[];
  pile: number;
  revealedTotal: number;
  limit: number;
  plus: boolean | null;
  trump: FaColor;
  phase: FaPhase;
  turn: number;
  trick: [number, FaCard][];
  lastTrick: FaTakenTrick | null;
  tricks: number[];
  scores: number[];
  round: number;
  rounds: number;
  dealer: number;
  jokers: boolean;
  lastRound: FaRoundLine | null;
  legal: FaAction[];
}
