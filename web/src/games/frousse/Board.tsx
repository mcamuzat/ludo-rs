import type { BoardProps } from "../registry";
import type { CardView, EventView, Fate, FrousseAction, FrousseView, SeatView } from "./types";
import "./frousse.css";

const stars = (n: number) => "◆".repeat(n);

/** A card: its back (stars) when the face is hidden, else its face. */
export function Card({ card, small }: { card: CardView; small?: boolean }) {
  const cls = ["fr-card", `s${card.stars}`, small && "small", card.monster && "monster"].filter(Boolean).join(" ");
  if (card.monster) {
    return (
      <span className={cls} role="img" aria-label={`Monstre ${card.stars} étoile${card.stars > 1 ? "s" : ""}`}>
        <span className="fr-stars">{stars(card.stars)}</span>
        <span className="fr-face">!</span>
      </span>
    );
  }
  const label =
    card.points === null
      ? `Trésor ${card.stars} étoile${card.stars > 1 ? "s" : ""}, face cachée`
      : `Trésor de ${card.points} (${card.stars} étoile${card.stars > 1 ? "s" : ""})`;
  return (
    <span className={`${cls}${card.points === null ? " back" : ""}`} role="img" aria-label={label}>
      <span className="fr-stars">{stars(card.stars)}</span>
      {card.points !== null && <span className="fr-face">{card.points}</span>}
    </span>
  );
}

function cardText(c: CardView): string {
  if (c.monster) return `un monstre ${stars(c.stars)}`;
  return c.points === null ? `un trésor ${stars(c.stars)}` : `un trésor de ${c.points} (${stars(c.stars)})`;
}

function eventText(e: EventView, names: string[]): string {
  if ("Drew" in e) {
    const { seat, pile, card } = e.Drew;
    return `${names[seat]} prend ${cardText(card)} dans la pioche ${pile === 0 ? "de gauche" : "de droite"}.`;
  }
  if ("Left" in e) {
    const n = e.Left.cards;
    return `${names[e.Left.seat]} rentre avec ${n === 0 ? "les mains vides" : `${n} trésor${n > 1 ? "s" : ""}`}.`;
  }
  if ("Ambushed" in e) {
    const n = e.Ambushed.lost.length;
    return `${names[e.Ambushed.seat]} a révélé le troisième monstre et perd ${n === 0 ? "… rien" : `${n} trésor${n > 1 ? "s" : ""}`} !`;
  }
  if ("Fled" in e) {
    const { seat, kept, lost } = e.Fled;
    return `${names[seat]} s'enfuit avec ${cardText(kept)}${lost.length > 0 ? ` et en laisse ${lost.length}` : ""}.`;
  }
  return `Fin de l'expédition ${e.JourneyOver.journey + 1}. ${names[e.JourneyOver.first]} ouvrira la suivante.`;
}

const FATES: Record<Fate, string> = {
  Home: "est rentré",
  Ambushed: "a tout perdu",
  Fled: "en fuite",
};

function status(seat: SeatView, playing: boolean, over: boolean): string {
  if (over) return "";
  if (seat.fate) return FATES[seat.fate];
  return playing ? "joue…" : "dans le donjon";
}

