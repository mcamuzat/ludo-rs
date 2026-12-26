import type { TroisCard } from "./types";

/** Name and effect of each card, as in games/trois/RULES.md. */
export const CARD_TEXTS: Record<TroisCard, { name: string; effect: string }> = {
  Brute: { name: "Brute", effect: "" },
  Rempart: { name: "Rempart", effect: "" },
  Elan: { name: "Élan", effect: "+1 ⚔ si ta précédente a 0 ou 1 ⚔" },
  Riposte: { name: "Riposte", effect: "Si l'attaque adverse ne passe pas, inflige 1 imparable" },
  Echo: { name: "Écho", effect: "Prend le ⚔ et le 🛡 de ta précédente" },
  Sangsue: { name: "Sangsue", effect: "Si son attaque passe, gagne 3 vies" },
  Poison: { name: "Poison", effect: "Inflige aussi 2 imparables" },
  Voleur: { name: "Voleur", effect: "Prend le ⚔ de la précédente adverse" },
  Pacte: { name: "Pacte", effect: "Tu perds 2 vies" },
  Patience: { name: "Patience", effect: "Ta prochaine carte a +3 ⚔" },
  Esquive: { name: "Esquive", effect: "Annule une attaque de 4 ou plus" },
  Sablier: { name: "Sablier", effect: "Peut être rejoué au tour suivant" },
};
