// Mirrors games/nyse (View, Action, Event).

export type Color = "Blue" | "Black" | "Red" | "Green";
export type Kind = "Plain" | "Speculation" | "Aggressive" | "Swap";

/** A chip's marking is null for a viewer who has not seen it. */
export interface ChipView {
  color: Color;
  kind: Kind | null;
}

export type NysePhase = "Turn" | { Draws: { left: number } } | { Surrender: { victim: number; color: Color } } | "Over";

export type NyseAction =
  | { Draw: { color: Color } }
  | { Discard: { color: Color } }
  | { Speculate: { chip: number; color: Color } }
  | { Aggressive: { chip: number } }
  | { Swap: { chip: number; give: number; target: number; color: Color } }
  | { Surrender: { chip: number } };

export type NyseEvent =
  | { Draw: { seat: number; color: Color } }
  | { Discard: { seat: number; color: Color } }
  | { Speculate: { seat: number; chip: Color; color: Color } }
  | { Aggressive: { seat: number; chip: Color } }
  | { Swap: { seat: number; chip: Color; target: number; gave: Color; took: Color } }
  | { Crash: { color: Color } };

export interface NyseView {
  me: number | null;
  players: number;
  /** The gray chips, left to right. */
  board: number[];
  /** Spot of each marker, colours in the order Blue, Black, Red, Green (0 = A … 11 = L, 12 = gone). */
  markers: number[];
  values: number[];
  piles: number[];
  /** In the order the chips arrived. */
  hands: ChipView[][];
  worth: number[];
  turn: number;
  phase: NysePhase;
  offered: ChipView | null;
  log: NyseEvent[];
  pending: number[];
  legal: NyseAction[];
  ranks: number[] | null;
}