export function FrousseBoard({ view, legalActions, me, seatNames, submit }: BoardProps) {
  const v = view as FrousseView;
  const legal = legalActions as FrousseAction[];
  const mine = me === v.turn && legal.length > 0;
  const previous = v.history[v.history.length - 1];
  const can = (a: FrousseAction) => legal.some((l) => JSON.stringify(l) === JSON.stringify(a));

  return (
    <div className="fr">
      {!v.over && (
        <div className="fr-table felt">
          {v.piles.map((p, i) => (
            <div key={i} className="fr-zone">
              <h4>{i === 0 ? "Pioche de gauche" : "Pioche de droite"}</h4>
              {p.top === null ? (
                <span className="fr-card empty">vide</span>
              ) : (
                <button
                  className={`fr-card back s${p.top}`}
                  disabled={!mine || !can({ Draw: i })}
                  aria-label={`Prendre la carte ${stars(p.top)} de la pioche ${i === 0 ? "de gauche" : "de droite"}`}
                  onClick={() => submit({ Draw: i })}
                >
                  <span className="fr-stars">{stars(p.top)}</span>
                </button>
              )}
              <span className="fr-count">{p.size} carte{p.size > 1 ? "s" : ""}</span>
            </div>
          ))}
          <div className="fr-zone">
            <h4>Monstres</h4>
            <div className="fr-row">
              {[0, 1, 2].map((k) =>
                k < v.monsters.length ? (
                  <Card key={k} card={{ stars: v.monsters[k], monster: true, points: null }} />
                ) : (
                  <span key={k} className="fr-card slot" aria-hidden="true" />
                ),
              )}
            </div>
            <span className="fr-count">au troisième, l'expédition s'arrête</span>
          </div>
        </div>
      )}
      {mine && (
        <div className="fr-actions">
          {v.mayDrawBoth && (
            <>
              <button disabled={!can({ DrawBoth: 0 })} onClick={() => submit({ DrawBoth: 0 })}>
                Prendre les deux, gauche d'abord
              </button>
              <button disabled={!can({ DrawBoth: 1 })} onClick={() => submit({ DrawBoth: 1 })}>
                Prendre les deux, droite d'abord
              </button>
            </>
          )}
          <button onClick={() => submit("Leave")}>Rentrer avec mes trésors</button>
        </div>
      )}
      <table className="fr-seats">
        <thead>
          <tr>
            <th>Aventurier</th>
            <th>Expédition en cours</th>
            <th>Trésors à l'abri</th>
          </tr>
        </thead>
        <tbody>
          {v.seats.map((seat, i) => (
            <tr key={i} className={!v.over && v.turn === i ? "active" : undefined}>
              <td>
                {seatNames[i]}
                <span className="fr-status"> {status(seat, v.turn === i && seat.inside, v.over)}</span>
              </td>
              <td>
                <div className="fr-row">
                  {seat.hand.map((c, k) => (
                    <Card key={k} card={c} small />
                  ))}
                </div>
              </td>
              <td>
                <div className="fr-row">
                  {seat.safe.map((c, k) => (
                    <Card key={k} card={c} small />
                  ))}
                  {seat.safe.length === 0 && "—"}
                </div>
                {seat.points !== null && <span className="fr-points">{seat.points} points</span>}
              </td>
            </tr>
          ))}
        </tbody>
      </table>
      {v.recent.length > 0 && (
        <ul className="fr-log" aria-label="Derniers événements">
          {v.recent.map((e, k) => (
            <li key={k}>{eventText(e, seatNames)}</li>
          ))}
        </ul>
      )}
      {previous && (
        <p className="hint">
          Expédition {v.history.length} :{" "}
          {previous.fates
            .map((f, seat) => `${seatNames[seat]} ${FATES[f]} (${previous.gains[seat].length} trésor${previous.gains[seat].length > 1 ? "s" : ""})`)
            .join(" ; ")}
          .
        </p>
      )}
      {v.over ? (
        <p className="hint">
          {v.winners.length === 1
            ? `${seatNames[v.winners[0]]} gagne avec ${v.seats[v.winners[0]].points} points.`
            : `Égalité parfaite entre ${v.winners.map((w) => seatNames[w]).join(" et ")}.`}
        </p>
      ) : (
        <p className="hint">
          {mine ? "Prends une carte, ou rentre avec tes trésors." : `${seatNames[v.turn]} joue.`} Expédition{" "}
          {v.journey + 1} sur {v.journeys}
          {v.banished.length > 0 ? ` ; ${v.banished.length} monstres déjà hors du jeu.` : "."}
        </p>
      )}
    </div>
  );
}
