import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { InflationBoard } from "../inflation/Board";
import type { InAction, InView } from "../inflation/types";

const NAMES = ["Ana", "Hugo", "Léa"];
const SCORE = { bid: 0, tricks: 0, points: 0, busted: false };

const VIEW: InView = {
  me: 0,
  hand: [3, 7, 7, 10],
  handCounts: [4, 4, 5],
  bids: [2, 1, 3],
  rows: [[5, 10], [6, 2], [9]],
  numbers: ["105", "26", "9"],
  trick: [[2, 7]],
  lastTrick: null,
  tricks: [1, 0, 1],
  projected: [SCORE, SCORE, SCORE],
  totals: [6, 4, 2],
  history: [],
  dealer: 1,
  handNo: 2,
  hands: 3,
  trickNo: 3,
  bidding: false,
  turn: 0,
  legal: [{ Play: { card: 7 } }],
};

function render(v: InView) {
  return renderToStaticMarkup(
    <InflationBoard view={v} legalActions={v.legal as InAction[]} pending={v.turn === null ? [] : [v.turn]} me={0} seatNames={NAMES} submit={() => {}} />,
  );
}

describe("Inflation! board", () => {
  it("forces the lead number and shows each row's number", () => {
    const html = render(VIEW);
    expect(html).toContain("Tu as un 7 : tu dois le jouer.");
    expect(html).toContain('aria-label="7"');
    expect(html).not.toContain('aria-label="10"');
    expect(html).toContain("105");
    expect(html).toContain("1 / 2 plis");
    expect(html).toContain("Manche 2 sur 3 · pli 3");
  });

  it("offers the bids", () => {
    const html = render({ ...VIEW, bidding: true, trick: [], legal: [0, 1, 2].map((t) => ({ Bid: { tricks: t } })) });
    expect(html).toContain("Combien de plis vas-tu faire ?");
    expect(html.match(/<button type="button">\d+<\/button>/g)?.length).toBe(3);
  });
});
