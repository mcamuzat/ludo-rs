import { useState } from "react";
import type { BoardProps } from "../../registry";
import { CardBack, Table } from "../../pairs/cards";
import "../cards.css";
import type { Combo, CrAction, CrCard, CrView } from "./types";

export function label(card: CrCard): string {
  return card === 10 ? "C" : String(card);
}

const COPIES = { Single: 1, Pair: 2, Straight: 1, Stair: 2, Triple: 3, Quad: 4 } as const;

export function comboCards(c: Combo): CrCard[] {
  const out: CrCard[] = [];
  for (let r = c.low; r < c.low + c.len; r++) for (let k = 0; k < COPIES[c.kind]; k++) out.push(r);
  return out;
}

/** "paire de 5", "suite 3 à 6", "brelan de C". */
export function comboName(c: Combo): string {
  const r = label(c.low);
  const top = label(c.low + c.len - 1);
  switch (c.kind) {
    case "Single":
      return r;
    case "Pair":
      return `paire de ${r}`;
    case "Straight":
      return `suite ${r} à ${top}`;
    case "Stair":
      return `escalier ${r} à ${top}`;
    case "Triple":
      return `brelan de ${r}`;
    case "Quad":
      return `carré de ${r}`;
  }
}

function CrispCard({
  card,
  small,
  selected,
  dimmed,
  onClick,
}: {
  card: CrCard;
  small?: boolean;
  selected?: boolean;
  dimmed?: boolean;
  onClick?: () => void;
}) {
  const cls = `crisps-card${card === 10 ? " top" : ""}${small ? " small" : ""}${selected ? " selected" : ""}${
    dimmed ? " dimmed" : ""
  }`;
  if (!onClick) return <span className={cls}>{label(card)}</span>;
  return (
    <button type="button" className={`${cls} playable`} aria-label={label(card)} aria-pressed={selected} onClick={onClick}>
      {label(card)}
    </button>
  );
}

function Plays({ plays, seatNames }: { plays: [number, Combo][]; seatNames: string[] }) {
  return (
    <div className="crisps-plays">
      {plays.map(([seat, combo], k) => (
        <figure key={k} className={k === plays.length - 1 ? "last" : undefined}>
          <span className="crisps-combo">
            {comboCards(combo).map((c, j) => (
              <CrispCard key={j} card={c} small />
            ))}
          </span>
          <figcaption className="hint">{seatNames[seat]}</figcaption>
        </figure>
      ))}
    </div>
  );
}

function sameCards(a: CrCard[], b: CrCard[]): boolean {
  return a.length === b.length && a.every((x, i) => x === b[i]);
}

