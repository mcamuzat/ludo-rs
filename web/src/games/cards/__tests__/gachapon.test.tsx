import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { GachaponBoard, cardName } from "../gachapon/Board";
import type { GcAction, GcCard, GcView } from "../gachapon/types";

const NAMES = ["Ana", "Hugo", "Léa"];
const T = (suit: number, yen: number): GcCard => ({ kind: "Toy", suit, rank: yen / 100 - 2 });
// The rulebook's chart, toys[suit][rank].
const TOYS = Array.from({ length: 7 }, (_, s) => Array.from({ length: 7 }, (_, r) => (6 - r + 7 - s) % 7));

const VIEW: GcView = {
  me: 0,
  hand: [T(0, 500), T(2, 300)],
  handCounts: [2, 2, 2],
  pileCounts: [],
  deck: 6,
  money: [42, 50, 1],
  spent: [true, false, true],
  active: [true, true, false],
  collections: [[T(0, 800)], [], [T(1, 700), T(0, 800)]],
  setPoints: [1, 0, 2],
  refund: [false, false, true],
  trick: [[1, T(0, 600)]],
  buying: null,
  refunds: false,
  lastTrick: null,
  totals: [12, 9, 4],
  history: [],
  round: 2,
  rounds: 3,
  tricksPlayed: 4,
  leader: 1,
  topPrice: 5,
  toys: TOYS,
  turn: 0,
  legal: [{ Play: { card: T(0, 500) } }],
};

function render(v: GcView) {
  return renderToStaticMarkup(
    <GachaponBoard
      view={v}
      legalActions={v.legal as GcAction[]}
      pending={v.turn === null ? [] : [v.turn]}
      me={0}
      seatNames={NAMES}
      submit={() => {}}
    />,
  );
}

describe("Gachapon Trick board", () => {
  it("names toys from the chart", () => {
    expect(cardName(T(0, 800), TOYS)).toBe("sanglier rouge ¥800");
    expect(cardName(T(1, 800), TOYS)).toBe("robot vert ¥800");
    expect(cardName({ kind: "Refund" }, TOYS)).toBe("Remboursement");
  });

  it("asks to follow a colour of the trick and shows money and players out", () => {
    const html = render(VIEW);
    expect(html).toContain("Joue une couleur déjà posée.");
    expect(html).toContain(`aria-label="${cardName(T(0, 500), TOYS)}"`);
    expect(html).not.toContain(`aria-label="${cardName(T(2, 300), TOYS)}"`);
    expect(html).toContain("¥4200");
    expect(html).toContain("hors manche");
    expect(html).toContain("Manche 2 sur 3 · pli 5");
  });

  it("offers the trick to its winner", () => {
    const html = render({
      ...VIEW,
      trick: [],
      buying: { seat: 0, offer: [T(0, 600), T(1, 200)], last: false, bought: 0, topBought: false },
      legal: [{ Buy: { card: T(0, 600) } }, { Buy: { card: T(1, 200) } }, "BuyTop"],
    });
    expect(html).toContain("achète au moins une carte");
    expect(html).toContain("Carte du dessus (¥500)");
    expect(html).not.toContain("Terminer");
  });
});
