import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { BookshopBoard } from "../bookshop/Board";
import type { BkAction, BkCard, BkView } from "../bookshop/types";

const NAMES = ["Ana", "Hugo", "Léa"];
const C = (suit: number, value: number): BkCard => ({ suit, value });

const VIEW: BkView = {
  me: 0,
  hand: [C(0, 3), C(0, 9), C(1, 4)],
  adding: [],
  handCounts: [3, 4, 4],
  suits: 3,
  won: [[C(1, 2)], [], [C(0, 0), C(0, 5)]],
  counts: [[0, 1, 0], [0, 0, 0], [2, 0, 0]],
  trick: [[2, C(0, 8)]],
  sum: 8,
  limit: 14,
  lastTrick: null,
  finalTrick: false,
  dumping: false,
  done: [false, false, false],
  choosing: false,
  totals: [3, -1, 0],
  history: [],
  dealer: 2,
  leader: 2,
  round: 1,
  rounds: 3,
  turn: 0,
  legal: [{ Play: { card: C(0, 3) } }, { Play: { card: C(0, 9) } }],
};

function render(v: BkView) {
  return renderToStaticMarkup(
    <BookshopBoard view={v} legalActions={v.legal as BkAction[]} pending={v.turn === null ? [] : [v.turn]} me={0} seatNames={NAMES} submit={() => {}} />,
  );
}

describe("American Bookshop board", () => {
  it("asks to follow the dealer's colour and shows the sum", () => {
    const html = render(VIEW);
    expect(html).toContain("Fournis le beige.");
    expect(html).toContain('aria-label="9 beige"');
    expect(html).not.toContain('aria-label="4 vert"');
    expect(html).toContain("Somme : 8 / 14");
  });

  it("lets cards be added face down at the end", () => {
    const html = render({
      ...VIEW,
      trick: [],
      dumping: true,
      turn: null,
      adding: [C(1, 4)],
      done: [false, true, false],
      legal: [{ Add: { card: C(0, 3) } }, { Add: { card: C(0, 9) } }, "Done"],
    });
    expect(html).toContain("ajoute face cachée");
    expect(html).toContain("Terminer");
    expect(html).toContain("a décidé");
    expect(html).toContain("ajoutées :");
  });
});
