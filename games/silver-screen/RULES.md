# Silver Screen — règles implémentées

Sources :

- **[R]** Reiner Knizia, *Silver Screen*, règle anglaise de Cambridge Games
  Factory (2012, 8 pages, « CGF_SS-rules-120805.pdf »). Le jeu n'est
  jamais sorti. Le PDF n'est pas copié dans ce dépôt.
- **[P]** Planches de cartes du même éditeur (« CGF_SS-cards-120805 »,
  105 pages) : valeur, sorte, couleur et nom de chaque carte de
  production ; valeur et icônes des titres ; points des prix. Le site ne
  reprend aucune illustration.

Un point que la source ne tranche pas est marqué ❓.

## Matériel [R][P]

- **68 cartes de production** (`src/cards.rs`) : 16 réalisateurs (4, 4,
  3 ×4, 2 ×6, 1 ×4) et 7 vedettes (0, 1, 1, 2, 2, 3, 3), grises ; pour
  chaque couleur — rouge (horreur), bleu (drame), vert (comédie) — 6
  seconds rôles (1, 1, 2, 2, 3, 3) et une carte 1, 2, 3 d'effets
  spéciaux, de musique et de caméra.
- **24 titres de films**, de 1 à 18 ; 4 à 9 existent en double, la
  version « + » battant l'autre. ❓ La règle dit d'en étaler 25, le
  matériel en compte 24.
- **Prix** : meilleur film des saisons 1, 2 et 3 (5 points chacun), le
  plus historique (5), meilleur film d'horreur, meilleur drame, meilleure
  comédie, pire film, meilleurs réalisateurs (10 chacun).
- **16 jetons jaunes** (2 points). ❓ Une fois épuisés, un film n'en
  rapporte plus.
- Argent : 12 par joueur (six 1 et trois 2) ; on fait la monnaie
  librement, donc le site compte des entiers.

2 à 4 joueurs.

## Mise en place [R]

Les 68 cartes sont mélangées en 4 paquets de saison de 17. On retourne
autant de cartes que de joueurs du dessus de chaque paquet : ce sont les
cartes de la fête de cette saison, visibles dès le début. ❓ La caméra
va d'abord au siège 0 (la règle : « qui a vu un film le plus
récemment »).

## Enchères [R]

Celui qui a la caméra retourne 3 cartes du paquet de la saison (toutes
s'il en reste moins) et ouvre l'enchère, à 0 ou plus. Dans le sens
horaire, chacun monte ou passe ; qui passe sort de l'enchère et reprend
sa mise. Quand il ne reste qu'un enchérisseur, il paie sa mise au milieu,
qui est partagé également entre tous les autres joueurs ; le reste de la
division reste au milieu pour le partage suivant (à 2 joueurs, tout va
à l'adversaire). On ne mise pas plus que son argent.

Le gagnant prend les 3 cartes et la caméra, puis peut tourner **un**
film. La caméra ouvre l'enchère suivante.

## Tourner un film [R]

- au moins 3 cartes ; exactement un réalisateur ; au plus 2 vedettes ;
  au plus un second rôle, un effet spécial, une musique, une caméra ;
- au moins une carte de couleur, et toutes de la même couleur.

Le titre est celui de la **somme** des cartes. S'il y en a deux libres
à cette valeur, on choisit. S'il n'y en a aucun, on prend le titre libre
de la valeur juste en dessous (le « + » s'il y en a deux). Sans titre
libre en dessous, pas de film.

**Jeton jaune** si les cartes du film fournissent toutes les icônes du
titre. ❓ Deux titres montrent deux chapeaux (second rôle) alors qu'un
film n'a qu'un second rôle : le site lit le chapeau comme « un acteur »
(vedette ou second rôle) qui ne sert pas déjà à une icône d'étoile.
❓ Aucune icône n'est lisible sur *The Thief of Bagdad* (18) : il
rapporte toujours un jeton.

Le site fait choisir ses cartes au joueur ; l'IA et la liste des coups
regardent comme identiques deux cartes de même sorte, couleur et valeur.

## La fête [R]

Quand le paquet de la saison est vide, chacun prend une carte de la
fête, puis peut tourner un film. Ordre : le plus de vedettes et de
seconds rôles dans ses films, puis le meilleur film ; celui qui a la
caméra gagne toutes les égalités. ❓ Les autres égalités suivent le sens
horaire depuis la caméra ; l'ordre est fixé au début de la fête.

## Prix [R]

Après la fête des saisons 1 à 3 : **meilleur film** (le plus haut titre,
films des saisons passées compris). Après la 4e :

- horreur / drame / comédie : le plus haut titre parmi les films de
  cette couleur ;
- pire film : le plus bas titre ;
- meilleurs réalisateurs : la plus forte somme des réalisateurs de ses
  films ; à égalité, le meilleur film ;
- le plus historique : le plus de jetons jaunes ; à égalité, le premier
  dans le sens horaire depuis la caméra (❓ elle comprise). ❓ Pas de prix
  sans aucun jeton.

Un prix sans candidat n'est pas donné. Seule la valeur du titre compte.

## Fin [R]

Score : valeur des titres, argent, prix, 2 par jeton. Les cartes de
production restées en main ne valent rien. À égalité, le meilleur film ;
sinon égalité.

## Ce que voit chacun (site)

- [R] L'argent est secret : chacun ne voit que le sien (tous à la fin).
  Il découle pourtant des enchères publiques ; l'IA, elle, le connaît.
- Les cartes en main se gagnent face visible : elles sont publiques.
- Cachés : l'ordre et le contenu des paquets de saison.

## IA

ISMCTS générique. La recherche n'envisage que quelques enchères (+1, +2,
+3, +5, ou passer ; ouverture 0, 1, 2, 3, 5) et, pour un film, « pas de
film » plus les 8 meilleurs (titre, jeton, moins de cartes) tant que la
main a 8 cartes ou moins, sinon le film de plus forte somme de chaque
couleur. Les simulations s'arrêtent à la fin de la saison et comparent
les scores, plus une part de la valeur des mains.
