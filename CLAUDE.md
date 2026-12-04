# CLAUDE.md

ludo-rs : plateforme de jeux traditionnels. Moteur Rust (`crates/ludo-core`, `games/*`), pont WASM (`crates/ludo-wasm`), site React (`web/`).

## Commandes
- `cargo test --workspace --release` : règles, conformance, IA.
- `cargo fmt --all` et `cargo clippy --workspace --all-targets -- -D warnings` avant chaque commit.
- `cargo run --release -p ludo-cli -- arena yavalath 200 hard easy` : Difficile doit marquer ≥ 0.80 contre Facile (0.94 mesuré).
- `cargo run --release -p ludo-cli -- arena pairs-continuous 400 hard easy` : Difficile doit marquer ≥ 0.55 contre Facile (0.82 mesuré ; 0.60 à 4 joueurs, où le hasard pèse plus).
- `cargo run --release -p ludo-cli -- arena pairs-auberge 400 hard easy` : Difficile doit marquer ≥ 0.55 contre Facile (0.72 mesuré ; 0.74 à 4 joueurs).
- `cargo run --release -p ludo-cli -- arena pairs-ghost-town 400 hard easy` : Difficile doit marquer ≥ 0.55 contre Facile (0.76 mesuré, à 2 comme à 4 joueurs).
- `… arena <jeu> … [joueurs] --config '<json>'` : même mesure avec des options, par exemple `cargo run --release -p ludo-cli -- arena pairs-ghost-town 200 hard easy --config '{"hands":2}'`.
- `cargo run --release -p ludo-cli -- arena pairs-zombie-life 400 hard easy 3` : Difficile doit marquer ≥ 0.55 contre Facile (0.96 mesuré à 3 joueurs).
- `cargo run --release -p ludo-cli -- arena pairs-goblin-poker 400 hard easy 3` : Difficile doit marquer ≥ 0.55 contre Facile (0.70 mesuré à 3 joueurs).
- `cargo run --release -p ludo-cli -- arena pairs-to-the-moon 96 hard easy` : Difficile doit marquer ≥ 0.55 contre Facile (1.00 mesuré à 2 comme à 4 joueurs ; ~100 s CPU par partie de 6 manches, d'où 96 parties plutôt que 400).
- `cargo run --release -p ludo-cli -- arena pairs-deadfall 400 hard easy` : Difficile doit marquer ≥ 0.55 contre Facile (0.74 mesuré ; 0.65 à 4 joueurs, 0.59 à 7).
- `cargo run --release -p ludo-cli -- arena pairs-captains-orders 400 hard easy` : Difficile doit marquer ≥ 0.55 contre Facile (0.57 mesuré à 4 joueurs, 0.60 à 8 ; Facile lit aussi les gestes). Lecture contre ancienne IA : voir la spec Pairs, section 16.
- `cargo run --release -p ludo-cli -- arena pairs-pendleton 100 hard easy` : Difficile doit marquer ≥ 0.55 contre Facile (0.93 mesuré ; ~55 s pour 100 parties de 100 points).
- `cargo run --release -p ludo-cli -- arena pairs-kitty 200 hard easy 4` : Difficile doit marquer ≥ 0.55 contre Facile (0.69 mesuré à 4 joueurs, 0.69 à 3, 0.58 à 6).
- `cargo run --release -p ludo-cli -- arena pairs-octopus 200 hard easy 4` : Difficile doit marquer ≥ 0.55 contre Facile (0.82 mesuré à 4 joueurs, 0.78 à 6).
- `cargo run --release -p ludo-cli -- arena pairs-port 200 hard easy` : Difficile doit marquer ≥ 0.55 contre Facile (0.87 mesuré ; 0.75 à 5 joueurs).
- `cargo run --release -p ludo-cli -- arena pairs-starboard 400 hard easy 3` : Difficile doit marquer ≥ 0.55 contre Facile (0.59 mesuré à 3 joueurs, 0.57 à 2, 0.65 à 6).
- `cargo run --release -p ludo-cli -- arena pairs-sweep 200 hard easy 3` : Difficile doit marquer ≥ 0.55 contre Facile (0.70 mesuré à 3 joueurs, 0.61 à 5).
- `cargo run --release -p ludo-cli -- arena pairs-rocket 400 hard easy` : Difficile doit marquer ≥ 0.55 contre Facile (0.73 mesuré ; 0.70 à 4 joueurs).
- `cargo run --release -p ludo-cli -- arena pairs-monster 200 hard easy 4` : Difficile doit marquer ≥ 0.55 contre Facile (0.68 mesuré à 4 joueurs comme à 6).
- `cargo run --release -p ludo-cli -- arena pairs-troll-guts 400 hard easy 5` : Difficile doit marquer ≥ 0.55 contre Facile (0.58 mesuré à 5 joueurs, 0.61 à 3 ; jeu très chaotique).
- `cargo run --release -p ludo-cli -- arena pairs-blackstone 200 hard easy` : Difficile doit marquer ≥ 0.55 contre Facile (0.74 mesuré ; 0.67 à 5 joueurs).
- `cargo run --release -p ludo-cli -- arena pairs-horn-of-plenty 200 hard easy` : Difficile doit marquer ≥ 0.55 contre Facile (0.84 mesuré ; 0.82 à 4 joueurs ; ~2 min 30 pour 200 parties).
- `cargo run --release -p ludo-cli -- arena pairs-the-judge 200 hard easy` : Difficile doit marquer ≥ 0.55 contre Facile (0.75 mesuré, à 2 comme à 4 joueurs).
- `cargo run --release -p ludo-cli -- arena pairs-bread-basket 200 hard easy` : Difficile doit marquer ≥ 0.55 contre Facile (0.995 mesuré à 2 joueurs, 0.931 à 4).
- `cargo run --release -p ludo-cli -- arena pairs-the-cave 200 hard easy` : Difficile doit marquer ≥ 0.55 contre Facile (0.818 mesuré à 2 joueurs, 0.692 à 4).
- `cargo run --release -p ludo-cli -- arena pairs-pickup 200 hard easy` : Difficile doit marquer ≥ 0.55 contre Facile (0.667 mesuré à 2 joueurs, 0.633 à 4).
- `cargo run --release -p ludo-cli -- arena pairs-market-day 200 hard easy` : Difficile doit marquer ≥ 0.55 contre Facile (0.935 mesuré à 2 joueurs, 0.718 à 4).
- `cargo run --release -p ludo-cli -- arena cards-president 200 hard easy 4` : Difficile doit marquer ≥ 0.55 contre Facile (0.87 mesuré ; 0.85 avec `--config '{"revolution":true,"jokers":"Wild"}'`).
- `cargo run --release -p ludo-cli -- arena cards-collusion 200 hard easy 4` : Difficile doit marquer ≥ 0.55 contre Facile (0.70 mesuré ; ~140 s pour 200 parties).
- `cargo run --release -p ludo-cli -- arena cards-lamarckian 200 hard easy` : Difficile doit marquer ≥ 0.55 contre Facile (0.887 mesuré à 2 joueurs ; 0.787 à 4 sur 100 parties ; ~5 min pour 200 parties).
- `cargo run --release -p ludo-cli -- arena cards-hattrick 100 hard easy 4` : Difficile doit marquer ≥ 0.55 contre Facile (0.967 mesuré à 4 joueurs, 0.881 à 6 ; ~100 s pour 100 parties à 4).
- `cargo run --release -p ludo-cli -- arena cards-david-goliath 200 hard easy 4` : Difficile doit marquer ≥ 0.55 contre Facile (0.710 mesuré à 4 joueurs ; 0.713 à 3 et 0.791 à 6 sur 100 parties ; ~45 s pour 200 parties à 4). `determinize` respecte les couleurs qu'un joueur n'a pas fournies.
- `cargo run --release -p ludo-cli -- arena cards-cobras 200 hard easy` : Difficile doit marquer ≥ 0.55 contre Facile (0.943 mesuré à 2 joueurs, 0.803 à 4 ; 0.699 à 5 sur 100 parties, ~55 s).
- `cargo run --release -p ludo-cli -- arena cards-nein-nimmt 200 hard easy` : Difficile doit marquer ≥ 0.55 contre Facile (0.932 mesuré ; 2 joueurs seulement ; ~35 s pour 200 parties).
- `cargo run --release -p ludo-cli -- arena cards-crisps 200 hard easy` : Difficile doit marquer ≥ 0.55 contre Facile (0.950 mesuré ; 2 joueurs seulement ; ~100 s pour 200 parties). `evaluate` coupe à la fin de la donne et estime la partie d'après les scores.
- `cargo run --release -p ludo-cli -- arena cards-gachapon-trick 200 hard easy` : Difficile doit marquer ≥ 0.55 contre Facile (0.880 mesuré à 2 joueurs ; 0.720 à 4 sur 100 parties ; ~5 min pour 200 parties à 2, ~50 s pour 100 à 4). `search_actions` écarte les remboursements en cours de manche ; `evaluate` coupe à la fin de la manche.
- `cargo run --release -p ludo-cli -- arena cards-inflation 200 hard easy 3` : Difficile doit marquer ≥ 0.55 contre Facile (0.682 mesuré à 3 joueurs ; 0.673 à 4 sur 100 parties ; ~30 s pour 200 parties à 3).
- `cargo run --release -p ludo-cli -- arena cards-american-bookshop 200 hard easy 3` : Difficile doit marquer ≥ 0.55 contre Facile (0.799 mesuré à 3 joueurs ; 0.685 à 5 sur 100 parties ; ~35 s pour 200 parties à 3). La fin de manche est simultanée (cartes ajoutées face cachée).
- `cargo run --release -p ludo-cli -- arena texas-demons 200 hard easy` : Difficile doit marquer ≥ 0.55 contre Facile (0.920 mesuré à 2 joueurs ; 0.620 à 4 sur 100 parties, où le partenaire Facile pèse ; ~2 min pour 200 parties à 2). 2 ou 4 joueurs seulement (`check_config`).
- `cargo run --release -p ludo-cli -- arena bantu 200 hard easy` : Difficile doit marquer ≥ 0.55 contre Facile (0.95 mesuré à 2 joueurs ; 0.89 à 4 joueurs sur 60 parties, `arena bantu 60 hard easy 4`, une partie à 4 durant ~440 coups). Plateau : `scripts/bantu-board.py <règle.pdf> <dossier>` régénère `games/bantu/src/board_data.rs` depuis le PDF (hors dépôt), puis `UPDATE_BOARD_JSON=1 cargo test -p bantu` met à jour `web/src/games/bantu/board.json`.
- `cargo run --release -p ludo-cli -- arena pennywise 200 hard easy` : Difficile doit marquer ≥ 0.55 contre Facile (0.965 mesuré ; 0.856 à 4 joueurs ; ~70 s pour 200 parties).
- `cargo run --release -p ludo-cli -- arena monad 200 hard easy` : Difficile doit marquer ≥ 0.55 contre Facile (0.767 mesuré ; 0.865 à 4 joueurs sur 100 parties ; ~3 s par partie à 2 joueurs).
- `cargo run --release -p ludo-cli -- arena nyse 100 hard easy` : Difficile doit marquer ≥ 0.55 contre Facile (1.000 mesuré à 2 joueurs ; 0.925 à 5 sur 60 parties ; Difficile contre Moyen 0.683 ; ~1 min 40 pour 100 parties à 2 sur 12 cœurs). 2 à 10 joueurs ; les couleurs des mains sont publiques, seules les marques sont cachées (`determinize` les redistribue par couleur).
- `cargo run --release -p ludo-cli -- arena volltreffer 200 hard easy 3` : Difficile doit marquer ≥ 0.55 contre Facile (0.917 mesuré à 3 joueurs ; 0.865 à 5 sur 100 parties ; ~25 s pour 100 parties à 3).
- `cargo run --release -p ludo-cli -- arena black-vienna 200 hard easy 3` : Difficile doit marquer ≥ 0.55 contre Facile (0.70 mesuré à 3 joueurs, 0.64 à 5 ; Moyen contre Facile 0.68 ; Difficile contre Moyen 0.54 à 3, 0.52 à 5). Pas de recherche : la politique de chaque niveau décide (`Heuristics::policy_action`).
- `cargo run --release -p ludo-cli -- arena cryptide 200 hard easy 3` : Difficile doit marquer ≥ 0.55 contre Facile (0.99 mesuré à 3 joueurs comme à 5 ; 1.00 et 0.98 avec `--config '{"mode":"Advanced"}'` ; Moyen contre Facile 0.99 à 3, 0.94 à 5 ; Difficile contre Moyen 0.54 à 4). Pas de recherche : Moyen suit Cryptid-Bot (combinaisons d'indices distincts qui désignent une seule case), Difficile y ajoute les garanties du générateur (à 3 joueurs il joue comme Moyen). L'IA ne fouille pas pendant le premier tour de table [U] : à 3 joueurs, elle gagnait sinon souvent avant que les autres aient joué.
- `cargo run --release -p ludo-cli -- arena black-pot 200 hard easy` : Difficile doit marquer ≥ 0.55 contre Facile (0.850 mesuré ; 0.678 à 4 joueurs sur 60 parties ; ~25 min pour 200 parties sur 12 cœurs). 2 ou 4 joueurs seulement (`check_config`). L'IA ne joue jamais « Je ne trouve pas » ; `search_actions` présélectionne les coups par la valeur de leurs cases, puis en garde 12 plus le coup à 0 pion.
- `cargo run --release -p ludo-cli -- arena manoever 200 hard easy` : Difficile doit marquer ≥ 0.55 contre Facile (0.985 mesuré ; 0.912 à 4 joueurs sur 40 parties ; ~11 s par partie à 2 joueurs, 35 min pour 200). Plateau : `scripts/manoever-board.py <règle.pdf> <dossier>` régénère `games/manoever/src/board_data.rs` depuis le PDF (hors dépôt) et une image de contrôle, puis `UPDATE_BOARD_JSON=1 cargo test -p manoever` met à jour `web/src/games/manoever/board.json`.
- `cargo run --release -p ludo-cli -- arena siberian-dice 200 hard easy` : Difficile doit marquer ≥ 0.55 contre Facile (1.000 mesuré ; Moyen contre Facile 1.000 et Difficile contre Moyen 0.817 sur 60 parties ; ~4 min pour 200 parties sur 12 cœurs). 2 joueurs seulement, règle de base sans variantes.
- `cargo run --release -p ludo-cli -- arena black-hole 200 hard easy` : Difficile doit marquer ≥ 0.55 contre Facile (0.915 mesuré ; 0.948 avec `--config '{"order":"Free"}'`, 0.897 avec `'{"order":"Random"}'`).
- `cargo run --release -p ludo-cli -- arena corporation 200 hard easy` : Difficile doit marquer ≥ 0.55 contre Facile (0.995 mesuré ; 0.989 à 4 joueurs sur 60 parties ; 1.000 avec `--config '{"table":"Random"}'` sur 60 ; ~5 min pour 200 parties à 2).
- `cargo run --release -p ludo-cli -- arena tigre-euphrate 24 hard easy 3` : Difficile doit marquer ≥ 0.55 contre Facile (0.896 mesuré à 3 joueurs ; ~8 min 30 pour 24 parties sur 12 cœurs, ~2,5 s par coup Difficile). `search_actions` garde 12 coups classés par `heuristics::ranked`, qui joue aussi les simulations ; `evaluate` coupe après 5 décisions par joueur. Plateau relevé dans `src/board.rs` (❓ à vérifier sur la boîte).
- `cargo run --release -p ludo-cli -- arena tigre-euphrate-cartes 200 hard easy` : Difficile doit marquer ≥ 0.55 contre Facile (0.960 mesuré à 2 joueurs, 0.961 à 4 sur 60 parties ; ~16 min pour 200 parties à 2). Jeu de cartes, distinct du plateau ; `search_actions` garde 12 actions classées par `candidates` (un emplacement par chef et par royaume), `evaluate` coupe après deux tours de table.
- `cargo run --release -p ludo-cli -- arena enemy-chocolatier 40 hard easy` : Difficile doit marquer ≥ 0.55 contre Facile (0.925 mesuré à 2 joueurs, 0.867 à 4 sur 40 parties ; ~2 min 30 pour 40 parties à 2). Plateau : `scripts/chocolatier-board.py` (lancer avec `uv run --with numpy --with scipy --with pillow --with scikit-image`) régénère `games/enemy-chocolatier/src/board_data.rs` et `web/src/games/enemy-chocolatier/board.json` depuis le PDF des planches (hors dépôt) ; le relevé des maisons est dans le script.
- `cargo run --release -p ludo-cli -- arena kurote 100 hard easy` : Difficile doit marquer ≥ 0.80 contre Facile (1.000 mesuré ; Difficile contre Moyen 0.900 sur 40 ; ~3 min 20 pour 100 parties sur 12 cœurs). 2 joueurs, sans option. Nulle après 80 tours sans capture (limite du site).
- `cargo run --release -p ludo-cli -- arena twixt 24 hard easy` : Difficile doit marquer ≥ 0.80 contre Facile (1.000 mesuré ; Moyen contre Facile 1.000 sur 40, Difficile contre Moyen 0.833 sur 12 ; ~18 min pour 24 parties sur 12 cœurs : Difficile évalue le réseau 48 fois par coup, ~110 ms chacune). Le réseau de twixtbot vit dans `web/src/engine/twixt-net-f16.bin`, produit par `scripts/twixt-export.py` (voir son en-tête) ; `games/twixt/tests/net.rs` le compare à PyTorch.
- `cargo run --release -p ludo-cli -- arena wu-hsing 200 hard easy` : Difficile doit marquer ≥ 0.55 contre Facile (0.963 mesuré à 2 joueurs, 0.902 à 4 sur 100 parties ; ~3 min pour 200 parties à 2 sur 12 cœurs). Difficile coupe ses simulations après deux tours (`evaluate`) et ne fouille que les 12 poses qui rapportent le plus ; Moyen joue la meilleure pose immédiate.
- `cargo run --release -p ludo-cli -- arena madcap 200 hard easy` : Difficile doit marquer ≥ 0.55 contre Facile (0.930 mesuré ; 2 joueurs seulement, information complète une fois les 12 dés lancés ; ~25 s pour 200 parties).
- `cargo run --release -p ludo-cli -- arena ducks-in-a-bucket 200 hard easy 4` : Difficile doit marquer ≥ 0.55 contre Facile (0.665 mesuré à 4 joueurs ; 0.600 à 2, deux manches seulement où le hasard domine ; 0.705 à 2 avec `--config '{"laps":3}'` ; ~25 s pour 200 parties à 2).
- `cargo run --release -p ludo-cli -- arena my-cabbages 200 hard easy` : Difficile doit marquer ≥ 0.55 contre Facile (0.738 mesuré à 2 joueurs, 0.613 à 4 ; ~35 s pour 200 parties à 2). Mécanique seulement, sans les noms de la licence d'origine.
- `cargo run --release -p ludo-cli -- arena frousse 200 hard easy` : Difficile doit marquer ≥ 0.55 contre Facile (0.825 mesuré à 2 joueurs, 0.683 à 4 ; ~6 s pour 200 parties). Mécanique seulement d'un jeu de stop-ou-encore, sans le nom ni les illustrations d'origine.
- `cargo run --release -p ludo-cli -- arena silver-screen 200 hard easy` : Difficile doit marquer ≥ 0.55 contre Facile (0.900 mesuré à 2 joueurs ; 0.680 à 4 sur 100 parties ; ~2 min 30 pour 200 parties à 2 sur 12 cœurs). `search_actions` ne garde que quelques enchères et, pour un film, les 8 meilleurs (main ≤ 8 cartes) ou le plus fort de chaque couleur ; `evaluate` coupe à la fin de la saison.
- `cargo run --release -p ludo-cli -- arena chum 200 hard easy` : Difficile doit marquer ≥ 0.55 contre Facile (0.750 mesuré à 2 joueurs, 0.678 à 4 ; quelques secondes pour 200 parties). Jeu de dés, `shared_screen` (seules les relances à venir sont cachées).
- `cargo run --release -p ludo-cli -- arena cards-hodge-podge 200 hard easy 4` : Difficile doit marquer ≥ 0.55 contre Facile (0.713 mesuré ; 0.673 avec `--config '{"ringers":true}'` sur 100 parties ; ~2 min pour 200 parties). 4 joueurs seulement, en équipes (0+2 contre 1+3).
- `cargo test -p five-by-fifteen --release` : 5×15, jeu solo (pas d'IA à mesurer).
- `cargo run --release -p ludo-cli -- play yavalath 2 medium` : partie en terminal.
- Web : `./scripts/build-wasm.sh` (ou `dev`), puis `cd web && pnpm dev` / `pnpm test` / `pnpm build`.

## Principes
- **Le moteur possède toute la logique.** `ludo-wasm`, `ludo-cli` et `web/` affichent et envoient des actions. Toute valeur dérivée dont l'UI a besoin est calculée par le jeu et placée dans sa `View`.
- **`ludo-core` et `games/*` restent natifs** : jamais de `wasm-bindgen`, `js-sys`, `web-sys`. Un futur serveur les réutilisera tels quels (rejeu du `MatchLog`).
- **`apply` renvoie `Illegal` sans modifier l'état**, ne panique jamais sur une entrée.
- **Information cachée** : `view` ne contient jamais la graine ni les données cachées d'un autre siège ; `determinize` redistribue tout ce que l'observateur ne voit pas. La conformance le vérifie.
- **P2P, l'hôte fait autorité** (`web/src/session/`) : un invité ne reçoit que `updateFor(snapshot, son siège)`. Incrémenter `PROTOCOL_VERSION` (`protocol.ts`) à tout changement du protocole. PeerJS encode en binaire : un champ `undefined` arrive `null` ; ne jamais envoyer `undefined`, et lire `null` comme absent.
- **Langues** : tout texte affiché passe par `web/src/i18n/` (`fr.ts` fait référence, `en.ts` est typé dessus : une traduction manquante casse `tsc`) ; un texte que l'hôte envoie à un invité voyage comme un code que l'invité traduit (`RejectReason`, sièges IA et places libres par nature). Les messages `Illegal` du moteur, les plateaux et les rappels de règles restent en français tant que leur jeu n'est pas traduit.
- Changer un type sérialisé d'un jeu impose de mettre à jour `web/src/games/<id>/types.ts` dans le même changement.
- **Même écran (hot seat)** : le lobby propose « Humain (même écran) » quand `Game::shared_screen()` est vrai, par défaut pour un jeu sans information cachée. Un jeu dont les données cachées le sont pour tous (dés à venir, réserve mélangée) le déclare : Siberian Dice, Black-Pot, Manöver, Black Hole. La conformance vérifie que ce qu'un siège ne voit pas ne change la vue d'aucun autre. Jamais pour un jeu à main secrète.
- **Attente visible** : si le simple fait d'être sollicité est une information (qui peut appeler une défausse au Riichi), le jeu restreint `visible_pending` ; l'hôte n'envoie à chacun que cette attente et les chronos correspondants.
- **Riichi** : `games/riichi` enveloppe `riichienv-core` (épinglé `=0.4.10`). Son état se sérialise par rejeu ; le résultat d'une main se lit avant le `step` (riichienv l'efface aussitôt). Monter de version = relancer toute la suite, dont `reported_points_match_the_engine_payments` et la conformance.
- `getrandom` 0.4 (`wasm_js`) n'est déclaré que dans `crates/ludo-wasm`.
- **IA** : un jeu au grand nombre de coups restreint la recherche avec `Heuristics::search_actions` (coups sensés) plutôt que de toucher à l'ISMCTS générique. Tout changement d'IA se mesure avec `ludo arena` (parallèle), Yavalath compris.
- **Pairs** : `games/pairs` porte tous les jeux du deck Pairs, un module par jeu, le matériel commun dans `deck.rs`. La graine des remélanges vit dans le `Supply` : il ne va jamais dans une vue, et `determinize` appelle `redeal_hidden`. Les mélanges du moteur utilisent `ChaCha8Rng`, jamais `SmallRng` (générateur différent en wasm32 et en natif : un journal du navigateur ne se rejouerait pas) ;  `the_deal_of_a_seed_is_pinned` fige la donne. Même raison : ne jamais tirer un `usize` (`gen_range(0..v.len())`), tirer un `u32` et le convertir.
- **Règles** : chaque jeu a un `RULES.md` qui cite sa source ([R]…) ; un point non tranché est marqué ❓. Toute modification de règle met à jour `RULES.md`, le moteur et un test ensemble.

## Ajouter un jeu
1. `games/<id>/` : implémenter `Game`, `Determinize`, `Heuristics` ; `RULES.md` sourcé ; tests de règles ; `tests/conformance.rs` qui appelle `ludo_core::conformance::check::<G>()` pour chaque nombre de joueurs.
2. `crates/ludo-registry/src/lib.rs` : un `static` et une entrée dans `GAMES` ; ajouter la dépendance dans son `Cargo.toml` et dans le workspace.
3. `web/src/games/<id>/types.ts` + `Board.tsx`, et une entrée dans `web/src/games/registry.ts`.
4. `ludo-cli arena <id> …` pour vérifier que l'IA tient la route.

Un **jeu solo** (onglet Solo de l'accueil, `#/solo`) : `min_players = max_players = 1`, et `solo: "automaton"` (contre un automate) ou `"puzzle"` dans son entrée de `web/src/games/registry.ts`. Son salon n'a ni sièges ni hébergement ; « Annuler » passe par `assist.takeBack()`. Pas de seuil `arena` : les tests de règles suffisent.

## Ajouter un jeu Pairs
Comme « Ajouter un jeu », mais sans nouvelle crate :
1. `games/pairs/src/<jeu>/` : `mod.rs` (règles, `Game`), `view.rs`, `determinize.rs`, `heuristics.rs`, `testing.rs` ; `pub mod <jeu>;` et la réexportation dans `games/pairs/src/lib.rs`. Le matériel vient de `deck.rs` (`Rank`, `Supply`, `pair_in`…) : l'étendre là plutôt que de le recopier.
2. Une section dans `games/pairs/RULES.md` ; `tests/<jeu>_rules.rs` ; un cas dans `tests/conformance.rs` pour chaque nombre de joueurs.
3. `crates/ludo-registry/src/lib.rs` : un `static` et une entrée dans `GAMES`.
4. `web/src/games/pairs/<jeu>/types.ts` + `Board.tsx` (cartes et table : `../cards.tsx`), un test dans `__tests__/`, une entrée dans `web/src/games/registry.ts` avec son rappel de règles (`web/src/games/pairs/rules.ts`, à garder d'accord avec `RULES.md`). L'accueil trie les jeux par nom ; `hidden: true` retire un jeu de l'accueil (Riichi, pour l'instant).
5. `ludo-cli arena pairs-<jeu> 400 hard easy`, et la ligne correspondante dans « Commandes ».

## Ajouter un jeu de cartes classique
Comme « Ajouter un jeu Pairs », dans `games/cards` :
1. `games/cards/src/<jeu>/` : `mod.rs`, `view.rs`, `determinize.rs`, `heuristics.rs`, `testing.rs` ; `pub mod <jeu>;` et la réexportation dans `games/cards/src/lib.rs`. Le paquet vient de `deck.rs` (`Card`, `Face`, `pack_52`/`pack_32`/`pack_54`, `deal_evenly`, `redeal`) : l'étendre là plutôt que de le recopier. L'ordre des valeurs appartient au jeu.
2. Une section dans `games/cards/RULES.md` ; `tests/<jeu>_rules.rs` ; un cas dans `tests/conformance.rs` par nombre de joueurs et par variante.
3. Les options passent par `Game::options` et `check_config`, avec leurs libellés dans `web/src/games/options.ts`.
4. `crates/ludo-registry/src/lib.rs` : un `static` et une entrée dans `GAMES`.
5. `web/src/games/cards/<jeu>/` : `types.ts`, `Board.tsx` (cartes : `../PlayingCard`), `rules.ts`, un test dans `__tests__/`, une entrée `family: "cards"` dans `web/src/games/registry.ts`.
6. `ludo-cli arena cards-<jeu> 200 hard easy`, et la ligne correspondante dans « Commandes ».
