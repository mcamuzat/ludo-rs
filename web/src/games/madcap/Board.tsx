import { useState } from "react";
import type { BoardProps } from "../registry";
import type { MadcapAction, MadcapView } from "./types";
import "./madcap.css";

const COLOURS = ["rouge", "noir", "bleu"];
const LEVELS = [1, 2, 3, 4, 5, 6, 7];
const ROW = 46;
const WIDTH = 300;

function lastText(v: MadcapView, names: string[]): string | null {
  const l = v.last;
  if (!l) return null;
  const who = names[l.seat];
  if (l.to === null) return `${who} a défaussé un ${l.pips} ${COLOURS[l.colour]}.`;
  const boom = l.gold > 0 ? ` Explosion : ${l.gold} pépites !` : "";
  return `${who} a envoyé le baril ${COLOURS[l.colour]} au niveau ${l.to} (dé ${l.pips}).${boom}`;
}

function endText(v: MadcapView, names: string[]): string {
  if (v.winners.length === 2) return `Partie nulle : ${v.gold[0]} pépites chacun.`;
  const w = v.winners[0];
  return `${names[w]} gagne avec ${v.gold[w]} pépites contre ${v.gold[1 - w]}.`;
}

export function MadcapBoard({ view, legalActions, me, seatNames, submit }: BoardProps) {
  const v = view as MadcapView;
  const legal = legalActions as MadcapAction[];
  const [selected, setSelected] = useState<{ colour: number; pips: number } | null>(null);
  const discarding = legal.some((a) => "Discard" in a);
  const playable = (colour: number, pips: number) =>
    legal.some((a) =>
      "Play" in a
        ? a.Play.colour === colour && a.Play.pips === pips
        : a.Discard.colour === colour && a.Discard.pips === pips,
    );
  const targets = selected
    ? legal.flatMap((a) =>
        "Play" in a && a.Play.colour === selected.colour && a.Play.pips === selected.pips ? [a.Play.to] : [],
      )
    : [];
  const choose = (colour: number, pips: number) => {
    if (discarding) {
      submit({ Discard: { colour, pips } } satisfies MadcapAction);
      return;
    }
    const moves = legal.filter((a) => "Play" in a && a.Play.colour === colour && a.Play.pips === pips);
    if (moves.length === 1) {
      setSelected(null);
      submit(moves[0]);
    } else {
      setSelected(selected?.colour === colour && selected.pips === pips ? null : { colour, pips });
    }
  };
  const playTo = (to: number) => {
    if (!selected) return;
    setSelected(null);
    submit({ Play: { ...selected, to } } satisfies MadcapAction);
  };
  const yOf = (level: number) => (level - 1) * ROW;
  const last = lastText(v, seatNames);

  return (
    <div className="mc">
      <ul className="mc-players">
        {[0, 1].map((seat) => (
          <li key={seat} className={!v.over && v.turn === seat ? "active" : undefined}>
            {seatNames[seat]} : {v.gold[seat]} pépites
          </li>
        ))}
      </ul>
      <div className="mc-table">
        <div>
          <div className="mc-outside" aria-label="Barils hors de la mine">
            {v.barrels.map((b, c) =>
              b === null ? <span key={c} className={`mc-swatch mc-c${c}`} title={`Baril ${COLOURS[c]} hors de la mine`} /> : null,
            )}
          </div>
          <svg
            className="mc-mine felt"
            viewBox={`-6 -6 ${WIDTH + 12} ${7 * ROW + 12}`}
            role="img"
            aria-label="Mine de Madcap"
          >
            {LEVELS.map((level) => {
              const isTarget = targets.includes(level);
              const classes = ["mc-level", isTarget && "target", v.last?.to === level && "last"].filter(Boolean);
              const here = v.barrels.map((b, c) => (b === level ? c : -1)).filter((c) => c >= 0);
              return (
                <g
                  key={level}
                  data-level={level}
                  className={classes.join(" ")}
                  onClick={isTarget ? () => playTo(level) : undefined}
                >
                  <rect className="mc-floor" x={0} y={yOf(level)} width={WIDTH} height={ROW - 6} rx={6} />
                  <text x={12} y={yOf(level) + ROW / 2 + 2}>
                    {level}
                  </text>
                  {here.map((c, i) => (
                    <rect
                      key={c}
                      className={`mc-barrel mc-c${c}`}
                      data-barrel={c}
                      x={70 + i * 34}
                      y={yOf(level) + 5}
                      width={24}
                      height={ROW - 16}
                      rx={6}
                    />
                  ))}
                </g>
              );
            })}
          </svg>
        </div>
        <div className="mc-dice">
          {[0, 1, 2].map((c) => (
            <div key={c} className={`mc-row${v.forbidden === c ? " forbidden" : ""}`}>
              {v.dice.map((d, i) =>
                d.colour !== c ? null : (
                  <button
                    key={i}
                    className={[
                      "mc-die",
                      `mc-c${c}`,
                      d.used && "used",
                      selected?.colour === c && selected.pips === d.pips && !d.used && "selected",
                    ]
                      .filter(Boolean)
                      .join(" ")}
                    disabled={d.used || me !== v.turn || !playable(c, d.pips)}
                    aria-label={`Dé ${COLOURS[c]} ${d.pips}`}
                    onClick={() => choose(c, d.pips)}
                  >
                    {d.pips}
                  </button>
                ),
              )}
            </div>
          ))}
        </div>
      </div>
      {last && <p className="hint">{last}</p>}
      {v.over ? (
        <p className="hint">{endText(v, seatNames)}</p>
      ) : (
        <p className="hint">
          {me === v.turn
            ? discarding
              ? "Aucun dé ne peut bouger de baril : défausse un dé."
              : selected
                ? `Choisis le niveau du baril ${COLOURS[selected.colour]}.`
                : "Choisis un dé."
            : `${seatNames[v.turn]} choisit un dé.`}{" "}
          {v.forbidden !== null && `Le baril ${COLOURS[v.forbidden]} est interdit ce tour.`} Tours restants :{" "}
          {v.turnsLeft}.
        </p>
      )}
    </div>
  );
}
