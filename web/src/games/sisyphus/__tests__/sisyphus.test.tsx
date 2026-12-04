import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { SisyphusBoard } from "../Board";
import type { SisyphusAction, SisyphusView } from "../types";

const NAMES = ["Ana", "Hugo"];

function view(over: Partial<SisyphusView> = {}): SisyphusView {
  return {
    players: 2,
    solo: false,
    turn: 0,
    weights: [12, 7],
    maxWeight: 20,
    dice: [
      [4, 6, 10, 12],
      [4, 6, 8, 10, 10, 12],
    ],
    pairs: [[10, 12], null],
    choices: [],
    missed: true,
    mayWorkHarder: true,
    exhausted: [],
    scores: [11, 6],
    last: [{ Rolled: { seat: 0, pair: [10, 12], faces: [2, 3], weight: 12, success: false } }],
    over: false,
    winners: [],
    ...over,
  };
}

function render(v: SisyphusView, legal: SisyphusAction[], me: number | null = 0) {
  return renderToStaticMarkup(
    <SisyphusBoard view={v} legalActions={legal} pending={[v.turn]} me={me} seatNames={NAMES} submit={() => {}} />,
  );
}

describe("Sisyphus board", () => {
  it("offers to work harder or smarter after a miss", () => {
    const html = render(view(), ["Harder", "Smarter"]);
    expect(html).toContain("Ana fait 2 + 3 = 5 contre 12 : raté.");
    expect(html).toContain("Travailler plus dur");
    expect(html).toContain("Travailler plus malin");
    expect(html).toContain('aria-label="Rocher 12"');
  });

  it("lists the pairs to pick", () => {
    const v = view({
      turn: 1,
      missed: false,
      mayWorkHarder: false,
      choices: [
        [4, 6],
        [10, 10],
      ],
    });
    const html = render(v, [{ Pick: [4, 6] }, { Pick: [10, 10] }], 1);
    expect(html).toContain("d10 + d10");
  });

  it("names the last one standing", () => {
    const html = render(view({ over: true, missed: false, exhausted: [1], winners: [0] }), [], 1);
    expect(html).toContain("Ana tient le plus longtemps et gagne.");
  });
});
