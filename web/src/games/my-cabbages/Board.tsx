import { useState } from "react";
import type { BoardProps } from "../registry";
import type { Event, MyCabbagesAction, MyCabbagesView } from "./types";
import "./my-cabbages.css";

export function eventText(e: Event, names: string[]): string {
  if ("Grew" in e) return `${names[e.Grew.seat]} fait pousser un chou à ${e.Grew.value}.`;
  if ("Rerolled" in e)
    return `${names[e.Rerolled.seat]} relance un chou : ${e.Rerolled.from} → ${e.Rerolled.to}.`;
  if ("Skipped" in e) return `${names[e.Skipped.seat]} ne fait rien pousser.`;
  if ("Mischief" in e)
    return e.Mischief.high === e.Mischief.low
      ? `Bêtises : double ${e.Mischief.high} !`
      : `Bêtises : ${e.Mischief.high} et ${e.Mischief.low}.`;
  if ("Eclipse" in e) return "Éclipse : aucun chou de tête à portée, rien ne se passe.";
  if ("Hit" in e)
    return e.Hit.to === 0
      ? `${names[e.Hit.seat]} détruit le chou de tête de ${names[e.Hit.target]} (${e.Hit.from}).`
      : `${names[e.Hit.seat]} fait flétrir le chou de tête de ${names[e.Hit.target]} : ${e.Hit.from} → ${e.Hit.to}.`;
  if ("Visit" in e) {
    const { seat, a, b, cart, wiped } = e.Visit;
    return wiped
      ? `La bande passe : ${a} + ${b} ≥ ${cart}, ${names[seat]} perd tout son chariot !`
      : `La bande passe : ${a} + ${b} < ${cart}, le chariot de ${names[seat]} est sauf.`;
  }
  if ("NoVisit" in e) return `Le chariot de ${names[e.NoVisit.seat]} vaut plus de 12 : la bande passe son chemin.`;
  return `Fin de manche : ${e.RoundOver.sums.map((s, i) => `${names[i]} ${s}`).join(", ")}.`;
}

export function MyCabbagesBoard({ view, legalActions, me, seatNames, submit }: BoardProps) {
  const v = view as MyCabbagesView;
  const legal = legalActions as MyCabbagesAction[];
  const [order, setOrder] = useState<number[]>([]);
  const has = (a: MyCabbagesAction) => legal.some((l) => JSON.stringify(l) === JSON.stringify(a));
  const arranging = typeof v.step === "object" && "Arrange" in v.step ? v.step.Arrange.seat : null;
  const target = typeof v.step === "object" && "Target" in v.step ? v.step.Target : null;
  const myRolled = me !== null && arranging === me ? v.rolled[me] : [];
  const picks = order.filter((i) => i < myRolled.length);
  const growing = v.step === "Grow" && me === v.turn && legal.length > 0;
  const send = (a: MyCabbagesAction) => {
    setOrder([]);
    submit(a);
  };

  return (
    <div className="cb">
      <div className="cb-carts">
        {seatNames.slice(0, v.players).map((name, seat) => {
          const cart = v.carts[seat] ?? [];
          const active = !v.over && (arranging === null ? v.turn === seat : arranging === seat);
          return (
            <div key={seat} className={`cb-cart felt${active ? " active" : ""}`} data-seat={seat}>
              <span className="cb-name">
                {name} : {v.scores[seat]} pts
                {v.protected === seat && <span className="cb-tag"> (épargné ce tour)</span>}
              </span>
              <div className="cb-dice">
                {cart.length === 0 && arranging !== null && v.rolled[seat]?.length > 0 && (
                  <span className="cb-tag">dés lancés : {v.rolled[seat].join(", ")}</span>
                )}
                {cart.map((d, place) => {
                  const hittable = place === 0 && has({ Target: seat });
                  const die = (
                    <button
                      key={place}
                      className={["cb-die", place === 0 && "front", hittable && "target"].filter(Boolean).join(" ")}
                      disabled={!hittable}
                      aria-label={`Chou ${d}${place === 0 ? " (tête)" : ""}`}
                      onClick={hittable ? () => send({ Target: seat }) : undefined}
                    >
                      {d}
                    </button>
                  );
                  if (!growing || seat !== me) return die;
                  return (
                    <span key={place} className="cb-grow">
                      {die}
                      <button disabled={!has({ Grow: place })} onClick={() => send({ Grow: place })}>
                        +1
                      </button>
                      <button onClick={() => send({ Reroll: place })}>Relancer</button>
                    </span>
                  );
                })}
              </div>
              {cart.length > 0 && <span className="cb-tag">chariot : {v.sums[seat]}</span>}
            </div>
          );
        })}
      </div>
      {myRolled.length > 0 && (
        <div className="cb-actions">
          <span>Range tes dés, de l'avant vers l'arrière :</span>
          {myRolled.map((d, i) => (
            <button
              key={i}
              className={`cb-die${picks.includes(i) ? " chosen" : ""}`}
              disabled={picks.includes(i)}
              onClick={() => setOrder([...picks, i])}
            >
              {d}
            </button>
          ))}
          <span>→ {picks.map((i) => myRolled[i]).join(", ") || "…"}</span>
          <button
            disabled={picks.length !== myRolled.length}
            onClick={() => send({ Arrange: picks.map((i) => myRolled[i]) })}
          >
            Valider
          </button>
          <button disabled={picks.length === 0} onClick={() => setOrder([])}>
            Recommencer
          </button>
        </div>
      )}
      {growing && (
        <div className="cb-actions">
          <button onClick={() => send("Skip")}>Ne rien faire pousser</button>
        </div>
      )}
      {target && (
        <div className="cb-actions">
          <span>Bêtises :</span>
          <span className="cb-die mischief">{target.high}</span>
          <span className="cb-die mischief">{target.low}</span>
        </div>
      )}
      {v.events.length > 0 && (
        <ul className="cb-events">
          {v.events.map((e, i) => (
            <li key={i}>{eventText(e, seatNames)}</li>
          ))}
        </ul>
      )}
      {v.over ? (
        <p className="hint">
          {v.winners.length === 1
            ? `${seatNames[v.winners[0]]} gagne avec ${v.scores[v.winners[0]]} points.`
            : `Égalité entre ${v.winners.map((w) => seatNames[w]).join(" et ")}.`}
        </p>
      ) : (
        <p className="hint">
          {arranging !== null
            ? arranging === me
              ? "Range tes choux : le premier choisi est l'avant du chariot."
              : `${seatNames[arranging]} range ses choux.`
            : target
              ? me === v.turn
                ? target.high === target.low
                  ? "Double : choisis le chou de tête adverse à détruire."
                  : `Vise un chou de tête adverse de ${target.high} ou moins : il perd ${target.low}.`
                : `${seatNames[v.turn]} choisit sa cible.`
              : me === v.turn
                ? "Fais pousser un chou (+1 ou relance), ou passe."
                : `${seatNames[v.turn]} joue.`}{" "}
          Manche {Math.min(v.round + 1, v.rounds)} sur {v.rounds}.
        </p>
      )}
    </div>
  );
}
