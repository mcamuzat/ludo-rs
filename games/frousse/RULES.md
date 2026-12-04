# La Frousse — règles implémentées

Sources :

- **[R]** Livret de règles en anglais (4 pages) et planches print-and-play
  noir et blanc (9 pages) d'un petit jeu de cartes de stop-ou-encore.
  Les PDF ne sont pas copiés dans ce dépôt. Le site reprend la mécanique
  seulement : ni le nom, ni les personnages, ni les illustrations de
  l'original ; le jeu s'appelle ici « La Frousse ».
- **[P]** Les planches print-and-play, pour la valeur de chaque carte.

Un point que la source ne tranche pas est marqué ❓.

## Matériel [R][P]

36 cartes. Le dos montre 1, 2 ou 3 étoiles ; la face un trésor ou un
monstre.

| Étoiles | Trésors (3 de chaque) | Monstres |
|---------|-----------------------|----------|
| 1       | 1, 2, 3               | 2        |
| 2       | 3, 4, 5               | 3        |
| 3       | 5, 6, 7               | 4        |

Le livret annonce 2 à 5 joueurs.

## Mise en place [R]

On mélange les 36 cartes et on en fait deux pioches face cachée (18 et
18 ; à un nombre impair, la pioche de gauche a la carte en plus). ❓ Le
livret fait commencer « l'aventurier qui est allé au donjon le plus
récemment » : le site fait commencer le siège 0.

## Expéditions [R]

La partie compte **trois expéditions**. À son tour, dans le sens
horaire, un aventurier encore dans le donjon :

- **prend** la carte du dessus d'une pioche (au choix). Un monstre est
  posé face visible près des pioches ; un trésor est gardé face cachée
  devant soi (les autres en voient le dos, donc les étoiles) ;
- ou **rentre** avec les trésors de l'expédition : il ne joue plus
  jusqu'à la suivante.

**Les deux cartes** : si les deux cartes du dessus montrent une étoile,
on peut les prendre toutes les deux, l'une après l'autre ; si la
première est un monstre, on ne prend pas l'autre. ❓ Le site fait
choisir avant de retourner la première (« prendre les deux, gauche
d'abord » ou « droite d'abord ») : la règle dit qu'on « choisit de
prendre les deux ».

❓ Une pioche vide ne peut plus être choisie ; si les deux sont vides, il
ne reste qu'à rentrer.

## Fin d'une expédition [R]

Elle s'arrête quand tout le monde est rentré, ou dès que le **troisième
monstre** de l'expédition est révélé :

- celui qui l'a révélé perd tous ses trésors de l'expédition ;
- chacun des autres encore dans le donjon n'en garde qu'un et perd les
  autres. ❓ Le site garde pour lui le plus fort (en points, puis en
  étoiles) : c'est toujours le meilleur choix, puisque les étoiles ne
  servent qu'à départager ;
- les trésors perdus retournent dans les pioches. ❓ Les autres ne voient
  que leur dos ;
- les monstres révélés pendant l'expédition quittent la partie.

Les trésors de chacun sont alors à l'abri (face cachée : les étoiles
restent visibles de tous). Les pioches et les trésors perdus sont
mélangés ensemble et partagés en deux pioches. Le dernier à être rentré,
ou celui qui a révélé le troisième monstre, commence l'expédition
suivante.

## Fin de la partie [R]

Après la troisième expédition, on retourne ses trésors : le plus de
points gagne. À égalité, le plus de trésors à 3 étoiles, puis à 2, puis
à 1 ; sinon égalité.

## Ce que voit chacun (site)

- Ses propres trésors, face visible ; ceux des autres par le dos
  (étoiles).
- Le dos de la carte du dessus de chaque pioche et le nombre de cartes
  de chacune.
- Les monstres de l'expédition et ceux déjà sortis du jeu.
- Les six derniers événements de la table.

## IA

Recherche ISMCTS générique : la déterminisation redistribue les cartes
cachées en respectant les étoiles visibles (trésors des autres, dessus
des pioches). Les simulations piochent tant que l'expédition est calme et
rentrent d'autant plus volontiers qu'il y a de monstres sortis et de
trésors en main.
