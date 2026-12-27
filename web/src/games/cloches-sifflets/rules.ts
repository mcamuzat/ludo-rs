// Short reminder shown at the table. The full rules and their source:
// games/cloches-sifflets/RULES.md (keep both in step).

export const CLOCHES_SIFFLETS_RULES = [
  "Chaque case contient une cloche ou un sifflet. But : remplir toute la grille.",
  "Les nombres d'une ligne donnent ses groupes de cloches, dans l'ordre : « 3 1 » veut dire trois cloches d'affilée, puis une seule. Les nombres d'une colonne donnent, de haut en bas, ses groupes de sifflets.",
  "Deux groupes ne se touchent jamais : au moins une case de l'autre symbole les sépare.",
  "Nombres verts : les groupes marqués correspondent (ils peuvent quand même être mal placés). Un clic dessus remplit les cases vides avec l'autre symbole. Nombres rouges : plus aucun placement n'est possible.",
  "Il y a une seule solution, et on peut toujours la trouver sans deviner, en regardant une ligne ou une colonne à la fois. L'indice remplit une case pour de bon.",
];
