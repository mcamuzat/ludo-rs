// Mirrors games/frousse/src (View, SeatView, CardView, PileView, EventView,
// JourneyView, Fate, Action).

export type FrousseAction = { Draw: number } | { DrawBoth: number } | "Leave";

export type Fate = "Home" | "Ambushed" | "Fled";

export interface CardView {
  stars: number;
  monster: boolean;
  /** Points of a treasure whose face the viewer sees. */
  points: number | null;
}

export interface PileView {
  size: number;
  /** Stars on the back of the top card. */
  top: number | null;
}

export interface SeatView {
  inside: boolean;
  fate: Fate | null;
  hand: CardView[];
  safe: CardView[];
  /** Points brought home, when the viewer sees them all. */
  points: number | null;
}

export type EventView =
  | { Drew: { seat: number; pile: number; card: CardView } }
  | { Left: { seat: number; cards: number } }
  | { Ambushed: { seat: number; lost: CardView[] } }
  | { Fled: { seat: number; kept: CardView; lost: CardView[] } }
  | { JourneyOver: { journey: number; first: number } };

export interface JourneyView {
  fates: Fate[];
  gains: CardView[][];
  monsters: number[];
}

export interface FrousseView {
  players: number;
  journey: number;
  journeys: number;
  turn: number;
  piles: [PileView, PileView];
  mayDrawBoth: boolean;
  monsters: number[];
  banished: number[];
  seats: SeatView[];
  history: JourneyView[];
  recent: EventView[];
  over: boolean;
  winners: number[];
}
