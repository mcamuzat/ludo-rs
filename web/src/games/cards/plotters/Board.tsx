import { useState } from "react";
import type { BoardProps } from "../../registry";
import "../cards.css";
import "./plotters.css";
import type { PlAction, PlCard, PlColor, PlPlayed, PlView } from "./types";

const COLORS: PlColor[] = ["Blue", "Green", "Red", "Yellow"];
const NAME: Record<PlColor, string> = { Blue: "bleu", Green: "vert", Red: "rouge", Yellow: "jaune" };
const LABEL: Record<PlColor, string> = { Blue: "Bleu", Green: "Vert", Red: "Rouge", Yellow: "Jaune" };

/** "12 rouge". */
export function cardName(c: PlCard): string {
  return `${c.value} ${NAME[c.color]}`;
}

const same = (a: PlCard, b: PlCard) => a.color === b.color && a.value === b.value;

function Card({
  card,
  small,
  selected,
  dimmed,
  onClick,
}: {
  card: PlCard;
  small?: boolean;
  selected?: boolean;
  dimmed?: boolean;
  onClick?: () => void;
}) {
  const cls = ["playing-card", "pl-card", `pl-${card.color}`, small && "small", selected && "selected",
    dimmed && "dimmed", onClick && "playable"].filter(Boolean).join(" ");
  const face = (
    <>
      <span>{card.value}</span>
      <span className="pl-name">{LABEL[card.color]}</span>
    </>
  );
  return onClick ? (
    <button className={cls} aria-label={cardName(card)} aria-pressed={selected} onClick={onClick}>
      {face}
    </button>
  ) : (
    <span className={cls} role="img" aria-label={cardName(card)}>
      {face}
    </span>
  );
}

function Chip({ color, children, off }: { color: PlColor; children: React.ReactNode; off?: boolean }) {
  return <span className={`pl-chip pl-${color}${off ? " off" : ""}`}>{children}</span>;
}

function TrickLine({ plays, names }: { plays: PlPlayed[]; names: string[] }) {
  return (
    <div className="pl-trick">
      {plays.map((p, k) => (
        <span key={k} className="pl-play">
          <Card card={p.card} small />
          <span className="pl-who">{names[p.seat]}</span>
        </span>
      ))}
    </div>
  );
}

