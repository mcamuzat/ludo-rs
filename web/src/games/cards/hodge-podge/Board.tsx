import { useState } from "react";
import type { BoardProps } from "../../registry";
import type { Suit } from "../types";
import "../cards.css";
import "./hodge-podge.css";
import type { HpAction, HpCard, HpEvent, HpPhase, HpPlay, HpView, MatchPoint } from "./types";

const SUITS: Suit[] = ["Spades", "Hearts", "Diamonds", "Clubs"];
const SYMBOL: Record<Suit, string> = { Spades: "♠", Hearts: "♥", Diamonds: "♦", Clubs: "♣" };
const SUIT_NAME: Record<Suit, string> = { Spades: "pique", Hearts: "cœur", Diamonds: "carreau", Clubs: "trèfle" };
const red = (s: Suit) => s === "Hearts" || s === "Diamonds";

/** "7♥", "Ringer ♠", "All-Star". */
export function cardName(c: HpCard): string {
  if (c.kind === "AllStar") return "All-Star";
  if (c.kind === "Ringer") return `Ringer ${SYMBOL[c.suit]}`;
  return `${c.rank}${SYMBOL[c.suit]}`;
}

function playName(p: HpPlay): string {
  return p.card.kind === "Number" ? cardName(p.card) : `${cardName(p.card)} (${p.rank}${SYMBOL[p.suit]})`;
}

const same = (a: HpCard, b: HpCard) => JSON.stringify(a) === JSON.stringify(b);

function Card({
  card,
  small,
  selected,
  dimmed,
  onClick,
}: {
  card: HpCard;
  small?: boolean;
  selected?: boolean;
  dimmed?: boolean;
  onClick?: () => void;
}) {
  const isRed = card.kind !== "AllStar" && red(card.suit);
  const cls = ["playing-card", isRed && "red", card.kind === "AllStar" && "joker", small && "small",
    selected && "selected", dimmed && "dimmed", onClick && "playable"].filter(Boolean).join(" ");
  const face =
    card.kind === "AllStar" ? (
      <span>All-Star</span>
    ) : (
      <>
        <span>{card.kind === "Ringer" ? "0/14" : card.rank}</span>
        <span className="suit">{SYMBOL[card.suit]}</span>
      </>
    );
  return onClick ? (
    <button className={cls} aria-label={cardName(card)} onClick={onClick}>
      {face}
    </button>
  ) : (
    <span className={cls} role="img" aria-label={cardName(card)}>
      {face}
    </span>
  );
}

function eventText(e: HpEvent, names: string[]): string {
  if (e === "Passed") return "Les partenaires se sont passé une carte.";
  if ("Benched" in e) return `${names[e.Benched.seat]} pose ${cardName(e.Benched.card)} sur le banc.`;
  if ("Trick" in e) {
    const plays = e.Trick.plays.map((p) => `${names[p.seat]} ${playName(p)}`).join(", ");
    const r = e.Trick.resolution;
    const end =
      "Hit" in r
        ? `${names[r.Hit.seat]} est touché.`
        : "Block" in r
          ? `${names[r.Block.seats[1]]} bloque pour ${names[r.Block.seats[0]]}.`
          : `${names[r.Catch.catcher]} attrape ${names[r.Catch.caught]} !`;
    return `${plays} : ${end}`;
  }
  if ("SentToBench" in e) return `${names[e.SentToBench.seat]} envoie ${cardName(e.SentToBench.card)} au banc.`;
  if ("LedBy" in e) return `${names[e.LedBy.seat]} mènera.`;
  if ("Retrieved" in e) return `${names[e.Retrieved.seat]} reprend ${cardName(e.Retrieved.card)} du banc.`;
  if ("TimeoutCalled" in e) return `${names[e.TimeoutCalled.seat]} demande un temps mort.`;
  if ("Took" in e) return `${names[e.Took.seat]} prend ${cardName(e.Took.card)} sur le banc.`;
  if ("Revealed" in e) return `${names[e.Revealed.seat]} avait posé ${cardName(e.Revealed.card)}.`;
  return `${names[e.RoundLost.seat]} ne peut pas jouer : son équipe perd la manche.`;
}

function teamName(team: number, names: string[]): string {
  return `${names[team]} et ${names[team + 2]}`;
}

