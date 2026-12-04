import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { BargainHunterBoard } from "../bargain-hunter/Board";
import type { BhAction, BhCard, BhView } from "../bargain-hunter/types";

const NAMES = ["Ana", "Hugo", "Lea"];
const item = (color: "Red" | "Blue" | "Green", number: number): BhCard => ({ Item: { color, number } });

function view(over: Partial<BhView> = {}): BhView {
  return {
    players: 3,
    round: 1,
    rounds: 6,
    dealer: 0,
    phase: "Trick",
    leader: 1,
    turn: 0,
    hand: [item("Red", 5), item("Blue", 3), "Offer"],
    handSizes: [3, 3, 3],
    trick: [
      { seat: 1, card: item("Red", 9), trump: null, higher: null },
      { seat: 2, card: item("Green", 2), trump: true, higher: null },
    ],
    lead: "Red",
    trump: "Green",
    winning: 2,
    lastTrick: null,
    bargain: [
      { cards: [item("Red", 7)], item: 7 },
      { cards: [item("Blue", 4), item("Green", 4)], item: 4 },
      { cards: [item("Red", 1)], item: 1 },
    ],
    junkSizes: [2, 0, 3],
    myJunk: [item("Red", 2), item("Blue", 2)],
    cleanOptions: [],
    stock: 40,
    trash: 6,
    minTrash: 3,
    cleanPass: 1,
    cleanPasses: 1,
    finalRound: false,
    scores: [-1, 2, -2],
    recent: [{ seat: 2, item: 6, trashed: 3, added: 1 }],
    over: false,
    winners: [],
    ...over,
  };
}

function render(v: BhView, legal: BhAction[], me: number | null = 0) {
  return renderToStaticMarkup(
    <BargainHunterBoard view={v} legalActions={legal} pending={[0]} me={me} seatNames={NAMES} submit={() => {}} />,
  );
}

describe("Bargain Hunter board", () => {
  it("shows the trick with its trump, the piles and the log", () => {
    const html = render(view(), [{ Play: { card: item("Red", 5), trump: null, higher: null } }]);
    expect(html).toContain('aria-label="Rouge 9"');
    expect(html).toContain("Atout : Vert.");
    expect(html).toContain("Lea gagne pour l&#x27;instant.");
    expect(html).toContain("Lea vide les 6 de son rebut : 3 à la poubelle, 1 aux aubaines (il chasse les 6).");
    expect(html).toContain("Ton rebut (2)");
  });

  it("shows a card of the hand that can be played", () => {
    const html = render(view(), [
      { Play: { card: item("Blue", 3), trump: false, higher: null } },
      { Play: { card: item("Blue", 3), trump: true, higher: null } },
    ]);
    expect(html).toContain('aria-label="Bleu 3"');
  });

  it("lets a player clean the junk pile or pass", () => {
    const html = render(
      view({
        phase: "Cleaning",
        trick: [],
        cleanOptions: [{ number: 2, count: 4, trashed: 3, added: 1 }],
      }),
      [{ Clean: 2 }, "Skip"],
    );
    expect(html).toContain("Les 2 (4) : 3 à la poubelle, 1 aux aubaines");
    expect(html).toContain("Passer");
  });

  it("names the winner", () => {
    expect(render(view({ over: true, winners: [1], scores: [3, 9, 1] }), [])).toContain("Hugo gagne avec 9 points.");
  });
});
