// Mirrors games/cloches-sifflets (View, Action).

export type Mark = "Blank" | "Bell" | "Whistle";
export type Size = "Small" | "Medium" | "Large";
export type Status = "Playing" | "Won" | "GaveUp";
/** Done: the marked groups match the clue. Broken: they no longer can. */
export type LineState = "Open" | "Done" | "Broken";

/** `cell` counts row by row from the top left; `line` counts the rows, then the columns. */
export type ClochesSiffletsAction =
  | { Mark: { cell: number; mark: Mark } }
  | { Fill: { line: number } }
  | "Hint"
  | "Clear"
  | "GiveUp";

export interface Line {
  groups: number[];
  state: LineState;
}

export interface ClochesSiffletsView {
  size: Size;
  side: number;
  /** They count bells. */
  rows: Line[];
  /** They count whistles. */
  columns: Line[];
  marks: Mark[];
  /** Cells settled by a hint, in order. */
  hinted: number[];
  blanks: number;
  status: Status;
  moves: number;
  /** Once the game is over. */
  solution: Mark[] | null;
}
