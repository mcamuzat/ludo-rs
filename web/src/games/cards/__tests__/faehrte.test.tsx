import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { FaehrteBoard } from "../faehrte/Board";
import type { FaView } from "../faehrte/types";

const NAMES = ["Peter", "Sabine", "Frank", "Julia"];
const y = (value: number) => ({ Suit: { color: "Yellow" as const, value } });

function view(over: Partial<FaView> = {}): FaView {
  return {
    me: 0,
    players: 4,
    hand: [y(3), { Suit: { color: "Red", value: 0 } }],
    handCounts: [2, 2, 2, 2],
    myHidden: y(12),
    hasHidden: [true, true, true, true],
    setAside: [],
    revealed: [{ Suit: { color: "Red", value: 1 } }],
    pile: 4,
    revealedTotal: 1,
    limit: 23,
    plus: null,
    trump: "Red",
    phase: "Tricks",
    turn: 0,
    trick: [],
    lastTrick: null,
    tricks: [1, 1, 0, 0],
    scores: [0, 0, 0, 0],
    round: 1,
    rounds: 8,
    dealer: 3,
    jokers: false,
    lastRound: null,
    legal: [{ Play: y(3) }, { Play: { Suit: { color: "Red", value: 0 } } }],
    ...over,
  };
}

const render = (v: FaView) =>
  renderToStaticMarkup(<FaehrteBoard view={v} legalActions={v.legal} pending={[0]} me={0} seatNames={NAMES} submit={() => {}} />);

describe("Auf falscher Fährte board", () => {
  it("shows the trump, the revealed total and the hidden card", () => {
    const html = render(view());
    expect(html).toContain("atout");
    expect(html).toContain("Total visible 1 (1 carte sur 4)");
    expect(html).toContain("Ta carte cachée : jaune 12");
    expect(html).toContain('aria-label="jaune 3"');
  });

  it("offers the trump change", () => {
    const html = render(view({ phase: { Trump: { seat: 0 } }, legal: ["KeepTrump", { Trump: "Blue" }] }));
    expect(html).toContain("Garder l&#x27;atout rouge");
    expect(html).toContain("Atout bleu");
  });

  it("names the round kind and the winner", () => {
    expect(render(view({ plus: true, revealedTotal: 30 }))).toContain("Manche Plus (30 &gt; 23)");
    expect(render(view({ phase: "Over", scores: [10, 12, 3, 4], legal: [] }))).toContain("Sabine gagne avec 12 points.");
  });
});
