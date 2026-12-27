import { useState, type CSSProperties } from "react";
import type { BoardProps } from "../registry";
import type { ClochesSiffletsAction, ClochesSiffletsView, Line, Mark } from "./types";
import "./cloches-sifflets.css";

const NAME: Record<Mark, string> = { Blank: "vide", Bell: "cloche", Whistle: "sifflet" };
const LINE_STATE: Record<Line["state"], string> = { Open: "", Done: ", complet", Broken: ", impossible" };

/** What a click writes: the first symbol, then the other one, then nothing. */
export function nextMark(mark: Mark, first: "Bell" | "Whistle"): Mark {
  const cycle: Mark[] = first === "Bell" ? ["Blank", "Bell", "Whistle"] : ["Blank", "Whistle", "Bell"];
  return cycle[(cycle.indexOf(mark) + 1) % 3];
}

function Bell() {
  return (
    <svg viewBox="0 0 24 24" aria-hidden="true" className="cs-icon-bell">
      <path d="M12 2.5a1.6 1.6 0 0 1 1.6 1.7C16.7 5 18.4 7.6 18.4 11c0 3.6.9 5 2.1 6.3v1.2H3.5v-1.2C4.7 16 5.6 14.6 5.6 11c0-3.4 1.7-6 4.8-6.8A1.6 1.6 0 0 1 12 2.5Z" />
      <path d="M9.5 19.7h5a2.5 2.3 0 0 1-5 0Z" />
    </svg>
  );
}

function Whistle() {
  return (
    <svg viewBox="0 0 24 24" aria-hidden="true" className="cs-icon-whistle">
      <path
        fillRule="evenodd"
        d="M2 7h19.5v4.5h-6.2a6 6 0 1 1-10.9-.2L2 10.5ZM9.8 11.3a2.7 2.7 0 1 0 0 5.4 2.7 2.7 0 0 0 0-5.4Z"
      />
      <path d="M10.5 2.5h2v3h-2ZM15.7 3.2l1.7 1-1.5 2.3h-2.2Z" />
    </svg>
  );
}

function Symbol({ mark }: { mark: Mark }) {
  if (mark === "Bell") return <Bell />;
  if (mark === "Whistle") return <Whistle />;
  return null;
}

function statusText(v: ClochesSiffletsView): string | null {
  if (v.status === "Won") {
    const n = v.hinted.length;
    return `Grille résolue ${n === 0 ? "sans indice" : `avec ${n} indice${n > 1 ? "s" : ""}`}. Gagné\u00a0!`;
  }
  if (v.status === "GaveUp") {
    const wrong = v.marks.some((m, cell) => m !== "Blank" && m !== v.solution?.[cell]);
    return `Voici la solution.${wrong ? " Les cases bordées de rouge étaient fausses." : ""}`;
  }
  if (v.blanks === 0) return "La grille est pleine, mais les nombres en rouge ne sont pas respectés.";
  return null;
}

