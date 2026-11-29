import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { NeinNimmtBoard } from "../nein-nimmt/Board";
import type { NnAction, NnView } from "../nein-nimmt/types";
import type { Card, Rank, Suit } from "../types";

const C = (rank: Rank, suit: Suit): Card => ({ kind: "Natural", rank, suit });
const NAMES = ["Ana", "Hugo"];

const VIEW: NnView = {
  me: 0,
  hand: [C("Ace", "Hearts"), C("Seven", "Clubs")],
  handCounts: [2, 3],
  strawmen: [
    [
      { up: C("Queen", "Hearts"), faceDown: true },
      { up: C("Six", "Spades"), faceDown: false },
      { up: null, faceDown: true },
      { up: null, faceDown: false },
    ],
    [
      { up: C("King", "Diamonds"), faceDown: true },
      { up: null, faceDown: false },
      { up: null, faceDown: false },
      { up: null, faceDown: false },
    ],
  ],
  rows: [[C("Six", "Hearts")], [C("Eight", "Spades"), C("Ten", "Clubs")], [C("Jack", "Diamonds")]],
  ninesOut: [C("Nine", "Clubs")],
  unused: 2,
  trick: [[1, C("Ten", "Hearts")]],
  lastTrick: null,
  placing: null,
  captured: [[C("Nine", "Spades")], []],
  points: [-3, 0],
  dealer: 1,
  trickNumber: 9,
  tricks: 15,
  turn: 0,
  legal: [{ Play: { card: C("Ace", "Hearts") } }, { Play: { card: C("Queen", "Hearts") } }],
};

function render(v: NnView) {
  return renderToStaticMarkup(
    <NeinNimmtBoard
      view={v}
      legalActions={v.legal as NnAction[]}
      pending={v.turn === null ? [] : [v.turn]}
      me={0}
      seatNames={NAMES}
      submit={() => {}}
    />,
  );
}

describe("Nein Nimmt! board", () => {
  it("lets the hand and the strawmen follow suit", () => {
    const html = render(VIEW);
    expect(html).toContain('aria-label="as de cœur"');
    expect(html).toContain('aria-label="dame de cœur"');
    expect(html).not.toContain('aria-label="7 de trèfle"');
    expect(html).not.toContain('aria-label="6 de pique"');
    expect(html).toContain("Fournis le cœur.");
    expect(html).toContain("Pli 9 sur 15");
  });

  it("shows points, the set-aside nines and the hidden strawmen", () => {
    const html = render(VIEW);
    expect(html).toContain("-3 pts");
    expect(html).toContain("Écartés à la donne : 9 de trèfle et 2 cartes cachées.");
    expect(html).toContain("nn-down");
  });

  it("offers the rows when a choice is due", () => {
    const v: NnView = {
      ...VIEW,
      trick: [],
      placing: { seat: 0, card: C("Six", "Clubs"), rows: [0, 1, 2], takes: true },
      legal: [{ Place: { row: 0 } }, { Place: { row: 1 } }, { Place: { row: 2 } }],
    };
    const html = render(v);
    expect(html.match(/>Prendre</g)?.length).toBe(3);
    expect(html).toContain("choisis celle que tu prends");
  });
});
