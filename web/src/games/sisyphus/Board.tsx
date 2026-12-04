import type { BoardProps } from "../registry";
import type { Pair, SisyphusAction, SisyphusEvent, SisyphusView } from "./types";
import "./sisyphus.css";

const pairText = ([a, b]: Pair) => `d${a} + d${b}`;

function eventText(e: SisyphusEvent, names: string[]): string {
  if ("Picked" in e) return `${names[e.Picked.seat]} prend ${pairText(e.Picked.pair)}.`;
  if ("Rolled" in e) {
    const { seat, faces, weight, success } = e.Rolled;
    const sum = faces[0] + faces[1];
    return `${names[seat]} fait ${faces[0]} + ${faces[1]} = ${sum} contre ${weight} : ${success ? "un pas !" : "raté."}`;
  }
  if ("Harder" in e) return `${names[e.Harder.seat]} travaille plus dur : le rocher pèse ${e.Harder.weight}.`;
  if ("Smarter" in e) return `${names[e.Smarter.seat]} travaille plus malin et abandonne ${pairText(e.Smarter.pair)}.`;
  return `${names[e.Exhausted.seat]} est épuisé.`;
}

export function SisyphusBoard({ view, legalActions, me, seatNames, submit }: BoardProps) {
  const v = view as SisyphusView;
  const legal = legalActions as SisyphusAction[];
  const mine = me === v.turn && legal.length > 0;
  const can = (a: SisyphusAction) => legal.includes(a);

  return (
    <div className="sy">
      <table className="sy-seats">
        <thead>
          <tr>
            <th>{v.solo ? "Toi" : "Joueur"}</th>
            <th>Rocher</th>
            <th>Paire</th>
            <th>Dés restants</th>
            {v.solo && <th>Score</th>}
          </tr>
        </thead>
        <tbody>
          {v.weights.map((w, seat) => {
            const out = v.exhausted.includes(seat);
            const pair = v.pairs[seat];
            return (
              <tr key={seat} className={[!v.over && v.turn === seat && "active", out && "out"].filter(Boolean).join(" ") || undefined}>
                <td>
                  {seatNames[seat]}
                  {out && <span className="sy-small"> épuisé</span>}
                </td>
                <td>
                  <span className="sy-boulder" role="img" aria-label={`Rocher ${w}`}>
                    {w}
                  </span>
                </td>
                <td>{pair ? pairText(pair) : "—"}</td>
                <td>
                  <div className="sy-row">
                    {v.dice[seat].map((d, k) => (
                      <span key={k} className="sy-die">
                        d{d}
                      </span>
                    ))}
                  </div>
                </td>
                {v.solo && <td>{v.scores[seat]}</td>}
              </tr>
            );
          })}
        </tbody>
      </table>
      {mine && v.choices.length > 0 && (
        <div className="sy-actions">
          <span>Choisis ta paire (tu la gardes jusqu'à l'abandonner) :</span>
          {v.choices.map((p) => (
            <button key={`${p[0]}-${p[1]}`} onClick={() => submit({ Pick: p })}>
              {pairText(p)}
            </button>
          ))}
        </div>
      )}
      {mine && can("Roll") && (
        <div className="sy-actions">
          <button onClick={() => submit("Roll")}>Pousser le rocher ({v.weights[v.turn]})</button>
        </div>
      )}
      {mine && v.missed && (
        <div className="sy-actions">
          {can("Harder") && <button onClick={() => submit("Harder")}>Travailler plus dur (+3, garder la paire)</button>}
          <button onClick={() => submit("Smarter")}>Travailler plus malin (abandonner la paire)</button>
        </div>
      )}
      {v.last.length > 0 && (
        <ul className="sy-log">
          {v.last.map((e, k) => (
            <li key={k}>{eventText(e, seatNames)}</li>
          ))}
        </ul>
      )}
      {v.over ? (
        <p className="hint">
          {v.solo
            ? `Partie finie : ${v.scores[0]} points.`
            : v.winners.length === 1
              ? `${seatNames[v.winners[0]]} tient le plus longtemps et gagne.`
              : `Égalité entre ${v.winners.map((w) => seatNames[w]).join(" et ")}.`}
        </p>
      ) : (
        !mine && <p className="hint">{seatNames[v.turn]} pousse son rocher.</p>
      )}
    </div>
  );
}
