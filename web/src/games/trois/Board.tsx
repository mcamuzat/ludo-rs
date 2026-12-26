import type { ReactNode } from "react";
import type { BoardProps } from "../registry";
import { CARD_TEXTS } from "./cards";
import type { Face, Stats, TroisAction, TroisCard, TroisView } from "./types";
import "./trois.css";

interface CardProps {
  face: Face;
  /** Its values in play, when they may differ from the printed ones. */
  now?: Stats;
  small?: boolean;
  dimmed?: boolean;
  chosen?: boolean;
  onClick?: () => void;
}

function Value({ icon, label, printed, now }: { icon: string; label: string; printed: number; now?: number }) {
  const changed = now !== undefined && now !== printed;
  return (
    <span className={changed ? "changed" : undefined} aria-label={`${label} ${now ?? printed}`}>
      {icon} {now ?? printed}
    </span>
  );
}

function Card({ face, now, small, dimmed, chosen, onClick }: CardProps) {
  const { name, effect } = CARD_TEXTS[face.card];
  const classes = ["tr-card", small && "small", dimmed && "dimmed", chosen && "chosen", onClick && "playable"].filter(Boolean).join(" ");
  const body = (
    <>
      <strong>{name}</strong>
      <span className="tr-values">
        <Value icon="⚔" label="attaque" printed={face.attack} now={now?.attack} />
        <Value icon="🛡" label="bouclier" printed={face.shield} now={now?.shield} />
      </span>
      {!small && <small>{effect}</small>}
    </>
  );
  return onClick ? (
    <button type="button" className={classes} data-card={face.card} onClick={onClick}>
      {body}
    </button>
  ) : (
    <div className={classes} data-card={face.card} title={small ? effect : undefined}>
      {body}
    </div>
  );
}

function Back({ label }: { label: string }) {
  return (
    <div className="tr-card tr-back" role="img" aria-label={label}>
      ?
    </div>
  );
}

function Slot({ title, children }: { title: string; children: ReactNode }) {
  return (
    <figure className="tr-slot">
      <figcaption>{title}</figcaption>
      {children}
    </figure>
  );
}

function status(v: TroisView, names: string[], myTurn: boolean): string {
  const chooser = names[v.chooser];
  switch (v.phase) {
    case "Draft":
      return myTurn
        ? "Prends une des deux cartes visibles : l'autre ira à ton adversaire, et tu joueras en premier, face visible."
        : `${chooser} choisit une des deux cartes visibles.`;
    case "Opening":
      if (v.opened) return myTurn ? "Réponds à la carte posée." : `${names[1 - v.chooser]} répond.`;
      return myTurn ? "Joue ta première carte, face visible." : `${chooser} joue sa première carte, face visible.`;
    case "Round":
      return myTurn ? "Choisis une carte en secret." : "En attente du choix adverse.";
    default: {
      const end = v.duelWinner === null ? "Duel nul." : `${names[v.duelWinner]} gagne le duel.`;
      if (!v.over) return end;
      return v.winners.length === 1 ? `${end} ${names[v.winners[0]]} remporte le match !` : `${end} Le match est nul.`;
    }
  }
}

