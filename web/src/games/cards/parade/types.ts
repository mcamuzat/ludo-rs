// Mirrors games/cards/src/parade (View, Action, Card).

export interface PdCard {
  /** 0 red, 1 blue, 2 green, 3 yellow, 4 purple, 5 grey. */
  color: number;
  /** 0 to 10. */
  value: number;
}

export type PdAction = { Play: { card: PdCard } } | { Discard: { card: PdCard } };

export interface PdView {
  me: number | null;
  /** By colour then value. */
  hand: PdCard[];
  /** For each card of `hand`, the cards of the parade it would take. */
  preview: PdCard[][];
  /** Mine, while discarding. */
  discarding: PdCard[];
  /** Cards still held, those being thrown away included. */
  handCounts: number[];
  /** Head first, tail last. */
  parade: PdCard[];
  drawCount: number;
  taken: PdCard[][];
  /** By seat, the number of colours taken. */
  colors: number[];
  /** By seat and colour: leading it now. */
  leads: boolean[][];
  /** By seat, minus the penalties as things stand. */
  scores: number[];
  lastRound: boolean;
  turnsLeft: number;
  discardingPhase: boolean;
  done: boolean[];
  /** Once the game is over: what each threw away. */
  discarded: PdCard[][];
  over: boolean;
  turn: number | null;
  legal: PdAction[];
}
