# Sisyphus — règles implémentées

Source :

- **[R]** Erik Charbonneau, *Sisyphus — The Polyhedral Boulder Game*
  (2024), règle de 6 pages (« SISYPHUS - By Erik Charbonneau.pdf »). Le
  PDF n'est pas copié dans ce dépôt ; le site n'en reprend aucune
  illustration.

Un point que la source ne tranche pas est marqué ❓.

## Matériel [R]

Un jeu de dés polyédriques par joueur. Le d20 est le **rocher** : la face
montrée est son **poids**. Les autres dés — d4, d6, d8, deux d10, d12 —
servent à le pousser. [R] Les deux d10 se lisent de 1 à 10 (le 0 et le
00 valent 10), comme dans *Chum*.

❓ La règle ne donne pas le nombre de joueurs : le site propose 2 à 6, et
une partie solo à part (`sisyphus-solo`).

## Mise en place [R]

Le rocher de chacun pèse 5. Chacun choisit deux de ses dés : sa
**paire**. ❓ Le site fait choisir la paire au premier tour de chacun, et
la lance aussitôt. ❓ Le siège 0 commence.

## Un tour [R]

On lance sa paire, même si elle ne peut pas atteindre le poids.

- **Un pas** : la somme atteint au moins le poids. Le rocher prend 1.
- **Raté** : au choix,
  - **travailler plus dur** : on garde la paire, le rocher prend 3 ;
  - **travailler plus malin** : la paire sort du jeu, le poids ne change
    pas, et l'on choisit une nouvelle paire au tour suivant.

On garde sa paire tant qu'on ne l'a pas abandonnée.

Le rocher est un d20 : son poids ne dépasse pas 20. ❓ Un pas à 20 le
laisse à 20. ❓ Travailler plus dur doit ajouter du poids : à 20, un raté
oblige à travailler plus malin. C'est la lecture de l'exemple de Lisa,
dont la partie s'arrête au premier raté à 20.

❓ Abandonner sa dernière paire est permis, même si on s'épuise ainsi.

## Fin [R]

Sans paire, on est **épuisé** et l'on sort de la partie. Le dernier
joueur qui tient gagne ; le poids des rochers ne compte pas. ❓ Les
autres sont classés dans l'ordre inverse de leur épuisement.

Limite du site : la partie s'arrête après 120 tours par joueur. ❓ Ceux
qui tiennent encore sont alors ex aequo. Comme le poids ne fait que
monter et qu'à 20 chaque raté coûte une paire, cette limite n'est presque
jamais atteinte.

## Solo [R]

On joue jusqu'à l'épuisement. Score : le poids du plus lourd rocher
poussé avec succès. Une fois un rocher de 20 poussé, on continue, et
chaque poussée à 20 rapporte 20. ❓ Le score devient alors 20 fois le
nombre de poussées à 20, le score d'avant étant oublié.

## IA

ISMCTS générique ; les simulations prennent la paire la plus faible qui a
au moins une chance sur deux contre le poids, et travaillent plus dur
tant que la paire garde une chance sur trois contre 3 de plus. Le jeu est
surtout de hasard : Difficile ne bat Facile qu'à 0.60 environ.
