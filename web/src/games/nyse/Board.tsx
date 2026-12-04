import { useState } from "react";
import type { BoardProps } from "../registry";
import type { ChipView, Color, Kind, NyseAction, NyseEvent, NyseView } from "./types";
import "./nyse.css";

export const COLORS: Color[] = ["Blue", "Black", "Red", "Green"];
const INDUSTRY: Record<Color, string> = {
  Blue: "chimie",
  Black: "technologie",
  Red: "énergie fossile",
  Green: "alimentation",
};
const COLOR_NAME: Record<Color, string> = { Blue: "bleu", Black: "noir", Red: "rouge", Green: "vert" };
const SYMBOL: Record<Kind, string> = { Plain: "", Speculation: "▸▸", Aggressive: "●●", Swap: "⇄" };
const KIND_NAME: Record<Kind, string> = {
  Plain: "ordinaire",
  Speculation: "marché spéculatif",
  Aggressive: "investissement agressif",
  Swap: "échange d'actions",
};
const SPOT_LETTERS = "ABCDEFGHIJKL";
const GONE = 12;

/** A key-order-free spelling: actions from the engine may list their fields in another order. */
function canon(x: unknown): string {
  if (typeof x !== "object" || x === null) return JSON.stringify(x);
  const o = x as Record<string, unknown>;
  return `{${Object.keys(o)
    .sort()
    .map((k) => `${k}:${canon(o[k])}`)
    .join(",")}}`;
}

export const same = (a: NyseAction, b: NyseAction) => canon(a) === canon(b);

function chipTitle(c: ChipView): string {
  const marking = c.kind === null ? "marque inconnue" : KIND_NAME[c.kind];
  return `${COLOR_NAME[c.color]} (${INDUSTRY[c.color]}), ${marking}`;
}

export function Chip({
  chip,
  selected,
  onClick,
}: {
  chip: ChipView;
  selected?: boolean;
  onClick?: () => void;
}) {
  const cls = `nyse-chip nyse-${chip.color}${selected ? " selected" : ""}${chip.kind === null ? " hidden" : ""}`;
  const face = chip.kind ? SYMBOL[chip.kind] : "";
  if (!onClick)
    return (
      <span className={cls} title={chipTitle(chip)}>
        {face}
      </span>
    );
  return (
    <button type="button" className={`${cls} playable`} title={chipTitle(chip)} aria-label={chipTitle(chip)} aria-pressed={selected ?? false} onClick={onClick}>
      {face}
    </button>
  );
}

/** One line of the table's log. */
export function eventText(e: NyseEvent, names: string[]): string {
  if ("Draw" in e) return `${names[e.Draw.seat]} prend un jeton ${COLOR_NAME[e.Draw.color]}.`;
  if ("Discard" in e) return `${names[e.Discard.seat]} écarte un jeton ${COLOR_NAME[e.Discard.color]} de la réserve.`;
  if ("Speculate" in e)
    return `${names[e.Speculate.seat]} joue un marché spéculatif (jeton ${COLOR_NAME[e.Speculate.chip]}) : le ${COLOR_NAME[e.Speculate.color]} avance de deux cases.`;
  if ("Aggressive" in e)
    return `${names[e.Aggressive.seat]} joue un investissement agressif (jeton ${COLOR_NAME[e.Aggressive.chip]}) et prend deux jetons.`;
  if ("Swap" in e) {
    const s = e.Swap;
    return `${names[s.seat]} joue un échange (jeton ${COLOR_NAME[s.chip]}) : donne un ${COLOR_NAME[s.gave]} à ${names[s.target]} contre un ${COLOR_NAME[s.took]}.`;
  }
  return `Krach : le ${COLOR_NAME[e.Crash.color]} (${INDUSTRY[e.Crash.color]}) ne vaut plus rien !`;
}

const STEP = 76;
const RISE = 26;

/** Centre of a spot: left (even) or right (odd) of its gray chip, as high as the chip's value. */
function spotXY(board: number[], spot: number) {
  const k = Math.floor(spot / 2);
  const x = 40 + k * STEP + (spot % 2 === 0 ? -22 : 22);
  const y = 26 + (5 - board[k]) * RISE;
  return { x, y };
}

