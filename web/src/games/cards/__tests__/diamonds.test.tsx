import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { DiamondsBoard } from "../diamonds/Board";
import type { DmAction, DmView } from "../diamonds/types";

const NAMES = ["Ana", "Hugo", "Lea"];

function view(over: Partial<DmView> = {}): DmView {
  return {
    players: 3,
    partners: false,
    round: 0,
    rounds: 6,
    dealer: 2,
    phase: "Trick",
    passCount: 2,
    hand: [
      { suit: "Diamonds", value: 12 },
      { suit: "Spades", value: 3 },
    ],
    handSizes: [2, 2, 2],
    chosen: null,
    passed: [{ suit: "Clubs", value: 1 }],
    received: [{ suit: "Diamonds", value: 12 }],
    leader: 1,
    turn: 0,
    trick: [{ seat: 1, card: { suit: "Spades", value: 9 } }],
    led: "Spades",
    lastTrick: null,
    tricks: [1, 2, 0],
    taken: [
      [1, 0, 2, 0],
      [0, 3, 3, 0],
      [0, 0, 0, 0],
    ],
    teamOf: [0, 1, 2],
    teams: [
      { seats: [0], showroom: 4, vault: 2, score: 8 },
      { seats: [1], showroom: 3, vault: null, score: null },
      { seats: [2], showroom: 0, vault: null, score: null },
    ],
    stealing: null,
    recent: [
      { seat: 1, suit: "Clubs", cause: "Trick", effect: { Stole: 2 } },
      { seat: 2, suit: "Diamonds", cause: "Discard", effect: "ToVault" },
    ],
    over: false,
    winners: [],
    ...over,
  };
}

function render(v: DmView, legal: DmAction[], me: number | null = 0) {
  return renderToStaticMarkup(
    <DiamondsBoard view={v} legalActions={legal} pending={[0]} me={me} seatNames={NAMES} submit={() => {}} />,
  );
}

describe("Diamonds board", () => {
  it("shows the trick, the hand, the showrooms and the secret vaults", () => {
    const html = render(view(), [{ Play: { suit: "Spades", value: 3 } }]);
    expect(html).toContain('aria-label="9♠"');
    expect(html).toContain('aria-label="3♠"');
    expect(html).toContain("Reçu : 12♦");
    expect(html).toContain("<td>?</td>");
    expect(html).toContain("Hugo (remporte le pli, ♣) : prend un diamant dans la vitrine de Lea.");
    expect(html).toContain("Lea (ne fournit pas, ♦) : un diamant de la réserve au coffre.");
  });

  it("lets the dealer choose the pass and a club player choose a showroom", () => {
    const html = render(view({ phase: "PassCount", turn: null, trick: [] }), [
      { PassCount: 1 },
      { PassCount: 2 },
      { PassCount: 3 },
    ]);
    expect(html).toContain("combien de cartes");
    const steal = render(view({ stealing: 0, turn: null }), [{ Steal: 1 }, { Steal: 2 }]);
    expect(steal).toContain("Prends un diamant dans la vitrine de");
    expect(steal).toContain("Hugo (3)");
  });

  it("names the winner", () => {
    const teams = view().teams.map((t, i) => ({ ...t, vault: 5, score: [20, 14, 9][i] }));
    expect(render(view({ over: true, winners: [0], teams }), [])).toContain("Ana gagne avec 20 points.");
  });
});
