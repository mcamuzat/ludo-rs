import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { MyCabbagesBoard } from "../Board";
import type { MyCabbagesAction, MyCabbagesView } from "../types";

const NAMES = ["Ana", "Hugo", "Lea"];

function view(over: Partial<MyCabbagesView> = {}): MyCabbagesView {
  return {
    players: 3,
    round: 0,
    rounds: 3,
    carts: [
      [6, 5, 4, 3],
      [3, 4, 4, 4],
      [5, 1, 1],
    ],
    sums: [18, 15, 7],
    rolled: [[], [], []],
    step: "Grow",
    turn: 0,
    protected: 2,
    scores: [0, 0, 0],
    history: [],
    events: [],
    over: false,
    winners: [],
    ...over,
  };
}

function render(v: MyCabbagesView, legal: MyCabbagesAction[], me: number | null = 0) {
  return renderToStaticMarkup(
    <MyCabbagesBoard view={v} legalActions={legal} pending={[0]} me={me} seatNames={NAMES} submit={() => {}} />,
  );
}

describe("My Cabbages board", () => {
  it("offers growing on one's own cart and skipping", () => {
    const html = render(view(), [{ Grow: 1 }, { Reroll: 0 }, "Skip"]);
    expect(html).toContain("Ne rien faire pousser");
    expect(html).toContain("+1");
    expect(html).toContain("(épargné ce tour)");
  });

  it("lets the player hit a front cabbage within reach", () => {
    const html = render(view({ step: { Target: { high: 4, low: 2 } } }), [{ Target: 1 }]);
    expect(html).toMatch(/data-seat="1"[\s\S]*?class="cb-die front target"/);
    expect(html).toContain("Vise un chou de tête adverse de 4 ou moins : il perd 2.");
  });

  it("shows the rolled dice to arrange", () => {
    const v = view({ step: { Arrange: { seat: 0 } }, carts: [[], [], []], rolled: [[3, 6, 1, 2], [4, 4, 4, 4], [1, 2, 3, 4]] });
    const html = render(v, [{ Arrange: [6, 3, 2, 1] }]);
    expect(html).toContain("Range tes dés");
    expect(html).toContain("Valider");
  });

  it("tells the events and the winner", () => {
    const events = [
      { Mischief: { seat: 0, high: 3, low: 3 } },
      { Visit: { seat: 0, a: 6, b: 5, cart: 9, wiped: true } },
    ];
    const html = render(view({ events }), []);
    expect(html).toContain("double 3");
    expect(html).toContain("perd tout son chariot");
    expect(render(view({ over: true, winners: [1], scores: [10, 30, 12] }), [])).toContain("Hugo gagne avec 30 points.");
  });
});
