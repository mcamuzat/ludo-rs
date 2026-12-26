# Renards menteurs

Casse-tête solo de déduction, d'après un puzzle en ligne nommé « Foxes ».

Sources :
- [C] Capture d'écran fournie par l'utilisateur (2026-12-26) : une grille 6×6,
  « Every burrow holds an owl or a fox », « Each number is what that animal
  says: "this many foxes live next to me" », « Foxes marked 1 of 16 ».
- [C2] Seconde capture (2026-12-26) : une autre grille 6×6 de 17 renards, un
  hibou donné, trois niveaux, « Owls tell the truth, foxes lie », et les boutons
  Undo, Hint, Clear et « Show the answer ».
- [D] Déduit de [C] : la première grille n'a aucune solution si tous disent vrai, et exactement une avec 16
  renards qui mentent et des hiboux qui disent vrai.
- [U] Choix du site.

## La grille

- Chaque terrier abrite un hibou ou un renard [C].
- Chaque animal annonce combien de renards vivent à côté de lui : en haut, en
  bas, à gauche, à droite. Les diagonales ne comptent pas, lui non plus [C].
- **Les hiboux disent toujours vrai ; les renards mentent toujours** : leur
  nombre est faux [C2] [D]. Un renard n'annonce jamais plus que son nombre de
  voisins [U].
- Le nombre total de renards est donné [C]. Il peut être nécessaire : sans lui,
  la grille de [C] a deux solutions.
- Une seule solution [C], compte tenu des terriers révélés au départ. Toute grille se résout sans deviner : il suffit de
  supposer un animal dans un terrier et d'en suivre les conséquences directes
  jusqu'à une contradiction [U].
- Tailles [U] : 5×5, 6×6 (comme [C]), 7×7. Entre 2/5 et la moitié des terriers
  abritent un renard.

## Niveaux

[C2] montre Easy, Medium et Hard sans dire ce qui les distingue ; ❓ les
définitions sont du site [U] :

- Facile : assez de terriers révélés pour ne jamais rien supposer.
- Moyen : un seul terrier révélé, et au plus une supposition par ligne de la
  grille (6 en 6×6).
- Difficile : rien de révélé, et davantage de suppositions.

## Jouer [U]

- On marque un terrier « renard » ou « hibou », on change ou on efface sa
  marque à volonté.
- L'écran signale une marque qui contredit les marques voisines (un hibou qui
  mentirait, un renard qui dirait vrai). Il ne compare pas à la solution.
- Gagné : tous les renards sont marqués, et eux seuls. Marquer les hiboux est
  facultatif.
- Indice [C2] : révèle un terrier pour de bon ; d'abord une marque fausse s'il y
  en a une, sinon le prochain terrier que l'on peut prouver [U].
- Effacer [C2] : retire toutes les marques, sauf les terriers révélés.
- Voir la réponse [C2] : termine la partie, perdue, et montre la solution.
