import { useState, type CSSProperties, type KeyboardEvent } from "react";
import type { BoardProps } from "../registry";
import type { TatamidokuAction, TatamidokuView } from "./types";
import "./tatamidoku.css";

/** The cell an arrow key leads to (it stops at the edge), or null for another key. */
export function arrowTo(key: string, cell: number, side: number): number | null {
  const col = cell % side;
  switch (key) {
    case "ArrowLeft":
      return col > 0 ? cell - 1 : cell;
    case "ArrowRight":
      return col < side - 1 ? cell + 1 : cell;
    case "ArrowUp":
      return cell >= side ? cell - side : cell;
    case "ArrowDown":
      return cell + side < side * side ? cell + side : cell;
    default:
      return null;
  }
}

/** The number a key writes (0 erases), or null. */
export function numberOf(key: string, matSize: number): number | null {
  if (key === "Backspace" || key === "Delete" || key === "0") return 0;
  const n = /^[1-9]$/.test(key) ? Number(key) : 0;
  return n >= 1 && n <= matSize ? n : null;
}

/** Straw tones, one per mat, with a dark trim where the mat ends. */
function matStyle(v: TatamidokuView, cell: number): CSSProperties {
  const mat = v.mats[cell];
  const row = Math.floor(cell / v.side);
  const col = cell % v.side;
  const trim = (inside: boolean, other: number) =>
    inside && v.mats[other] === mat ? "1px solid rgb(43 29 16 / 18%)" : "2px solid var(--td-trim)";
  return {
    backgroundColor: `hsl(${36 + ((mat * 47) % 44)} 42% ${62 + ((mat * 13) % 14)}%)`,
    // The weave runs across the mat.
    backgroundImage: `repeating-linear-gradient(${v.upright[mat] ? 0 : 90}deg, rgb(43 29 16 / 10%) 0 1px, transparent 1px 5px)`,
    borderTop: trim(row > 0, cell - v.side),
    borderBottom: trim(row < v.side - 1, cell + v.side),
    borderLeft: trim(col > 0, cell - 1),
    borderRight: trim(col < v.side - 1, cell + 1),
  };
}

function statusText(v: TatamidokuView): string | null {
  if (v.status === "Won") {
    const n = v.hinted.length;
    return `Grille résolue ${n === 0 ? "sans indice" : `avec ${n} indice${n > 1 ? "s" : ""}`}. Gagné\u00a0!`;
  }
  if (v.status === "GaveUp") {
    const wrong = v.values.some((n, cell) => n !== 0 && n !== v.solution?.[cell]);
    return `Voici la solution.${wrong ? " Les chiffres en rouge remplacent les tiens, qui étaient faux." : ""}`;
  }
  return null;
}

export function TatamidokuBoard({ view, legalActions, me, submit, assist }: BoardProps) {
  const v = view as TatamidokuView;
  const legal = legalActions as TatamidokuAction[];
  const playing = v.status === "Playing" && me !== null;
  const [selected, setSelected] = useState<number | null>(null);
  const status = statusText(v);
  const locked = (cell: number) => v.given.includes(cell) || v.hinted.includes(cell);
  const lastHint = v.hinted.at(-1);
  const editable = playing && selected !== null && !locked(selected);
  const chosen = selected === null ? 0 : v.values[selected];

  const write = (value: number) => {
    if (editable && v.values[selected] !== value) submit({ Write: { cell: selected, value } });
  };

  const onKeyDown = (e: KeyboardEvent<HTMLDivElement>) => {
    if (e.ctrlKey || e.metaKey || e.altKey) return;
    const to = arrowTo(e.key, selected ?? 0, v.side);
    if (to !== null) {
      e.preventDefault();
      setSelected(to);
      e.currentTarget.querySelectorAll<HTMLElement>(".td-cell")[to]?.focus();
      return;
    }
    const n = numberOf(e.key, v.matSize);
    if (n !== null) {
      e.preventDefault();
      write(n);
    }
  };

  return (
    <div className="td">
      <p className="td-goal">
        Chiffres de 1 à {v.matSize} : une fois par tatami, {v.repeats} fois par ligne et par colonne, jamais côte à côte.
      </p>
      <div
        className="td-grid"
        style={{ gridTemplateColumns: `repeat(${v.side}, minmax(0, 1fr))`, "--td-side": v.side } as CSSProperties}
        role="group"
        aria-label="Grille de tatamis"
        onKeyDown={onKeyDown}
      >
        {v.values.map((written, cell) => {
          const value = v.solution ? v.solution[cell] : written;
          const wrong = v.solution ? written !== 0 && written !== value : v.conflicts.includes(cell);
          const classes = [
            "td-cell",
            v.given.includes(cell) ? "td-given" : "",
            v.hinted.includes(cell) ? "td-hinted" : "",
            playing && cell === lastHint ? "td-last" : "",
            wrong ? "td-wrong" : "",
            playing && chosen !== 0 && value === chosen ? "td-same" : "",
            playing && cell === selected ? "td-selected" : "",
          ]
            .filter(Boolean)
            .join(" ");
          const place = `ligne ${Math.floor(cell / v.side) + 1}, colonne ${(cell % v.side) + 1}`;
          return (
            <button
              key={cell}
              type="button"
              className={classes}
              style={matStyle(v, cell)}
              tabIndex={cell === (selected ?? 0) ? 0 : -1}
              aria-label={`${place} : ${value || "vide"}${wrong ? ", erreur" : ""}`}
              onClick={() => setSelected(cell)}
              onFocus={() => setSelected(cell)}
            >
              {value || ""}
            </button>
          );
        })}
      </div>
      {status && (
        <p className="status" role="status">
          {status}
        </p>
      )}
      {playing && (
        <>
          <div className="td-palette" role="group" aria-label="Chiffres">
            {Array.from({ length: v.matSize }, (_, i) => (
              <button key={i} type="button" disabled={!editable} onClick={() => write(i + 1)}>
                {i + 1}
              </button>
            ))}
            <button type="button" disabled={!editable || chosen === 0} aria-label="Effacer la case" onClick={() => write(0)}>
              ⌫
            </button>
          </div>
          <div className="row">
            {v.level !== "Hard" && assist && (
              <button type="button" disabled={v.moves === 0} onClick={() => assist.takeBack()}>
                Annuler
              </button>
            )}
            {v.level !== "Hard" && (
              <button type="button" disabled={!legal.includes("Hint")} onClick={() => submit("Hint")}>
                Indice
              </button>
            )}
            <button type="button" disabled={!legal.includes("Clear")} onClick={() => submit("Clear")}>
              Tout effacer
            </button>
            <button type="button" className="ghost" onClick={() => submit("GiveUp")}>
              Voir la solution
            </button>
          </div>
        </>
      )}
    </div>
  );
}
