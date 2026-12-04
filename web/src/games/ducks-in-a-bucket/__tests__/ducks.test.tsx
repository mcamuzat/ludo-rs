import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { DucksInABucketBoard } from "../Board";
import type { DucksAction, DucksView } from "../types";

const NAMES = ["Ana", "Hugo", "Lea"];

function view(over: Partial<DucksView> = {}): DucksView {
  return {
    players: 3,
    round: 0,
    rounds: 3,
    first: 0,
    turn: 1,
    step: "Rolled",
    pool: [2, 3, 5],
    boss: 5,
    bucket: [2, 6],
    bucketCategory: "OnePair",
    bucketHand: [6, 6],
    innings: [{ bucket: [4, 4, 3], lost: false, category: "OnePair", hand: [4, 4, 3] }, null, null],
    scores: [0, 0, 0],
    history: [],
    last: { Promoted: { seat: 1, dice: [6] } },
    over: false,
    winners: [],
    ...over,
  };
}

function render(v: DucksView, legal: DucksAction[], me: number | null = 1) {
  return renderToStaticMarkup(
    <DucksInABucketBoard view={v} legalActions={legal} pending={[1]} me={me} seatNames={NAMES} submit={() => {}} />,
  );
}

describe("Ducks in a Bucket board", () => {
  it("shows the boss, the free dice, the bucket and its hand", () => {
    const html = render(view(), [{ Promote: [2, 3] }, { Promote: [5] }, { Decline: 2 }]);
    expect(html).toContain('aria-label="Boss 5"');
    expect(html).toContain("Paire (6-6)");
    expect(html).toContain("Paire (4-4-3)");
    expect(html).toContain("Jeter un 2 et relancer");
  });

  it("offers stop and reroll after a promotion", () => {
    const html = render(view({ step: "Promoted" }), ["Stop", "Reroll"]);
    expect(html).toContain("S&#x27;arrêter");
    expect(html).toContain("Relancer");
  });

  it("shows a lost bucket and the winner", () => {
    const innings = [{ bucket: [], lost: true, category: null, hand: [] }, null, null];
    expect(render(view({ innings }), [], 0)).toContain("Seau perdu");
    const html = render(view({ over: true, winners: [2], scores: [4, 5, 7] }), [], 0);
    expect(html).toContain("Lea gagne avec 7 points.");
  });
});
