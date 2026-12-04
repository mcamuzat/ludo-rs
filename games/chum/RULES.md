# Chum — règles implémentées

Sources :

- **[R]** *CHUM — The Polyhedral Fishing Game*, Erik Charbonneau, © 2024,
  livret de 7 pages (« CHUM.pdf »). Le PDF n'est pas copié dans ce dépôt.
  Le site reprend la mécanique seulement, sans les illustrations.

Un point que la source ne tranche pas est marqué ❓.

## Matériel [R]

Un jeu de dés polyédriques par joueur. Le d6 est le **ver** ; les autres
sont les **poissons** : d4, d8, deux d10 (le « 0 » et le « 00 » valent
10 : les deux d10 se lisent de 1 à 10), d12, d20. La valeur d'un poisson
est sa **taille**. ❓ La règle ne fixe pas le nombre de joueurs : le site
propose 2 à 6.

## Mise en place [R]

Chacun lance ses six poissons : c'est son **étang**, propre à chacun.
Pas de relance. ❓ Le siège 0 commence (« à vous de choisir »).

## Un tour [R]

1. On désigne un poisson de son étang.
2. Avant de lancer, on peut **appâter** (chum) avec **un** poisson de son
   seau : il quitte la partie et sa taille s'ajoute au ver. ❓ Un seul par
   tour (« chum a fish » ; la limite tombe seulement dans la variante
   collaborative).
3. On lance le ver. Puissance d'appât = ver + appât. Le poisson est pris
   si la puissance atteint la moitié de sa taille, arrondie au supérieur
   (taille 11 : il faut 6).
4. Raté : le poisson s'échappe et quitte la partie.
5. Pris : on le **garde** dans son seau, ou on le **relâche** : il est
   relancé et revient dans l'étang.

Un seul poisson tenté par tour.

## Fin de la partie [R]

Dès qu'un joueur a vidé son étang, chacun des autres joue **un dernier
tour**, puis la partie s'arrête. ❓ Un joueur dont l'étang est vide
pendant ce dernier tour de table n'a rien à pêcher : son tour est perdu.

Le plus grand total des tailles du seau gagne. À égalité, celui qui a
vidé son étang le premier ; ❓ entre joueurs qui ne l'ont pas vidé,
égalité.

❓ Limite du site : la partie s'arrête après 40 tours par joueur (les
relâchés pourraient sinon durer indéfiniment).

## Hors du site

- La partie solo (viser un score, 30 par exemple) : un futur jeu solo
  possible.
- Les variantes à étang commun (compétitive, avec la pêche au harpon qui
  consiste à jeter le dé ; collaborative, avec les « gros » d10 00–90).

## IA

Recherche ISMCTS générique ; seules les relances à venir sont cachées
(nouvelle graine). Les simulations visent la meilleure prise espérée,
appâtent avec le plus petit poisson du seau quand cela paie, gardent un
poisson qui vaut au moins la moitié de son dé et relâchent les autres,
sauf en fin de partie.
