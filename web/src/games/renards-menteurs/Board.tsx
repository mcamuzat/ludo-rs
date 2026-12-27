import { useState } from "react";
import type { BoardProps } from "../registry";
import type { Mark, RenardsMenteursAction, RenardsMenteursView } from "./types";
import "./renards-menteurs.css";

const ANIMAL: Record<Mark, string> = { Blank: "sans marque", Owl: "hibou", Fox: "renard" };

/** What a click writes: owl (the more common animal), then fox, then nothing. A right click goes the other way. */
export function nextMark(mark: Mark, back = false): Mark {
  const cycle: Mark[] = ["Blank", "Owl", "Fox"];
  return cycle[(cycle.indexOf(mark) + (back ? 2 : 1)) % 3];
}

/** Up, down, left or right of each other. */
export function adjacent(side: number, a: number, b: number): boolean {
  const rows = Math.abs(Math.floor(a / side) - Math.floor(b / side));
  const cols = Math.abs((a % side) - (b % side));
  return rows + cols === 1;
}

function Fox() {
  return (
    <svg viewBox="0 0 40 24" aria-hidden="true">
      <path d="M8 24 Q20 6 32 24 Z" fill="#fff6e6" />
      <circle cx="11" cy="9" r="2.6" fill="#1d1511" />
      <circle cx="29" cy="9" r="2.6" fill="#1d1511" />
      <ellipse cx="20" cy="17" rx="3" ry="2.2" fill="#1d1511" />
    </svg>
  );
}

function Owl() {
  return (
    <svg viewBox="0 0 40 24" aria-hidden="true">
      {[11, 29].map((x) => (
        <g key={x}>
          <circle cx={x} cy="11" r="8" fill="#fff" stroke="#3b2c20" strokeWidth="1.6" />
          <circle cx={x} cy="11" r="3.6" fill="#1d1511" />
        </g>
      ))}
      <path d="M17 16 h6 l-3 6 Z" fill="#d99a2b" />
    </svg>
  );
}

function statusText(v: RenardsMenteursView): string | null {
  if (v.status === "Won") {
    const help = v.hints === 0 ? "sans indice" : `avec ${v.hints} indice${v.hints > 1 ? "s" : ""}`;
    return `Tous les renards sont démasqués, ${help} : gagné\u00a0!`;
  }
  if (v.status === "GaveUp") return "Voici la réponse. Les terriers bordés de rouge étaient mal marqués.";
  if (v.foxesMarked >= v.foxes) return "Le compte de renards y est, mais au moins une marque est fausse.";
  return null;
}

export function RenardsMenteursBoard({ view, legalActions, me, submit, assist }: BoardProps) {
  const v = view as RenardsMenteursView;
  const legal = legalActions as RenardsMenteursAction[];
  const playing = v.status === "Playing" && me !== null;
  const [focus, setFocus] = useState<number | null>(null);
  const status = statusText(v);

  const press = (cell: number, back: boolean) => {
    if (playing && !v.fixed.includes(cell)) submit({ Mark: { cell, mark: nextMark(v.marks[cell], back) } });
  };

  return (
    <div className="rm">
      <div className="rm-status">
        <strong>
          Renards marqués : {v.foxesMarked} sur {v.foxes}
        </strong>
        {v.hints > 0 && (
          <span>
            {v.hints} indice{v.hints > 1 ? "s" : ""}
          </span>
        )}
      </div>
      <div
        className="rm-grid"
        style={{ gridTemplateColumns: `repeat(${v.side}, minmax(0, 1fr))` }}
        role="group"
        aria-label="Terriers"
        onPointerLeave={() => setFocus(null)}
      >
        {v.clues.map((clue, cell) => {
          const mark: Mark = v.solution ? (v.solution.includes(cell) ? "Fox" : "Owl") : v.marks[cell];
          const wrong = v.solution
            ? v.marks[cell] !== "Blank" && v.marks[cell] !== mark
            : v.conflicts.includes(cell);
          const classes = [
            "rm-burrow",
            `rm-${mark.toLowerCase()}`,
            v.fixed.includes(cell) ? "rm-fixed" : "",
            wrong ? "rm-wrong" : "",
            playing && focus !== null && adjacent(v.side, focus, cell) ? "rm-near" : "",
          ]
            .filter(Boolean)
            .join(" ");
          const place = `ligne ${Math.floor(cell / v.side) + 1}, colonne ${(cell % v.side) + 1}`;
          return (
            <button
              key={cell}
              type="button"
              className={classes}
              aria-label={`${place} : dit ${clue}, ${ANIMAL[mark]}${wrong ? ", contradiction" : ""}`}
              aria-disabled={!playing || v.fixed.includes(cell)}
              onPointerEnter={() => setFocus(cell)}
              onFocus={() => setFocus(cell)}
              onBlur={() => setFocus(null)}
              onClick={() => press(cell, false)}
              onContextMenu={(e) => {
                e.preventDefault();
                press(cell, true);
              }}
            >
              <span className="rm-clue">{clue}</span>
              {mark === "Fox" && <Fox />}
              {mark === "Owl" && <Owl />}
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
            Les hiboux disent vrai, les renards mentent. Clique un terrier : hibou, puis renard, puis rien.
          </p>
        </>
      )}
    </div>
  );
}
