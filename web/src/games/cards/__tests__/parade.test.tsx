import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { ParadeBoard } from "../parade/Board";
import type { PdAction, PdCard, PdView } from "../parade/types";

const NAMES = ["Ana", "Hugo", "Léa"];
const C = (color: number, value: number): PdCard => ({ color, value });

const VIEW: PdView = {
  me: 0,
  hand: [C(0, 3), C(2, 3), C(5, 9)],
  preview: [[C(0, 3)], [C(2, 0), C(2, 7), C(0, 3)], []],
  discarding: [],
  handCounts: [3, 5, 5],
  parade: [C(1, 5), C(2, 0), C(2, 7), C(0, 3), C(1, 7)],
  drawCount: 30,
  taken: [[C(1, 2)], [], [C(0, 0), C(0, 5)]],
  colors: [1, 0, 1],
  leads: [
    [false, true, false, false, false, false],
    [false, false, false, false, false, false],
    [true, false, false, false, false, false],
  ],
  scores: [-2, 0, -2],
  lastRound: false,
  turnsLeft: 0,
  discardingPhase: false,
  done: [false, false, false],
  discarded: [[], [], []],
  over: false,
  turn: 0,
  legal: [{ Play: { card: C(0, 3) } }, { Play: { card: C(2, 3) } }, { Play: { card: C(5, 9) } }],
};

function render(v: PdView) {
  return renderToStaticMarkup(
    <ParadeBoard view={v} legalActions={v.legal as PdAction[]} pending={v.turn === null ? [] : [v.turn]} me={0} seatNames={NAMES} submit={() => {}} />,
  );
}

describe("Parade board", () => {
  it("shows the parade, the draw pile and what each card would take", () => {
    const html = render(VIEW);
    expect(html).toContain("Pioche : 30");
    expect(html).toContain('aria-label="cortège"');
    expect(html).toContain('aria-label="3 vert"');
    expect(html).toContain("prend 3 (10)");
    expect(html).toContain("ne prend rien");
    expect(html).toContain("1 couleur sur 6");
  });

  it("announces the last round", () => {
    const html = render({ ...VIEW, lastRound: true, turnsLeft: 2 });
    expect(html).toContain("Dernier tour · 2 tours à jouer");
  });

  it("asks for two cards to throw away, in secret", () => {
    const html = render({
      ...VIEW,
      turn: null,
      discardingPhase: true,
      hand: [C(0, 3), C(2, 3), C(5, 9)],
      discarding: [C(1, 4)],
      done: [false, true, false],
      legal: [{ Discard: { card: C(0, 3) } }, { Discard: { card: C(2, 3) } }, { Discard: { card: C(5, 9) } }],
    });
    expect(html).toContain("Défausse finale");
    expect(html).toContain("choisis 2 cartes à défausser");
    expect(html).toContain("a choisi");
    expect(html).toContain("à défausser :");
  });

  it("reveals what was thrown away once the game is over", () => {
    const html = render({ ...VIEW, over: true, turn: null, hand: [], preview: [], legal: [], discarded: [[C(3, 1)], [C(4, 2)], []] });
    expect(html).toContain("Partie terminée");
    expect(html).toContain("défaussées :");
  });
});
