import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { HodgePodgeBoard } from "../hodge-podge/Board";
import type { HpAction, HpCard, HpView } from "../hodge-podge/types";
import type { Suit } from "../types";

const N = (suit: Suit, rank: number): HpCard => ({ kind: "Number", suit, rank });
const NAMES = ["Ana", "Hugo", "Cléo", "Max"];

function view(over: Partial<HpView> = {}): HpView {
  return {
    ringers: false,
    round: 0,
    phase: "Follow",
    turn: 0,
    starter: 1,
    hand: [N("Hearts", 7), N("Spades", 2), { kind: "AllStar" }],
    handSizes: [3, 9, 9, 8],
    benches: [[N("Clubs", 4)], [{ kind: "AllStar" }]],
    decided: [false, false, false, false],
    faceDown: [false, false, false, false],
    myChoice: null,
    received: N("Spades", 2),
    timeouts: [true, false],
    trick: [
      { seat: 1, card: N("Spades", 9), suit: "Spades", rank: 9 },
      { seat: 2, card: N("Clubs", 3), suit: "Clubs", rank: 3 },
      { seat: 3, card: N("Diamonds", 9), suit: "Diamonds", rank: 9 },
    ],
    matchPoint: { Team: 1 },
    recent: [{ Trick: { plays: [], resolution: { Catch: { catcher: 3, caught: 2 } } } }],
    over: false,
    winners: [],
    ...over,
  };
}

function render(v: HpView, legal: HpAction[], me: number | null = 0) {
  return renderToStaticMarkup(
    <HodgePodgeBoard view={v} legalActions={legal} pending={[0]} me={me} seatNames={NAMES} submit={() => {}} />,
  );
}

describe("Hodge Podge Dodgeball board", () => {
  it("shows the benches, the trick, the hand and the match point", () => {
    const legal: HpAction[] = [{ Play: { card: N("Hearts", 7), suit: "Hearts", rank: 7 } }];
    const html = render(view(), legal);
    expect(html).toContain("Banc de Ana et Cléo");
    expect(html).toContain("temps mort disponible");
    expect(html).toContain('aria-label="7♥"');
    expect(html).toContain("Point de match : Hugo et Max.");
    expect(html).toContain("Max attrape Cléo !");
    expect(html).toContain("Ton partenaire t&#x27;a passé 2♠.");
  });

  it("offers the choices of a catch", () => {
    const phase = { Catch: { catcher: 0, next: 1 } };
    const legal: HpAction[] = [{ Retrieve: { card: N("Clubs", 4), to: 2 } }, "NoRetrieve"];
    const html = render(view({ phase }), legal);
    expect(html).toContain("4♣ pour Cléo");
    expect(html).toContain("Ne rien reprendre");
  });

  it("names the winning team", () => {
    const html = render(view({ over: true, phase: "Over", winners: [1, 3] }), [], 0);
    expect(html).toContain("Hugo et Max gagnent le championnat !");
  });
});
