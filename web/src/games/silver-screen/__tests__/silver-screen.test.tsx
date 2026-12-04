import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { SilverScreenBoard } from "../Board";
import type { Production, SilverAction, SilverView, Title } from "../types";

const NAMES = ["Ana", "Hugo"];

const cards: Production[] = [
  { name: "Fritz Lang", kind: "Director", color: "Gray", value: 3 },
  { name: "Hans Erdmann", kind: "Music", color: "Red", value: 3 },
  { name: "Lon Chaney", kind: "Star", color: "Gray", value: 3 },
];
const titles: Title[] = [
  { name: "Sunrise", value: 9, plus: false, icons: ["Effects", "Camera"] },
  { name: "The Jazz Singer", value: 9, plus: true, icons: ["Actor", "Music"] },
];

function view(over: Partial<SilverView> = {}): SilverView {
  return {
    players: 2,
    season: 0,
    seasons: 4,
    camera: 0,
    decks: [12, 15, 15, 15],
    parties: [[2], [], [], []],
    pot: 1,
    seats: [
      { hand: [0, 1, 2], movies: [], awards: [], money: 12, publicPoints: 0, score: 12 },
      {
        hand: [],
        movies: [{ cards: [0, 1, 2], title: 0, chip: false, color: "Red" }],
        awards: [{ BestInSeason: 0 }],
        money: null,
        publicPoints: 14,
        score: null,
      },
    ],
    titlesTaken: [true, false],
    chipsLeft: 16,
    phase: { Auction: { lot: [0, 1], bid: 3, leader: 1, bidding: [true, true], toAct: 0, opened: true } },
    recent: [{ Won: { seat: 1, bid: 5, lot: [0], shares: [5, 0], pot: 0 } }],
    over: false,
    winners: [],
    cards,
    titles,
    ...over,
  };
}

function render(v: SilverView, legal: SilverAction[], me: number | null = 0) {
  return renderToStaticMarkup(
    <SilverScreenBoard view={v} legalActions={legal} pending={[0]} me={me} seatNames={NAMES} submit={() => {}} />,
  );
}

describe("Silver Screen board", () => {
  it("shows the auction, the movies and the awards", () => {
    const html = render(view(), ["Pass", { Bid: 4 }, { Bid: 5 }]);
    expect(html).toContain("Enchère : 3 par Hugo");
    expect(html).toContain("Monter à 4");
    expect(html).toContain("9 Sunrise");
    expect(html).toContain("Meilleur film de la saison 1");
    expect(html).toContain("14 + argent");
    expect(html).toContain("Hugo remporte l&#x27;enchère pour 5.");
  });

  it("offers to skip a movie and lists the hand to choose from", () => {
    const html = render(view({ phase: { Movie: { seat: 0, atParty: false } } }), [
      "Skip",
      { Make: { cards: [0, 1, 2], title: 1 } },
    ]);
    expect(html).toContain("Pas de film");
    expect(html).toContain('aria-label="Réalisateur Fritz Lang, 3"');
  });

  it("names the winner", () => {
    const seats = view().seats.map((s, i) => ({ ...s, score: [30, 25][i], money: 5 }));
    expect(render(view({ over: true, phase: "Over", winners: [0], seats }), [])).toContain("Ana gagne avec 30 points.");
  });
});
