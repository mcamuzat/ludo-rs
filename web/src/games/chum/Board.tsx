import { useState } from "react";
import type { BoardProps } from "../registry";
import type { ChumAction, ChumEvent, ChumView, Fish, FishView } from "./types";
import "./chum.css";

const fishText = (f: Fish) => `${f.size} (d${f.sides})`;

function eventText(e: ChumEvent, names: string[]): string {
  if ("Caught" in e || "Escaped" in e) {
    const caught = "Caught" in e;
    const { seat, fish, worm, chum } = caught ? e.Caught : e.Escaped;
    const bait = chum ? `ver ${worm} + appât ${chum.size} = ${worm + chum.size}` : `ver ${worm}`;
    return `${names[seat]} vise le ${fishText(fish)} : ${bait}, ${caught ? "pris !" : "il s'échappe."}`;
  }
  if ("Kept" in e) return `${names[e.Kept.seat]} garde le ${fishText(e.Kept.fish)}.`;
  if ("Released" in e) return `${names[e.Released.seat]} relâche son poisson : il revient à ${fishText(e.Released.fish)}.`;
  return `${names[e.Skipped.seat]} n'a plus de poisson : tour perdu.`;
}

function FishDie({ f, bucket }: { f: FishView; bucket?: boolean }) {
  return (
    <span className={`ch-fish${bucket ? " bucket" : ""}`} role="img" aria-label={`Poisson ${f.size} (d${f.sides})`}>
      <b>{f.size}</b>
      <small>d{f.sides}</small>
    </span>
  );
}

export function ChumBoard({ view, legalActions, me, seatNames, submit }: BoardProps) {
  const v = view as ChumView;
  const legal = legalActions as ChumAction[];
  const [chum, setChum] = useState<number | null>(null);
  const mine = me === v.turn && legal.length > 0;
  const casting = mine && v.caught === null;
  const chosenChum = chum !== null && me !== null && chum < v.buckets[me].length ? chum : null;
  const cast = (fish: number) => {
    setChum(null);
    submit({ Cast: { fish, chum: chosenChum } });
  };

  return (
    <div className="ch">
      <table className="ch-seats">
        <thead>
          <tr>
            <th>Pêcheur</th>
            <th>Étang</th>
            <th>Seau</th>
            <th>Total</th>
          </tr>
        </thead>
        <tbody>
          {v.ponds.map((pond, seat) => (
            <tr key={seat} className={!v.over && v.turn === seat ? "active" : undefined}>
              <td>{seatNames[seat]}</td>
              <td>
                <div className="ch-row">
                  {pond.map((f, k) =>
                    casting && seat === me ? (
                      <button
                        key={k}
                        className="ch-fish"
                        aria-label={`Pêcher le ${fishText(f)}, il faut ${Math.max(0, f.need - (chosenChum !== null ? v.buckets[seat][chosenChum].size : 0))}`}
                        title={`Il faut ${f.need} au ver`}
                        onClick={() => cast(k)}
                      >
                        <b>{f.size}</b>
                        <small>d{f.sides} · {f.need}</small>
                      </button>
                    ) : (
                      <FishDie key={k} f={f} />
                    ),
                  )}
                  {pond.length === 0 && "vide"}
                </div>
              </td>
              <td>
                <div className="ch-row">
                  {v.buckets[seat].map((f, k) =>
                    casting && seat === me ? (
                      <button
                        key={k}
                        className={`ch-fish bucket${chosenChum === k ? " chosen" : ""}`}
                        aria-label={`Appâter avec le ${fishText(f)}`}
                        aria-pressed={chosenChum === k}
                        onClick={() => setChum(chosenChum === k ? null : k)}
                      >
                        <b>{f.size}</b>
                        <small>d{f.sides}</small>
                      </button>
                    ) : (
                      <FishDie key={k} f={f} bucket />
                    ),
                  )}
                  {v.buckets[seat].length === 0 && "—"}
                </div>
              </td>
              <td>{v.scores[seat]}</td>
            </tr>
          ))}
        </tbody>
      </table>
      {v.caught && (
        <div className="ch-catch felt">
          <span>Pris :</span>
          <FishDie f={v.caught} />
          {mine && (
            <div className="ch-actions">
              <button onClick={() => submit("Keep")}>Garder</button>
              <button onClick={() => submit("Release")}>Relâcher (relancer)</button>
            </div>
          )}
        </div>
      )}
      {v.last && <p className="hint">{eventText(v.last, seatNames)}</p>}
      {v.over ? (
        <p className="hint">
          {v.winners.length === 1
            ? `${seatNames[v.winners[0]]} gagne avec ${v.scores[v.winners[0]]} points.`
            : `Égalité entre ${v.winners.map((w) => seatNames[w]).join(" et ")}.`}
        </p>
      ) : (
        <p className="hint">
          {casting
            ? chosenChum !== null
              ? `Appât : ${v.buckets[me!][chosenChum].size}. Choisis le poisson à pêcher.`
              : "Choisis un poisson de ton étang (sous sa taille : ce qu'il faut au ver). Tu peux d'abord appâter avec un poisson de ton seau."
            : mine
              ? "Garde ce poisson, ou relâche-le."
              : `${seatNames[v.turn]} pêche.`}
          {v.finalTurns !== null && ` Dernier tour de table : ${v.finalTurns} tour${v.finalTurns > 1 ? "s" : ""} restant${v.finalTurns > 1 ? "s" : ""}.`}
        </p>
      )}
    </div>
  );
}