export function PlottersBoard({ view, legalActions, me, seatNames, submit }: BoardProps) {
  const v = view as PlView;
  const legal = legalActions as PlAction[];
  const [chosen, setChosen] = useState<PlCard[]>([]);
  const mine = me !== null && legal.length > 0;
  const picking = mine && v.phase === "Pick" && v.picker === me;
  const keeping = mine && v.phase === "Keep" && v.keeper === me;
  const trickCards = v.trick.map((p) => p.card);
  const picked = chosen.filter((c) => trickCards.some((t) => same(t, c)));
  const toggle = (c: PlCard) =>
    setChosen(
      picked.some((p) => same(p, c))
        ? picked.filter((p) => !same(p, c))
        : picked.length < v.pickSize
          ? [...picked, c]
          : picked,
    );
  const send = (a: PlAction) => {
    setChosen([]);
    submit(a);
  };
  const active = v.phase === "Trick" ? v.turn : v.phase === "Pick" ? v.picker : v.keeper;
  const mark = (seat: number) => {
    if (!v.provisional) return "";
    if (seat === v.provisional.first) return " (atout)";
    if (seat === v.provisional.second) return " (plus faible)";
    return "";
  };
  const winnerNames = v.winners.map((w) => seatNames[w]);
  const keepOptions = legal.flatMap((a) => ("Keep" in a ? [a.Keep.colors] : []));
  const other = v.provisional?.second ?? null;

  return (
    <div className="pl">
      <table className="pl-scores">
        <thead>
          <tr>
            <th>Joueur</th>
            <th>Piles</th>
            <th>Défausse</th>
            <th>Manche</th>
            <th>Total</th>
          </tr>
        </thead>
        <tbody>
          {v.playersView.map((p, i) => (
            <tr key={i} className={active === i ? "active" : undefined}>
              <td>
                {seatNames[i]}
                {i === v.dealer && !v.over ? " (donne)" : ""}
                {v.phase === "Trick" ? mark(i) : ""}
              </td>
              <td>
                {COLORS.map((c, k) => (
                  <Chip key={c} color={c} off={p.kept !== null && !p.kept.includes(c)}>
                    {p.piles[k].length}
                  </Chip>
                ))}
              </td>
              <td>{p.discard.length}</td>
              <td>{p.score}</td>
              <td>{p.total}</td>
            </tr>
          ))}
        </tbody>
      </table>

      {!v.over && (
        <div className="pl-table felt">
          {v.trick.length > 0 ? (
            <>
              {v.trump && (
                <span className="pl-small">
                  Atout : <Chip color={v.trump}>{NAME[v.trump]}</Chip>
                  {v.colorsFull && v.phase === "Trick" ? " — trois couleurs : on joue l'une d'elles." : ""}
                </span>
              )}
              {picking ? (
                <div className="pl-trick">
                  {v.trick.map((p, k) => (
                    <span key={k} className="pl-play">
                      <Card
                        card={p.card}
                        small
                        selected={picked.some((c) => same(c, p.card))}
                        onClick={() => toggle(p.card)}
                      />
                      <span className="pl-who">{seatNames[p.seat]}</span>
                    </span>
                  ))}
                </div>
              ) : (
                <TrickLine plays={v.trick} names={seatNames} />
              )}
            </>
          ) : v.lastTrick ? (
            <>
              <span className="pl-small">
                Dernier pli : {seatNames[v.lastTrick.first]} prend {v.lastTrick.firstCards.map(cardName).join(", ")}
                {v.lastTrick.second !== null
                  ? ` ; ${seatNames[v.lastTrick.second]} reçoit ${v.lastTrick.secondCards.map(cardName).join(", ")}.`
                  : ` ; ${v.lastTrick.discarded.map(cardName).join(", ")} écartées.`}
              </span>
              <TrickLine plays={v.lastTrick.plays} names={seatNames} />
            </>
          ) : (
            <span className="pl-small">Aucun pli joué.</span>
          )}
        </div>
      )}

      {picking && (
        <div className="pl-actions">
          <span>
            Choisis {v.pickSize} cartes du pli
            {other !== null ? ` (${seatNames[other]} reçoit le reste)` : " (le reste est écarté)"}.
          </span>
          <button disabled={picked.length !== v.pickSize} onClick={() => send({ Pick: { cards: picked } })}>
            Prendre
          </button>
        </div>
      )}
      {v.phase === "Pick" && !picking && v.picker !== null && (
        <p className="pl-small">{seatNames[v.picker]} choisit sa part du pli.</p>
      )}
      {keeping && (
        <div className="pl-actions">
          <span>Tu as les quatre couleurs : lesquelles gardes-tu ?</span>
          {keepOptions.map(([a, b]) => (
            <button key={a + b} onClick={() => send({ Keep: { colors: [a, b] } })}>
              {LABEL[a]} + {LABEL[b]}
            </button>
          ))}
        </div>
      )}
      {v.phase === "Keep" && !keeping && v.keeper !== null && (
        <p className="pl-small">{seatNames[v.keeper]} choisit ses deux couleurs.</p>
      )}

      {me !== null && (
        <div className="pl-hand">
          {v.hand.map((c) => {
            const canPlay = v.playable.some((p) => same(p, c));
            return (
              <Card
                key={cardName(c)}
                card={c}
                dimmed={v.phase === "Trick" && mine && !canPlay}
                onClick={v.phase === "Trick" && canPlay ? () => send({ Play: c }) : undefined}
              />
            );
          })}
        </div>
      )}

      {v.history.length > 0 && (
        <p className="pl-small">
          {v.history
            .map(
              (r, k) =>
                `Manche ${k + 1} : ${r.scores.map((s, i) => `${seatNames[i]} ${s}`).join(", ")}` +
                (r.blocked !== null ? ` (arrêtée : ${seatNames[r.blocked]} ne pouvait pas jouer)` : ""),
            )
            .join(" — ")}
        </p>
      )}

      {v.over ? (
        <p className="hint">
          {winnerNames.length === 1
            ? `${winnerNames[0]} gagne avec ${v.playersView[v.winners[0]].total} points.`
            : `Victoire partagée : ${winnerNames.join(" ; ")}.`}
        </p>
      ) : (
        <p className="hint">
          Manche {v.round + 1} sur {v.rounds}, pli {Math.min(v.tricks + 1, 14)} sur 14.{" "}
          {v.phase === "Trick" && v.turn !== null && !mine ? `${seatNames[v.turn]} joue.` : ""}
        </p>
      )}
    </div>
  );
}
