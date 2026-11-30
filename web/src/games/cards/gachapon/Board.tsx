import type { BoardProps } from "../../registry";
import { CardBack, Table } from "../../pairs/cards";
import "../cards.css";
import type { GcAction, GcCard, GcView, LastTrick } from "./types";

/** In the order of the rulebook's chart, from its first row at ¥800. */
const TOY_ICON = ["🐗", "🐸", "🗿", "🐱", "🏍️", "👻", "🤖"];
const TOY_NAME = ["sanglier", "grenouille", "moaï", "chat", "moto", "fantôme", "robot"];
const SUIT_NAME = ["rouge", "vert", "bleu", "jaune", "cyan", "magenta", "gris"];

export function yen(hundreds: number): string {
  return `¥${hundreds * 100}`;
}

function price(card: GcCard): number {
  return card.kind === "Toy" ? card.rank + 2 : 0;
}

export function cardName(card: GcCard, toys: number[][]): string {
  if (card.kind === "Refund") return "Remboursement";
  return `${TOY_NAME[toys[card.suit][card.rank]]} ${SUIT_NAME[card.suit]} ${yen(price(card))}`;
}

function same(a: GcCard, b: GcCard): boolean {
  if (a.kind === "Refund" || b.kind === "Refund") return a.kind === b.kind;
  return a.suit === b.suit && a.rank === b.rank;
}

function find(legal: GcAction[], kind: "Play" | "Buy" | "Refund", card: GcCard): GcAction | null {
  return (
    legal.find((a) => {
      if (typeof a !== "object") return false;
      if (kind === "Play") return "Play" in a && same(a.Play.card, card);
      if (kind === "Buy") return "Buy" in a && same(a.Buy.card, card);
      return "Refund" in a && same(a.Refund.card, card);
    }) ?? null
  );
}

function GCard({
  card,
  toys,
  small,
  dimmed,
  onClick,
}: {
  card: GcCard;
  toys: number[][];
  small?: boolean;
  dimmed?: boolean;
  onClick?: () => void;
}) {
  const name = cardName(card, toys);
  const cls = `gc-card${card.kind === "Toy" ? ` s${card.suit}` : " refund"}${small ? " small" : ""}${
    dimmed ? " dimmed" : ""
  }`;
  const face =
    card.kind === "Refund" ? (
      <span className="gc-toy">↩︎</span>
    ) : (
      <>
        <span className="gc-toy">{TOY_ICON[toys[card.suit][card.rank]]}</span>
        <span className="gc-price">{price(card) * 100}</span>
      </>
    );
  if (!onClick)
    return (
      <span className={cls} title={name}>
        {face}
      </span>
    );
  return (
    <button type="button" className={`${cls} playable`} aria-label={name} title={name} onClick={onClick}>
      {face}
    </button>
  );
}

function TrickRow({ cards, toys, seatNames }: { cards: [number, GcCard][]; toys: number[][]; seatNames: string[] }) {
  return (
    <div className="collusion-trick">
      {cards.map(([seat, card], k) => (
        <figure key={k}>
          <GCard card={card} toys={toys} />
          <figcaption className="hint">{seatNames[seat]}</figcaption>
        </figure>
      ))}
    </div>
  );
}

function lastTrickNews(t: LastTrick, toys: number[][], seatNames: string[]): string {
  if (t.buyer === null) return "Personne ne pouvait payer : le pli est défaussé.";
  const who = seatNames[t.buyer];
  const parts = t.bought.map((c) => cardName(c, toys));
  if (t.top) parts.push(`${cardName(t.top, toys)} (pioche)`);
  return parts.length > 0 ? `${who} achète : ${parts.join(", ")}.` : `${who} remporte le pli.`;
}

