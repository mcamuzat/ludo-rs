import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { ChumBoard } from "../Board";
import type { ChumAction, ChumView } from "../types";

const NAMES = ["Ana", "Hugo"];

const f = (sides: number, size: number) => ({ sides, size, need: Math.ceil(size / 2) });

function view(over: Partial<ChumView> = {}): ChumView {
  return {
    players: 2,
    turn: 0,
    ponds: [
      [f(4, 3), f(20, 17)],
      [f(8, 5), f(12, 11)],
    ],
    buckets: [[f(10, 7)], []],
    scores: [7, 0],
    caught: null,
    emptied: [],
    finalTurns: null,
    last: { Escaped: { seat: 1, fish: { sides: 20, size: 19 }, worm: 4, chum: null } },
    over: false,
    winners: [],
    ...over,
  };
}

function render(v: ChumView, legal: ChumAction[], me: number | null = 0) {
  return renderToStaticMarkup(
    <ChumBoard view={v} legalActions={legal} pending={[v.turn]} me={me} seatNames={NAMES} submit={() => {}} />,
  );
}

describe("Chum board", () => {
  it("lets the player pick a fish and a chum", () => {
    const html = render(view(), [{ Cast: { fish: 0, chum: null } }, { Cast: { fish: 0, chum: 0 } }]);
    expect(html).toContain("Pêcher le 17 (d20), il faut 9");
    expect(html).toContain("Appâter avec le 7 (d10)");
    expect(html).toContain("Hugo vise le 19 (d20) : ver 4, il s&#x27;échappe.");
  });

  it("offers keep or release after a catch", () => {
    const html = render(view({ caught: f(12, 11) }), ["Keep", "Release"]);
    expect(html).toContain("Garder");
    expect(html).toContain("Relâcher (relancer)");
  });

  it("names the winner", () => {
    const html = render(view({ over: true, winners: [0] }), [], 1);
    expect(html).toContain("Ana gagne avec 7 points.");
  });
});
