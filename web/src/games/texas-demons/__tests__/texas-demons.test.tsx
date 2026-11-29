import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { TexasDemonsBoard, tileName } from "../Board";
import type { TdAction, TdView } from "../types";

const NAMES = ["Ana", "Hugo", "Cléo", "Malo"];

const VIEW: TdView = {
  me: 0,
  players: 4,
  trump: 3,
  phase: "Play",
  picker: 1,
  hand: [[6, 3], [6, 5], [5, 1]],
  handCounts: [3, 3, 3, 2],
  bones: [],
  leftovers: 2,
  passed: [],
  myPass: [[9, 9], [2, 1]],
  received: [[6, 5], [4, 4]],
  trick: [[3, [6, 1]]],
  lastTrick: null,
  tricks: [3, 4],
  tooManyTricks: 6,
  demons: [[[5, 5]], [[7, 7], [0, 0]]],
  scores: [4, 9],
  target: 11,
  round: 3,
  turn: 0,
  pending: [0],
  lastRound: null,
  legal: [{ Play: { tile: [6, 5] } }],
};

function render(v: TdView) {
  return renderToStaticMarkup(
    <TexasDemonsBoard view={v} legalActions={v.legal as TdAction[]} pending={v.pending} me={0} seatNames={NAMES} submit={() => {}} />,
  );
}

describe("Texas Demons board", () => {
  it("names tiles", () => {
    expect(tileName([6, 5])).toBe("6-5");
  });

  it("only lets the tiles that follow be played", () => {
    const html = render(VIEW);
    expect(html).toContain('aria-label="6-5"');
    expect(html).not.toContain('aria-label="6-3"');
    expect(html).toContain("Manche 3 · atout ");
  });

  it("shows each side's points, tricks and Demons", () => {
    const html = render(VIEW);
    expect(html).toContain("Ana et Cléo");
    expect(html).toContain("9 / 11");
    expect(html).toContain("4 / 6");
    expect(html).toContain('title="7-7"');
  });

  it("asks the Picker who leads", () => {
    const v: TdView = {
      ...VIEW,
      phase: "Lead",
      picker: 0,
      trick: [],
      legal: [0, 1, 2, 3].map((seat) => ({ Lead: { seat } })),
    };
    const html = render(v);
    expect(html).toContain("qui entame le premier pli");
    expect(html).toContain("Reçu de ton partenaire : 6-5 et 4-4.");
  });

  it("offers the bone stacks at two players", () => {
    const v: TdView = {
      ...VIEW,
      players: 2,
      handCounts: [3, 9],
      bones: [
        [{ up: [6, 6], faceDown: true }, { up: null, faceDown: false }],
        [{ up: [8, 2], faceDown: true }],
      ],
      phase: "Swap",
      trick: [],
      received: null,
      legal: [{ Swap: { stack: 0 } }, "Ready"],
    };
    const html = render(v);
    expect(html).toContain('aria-label="6-6"');
    expect(html).toContain("Commencer");
    expect(html).toContain("td-down");
  });
});
