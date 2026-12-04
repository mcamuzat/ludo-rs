// Mirrors games/madcap/src (View, DieView, Action, LastMove).

export type MadcapAction =
  | { Play: { colour: number; pips: number; to: number } }
  | { Discard: { colour: number; pips: number } };

export interface DieView {
  /** 0 red, 1 black, 2 blue. */
  colour: number;
  pips: number;
  used: boolean;
}

export interface LastMove {
  seat: number;
  colour: number;
  pips: number;
  from: number | null;
  /** null for a discard. */
  to: number | null;
  gold: number;
}

export interface MadcapView {
  dice: DieView[];
  /** Level of the red, black and blue barrels; null outside the mine. */
  barrels: (number | null)[];
  gold: number[];
  turn: number;
  forbidden: number | null;
  turnsLeft: number;
  last: LastMove | null;
  over: boolean;
  winners: number[];
}
