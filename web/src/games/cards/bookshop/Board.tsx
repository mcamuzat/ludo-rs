import type { BoardProps } from "../../registry";
import { CardBack, Table } from "../../pairs/cards";
import "../cards.css";
import type { BkAction, BkCard, BkView } from "./types";

export const SUIT_NAME = ["beige", "vert", "bleu", "rouge"];

export function cardName(c: BkCard): string {
  return `${c.value} ${SUIT_NAME[c.suit]}`;
}

function same(a: BkCard, b: BkCard): boolean {
  return a.suit === b.suit && a.value === b.value;
}

function BCard({ card, small, dimmed, onClick }: { card: BkCard; small?: boolean; dimmed?: boolean; onClick?: () => void }) {
  const cls = `bk-card s${card.suit}${small ? " small" : ""}${dimmed ? " dimmed" : ""}`;
  if (!onClick)
    return (
      <span className={cls} title={cardName(card)}>
        {card.value}
      </span>
    );
  return (
    <button type="button" className={`${cls} playable`} aria-label={cardName(card)} onClick={onClick}>
      {card.value}
    </button>
  );
}

export function BookshopBoard({ view, legalActions, me, seatNames, submit }: BoardProps) {
  const v = view as BkView;
  const legal = legalActions as BkAction[];
  const myTurn = me !== null && legal.length > 0;
  const find = (kind: "Play" | "Add", card: BkCard): BkAction | null =>
    legal.find((a) => typeof a === "object" && kind in a && same((a as Record<string, { card: BkCard }>)[kind].card, card)) ?? null;

  const seats = v.handCounts.map((count, i) => (
    <section key={i} className={`pairs-seat${v.turn === i || (v.dumping && !v.done[i]) ? " active" : ""}`}>
      <h3>
        <span>{seatNames[i]}</span>
        <span>{`${v.totals[i]} pts`}</span>
      </h3>
      {v.dumping && <p className="hint">{v.done[i] ? "a décidé" : "réfléchit…"}</p>}
      {i !== me && <CardBack count={count} label="en main" />}
      <div className="bk-won" aria-label="cartes gagnées">
        {Array.from({ length: v.suits }, (_, s) => {
          const cards = v.won[i].filter((c) => c.suit === s);
          return cards.length === 0 ? null : (
            <div key={s} className="bk-line">
              {cards.map((c, k) => (
                <BCard key={k} card={c} small />
              ))}
              <span className="hint">{cards.length}</span>
            </div>
          );
        })}
      </div>
    </section>
  ));

  let hint: string | null = null;
  if (v.choosing && v.turn !== null) {
    hint = v.turn === me ? "Meilleur score de la manche : choisis le prochain donneur." : `${seatNames[v.turn]} choisit le prochain donneur.`;
  } else if (v.dumping) {
    hint =
      me !== null && !v.done[me]
        ? "Fin de manche : ajoute face cachée des cartes de ta main à tes gains si tu veux, puis termine."
        : "Les autres décident des cartes qu'ils ajoutent.";
  } else if (v.turn === me && me !== null) {
    const lead = v.trick[0]?.[1];
    hint =
      lead === undefined
        ? "À toi d'ouvrir le pli."
        : legal.every((a) => typeof a === "object" && "Play" in a && a.Play.card.suit === lead.suit)
          ? `Fournis le ${SUIT_NAME[lead.suit]}.`
          : `Pas de ${SUIT_NAME[lead.suit]} : joue ce que tu veux.`;
  }

  const lt = v.lastTrick;
  const center = (
    <>
      <p className="pairs-round">
        {v.turn === null && !v.dumping ? "Partie terminée" : `Manche ${v.round} sur ${v.rounds}${v.finalTrick && !v.dumping ? " · dernier pli" : ""}`}
      </p>
      {v.trick.length > 0 ? (
        <>
          <div className="collusion-trick">
            {v.trick.map(([seat, card], k) => (
              <figure key={k}>
                <BCard card={card} />
                <figcaption className="hint">{seatNames[seat]}</figcaption>
              </figure>
            ))}
          </div>
          <p className="bk-sum">{`Somme : ${v.sum} / ${v.limit}`}</p>
        </>
      ) : lt ? (
        <>
          <div className="collusion-trick">
            {lt.cards.map(([seat, card], k) => (
              <figure key={k}>
                <BCard card={card} small />
                <figcaption className="hint">{seatNames[seat]}</figcaption>
              </figure>
            ))}
          </div>
          <p className="hint">
            {lt.byLimit ? `${seatNames[lt.winner]} atteint la limite et prend le pli.` : `${seatNames[lt.winner]} prend le pli avec la plus haute carte.`}
          </p>
        </>
      ) : (
        <p className="bk-sum">{`Limite : ${v.limit}`}</p>
      )}
      {hint && <p className="hint">{hint}</p>}
      {v.choosing && v.turn === me && (
        <div className="crisps-actions">
          {seatNames.map((n, i) => (
            <button key={i} type="button" onClick={() => submit({ ChooseDealer: { seat: i } })}>
              {n}
            </button>
          ))}
        </div>
      )}
      {v.adding.length > 0 && (
        <div className="bk-line" aria-label="cartes ajoutées">
          <span className="hint">ajoutées :</span>
          {v.adding.map((c, k) => (
            <BCard key={k} card={c} small />
          ))}
        </div>
      )}
      {v.dumping && legal.includes("Done") && (
        <div className="crisps-actions">
          <button type="button" onClick={() => submit("Done")}>
            Terminer
          </button>
        </div>
      )}
      {me !== null && v.hand.length > 0 && (
        <div className="president-hand">
          {v.hand.map((card, i) => {
            const action = myTurn ? (v.dumping ? find("Add", card) : find("Play", card)) : null;
            return (
              <BCard
                key={i}
                card={card}
                dimmed={myTurn && !v.choosing && !action}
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
                  <td key={i}>{s.points}</td>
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
