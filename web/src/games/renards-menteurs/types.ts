// Mirrors games/renards-menteurs (View, Action).

export type Mark = "Blank" | "Owl" | "Fox";
export type Level = "Easy" | "Medium" | "Hard";
export type Size = "Small" | "Medium" | "Large";
export type Status = "Playing" | "Won" | "GaveUp";

/** `cell` counts row by row from the top left. */
export type RenardsMenteursAction = { Mark: { cell: number; mark: Mark } } | "Hint" | "Clear" | "GiveUp";

export interface RenardsMenteursView {
  level: Level;
  size: Size;
  side: number;
  /** What each animal says. */
  clues: number[];
  marks: Mark[];
  /** Burrows whose mark cannot be changed (given, or from a hint). */
  fixed: number[];
  hints: number;
  foxes: number;
  foxesMarked: number;
  /** Marked burrows whose number contradicts the marks around them. */
  conflicts: number[];
  status: Status;
  moves: number;
  /** The burrows of the foxes, once the game is over. */
  solution: number[] | null;
}
