import { useState } from "react";
import type { BoardProps } from "../../registry";
import "../cards.css";
import "./bargain-hunter.css";
import type { BhAction, BhCard, BhColor, BhView, Cleaned, PlayView } from "./types";

const COLOR_NAME: Record<BhColor, string> = {
  Red: "Rouge",
  Blue: "Bleu",
  Green: "Vert",
  Yellow: "Jaune",
  Violet: "Violet",
  Gray: "Gris",
};

/** "Rouge 5" or "Offre". */
export function cardName(c: BhCard): string {
  return c === "Offer" ? "Offre" : `${COLOR_NAME[c.Item.color]} ${c.Item.number}`;
}

const same = (a: BhCard, b: BhCard) => JSON.stringify(a) === JSON.stringify(b);

function Card({
  card,
  small,
  selected,
  dimmed,
  onClick,
}: {
  card: BhCard;
  small?: boolean;
  selected?: boolean;
  dimmed?: boolean;
  onClick?: () => void;
}) {
  const color = card === "Offer" ? "Offer" : card.Item.color;
  const cls = ["bh-card", color, small && "small", selected && "selected", dimmed && "dimmed", onClick && "playable"]
    .filter(Boolean)
    .join(" ");
  const face =
    card === "Offer" ? (
      <span>Offre</span>
    ) : (
      <>
        <span>{card.Item.number}</span>
        <span className="bh-name">{COLOR_NAME[card.Item.color]}</span>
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

/** What the player of a card declared. */
function declared(p: PlayView): string {
  const parts: string[] = [];
  if (p.trump !== null) parts.push(p.trump ? "atout" : "pas atout");
  if (p.higher !== null) parts.push(p.higher ? "plus haute" : "plus basse");
  return parts.join(", ");
}

function TrickLine({ plays, names }: { plays: PlayView[]; names: string[] }) {
  return (
    <div className="bh-trick">
      {plays.map((p, k) => (
        <span key={k} className="bh-play">
          <Card card={p.card} />
          <span className="bh-who">{names[p.seat]}</span>
          {declared(p) && <span className="bh-small">{declared(p)}</span>}
        </span>
      ))}
    </div>
  );
}

export function cleanedText(c: Cleaned, names: string[]): string {
  if (c.item === null) return `${names[c.seat]} passe son grand ménage.`;
  const added = c.added > 0 ? `, ${c.added} aux aubaines (il chasse les ${c.item})` : "";
  return `${names[c.seat]} vide les ${c.item} de son rebut : ${c.trashed} à la poubelle${added}.`;
}

function optionLabel(a: BhAction): string {
  if (typeof a === "string" || !("Play" in a)) return "";
  const { trump, higher } = a.Play;
  const parts: string[] = [];
  if (trump !== null) parts.push(trump ? "Atout" : "Pas atout");
  if (higher !== null) parts.push(higher ? "Plus haute" : "Plus basse");
  return parts.join(" · ");
}

export function BargainHunterBoard({ view, legalActions, me, seatNames, submit }: BoardProps) {
  const v = view as BhView;
  const legal = legalActions as BhAction[];
  const [chosen, setChosen] = useState<BhCard | null>(null);
  const mine = me !== null && legal.length > 0;
  const send = (a: BhAction) => {
    setChosen(null);
    submit(a);
  };
  const playsOf = (card: BhCard) =>
    legal.filter((a) => typeof a !== "string" && "Play" in a && same(a.Play.card, card));
  const canPlay = (card: BhCard) =>
    v.phase === "Bargain"
      ? legal.some((a) => typeof a !== "string" && "Bargain" in a && same(a.Bargain, card))
      : playsOf(card).length > 0;
  const click = (card: BhCard) => {
    if (v.phase === "Bargain") return send({ Bargain: card });
    const options = playsOf(card);
    if (options.length === 1) send(options[0]);
    else setChosen(card);
  };
  const picked = chosen !== null && v.hand.some((h) => same(h, chosen)) ? chosen : null;
  const declarations = picked ? playsOf(picked) : [];
  const cleaning = mine && v.phase === "Cleaning";
  const lead = v.lead ? COLOR_NAME[v.lead] : null;
  const trump = v.trump ? COLOR_NAME[v.trump] : null;
  const doing = v.phase === "Cleaning" ? "fait son ménage" : v.phase === "Bargain" ? "choisit son objet" : "joue";

  return (
    <div className="bh">
      <table className="bh-players">
        <thead>
          <tr>
            <th>Joueur</th>
            <th>Objet chassé</th>
            <th>Aubaines</th>
            <th>Rebut</th>
            <th>Score</th>
          </tr>
        </thead>
        <tbody>
          {v.bargain.map((b, i) => (
            <tr key={i} className={v.turn === i ? "active" : undefined}>
              <td>
                {seatNames[i]}
                {v.dealer === i && !v.over ? " (donne)" : ""}
              </td>
              <td>{b.item ?? "?"}</td>
              <td>
                <span className="bh-pile">
                  {b.cards.map((c, k) => (
                    <Card key={k} card={c} small />
                  ))}
                </span>
              </td>
              <td>{v.junkSizes[i]}</td>
              <td>{v.scores[i]}</td>
            </tr>
          ))}
        </tbody>
      </table>

      {!v.over && v.phase !== "Bargain" && (
        <div className="bh-table felt">
          {v.trick.length > 0 ? (
            <TrickLine plays={v.trick} names={seatNames} />
          ) : v.lastTrick ? (
            <>
              <span className="bh-small">
                Dernier pli, pour {seatNames[v.lastTrick.winner]} ({v.lastTrick.kept} aux aubaines) :
              </span>
              <TrickLine plays={v.lastTrick.plays} names={seatNames} />
            </>
          ) : (
            <span className="bh-small">Aucun pli joué.</span>
          )}
          {v.phase === "Trick" && v.trick.length > 0 && (
            <span className="bh-small">
              {lead ? `Couleur demandée : ${lead}. ` : "Aucune couleur demandée. "}
              {trump ? `Atout : ${trump}. ` : "Pas d'atout déclaré. "}
              {v.winning !== null ? `${seatNames[v.winning]} gagne pour l'instant.` : ""}
            </span>
          )}
        </div>
      )}

      {mine && v.phase === "Bargain" && <p className="hint">Choisis l'objet que tu chasses : pose une carte de ta main.</p>}
      {mine && v.phase === "Trick" && picked && (
        <div className="bh-actions">
          <span>{cardName(picked)} :</span>
          {declarations.map((a, k) => (
            <button key={k} onClick={() => send(a)}>
              {optionLabel(a)}
            </button>
          ))}
          <button onClick={() => setChosen(null)}>Annuler</button>
        </div>
      )}
      {cleaning && (
        <div className="bh-actions">
          <span>
            Grand ménage{v.cleanPasses > 1 ? ` (${v.cleanPass} sur ${v.cleanPasses})` : ""} : vider un objet de ton rebut.
          </span>
          {v.cleanOptions.map((o) => (
            <button key={o.number} onClick={() => send({ Clean: o.number })}>
              Les {o.number} ({o.count}) : {o.trashed} à la poubelle
              {o.added > 0 ? `, ${o.added} aux aubaines` : ""}
            </button>
          ))}
          <button onClick={() => send("Skip")}>Passer</button>
        </div>
      )}

      {me !== null && (
        <div className="bh-hand">
          {v.hand.map((c, k) => (
            <Card
              key={`${cardName(c)}-${k}`}
              card={c}
              selected={picked !== null && same(picked, c)}
              dimmed={mine && (v.phase === "Trick" || v.phase === "Bargain") && !canPlay(c)}
              onClick={mine && canPlay(c) ? () => click(c) : undefined}
            />
          ))}
        </div>
      )}
      {me !== null && v.myJunk.length > 0 && (
        <p className="bh-small">
          Ton rebut ({v.myJunk.length}) : {v.myJunk.map(cardName).join(", ")}
        </p>
      )}

      {v.recent.length > 0 && (
        <ul className="bh-log" aria-label="Derniers grands ménages">
          {v.recent.map((c, k) => (
            <li key={k}>{cleanedText(c, seatNames)}</li>
          ))}
        </ul>
      )}

      {v.over ? (
        <p className="hint">
          {v.winners.length === 1
            ? `${seatNames[v.winners[0]]} gagne avec ${v.scores[v.winners[0]]} points.`
            : `Victoire partagée : ${v.winners.map((w) => seatNames[w]).join(", ")}.`}
        </p>
      ) : (
        <p className="hint">
          Manche {v.round + 1} sur {v.rounds}. {v.turn !== null && !mine ? `${seatNames[v.turn]} ${doing}. ` : ""}
          Pioche : {v.stock}, poubelle : {v.trash}.
        </p>
      )}
    </div>
  );
}
