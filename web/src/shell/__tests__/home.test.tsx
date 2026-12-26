import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, describe, expect, it } from "vitest";
import { setLang } from "../../i18n";
import type { GameMeta } from "../../engine/types";
import { RulesReminder } from "../RulesReminder";
import { Home } from "../Home";

function meta(id: string, name: string): GameMeta {
  return { id, name, minPlayers: 2, maxPlayers: 6, playerCounts: [2, 3, 4, 5, 6], hiddenInfo: true, sharedScreen: false, clock: false, options: [] };
}

const CATALOG = [
  meta("yavalath", "Yavalath"),
  meta("riichi", "Mahjong Riichi"),
  meta("pairs-continuous", "Jour de chance"),
  meta("pairs-zombie-life", "Zombie Life"),
  meta("pairs-auberge", "L'Auberge des Pirates"),
  meta("pairs-deadfall", "Deadfall"),
  meta("pairs-ghost-town", "Ghost Town"),
  meta("cards-president", "Président"),
  meta("pennywise", "Pennywise"),
  meta("monad", "Monad"),
  meta("trois", "Trois"),
  { ...meta("five-by-fifteen", "5×15"), minPlayers: 1, maxPlayers: 1, playerCounts: [1] },
];

function home(tab: "multi" | "solo" = "multi"): string {
  const noop = () => {};
  return renderToStaticMarkup(
    <Home
      tab={tab}
      onTab={noop}
      catalog={CATALOG}
      error={null}
      name="Ana"
      onName={noop}
      onPick={noop}
      onRiddles={noop}
      onJoin={noop}
      saved={null}
      onResume={noop}
      onAbandon={noop}
    />,
  );
}

describe("Home", () => {
  it("lists the games in alphabetical order and leaves Riichi out", () => {
    const html = home();
    expect(html).not.toContain("Mahjong Riichi");
    const names = [...html.matchAll(/<strong>([^<]+)<\/strong>/g)].map((m) => m[1].replace("&#x27;", "'"));
    expect(names).toEqual([
      "Yavalath",
      "Deadfall",
      "Ghost Town",
      "Jour de chance",
      "L'Auberge des Pirates",
      "Zombie Life",
      "Président",
      "Pennywise",
      "Monad",
      "Trois",
    ]);
  });

  it("keeps the solo games and the riddles for the Solo tab", () => {
    const html = home();
    expect(html).not.toContain("5×15");
    expect(html).not.toContain("Énigmes Cryptide");
    expect(html).toMatch(/aria-pressed="true"[^>]*>À plusieurs</);
    expect(html).toMatch(/aria-pressed="false"[^>]*>Solo</);
  });

  it("shelves the puzzles on the Solo tab, with the Cryptide riddles", () => {
    const html = home("solo");
    const names = [...html.matchAll(/<strong>([^<]+)<\/strong>/g)].map((m) => m[1]);
    expect(names).toEqual(["5×15", "Énigmes Cryptide"]);
    expect(html).toContain("Puzzles");
    expect(html).not.toContain("Contre un automate");
    expect(html).not.toContain("Yavalath");
    expect(html).toMatch(/aria-pressed="true"[^>]*>Solo</);
  });

  it("shows a rules reminder only when there are rules", () => {
    expect(renderToStaticMarkup(<RulesReminder rules={undefined} />)).toBe("");
    const html = renderToStaticMarkup(<RulesReminder rules={["Une règle.", "Une autre."]} />);
    expect(html).toContain("Rappel des règles");
    expect(html).toContain("<li>Une autre.</li>");
  });

  it("shelves the classic card games after the Pairs deck", () => {
    const html = home();
    expect(html).toContain("Cartes traditionnelles");
    expect(html.indexOf("Deck Pairs")).toBeLessThan(html.indexOf("Cartes traditionnelles"));
    expect(html.indexOf("Cartes traditionnelles")).toBeLessThan(html.indexOf("Président"));
  });

  it("shelves the coin games after the classic cards", () => {
    const html = home();
    expect(html.indexOf("Cartes traditionnelles")).toBeLessThan(html.indexOf("Jeux de pièces"));
    expect(html.indexOf("Jeux de pièces")).toBeLessThan(html.indexOf("Pennywise"));
  });

  it("shelves the trading games after the coin games", () => {
    const html = home();
    expect(html.indexOf("Jeux de pièces")).toBeLessThan(html.indexOf("Jeux d&#x27;échange"));
    expect(html.indexOf("Jeux d&#x27;échange")).toBeLessThan(html.indexOf("Monad"));
  });

  it("sorts by the French names in French", () => {
    const html = home();
    expect(html.indexOf("Deadfall")).toBeLessThan(html.indexOf("Jour de chance"));
  });
});

describe("Home in English", () => {
  afterEach(() => setLang("fr"));

  it("shows the home screen without French", () => {
    setLang("en");
    const html = home();
    expect(html).toContain("Join a game");
    expect(html).toContain("Continuous Pairs");
    expect(html).toContain("President");
    expect(html).toContain("Regent");
    expect(html).toContain("2–6 players");
    expect(html).toContain("Traditional cards");
    expect(home("solo")).toContain("Cryptid riddles");
    // Each language is named in itself: « Français » stays on the FR button.
    for (const tab of ["multi", "solo"] as const) {
      expect(home(tab).replace('title="Français"', "")).not.toMatch(/joueurs|Rejoindre|Chargement|Énigmes|[éèêàç]/);
    }
  });

  it("sorts by the English names", () => {
    setLang("en");
    const html = home();
    expect(html.indexOf("Continuous Pairs")).toBeLessThan(html.indexOf("Deadfall"));
    expect(html.indexOf("Ghost Town")).toBeLessThan(html.indexOf("Regent"));
  });

  it("offers both languages, the current one pressed", () => {
    setLang("en");
    const html = home();
    expect(html).toMatch(/aria-pressed="true"[^>]*>EN</);
    expect(html).toMatch(/aria-pressed="false"[^>]*>FR</);
  });
});
