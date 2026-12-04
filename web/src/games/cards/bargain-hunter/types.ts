// Mirrors games/cards/src/bargain_hunter (View, PlayView, LastTrickView,
// BargainView, CleanOption, Cleaned, Phase, Card, Color, Action).

export type BhColor = "Red" | "Blue" | "Green" | "Yellow" | "Violet" | "Gray";

/** An item (a color and a number 1 to 9) or an Irresistible Offer. */
export type BhCard = { Item: { color: BhColor; number: number } } | "Offer";

export type BhAction =
  | { Bargain: BhCard }
  | { Play: { card: BhCard; trump: boolean | null; higher: boolean | null } }
  | { Clean: number }
  | "Skip";

export type BhPhase = "Bargain" | "Trick" | "Cleaning" | "Over";

export interface PlayView {
  seat: number;
  card: BhCard;
  /** Declared: is the color of the card trump? */
  trump: boolean | null;
  /** Declared: higher than the twin card of the trick? */
  higher: boolean | null;
}

export interface LastTrickView {
  plays: PlayView[];
  winner: number;
  /** Cards that went to the winner's Bargain Pile. */
  kept: number;
  lead: BhColor | null;
  trump: BhColor | null;
}

export interface BargainView {
  /** Bottom first. */
  cards: BhCard[];
  /** The item hunted: the number of the top card. */
  item: number | null;
}

export interface CleanOption {
  number: number;
  count: number;
  trashed: number;
  added: number;
}

export interface Cleaned {
  seat: number;
  /** Null: the player passed. */
  item: number | null;
  trashed: number;
  added: number;
}

export interface BhView {
  players: number;
  round: number;
  rounds: number;
  dealer: number;
  phase: BhPhase;
  leader: number;
  turn: number | null;
  hand: BhCard[];
  handSizes: number[];
  trick: PlayView[];
  lead: BhColor | null;
  trump: BhColor | null;
  winning: number | null;
  lastTrick: LastTrickView | null;
  bargain: BargainView[];
  junkSizes: number[];
  myJunk: BhCard[];
  cleanOptions: CleanOption[];
  stock: number;
  trash: number;
  minTrash: number;
  cleanPass: number;
  cleanPasses: number;
  finalRound: boolean;
  scores: number[];
  recent: Cleaned[];
  over: boolean;
  winners: number[];
}
