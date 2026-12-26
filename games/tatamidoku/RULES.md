# Tatamidoku

Casse-tête solo de chiffres, sur une grille couverte de tatamis.

Sources :
- [D] Règles du projet `dingram/tatamidoku` (résumé dans son README), par
  l'intermédiaire de [P].
- [P] Version web précédente de l'utilisateur (page « Tatamidoku » et son
  générateur), qu'il a demandé d'ajouter au site (2026-12-26). Le moteur est
  réécrit d'après les règles, pas traduit.
- [U] Choix du site.

## La grille [D]

- Elle est couverte de tatamis d'une case de large, couchés ou debout, tous de
  la même longueur **n** (3, 4 ou 5).
- Chaque tatami contient une fois chaque chiffre de 1 à n.
- Chaque ligne et chaque colonne contient chaque chiffre le même nombre de fois :
  2 ou 3, selon la taille (le côté divisé par n).
- Deux cases voisines ne portent jamais le même chiffre ; en diagonale, c'est
  permis.
- Tailles [P] : 6×6 et 9×9 (tatamis de 3), 8×8 et 12×12 (de 4), 10×10 et 15×15
  (de 5).
- Une seule solution [P].

## Niveaux

- Facile [P] : les déductions simples suffisent, un tatami auquel il manque un
  chiffre, ou une ligne ou une colonne dont toutes les cases vides prennent le
  même.
- Normal : on ne suppose jamais [U]. Il faut aussi croiser les voisins, les
  tatamis et les lignes pour voir qu'une case n'accepte qu'un chiffre, ou qu'un
  chiffre n'a plus que ces places.
- Difficile : ces déductions ne suffisent pas, il faut supposer [U] ; ni indice
  ni « Annuler » [P] (on peut toujours effacer ou changer un chiffre).

## Jouer

- On écrit, change ou efface un chiffre à volonté, sauf les chiffres donnés [P].
- L'écran signale les chiffres qui enfreignent une règle entre eux [P] ; il ne
  compare pas à la solution.
- Indice : écrit un chiffre pour de bon. D'abord à la place d'un chiffre faux
  s'il y en a un [U], sinon le plus facile à trouver.
- Effacer tout [U] : garde les chiffres donnés et ceux des indices.
- Gagné : la grille est pleine et respecte les règles.
- Voir la solution [P] : termine la partie, perdue [U].
