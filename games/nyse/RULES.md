# NYSE

Règles appliquées par `games/nyse`.

## Sources

- **[R]** *NYSE*, Ben Stanley, livret de règles de Néstor Romeral Andrés (nestorgames, 2010), version anglaise `NYSE_EN.pdf` (2 pages) : mise en place, schéma du plateau de cotation, actions, fin de partie, exemple de décompte, questions fréquentes, partie avancée.
- **[U]** Choix du site, faute de précision dans [R].

## Matériel et mise en place

- 44 jetons d'action, 11 par couleur : bleu (chimie), noir (technologie), rouge (énergie fossile), vert (alimentation) [R]. Par couleur, 6 portent une marque cachée : 2 bouts de flèches (marché spéculatif), 2 cercles (investissement agressif), 2 flèches (échange d'actions) ; les 5 autres sont ordinaires [R].
- Plateau de cotation : 6 pastilles grises 1, 2, 3, 4, 5, 2, de gauche à droite, chacune offrant deux cases (à gauche et à droite) : A–B à côté du 1, C–D du 2, E–F du 3, G–H du 4, I–J du 5, K–L du dernier 2 [R].
- Les jetons, faces cachées, forment quatre piles mélangées, une par couleur. Un jeton de chaque couleur, pris au hasard et sans que personne ne voie sa marque, devient le marqueur de sa couleur, posé en A [R]. Il reste 40 jetons dans les piles.
- Premier joueur tiré au hasard [R], puis sens des sièges.
- 2 à 10 joueurs. ❓ La partie solitaire de [R] (1 joueur, jetons spéciaux à jouer dès que possible, échange avec une pile) n'est pas proposée [U].

## Tour

Le joueur actif fait une seule des trois actions [R] :

1. **Prendre** un jeton d'une pile non vide : il va dans sa main et le marqueur de sa couleur avance d'une case.
2. **Jouer un jeton spécial** de sa main : le jeton quitte la partie, face visible, et son effet s'applique.
   - *Marché spéculatif* (bouts de flèches) : un marqueur au choix avance de deux cases.
   - *Investissement agressif* (cercles) : le joueur prend deux jetons ce tour, dans des piles de son choix ; chacun fait avancer son marqueur.
   - *Échange d'actions* (flèches) : le joueur choisit un autre joueur, un autre jeton de sa main à donner et la couleur qu'il veut recevoir ; la victime choisit lequel de ses jetons de cette couleur elle donne. Aucun marqueur ne bouge.
3. **Écarter** un jeton d'une pile non vide : il quitte la partie face cachée ; aucun marqueur ne bouge.

Précisions :

- Les marqueurs n'avancent que vers la droite [R]. Un marqueur poussé au-delà de L quitte la partie (krach) : cette couleur ne vaut plus rien et son marqueur ne bouge plus [R]. Depuis K, un marché spéculatif le fait sortir. On peut encore prendre des jetons d'une couleur effondrée ; on ne peut plus la choisir pour un marché spéculatif.
- Garder un jeton spécial comme jeton ordinaire est permis [R, FAQ]. Un jeton reçu par un échange peut être joué à un tour suivant [U].
- Un jeton spécial ne peut être joué qu'à un tour suivant celui où on l'a obtenu [R] : c'est automatique, une seule action par tour.
- Échange : il faut avoir un autre jeton à donner (on peut donner un jeton spécial) [R]. [R] veut que la victime annonce honnêtement si elle n'a pas la couleur demandée ; le site n'offre que les couleurs qu'elle a. Si elle n'a qu'un jeton de cette couleur, l'échange se fait sans lui demander [U]. Le jeton donné va à la fin de sa main.
- Si la dernière pile se vide pendant un investissement agressif, la partie s'arrête aussitôt [R : « with the removal of the final stock chip »].

## Information

- [R, FAQ] permet de cacher couleurs et nombre de jetons, mais chaque prise se fait sous les yeux de tous et un échange annonce ses couleurs : le site montre les couleurs de chaque main [U]. Les marques restent cachées : chacun voit celles des jetons qu'il a eus en main (pris, reçus, ou donnés lors d'un échange) [R]. Les marques des marqueurs et des jetons écartés ne sont jamais vues.

## Fin et décompte

- La partie s'arrête dès que les quatre piles sont vides, que le dernier jeton ait été pris ou écarté [R].
- Chaque jeton en main vaut la valeur de la pastille grise à côté du marqueur de sa couleur, 0 après un krach [R]. Exemple de [R] : vert en J, bleu en G, noir en D, rouge effondré ; 4 rouges, 4 bleus, 6 noirs font 2×6 + 4×4 + 0×4 = 28 millions (test `the_rulebook_example_scores_28_million`).
- Le plus riche gagne ; à égalité, celui qui a le plus de jetons ; puis celui qui aurait joué le tour suivant, et ainsi de suite dans l'ordre du jeu [R]. Il n'y a donc jamais d'égalité.

## Option

- **Cotation** [R, partie avancée] : les pastilles grises dans l'ordre de la règle (défaut), ou mélangées au hasard en début de partie.

## IA

- Recherche ISMCTS générique. `determinize` redistribue, couleur par couleur, les marques que l'observateur n'a pas vues (autres mains, piles, marqueurs, jetons écartés). `search_actions` ne garde qu'un jeton par marque, et pour un échange ne donne que le jeton le moins cher (un ordinaire de la couleur la moins cotée). Les simulations jouent souvent le coup qui améliore aussitôt l'avance sur le meilleur adversaire.
