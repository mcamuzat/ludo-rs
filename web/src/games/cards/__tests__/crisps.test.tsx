import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { CrispsBoard, comboCards, comboName } from "../crisps/Board";
import type { CrAction, CrView } from "../crisps/types";

const NAMES = ["Ana", "Hugo"];

const VIEW: CrView = {
  me: 0,
  hand: [2, 3, 5, 5, 10],
  handCounts: [5, 7],
  known: [[], [7]],
  pile: 9,
  setAside: 4,
  faceUp: 4,
  table: [[1, { kind: "Pair", low: 4, len: 1 }]],
  lastRound: null,
  lastDraw: null,
  lastDeal: null,
  scores: [1, 0],
  target: 3,
  deal: 2,
  drawing: false,
  turn: 0,
  legal: [{ Play: { combo: { kind: "Pair", low: 5, len: 1 } } }, "Pass"],
};

function render(v: CrView) {
  return renderToStaticMarkup(
    <CrispsBoard
      view={v}
      legalActions={v.legal as CrAction[]}
      pending={v.turn === null ? [] : [v.turn]}
      me={0}
      seatNames={NAMES}
      submit={() => {}}
    />,
  );
}

describe("Crisps! board", () => {
  it("names and spells out combinations", () => {
    expect(comboCards({ kind: "Stair", low: 3, len: 2 })).toEqual([3, 3, 4, 4]);
    expect(comboName({ kind: "Straight", low: 7, len: 3 })).toBe("suite 7 à 9");
    expect(comboName({ kind: "Triple", low: 10, len: 1 })).toBe("brelan de C");
  });

  it("asks to beat the last combination and lets only usable cards be picked", () => {
    const html = render(VIEW);
    expect(html).toContain("Bats paire de 4, ou passe.");
    expect(html).toContain('aria-label="5"');
    expect(html).not.toContain('aria-label="2"');
    expect(html).toContain("Passer");
    expect(html).toContain("1 / 3");
    expect(html).toContain("connues :");
  });

  it("offers the two cards after a pass", () => {
    const html = render({
      ...VIEW,
      table: [],
      drawing: true,
      lastRound: { plays: [[0, { kind: "Single", low: 3, len: 1 }]], passer: 1 },
      legal: ["TakeFaceUp", "TakeTop"],
    });
    expect(html).toContain("Prendre le 4");
    expect(html).toContain("Prendre la pioche");
  });
});
