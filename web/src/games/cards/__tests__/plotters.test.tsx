import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { PlottersBoard } from "../plotters/Board";
import type { PlAction, PlCard, PlColor, PlView, PlayerView } from "../plotters/types";

const NAMES = ["Ana", "Hugo", "Lea", "Zoe"];
const card = (color: PlColor, value: number): PlCard => ({ color, value });

const player = (over: Partial<PlayerView> = {}): PlayerView => ({
  piles: [[], [], [], []],
  discard: [],
  kept: null,
  score: 0,
  total: 0,
  ...over,
});

function view(over: Partial<PlView> = {}): PlView {
  return {
    players: 4,
    round: 1,
    rounds: 4,
    dealer: 0,
    phase: "Trick",
    tricks: 3,
    hand: [card("Red", 12), card("Blue", 3)],
    handSizes: [2, 2, 2, 2],
    leader: 1,
    turn: 0,
    trick: [
      { seat: 1, card: card("Red", 9) },
      { seat: 2, card: card("Yellow", 4) },
    ],
    trump: "Red",
    colorsInTrick: ["Red", "Yellow"],
    colorsFull: false,
    playable: [card("Red", 12), card("Blue", 3)],
    pickSize: 2,
    restSize: 2,
    provisional: { first: 1, second: 2 },
    picker: null,
    keeper: null,
    lastTrick: null,
    playersView: [
      player({ piles: [[card("Blue", 1)], [], [card("Red", 2), card("Red", 5)], []], total: 14 }),
      player({
        kept: ["Green", "Red"],
        piles: [[], [card("Green", 1)], [card("Red", 3)], []],
        discard: [card("Blue", 7)],
      }),
      player(),
      player(),
    ],
    history: [{ scores: [14, 9, 3, 0], blocked: 3, tricks: 6 }],
    over: false,
    winners: [],
    ...over,
  };
}

function render(v: PlView, legal: PlAction[], me: number | null = 0) {
  return renderToStaticMarkup(
    <PlottersBoard view={v} legalActions={legal} pending={[0]} me={me} seatNames={NAMES} submit={() => {}} />,
  );
}

describe("Plotters Inc. board", () => {
  it("shows the trick with its trump, the hand and the provisional winners", () => {
    const html = render(view(), [{ Play: card("Red", 12) }, { Play: card("Blue", 3) }]);
    expect(html).toContain('aria-label="9 rouge"');
    expect(html).toContain('aria-label="12 rouge"');
    expect(html).toContain("Atout :");
    expect(html).toContain("(atout)");
    expect(html).toContain("(plus faible)");
    expect(html).toContain("Manche 1 : Ana 14, Hugo 9, Lea 3, Zoe 0 (arrêtée : Zoe ne pouvait pas jouer)");
  });

  it("dims the cards that cannot be played", () => {
    const html = render(view({ colorsFull: true, playable: [card("Red", 12)] }), [{ Play: card("Red", 12) }]);
    expect(html).toContain("trois couleurs");
    expect(html).toContain("dimmed");
  });

  it("lets the first winner pick and a player with four colours keep two", () => {
    const pick = render(
      view({ phase: "Pick", turn: null, picker: 0, provisional: { first: 0, second: 2 }, playable: [] }),
      [{ Pick: { cards: [card("Red", 9), card("Yellow", 4)] } }],
    );
    expect(pick).toContain("Choisis 2 cartes du pli");
    expect(pick).toContain("Prendre");
    const keep = render(view({ phase: "Keep", turn: null, keeper: 0, trick: [], playable: [] }), [
      { Keep: { colors: ["Blue", "Green"] } },
      { Keep: { colors: ["Red", "Yellow"] } },
    ]);
    expect(keep).toContain("quatre couleurs");
    expect(keep).toContain("Bleu + Vert");
  });

  it("names the winner", () => {
    const playersView = view().playersView.map((p, i) => ({ ...p, total: [30, 21, 12, 9][i] }));
    expect(render(view({ over: true, winners: [0], playersView, trick: [] }), [])).toContain(
      "Ana gagne avec 30 points.",
    );
  });
});
