import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { TroisBoard } from "../Board";
import { CARD_TEXTS } from "../cards";
import type { Face, TroisAction, TroisCard, TroisView } from "../types";

const NAMES = ["Ana", "Hugo"];
const face = (card: TroisCard, attack = 2, shield = 2): Face => ({ card, attack, shield });
const held = (f: Face, attack = f.attack, playable = true) => ({ face: f, now: { attack, shield: f.shield }, playable });

function view(over: Partial<TroisView> = {}): TroisView {
  return {
    me: 0,
    phase: "Round",
    duel: 1,
    target: 2,
    wins: [0, 1],
    chooser: 0,
    round: 2,
    maxRounds: 8,
    lives: [7, 9],
    offer: [],
    hand: [held(face("Brute", 5, 0), 8), held(face("Patience", 0, 1), 0, false), held(face("Elan"))],
    known: [[face("Elan"), face("Patience", 0, 1)], [face("Riposte", 0, 3)]],
    secret: [1, 2],
    previous: [face("Patience", 0, 1), face("Riposte", 0, 3)],
    played: [false, true],
    opened: null,
    myChoice: null,
    rounds: [
      {
        cards: [face("Patience", 0, 1), face("Riposte", 0, 3)],
        stats: [
          { attack: 0, shield: 1 },
          { attack: 0, shield: 3 },
        ],
        lives: [9, 10],
      },
    ],
    duelWinner: null,
    over: false,
    winners: [],
    ...over,
  };
}

function render(v: TroisView, legal: TroisAction[] = [], me: number | null = 0) {
  return renderToStaticMarkup(
    <TroisBoard view={v} legalActions={legal} pending={[0]} me={me} seatNames={NAMES} submit={() => {}} />,
  );
}

describe("Trois board", () => {
  it("offers only the playable cards, with their values of the moment", () => {
    const html = render(view(), [{ Play: { card: "Brute" } }, { Play: { card: "Elan" } }]);
    expect(html).toMatch(/<button[^>]*data-card="Brute"/);
    expect(html).not.toMatch(/<button[^>]*data-card="Patience"/);
    expect(html).toContain('aria-label="attaque 8"');
  });

  it("shows that the opponent has chosen without showing the card", () => {
    const html = render(view());
    expect(html).toContain("Hugo a choisi");
    expect(html.match(/Carte secrète/g)).toHaveLength(2);
  });

  it("lets the chooser take a visible card", () => {
    const draft = view({ phase: "Draft", offer: [face("Pacte", 5, 2), face("Echo", 0, 0)], rounds: [], played: [false, false] });
    const html = render(draft, [{ Take: { card: "Pacte" } }, { Take: { card: "Echo" } }]);
    expect(html).toMatch(/<button[^>]*data-card="Pacte"/);
    expect(html).toContain("tu joueras en premier");
    expect(render(draft, [], 1)).toContain("Ana choisit une des deux cartes visibles.");
  });

  it("ends a duel, then the match", () => {
    const review = render(view({ phase: "Review", duelWinner: 1 }), ["Next"]);
    expect(review).toContain("Hugo gagne le duel.");
    expect(review).toContain("Duel suivant");
    const over = render(view({ phase: "Over", over: true, duelWinner: 1, winners: [1] }));
    expect(over).toContain("Hugo remporte le match !");
    expect(over).not.toContain("Duel suivant");
  });

  it("names every card", () => {
    expect(Object.keys(CARD_TEXTS)).toHaveLength(12);
  });
});
