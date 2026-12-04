import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { NyseBoard, eventText, same } from "../Board";
import type { NyseAction, NyseView } from "../types";

const NAMES = ["Ana", "Hugo", "Cléo"];

const VIEW: NyseView = {
  me: 0,
  players: 3,
  board: [1, 2, 3, 4, 5, 2],
  markers: [3, 0, 12, 9],
  values: [2, 1, 0, 5],
  piles: [7, 10, 0, 6],
  hands: [
    [
      { color: "Blue", kind: "Speculation" },
      { color: "Green", kind: "Plain" },
    ],
    [{ color: "Red", kind: null }],
    [{ color: "Green", kind: null }],
  ],
  worth: [7, 0, 5],
  turn: 0,
  phase: "Turn",
  offered: null,
  log: [{ Draw: { seat: 2, color: "Green" } }, { Crash: { color: "Red" } }],
  pending: [0],
  legal: [
    { Draw: { color: "Blue" } },
    { Draw: { color: "Black" } },
    { Draw: { color: "Green" } },
    { Discard: { color: "Blue" } },
    { Discard: { color: "Black" } },
    { Discard: { color: "Green" } },
    { Speculate: { chip: 0, color: "Blue" } },
    { Speculate: { chip: 0, color: "Black" } },
    { Speculate: { chip: 0, color: "Green" } },
  ],
  ranks: null,
};

function render(v: NyseView, me = 0) {
  return renderToStaticMarkup(
    <NyseBoard view={v} legalActions={v.legal as NyseAction[]} pending={v.pending} me={me} seatNames={NAMES} submit={() => {}} />,
  );
}

describe("NYSE board", () => {
  it("offers the open piles and the special chips", () => {
    const html = render(VIEW);
    expect(html.match(/Prendre/g)?.length).toBe(3);
    expect(html).toContain("Écarter");
    expect(html).toContain('aria-label="bleu (chimie), marché spéculatif"');
    // A plain chip is not playable.
    expect(html).not.toContain('aria-label="vert (alimentation), ordinaire"');
    expect(html).toContain("7 M$");
  });

  it("hides markings the viewer has not seen", () => {
    const html = render(VIEW);
    expect(html).toContain('title="rouge (énergie fossile), marque inconnue"');
  });

  it("tells the log", () => {
    expect(eventText({ Crash: { color: "Red" } }, NAMES)).toContain("Krach");
    expect(render(VIEW)).toContain("Cléo prend un jeton vert.");
  });

  it("matches the engine's actions whatever the order of their fields", () => {
    // As the engine sends them: fields in alphabetical order.
    const engine = JSON.parse('{"Swap":{"chip":0,"color":"Red","give":1,"target":1}}') as NyseAction;
    expect(same(engine, { Swap: { chip: 0, give: 1, target: 1, color: "Red" } })).toBe(true);
    expect(same(engine, { Swap: { chip: 0, give: 2, target: 1, color: "Red" } })).toBe(false);
  });

  it("asks a swap's victim which chip to hand over", () => {
    const v: NyseView = {
      ...VIEW,
      me: 2,
      hands: [[{ color: "Blue", kind: null }], [], [{ color: "Green", kind: "Aggressive" }, { color: "Green", kind: "Plain" }]],
      phase: { Surrender: { victim: 2, color: "Green" } },
      offered: { color: "Red", kind: null },
      pending: [2],
      legal: [{ Surrender: { chip: 0 } }, { Surrender: { chip: 1 } }],
    };
    const html = render(v, 2);
    expect(html).toContain("Ana t&#x27;échange un jeton rouge");
    expect(html).toContain('aria-label="vert (alimentation), investissement agressif"');
  });

  it("ranks the fortunes at the end", () => {
    const html = render({ ...VIEW, phase: "Over", pending: [], legal: [], ranks: [0, 2, 1] });
    expect(html).toContain("<li>Ana : 7 M$ (2 jetons)</li><li>Cléo : 5 M$ (1 jeton)</li>");
  });
});
