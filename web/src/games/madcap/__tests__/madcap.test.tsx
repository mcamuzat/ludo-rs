import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { MadcapBoard } from "../Board";
import type { MadcapAction, MadcapView } from "../types";

const NAMES = ["Ana", "Hugo"];

function view(over: Partial<MadcapView> = {}): MadcapView {
  const dice = [0, 1, 2].flatMap((colour) => [1, 3, 4, 6].map((pips) => ({ colour, pips, used: false })));
  return {
    dice,
    barrels: [4, null, 7],
    gold: [4, 0],
    turn: 0,
    forbidden: null,
    turnsLeft: 11,
    last: { seat: 1, colour: 0, pips: 4, from: null, to: 4, gold: 0 },
    over: false,
    winners: [],
    ...over,
  };
}

function render(v: MadcapView, legal: MadcapAction[], me: number | null = 0) {
  return renderToStaticMarkup(
    <MadcapBoard view={v} legalActions={legal} pending={[0]} me={me} seatNames={NAMES} submit={() => {}} />,
  );
}

describe("Madcap board", () => {
  it("draws the barrels on their levels and those outside", () => {
    const html = render(view(), []);
    expect(html).toMatch(/data-level="4"[\s\S]*?data-barrel="0"/);
    expect(html).toMatch(/data-level="7"[\s\S]*?data-barrel="2"/);
    expect(html).toContain("Baril noir hors de la mine");
    expect(html).toContain("Ana : 4 pépites");
  });

  it("enables only the dice that can move", () => {
    const html = render(view(), [{ Play: { colour: 2, pips: 3, to: 4 } }]);
    expect(html).toMatch(/<button[^>]*disabled[^>]*aria-label="Dé rouge 1"/);
    expect(html).not.toMatch(/<button[^>]*disabled[^>]*aria-label="Dé bleu 3"/);
  });

  it("names the forbidden barrel and the last move", () => {
    const html = render(view({ forbidden: 0 }), []);
    expect(html).toContain("Le baril rouge est interdit ce tour.");
    expect(html).toContain("Hugo a envoyé le baril rouge au niveau 4");
  });

  it("names the winner and the draw", () => {
    expect(render(view({ over: true, winners: [0], gold: [12, 7] }), [])).toContain("Ana gagne avec 12 pépites");
    expect(render(view({ over: true, winners: [0, 1], gold: [9, 9] }), [])).toContain("Partie nulle");
  });
});
