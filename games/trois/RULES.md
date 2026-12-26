# Trois (prototype) : règles implémentées

Source :

- **[M]** Jeu original de l'auteur du site, conçu en décembre 2026 : version
  0.2 (draft), cartes de la version 0.1. L'idée des decks de 3 cartes vient
  d'*Agents of War* (James Damore) ; les cartes et les règles sont différentes.

C'est un prototype : les valeurs et le format peuvent changer. Un point à
confirmer en jouant est marqué ❓.

## Mise en place d'un duel [M]

2 joueurs, 12 cartes toutes différentes, 10 vies chacun (jamais plus de 10).

1. Chacun reçoit 2 cartes secrètes ; 2 cartes sont posées visibles ; les 6
   autres restent de côté, face cachée.
2. Le choisisseur prend une des deux cartes visibles, l'autre joueur reçoit
   celle qui reste. Chacun a ses 3 cartes, dont une connue de l'autre.

Le premier choisisseur est tiré au sort ; ensuite, le perdant du duel choisit.

## Un duel [M]

1. Au premier tour, le choisisseur joue sa carte face visible, puis l'autre
   répond : c'est le prix du choix. Aux tours suivants, chacun choisit en
   secret et on révèle ensemble.
2. Chaque carte inflige son attaque moins le bouclier adverse. Tout est
   simultané.
3. La carte jouée reste sur la table au tour suivant : c'est la
   « précédente ». Elle revient en main dès qu'une autre a été jouée.
4. Un joueur à 0 vie ou moins perd. Si les deux tombent, ou après 8 tours, le
   plus haut total gagne (il peut être négatif) ; à égalité, le duel est nul.

## Cartes [M]

| Carte | Attaque | Bouclier | Effet |
|---|---|---|---|
| Brute | 5 | 0 | – |
| Rempart | 1 | 4 | – |
| Élan | 2 | 2 | +1 attaque si sa précédente a 0 ou 1 d'attaque imprimée |
| Riposte | 0 | 3 | Si l'attaque adverse ne passe pas, inflige 1 imparable |
| Écho | 0 | 0 | Prend l'attaque et le bouclier imprimés de sa précédente |
| Sangsue | 1 | 2 | Si son attaque passe, gagne 3 vies |
| Poison | 2 | 0 | Inflige aussi 2 imparables |
| Voleur | 0 | 3 | Prend l'attaque imprimée de la précédente adverse |
| Pacte | 5 | 2 | Son joueur perd 2 vies |
| Patience | 0 | 1 | La carte suivante a +3 attaque |
| Esquive | 2 | 0 | Annule l'attaque adverse si elle est de 4 ou plus |
| Sablier | 2 | 3 | Peut être rejoué au tour suivant |

Précisions :

- « Attaque » désigne la valeur après bonus, sauf mention « imprimée ».
- Les dégâts imparables ignorent le bouclier et Esquive, et ne comptent pas
  comme l'attaque : Riposte se déclenche contre un Poison arrêté.
- Écho ne copie pas l'effet, et vaut 0/0 au premier tour. Joué après Patience,
  il copie 0/1 puis reçoit le +3.
- Les gains et pertes d'un tour s'additionnent avant de regarder qui tombe :
  Sangsue peut sauver son joueur.

## Match

- **[M]** Le premier à 2 duels gagnés l'emporte. Les 12 cartes sont
  redistribuées à chaque duel.
- ❓ Un duel nul ne compte pour personne, et l'autre joueur choisit au suivant.
- ❓ Le match s'arrête après 5 duels ; le plus de duels gagnés l'emporte, sinon
  il est nul.
- À la fin d'un duel, les deux decks sont montrés.

## IA

Pas de recherche générique : un duel entre decks connus se résout exactement.
L'IA le fait contre chaque deck que l'adversaire peut avoir, puis tire sa carte
au sort selon le mélange qui résiste le mieux à tous. Difficile lit jusqu'à la
fin du duel, Moyen deux tours, Facile un seul et joue au hasard 35 fois sur 100.
