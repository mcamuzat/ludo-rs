import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { ClochesSiffletsBoard, nextMark } from "../Board";
import type { ClochesSiffletsAction, ClochesSiffletsView, Line, Mark } from "../types";

const open = (...groups: number[]): Line => ({ groups, state: "Open" });

function view(patch: Partial<ClochesSiffletsView> = {}): ClochesSiffletsView {
  return {
    size: "Small",
    side: 2,
    rows: [{ groups: [2], state: "Done" }, open(1)],
    columns: [open(), open(1)],
    marks: ["Bell", "Bell", "Blank", "Whistle"],
    hinted: [3],
    blanks: 1,
    status: "Playing",
    moves: 3,
    solution: null,
    ...patch,
  };
}

function render(v: ClochesSiffletsView, legal: ClochesSiffletsAction[] = ["Hint", "Clear", "GiveUp"]) {
  return renderToStaticMarkup(
    <ClochesSiffletsBoard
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

const cells = (html: string, name: string) => (html.match(new RegExp(`class="cs-cell[^"]*\\b${name}\\b`, "g")) ?? []).length;

describe("Cloches et sifflets board", () => {
  it("shows the marks and the clues, 0 for a line without a group", () => {
    const html = render(view());
    expect([cells(html, "cs-bell"), cells(html, "cs-whistle"), cells(html, "cs-blank")]).toEqual([2, 1, 1]);
    expect(cells(html, "cs-hinted")).toBe(1);
    expect(html).toContain("Ligne 1, cloches : 2, complet");
    expect(html).toContain("Colonne 1, sifflets : 0");
    expect(html).toContain("ligne 2, colonne 2 : sifflet");
  });

  it("cycles from either symbol", () => {
    const marks: Mark[] = ["Blank", "Bell", "Whistle"];
    expect(marks.map((m) => nextMark(m, "Bell"))).toEqual(["Bell", "Whistle", "Blank"]);
    expect(marks.map((m) => nextMark(m, "Whistle"))).toEqual(["Whistle", "Blank", "Bell"]);
  });

  it("offers to fill only the lines the engine allows", () => {
    const html = render(view(), [{ Fill: { line: 2 } }, "GiveUp"]);
    expect(html.match(/Remplir les cases vides"/g)).toHaveLength(2); // label and title of one clue
    expect(html).toContain("Colonne 1, sifflets : 0. Remplir les cases vides");
  });

  it("flags an impossible clue and a full but wrong grid", () => {
    const html = render(view({ rows: [{ groups: [1], state: "Broken" }, open(1)], blanks: 0 }));
    expect(html).toContain("Ligne 1, cloches : 1, impossible");
    expect(html).toContain("La grille est pleine");
  });

  it("shows the answer and the wrong marks at the end, without the buttons", () => {
    const html = render(view({ status: "GaveUp", solution: ["Bell", "Whistle", "Bell", "Whistle"] }));
    expect([cells(html, "cs-bell"), cells(html, "cs-whistle"), cells(html, "cs-wrong")]).toEqual([2, 2, 1]);
    expect(html).not.toContain("Indice");
    expect(render(view({ status: "Won", solution: view().marks }))).toContain("avec 1 indice. Gagné");
  });
});
