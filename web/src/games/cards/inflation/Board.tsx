import type { BoardProps } from "../../registry";
import { CardBack, Table } from "../../pairs/cards";
import "../cards.css";
import type { InAction, InCard, InView } from "./types";

function NumCard({ card, small, faded, dimmed, onClick }: { card: InCard; small?: boolean; faded?: boolean; dimmed?: boolean; onClick?: () => void }) {
  const cls = `in-card v${card}${small ? " small" : ""}${faded ? " faded" : ""}${dimmed ? " dimmed" : ""}`;
  if (!onClick) return <span className={cls}>{card}</span>;
  return (
    <button type="button" className={`${cls} playable`} aria-label={String(card)} onClick={onClick}>
      {card}
    </button>
  );
}

export function InflationBoard({ view, legalActions, me, seatNames, submit }: BoardProps) {
  const v = view as InView;
  const legal = legalActions as InAction[];
  const myTurn = me !== null && v.turn === me;
  const plays = new Set(legal.flatMap((a) => ("Play" in a ? [a.Play.card] : [])));
  const bids = legal.flatMap((a) => ("Bid" in a ? [a.Bid.tricks] : []));

  const seats = v.handCounts.map((count, i) => {
    const bid = v.bids[i];
    // Newest first, as the number reads.
    const row = [...v.rows[i]].reverse();
    return (
      <section key={i} className={`pairs-seat${v.turn === i ? " active" : ""}`}>
        <h3>
          <span>{seatNames[i]}</span>
          <span>{`${v.totals[i]} pts`}</span>
        </h3>
        <p className="gc-status">
          <span>{bid === null ? "annonce…" : `${v.tricks[i]} / ${bid} pli${bid > 1 ? "s" : ""}`}</span>
          {v.dealer === i && <span className="hint">donneur</span>}
        </p>
        {row.length > 0 && (
          <div className="in-row" aria-label="cartes jouées">
            {row.map((c, k) => (
              <NumCard key={k} card={c} small faded={k > 0} />
            ))}
            <strong className="in-number">{v.numbers[i]}</strong>
          </div>
        )}
        {i !== me && <CardBack count={count} label="en main" />}
      </section>
    );
  });

  let hint: string | null = null;
  if (v.turn !== null && myTurn) {
    if (v.bidding) hint = "Combien de plis vas-tu faire ?";
    else if (v.trick.length === 0) hint = "À toi d'entamer.";
    else if (plays.size === 1 && v.hand.filter((c) => c === v.trick[0][1]).length > 0)
      hint = `Tu as un ${v.trick[0][1]} : tu dois le jouer.`;
    else hint = "Joue la carte de ton choix.";
  } else if (v.turn !== null) {
    hint = v.bidding ? `${seatNames[v.turn]} annonce.` : null;
  }

  const shownTrick = v.trick.length > 0 ? v.trick : v.lastTrick ? v.lastTrick[0] : [];
  const center = (
    <>
      <p className="pairs-round">
        {v.turn === null ? "Partie terminée" : `Manche ${v.handNo} sur ${v.hands}${v.bidding ? " · annonces" : ` · pli ${v.trickNo}`}`}
      </p>
      {shownTrick.length > 0 && (
        <div className="collusion-trick">
          {shownTrick.map(([seat, card], k) => (
            <figure key={k}>
              <NumCard card={card} />
              <figcaption className="hint">{`${seatNames[seat]} · ${v.trick.length > 0 ? v.numbers[seat] : ""}`}</figcaption>
            </figure>
          ))}
        </div>
      )}
      {v.trick.length === 0 && v.lastTrick && <p className="hint">{`${seatNames[v.lastTrick[1]]} prend le pli.`}</p>}
      {hint && <p className="hint">{hint}</p>}
      {myTurn && v.bidding && (
        <div className="crisps-actions in-bids">
          {bids.map((b) => (
            <button key={b} type="button" onClick={() => submit({ Bid: { tricks: b } })}>
              {b}
            </button>
          ))}
        </div>
      )}
      {me !== null && v.hand.length > 0 && (
        <div className="president-hand">
          {v.hand.map((card, i) => {
            const ok = myTurn && !v.bidding && plays.has(card);
            return (
              <NumCard
                key={i}
                card={card}
                dimmed={myTurn && !v.bidding && !ok}
                onClick={ok ? () => submit({ Play: { card } }) : undefined}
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
            {v.history.map((hand, r) => (
              <tr key={r}>
                <td>{r + 1}</td>
                {hand.map((s, i) => (
                  <td key={i} title={`${s.tricks} plis pour ${s.bid} annoncés`}>
                    {s.busted ? "0 ✗" : s.points}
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
