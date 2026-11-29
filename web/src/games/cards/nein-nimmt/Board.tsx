import type { BoardProps } from "../../registry";
import { CardBack, Table } from "../../pairs/cards";
import { PlayingCard, cardName } from "../PlayingCard";
import "../cards.css";
import type { Card } from "../types";
import type { NnAction, NnView } from "./types";

const SUIT_NAME = { Spades: "pique", Hearts: "cœur", Diamonds: "carreau", Clubs: "trèfle" } as const;

function same(a: Card, b: Card): boolean {
  return a.kind === "Natural" && b.kind === "Natural" && a.rank === b.rank && a.suit === b.suit;
}

function playOf(legal: NnAction[], card: Card): NnAction | null {
  return legal.find((a) => "Play" in a && same(a.Play.card, card)) ?? null;
}

function TrickView({ cards, seatNames }: { cards: [number, Card][]; seatNames: string[] }) {
  return (
    <div className="collusion-trick">
      {cards.map(([seat, card], k) => (
        <figure key={k}>
          <PlayingCard card={card} />
          <figcaption className="hint">{seatNames[seat]}</figcaption>
        </figure>
      ))}
    </div>
  );
}

export function NeinNimmtBoard({ view, legalActions, me, seatNames, submit }: BoardProps) {
  const v = view as NnView;
  const legal = legalActions as NnAction[];
  const myTurn = me !== null && v.turn === me;
  const placing = v.placing;
  const myPlacing = myTurn && placing !== null;

  const seats = v.handCounts.map((count, i) => (
    <section key={i} className={`pairs-seat${v.turn === i ? " active" : ""}`}>
      <h3>
        <span>{seatNames[i]}</span>
        <span>{`${v.points[i]} pts`}</span>
      </h3>
      <div className="nn-strawmen" aria-label="hommes de paille">
        {v.strawmen[i].map((st, k) => {
          const action = st.up && i === me && myTurn ? playOf(legal, st.up) : null;
          return (
            <span key={k} className="nn-stack">
              {st.faceDown && <span className="nn-down" title="carte cachée" />}
              {st.up ? (
                <PlayingCard
                  card={st.up}
                  small
                  dimmed={i === me && myTurn && !placing && !action}
                  onClick={action ? () => submit(action) : undefined}
                />
              ) : (
                !st.faceDown && <span className="nn-empty" />
              )}
            </span>
          );
        })}
      </div>
      {v.captured[i].length > 0 && (
        <div className="nn-captured" aria-label="cartes prises">
          {v.captured[i].map((card, k) => (
            <PlayingCard key={k} card={card} small />
          ))}
        </div>
      )}
      {v.dealer === i && <p className="hint">donneur</p>}
      {i !== me && <CardBack count={count} label="en main" />}
    </section>
  ));

  const led = v.trick.length > 0 ? v.trick[0][1] : null;
  let hint: string | null = null;
  if (myPlacing && placing) {
    hint = placing.takes
      ? `Ton ${cardName(placing.card)} est plus bas que toutes les rangées : choisis celle que tu prends.`
      : `Deux rangées conviennent à ton ${cardName(placing.card)} : choisis.`;
  } else if (myTurn) {
    if (led === null || led.kind !== "Natural") hint = "À toi de commencer.";
    else {
      const follow = legal.every((a) => "Play" in a && a.Play.card.kind === "Natural" && a.Play.card.suit === led.suit);
      hint = follow ? `Fournis le ${SUIT_NAME[led.suit]}.` : `Tu n'as pas de ${SUIT_NAME[led.suit]} : joue ce que tu veux.`;
    }
  } else if (placing && v.turn !== null) {
    hint = `${seatNames[placing.seat]} choisit la rangée de son ${cardName(placing.card)}.`;
  }

  const center = (
    <>
      <p className="pairs-round">{v.turn === null ? "Partie terminée" : `Pli ${v.trickNumber} sur ${v.tricks}`}</p>
      <div className="nn-rows">
        {v.rows.map((row, r) => {
          const choice = myPlacing && placing?.rows.includes(r);
          return (
            <div key={r} className={`nn-row${choice ? " choice" : ""}`}>
              {row.map((card, k) => (
                <PlayingCard key={k} card={card} small />
              ))}
              {choice && (
                <button type="button" onClick={() => submit({ Place: { row: r } })}>
                  {placing?.takes ? "Prendre" : "Poser ici"}
                </button>
              )}
            </div>
          );
        })}
      </div>
      {v.trick.length > 0 ? (
        <TrickView cards={v.trick} seatNames={seatNames} />
      ) : v.lastTrick ? (
        <>
          <TrickView cards={v.lastTrick.cards} seatNames={seatNames} />
          <p className="hint">{`${seatNames[v.lastTrick.winner]} gagne le pli.`}</p>
        </>
      ) : null}
      {hint && <p className="hint">{hint}</p>}
      {me !== null && v.hand.length > 0 && (
        <div className="president-hand">
          {v.hand.map((card, i) => {
            const action = myTurn && !placing ? playOf(legal, card) : null;
            return (
              <PlayingCard
                key={i}
                card={card}
                dimmed={myTurn && !placing && !action}
                onClick={action ? () => submit(action) : undefined}
              />
            );
          })}
        </div>
      )}
      {v.ninesOut.length > 0 && (
        <p className="hint">
          {`Écartés à la donne : ${v.ninesOut.map(cardName).join(", ")}`}
          {v.unused > 0 ? ` et ${v.unused} carte${v.unused > 1 ? "s" : ""} cachée${v.unused > 1 ? "s" : ""}.` : "."}
        </p>
      )}
    </>
  );

  return <Table seats={seats} first={me ?? 0} center={center} />;
}
