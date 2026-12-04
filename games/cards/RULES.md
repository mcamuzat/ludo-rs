# Jeux de cartes traditionnels — règles implémentées

Sources :

- **[W]** Wikipédia, « Trou du cul (jeu) » (la page « Président (Jeu de
  cartes) » y redirige), consulté le 2026-10-15.
- **[P]** Pagat.com, « President », https://www.pagat.com/climbing/president.html,
  consulté le 2026-10-15.
- **[C]** David Parlett, « Collusion »,
  https://www.parlettgames.uk/oricards/collude.html, consultée le 2026-10-16.
- **[L]** James Ernest et Dave Howell, « Lamarckian Poker », *The Cheapass
  Games Poker Suite* (Crab Fragment Labs, 2011, 2022), p. 10 ; « Seven-Handed
  Poker », p. 12, pour « une carte d'appoint vaut mieux que rien ».
- **[S]** *Stamp Showdown*, la reprise de Lamarckian Poker : comptes rendus
  de cardgamer.com (« Become a Master Philatelist in Stamp Showdown ») et de
  tabletopping.games (2026-01-26), consultés le 2026-10-23 ; la règle
  elle-même n'a pas été consultée.
- **[H]** « Hattrick », règle parue dans *Jeux en boîte, la revue des jeux de
  société*, mise en ligne par l'Escale à jeux (`hattr_rg.pdf`), consultée le
  2026-10-27.

- **[K]** Chris et Suzanne Zinsli, *Cobras Rules v3* (Cardboard Edison,
  2017), pages 1 à 9, et son print-and-play (copies de l'utilisateur, hors
  dépôt), consultés le 2026-10-31.
- **[N]** John Owen, *Nein Nimmt!* v1.3 (fiche d'une page, domaine public,
  mise à jour le 2024-10-25 ; copie de l'utilisateur `Nein Nimmt!.pdf`, hors
  dépôt), consultée le 2026-11-29.
