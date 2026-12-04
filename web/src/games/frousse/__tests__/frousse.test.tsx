import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { FrousseBoard } from "../Board";
import type { FrousseAction, FrousseView } from "../types";

const NAMES = ["Ana", "Hugo", "Lea"];

function view(over: Partial<FrousseView> = {}): FrousseView {
  return {
    players: 3,
    journey: 0,
    journeys: 3,
    turn: 0,
    piles: [
      { size: 12, top: 1 },
      { size: 11, top: 1 },
    ],
    mayDrawBoth: true,
    monsters: [2],
    banished: [],
    seats: [
      { inside: true, fate: null, hand: [{ stars: 3, monster: false, points: 7 }], safe: [], points: 0 },
      { inside: true, fate: null, hand: [{ stars: 2, monster: false, points: null }], safe: [], points: null },
      { inside: false, fate: "Home", hand: [], safe: [], points: null },
    ],
    history: [],
    recent: [{ Drew: { seat: 1, pile: 0, card: { stars: 2, monster: false, points: null } } }],
    over: false,
    winners: [],
    ...over,
  };
}

function render(v: FrousseView, legal: FrousseAction[], me: number | null = 0) {
  return renderToStaticMarkup(
    <FrousseBoard view={v} legalActions={legal} pending={[0]} me={me} seatNames={NAMES} submit={() => {}} />,
  );
}

describe("La Frousse board", () => {
  it("shows the piles, the monsters and the hands", () => {
    const html = render(view(), [{ Draw: 0 }, { Draw: 1 }, { DrawBoth: 0 }, { DrawBoth: 1 }, "Leave"]);
    expect(html).toContain("Trésor de 7 (3 étoiles)");
    expect(html).toContain("Trésor 2 étoiles, face cachée");
    expect(html).toContain("Monstre 2 étoiles");
    expect(html).toContain("Prendre les deux, gauche d&#x27;abord");
    expect(html).toContain("Rentrer avec mes trésors");
    expect(html).toContain("Hugo prend un trésor ◆◆ dans la pioche de gauche.");
  });

  it("hides the actions from the others", () => {
    const html = render(view(), [], 1);
    expect(html).not.toContain("Rentrer avec mes trésors");
    expect(html).toContain("Ana joue.");
  });

  it("names the winner", () => {
    const seats = view().seats.map((s, i) => ({ ...s, points: [12, 20, 9][i] }));
    const html = render(view({ over: true, winners: [1], seats }), [], 0);
    expect(html).toContain("Hugo gagne avec 20 points.");
  });
});
