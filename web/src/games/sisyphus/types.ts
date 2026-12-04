// Mirrors games/sisyphus/src (View, Event, Action).

export type Pair = [number, number];

export type SisyphusAction = { Pick: Pair } | "Roll" | "Harder" | "Smarter";

export type SisyphusEvent =
  | { Picked: { seat: number; pair: Pair } }
  | { Rolled: { seat: number; pair: Pair; faces: Pair; weight: number; success: boolean } }
  | { Harder: { seat: number; weight: number } }
  | { Smarter: { seat: number; pair: Pair } }
  | { Exhausted: { seat: number } };

export interface SisyphusView {
  players: number;
  solo: boolean;
  turn: number;
  weights: number[];
  maxWeight: number;
  /** Dice still in play, by seat (the pair included). */
  dice: number[][];
  pairs: (Pair | null)[];
  /** The pairs the seat to play may pick. */
  choices: Pair[];
  missed: boolean;
  mayWorkHarder: boolean;
  exhausted: number[];
  /** Solo score. */
  scores: number[];
  last: SisyphusEvent[];
  over: boolean;
  winners: number[];
}
