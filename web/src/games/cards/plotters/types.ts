// Mirrors games/cards/src/plotters (View, PlayerView, ProvisionalWinners,
// LastTrick, RoundResult, Played, Phase, Card, Color, Action).

export type PlColor = "Blue" | "Green" | "Red" | "Yellow";

export interface PlCard {
  color: PlColor;
  /** 1 to 21. */
  value: number;
}

export type PlAction = { Play: PlCard } | { Pick: { cards: PlCard[] } } | { Keep: { colors: [PlColor, PlColor] } };

export type PlPhase = "Trick" | "Pick" | "Keep" | "Over";

export interface PlPlayed {
  seat: number;
  card: PlCard;
}

export interface PlayerView {
  /** Open piles, by colour (Blue, Green, Red, Yellow). */
  piles: PlCard[][];
  discard: PlCard[];
  kept: [PlColor, PlColor] | null;
  /** Score of the round as it stands. */
  score: number;
  total: number;
}

export interface LastTrick {
  plays: PlPlayed[];
  first: number;
  firstCards: PlCard[];
  second: number | null;
  secondCards: PlCard[];
  discarded: PlCard[];
}

export interface RoundResult {
  scores: number[];
  /** The player who could not play, if the round stopped early. */
  blocked: number | null;
  tricks: number;
}

export interface PlView {
  players: number;
  round: number;
  rounds: number;
  dealer: number;
  phase: PlPhase;
  tricks: number;
  hand: PlCard[];
  handSizes: number[];
  leader: number;
  turn: number | null;
  trick: PlPlayed[];
  trump: PlColor | null;
  colorsInTrick: PlColor[];
  colorsFull: boolean;
  playable: PlCard[];
  pickSize: number;
  restSize: number;
  provisional: { first: number; second: number | null } | null;
  picker: number | null;
  keeper: number | null;
  lastTrick: LastTrick | null;
  playersView: PlayerView[];
  history: RoundResult[];
  over: boolean;
  winners: number[];
}
