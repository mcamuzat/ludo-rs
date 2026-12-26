// Mirrors games/tatamidoku (View, Action).

export type Level = "Easy" | "Normal" | "Hard";
export type Status = "Playing" | "Won" | "GaveUp";

/** `cell` counts row by row from the top left; `value` 0 erases. */
export type TatamidokuAction = { Write: { cell: number; value: number } } | "Hint" | "Clear" | "GiveUp";

export interface TatamidokuView {
  level: Level;
  side: number;
  /** Numbers 1 to `matSize`. */
  matSize: number;
  /** How many times each number appears in a row or a column. */
  repeats: number;
  /** The mat of each cell. */
  mats: number[];
  /** By mat: does it lie along a column? */
  upright: boolean[];
  /** 0: empty. */
  values: number[];
  given: number[];
  /** The cells filled by a hint, the last one at the end. */
  hinted: number[];
  /** Cells whose number breaks a rule with the others written. */
  conflicts: number[];
  status: Status;
  moves: number;
  solution: number[] | null;
}
