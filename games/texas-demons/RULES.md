# Texas Demons — règles implémentées

Source :

- **[T]** Sean Ross, *Texas Demons* v1.0.0, adaptation de *Yokai Septet*
  (Yio et Muneyuki Yokouchi, Ninja Star Games) aux dominos, mise à jour le
  2024-12-12 (CC BY-NC-ND 4.0 ; copie de l'utilisateur `Texas Demons.pdf`,
  hors dépôt), consultée le 2026-11-29.

Un point que la source ne tranche pas est marqué ❓.

## Matériel

- [T] Un jeu double-neuf. Les blancs simples (1-0 à 9-0) sont les tuiles de
  couleur ; les 46 autres, double blanc compris, sont les tuiles de jeu.
- [T] Neuf couleurs, de 1 à 9. Une tuile appartient à ses deux nombres,
  sauf si elle porte le nombre d'atout : elle n'est alors qu'un atout. Le
  double blanc est toujours le plus petit atout.
- [T] Dans une couleur, l'ordre suit l'autre nombre de la tuile, du 9 au 1 ;
  un double compte pour son propre nombre (dans les cinq, 5-9 > 5-6 > 5-5 >
  5-4).
- [T] Les doubles sont les Démons.

## Manche

- [T] Atout : on mélange les neuf tuiles de couleur, on en met huit de côté
  et la dernière fixe l'atout. Le moteur tire ce nombre au hasard, de 1 à 9.
- [T] À 4 joueurs, en équipes fixes (partenaires face à face : sièges 0 et 2
  contre 1 et 3) : deux tuiles écartées face cachée (les Restes), 11 tuiles
  chacun ; chacun choisit deux tuiles et les donne à son partenaire, en
  même temps (le moteur n'échange qu'une fois les quatre choix faits).
- [T] À 2 joueurs : deux Restes de deux tuiles, 6 tuiles face cachée
  devant soi, 6 face visible dessus (les piles), 9 en main. Une pile
  coiffée d'un Démon peut être retournée une fois par son propriétaire
  (si les deux tuiles sont des Démons, il choisit ainsi lequel reste
  visible). ❓ Le siège 0 décide d'abord, puis le siège 1.
- Personne, pas même son propriétaire, ne voit une tuile cachée de pile
  avant qu'elle soit retournée.
- [T] Le Picker désigne qui entame le premier pli (lui-même compris).
  ❓ Le premier Picker est le siège 0. Ensuite, c'est le joueur suivant
  (dans le sens horaire depuis le Picker précédent) du camp qui a le moins
  de points ; à égalité, le joueur à gauche du Picker précédent. À 2, cela
  revient au joueur en retard, ou à l'autre joueur en cas d'égalité.

## Plis

- [T] Une tuile entamée est un atout, sinon de la couleur de son plus grand
  nombre. Il faut fournir si on le peut ; sinon on joue ce qu'on veut. À 2,
  les tuiles visibles des piles se jouent comme la main ; une tuile cachée
  découverte est retournée après le pli.
- [T] Le plus haut atout gagne, sinon la plus haute tuile de la couleur
  entamée. Le gagnant capture les Démons du pli (visibles de tous) et
  entame le suivant.

## Fin de manche

- [T] La manche s'arrête après un pli si un camp a cinq Démons ou plus, ou
  si un camp a pris trop de plis (6 à 4 joueurs, 11 à 2), ou si tout est
  joué.
- [T] Tout joué : les Restes sont retournés. À 4, un Démon va au camp du
  dernier pli, deux Démons vont un à chaque camp (❓ le camp du dernier pli
  prend le meilleur, un Démon hors atout). À 2, le gagnant du dernier pli
  prend les Démons d'une pile de Restes, l'autre ceux de l'autre pile
  (❓ le gagnant prend la meilleure : plus de points, puis plus de Démons).
- [T] Vainqueur : le camp qui a cinq Démons ; si les deux y arrivent au
  dernier pli, le camp qui l'a gagné. Sinon, le camp qui a pris trop de
  plis perd : l'autre capture les Démons restés dans ses mains (à 2, dans
  ses piles aussi), pas ceux des Restes.
- [T] Seul le vainqueur marque : 1 point par Démon capturé, sauf les deux
  Démons d'atout (double blanc et double de l'atout), qui valent 0.

## Fin de partie

- [T] Dès que le vainqueur d'une manche atteint 11 points.

## IA

Recherche ISMCTS générique ; une simulation s'arrête à la fin de la manche
en cours et récompense le camp en tête (gagner la manche compte même sans
point). La déterminisation garde au partenaire les tuiles qu'on lui a
données, et ne donne à une main aucune tuile d'une couleur que son joueur
n'a pas fournie.
