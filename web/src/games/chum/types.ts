// Mirrors games/chum/src (View, FishView, Fish, Event, Action).

export type ChumAction = { Cast: { fish: number; chum: number | null } } | "Keep" | "Release";

export interface Fish {
  sides: number;
  size: number;
}

export interface FishView extends Fish {
  /** Bait power needed: half the size, rounded up. */
  need: number;
}

export type ChumEvent =
  | { Caught: { seat: number; fish: Fish; worm: number; chum: Fish | null } }
  | { Escaped: { seat: number; fish: Fish; worm: number; chum: Fish | null } }
  | { Kept: { seat: number; fish: Fish } }
  | { Released: { seat: number; fish: Fish } }
  | { Skipped: { seat: number } };

export interface ChumView {
  players: number;
  turn: number;
  ponds: FishView[][];
  buckets: FishView[][];
  scores: number[];
  caught: FishView | null;
  emptied: number[];
  finalTurns: number | null;
  last: ChumEvent | null;
  over: boolean;
  winners: number[];
}
