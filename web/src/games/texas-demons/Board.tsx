import { useState } from "react";
import type { BoardProps } from "../registry";
import { CardBack, Table } from "../pairs/cards";
import "./texas-demons.css";
import type { TdAction, TdView, Tile } from "./types";

const same = (a: Tile, b: Tile) => a[0] === b[0] && a[1] === b[1];
const isTrump = (t: Tile, trump: number) => t[0] === trump || t[1] === trump || (t[0] === 0 && t[1] === 0);

/** "6-5". */
export function tileName(t: Tile): string {
  return `${t[0]}-${t[1]}`;
}

export function Domino({
  tile,
  trump,
  small,
  dimmed,
  selected,
  onClick,
}: {
  tile: Tile;
  trump: number;
  small?: boolean;
  dimmed?: boolean;
  selected?: boolean;
  onClick?: () => void;
}) {
  // A trump shows its trump number on top.
  const [top, bottom] = tile[1] === trump && tile[0] !== trump ? [tile[1], tile[0]] : tile;
  const cls = `td-domino${isTrump(tile, trump) ? " trump" : ""}${tile[0] === tile[1] ? " demon" : ""}${
    small ? " small" : ""
  }${dimmed ? " dimmed" : ""}${selected ? " selected" : ""}`;
  const face = (
    <>
      <span>{top}</span>
      <span>{bottom}</span>
    </>
  );
  if (!onClick)
    return (
      <span className={cls} title={tileName(tile)}>
        {face}
      </span>
    );
  return (
    <button type="button" className={`${cls} playable`} aria-label={tileName(tile)} aria-pressed={selected ?? false} onClick={onClick}>
      {face}
    </button>
  );
}

function TrickView({ tiles, trump, seatNames }: { tiles: [number, Tile][]; trump: number; seatNames: string[] }) {
  return (
    <div className="td-trick">
      {tiles.map(([seat, tile], k) => (
        <figure key={k}>
          <Domino tile={tile} trump={trump} />
          <figcaption className="hint">{seatNames[seat]}</figcaption>
        </figure>
      ))}
    </div>
  );
}