export function Track({ v }: { v: NyseView }) {
  const width = 40 + 5 * STEP + 40 + 70;
  const height = 26 + 4 * RISE + 40;
  const gone = COLORS.filter((_, i) => v.markers[i] >= GONE);
  return (
    <svg className="nyse-track" viewBox={`0 0 ${width} ${height}`} role="img" aria-label="Cotation des actions">
      {v.board.map((value, k) => {
        const { y } = spotXY(v.board, 2 * k);
        const x = 40 + k * STEP;
        return (
          <g key={k}>
            <circle cx={x} cy={y} r={13} className="nyse-gray" />
            <text x={x} y={y + 1} className="nyse-gray-value">
              {value}
            </text>
            {[0, 1].map((side) => {
              const spot = 2 * k + side;
              const p = spotXY(v.board, spot);
              return (
                <text key={side} x={p.x} y={p.y + 22} className="nyse-spot">
                  {SPOT_LETTERS[spot]}
                </text>
              );
            })}
          </g>
        );
      })}
      {COLORS.map((color, i) => {
        const spot = v.markers[i];
        if (spot >= GONE) return null;
        const { x, y } = spotXY(v.board, spot);
        const below = COLORS.slice(0, i).filter((_, j) => v.markers[j] === spot).length;
        return (
          <circle key={color} cx={x} cy={y - below * 13} r={9} className={`nyse-marker nyse-${color}`}>
            <title>{`${COLOR_NAME[color]} : case ${SPOT_LETTERS[spot]}, ${v.values[i]} M$ le jeton`}</title>
          </circle>
        );
      })}
      <g>
        <text x={width - 40} y={height - 30} className="nyse-spot">
          Krach
        </text>
        {gone.map((color, k) => (
          <circle key={color} cx={width - 52 + (k % 2) * 24} cy={height - 70 + Math.floor(k / 2) * 24} r={9} className={`nyse-marker nyse-${color}`}>
            <title>{`${COLOR_NAME[color]} : effondré`}</title>
          </circle>
        ))}
      </g>
    </svg>
  );
}

type Pick = { chip: number; give: number | null } | null;

