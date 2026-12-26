import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { adjacent, nextMark, RenardsMenteursBoard } from "../Board";
import type { Mark, RenardsMenteursAction, RenardsMenteursView } from "../types";

function view(patch: Partial<RenardsMenteursView> = {}): RenardsMenteursView {
  const marks: Mark[] = Array.from({ length: 36 }, () => "Blank");
  marks[0] = "Fox";
  marks[1] = "Owl";
  return {
    level: "Medium",
    size: "Medium",
    side: 6,
    clues: marks.map((_, i) => i % 4),
    marks,
    fixed: [1],
    hints: 0,
    foxes: 16,
    foxesMarked: 1,
    conflicts: [],
    status: "Playing",
    moves: 1,
    solution: null,
    ...patch,
  };
}

function render(v: RenardsMenteursView, legal: RenardsMenteursAction[] = ["Hint", "Clear", "GiveUp"]) {
  return renderToStaticMarkup(
    <RenardsMenteursBoard
      view={v}
      legalActions={v.status === "Playing" ? legal : []}
      pending={v.status === "Playing" ? [0] : []}
      me={0}
      seatNames={["Toi"]}
      submit={() => {}}
      assist={{ vsAi: false, takeBack: () => {} }}
    />,
  );
}

const count = (html: string, name: string) => (html.match(new RegExp(`class="rm-burrow[^"]*\\b${name}\\b`, "g")) ?? []).length;

describe("Renards menteurs board", () => {
  it("shows every burrow with its number, its mark and the count of foxes", () => {
    const html = render(view());
    expect(html.match(/class="rm-clue"/g)).toHaveLength(36);
    expect([count(html, "rm-fox"), count(html, "rm-owl"), count(html, "rm-fixed")]).toEqual([1, 1, 1]);
    expect(html).toContain("ligne 1, colonne 1 : dit 0, renard");
    expect(html).toContain("1 sur 16");
  });

  it("cycles fox, owl, nothing, and back with a right click", () => {
    expect([nextMark("Blank"), nextMark("Fox"), nextMark("Owl")]).toEqual(["Fox", "Owl", "Blank"]);
    expect([nextMark("Blank", true), nextMark("Owl", true), nextMark("Fox", true)]).toEqual(["Owl", "Fox", "Blank"]);
  });

  it("knows the four neighbours, not across the edge", () => {
    expect([8, 13, 15, 20].every((c) => adjacent(6, 14, c))).toBe(true);
    expect(adjacent(6, 14, 7)).toBe(false);
    expect(adjacent(6, 5, 6)).toBe(false);
  });

  it("flags contradictions and a full but wrong count", () => {
    expect(count(render(view({ conflicts: [0] })), "rm-wrong")).toBe(1);
    expect(render(view({ foxesMarked: 16 }))).toContain("au moins une marque est fausse");
  });

  it("shows the answer and the wrong marks at the end, without the buttons", () => {
    const html = render(view({ status: "GaveUp", solution: [1, 2, 3] }));
    expect([count(html, "rm-fox"), count(html, "rm-owl"), count(html, "rm-wrong")]).toEqual([3, 33, 2]);
    expect(html).not.toContain("Indice");
    expect(render(view({ status: "Won", hints: 2, solution: [0] }))).toContain("avec 2 indices : gagné");
  });

  it("greys out what the engine refuses", () => {
    expect(render(view(), ["Hint", "GiveUp"])).toMatch(/<button type="button" disabled="">Effacer/);
  });
});
