import { useState } from "react";
import type { BoardProps } from "../../registry";
import { CardBack, Table } from "../../pairs/cards";
import "../cards.css";
import "./parade.css";
import type { PdAction, PdCard, PdView } from "./types";

export const COLOR_NAME = ["rouge", "bleu", "vert", "jaune", "violet", "gris"];

export function cardName(c: PdCard): string {
  return `${c.value} ${COLOR_NAME[c.color]}`;
}

function same(a: PdCard, b: PdCard): boolean {
  return a.color === b.color && a.value === b.value;
}

function PCard({ card, small, dimmed, out, onClick }: { card: PdCard; small?: boolean; dimmed?: boolean; out?: boolean; onClick?: () => void }) {
  const cls = `pd-card c${card.color}${small ? " small" : ""}${dimmed ? " dimmed" : ""}${out ? " out" : ""}`;
  const inner = (
    <>
      <b>{card.value}</b>
      <i>{COLOR_NAME[card.color]}</i>
    </>
  );
  if (!onClick)
    return (
      <span className={cls} title={cardName(card)}>
        {inner}
      </span>
    );
  return (
    <button type="button" className={`${cls} playable`} aria-label={cardName(card)} onClick={onClick}>
      {inner}
    </button>
  );
}

export function ParadeBoard({ view, legalActions, me, seatNames, submit }: BoardProps) {
  const v = view as PdView;
  const legal = legalActions as PdAction[];
  const myTurn = me !== null && legal.length > 0;
  // The card of my hand under the pointer: the parade shows what it would take.
  const [focus, setFocus] = useState<number | null>(null);
  const find = (kind: "Play" | "Discard", card: PdCard): PdAction | null =>
    legal.find((a) => kind in a && same((a as Record<string, { card: PdCard }>)[kind].card, card)) ?? null;
  const taking = !v.discardingPhase && myTurn && focus !== null ? (v.preview[focus] ?? []) : [];

  const seats = v.handCounts.map((count, i) => (
    <section key={i} className={`pairs-seat${v.turn === i || (v.discardingPhase && !v.done[i]) ? " active" : ""}`}>
      <h3>
        <span>{seatNames[i]}</span>
        <span>{`${v.scores[i]} pts`}</span>
      </h3>
      {v.discardingPhase && <p className="hint">{v.done[i] ? "a choisi" : "réfléchit…"}</p>}
      {!v.over && i !== me && <CardBack count={count} label="en main" />}
      <p className="hint">{`${v.colors[i]} couleur${v.colors[i] > 1 ? "s" : ""} sur 6`}</p>
      <div className="pd-won" aria-label="cartes prises">
        {COLOR_NAME.map((name, c) => {
          const cards = v.taken[i].filter((x) => x.color === c);
          return cards.length === 0 ? null : (
            <div key={c} className="pd-line">
              {cards.map((x, k) => (
                <PCard key={k} card={x} small />
              ))}
              <span className={`hint${v.leads[i][c] ? " lead" : ""}`} title={v.leads[i][c] ? `${name} : en tête (1 point la carte)` : name}>
                {v.leads[i][c] ? `${cards.length} ★` : cards.length}
              </span>
            </div>
          );
        })}
      </div>
      {v.over && v.discarded[i].length > 0 && (
        <div className="pd-line" aria-label="cartes défaussées">
          <span className="hint">défaussées :</span>
          {v.discarded[i].map((x, k) => (
            <PCard key={k} card={x} small dimmed />
          ))}
        </div>
      )}
    </section>
  ));

  let hint: string | null = null;
  if (v.discardingPhase) {
    hint =
      me !== null && !v.done[me]
        ? "Fin de partie : choisis 2 cartes à défausser ; les autres rejoignent tes cartes prises. Les choix sont révélés ensemble."
        : "Les autres choisissent les cartes qu'ils défaussent.";
  } else if (!v.over && v.turn === me && me !== null) {
    hint = "Pose une carte à la queue du cortège ; survole-la pour voir ce que tu prendrais.";
  }

  const center = (
    <>
      <p className="pairs-round">
        {v.over
          ? "Partie terminée"
          : v.discardingPhase
            ? "Défausse finale"
            : v.lastRound
              ? `Dernier tour · ${v.turnsLeft} tour${v.turnsLeft > 1 ? "s" : ""} à jouer`
              : `Pioche : ${v.drawCount}`}
      </p>
      <div className="pd-ends">
        <span>← tête</span>
        <span>queue →</span>
      </div>
      <div className="pd-parade" aria-label="cortège">
        {v.parade.map((c, k) => (
          <PCard key={k} card={c} out={taking.some((t) => same(t, c))} />
        ))}
      </div>
      {hint && <p className="hint">{hint}</p>}
      {v.discarding.length > 0 && (
        <div className="pd-line" aria-label="cartes à défausser">
          <span className="hint">à défausser :</span>
          {v.discarding.map((c, k) => (
            <PCard key={k} card={c} small />
          ))}
        </div>
      )}
      {me !== null && v.hand.length > 0 && (
        <div className="pd-hand">
          {v.hand.map((card, i) => {
            const action = myTurn ? find(v.discardingPhase ? "Discard" : "Play", card) : null;
            const takes = v.preview[i] ?? [];
            const pts = takes.reduce((sum, x) => sum + x.value, 0);
            return (
              <figure key={i} onMouseEnter={() => setFocus(i)} onMouseLeave={() => setFocus(null)} onFocus={() => setFocus(i)} onBlur={() => setFocus(null)}>
                <PCard card={card} dimmed={myTurn && !action} onClick={action ? () => submit(action) : undefined} />
                {!v.discardingPhase && myTurn && <figcaption>{takes.length === 0 ? "ne prend rien" : `prend ${takes.length} (${pts})`}</figcaption>}
              </figure>
            );
          })}
        </div>
      )}
    </>
  );

  return <Table seats={seats} first={me ?? 0} center={center} />;
}
