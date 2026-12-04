// Short reminder shown at the table. The full rules and their source:
// games/cards/RULES.md, section Parade (keep both in step).

export const PARADE_RULES = [
  "66 cartes : six couleurs, de 0 à 10. Chacun en a 5 en main ; 6 cartes forment le cortège, face visible.",
  "À son tour : poser une carte de sa main à la queue du cortège, retirer des cartes, puis piocher pour revenir à 5.",
  "Retrait : on ne compte pas la carte posée ; les cartes à plus de v places de la queue (v = sa valeur) sont en mode retrait. On prend, parmi elles, celles de la même couleur et celles de valeur ≤ v. Aucun choix.",
  "Les cartes prises sont posées devant soi, par couleur, visibles de tous.",
  "Dernier tour : dès qu'un joueur a pris les 6 couleurs ou que la pioche est vide, chacun joue encore un tour sans piocher. Chacun choisit alors en secret 2 de ses 4 cartes à défausser ; les 2 autres rejoignent ses cartes prises.",
  "Score (points négatifs, le moins négatif gagne) : dans chaque couleur, qui en a le plus (à égalité, tous) perd 1 point par carte ; les autres perdent la somme des valeurs.",
  "À 2 joueurs, la majorité demande au moins 2 cartes de plus que l'adversaire dans la couleur.",
];