export function ClochesSiffletsBoard({ view, legalActions, me, submit, assist }: BoardProps) {
  const v = view as ClochesSiffletsView;
  const legal = legalActions as ClochesSiffletsAction[];
  const playing = v.status === "Playing" && me !== null;
  const [first, setFirst] = useState<"Bell" | "Whistle">("Bell");
  const second = first === "Bell" ? "Whistle" : "Bell";
  const [focus, setFocus] = useState<number | null>(null);
  const status = statusText(v);
  const fillable = new Set(legal.flatMap((a) => (typeof a === "object" && "Fill" in a ? [a.Fill.line] : [])));
  const lastHint = v.hinted.at(-1);

  const press = (cell: number, symbol: "Bell" | "Whistle") => {
    if (playing && !v.hinted.includes(cell)) submit({ Mark: { cell, mark: nextMark(v.marks[cell], symbol) } });
  };

  const clue = (line: Line, index: number, isRow: boolean) => {
    const number = isRow ? index : v.side + index;
    const groups = line.groups.length > 0 ? line.groups : [0];
    const near = focus !== null && (isRow ? Math.floor(focus / v.side) : focus % v.side) === index;
    const what = isRow ? `Ligne ${index + 1}, cloches` : `Colonne ${index + 1}, sifflets`;
    const canFill = playing && fillable.has(number);
    return (
      <button
        key={`clue-${number}`}
        type="button"
        className={`cs-clue ${isRow ? "cs-row" : "cs-col"} cs-${line.state.toLowerCase()}${playing && near ? " cs-near" : ""}`}
        aria-label={`${what} : ${groups.join(" ")}${LINE_STATE[line.state]}${canFill ? ". Remplir les cases vides" : ""}`}
        title={canFill ? "Remplir les cases vides" : undefined}
        disabled={!canFill}
        onClick={() => submit({ Fill: { line: number } })}
      >
        {groups.map((n, i) => (
          <span key={i}>{n}</span>
        ))}
      </button>
    );
  };

  const square = (cell: number) => {
    const mark = v.solution ? v.solution[cell] : v.marks[cell];
    const wrong = v.solution !== null && v.marks[cell] !== "Blank" && v.marks[cell] !== mark;
    const hinted = v.hinted.includes(cell);
    const classes = [
      "cs-cell",
      `cs-${mark.toLowerCase()}`,
      hinted ? "cs-hinted" : "",
      playing && cell === lastHint ? "cs-last" : "",
      wrong ? "cs-wrong" : "",
    ]
      .filter(Boolean)
      .join(" ");
    const place = `ligne ${Math.floor(cell / v.side) + 1}, colonne ${(cell % v.side) + 1}`;
    return (
      <button
        key={cell}
        type="button"
        className={classes}
        aria-label={`${place} : ${NAME[mark]}${wrong ? ", marque fausse" : ""}`}
        aria-disabled={!playing || hinted}
        onPointerEnter={() => setFocus(cell)}
        onFocus={() => setFocus(cell)}
        onBlur={() => setFocus(null)}
        onClick={() => press(cell, first)}
        onContextMenu={(e) => {
          e.preventDefault();
          press(cell, second);
        }}
      >
        <Symbol mark={mark} />
      </button>
    );
  };

  return (
    <div className="cs">
      <div
        className="cs-grid"
        style={{ gridTemplateColumns: `auto repeat(${v.side}, minmax(0, 1fr))`, "--cs-side": v.side } as CSSProperties}
        role="group"
        aria-label="Grille de cloches et de sifflets"
        onPointerLeave={() => setFocus(null)}
      >
        <button
          type="button"
          className="cs-corner"
          disabled={!playing}
          aria-label={`Un clic pose d'abord : ${NAME[first]}. Échanger`}
          title="Échanger le symbole posé en premier"
          onClick={() => setFirst(second)}
        >
          <Symbol mark={first} />
        </button>
        {v.columns.map((line, i) => clue(line, i, false))}
        {v.rows.flatMap((line, row) => [
          clue(line, row, true),
          ...Array.from({ length: v.side }, (_, col) => square(row * v.side + col)),
        ])}
      </div>
      {status && (
        <p className="status" role="status">
          {status}
        </p>
      )}
      {playing && (
        <>
          <div className="row">
            {assist && (
              <button type="button" disabled={v.moves === 0} onClick={() => assist.takeBack()}>
                Annuler
              </button>
            )}
            <button type="button" disabled={!legal.includes("Hint")} onClick={() => submit("Hint")}>
              Indice
            </button>
            <button type="button" disabled={!legal.includes("Clear")} onClick={() => submit("Clear")}>
              Effacer
            </button>
            <button type="button" className="ghost" onClick={() => submit("GiveUp")}>
              Voir la réponse
            </button>
          </div>
          <p className="hint">
            Les lignes comptent les cloches, les colonnes comptent les sifflets. Clique une case : {NAME[first]}, puis{" "}
            {NAME[second]}, puis rien ; le coin échange les deux. Clique des nombres verts pour remplir le reste.
          </p>
        </>
      )}
    </div>
  );
}