export function TexasDemonsBoard({ view, legalActions, me, seatNames, submit }: BoardProps) {
  const v = view as TdView;
  const legal = legalActions as TdAction[];
  const [picked, setPicked] = useState<Tile[]>([]);
  const mine = me !== null && v.pending.includes(me);
  const four = v.players === 4;
  const sideName = (side: number) =>
    four ? `${seatNames[side]} et ${seatNames[side + 2]}` : seatNames[side];
  const play = (t: Tile) => legal.find((a) => typeof a === "object" && "Play" in a && same(a.Play.tile, t)) ?? null;

  const seats = v.handCounts.map((count, i) => (
    <section key={i} className={`pairs-seat${v.pending.includes(i) ? " active" : ""}`}>
      <h3>
        <span>{seatNames[i]}</span>
        <span>{four ? (i % 2 === 0 ? "équipe A" : "équipe B") : `${v.scores[i]} pts`}</span>
      </h3>
      {v.picker === i && <p className="hint">Picker</p>}
      {v.phase === "Pass" && <p className="hint">{v.passed[i] ? "a choisi" : "choisit deux tuiles…"}</p>}
      {v.bones.length > 0 && (
        <div className="td-bones" aria-label="piles">
          {v.bones[i].map((b, k) => {
            const action = b.up && i === me && mine && v.phase === "Play" ? play(b.up) : null;
            const swap =
              i === me && mine && legal.some((a) => typeof a === "object" && "Swap" in a && a.Swap.stack === k);
            return (
              <span key={k} className="td-stack">
                {b.faceDown && <span className="td-down" title="tuile cachée" />}
                {b.up ? (
                  <Domino
                    tile={b.up}
                    trump={v.trump}
                    small
                    dimmed={i === me && mine && v.phase === "Play" && !action}
                    onClick={
                      action ? () => submit(action) : swap ? () => submit({ Swap: { stack: k } }) : undefined
                    }
                  />
                ) : null}
              </span>
            );
          })}
        </div>
      )}
      {i !== me && <CardBack count={count} label="en main" />}
    </section>
  ));

  let hint: string | null = null;
  let controls = null;
  if (mine && v.phase === "Swap") {
    hint = "Tu peux retourner une pile coiffée d'un Démon (clique-la) pour le cacher sous sa tuile.";
    controls = (
      <button type="button" onClick={() => submit("Ready")}>
        Commencer
      </button>
    );
  } else if (mine && v.phase === "Pass") {
    hint = `Choisis deux tuiles à donner à ${me !== null ? seatNames[(me + 2) % 4] : ""}.`;
    controls = (
      <button
        type="button"
        disabled={picked.length !== 2}
        onClick={() => {
          submit({ Pass: { tiles: [picked[0], picked[1]] } });
          setPicked([]);
        }}
      >
        Donner
      </button>
    );
  } else if (mine && v.phase === "Lead") {
    hint = "Tu es le Picker : qui entame le premier pli ?";
    controls = (
      <div className="td-leaders">
        {seatNames.slice(0, v.players).map((name, s) => (
          <button key={s} type="button" onClick={() => submit({ Lead: { seat: s } })}>
            {name}
          </button>
        ))}
      </div>
    );
  } else if (mine && v.phase === "Play") {
    hint = v.trick.length === 0 ? "À toi d'entamer." : "À toi de jouer (fournis si tu peux).";
  } else if (v.phase === "Lead") {
    hint = `${seatNames[v.picker]} choisit qui entame.`;
  }

  const last = v.lastRound;
  const center = (
    <>
      <p className="pairs-round">
        {v.phase === "Over" ? "Partie terminée" : `Manche ${v.round} · atout `}
        {v.phase !== "Over" && <strong className="td-trump">{v.trump}</strong>}
      </p>
      <table className="td-score">
        <thead>
          <tr>
            <th />
            <th>Points</th>
            <th>Plis</th>
            <th>Démons</th>
          </tr>
        </thead>
        <tbody>
          {[0, 1].map((side) => (
            <tr key={side}>
              <th>{sideName(side)}</th>
              <td>{`${v.scores[side]} / ${v.target}`}</td>
              <td>{`${v.tricks[side]} / ${v.tooManyTricks}`}</td>
              <td className="td-demons">
                {v.demons[side].map((t, k) => (
                  <Domino key={k} tile={t} trump={v.trump} small />
                ))}
              </td>
            </tr>
          ))}
        </tbody>
      </table>
      {v.trick.length > 0 ? (
        <TrickView tiles={v.trick} trump={v.trump} seatNames={seatNames} />
      ) : v.lastTrick ? (
        <>
          <TrickView tiles={v.lastTrick.tiles} trump={v.trump} seatNames={seatNames} />
          <p className="hint">{`${seatNames[v.lastTrick.winner]} gagne le pli.`}</p>
        </>
      ) : null}
      {hint && <p className="hint">{hint}</p>}
      {controls}
      {me !== null && v.hand.length > 0 && (
        <div className="td-hand">
          {v.hand.map((t, k) => {
            if (v.phase === "Pass" && mine) {
              const sel = picked.some((p) => same(p, t));
              return (
                <Domino
                  key={k}
                  tile={t}
                  trump={v.trump}
                  selected={sel}
                  onClick={() => setPicked(sel ? picked.filter((p) => !same(p, t)) : [...picked, t].slice(-2))}
                />
              );
            }
            const action = mine && v.phase === "Play" ? play(t) : null;
            const received = v.received?.some((r) => same(r, t)) ?? false;
            return (
              <Domino
                key={k}
                tile={t}
                trump={v.trump}
                dimmed={mine && v.phase === "Play" && !action}
                selected={received && v.phase !== "Play"}
                onClick={action ? () => submit(action) : undefined}
              />
            );
          })}
        </div>
      )}
      {v.received && v.phase === "Lead" && (
        <p className="hint">{`Reçu de ton partenaire : ${v.received.map(tileName).join(" et ")}.`}</p>
      )}
      {last && (
        <p className="hint">
          {`Manche précédente : ${sideName(last.winner)} ${
            last.reason === "Demons" ? "capture cinq Démons" : "gagne, l'adversaire ayant pris trop de plis"
          } et marque ${last.points} pt${last.points > 1 ? "s" : ""}.`}
          {last.leftovers.length > 0 && ` Tuiles écartées : ${last.leftovers.map(tileName).join(", ")}.`}
          {last.fromHands.length > 0 && ` Démons pris dans les mains : ${last.fromHands.map(tileName).join(", ")}.`}
        </p>
      )}
    </>
  );

  return <Table seats={seats} first={me ?? 0} center={center} />;
}