function matchText(m: MatchPoint, names: string[]): string {
  if (m === "Nobody") return "Point de match : personne.";
  if (m === "SuddenDeath") return "Mort subite : la prochaine manche décide.";
  return `Point de match : ${teamName(m.Team, names)}.`;
}

function prompt(phase: HpPhase, me: number | null, v: HpView, names: string[]): string {
  const waiting = v.decided.map((d, i) => (!d ? names[i] : null)).filter(Boolean).join(", ");
  if (phase === "SetupBench")
    return me !== null && !v.decided[me] ? "Choisis une carte pour le banc de ton équipe." : `On attend : ${waiting}.`;
  if (phase === "SetupPass")
    return me !== null && !v.decided[me] ? "Choisis une carte à passer à ton partenaire." : `On attend : ${waiting}.`;
  if (phase === "Lead") return me === v.turn ? "Mène le pli (ou demande un temps mort)." : `${names[v.turn]} mène.`;
  if (phase === "Follow")
    return me === v.turn ? "Joue une couleur qui n'est pas encore dans le pli." : `${names[v.turn]} joue.`;
  if (phase === "Over") return "";
  if ("SendToBench" in phase)
    return me === phase.SendToBench.seat
      ? "Envoie au banc la plus petite carte d'une couleur."
      : `${names[phase.SendToBench.seat]} envoie une carte au banc.`;
  if ("Block" in phase)
    return me === phase.Block.chooser ? "Qui mène le pli suivant ?" : `${names[phase.Block.chooser]} choisit qui mène.`;
  if ("Catch" in phase)
    return me === phase.Catch.catcher
      ? "Reprends une carte de ton banc pour toi ou ton partenaire."
      : `${names[phase.Catch.catcher]} peut reprendre une carte du banc.`;
  if ("TimeoutPlace" in phase)
    return me !== null && !v.decided[me]
      ? "Temps mort : pose une carte face cachée sur ton banc pour l'échanger, ou garde ta main."
      : `Temps mort. On attend : ${waiting}.`;
  return me === phase.TimeoutPick.queue[0]
    ? "Prends une carte face visible de ton banc."
    : `${names[phase.TimeoutPick.queue[0]]} prend une carte du banc.`;
}