export function GachaponBoard({ view, legalActions, me, seatNames, submit }: BoardProps) {
  const v = view as GcView;
  const legal = legalActions as GcAction[];
  const toys = v.toys;
  const myTurn = me !== null && v.turn === me;
  const buying = v.buying;
  const myBuy = myTurn && buying !== null;
  const playing = myTurn && !buying && !v.refunds;

  const seats = v.handCounts.map((count, i) => (
    <section key={i} className={`pairs-seat${v.turn === i ? " active" : ""}`}>
      <h3>
        <span>{seatNames[i]}</span>
        <span>{`${v.totals[i]} pts`}</span>
      </h3>
      <p className="gc-status">
        <span>{yen(v.money[i])}</span>
        {!v.active[i] && <span className="gc-out">hors manche</span>}
        {v.refund[i] && <span className="gc-badge">Remboursement</span>}
      </p>
      {i !== me && v.active[i] && <CardBack count={count} label="en main" />}
      {v.pileCounts.length > 0 && v.pileCounts[i] > 0 && <p className="hint">{`pioche : ${v.pileCounts[i]}`}</p>}
      {v.collections[i].length > 0 && (
        <div className="gc-collection" aria-label="collection">
          {v.collections[i].map((card, k) => {
            const refund = i === me && myTurn ? find(legal, "Refund", card) : null;
            return (
              <GCard key={k} card={card} toys={toys} small onClick={refund ? () => submit(refund) : undefined} />
            );
          })}
          <span className="hint">{`${v.setPoints[i]} pts`}</span>
        </div>
      )}
    </section>
  ));

  let hint: string | null = null;
  if (v.turn !== null) {
    if (v.refunds) {
      hint = myTurn
        ? "Fin de manche : clique un jouet de ta collection pour te le faire rembourser, ou garde la carte."
        : `${seatNames[v.turn]} décide de son remboursement.`;
    } else if (buying) {
      if (myBuy) {
        hint = buying.last
          ? "Tu es seul en jeu : achète des cartes de ta main si tu veux, puis termine."
          : buying.bought === 0
            ? "Tu remportes le pli : achète au moins une carte."
            : "Achète d'autres cartes ou termine.";
      } else hint = `${seatNames[buying.seat]} fait ses achats.`;
    } else if (playing) {
      const free = legal.filter((a) => typeof a === "object" && "Play" in a).length === v.hand.length;
      hint = v.trick.length === 0 ? "À toi d'entamer." : free ? "Aucune couleur du pli : joue ce que tu veux." : "Joue une couleur déjà posée.";
    }
  }
  const canRefund = myTurn && legal.some((a) => typeof a === "object" && "Refund" in a);

  const center = (
    <>
      <p className="pairs-round">
        {v.turn === null ? "Partie terminée" : `Manche ${v.round} sur ${v.rounds} · pli ${v.tricksPlayed + 1}`}
      </p>
      <p className="hint">{`Pioche : ${v.deck} carte${v.deck > 1 ? "s" : ""}`}</p>
      {v.trick.length > 0 ? (
        <TrickRow cards={v.trick} toys={toys} seatNames={seatNames} />
      ) : buying && !buying.last ? null : v.lastTrick ? (
        <>
          <TrickRow cards={v.lastTrick.cards} toys={toys} seatNames={seatNames} />
          <p className="hint">{lastTrickNews(v.lastTrick, toys, seatNames)}</p>
        </>
      ) : null}
      {buying && (
        <div className="gc-offer" aria-label="à vendre">
          {buying.offer.map((card, k) => {
            const action = myBuy ? find(legal, "Buy", card) : null;
            return (
              <GCard
                key={k}
                card={card}
                toys={toys}
                dimmed={myBuy && !action}
                onClick={action ? () => submit(action) : undefined}
              />
            );
          })}
        </div>
      )}
      {hint && <p className="hint">{hint}</p>}
      {canRefund && !v.refunds && <p className="hint">Tu peux cliquer un jouet de ta collection pour te le faire rembourser.</p>}
      {myTurn && (myBuy || v.refunds) && (
        <div className="crisps-actions">
          {legal.includes("BuyTop") && (
            <button type="button" onClick={() => submit("BuyTop")}>{`Carte du dessus (${yen(v.topPrice)})`}</button>
          )}
          {legal.includes("Done") && (
            <button type="button" onClick={() => submit("Done")}>
              Terminer
            </button>
          )}
          {legal.includes("Keep") && (
            <button type="button" onClick={() => submit("Keep")}>
              Garder la carte
            </button>
          )}
        </div>
      )}
      {me !== null && v.hand.length > 0 && (
        <div className="president-hand">
          {v.hand.map((card, i) => {
            const action = playing ? find(legal, "Play", card) : null;
            return (
              <GCard
                key={i}
                card={card}
                toys={toys}
                dimmed={playing && !action}
                onClick={action ? () => submit(action) : undefined}
              />
            );
          })}
        </div>
      )}
      {v.history.length > 0 && (
        <table className="gc-history">
          <thead>
            <tr>
              <th>Manche</th>
              {seatNames.map((n, i) => (
                <th key={i}>{n}</th>
              ))}
            </tr>
          </thead>
          <tbody>
            {v.history.map((round, r) => (
              <tr key={r}>
                <td>{r + 1}</td>
                {round.map((s, i) => (
                  <td key={i} title={`collection ${s.sets}, argent ${s.money}, bonus ${s.bonus}`}>
                    {s.total}
                  </td>
                ))}
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </>
  );

  return <Table seats={seats} first={me ?? 0} center={center} />;
}
