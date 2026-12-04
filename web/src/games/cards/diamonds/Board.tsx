import { useState } from "react";
import type { BoardProps } from "../../registry";
import "../cards.css";
import "./diamonds.css";
import type { Cause, DmAction, DmCard, DmSuit, DmView, Played, SuitAction } from "./types";

const SUITS: DmSuit[] = ["Diamonds", "Hearts", "Spades", "Clubs"];
const SYMBOL: Record<DmSuit, string> = { Diamonds: "♦", Hearts: "♥", Spades: "♠", Clubs: "♣" };
const red = (s: DmSuit) => s === "Hearts" || s === "Diamonds";

/** "12♦". */
export function cardName(c: DmCard): string {
  return `${c.value}${SYMBOL[c.suit]}`;
}

const same = (a: DmCard, b: DmCard) => a.suit === b.suit && a.value === b.value;

function Card({
  card,
  small,
  selected,
  dimmed,
  onClick,
}: {
  card: DmCard;
  small?: boolean;
  selected?: boolean;
  dimmed?: boolean;
  onClick?: () => void;
}) {
  const cls = ["playing-card", red(card.suit) && "red", small && "small", selected && "selected",
    dimmed && "dimmed", onClick && "playable"].filter(Boolean).join(" ");
  const face = (
    <>
      <span>{card.value}</span>
      <span className="suit">{SYMBOL[card.suit]}</span>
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

const CAUSES: Record<Cause, string> = {
  Discard: "ne fournit pas",
  Trick: "remporte le pli",
  Majority: "a le plus de cartes",
  NoTrick: "n'a fait aucun pli",
};

export function actionText(a: SuitAction, names: string[], teamName: (team: number) => string): string {
  const who = `${names[a.seat]} (${CAUSES[a.cause]}, ${SYMBOL[a.suit]})`;
  const e = a.effect;
  if (e === "ToVault") return `${who} : un diamant de la réserve au coffre.`;
  if (e === "ToShowroom") return `${who} : un diamant de la réserve à la vitrine.`;
  if (e === "Secured") return `${who} : un diamant de la vitrine au coffre.`;
  if (e === "Nothing") return `${who} : rien à déplacer.`;
  return `${who} : prend un diamant dans la vitrine de ${teamName(e.Stole)}.`;
}

function TrickLine({ plays, names }: { plays: Played[]; names: string[] }) {
  return (
    <div className="dm-trick">
      {plays.map((p, k) => (
        <span key={k} className="dm-play">
          <Card card={p.card} small />
          <span className="dm-who">{names[p.seat]}</span>
        </span>
      ))}
    </div>
  );
}

export function DiamondsBoard({ view, legalActions, me, seatNames, submit }: BoardProps) {
  const v = view as DmView;
  const legal = legalActions as DmAction[];
  const [chosen, setChosen] = useState<DmCard[]>([]);
  const mine = me !== null && legal.length > 0;
  const teamName = (t: number) => v.teams[t].seats.map((s) => seatNames[s]).join(" et ");
  const playable = legal.flatMap((a) => ("Play" in a ? [a.Play] : []));
  const picking = mine && v.phase === "Passing" && v.stealing === null;
  const picked = chosen.filter((c) => v.hand.some((h) => same(h, c)));
  const toggle = (c: DmCard) =>
    setChosen(
      picked.some((p) => same(p, c))
        ? picked.filter((p) => !same(p, c))
        : picked.length < v.passCount
          ? [...picked, c]
          : picked,
    );
  const send = (a: DmAction) => {
    setChosen([]);
    submit(a);
  };
  const winnerTeams = [...new Set(v.winners.map((w) => v.teamOf[w]))];
  const target = (seat: number) => (v.partners ? (seat + v.players / 2) % v.players : (seat + 1) % v.players);

  return (
    <div className="dm">
      <table className="dm-teams">
        <thead>
          <tr>
            <th>{v.partners ? "Équipe" : "Joueur"}</th>
            <th>Vitrine</th>
            <th>Coffre</th>
            <th>Plis</th>
            <th>Cartes prises ♦ ♥ ♠ ♣</th>
          </tr>
        </thead>
        <tbody>
          {v.teams.map((t, i) => (
            <tr key={i} className={t.seats.includes(v.turn ?? -1) ? "active" : undefined}>
              <td>
                {teamName(i)}
                {t.seats.includes(v.dealer) && !v.over ? " (donne)" : ""}
              </td>
              <td>{t.showroom}</td>
              <td>{t.vault ?? "?"}</td>
              <td>{t.seats.map((s) => v.tricks[s]).join(" + ")}</td>
              <td>{t.seats.map((s) => v.taken[s].join(" ")).join(" / ")}</td>
            </tr>
          ))}
        </tbody>
      </table>

      {!v.over && (
        <div className="dm-table felt">
          {v.trick.length > 0 ? (
            <TrickLine plays={v.trick} names={seatNames} />
          ) : v.lastTrick ? (
            <>
              <span className="dm-small">Dernier pli, pour {seatNames[v.lastTrick.winner]} :</span>
              <TrickLine plays={v.lastTrick.plays} names={seatNames} />
            </>
          ) : (
            <span className="dm-small">Aucun pli joué.</span>
          )}
        </div>
      )}

      {mine && v.phase === "PassCount" && (
        <div className="dm-actions">
          <span>Tu donnes : combien de cartes chacun passe-t-il ?</span>
          {[1, 2, 3].map((k) => (
            <button key={k} onClick={() => send({ PassCount: k })}>
              {k}
            </button>
          ))}
        </div>
      )}
      {picking && (
        <div className="dm-actions">
          <span>
            Choisis {v.passCount} carte{v.passCount > 1 ? "s" : ""} pour {seatNames[target(me!)]}.
          </span>
          <button disabled={picked.length !== v.passCount} onClick={() => send({ Pass: picked })}>
            Passer
          </button>
        </div>
      )}
      {mine && v.stealing === me && (
        <div className="dm-actions">
          <span>Prends un diamant dans la vitrine de :</span>
          {legal.flatMap((a) =>
            "Steal" in a
              ? [
                  <button key={a.Steal} onClick={() => send(a)}>
                    {teamName(v.teamOf[a.Steal])} ({v.teams[v.teamOf[a.Steal]].showroom})
                  </button>,
                ]
              : [],
          )}
        </div>
      )}

      {me !== null && (
        <div className="dm-hand">
          {v.hand.map((c) => {
            const canPlay = playable.some((p) => same(p, c));
            return (
              <Card
                key={cardName(c)}
                card={c}
                selected={picked.some((p) => same(p, c)) || (v.chosen ?? []).some((p) => same(p, c))}
                dimmed={v.phase === "Trick" && mine && !canPlay}
                onClick={picking ? () => toggle(c) : canPlay ? () => send({ Play: c }) : undefined}
              />
            );
          })}
        </div>
      )}
      {v.received.length > 0 && v.phase === "Trick" && (
        <p className="dm-small">
          Reçu : {v.received.map(cardName).join(", ")} — passé : {v.passed.map(cardName).join(", ")}
        </p>
      )}

      {v.recent.length > 0 && (
        <ul className="dm-log" aria-label="Dernières actions de couleur">
          {v.recent.map((a, k) => (
            <li key={k}>{actionText(a, seatNames, teamName)}</li>
          ))}
        </ul>
      )}

      {v.over ? (
        <p className="hint">
          {winnerTeams.length === 1
            ? `${teamName(winnerTeams[0])} ${v.partners ? "gagnent" : "gagne"} avec ${v.teams[winnerTeams[0]].score} points.`
            : `Victoire partagée : ${winnerTeams.map(teamName).join(" ; ")}.`}
        </p>
      ) : (
        <p className="hint">
          Manche {v.round + 1} sur {v.rounds}.{" "}
          {v.phase === "Trick" && v.turn !== null && !mine ? `${seatNames[v.turn]} joue. ` : ""}
          {v.led ? `Couleur demandée : ${SYMBOL[v.led]}.` : ""}
        </p>
      )}
      <p className="dm-small">
        {SUITS.map((s) => SYMBOL[s]).join(" ")} : réserve → coffre ; réserve → vitrine ; vitrine → coffre ; vitrine d'un
        autre → la tienne. Score : coffre × 2 + vitrine.
      </p>
    </div>
  );
}
