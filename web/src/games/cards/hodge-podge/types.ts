// Mirrors games/cards/src/hodge_podge (View, Card, Play, Phase, Event, Action).

import type { Suit } from "../types";

export type HpCard = { kind: "Number"; suit: Suit; rank: number } | { kind: "Ringer"; suit: Suit } | { kind: "AllStar" };

export interface HpPlay {
  seat: number;
  card: HpCard;
  /** The suit and rank it counts as. */
  suit: Suit;
  rank: number;
}

export type MatchPoint = "Nobody" | { Team: number } | "SuddenDeath";

export type HpPhase =
  | "SetupBench"
  | "SetupPass"
  | "Lead"
  | "Follow"
  | { SendToBench: { seat: number; catcher: number | null } }
  | { Block: { chooser: number } }
  | { Catch: { catcher: number; next: number } }
  | { TimeoutPlace: { caller: number } }
  | { TimeoutPick: { queue: number[] } }
  | "Over";

export type Resolution =
  | { Hit: { seat: number } }
  | { Block: { seats: [number, number] } }
  | { Catch: { catcher: number; caught: number } };

export type HpEvent =
  | { Benched: { seat: number; card: HpCard } }
  | "Passed"
  | { Trick: { plays: HpPlay[]; resolution: Resolution } }
  | { SentToBench: { seat: number; card: HpCard } }
  | { LedBy: { seat: number } }
  | { Retrieved: { seat: number; card: HpCard } }
  | { TimeoutCalled: { seat: number } }
  | { Took: { seat: number; card: HpCard } }
  | { Revealed: { seat: number; card: HpCard } }
  | { RoundLost: { seat: number } };

export type HpAction =
  | { Bench: { card: HpCard } }
  | { Pass: { card: HpCard } }
  | { Play: { card: HpCard; suit: Suit; rank: number } }
  | "Timeout"
  | { SendToBench: { card: HpCard } }
  | { LeadBy: { seat: number } }
  | { Retrieve: { card: HpCard; to: number } }
  | "NoRetrieve"
  | { Exchange: { card: HpCard } }
  | "Keep"
  | { Take: { card: HpCard } };

export interface HpView {
  ringers: boolean;
  round: number;
  phase: HpPhase;
  turn: number;
  starter: number;
  hand: HpCard[];
  handSizes: number[];
  /** By team: seats 0 and 2, seats 1 and 3. */
  benches: [HpCard[], HpCard[]];
  decided: boolean[];
  faceDown: boolean[];
  myChoice: HpCard | null;
  received: HpCard | null;
  timeouts: [boolean, boolean];
  trick: HpPlay[];
  matchPoint: MatchPoint;
  recent: HpEvent[];
  over: boolean;
  winners: number[];
}