export function NyseBoard({ view, legalActions, me, seatNames, submit }: BoardProps) {
  const v = view as NyseView;
  const legal = legalActions as NyseAction[];
  const [pick, setPick] = useState<Pick>(null);
  const mine = me !== null && v.pending.includes(me) && legal.length > 0;
  const has = (a: NyseAction) => legal.some((x) => same(x, a));
  const send = (a: NyseAction) => {
    setPick(null);
    submit(a);
  };
  const hand = me !== null ? v.hands[me] : [];
  const phase = v.phase;
  const surrender = typeof phase === "object" && "Surrender" in phase ? phase.Surrender : null;
  const draws = typeof phase === "object" && "Draws" in phase ? phase.Draws.left : 0;
  const picked = pick !== null && mine && phase === "Turn" ? { ...pick, kind: hand[pick.chip]?.kind ?? null } : null;

  const usable = (i: number) =>
    legal.some(
      (a) =>
        ("Speculate" in a && a.Speculate.chip === i) ||
        ("Aggressive" in a && a.Aggressive.chip === i) ||
        ("Swap" in a && a.Swap.chip === i),
    );

  /** What a click on one of my chips does now. */
  const onMine = (i: number): (() => void) | undefined => {
    if (!mine) return undefined;
    if (surrender) return hand[i].color === surrender.color ? () => send({ Surrender: { chip: i } }) : undefined;
    if (phase !== "Turn") return undefined;
    if (picked?.kind === "Swap" && picked.give === null && i !== picked.chip) return () => setPick({ chip: picked.chip, give: i });
    if (usable(i)) return () => setPick(pick?.chip === i ? null : { chip: i, give: null });
    return undefined;
  };

  /** A click on another seat's chip takes it in the chosen swap. */
  const onTheirs = (seat: number, c: ChipView): (() => void) | undefined => {
    if (picked?.kind !== "Swap" || picked.give === null) return undefined;
    const a: NyseAction = { Swap: { chip: picked.chip, give: picked.give, target: seat, color: c.color } };
    return has(a) ? () => send(a) : undefined;
  };

  let hint: string | null = null;
  let controls = null;
  if (v.ranks) {
    hint = null;
  } else if (mine && surrender) {
    hint = `${seatNames[v.turn]} t'échange un jeton ${v.offered ? COLOR_NAME[v.offered.color] : ""} : choisis lequel de tes jetons ${COLOR_NAME[surrender.color]} lui donner.`;
  } else if (surrender) {
    hint = `${seatNames[surrender.victim]} choisit quel jeton ${COLOR_NAME[surrender.color]} donner à ${seatNames[v.turn]}.`;
  } else if (mine && draws > 0) {
    hint = `Investissement agressif : prends encore ${draws === 2 ? "deux jetons" : "un jeton"}.`;
  } else if (mine && picked?.kind === "Speculation") {
    hint = "Marché spéculatif : quel marqueur avance de deux cases ?";
    controls = (
      <div className="nyse-row">
        {COLORS.map((color) => {
          const a: NyseAction = { Speculate: { chip: picked.chip, color } };
          return has(a) ? (
            <button key={color} type="button" onClick={() => send(a)}>
              <span className={`nyse-dot nyse-${color}`} /> {COLOR_NAME[color]}
            </button>
          ) : null;
        })}
        <button type="button" onClick={() => setPick(null)}>
          Annuler
        </button>
      </div>
    );
  } else if (mine && picked?.kind === "Aggressive") {
    hint = "Investissement agressif : tu prendras deux jetons ce tour.";
    controls = (
      <div className="nyse-row">
        <button type="button" onClick={() => send({ Aggressive: { chip: picked.chip } })}>
          Investir
        </button>
        <button type="button" onClick={() => setPick(null)}>
          Annuler
        </button>
      </div>
    );
  } else if (mine && picked?.kind === "Swap") {
    hint =
      picked.give === null
        ? "Échange : choisis dans ta main le jeton que tu donnes."
        : "Échange : clique un jeton d'un autre joueur pour en demander la couleur.";
    controls = (
      <div className="nyse-row">
        <button type="button" onClick={() => setPick(null)}>
          Annuler
        </button>
      </div>
    );
  } else if (mine) {
    hint = "À toi : prends ou écarte un jeton d'une pile, ou clique un de tes jetons spéciaux pour le jouer.";
  } else {
    hint = `${seatNames[v.turn]} joue.`;
  }

  const order = [...v.hands.keys()];
  const ranked = v.ranks ? [...order].sort((a, b) => v.ranks![a] - v.ranks![b]) : null;

  return (
    <div className="nyse">
      <div className="nyse-market felt">
        <Track v={v} />
        <div className="nyse-piles">
          {COLORS.map((color, i) => {
            const draw: NyseAction = { Draw: { color } };
            const discard: NyseAction = { Discard: { color } };
            return (
              <div key={color} className="nyse-pile">
                <span className={`nyse-chip nyse-${color} big`} title={`Pile ${COLOR_NAME[color]} (${INDUSTRY[color]})`}>
                  {v.piles[i]}
                </span>
                <span className="hint">{`${v.values[i]} M$`}</span>
                {mine && !picked && has(draw) && (
                  <button type="button" onClick={() => send(draw)}>
                    Prendre
                  </button>
                )}
                {mine && !picked && has(discard) && (
                  <button type="button" className="secondary" onClick={() => send(discard)}>
                    Écarter
                  </button>
                )}
              </div>
            );
          })}
        </div>
        {hint && <p className="hint">{hint}</p>}
        {controls}
      </div>
      {ranked && (
        <ol className="nyse-ranks">
          {ranked.map((seat) => (
            <li key={seat}>{`${seatNames[seat]} : ${v.worth[seat]} M$ (${v.hands[seat].length} jeton${v.hands[seat].length > 1 ? "s" : ""})`}</li>
          ))}
        </ol>
      )}
      <div className="nyse-seats">
        {order.map((seat) => (
          <section key={seat} className={`nyse-seat${v.pending.includes(seat) ? " active" : ""}${seat === me ? " me" : ""}`}>
            <h3>
              <span>{seatNames[seat]}</span>
              <span>{`${v.worth[seat]} M$`}</span>
            </h3>
            <div className="nyse-hand">
              {v.hands[seat].length === 0 && <span className="hint">aucun jeton</span>}
              {v.hands[seat].map((c, i) => (
                <Chip
                  key={i}
                  chip={c}
                  selected={seat === me && (pick?.chip === i || pick?.give === i)}
                  onClick={seat === me ? onMine(i) : onTheirs(seat, c)}
                />
              ))}
            </div>
          </section>
        ))}
      </div>
      {v.log.length > 0 && (
        <ul className="nyse-log">
          {v.log
            .slice(-Math.max(4, v.players + 2))
            .reverse()
            .map((e, k) => (
              <li key={k} className="hint">
                {eventText(e, seatNames)}
              </li>
            ))}
        </ul>
      )}
    </div>
  );
}
