// Mirrors games/silver-screen/src (View, SeatView, MovieView, PhaseView,
// Event, Award, Action, cards.rs).

export type Kind = "Director" | "Star" | "Support" | "Effects" | "Music" | "Camera";
export type Color = "Gray" | "Red" | "Blue" | "Green";
export type Icon = "Star" | "Actor" | "Effects" | "Music" | "Camera";

export interface Production {
  name: string;
  kind: Kind;
  color: Color;
  value: number;
}

export interface Title {
  name: string;
  value: number;
  plus: boolean;
  icons: Icon[];
}

export type Award =
  | { BestInSeason: number }
  | "MostHistorical"
  | "BestHorror"
  | "BestDrama"
  | "BestComedy"
  | "WorstMovie"
  | "BestDirectors";

export type SilverAction =
  | { Bid: number }
  | "Pass"
  | { Make: { cards: number[]; title: number } }
  | "Skip"
  | { Pick: number };

export interface Movie {
  cards: number[];
  title: number;
  chip: boolean;
}

export interface MovieView extends Movie {
  color: Color;
}

export interface SeatView {
  hand: number[];
  movies: MovieView[];
  awards: Award[];
  money: number | null;
  publicPoints: number;
  score: number | null;
}

export type PhaseView =
  | { Auction: { lot: number[]; bid: number; leader: number; bidding: boolean[]; toAct: number; opened: boolean } }
  | { Movie: { seat: number; atParty: boolean } }
  | { Party: { order: number[]; at: number } }
  | "Over";

export type Event =
  | { Won: { seat: number; bid: number; lot: number[]; shares: number[]; pot: number } }
  | { Made: { seat: number; movie: Movie } }
  | { Picked: { seat: number; card: number } }
  | { Awarded: { seat: number; award: Award } }
  | { SeasonOver: { season: number } };

export interface SilverView {
  players: number;
  season: number;
  seasons: number;
  camera: number;
  decks: number[];
  parties: number[][];
  pot: number;
  seats: SeatView[];
  titlesTaken: boolean[];
  chipsLeft: number;
  phase: PhaseView;
  recent: Event[];
  over: boolean;
  winners: number[];
  cards: Production[];
  titles: Title[];
}