- **[X]** Shreesh Bhat, *Crisps!* rules 1.0, web version (8 pages en 4 ;
  copie de l'utilisateur `Crisps_rules_-_1.0_web_version.pdf`, hors dépôt),
  consultée le 2026-11-30.
- **[G]** Daniel Newman, *Gachapon Trick* rulebook (2 pages de 4 panneaux ;
  copie de l'utilisateur `Gachapon_Trick_Rulebook.pdf`, hors dépôt),
  consultée le 2026-11-30.
- **[I]** Taiki Shinzawa, *Inflation!*, règle anglaise (copie de
  l'utilisateur `Inflation.pdf`, hors dépôt), consultée le 2026-11-30.
- **[B]** Taiki Shinzawa, *American Book Shop*, règle anglaise 1.2,
  traduction William Harvey (copie de l'utilisateur
  `AmericanBookShop_English_1.2.pdf`, hors dépôt), consultée le 2026-11-30.
- **[D]** Daniel Kenel et Taylor Reiner, *Hodge Podge Dodgeball*, règle
  anglaise (6 pages ; copie de l'utilisateur `Hodge_Podge_Dodgeball_(1).pdf`,
  hors dépôt), consultée le 2026-12-04. Le jeu n'est jamais sorti ; le site
  ne reprend que la mécanique et le titre, sans le thème ni les illustrations.
- **[F]** Jürgen Kraal, *Auf falscher Fährte* (Berliner Spielkarten, 2001),
  traduction anglaise de Pitt Crandlemire (« Auf_falscher_Fahrte.doc »,
  non copiée dans ce dépôt).
- **[M]** Mike Fitzgerald, *Diamonds*, règle anglaise (Stronghold Games, 2014,
  8 pages ; copie de l'utilisateur `DiamondsPQ.pdf`, hors dépôt), consultée
  le 2026-12-04. Les actions de couleur sont lues sur le tableau de la
  page 3 (icônes).
- **[R]** Naoki Homma, *Parade*, règle anglaise d'une page (Grimpeur, 2008 ;
  copie de l'utilisateur, hors dépôt), consultée le 2026-12-04.
- **[R]** Uwe Rosenberg, *Bargain Hunter*, règle anglaise (Valley Games,
  2010, 3 pages ; copie de l'utilisateur `Bargain_Hunter_Rules.pdf`, hors
  dépôt), consultée le 2026-12-04.

- **[R]** Klaus Palesch, *Plotters Inc.*, règle anglaise (Gameology, 2021,
  2 pages ; copie de l'utilisateur `plottersinc_EN_21.pdf`, hors dépôt),
  consultée le 2026-12-04.

Un point que les sources ne tranchent pas est marqué ❓ ; ceux du Président
ont été validés par l'utilisateur le 2026-10-15 (spec 4, §3).

## Président (`cards-president`, 4 à 7 joueurs)

### Matériel et ordre

- [W] Paquet de 52 cartes (54 avec les jokers). Les couleurs ne comptent pas.
- [W] Ordre : 3 < 4 < … < 10 < valet < dame < roi < as < 2.

### Donne

- [W] Chacun reçoit le même nombre de cartes ; les cartes en trop sont
  montrées à tous et écartées pour la manche.
- [W] Première manche : le siège 0 donne ; ensuite, le Trou du cul. Le joueur
  à gauche du donneur entame.
- Places fixes : ce sont les parties « statiques » de [W].

### Jeu

- [W] L'entame pose une à quatre cartes de même valeur. Le suivant passe, ou
  pose autant de cartes d'une valeur strictement supérieure.
- [P] Passer n'empêche pas de jouer à son tour suivant dans le même pli.
- [W] Quand tous les autres joueurs encore en jeu ont passé à la suite, le
  dernier à avoir joué entame le pli suivant ; s'il est sorti, la main passe
  au joueur à sa gauche.
- Le moteur choisit les couleurs des cartes posées ou rendues (pique, cœur,
  carreau, trèfle, dans cet ordre) : elles ne changent rien au jeu.

### Titres et points

- [W] Premier sorti Président, deuxième Vice-Président, avant-dernier
  Secrétaire, dernier Trou du cul ; les autres sont Neutres. Le dernier
  joueur qui a encore des cartes est Trou du cul sans jouer.
- [W] Points : n−1 au Président, un de moins par place, 0 au Trou du cul.
- ❓1 La première manche rapporte des points comme les autres ([W] la
  réserve à fixer les titres).
- Fin de partie : après N manches (option, 5 par défaut, de 1 à 10) ;
  classement aux points, les ex-aequo au même rang.

### Échanges (à partir de la 2ᵉ manche)

- [W] Après la donne, le Trou du cul donne ses deux meilleures cartes au
  Président, qui lui rend deux cartes de son choix ; le Secrétaire donne sa
  meilleure carte au Vice-Président, qui lui rend une carte de son choix ;
  les Neutres n'échangent rien.
- Le Président et le Vice-Président choisissent en même temps, dans toute
  leur main. Pour l'échange, l'ordre normal compte et le joker est la
  meilleure carte.

### Variantes (options, désactivées par défaut)

- **Révolution** [W] : quatre cartes de même valeur inversent l'ordre (le 3
  devient la plus forte, le 2 la plus faible) jusqu'à la fin de la manche ;
  les jokers forts restent au-dessus de tout. ❓2 Un nouveau carré inverse de
  nouveau l'ordre. ❓8 Le changement d'ordre vaut aussi pour la combinaison
  déjà sur la table : après un carré de 9, seul un carré plus faible dans
  l'ordre normal peut le battre.
- **Interdiction de finir sur un 2** [W] : qui pose sa dernière carte avec un
  ou plusieurs 2, ou un ou plusieurs jokers, est Trou du cul.
  ❓3 Pendant une révolution, la carte interdite est le 3 ; les jokers restent
  interdits. ❓4 La carte interdite se juge selon l'ordre en vigueur quand
  elle est posée, avant la révolution que ce coup déclenche éventuellement.
  ❓5 Plusieurs fautifs se classent derrière tous les autres joueurs, le
  premier fautif tout en bas.
- **Jokers forts** [W][P] : au-dessus du 2 ; seuls ou à deux, jamais avec une
  autre valeur.
- **Jokers wild** [P] : le joker prend la valeur des cartes qu'il accompagne
  (quatre cartes au plus). Seuls, ou à deux, les jokers sont la combinaison
  la plus forte de leur taille. ❓6 Un joker vaut une carte naturelle de même
  valeur : à égalité, il faut monter au-dessus. ❓7 Un carré complété par des
  jokers déclenche la révolution.

### Hors périmètre

Putsch, passage de tour, « 2 utilisé comme atout », « … ou rien »,
changement de places, échanges négociés, parties à 3 joueurs ou à plus de 7.

## Collusion (`cards-collusion`, 4 joueurs)

- **Matériel** [C] : paquet de 52 cartes ; dans chaque couleur, A R D V 10 9 8
  7 6 5 4 3 2.
- **Donne** [C] : 13 cartes à chacun.
- ❓ Le siège 0 donne la première donne, puis la donne passe à gauche.
- **Jeu** [C] : le joueur à gauche du donneur entame le premier pli, le
  gagnant de chaque pli entame le suivant. Il faut fournir à la couleur si on
  peut, sinon on joue n'importe quelle carte. Pas d'atout : la plus forte
  carte de la couleur demandée gagne.
- **But** [C] : finir avec exactement autant de plis qu'un autre joueur (mais
  pas que deux autres).
- **Score d'une donne** [C] : un point par pli, plus au plus un bonus :
  - exactement deux joueurs au même nombre de plis : 10 à chacun d'eux ;
  - aucun joueur au même nombre qu'un autre : 20 à celui qui en a le moins ;
  - trois joueurs au même nombre : 30 au quatrième.

  Les quatre totaux font 13 : ni deux paires ni égalité à quatre.
- **Cible** [C] : 100 points, ou 50 en option. On n'atteint la cible qu'avec
  un bonus : sans bonus, des plis qui l'atteindraient sont retranchés du
  total au lieu d'y être ajoutés. [C] le dit pour 100 ; on l'applique à la
  cible choisie.
- ❓ **Fin** : la partie s'arrête après la donne où un joueur atteint la
  cible ; le plus haut total gagne, les ex æquo partagent leur rang.
- **Parler** [C] : on peut s'entendre à voix haute, sans rien dire de sa main,
  et rien n'engage. Sur le site, à son tour et avant de jouer, on peut dire
  une phrase : « Je vise N plis » (de ses plis pris à ses plis pris plus ses
  cartes en main), « Je ne sais pas encore » ou « Qui vise N ? » (0 à 13). On
  ne parle pas quand on n'a qu'une carte jouable. Les phrases s'effacent à la
  donne suivante.

## Lamarckian Poker (`cards-lamarckian`, 2 à 6 joueurs)

Règle de [L] avec les trois changements de [S].

- **Paquet** [S] : on retire de petites cartes selon le nombre de joueurs, de
  sorte que le paquet dure sept tours. ❓1 On retire les deux jusqu'aux
  (7 − joueurs) : rien à 6, les deux à 5, … les deux à cinq à 2 ; le paquet
  fait alors 4 × joueurs + 28 cartes, exactement les mains de départ et sept
  réserves.
- **Concours** [S] : quatre concours de sept tours, chacun suivi d'un
  abattage ; les points s'additionnent. Option : 1 à 4 concours.
- **Donne** [L] : chacun reçoit 4 cartes ; le paquet est remélangé à chaque
  concours.
- **Tour** [L] : 4 cartes face visible forment la réserve. Chacun pose une
  carte de sa main face cachée (sa « marque ») ; quand tous ont choisi, on les
  révèle. Personne ne sait qui a déjà choisi.
- **Ordre** [L][S] : les marques jouent de la plus forte à la plus faible, as
  fort ; à valeur égale, pique, cœur, carreau, trèfle.
- **Prise** [L] : une marque prend toutes les cartes de la réserve de sa
  valeur ou de sa couleur, puis tombe dans la réserve (les suivantes peuvent
  la prendre).
- **Rien à prendre** [S] : la marque prend la carte de la réserve de son
  choix. ❓4 Ce choix est obligatoire (une carte de plus ne nuit jamais : pas
  de limite de main, on garde les cinq meilleures) ; s'il n'y a qu'une carte,
  elle est prise sans demander. La réserve n'est jamais vide à ce moment.
- **Fin du tour** [L] : ce qui reste dans la réserve est défaussé.
- Une main ne rétrécit donc jamais : la règle d'extinction de [L] ne
  s'applique plus.
- **Cartes vues** : les cartes prises dans la réserve sont connues de tous ;
  le site les montre devant chaque joueur. Les cartes de départ restent
  cachées.
- **Abattage** [S] : chacun montre sa meilleure main de poker (cinq cartes au
  plus, ordre de [L] ; l'as compte aussi bas dans A-2-3-4-5). Une main de
  moins de cinq cartes joue ce qu'elle a. La meilleure main marque autant de
  points qu'il y a de joueurs, la suivante un de moins, et ainsi de suite.
  ❓2 [S] dit à la fois « jusqu'à zéro pour le dernier » et, en exemple à 4
  joueurs, « 4, 3, 2, 1 » : on suit l'exemple (seuls les écarts comptent).
  ❓3 Des mains égales (les couleurs ne départagent pas) partagent la
  meilleure des places qu'elles occupent.
- **Fin** [S] : après le dernier concours, le plus de points gagne ; ❓5 les
  ex æquo partagent leur rang.

## Hattrick (`cards-hattrick`, 4 à 6 joueurs)

- **Matériel** [H] : 60 cartes, de 1 à 20 en trois couleurs. [H] ne nomme
  pas les couleurs ; son exemple parle de rouges, bleues et vertes, que le
  site reprend.
- **But** [H] : réunir le plus de cartes d'une couleur et éviter les deux
  autres.
- **Donne** [H] : 15 cartes à 4 joueurs, 12 à 5, 10 à 6 (tout le paquet). Le
  joueur à gauche du donneur commence ; la donne passe à gauche à chaque
  manche. ❓ Le siège 0 donne la première manche.
- **Tour** [H] : le premier joueur pose la carte de son choix, puis chacun à
  son tour dans le sens horaire pose une carte de la même couleur ou d'une
  autre. Une carte d'une deuxième couleur ouvre une deuxième pile ; une
  troisième couleur est interdite. Le tour finit quand tous ont joué (ou
  passé) une fois.
- **Passer** [H] : seulement quand deux piles sont ouvertes, et au choix du
  joueur (« ne peut pas ou ne veut pas »). Il montre à tous une carte de la
  troisième couleur et la pose face cachée devant lui. Le site garde la carte
  montrée visible dans le tour en cours et le dernier tour.
- **Prise** [H] : la plus forte carte de chaque pile la remporte ; avec deux
  piles, deux gagnants. Les cartes gagnées restent en vue devant leur
  gagnant, une pile par couleur : le site montre leur nombre par couleur.
- **Tour suivant** [H] : le joueur de la carte la plus forte du tour commence
  le suivant ; si les deux piles ont la même plus forte carte, la 2e, puis la
  3e carte la plus forte de chaque pile départage. ❓ Une pile qui n'a plus
  de carte à comparer perd ; deux piles identiques donnent la main à la pile
  ouverte en premier.
- **Dernière carte** [H] : la dernière carte de chaque joueur n'est pas jouée
  et ne compte pas.
- **Points** [H] : la couleur dont on a le plus de cartes compte +1 par
  carte, les deux autres −1 par carte, chaque carte posée en passant −2,
  quelle que soit sa couleur (exemple de [H] : 9 rouges, 2 bleues, 4 vertes
  et une carte cachée font 9 − 2 − 4 − 2 = 1). Si deux couleurs sont à
  égalité en tête, le résultat est le même quelle que soit celle qui compte.
- **Fin** [H] : après deux fois plus de manches que de joueurs ; le plus haut
  total gagne, les ex æquo partagent leur rang.
- **Variante non retenue** [H] : jouer jusqu'à un total de points fixé. Les
  scores pouvant baisser, une partie pourrait ne jamais finir.

## David & Goliath (`cards-david-goliath`, 3 à 6 joueurs)

Sources : **[R]** deux traductions anglaises concordantes de la règle de
Reinhard Staupe, fournies par l'utilisateur (le jeu est introuvable).

- **Matériel** [R] : 90 cartes, de 1 à 18 en cinq couleurs, rouge, jaune,
  vert, bleu et violet.
- **Paquet** [R] : à 3 joueurs on garde les valeurs 1 à 9, à 4 joueurs 1 à
  12, à 5 joueurs 1 à 15, et à 6 joueurs tout le paquet. Chacun reçoit
  toujours 15 cartes.
- **Donne** ❓ : [R] parle seulement d'un « premier joueur ». Le site fait
  commencer le joueur à gauche du donneur. Le siège 0 donne la première
  manche, puis la donne passe à gauche à chaque manche.
- **Pli** [R] : le premier joueur pose la carte de son choix. Les autres
  jouent ensuite dans le sens horaire. On doit **fournir** la couleur
  demandée si on le peut, et sinon on joue ce qu'on veut.
- **Prise** [R] : la plus haute et la plus basse carte se comparent par leur
  valeur, quelle que soit leur couleur. En cas d'égalité, la dernière jouée
  l'emporte. Le joueur de la plus basse carte prend la plus haute. Celui de
  la plus haute prend toutes les autres et commence le pli suivant.
  ❓ Si toutes les cartes ont la même valeur, la dernière jouée est à la
  fois la plus haute et la plus basse : son joueur prend tout.
- **Cartes gagnées** [R] : elles restent visibles devant leur joueur. Un
  joueur qui n'a pas fourni une couleur est connu pour ne plus en avoir
  jusqu'à la fin de la manche, et l'IA en tient compte.
- **Points** [R] : on compte chaque couleur à part. Une ou deux cartes
  rapportent leur valeur, et trois cartes ou plus rapportent 1 point
  chacune. Exemple de [R] : rouge 4, 10, 11 (3), jaune 8 (8), vert 5, 9
  (14), bleu 2, 3, 6, 10, 12 (5) et violet 10, 12 (22) font 52 points.
- **Fin** [R] : une manche dure 15 plis, et la partie compte autant de
  manches que de joueurs. Le plus haut total gagne, et les ex æquo
  partagent leur rang.

## Cobras (`cards-cobras`, 2 à 5 joueurs)

Spec : `docs/superpowers/specs/2026-10-31-cobras-design.md`. Le mode solo
de [K] n'est pas repris.

### Matériel

- [K] 52 cartes, de 1 à 13 en rouge, vert, bleu et jaune. De 1 à 4 :
  1 cobra ; de 5 à 9 : 2 ; de 10 à 13 : 3 (les triples). Un Cobra Royal et
  un panier par joueur.
- ❓ Les jetons de cobra sont illimités ([K] en fournit 42 sans prévoir
  qu'ils manquent).
- [K] Barème du panier : 1 → 1, 2 → 3, 3 → 5, 4 → 8, 5 → 11, 6 → 15,
  7 → 21, 8 → 15, 9 → 8, 10 et plus → 3 ; un panier vide ne rapporte rien.

### Manche

- [K] Les 52 cartes sont distribuées également ; une reste écartée face
  cachée à 3 joueurs, deux à 5. À 2 joueurs, on donne comme à 3 et la
  troisième pile est celle du fictif.
- [K] Chacun choisit en secret une carte de sa main pour amorcer son
  panier ; on les révèle ensemble. Les triples révélés comptent dans la
  ligne. ❓ Pendant ce choix, personne ne sait qui a déjà choisi.
- [K] Le premier joueur de la première manche est tiré au hasard ; ensuite,
  c'est celui qui a le moins de points. ❓ Entre ex-aequo, le premier dans
  le sens horaire après celui qui a commencé la manche précédente.
- [K] Il faut fournir la couleur demandée si on le peut. La plus haute
  carte de la couleur demandée gagne le pli ; son joueur rend **tout** son
  panier contre les points du barème et commence le pli suivant.
- [K] Les cobras des cartes du pli et ceux du centre sont partagés le plus
  également possible entre les joueurs qui n'ont pas gagné ; le reste de la
  division reste au centre.
- [K] Cobra Royal : une fois par manche, à son tour, à la place d'une carte
  (même quand on pourrait fournir). On annonce qu'on partage la victoire
  (on rend son panier) ou la défaite (on prend sa part). Il ne compte aucun
  cobra. S'il ouvre le pli, la carte suivante fixe la couleur demandée.
- [K] Si personne ne gagne avec une carte, celui qui a ouvert le pli ouvre
  le suivant. ❓ Ceux qui ont annoncé la victoire rendent quand même leur
  panier. S'il n'y a aucun perdant, tous les cobras restent au centre.
- [K] La manche s'arrête quand la ligne compte 10 triples après un pli.
  Chacun perd 1 point par cobra resté dans son panier ; le centre est vidé
  et les Cobras Royaux reviennent. ❓ Elle s'arrête aussi si une main est
  vide après un pli (le joueur qui a joué son Cobra Royal a une carte de
  plus que les autres).

### Fin de partie

- [K] Après la manche où un joueur atteint 100 points (75 à 5 joueurs). Le
  plus haut total gagne ; les ex-aequo partagent le rang. Pas de limite de
  durée.

### À 2 joueurs

- [K] Le fictif est assis à gauche du donneur ; ❓ le siège 0 donne la
  première manche, puis la donne alterne. Il joue la carte du dessus de sa
  pile, n'amorce pas de panier et n'a pas de Cobra Royal.
- [K] Option : pile cachée (« haute surprise ») ou retournée après l'amorce
  des paniers (« haute stratégie », carte du dessus visible). ❓ Retournée
  par défaut.
- [K] Quand il suit, sa carte compte comme de la couleur demandée et perd
  une égalité de valeur contre une vraie carte de la couleur. Quand il ouvre,
  sa carte fixe la couleur.
- [K] Il prend sa part des cobras (perdue), peut gagner un pli sans marquer
  et ouvre alors le suivant. Il ne commence jamais une manche.

## Nein Nimmt! (`cards-nein-nimmt`, 2 joueurs)

Pas de spec séparée : la fiche [N] tient sur une page.

### Matériel et donne

- [N] 36 cartes, du 6 à l'as dans les quatre couleurs ; ordre 6 7 8 9 10 V
  D R A. Le 9 vaut −3 points, toute autre carte +1.
- [N] Trois cartes retournées au centre forment trois rangées d'une carte ;
  un 9 retourné à ce moment est écarté (face visible) et remplacé, jusqu'à
  trois rangées sans 9.
- [N] Chacun reçoit quatre cartes face cachée en ligne, puis une carte face
  visible sur chacune (les « hommes de paille », qui prolongent la main),
  puis sept cartes en main. Le reste (au plus trois cartes) est écarté face
  cachée.
- ❓ [N] laisse choisir le donneur : le siège 1 donne, le siège 0 (non
  donneur) ouvre le premier pli. Une seule donne par partie.
- Personne, pas même son propriétaire, ne voit une carte face cachée
  d'homme de paille avant qu'elle soit retournée.

### Plis

- [N] On joue une carte de sa main ou un homme de paille visible. L'autre
  doit fournir la couleur s'il le peut (main et hommes de paille visibles
  compris), sinon il joue ce qu'il veut.
- [N] La plus haute carte gagne, quelle que soit sa couleur ; à rang égal,
  la seconde carte jouée gagne.
- [N] Une carte cachée découverte pendant le pli reste cachée jusqu'à la
  fin du tour (pli et placements) : elle n'est pas jouable dans ce pli.

### Placement

- [N] Le perdant du pli place d'abord sa carte, puis le gagnant la sienne,
  selon les règles de 6 qui prend : sur la rangée dont la dernière carte
  est la plus proche en dessous ; si deux rangées sont à égalité, le joueur
  choisit (le choix ne se pose qu'alors).
- [N] Quatrième carte : le joueur prend les trois cartes de la rangée, sa
  carte en commence une nouvelle.
- [N] Carte inférieure **ou égale** à toutes les dernières cartes : le
  joueur choisit une rangée, la prend entière et la remplace par sa carte.
- [N] Les cartes prises vont face cachée devant leur joueur. Choix du
  site : elles restent visibles des deux joueurs, comme les points (tout
  le monde a vu les rangées).
- [N] Le gagnant du pli ouvre le suivant.

### Fin

- [N] Après le 15ᵉ pli et ses placements. Le plus petit total gagne ;
  l'égalité est une partie nulle. Les cartes restées au centre ne comptent
  pas.

## Crisps! (`cards-crisps`, 2 joueurs)

Pas de spec séparée : la règle [X] tient en huit petites pages.

### Matériel et donne

- [X] 40 cartes sans couleur : 1 à 9 et C (la plus forte), quatre de chaque.
- [X] Chaque donne : mélange, 12 cartes chacun, le reste forme la pioche ; les
  4 cartes du dessus sont écartées face cachée pour la donne (personne ne les
  voit), puis une carte est retournée à côté de la pioche (11 restent dessous).
- ❓ [X] fait commencer la première donne au joueur « le plus affamé » : le
  siège 0. Ensuite, le plus petit score commence ; à égalité, celui qui n'a
  pas commencé la donne précédente.

### Manches

- [X] Celui qui commence la manche doit jouer une combinaison, standard ou
  spéciale. Ensuite chacun à son tour joue une combinaison égale ou plus
  forte que la précédente, ou passe.
- [X] Standard : carte seule, paire, suite (au moins 3 rangs consécutifs),
  escalier (au moins 2 paires consécutives) ; pas de C dans une suite ni un
  escalier. Spéciale : brelan, carré.
- [X] Une standard suit une standard de même type et de même longueur, de
  rang égal ou supérieur (la plus basse carte compare les suites et les
  escaliers).
- [X] Une spéciale se joue sur un C seul ou une paire de C, sur une spéciale
  plus longue (le carré bat tout brelan), ou sur une spéciale de même
  longueur et de rang **strictement** supérieur. Rien de standard ne suit
  une spéciale (déduit de « même type »).
- [X] Passer termine la manche ; les cartes jouées sont écartées.

### Pioche

- [X] Après un passe, celui qui n'a pas passé choisit la carte visible ou
  celle du dessus de la pioche ; celui qui a passé prend l'autre. Une
  nouvelle carte est retournée, et celui qui n'a pas passé ouvre la manche
  suivante.
- [X] Pioche vide : plus de carte retournée ni prise pendant cette donne.
  (Avec 11 cartes sous la carte visible, la pioche se vide exactement au
  sixième passe.)
- Choix du site : une carte visible prise reste connue des deux joueurs
  tant qu'elle n'est pas jouée (affichée « connue » ; l'IA en tient compte).

### Fin

- [X] Qui joue sa dernière carte termine aussitôt la donne (sans piocher)
  et marque 1 point. Le premier à 3 points gagne.

## Gachapon Trick (`cards-gachapon-trick`, 2 à 4 joueurs)

Pas de spec séparée : la règle [G] tient sur deux pages.

### Matériel et donne

- [G] 49 cartes Jouet : 7 couleurs, 7 prix (¥200 à ¥800), 7 jouets, chacun
  une fois par couleur et une fois par prix. Le tableau « Deck makeup » est
  un carré latin : en partant de ¥800, la ligne rouge donne sanglier,
  grenouille, moaï, chat, moto, fantôme, robot, et chaque ligne suivante
  (vert, bleu, jaune, cyan, magenta, gris) décale d'une colonne. Les noms
  des jouets sont ceux du site, d'après les dessins.
- [G] 10 cartes chacun (12 à 3 joueurs) ; la carte Remboursement est mélangée
  au reste, qui forme la pioche face cachée. ¥5000 chacun.
- [G] À 2 joueurs : ¥8000, 10 cartes en main et une pioche personnelle de
  10 cartes chacun (personne ne la voit), la pioche commune avec la carte
  Remboursement (10 cartes).
- ❓ [G] ne dit pas qui entame la première manche : le siège 0.

### Plis

- [G] L'entame est libre ; chaque joueur suivant doit jouer une couleur déjà
  présente dans le pli s'il le peut, sinon ce qu'il veut.
- [G] La plus haute carte de la couleur la plus représentée gagne ; si
  plusieurs couleurs sont à égalité, la plus haute carte de ces couleurs ;
  à rang égal, la carte jouée le plus tard.
- [G] À 2 joueurs : quatre cartes par pli, chacun à son tour ; après le pli,
  chacun pioche 2 cartes de sa pioche tant qu'elle en a ; l'entame alterne
  d'un pli à l'autre.

### Achats

- [G] Le gagnant doit acheter au moins une carte du pli (à son prix), peut en
  acheter d'autres, et une fois par pli la carte du dessus de la pioche pour
  ¥500. Les cartes non achetées sont défaussées.
- Choix du site : la carte du dessus ne peut pas être achetée avant une
  carte du pli si elle laisse le gagnant sans de quoi payer la moins chère.
- [G] Un gagnant qui ne peut payer aucune carte du pli passe la victoire à la
  carte suivante de la couleur gagnante, ou à la carte suivante tout court
  s'il n'y avait pas de majorité ; ❓ une fois la couleur gagnante épuisée,
  aux autres cartes par rang ; ❓ si personne ne peut payer, le pli est
  défaussé et sa carte gagnante entame.
- [G] Le gagnant du pli (après transfert) entame le suivant ; s'il est sorti,
  l'entame passe au joueur suivant dans le sens horaire.
- [G] À ¥0 ou ¥100 en fin de tour, un joueur sort de la manche et défausse sa
  main (face cachée, comme sa pioche à 2 joueurs). Il marque quand même.
- [G] S'il ne reste qu'un joueur, il peut acheter les cartes de sa main et,
  une fois, la carte du dessus ; la manche se termine alors.
- [G] La carte Remboursement, tirée en achetant la carte du dessus, reste à
  son joueur (visible de tous) jusqu'à la fin de la manche : il peut la
  défausser avec un jouet de sa collection pour récupérer le prix de ce
  jouet. Choix du site : à n'importe laquelle de ses décisions, et en fin de
  manche avant le décompte ; inutilisée, elle ne vaut rien.

### Décompte et fin

- [G] En fin de manche (mains vides, ou dernier joueur servi) : n jouets
  identiques valent n² points ; 1 point par ¥200 restant (arrondi en
  dessous) ; 5 points si l'on n'a rien dépensé de la manche.
- [G] Nouvelle manche avec la même mise en place et l'argent de départ ; le
  plus de points entame, une égalité se tranchant à pierre-feuille-ciseaux
  (ici au hasard).
- [G] Après 3 manches, le plus de points gagne ; à égalité, le plus d'argent
  restant (fin de la dernière manche) ; égalité complète : ex aequo.

## Inflation! (`cards-inflation`, 3 ou 4 joueurs)

Pas de spec séparée : la règle [I] tient sur quatre pages.

### Matériel, donne et annonces

- [I] 55 cartes sans couleur : un 1, deux 2, … dix 10. 12 cartes chacun ;
  le reste est écarté face cachée.
- ❓ [I] ne dit pas qui donne la première manche : le dernier siège, pour que
  le siège 0 annonce et entame en premier. La donne tourne ensuite d'un
  siège par manche.
- [I] À partir de la gauche du donneur, chacun annonce de 0 à 12 plis
  (annonces publiques, une seule fois).

### Plis

- [I] La gauche du donneur entame le premier pli, le gagnant les suivants.
  L'entame est libre ; qui tient le même nombre que l'entame doit le jouer,
  sinon il joue ce qu'il veut.
- [I] Chaque carte jouée reste devant son joueur, à gauche des précédentes :
  7 puis 6 se lisent 67, puis 3 donne 367. Un 10 vaut 10 tant qu'il est le
  dernier posé, puis seulement 0 (5, 10 → 105 ; puis 6 → 605).
- [I] Le plus grand nombre prend le pli ; à égalité, le joueur qui a joué le
  plus tard dans le pli.

### Décompte et fin

- [I] Annonce exacte : 2 points par pli. Sinon 1 point par pli, sauf le
  joueur qui a fait le plus de plis sans réussir son annonce : 0. À égalité
  pour le plus de plis, c'est celui qui a gagné un pli le plus tard qui
  marque 0. ❓ Seuls comptent ici ceux qui ont manqué leur annonce : un
  joueur à égalité qui l'a réussie marque ses 2 points par pli, et les
  autres à égalité qui l'ont manquée marquent 1 point par pli.
- [I] Autant de manches que de joueurs ; le plus de points gagne (égalité :
  ex aequo).

## American Bookshop (`cards-american-bookshop`, 3 à 5 joueurs)

Pas de spec séparée : la règle [B] tient sur deux pages.

### Matériel et donne

- [B] 52 cartes : quatre couleurs (beige, vert, bleu, rouge) de 13 cartes,
  deux 0 et une de chaque valeur de 1 à 11. À 3 joueurs, sans le rouge.
- [B] Tout est distribué également ; le reste (2 cartes à 5 joueurs) est
  écarté face cachée pour la manche.
- ❓ [B] laisse choisir le premier donneur : le siège 0.

### Plis

- [B] Le donneur joue une carte ; les autres, dans le sens horaire, doivent
  fournir sa couleur s'ils le peuvent.
- [B] Dès que la somme des cartes du pli atteint ou dépasse la limite (14 à
  3 joueurs, 16 à 4, 17 à 5), le joueur qui vient de jouer prend tout le
  pli ; les suivants ne jouent pas. (L'exemple de la règle écrit « limite
  13 » pour un pli de 13 non gagné : coquille, la limite à 3 est 14.)
- [B] Sinon, la plus haute carte de la couleur du donneur prend le pli ; deux
  0 à égalité : le premier posé.
- [B] Le gagnant devient donneur du pli suivant.

### Fin de manche

- [B] Dès qu'un joueur pose sa dernière carte, le pli en cours se termine
  normalement ; puis tous ceux qui ont encore des cartes choisissent en
  même temps, face cachée, des cartes de leur main à ajouter à leurs gains
  (révélées ensemble). Choix du site : on les ajoute une à une puis on
  termine ; les autres ne voient ni lesquelles ni combien avant la
  révélation.
- [B] Chaque carte gagnée vaut −1 ; qui a strictement le plus de cartes d'une
  couleur marque +1 par carte de cette couleur. À égalité pour le plus, ces
  cartes restent à −1.
- [B] Le meilleur score de la manche choisit le donneur suivant (lui-même
  compris). À égalité, le joueur à égalité le plus proche du donneur dans
  le sens horaire (❓ le donneur de la manche compte en premier).
- [B] Autant de manches que de joueurs ; le plus de points gagne.

## Hodge Podge Dodgeball (`cards-hodge-podge`, 4 joueurs)

Jeu d'équipe à plis où l'on évite de gagner, sans fournir [D]. Les
partenaires sont face à face : sièges 0 et 2 contre 1 et 3. Option
`ringers` : la variante Ringer.

### Matériel et donne [D]

52 cartes de 1 à 13 en quatre couleurs, distribuées toutes (13 chacun).
Deux All-Stars (jokers), un sur le **banc** de chaque équipe. Variante
Ringer : quatre cartes 0/14 de plus (une par couleur), 14 cartes chacun.

Mise en place de chaque manche : chacun pose une carte de sa main sur le
banc de son équipe, face visible, **en même temps** (le site cache les
choix jusqu'à ce que tous aient choisi) ; puis les partenaires se passent
une carte, en même temps aussi. Les bancs sont visibles de tous.

❓ Le livret fait commencer « le dernier à avoir lancé quelque chose » : le
site fait commencer le siège 0. Les manches suivantes commencent par le
joueur qui a terminé la précédente [D].

### Le pli [D]

Le meneur joue une carte quelconque. Chacun ensuite, dans le sens
horaire, joue une carte d'une couleur **qui n'est pas encore dans le pli**
(interdit de fournir). Une All-Star prend la couleur et la valeur
(❓ de 1 à 13, même avec les Ringers) déclarées en la jouant, couleur
libre elle aussi ; une Ringer vaut 0 ou 14, au choix en la jouant. Les
cartes jouées quittent la manche.

Après quatre cartes, la plus haute valeur décide :

- **Touché** : un seul joueur l'a jouée. Il envoie au banc, face visible,
  la plus petite carte d'une couleur de son choix (jamais une All-Star ;
  ❓ une Ringer y compte pour 0 ; ❓ sans telle carte, il n'envoie rien),
  puis mène le pli suivant.
- **Bloqué** : seuls des partenaires l'ont jouée. Personne n'est touché ;
  l'équipe choisit qui mène. ❓ Le site fait choisir le premier des deux à
  l'avoir jouée (celui qui allait être touché).
- **Attrapé** : des joueurs des deux équipes l'ont jouée. Le dernier à
  l'avoir jouée (P1) attrape le dernier de l'autre équipe à l'avoir jouée
  (P2). P2 envoie une plus petite carte au banc comme s'il était touché ;
  l'équipe de P1 peut reprendre une carte de son banc (All-Star comprise)
  dans la main de l'un ou l'autre partenaire. ❓ C'est P1 qui choisit, et
  il peut ne rien reprendre (« gets to »). P2 mène le pli suivant. Le
  premier exemple du livret donne la reprise à un partenaire de P2 :
  coquille, le second exemple suit la règle.

### Fin de manche et de partie [D]

Dès qu'un joueur ne peut pas jouer quand vient son tour (plus de carte, ou
seulement des couleurs déjà dans le pli), son équipe perd la manche ;
l'autre gagne un point de match. La carte de point de match : sans
propriétaire, elle va au gagnant (1 point) ; s'il l'a déjà, il gagne la
partie ; si c'est l'autre équipe qui l'a, elle passe en **mort subite** :
❓ le gagnant de la manche suivante gagne la partie. Une partie dure donc
deux ou trois manches.

### Temps mort [D]

Chaque équipe a un temps mort par manche. ❓ Le site ne le propose qu'au
joueur qui va mener un pli, pour son équipe (le livret : « n'importe qui,
avant un pli »).

Pendant un temps mort, les quatre joueurs décident **en même temps**
d'échanger ou non : qui échange pose une carte quelconque de sa main face
cachée sur le banc de son équipe. ❓ La discussion du livret devient des
choix dans l'ordre, en partant de celui qui a appelé le temps mort : chacun
de ceux qui ont posé une carte prend une carte face visible de son banc
(jamais une carte face cachée) ; ❓ si le banc n'a plus de carte face
visible, il reprend la sienne. Les cartes face cachée sont ensuite
retournées sur les bancs.

### Ce que voit chacun (site)

Sa main, le nombre de cartes des autres, les bancs, le pli, qui a déjà
choisi dans une étape simultanée et qui a une carte face cachée. La carte
reçue de son partenaire est rappelée.

### Non repris

La variante à 2 joueurs (partenaires fictifs) n'est pas implémentée.

### IA

ISMCTS générique. La déterminisation redistribue les mains des autres et
leurs choix cachés (les All-Stars, qui ne bougent qu'à découvert, restent
en place ; ce qu'on a passé à son partenaire est oublié). La recherche ne
considère une All-Star qu'en 1, en 13 ou à une valeur déjà dans le pli ;
les simulations jouent bas, sauf en dernier où elles visent l'attrape, et
s'arrêtent à la fin de la manche (évaluée d'après le point de match).

## Auf falscher Fährte (`cards-faehrte`, 3 ou 4 joueurs)

Source [F].

**Matériel.** Cartes 0 à 12 en quatre couleurs (rouge, jaune, vert,
bleu), 52 cartes ; à 3 joueurs, seulement 0 à 9 (40 cartes). 13 cartes
chacun ; à 3 joueurs, la carte restante est montrée à tous puis écartée.
❓ Le premier donneur est le siège 0. L'atout est rouge au début de la
partie ; il reste d'une manche à l'autre.

**Carte cachée.** Chacun choisit en même temps une carte de sa main et
la pose face cachée ; elles sont mélangées en une pile (personne ne sait
qui a posé quoi). Si leur total est d'au plus 13 (3 joueurs) ou 23 (4
joueurs), c'est une manche **Moins** (le moins de plis gagne) ; sinon une
manche **Plus** (le plus de plis gagne). Une carte de la pile est
retournée après les plis 3, 4 et 5 (3 joueurs) ou 2, 3, 4 et 5 (4
joueurs).

**Plis.** Le joueur à gauche du donneur entame. Il faut fournir la
couleur demandée ; sinon on joue ce qu'on veut, atout compris. Le plus
fort atout gagne, sinon la plus forte carte de la couleur demandée ; un 0
peut gagner. Le gagnant entame le pli suivant.

**Changer d'atout.** Quand chacun a encore 4 cartes, le joueur en plus
mauvaise posture (le moins de plis en manche Plus, le plus en manche
Moins) peut remplacer l'atout par une autre couleur. S'ils sont plusieurs
à égalité, personne ne change.

**Points.** À 4 joueurs 4, 3, 2, 0 points selon la place ; à 3, 3, 2, 0.
Les ex aequo prennent les points de leur place, mais ceux qui sont (ex
aequo) derniers marquent 0 : si tout le monde a autant de plis, personne
ne marque. Le joueur qui a entamé devient donneur. On joue deux fois plus
de manches que de joueurs ; le plus haut total gagne, ❓ ex aequo à
égalité.

**Variante jokers (option `jokers`).** Un joker par joueur ; 14 cartes
chacun. On ne cache jamais un joker. Un joker se joue à tout moment, même
si l'on peut fournir ; il ne gagne jamais de pli ; un second joker dans le
même pli est interdit, sauf au dernier pli. Si un joker entame, la carte
suivante donne la couleur demandée. Après le pli, le joueur du joker peut
changer l'atout, mais seulement pour les deux premiers jokers de la
manche ; le changement à 4 cartes n'existe plus. ❓ Un joueur qui n'a plus
que des jokers alors qu'un joker est déjà dans le pli en joue un quand
même. ❓ Un pli fait uniquement de jokers va à celui qui l'a entamé.

**Ce que voit chacun.** Sa main, sa carte cachée, les cartes retournées
de la pile et leur total, les plis de chacun. L'IA (ISMCTS) redistribue
les autres mains (en respectant les couleurs qu'un joueur n'a pas
fournies) et les cartes cachées encore face cachée ; ses simulations
s'arrêtent à la fin de la manche.

## Diamonds (`cards-diamonds`, 2 à 6 joueurs)

Source [M]. Paquet propre : 4 couleurs (♦ ♥ ♠ ♣) de 1 à 15, 60 cartes.

### Matériel et mise en place [M]

- Chaque joueur a un **coffre** (secret) et une **vitrine** (visible de
  tous), qui commence avec 3 diamants. ❓ La réserve (110 petits et 25
  gros, 235 points) est traitée comme illimitée ; l'échange de cinq 1 contre
  un 5 ne change rien aux points et n'est pas modélisé.
- Manches : 4 à 2 joueurs, 6 à 3, 4 à 4, 5 à 5, 6 à 6.
- Chaque manche, on mélange les 60 cartes et on en donne 10 à chacun ; le
  reste n'est pas utilisé ni regardé. Le premier donneur est tiré au sort
  (d'après la graine) ; le donneur tourne ensuite vers la gauche.

### Passe [M]

Le donneur regarde sa main et choisit combien de cartes chacun passe (1, 2
ou 3). Chacun choisit en secret ses cartes, puis toutes passent à gauche en
même temps. Personne ne voit qui a déjà choisi.

### Plis [M]

Le joueur à gauche du donneur entame. Il faut fournir la couleur demandée ;
la plus forte carte de cette couleur gagne. Le gagnant entame le pli
suivant.

**À 2 joueurs** [M] : chacun joue deux cartes par pli, une à la fois, en
alternant (entameur, autre, entameur, autre) ; la couleur demandée reste
celle de la première carte. Une main de 10 cartes fait 5 plis.

### Actions de couleur [M]

- ♦ : un diamant de la réserve à son coffre ;
- ♥ : un diamant de la réserve à sa vitrine ;
- ♠ : un diamant de sa vitrine à son coffre (❓ vitrine vide : rien) ;
- ♣ : un diamant de la vitrine d'un autre joueur à la sienne. Si plusieurs
  vitrines en ont, on choisit laquelle (une décision) ; s'il n'y en a
  qu'une, elle est prise d'office ; ❓ si aucune n'en a, rien.

On fait une action, aussitôt :

1. quand on ne peut pas fournir : celle de la couleur qu'on joue ;
2. quand on remporte un pli : celle de la couleur demandée ;
3. en fin de manche, dans l'ordre ♦ ♥ ♠ ♣ : celui qui a pris le plus de
   cartes de la couleur (à égalité, personne ; ❓ personne non plus si
   aucune carte de la couleur n'a été prise) ;
4. en fin de manche : chaque joueur sans pli fait deux actions ♦.

### Fin de partie [M]

Score : chaque point du coffre en vaut 2, chaque point de la vitrine 1. À
égalité, le plus gros coffre ; sinon victoire partagée.

### Options

- `perfect` [M] (« Perfect Diamonds », de 2 à 5 joueurs ; ignorée à 6) :
  à 5 joueurs les 60 cartes, 12 chacun ; à 4 sans les 14 et 15, 13 chacun ;
  à 3 sans les 10 à 15, 12 chacun ; à 2 sans les 9 à 15, 16 chacun.
- `partners` [M] (à 4 ou 6 joueurs ; ignorée sinon) : les partenaires sont
  assis face à face (sièges 0+2 et 1+3 à 4 ; 0+3, 1+4, 2+5 à 6), passent
  leurs cartes l'un à l'autre et partagent un coffre et une vitrine. Les
  majorités de fin de manche comptent les cartes des deux partenaires ;
  un joueur sans pli fait ses deux actions ♦ même si son partenaire en a
  fait. ❓ Une action ♣ prend dans la vitrine d'une autre équipe.

### Ce que voit chacun (site)

- Sa main, les cartes qu'il a passées et reçues ; le pli en cours et le
  dernier ; le nombre de plis et de cartes prises par couleur de chacun
  (les plis sont posés face cachée [M], mais chaque carte a été vue).
- Les vitrines de tous ; [M] le coffre de son équipe seulement (tous à la
  fin). Les coffres ne changent que par des actions publiques ; l'IA, qui
  les déduirait, les connaît.

### IA

ISMCTS générique. La déterminisation redistribue les mains des autres et
les cartes non données, sans couleur qu'un joueur a montré ne pas avoir, et
laisse chez son destinataire ce que l'observateur a passé. Pour la passe,
la recherche ne considère que quelques choix (les plus basses, les plus
hautes, la couleur la plus courte, les plus basses hors ♦). Les simulations
s'arrêtent à la fin de la manche et comparent les scores.

## Parade (`cards-parade`, 2 à 6 joueurs)

Source [R] : règle anglaise de *Parade* (Naoki Homma, Grimpeur, 2008), une
page (copie de l'utilisateur, hors dépôt). Paquet propre : six couleurs
neutres (rouge, bleu, vert, jaune, violet, gris) de 0 à 10, 66 cartes. Les
couleurs de la boîte et ses illustrations ne sont pas reprises : le gris et
le jaune tiennent la place de ses deux dernières couleurs dans les exemples.

### Mise en place [R]

- Le mélange donne 5 cartes à chaque joueur, 6 cartes face visible au
  cortège (de la tête à la queue), le reste forme la pioche.
- ❓ [R] laisse le premier joueur à la table : le siège 0 joue en premier. On
  tourne dans le sens des sièges.

### Un tour [R]

1. Poser une carte de sa main à la **queue** du cortège.
2. Retirer des cartes. Soit `v` la valeur de la carte posée et `n` le nombre
   de cartes du cortège sans elle. Si `n ≤ v`, rien. Sinon on numérote les
   cartes depuis la queue (1 pour la plus proche de la carte posée) ; celles
   de numéro > `v` sont « en mode retrait » (toutes avec un 0). Le joueur
   prend **obligatoirement**, parmi elles, celles de la couleur de la carte
   posée et celles de valeur ≤ `v`. Il n'y a aucun choix. Le cortège se
   resserre.
3. Piocher pour revenir à 5 cartes.

Les cartes prises sont posées devant le joueur, par couleur, visibles de tous.

### Dernier tour [R]

- Il est déclenché quand un joueur a pris des cartes des 6 couleurs, ou quand
  la pioche est épuisée (après la pioche qui la vide).
- 6e couleur : le joueur finit son tour (il pioche), puis chacun, lui compris,
  joue encore un tour sans piocher. Pioche épuisée : chacun joue encore un
  tour sans piocher, à partir du suivant ; celui qui l'a vidée joue en dernier.
- Une 6e couleur prise pendant le dernier tour est sans effet.
- ❓ Chacun finit avec 4 cartes. Si la pioche s'est vidée avant que quelqu'un
  ait pu se compléter, il en a moins (3 au plus bas) : il défausse 2 cartes
  quand même (ou toutes s'il en a 2 ou moins), le reste rejoint ses cartes.

### Fin et décompte [R]

- Chacun choisit 2 de ses cartes à défausser ; les autres rejoignent ses cartes
  prises. Le choix est simultané et secret : les autres ne voient que le
  nombre de cartes et qui a déjà choisi, les cartes défaussées se révèlent à
  la fin de la partie. Seules les cartes prises comptent.
- Points négatifs, couleur par couleur : qui a le plus de cartes de la
  couleur (à égalité, tous ceux-là) perd 1 point par carte ; les autres
  perdent la somme des valeurs de leurs cartes de cette couleur. Qui n'en a
  pas ne perd rien.
- **À 2 joueurs** [R] : la majorité n'existe qu'avec au moins 2 cartes de plus
  que l'autre ; sinon chacun perd la somme de ses valeurs.
- Le moins de points perdus gagne. ❓ [R] ne dit rien d'une égalité : le
  joueur avec le moins de cartes prises passe devant, puis le rang est partagé.
- Les trois décomptes et l'exemple de retrait de [R] sont des tests
  (`tests/parade_rules.rs`).

### Ce que voit chacun (site)

- Sa main, le cortège, la taille de la pioche (pas son ordre), les cartes
  prises de tous, le nombre de couleurs prises, le score provisoire de chacun
  et qui mène chaque couleur ; pour chaque carte de sa main, ce qu'elle lui
  ferait prendre (calculé par le moteur). La main des autres est cachée.

### IA

ISMCTS générique, avec une politique de simulation qui pose la carte qui
prend le moins (une couleur déjà menée coûte peu) et choisit les 2
défausses qui laissent la plus petite perte. À la défausse, la recherche ne
considère que ce choix. La déterminisation redistribue les mains des autres
et la pioche, et fait défausser au hasard ceux qui avaient déjà choisi.

## Bargain Hunter (`cards-bargain-hunter`, 3 ou 4 joueurs)

Source [R]. Paquet propre : 6 couleurs (rouge, bleu, vert, jaune, violet,
gris) de 1 à 9, **chaque carte en deux exemplaires** (108 cartes), plus 2
« Offres irrésistibles » : 110 cartes. Un **objet** est un numéro : la
couleur ne compte pas pour les objets, seulement pour les plis. Pas
d'illustration d'origine.

### Manches et donne [R]

- 6 manches à 3 joueurs, 4 à 4 joueurs. Le donneur tourne vers la gauche
  (numéro de siège croissant).
- On mélange les 110 cartes, on donne 8 cartes à chacun ; le reste forme la
  pioche (réservée aux manches suivantes). Avant de donner une manche
  suivante, la poubelle est mélangée et glissée **sous** la pioche. S'il n'y
  a pas assez de cartes pour 8 chacun, on donne autant que possible, le même
  nombre à tous (❓ si l'on ne peut plus donner une seule carte à chacun, la
  partie passe directement aux derniers grands ménages).
- ❓ Le premier donneur est le dernier siège : le siège 0 choisit son
  aubaine en premier et entame.

### L'aubaine [R]

Seulement avant le premier pli de la première manche : en commençant à
gauche du donneur, chacun pose face visible une carte-objet de sa main (pas
une Offre) : c'est sa **pile d'aubaines**, et le numéro de cette carte est
l'objet qu'il chasse. Plusieurs joueurs peuvent chasser le même objet. La
première manche n'a donc que 7 plis ; les autres 8 (moins si la donne est
réduite). Seule la carte du **dessus** de la pile d'aubaines décide de
l'objet chassé ; les cartes dessous gardent leur valeur.

### La chasse [R]

- Le joueur à gauche du donneur entame avec n'importe quelle carte.
- On fournit la couleur de la première carte (couleur demandée) si on
  peut ; une Offre se joue toujours, quelles que soient la couleur demandée
  et l'atout. ❓ Si une Offre entame, la couleur demandée est celle de la
  première carte de couleur jouée ensuite ; tant qu'il n'y en a pas, on joue
  n'importe quoi.
- Sans la couleur demandée, on joue une autre couleur (ou une Offre) ; **si
  aucun atout n'est encore déclaré dans ce pli**, on déclare aussitôt si
  cette couleur est atout. Un seul atout par pli ; la couleur demandée ne
  peut pas l'être ; une couleur déjà jouée sans être déclarée atout peut
  l'être par un joueur suivant (toutes ses cartes du pli deviennent atout).
  Une Offre ne déclare rien. L'atout ne se reporte pas d'un pli à l'autre.
- Chaque carte existe deux fois : en jouant une carte identique (même
  couleur, même numéro) à une carte du pli, on déclare aussitôt si elle est
  plus haute ou plus basse que la première.
- L'Offre est le plus fort des atouts ; la seconde Offre jouée bat toujours
  la première. Gagne : la plus haute Offre (la dernière jouée), sinon la plus
  haute carte d'atout, sinon la plus haute carte de la couleur demandée. Le
  gagnant entame le pli suivant.
- ❓ Les déclarations font partie de l'action « jouer une carte » : le moteur
  exige celle qui est demandée (atout ou non ; plus haute ou plus basse) et
  refuse toute autre. Elles sont publiques.
- Le gagnant pose sur sa pile d'aubaines, face visible, les cartes du pli
  dont le numéro est celui de la carte du dessus de cette pile (+1 point
  chacune) ; tout le reste, Offres comprises, va face cachée dans son
  **rebut** (−1 point chacune).

### Le grand ménage [R]

Après le dernier pli de chaque manche, en commençant par le gagnant du
dernier pli puis dans l'ordre des sièges, chaque joueur peut vider de son
rebut **toutes** les cartes d'**un seul** objet (ou passer) :

- un minimum de cartes de cet objet va à la poubelle : 3 à 3 joueurs, 2 à
  4 joueurs. S'il n'en a pas assez, toutes y vont ;
- les cartes au-delà de ce minimum vont sur sa pile d'aubaines et cet objet
  devient son aubaine pour la manche suivante. ❓ Si exactement le minimum
  est jeté, il n'y a rien à ajouter : l'aubaine ne change pas ;
- on peut jeter un objet de n'importe quelle taille, y compris celui d'une
  ancienne aubaine ; plusieurs joueurs peuvent jeter le même objet ; les
  Offres ne vont jamais à la poubelle ; on peut passer.

### Fin de partie [R]

Après la dernière manche, chacun fait **deux** grands ménages (deux objets
différents). ❓ Deux passages successifs autour de la table, dans le même
ordre ; un objet vidé n'a plus de carte au rebut, donc « différents » va de
soi. Score : +1 par carte de la pile d'aubaines, −1 par carte du rebut.
❓ Les Offres restent au rebut et comptent −1 chacune (elles ne peuvent pas
être jetées). Égalité : le plus petit rebut gagne ; sinon victoire partagée.

### Ce que voit chacun

Sa main, son rebut en détail, les piles d'aubaines de tous, la taille des
rebuts, de la pioche et de la poubelle, le pli (avec les déclarations) et le
dernier pli. ❓ Le rebut des autres est **caché** (seul son nombre de cartes
est public), comme dans la règle : c'est un jeu de mémoire. Le grand ménage
d'un joueur est public (l'objet vidé, combien de cartes à la poubelle et aux
aubaines).

### IA

Sans recherche (`budget` nul, comme Black Vienna) : la politique de chaque
niveau décide, car le jeu est trop bruité pour qu'une recherche ajoute
quelque chose à une bonne politique. Difficile joue toujours le meilleur
coup de la politique, Moyen en tire un au hasard 15 fois sur 100, Facile 45
fois sur 100. La politique : aubaine = l'objet dont on a le plus
d'exemplaires ; en pli, chaque carte (avec ses déclarations) est estimée en
points (gagner un pli vaut 2 × cartes de son objet − cartes du pli ; ne pas
le gagner : se défausser des hautes cartes et des Offres, nourrir un
adversaire de cartes qui ne sont pas son objet) ; grand ménage = l'objet qui
rapporte le plus (2 × cartes − minimum jeté). `determinize` redistribue les
mains des autres (sans couleur qu'un joueur a montré ne pas avoir), leur
rebut, la pioche et la poubelle, tailles gardées.

## Plotters Inc. (`cards-plotters`, 4 à 6 joueurs)

Source [R]. Paquet propre : quatre couleurs (Bleu, Vert, Rouge, Jaune) de
1 à 21, sans illustration ; aucune option.

### Matériel et donne [R]

- 6 joueurs : les 84 cartes. 5 joueurs : 1–18 en Rouge et Jaune, 1–17 en
  Bleu et Vert (70 cartes). 4 joueurs : 1–14 dans les quatre couleurs
  (56 cartes). Chacun reçoit 14 cartes, donc une manche fait 14 plis.
- Autant de manches que de joueurs ; le donneur passe à gauche à chaque
  manche, les cartes sont remises en jeu et redonnées.
- ❓ Premier entameur de la partie : le siège 0 (le donneur de la première
  manche est le dernier siège). La règle ne dit pas qui entame ensuite : le
  joueur à gauche du donneur.

### Le pli [R]

- L'entameur joue n'importe quelle carte ; sa couleur est l'**atout** du
  pli. Les autres jouent dans le sens horaire. On n'est **pas** obligé de
  fournir l'atout, mais un pli ne contient pas plus de trois couleurs : si
  trois couleurs sont déjà sur la table, on joue l'une d'elles.
- Un joueur qui n'a que des cartes de la quatrième couleur ne peut pas
  jouer : le pli en cours et la manche s'arrêtent aussitôt ; le pli et les
  mains restantes sont écartés sans compter, et la manche est notée avec les
  piles de chacun. Le moteur le constate dès que le joueur précédent a joué.
- **Deux gagnants.** Celui qui a joué le plus fort atout **choisit** la
  moitié arrondie au-dessus des cartes du pli (2 à 4 joueurs, 3 à 5 ou 6).
  Celui qui a joué la plus faible carte hors atout reçoit le reste (2 à 4 ou
  5 joueurs, 3 à 6) ; à valeur égale, la première jouée. Le premier choisit
  par `Pick { cards }` (l'ensemble exact des cartes prises).
- Cas spécial : si tout le pli est de la couleur d'atout, le premier
  gagnant choisit comme d'habitude, l'autre moitié est écartée et c'est lui
  qui entame. Sinon, le second gagnant entame, avec la carte de son choix.

### Piles et couleurs gardées [R]

- Les gagnants rangent leurs cartes en piles ouvertes par couleur.
- Dès qu'un joueur a des cartes dans les **quatre** couleurs, il choisit les
  deux qu'il compte (`Keep { colors }`) : les deux autres piles vont dans sa
  défausse personnelle (face cachée dans la règle). Ensuite, toute carte reçue
  dans une autre couleur va directement dans cette défausse.
- ❓ Si un pli fait atteindre les quatre couleurs aux deux gagnants, le
  premier choisit d'abord. Le choix n'a lieu qu'après le partage du pli.

### Score [R]

- Manche : produit des tailles de ses deux plus grandes piles ouvertes,
  divisé (division entière) par le nombre de ses autres cartes (troisième pile
  ouverte et défausse personnelle). Une seule couleur : 0 ; pas de division
  s'il ne reste rien à diviser. Les exemples de la règle (A 10, B 6, C 14,
  D 7, E 15) sont des tests.
- Le plus haut total après la dernière manche gagne ; ❓ à égalité, la
  victoire est partagée.

### Ce que voit chacun (site)

- ❓ La règle montre les couleurs collectées « mais pas forcément combien » :
  le site montre tout. Les piles ouvertes et la défausse personnelle de chacun
  (chaque carte a été vue en jeu), le pli en cours, les gagnants provisoires
  et le dernier pli. Seules les mains sont cachées.
- Le moteur marque les cartes jouables, le score provisoire de la manche de
  chacun, les totaux et le déroulé des manches (dont la manche arrêtée).

### IA

ISMCTS générique. La déterminisation redistribue les mains des autres
(tout le reste est public). Politique : la meilleure part du pli (ou, à
défaut, la suivante) et la meilleure paire de couleurs d'après le score ;
pour jouer, la carte qui donne le meilleur espoir d'être premier ou second
gagnant, d'après les couleurs visées. Pour le choix de la part, la recherche
ne considère que les six meilleures. Les simulations s'arrêtent à la fin de
la manche et comparent les totaux.
