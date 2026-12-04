import { useState } from "react";
import type { BoardProps } from "../registry";
import type { Category, DucksAction, DucksView, Event, InningView } from "./types";
import "./ducks.css";

export const CATEGORY_NAMES: Record<Category, string> = {
  NoPair: "Rien",
  OnePair: "Paire",
  TwoPair: "Deux paires",
  ThreeOfAKind: "Brelan",
  FullHouse: "Full",
  Straight: "Suite",
  FourOfAKind: "Carré",
  FiveOfAKind: "Cinq identiques",
};

function handText(i: InningView): string {
  if (i.lost) return "Seau perdu";
  return `${CATEGORY_NAMES[i.category ?? "NoPair"]} (${i.hand.join("-")})`;
}

function eventText(e: Event, names: string[]): string {
  if ("Promoted" in e) return `${names[e.Promoted.seat]} promeut ${e.Promoted.dice.join(" + ")}.`;
  if ("Declined" in e) return `${names[e.Declined.seat]} jette un ${e.Declined.discard} et relance.`;
  if ("Stopped" in e) return `${names[e.Stopped.seat]} s'arrête.`;
  return `${names[e.Lost.seat]} n'a plus de dé blanc : seau perdu.`;
}

const sameSet = (a: number[], b: number[]) => a.length === b.length && a.every((x, i) => x === b[i]);

export function DucksInABucketBoard({ view, legalActions, me, seatNames, submit }: BoardProps) {
  const v = view as DucksView;
  const legal = legalActions as DucksAction[];
  const [chosen, setChosen] = useState<number[]>([]);
  const mine = me === v.turn && legal.length > 0;
  const picked = chosen.filter((i) => i < v.pool.length);
  const set = picked.map((i) => v.pool[i]).sort((a, b) => a - b);
  const canPromote = legal.some((a) => typeof a === "object" && "Promote" in a && sameSet(a.Promote, set));
  const declines = legal.flatMap((a) => (typeof a === "object" && "Decline" in a ? [a.Decline] : []));
  const send = (a: DucksAction) => {
    setChosen([]);
    submit(a);
  };
  const toggle = (i: number) => setChosen(picked.includes(i) ? picked.filter((j) => j !== i) : [...picked, i]);
  const lastRound = v.history[v.history.length - 1];

  return (
    <div className="dk">
      <table className="dk-scores">
        <thead>
          <tr>
            <th>Joueur</th>
            <th>Total</th>
            <th>Main de la manche</th>
          </tr>
        </thead>
        <tbody>
          {seatNames.slice(0, v.players).map((name, seat) => {
            const inning = v.innings[seat];
            return (
              <tr key={seat} className={!v.over && v.turn === seat ? "active" : undefined}>
                <td>
                  {name}
                  {!v.over && v.first === seat ? " (bouton)" : ""}
                </td>
                <td>{v.scores[seat]}</td>
                <td>{inning ? handText(inning) : !v.over && v.turn === seat ? "joue…" : "—"}</td>
              </tr>
            );
          })}
        </tbody>
      </table>
      {!v.over && (
        <div className="dk-table felt">
          <div className="dk-zone">
            <h4>Boss</h4>
            <div className="dk-dice">
              <span className="dk-die boss" aria-label={`Boss ${v.boss}`} role="img">
                <span>{v.boss}</span>
              </span>
            </div>
          </div>
          <div className="dk-zone">
            <h4>Dés libres</h4>
            <div className="dk-dice">
              {v.pool.map((d, i) => (
                <button
                  key={i}
                  className={["dk-die", picked.includes(i) && "chosen"].filter(Boolean).join(" ")}
                  disabled={!mine || v.step !== "Rolled"}
                  aria-label={`Dé ${d}`}
                  onClick={() => toggle(i)}
                >
                  {d}
                </button>
              ))}
            </div>
          </div>
          <div className="dk-zone">
            <h4>Seau</h4>
            <div className="dk-dice">
              {v.bucket.map((d, i) => (
                <span key={i} className={`dk-die${d === 2 ? " duck" : ""}`}>
                  {d}
                </span>
              ))}
            </div>
            {v.bucketCategory && (
              <span className="dk-hand">
                {CATEGORY_NAMES[v.bucketCategory]} ({v.bucketHand.join("-")})
              </span>
            )}
          </div>
        </div>
      )}
      {mine && v.step === "Rolled" && (
        <div className="dk-actions">
          <button disabled={!canPromote} onClick={() => send({ Promote: set })}>
            Promouvoir {set.length > 0 ? set.join(" + ") : ""}
          </button>
          {declines.map((d) => (
            <button key={d} onClick={() => send({ Decline: d })}>
              Jeter un {d} et relancer
            </button>
          ))}
        </div>
      )}
      {mine && v.step === "Promoted" && (
        <div className="dk-actions">
          <button onClick={() => send("Stop")}>S'arrêter</button>
          <button onClick={() => send("Reroll")}>Relancer</button>
        </div>
      )}
      {v.last && <p className="hint">{eventText(v.last, seatNames)}</p>}
      {lastRound && v.innings.every((i) => i === null) && (
        <p className="hint">
          Manche précédente :{" "}
          {lastRound.innings.map((i, seat) => `${seatNames[seat]} ${handText(i)} → ${lastRound.points[seat]}`).join(" ; ")}
        </p>
      )}
      {v.over ? (
        <p className="hint">
          {v.winners.length === 1
            ? `${seatNames[v.winners[0]]} gagne avec ${v.scores[v.winners[0]]} points.`
            : `Égalité entre ${v.winners.map((w) => seatNames[w]).join(" et ")}.`}
        </p>
      ) : (
        <p className="hint">
          {mine
            ? v.step === "Rolled"
              ? "Choisis les dés égaux au Boss, ou un groupe dont la somme l'égale ; sinon jette un dé."
              : "Arrête-toi pour garder ta main, ou relance."
            : `${seatNames[v.turn]} joue.`}{" "}
          Manche {Math.min(v.round + 1, v.rounds)} sur {v.rounds}.
        </p>
      )}
    </div>
  );
}
