import type { BoardProps } from "../../registry";
import { CardBack, Table } from "../../pairs/cards";
import "../cards.css";
import type { FaAction, FaCard, FaColor, FaView } from "./types";

const COLOR_NAME: Record<FaColor, string> = {
  Red: "rouge",
  Yellow: "jaune",
  Green: "vert",
  Blue: "bleu",
};
const COLORS: FaColor[] = ["Red", "Yellow", "Green", "Blue"];

export function cardName(card: FaCard): string {
  return card === "Joker" ? "joker" : `${COLOR_NAME[card.Suit.color]} ${card.Suit.value}`;
}

const same = (a: FaCard, b: FaCard) => JSON.stringify(a) === JSON.stringify(b);

function FCard({ card, small, dimmed, onClick }: { card: FaCard; small?: boolean; dimmed?: boolean; onClick?: () => void }) {
  const color = card === "Joker" ? "violet" : card.Suit.color.toLowerCase();
  const label = card === "Joker" ? "J" : card.Suit.value;
  const cls = `dg-card ${color}${small ? " small" : ""}${dimmed ? " dimmed" : ""}`;
  if (!onClick)
    return (
      <span className={cls} title={cardName(card)} role="img" aria-label={cardName(card)}>
        {label}
      </span>
    );
  return (
    <button type="button" className={`${cls} playable`} aria-label={cardName(card)} title={cardName(card)} onClick={onClick}>
      {label}
    </button>
  );
}

function TrickView({ cards, seatNames }: { cards: [number, FaCard][]; seatNames: string[] }) {
  return (
    <div className="dg-trick">
      {cards.map(([seat, card], k) => (
        <figure key={k}>
          <FCard card={card} />
          <figcaption className="hint">{seatNames[seat]}</figcaption>
        </figure>
      ))}
    </div>
  );
}

export function FaehrteBoard({ view, me, seatNames, submit }: BoardProps) {
  const v = view as FaView;
  const legal = v.legal;
  const hiding = v.phase === "Hide";
  const trumpSeat = typeof v.phase === "object" ? v.phase.Trump.seat : null;
  const myTurn = me !== null && legal.length > 0;
  const actionFor = (card: FaCard): FaAction | null =>
    legal.find((a) => typeof a === "object" && (("Play" in a && same(a.Play, card)) || ("Hide" in a && same(a.Hide, card)))) ??
    null;

  const seats = v.handCounts.map((count, i) => (
    <section key={i} className={`pairs-seat${(!hiding && trumpSeat === null && v.turn === i) || trumpSeat === i ? " active" : ""}`}>
      <h3>
        <span>{seatNames[i]}</span>
        <span>{`${v.scores[i]} pts`}</span>
      </h3>
      <p className="hint">{`${v.tricks[i]} pli${v.tricks[i] > 1 ? "s" : ""}`}</p>
      {hiding && <p className="hint">{v.hasHidden[i] ? "a caché sa carte" : "choisit…"}</p>}
      {v.dealer === i && <p className="hint">donneur</p>}
      {i !== me && <CardBack count={count} label="en main" />}
    </section>
  ));

  const kind =
    v.plus === null
      ? `Total visible ${v.revealedTotal} (${v.revealed.length} carte${v.revealed.length > 1 ? "s" : ""} sur ${v.players}) ; manche Plus au-delà de ${v.limit}.`
      : v.plus
        ? `Manche Plus (${v.revealedTotal} > ${v.limit}) : le plus de plis gagne.`
        : `Manche Moins (${v.revealedTotal} ≤ ${v.limit}) : le moins de plis gagne.`;

  const last = v.lastTrick;
  const center = (
    <>
      <p className="pairs-round">
        {`Manche ${v.round} sur ${v.rounds} — atout `}
        <FCard card={{ Suit: { color: v.trump, value: 0 } }} small /> {COLOR_NAME[v.trump]}
      </p>
      {!hiding && <p className="hint">{kind}</p>}
      {!hiding && v.revealed.length > 0 && (
        <div className="dg-hand">
          {v.revealed.map((c, k) => (
            <FCard key={k} card={c} small />
          ))}
        </div>
      )}
      {v.myHidden && <p className="hint">Ta carte cachée : {cardName(v.myHidden)}</p>}
      {v.setAside.length > 0 && hiding && <p className="hint">Carte écartée : {v.setAside.map(cardName).join(", ")}</p>}
      {v.trick.length > 0 ? (
        <TrickView cards={v.trick} seatNames={seatNames} />
      ) : last ? (
        <>
          <TrickView cards={last.cards} seatNames={seatNames} />
          <p className="hint">{`${seatNames[last.winner]} prend le pli.`}</p>
        </>
      ) : null}
      {me !== null && v.hand.length > 0 && (
        <div className="dg-hand">
          {v.hand.map((card, i) => {
            const action = myTurn ? actionFor(card) : null;
            return (
              <FCard
                key={i}
                card={card}
                dimmed={myTurn && trumpSeat === null && !action}
                onClick={action ? () => submit(action) : undefined}
              />
            );
          })}
        </div>
      )}
      {myTurn && hiding && (
        <p className="hint">Cache une carte : haute si tu vises beaucoup de plis, basse si tu en vises peu.</p>
      )}
      {myTurn && trumpSeat !== null && (
        <div className="dg-hand">
          <button onClick={() => submit("KeepTrump")}>Garder l'atout {COLOR_NAME[v.trump]}</button>
          {COLORS.filter((c) => c !== v.trump).map((c) => (
            <button key={c} onClick={() => submit({ Trump: c })}>
              Atout {COLOR_NAME[c]}
            </button>
          ))}
        </div>
      )}
      {v.lastRound && (
        <p className="hint">
          {`Manche précédente : ${v.lastRound.plus ? "Plus" : "Moins"} (${v.lastRound.total}) — `}
          {v.lastRound.points.map((p, i) => `${seatNames[i]} ${v.lastRound!.tricks[i]} plis → ${p}`).join(" ; ")}
        </p>
      )}
      {v.phase === "Over" && (
        <p className="hint">
          {(() => {
            const top = Math.max(...v.scores);
            const w = v.scores.flatMap((s, i) => (s === top ? [seatNames[i]] : []));
            return w.length === 1 ? `${w[0]} gagne avec ${top} points.` : `Égalité entre ${w.join(" et ")}.`;
          })()}
        </p>
      )}
    </>
  );

  return <Table seats={seats} first={me ?? 0} center={center} />;
}
