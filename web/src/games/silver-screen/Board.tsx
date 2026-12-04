import { useState } from "react";
import type { BoardProps } from "../registry";
import type { Award, Event, Icon, Kind, Production, SilverAction, SilverView, Title } from "./types";
import "./silver-screen.css";

const KINDS: Record<Kind, string> = {
  Director: "Réalisateur",
  Star: "Vedette",
  Support: "Second rôle",
  Effects: "Effets spéciaux",
  Music: "Musique",
  Camera: "Caméra",
};

const ICONS: Record<Icon, string> = {
  Star: "★",
  Actor: "🎩",
  Effects: "✦",
  Music: "♪",
  Camera: "🎥",
};

const GENRES = { Gray: "", Red: "horreur", Blue: "drame", Green: "comédie" } as const;

export function awardName(a: Award): string {
  if (typeof a === "object") return `Meilleur film de la saison ${a.BestInSeason + 1}`;
  return {
    MostHistorical: "Le plus historique",
    BestHorror: "Meilleur film d'horreur",
    BestDrama: "Meilleur drame",
    BestComedy: "Meilleure comédie",
    WorstMovie: "Pire film",
    BestDirectors: "Meilleurs réalisateurs",
  }[a];
}

const awardPoints = (a: Award) => (typeof a === "object" || a === "MostHistorical" ? 5 : 10);

const titleLabel = (t: Title) => `${t.value}${t.plus ? "+" : ""} ${t.name}`;

function ProductionCard({
  card,
  p,
  chosen,
  onClick,
}: {
  card: number;
  p: Production;
  chosen?: boolean;
  onClick?: () => void;
}) {
  const cls = ["ss-card", p.color.toLowerCase(), chosen && "chosen"].filter(Boolean).join(" ");
  const label = `${KINDS[p.kind]} ${p.name}, ${p.value}${p.color !== "Gray" ? `, ${GENRES[p.color]}` : ""}`;
  const body = (
    <>
      <span className="ss-value">{p.value}</span>
      <span className="ss-kind">{KINDS[p.kind]}</span>
      <span className="ss-name">{p.name}</span>
    </>
  );
  return onClick ? (
    <button className={cls} aria-label={label} aria-pressed={chosen} onClick={onClick} data-card={card}>
      {body}
    </button>
  ) : (
    <span className={cls} role="img" aria-label={label} data-card={card}>
      {body}
    </span>
  );
}

function eventText(e: Event, v: SilverView, names: string[]): string {
  if ("Won" in e) {
    const { seat, bid, pot } = e.Won;
    return `${names[seat]} remporte l'enchère pour ${bid}${pot > 0 ? ` (${pot} reste au milieu)` : ""}.`;
  }
  if ("Made" in e) {
    const t = v.titles[e.Made.movie.title];
    return `${names[e.Made.seat]} tourne « ${t.name} » (${t.value}${t.plus ? "+" : ""})${e.Made.movie.chip ? ", avec un jeton jaune" : ""}.`;
  }
  if ("Picked" in e) return `${names[e.Picked.seat]} prend ${v.cards[e.Picked.card].name} à la fête.`;
  if ("Awarded" in e) return `${names[e.Awarded.seat]} reçoit le prix « ${awardName(e.Awarded.award)} ».`;
  return `Fin de la saison ${e.SeasonOver.season + 1}.`;
}

/** What makes two production cards interchangeable in a movie. */
const signature = (p: Production) => `${p.kind}/${p.color}/${p.value}`;

const sameSignatures = (a: number[], b: number[], cards: Production[]) => {
  const sa = a.map((c) => signature(cards[c])).sort();
  const sb = b.map((c) => signature(cards[c])).sort();
  return sa.length === sb.length && sa.every((x, i) => x === sb[i]);
};

