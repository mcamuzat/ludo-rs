// Mirrors games/my-cabbages/src (View, Step, Event, Action).

export type MyCabbagesAction =
  | { Arrange: number[] }
  | { Grow: number }
  | { Reroll: number }
  | "Skip"
  | { Target: number };

export type Step = { Arrange: { seat: number } } | "Grow" | { Target: { high: number; low: number } };

export type Event =
  | { Grew: { seat: number; place: number; value: number } }
  | { Rerolled: { seat: number; place: number; from: number; to: number } }
  | { Skipped: { seat: number } }
  | { Mischief: { seat: number; high: number; low: number } }
  | { Eclipse: { seat: number } }
  | { Hit: { seat: number; target: number; from: number; to: number } }
  | { Visit: { seat: number; a: number; b: number; cart: number; wiped: boolean } }
  | { NoVisit: { seat: number } }
  | { RoundOver: { sums: number[] } };

export interface MyCabbagesView {
  players: number;
  round: number;
  rounds: number;
  /** Each seat's cart, front first. */
  carts: number[][];
  sums: number[];
  rolled: number[][];
  step: Step;
  turn: number;
  protected: number | null;
  scores: number[];
  history: number[][];
  events: Event[];
  over: boolean;
  winners: number[];
}