export function TroisBoard({ view, legalActions, me, seatNames, submit }: BoardProps) {
  const v = view as TroisView;
  const legal = legalActions as TroisAction[];
  const mine = me ?? 0;
  const theirs = 1 - mine;
  const myTurn = legal.length > 0;
  const send = (action: TroisAction | undefined) => (action ? () => submit(action) : undefined);
  const take = (card: TroisCard) => send(legal.find((a) => typeof a === "object" && "Take" in a && a.Take.card === card));
  const play = (card: TroisCard) => send(legal.find((a) => typeof a === "object" && "Play" in a && a.Play.card === card));
  const finished = v.phase === "Review" || v.over;
  const last = v.rounds[v.rounds.length - 1];

  const player = (seat: number) => (
    <div className="tr-player" data-seat={seat}>
      <strong>{seatNames[seat]}</strong>
      <span className="tr-lives" aria-label={`${v.lives[seat]} vies`}>
        ♥ {v.lives[seat]}
      </span>
      <span className="tr-wins">
        Duels : {v.wins[seat]} / {v.target}
      </span>
      {v.chooser === seat && <span className="pill">Choisisseur</span>}
    </div>
  );

  // The card each side has in play this round.
  const current = (seat: number) => {
    if (seat === v.chooser && v.opened) return <Card face={v.opened} />;
    if (seat === me && v.myChoice) {
      const held = v.hand.find((h) => h.face.card === v.myChoice);
      if (held) return <Card face={held.face} now={held.now} />;
    }
    if (v.played[seat]) return <Back label={`${seatNames[seat]} a choisi`} />;
    return <div className="tr-card tr-empty" />;
  };

  const deck = (seat: number) => (
    <div className="tr-row">
      {v.known[seat].map((face) => (
        <Card key={face.card} face={face} small dimmed={!finished && v.previous[seat]?.card === face.card && face.card !== "Sablier"} />
      ))}
      {Array.from({ length: v.secret[seat] }, (_, i) => (
        <div key={i} className="tr-card small tr-back" role="img" aria-label="Carte secrète">
          ?
        </div>
      ))}
    </div>
  );

  return (
    <div className="tr">
      {player(theirs)}
      {deck(theirs)}
      <div className="tr-table felt">
        <p className="hint">
          Duel {v.duel}
          {v.phase !== "Draft" && !finished && ` · tour ${v.round} / ${v.maxRounds}`}
        </p>
        {v.phase === "Draft" && (
          <div className="tr-row">
            {v.offer.map((face) => (
              <Card key={face.card} face={face} onClick={take(face.card)} />
            ))}
          </div>
        )}
        {(v.phase === "Opening" || v.phase === "Round") && (
          <div className="tr-row">
            {[mine, theirs].map((seat) => (
              <Slot key={seat} title={seatNames[seat]}>
                {current(seat)}
              </Slot>
            ))}
          </div>
        )}
        {last && (
          <div className="tr-last">
            <p className="hint">{finished ? "Dernier tour" : "Tour précédent"}</p>
            <div className="tr-row">
              {[mine, theirs].map((seat) => (
                <Slot key={seat} title={seatNames[seat]}>
                  <Card face={last.cards[seat]} now={last.stats[seat]} small />
                </Slot>
              ))}
            </div>
          </div>
        )}
        <p className="tr-status" role="status">
          {status(v, seatNames, myTurn)}
        </p>
        {v.phase === "Review" && legal.includes("Next") && (
          <button type="button" className="primary" onClick={send("Next")}>
            Duel suivant
          </button>
        )}
      </div>
      {me !== null && !finished ? (
        <div className="tr-row">
          {v.hand.map((h) => (
            <Card
              key={h.face.card}
              face={h.face}
              now={v.phase === "Draft" ? undefined : h.now}
              dimmed={!h.playable}
              chosen={v.myChoice === h.face.card}
              onClick={play(h.face.card)}
            />
          ))}
        </div>
      ) : (
        deck(mine)
      )}
      {player(mine)}
      {v.rounds.length > 0 && (
        <table className="tr-log">
          <caption>Tours du duel</caption>
          <thead>
            <tr>
              <th scope="col">Tour</th>
              <th scope="col">{seatNames[mine]}</th>
              <th scope="col">{seatNames[theirs]}</th>
              <th scope="col">Vies</th>
            </tr>
          </thead>
          <tbody>
            {v.rounds.map((r, i) => (
              <tr key={i}>
                <td>{i + 1}</td>
                {[mine, theirs].map((seat) => (
                  <td key={seat}>
                    {CARD_TEXTS[r.cards[seat].card].name} {r.stats[seat].attack}/{r.stats[seat].shield}
                  </td>
                ))}
                <td>
                  {r.lives[mine]} / {r.lives[theirs]}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </div>
  );
}