export function SilverScreenBoard({ view, legalActions, me, seatNames, submit }: BoardProps) {
  const v = view as SilverView;
  const legal = legalActions as SilverAction[];
  const [chosen, setChosen] = useState<number[]>([]);
  const [amount, setAmount] = useState<number | null>(null);
  const mine = me !== null && legal.length > 0;
  const phase = v.phase;
  const hand = me !== null ? v.seats[me].hand : [];
  const picked = chosen.filter((c) => hand.includes(c));
  const send = (a: SilverAction) => {
    setChosen([]);
    setAmount(null);
    submit(a);
  };

  // Bidding: the amounts on offer.
  const bids = legal.flatMap((a) => (typeof a === "object" && "Bid" in a ? [a.Bid] : []));
  const minBid = bids.length > 0 ? Math.min(...bids) : 0;
  const maxBid = bids.length > 0 ? Math.max(...bids) : 0;
  const bid = Math.min(Math.max(amount ?? minBid, minBid), maxBid);

  // Movie: the titles the chosen cards may take (the engine lists them).
  const makes = legal.flatMap((a) => (typeof a === "object" && "Make" in a ? [a.Make] : []));
  const titlesForChoice =
    picked.length > 0
      ? [...new Set(makes.filter((m) => sameSignatures(m.cards, picked, v.cards)).map((m) => m.title))]
      : [];
  const inMovie = typeof phase === "object" && "Movie" in phase && mine;
  const toggle = (c: number) => setChosen(picked.includes(c) ? picked.filter((x) => x !== c) : [...picked, c]);

  const turnName = (() => {
    if (typeof phase !== "object") return null;
    if ("Auction" in phase) return phase.Auction.toAct;
    if ("Movie" in phase) return phase.Movie.seat;
    return phase.Party.order[phase.Party.at];
  })();

  return (
    <div className="ss">
      <p className="hint">
        {v.over
          ? "Partie terminée."
          : `Saison ${v.season + 1} sur ${v.seasons} — caméra : ${seatNames[v.camera]} — au milieu : ${v.pot} — reste ${v.decks[v.season]} carte${v.decks[v.season] > 1 ? "s" : ""} à vendre.`}
      </p>

      {typeof phase === "object" && "Auction" in phase && (
        <div className="ss-zone felt">
          <h4>
            Enchère {phase.Auction.opened ? `: ${phase.Auction.bid} par ${seatNames[phase.Auction.leader]}` : "(ouverture)"}
          </h4>
          <div className="ss-row">
            {phase.Auction.lot.map((c) => (
              <ProductionCard key={c} card={c} p={v.cards[c]} />
            ))}
          </div>
          <span className="ss-small">
            Encore en lice :{" "}
            {phase.Auction.bidding
              .map((b, i) => (b ? seatNames[i] : null))
              .filter(Boolean)
              .join(", ")}
          </span>
          {mine && bids.length > 0 && (
            <div className="ss-actions">
              <input
                type="number"
                min={minBid}
                max={maxBid}
                value={bid}
                aria-label="Montant"
                onChange={(e) => setAmount(Number(e.target.value))}
              />
              <button onClick={() => send({ Bid: bid })}>
                {phase.Auction.opened ? `Monter à ${bid}` : `Ouvrir à ${bid}`}
              </button>
              {legal.includes("Pass") && <button onClick={() => send("Pass")}>Passer</button>}
            </div>
          )}
          {mine && bids.length === 0 && legal.includes("Pass") && (
            <div className="ss-actions">
              <button onClick={() => send("Pass")}>Passer (pas assez d'argent)</button>
            </div>
          )}
        </div>
      )}

      {typeof phase === "object" && "Party" in phase && (
        <div className="ss-zone felt">
          <h4>La fête : chacun prend une carte</h4>
          <div className="ss-row">
            {v.parties[v.season].map((c) => (
              <ProductionCard
                key={c}
                card={c}
                p={v.cards[c]}
                onClick={mine ? () => send({ Pick: c }) : undefined}
              />
            ))}
          </div>
          <span className="ss-small">Ordre : {phase.Party.order.map((s) => seatNames[s]).join(", ")}</span>
        </div>
      )}

      {inMovie && (
        <div className="ss-zone">
          <h4>Tourner un film ? Choisis ses cartes</h4>
          <div className="ss-row">
            {hand.map((c) => (
              <ProductionCard key={c} card={c} p={v.cards[c]} chosen={picked.includes(c)} onClick={() => toggle(c)} />
            ))}
          </div>
          <div className="ss-actions">
            {titlesForChoice.map((t) => (
              <button key={t} onClick={() => send({ Make: { cards: [...picked].sort((a, b) => a - b), title: t } })}>
                Tourner « {v.titles[t].name} » ({v.titles[t].value}
                {v.titles[t].plus ? "+" : ""})
              </button>
            ))}
            {picked.length > 0 && titlesForChoice.length === 0 && (
              <span className="ss-small">
                Pas un film : 3 cartes au moins, un seul réalisateur, une couleur, deux vedettes au plus, une carte de
                chaque autre sorte, et un titre libre à cette valeur ou en dessous.
              </span>
            )}
            <button onClick={() => send("Skip")}>Pas de film</button>
          </div>
        </div>
      )}

      <table className="ss-seats">
        <thead>
          <tr>
            <th>Studio</th>
            <th>Films</th>
            <th>Main</th>
            <th>Points</th>
          </tr>
        </thead>
        <tbody>
          {v.seats.map((s, i) => (
            <tr key={i} className={turnName === i ? "active" : undefined}>
              <td>
                {seatNames[i]}
                {v.camera === i && !v.over ? " 🎥" : ""}
                {s.money !== null && <div className="ss-small">Argent : {s.money}</div>}
                {s.awards.map((a, k) => (
                  <div key={k} className="ss-award">
                    🏆 {awardName(a)} ({awardPoints(a)})
                  </div>
                ))}
              </td>
              <td>
                {s.movies.map((m, k) => {
                  const t = v.titles[m.title];
                  return (
                    <div key={k} className={`ss-movie ${m.color.toLowerCase()}`}>
                      <b>{titleLabel(t)}</b>
                      {m.chip && <span title="jeton jaune"> ●</span>}
                      <span className="ss-small"> {m.cards.map((c) => v.cards[c].name).join(", ")}</span>
                    </div>
                  );
                })}
              </td>
              <td>
                {i === me && inMovie ? (
                  <span className="ss-small">ci-dessus</span>
                ) : (
                  <div className="ss-row">
                    {s.hand.map((c) => (
                      <ProductionCard key={c} card={c} p={v.cards[c]} />
                    ))}
                  </div>
                )}
              </td>
              <td>{s.score !== null ? s.score : `${s.publicPoints} + argent`}</td>
            </tr>
          ))}
        </tbody>
      </table>

      {v.recent.length > 0 && (
        <ul className="ss-log" aria-label="Derniers événements">
          {v.recent.map((e, k) => (
            <li key={k}>{eventText(e, v, seatNames)}</li>
          ))}
        </ul>
      )}

      {v.over ? (
        <p className="hint">
          {v.winners.length === 1
            ? `${seatNames[v.winners[0]]} gagne avec ${v.seats[v.winners[0]].score} points.`
            : `Égalité entre ${v.winners.map((w) => seatNames[w]).join(" et ")}.`}
        </p>
      ) : (
        turnName !== null && !mine && <p className="hint">{seatNames[turnName]} joue.</p>
      )}

      <details className="ss-titles">
        <summary>Titres de films</summary>
        <ul>
          {v.titles.map((t, k) => (
            <li key={k} className={v.titlesTaken[k] ? "taken" : undefined}>
              {titleLabel(t)} <span className="ss-icons">{t.icons.map((i) => ICONS[i]).join(" ")}</span>
            </li>
          ))}
        </ul>
      </details>
    </div>
  );
}