export function HodgePodgeBoard({ view, legalActions, me, seatNames, submit }: BoardProps) {
  const v = view as HpView;
  const legal = legalActions as HpAction[];
  const [special, setSpecial] = useState<HpCard | null>(null);
  const [rank, setRank] = useState(7);
  const send = (a: HpAction) => {
    setSpecial(null);
    submit(a);
  };
  const actionFor = (card: HpCard): HpAction | null =>
    legal.find(
      (a) =>
        typeof a === "object" &&
        !("Play" in a) &&
        !("Retrieve" in a) &&
        !("LeadBy" in a) &&
        !("Take" in a) &&
        same(Object.values(a)[0].card, card),
    ) ?? null;
  const playsOf = (card: HpCard) =>
    legal.flatMap((a) => (typeof a === "object" && "Play" in a && same(a.Play.card, card) ? [a.Play] : []));
  const clickHand = (card: HpCard): (() => void) | undefined => {
    const direct = actionFor(card);
    if (direct) return () => send(direct);
    const plays = playsOf(card);
    if (plays.length === 1) return () => send({ Play: plays[0] });
    if (plays.length > 1) return () => setSpecial(card);
    return undefined;
  };
  const specialPlays = special ? playsOf(special) : [];
  const allStarSuits = SUITS.filter((s) => specialPlays.some((p) => p.suit === s));
  const myTeam = me === null ? null : me % 2;
  const takeFromBench = (team: number, card: HpCard): (() => void) | undefined => {
    if (team !== myTeam) return undefined;
    const take = legal.find((a) => typeof a === "object" && "Take" in a && same(a.Take.card, card));
    return take ? () => send(take) : undefined;
  };
  const retrieves = legal.flatMap((a) => (typeof a === "object" && "Retrieve" in a ? [a.Retrieve] : []));
  const leadBys = legal.flatMap((a) => (typeof a === "object" && "LeadBy" in a ? [a.LeadBy.seat] : []));

  return (
    <div className="hp">
      <p className="hint">
        {matchText(v.matchPoint, seatNames)} Manche {v.round + 1}.
      </p>
      <div className="hp-benches">
        {[0, 1].map((team) => (
          <div key={team} className="hp-bench">
            <h4>
              Banc de {teamName(team, seatNames)}
              {v.timeouts[team] ? " · temps mort disponible" : ""}
            </h4>
            <div className="hp-row">
              {v.benches[team].map((card, k) => (
                <Card key={k} card={card} small onClick={takeFromBench(team, card)} />
              ))}
              {[team, team + 2]
                .filter((s) => v.faceDown[s])
                .map((s) => (
                  <span key={s} className="playing-card small hp-back" role="img" aria-label="Carte face cachée" />
                ))}
              {v.benches[team].length === 0 && "—"}
            </div>
          </div>
        ))}
      </div>
      <div className="hp-table felt">
        {[0, 1, 2, 3].map((seat) => {
          const play = v.trick.find((p) => p.seat === seat);
          return (
            <div key={seat} className={`hp-seat${!v.over && v.turn === seat ? " active" : ""}`}>
              <span className="hp-name">
                {seatNames[seat]} ({v.handSizes[seat]})
              </span>
              {play ? (
                <span className="hp-played">
                  <Card card={play.card} />
                  {play.card.kind !== "Number" && (
                    <span className="hp-as">
                      {play.rank}
                      {SYMBOL[play.suit]}
                    </span>
                  )}
                </span>
              ) : (
                <span className="playing-card hp-empty" aria-hidden="true" />
              )}
            </div>
          );
        })}
      </div>
      {!v.over && <p className="hint">{prompt(v.phase, me, v, seatNames)}</p>}
      {me !== null && (
        <div className="hp-hand">
          {v.hand.map((card, k) => {
            const click = clickHand(card);
            return (
              <Card
                key={k}
                card={card}
                selected={special !== null && same(special, card)}
                dimmed={!click && legal.length > 0}
                onClick={click}
              />
            );
          })}
        </div>
      )}
      {v.myChoice && <p className="hint">Ton choix : {cardName(v.myChoice)}.</p>}
      {v.received && <p className="hint">Ton partenaire t'a passé {cardName(v.received)}.</p>}
      {special?.kind === "Ringer" && (
        <div className="hp-actions">
          {specialPlays.map((p) => (
            <button key={p.rank} onClick={() => send({ Play: p })}>
              Jouer la Ringer comme {p.rank}
            </button>
          ))}
        </div>
      )}
      {special?.kind === "AllStar" && (
        <div className="hp-actions">
          <label>
            Valeur{" "}
            <select value={rank} onChange={(e) => setRank(Number(e.target.value))}>
              {Array.from({ length: 13 }, (_, i) => i + 1).map((r) => (
                <option key={r} value={r}>
                  {r}
                </option>
              ))}
            </select>
          </label>
          {allStarSuits.map((suit) => (
            <button key={suit} onClick={() => send({ Play: { card: special, suit, rank } })}>
              {rank} de {SUIT_NAME[suit]}
            </button>
          ))}
        </div>
      )}
      <div className="hp-actions">
        {legal.includes("Timeout") && <button onClick={() => send("Timeout")}>Temps mort</button>}
        {legal.includes("Keep") && <button onClick={() => send("Keep")}>Garder ma main</button>}
        {leadBys.map((seat) => (
          <button key={seat} onClick={() => send({ LeadBy: { seat } })}>
            {seatNames[seat]} mène
          </button>
        ))}
        {retrieves.map((r, k) => (
          <button key={k} onClick={() => send({ Retrieve: r })}>
            {cardName(r.card)} pour {seatNames[r.to]}
          </button>
        ))}
        {legal.includes("NoRetrieve") && <button onClick={() => send("NoRetrieve")}>Ne rien reprendre</button>}
      </div>
      {v.recent.length > 0 && (
        <ul className="hp-log" aria-label="Derniers événements">
          {v.recent.map((e, k) => (
            <li key={k}>{eventText(e, seatNames)}</li>
          ))}
        </ul>
      )}
      {v.over && (
        <p className="hint">
          {seatNames[v.winners[0]]} et {seatNames[v.winners[1]]} gagnent le championnat !
        </p>
      )}
    </div>
  );
}
