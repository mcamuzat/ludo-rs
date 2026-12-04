# Madcap — règles implémentées

Sources :

- **[R]** *Madcap*, Steve et Will Erickson, règle anglaise de 2 pages,
  © 2015 Néstor Romeral Andrés, Steve Erickson et Will Erickson
  (nestorgames). Le PDF (`MADCAP_EN.pdf`) et le print-and-play
  (`Madcap_PnP.pdf`) ne sont pas copiés dans ce dépôt.

Un point que la source ne tranche pas est marqué ❓.

## Matériel [R]

- Une mine de 7 niveaux ; le niveau 1 est en haut, le niveau `n` vaut `n`
  pépites.
- 3 barils de dynamite : rouge, noir, bleu.
- 12 dés, 4 de chaque couleur.
- 30 pépites d'or. ❓ La réserve est traitée comme illimitée : le site
  compte les pépites sans plafond.

## Mise en place [R]

Les 12 dés sont lancés une fois pour toutes et rangés par couleur hors du
plateau. Les barils commencent hors de la mine. Le premier joueur est le
siège 0.

## Un tour [R]

- On choisit un dé non utilisé ; le baril de sa couleur monte **ou**
  descend d'autant de niveaux, puis le dé est défaussé.
- Un baril hors de la mine va au niveau indiqué par le dé ; ensuite il peut
  monter ou descendre.
- L'ascenseur rebondit : envoyé au-delà du niveau 1 ou du niveau 7, il
  repart dans l'autre sens pour finir son trajet. Exemple : du niveau 6,
  descendre de 5 donne 7, 6, 5, 4, 3 ; monter de 5 donne 1.
- Le baril doit **changer de niveau** : une direction qui le ramène à son
  niveau est interdite ; un dé n'offre parfois qu'une direction.
- **Interdit, si possible**, de choisir le baril que l'adversaire vient de
  choisir. Si seul ce baril peut bouger, on le bouge.
- ❓ Si aucun dé ne peut déplacer aucun baril (tous au niveau 4 avec des 6,
  par exemple), on défausse un dé de son choix sans rien déplacer. Ce dé
  compte comme le choix de son baril pour la règle précédente.

## Explosions [R]

- Un baril qui s'arrête sur un niveau occupé par un autre baril le fait
  exploser : le joueur gagne autant de pépites que le numéro du niveau.
- S'il rejoint les **deux** autres barils, il gagne le double.
- Les barils restent en place.

## Fin [R]

Après 12 tours (6 par joueur), tous les dés sont joués. Le plus riche
gagne ; à égalité de pépites, la partie est nulle. Le match en plusieurs
parties que propose la règle n'est pas implémenté.
