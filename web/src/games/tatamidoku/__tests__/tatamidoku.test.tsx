import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { arrowTo, numberOf, TatamidokuBoard } from "../Board";
import type { TatamidokuAction, TatamidokuView } from "../types";

function view(patch: Partial<TatamidokuView> = {}): TatamidokuView {
  const values = Array.from({ length: 36 }, () => 0);
  values[0] = 1;
  values[1] = 2;
  values[2] = 3;
  return {
    level: "Normal",
    side: 6,
    matSize: 3,
    repeats: 2,
    mats: values.map((_, c) => Math.floor(c / 3)),
    upright: Array.from({ length: 12 }, () => false),
    values,
    given: [0],
    hinted: [1],
    conflicts: [],
    status: "Playing",
    moves: 2,
    solution: null,
    ...patch,
  };
}

function render(v: TatamidokuView) {
  const legal: TatamidokuAction[] = v.level === "Hard" ? ["Clear", "GiveUp"] : ["Hint", "Clear", "GiveUp"];
  return renderToStaticMarkup(
    <TatamidokuBoard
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

const count = (html: string, name: string) => (html.match(new RegExp(`class="td-cell[^"]*\\b${name}\\b`, "g")) ?? []).length;

describe("Tatamidoku board", () => {
  it("shows every cell, telling clues, hints and conflicts apart", () => {
    const html = render(view({ conflicts: [2] }));
    expect(html.match(/class="td-cell/g)).toHaveLength(36);
    expect([count(html, "td-given"), count(html, "td-hinted"), count(html, "td-wrong")]).toEqual([1, 1, 1]);
    expect(html).toContain("ligne 1, colonne 3 : 3, erreur");
    expect(html).toContain("2 fois par ligne");
  });

  it("offers neither hint nor undo at level Hard", () => {
    expect(render(view())).toContain("Annuler");
    expect(render(view())).toContain("Indice");
    const hard = render(view({ level: "Hard" }));
    expect(hard).not.toContain("Annuler");
    expect(hard).not.toContain("Indice");
  });

  it("shows the solution at the end and the numbers it corrects", () => {
    const solution = Array.from({ length: 36 }, () => 1);
    const html = render(view({ status: "GaveUp", solution }));
    expect(html).toContain("ligne 6, colonne 6 : 1");
    expect(count(html, "td-wrong")).toBe(2);
    expect(html).not.toContain("Tout effacer");
    expect(render(view({ status: "Won", solution: view().values }))).toContain("avec 1 indice. Gagné");
  });

  it("moves with the arrows without leaving the grid", () => {
    expect(["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown"].map((k) => arrowTo(k, 0, 6))).toEqual([0, 1, 0, 6]);
    expect(["ArrowRight", "ArrowDown"].map((k) => arrowTo(k, 35, 6))).toEqual([35, 35]);
    expect(arrowTo("a", 0, 6)).toBeNull();
  });

  it("reads the numbers of the grid only", () => {
    expect(["1", "3", "4", "0", "Backspace", "x"].map((k) => numberOf(k, 3))).toEqual([1, 3, null, 0, 0, null]);
  });
});
