# Cloches et sifflets

Casse-tête solo proche du nonogramme, d'après le jeu en ligne « Bells &
Whistles ». Mécanique seulement : ni son nom, ni ses dessins, ni ses grilles
(celle de [C] ne sert qu'aux tests).

Sources :
- [C] Capture d'écran fournie par l'utilisateur (2026-12-27) : la grille
  « Classic Daily #555 » (9×9) et la page « How To Play ».
- [U] Choix du site.

## La grille

- Chaque case contient une cloche ou un sifflet [C].
- Les nombres d'une **ligne** donnent ses groupes de **cloches**, dans l'ordre :
  « 3 1 » veut dire trois cloches d'affilée, puis une seule [C].
- Les nombres d'une **colonne** donnent, de haut en bas, ses groupes de
  **sifflets** [C].
- Deux groupes d'une même ligne ou colonne ne se touchent jamais [C].
- Une ligne sans cloche ou une colonne sans sifflet affiche 0 [U].
- Une seule solution, que l'on trouve toujours sans deviner : il suffit de
  regarder une ligne ou une colonne à la fois et de garder ce qui est commun à
  toutes les façons d'y placer ses groupes [U].
- Tailles : trois, « Mini », « Classic » et « Large » [C]. Classic est en 9×9
  [C] ; ❓ les deux autres ne sont pas montrées : 6×6 et 12×12 [U].

## Jouer

- Un clic pose une cloche, un deuxième la change en sifflet, un troisième
  l'efface. Le clic droit va dans l'autre sens, et le coin de la grille
  échange les deux [C].
- Les nombres deviennent verts quand les groupes marqués leur correspondent.
  Un clic sur eux remplit alors les cases vides avec l'autre symbole [C]. Vert
  ne veut pas dire juste : les groupes peuvent être mal placés.
- Les nombres deviennent rouges quand plus aucun placement n'est possible avec
  les marques posées. L'écran ne compare jamais à la solution [U].
- Gagné : la grille est entièrement et correctement remplie [C].
- Indice [U] : remplit une case pour de bon ; d'abord une case fausse s'il y en
  a une, sinon une case qu'une seule ligne ou colonne suffit à prouver.
- Effacer (« Reset » [C]) : retire toutes les marques, sauf celles des indices.
- Voir la réponse [U] : termine la partie, perdue, et montre la solution.
