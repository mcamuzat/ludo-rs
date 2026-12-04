# Ducks in a Bucket — règles implémentées

Sources :

- **[R]** *Ducks in a Bucket*, James Ernest, Joe Kisenwether et John
  Kovalic (Crab Fragment Labs), règle de 2 pages, édition 2021. Le PDF
  (`DucksInABucket2021.pdf`) n'est pas copié dans ce dépôt.

Un point que la source ne tranche pas est marqué ❓.

## Matériel [R]

2 à 6 joueurs ; cinq dés blancs et un dé d'une autre couleur, le **Boss**.

## Une manche [R]

Chaque joueur joue une **manche personnelle** (inning), en commençant par
le détenteur du bouton puis dans l'ordre des sièges. Le bouton commence au
siège 0 et passe au siège suivant après chaque manche.

- On lance les six dés.
- **Promouvoir** : on place dans son seau soit **n'importe quel nombre de
  dés blancs égaux au Boss**, soit **un seul groupe** de dés blancs dont la
  somme égale le Boss ; jamais les deux à la fois. Exemples de la règle,
  repris par les tests : Boss 5 sur 2-3-5-5, on promeut 2+3, un 5 ou les
  deux 5, pas 2+3+5+5 ; Boss 2 sur 1-1-2, 1+1 ou le 2, pas les deux.
- Les dés du seau sont bloqués et ne sont plus relancés.
- Après une promotion, on peut **s'arrêter** (le seau est la main finale)
  ou **relancer** les dés blancs libres et le Boss.
- **Pas de promotion** (impossible ou refusée) : on jette un dé blanc libre
  de son choix, puis on relance les dés blancs libres restants et le Boss.
  Si l'on jette ainsi son dernier dé blanc, on perd son seau : main vide,
  zéro point (« goose egg »).
- On ne peut s'arrêter qu'après un lancer où l'on a promu au moins un dé.
- Promouvoir son dernier dé blanc libre termine la manche : plus rien à
  relancer (choix du site, la règle ne le dit pas).

## Mains [R]

- Ordre, du meilleur au pire : cinq identiques, carré, **suite** (cinq
  valeurs consécutives), full, brelan, deux paires, paire, rien. La suite
  bat le full.
- Les **2 sont des jokers** dans le seau (pas hors du seau) : chacun prend
  la valeur qui donne la meilleure main, y compris 2.
- Départage : les dés plus hauts gagnent (paire de 4 > paire de 3), puis
  les **kickers** les plus hauts ; un kicker vaut mieux que rien (3-3-2 bat
  3-3). Deux mains identiques : la meilleure est celle du joueur qui a joué
  le plus tôt dans la manche.

## Points [R]

À la fin de la manche, la meilleure main marque autant de points qu'il y a
de joueurs, la suivante un de moins, et ainsi de suite. Un seau perdu
marque 0 et ne prend pas de place dans ce classement (exemple de la règle :
5 joueurs, 5, 4, 3, 2 points et un 0).

## Fin [R]

La partie s'arrête quand chacun a eu le bouton le même nombre de fois :
une fois par défaut, option « tours » de 1 à 3. Le plus haut total gagne ;
❓ des totaux égaux sont une égalité.