export function CrispsBoard({ view, legalActions, me, seatNames, submit }: BoardProps) {
  const v = view as CrView;
  const legal = legalActions as CrAction[];
  const myTurn = me !== null && v.turn === me;
  // A selection is kept only for the decision it was made for.
  const key = JSON.stringify([v.hand, legal]);
  const [chosen, setChosen] = useState<{ key: string; picked: number[] }>({ key, picked: [] });
  const picked = chosen.key === key ? chosen.picked : [];
  const selection = picked.map((i) => v.hand[i]).sort((a, b) => a - b);
  const plays = legal.flatMap((a) => (typeof a === "object" && "Play" in a ? [a.Play.combo] : []));
  const match = plays.find((c) => sameCards(comboCards(c), selection)) ?? null;
  const canPass = legal.includes("Pass");
  const playable = new Set(plays.flatMap(comboCards));
  const toggle = (i: number) =>
    setChosen({ key, picked: picked.includes(i) ? picked.filter((x) => x !== i) : [...picked, i] });
  const send = (a: CrAction) => {
    setChosen({ key, picked: [] });
    submit(a);
  };

  const seats = v.handCounts.map((count, i) => (
    <section key={i} className={`pairs-seat${v.turn === i ? " active" : ""}`}>
      <h3>
        <span>{seatNames[i]}</span>
        <span>{`${v.scores[i]} / ${v.target}`}</span>
      </h3>
      {i !== me && <CardBack count={count} label="en main" />}
      {v.known[i].length > 0 && (
        <div className="crisps-known" aria-label="cartes connues">
          <span className="hint">{i === me ? "connues de l'autre :" : "connues :"}</span>
          {v.known[i].map((c, k) => (
            <CrispCard key={k} card={c} small />
          ))}
        </div>
      )}
    </section>
  ));

  let hint: string | null = null;
  const toBeat = v.table.length > 0 ? v.table[v.table.length - 1][1] : null;
  if (v.turn === null) {
    hint = null;
  } else if (v.drawing) {
    hint = myTurn
      ? "Ton adversaire a passé : prends la carte visible ou celle de la pioche ; il aura l'autre."
      : `${seatNames[v.turn]} choisit sa carte.`;
  } else if (myTurn) {
    hint = toBeat
      ? `Bats ${comboName(toBeat)}, ou passe.`
      : "À toi d'ouvrir la manche : choisis une combinaison.";
  }

  let news: string | null = null;
  if (v.table.length === 0 && !v.drawing) {
    if (v.lastDraw) {
      const d = v.lastDraw;
      const other = seatNames[1 - d.chooser];
      news = d.tookFaceUp
        ? `${seatNames[d.chooser]} a pris le ${label(d.faceUp)} visible, ${other} la carte de la pioche.`
        : `${seatNames[d.chooser]} a pris la carte de la pioche, ${other} le ${label(d.faceUp)}.`;
    } else if (v.lastRound) {
      news = `${seatNames[v.lastRound.passer]} a passé.`;
    } else if (v.lastDeal) {
      news = `${seatNames[v.lastDeal.winner]} a vidé sa main et marque un point.`;
    }
  }

  const center = (
    <>
      <p className="pairs-round">
        {v.turn === null ? "Partie terminée" : `Donne ${v.deal}`}
      </p>
      <div className="crisps-pile">
        <CardBack count={v.pile} label="pioche" />
        {v.faceUp !== null ? <CrispCard card={v.faceUp} /> : <span className="hint">plus de carte visible</span>}
      </div>
      {v.table.length > 0 ? (
        <Plays plays={v.table} seatNames={seatNames} />
      ) : v.lastDeal && v.turn === null ? (
        <Plays plays={v.lastDeal.plays} seatNames={seatNames} />
      ) : v.lastRound ? (
        <Plays plays={v.lastRound.plays} seatNames={seatNames} />
      ) : null}
      {news && <p className="hint">{news}</p>}
      {v.turn === null && v.lastDeal && <p className="hint">{`${seatNames[v.lastDeal.winner]} gagne la partie.`}</p>}
      {hint && <p className="hint">{hint}</p>}
      {myTurn && v.drawing && v.faceUp !== null && (
        <div className="crisps-actions">
          <button type="button" onClick={() => send("TakeFaceUp")}>{`Prendre le ${label(v.faceUp)}`}</button>
          <button type="button" onClick={() => send("TakeTop")}>
            Prendre la pioche
          </button>
        </div>
      )}
      {me !== null && v.hand.length > 0 && (
        <div className="president-hand">
          {v.hand.map((card, i) => {
            const usable = myTurn && !v.drawing && playable.has(card);
            return (
              <CrispCard
                key={i}
                card={card}
                selected={picked.includes(i)}
                dimmed={myTurn && !v.drawing && !usable}
                onClick={usable ? () => toggle(i) : undefined}
              />
            );
          })}
        </div>
      )}
      {myTurn && !v.drawing && (
        <div className="crisps-actions">
          <button type="button" disabled={!match} onClick={() => match && send({ Play: { combo: match } })}>
            {match ? `Jouer ${comboName(match)}` : "Jouer"}
          </button>
          {canPass && (
            <button type="button" onClick={() => send("Pass")}>
              Passer
            </button>
          )}
        </div>
      )}
    </>
  );

  return <Table seats={seats} first={me ?? 0} center={center} />;
}
