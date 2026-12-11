# 02 — Proposition et architecture (v3, 2026-12-11)

## Problème et utilisateurs
Créer des jeux — et des mods — vite, en reliant des **briques** modifiables à chaud, avec des **agents IA** branchables en quelques clics, sur un moteur Rust rapide. Utilisateur principal : un créateur solo assisté par Claude (Claude Code pilote l'éditeur) ; ensuite des moddeurs.

**Cap v2 (demande du créateur, 2026-12-11)** : quelqu'un **sans aucune connaissance** du domaine fabrique un jeu de A à Z avec SuperbRender et Claude. **Premier test** : un bac à sable physique façon Garry's Mod, où l'on importe ses propres assets (exportés de Unity, d'Unreal, de Blender…), avec un éditeur de code intégré branché sur Claude (MCP ou CLI). Ensuite : serveur multijoueur Rust, mondes à l'échelle d'un GTA, 4K/8K, indicateurs de puissance nécessaire.

**Cap v3 (demande du créateur, 2026-12-11)** : le moteur reste entièrement en Rust, mais le créateur de jeu n'écrit jamais de Rust s'il ne le veut pas. Il place et règle des briques toutes faites, relie des nœuds sans code, ou écrit dans un langage simple qui a exactement les mêmes fonctions que le moteur. Un éditeur complet (assets, outils, mapping) s'inspire de ce qui se fait de mieux : Unreal, Unity, Roblox Studio, Fortnite Creative, Hammer (Source 2), GDevelop.

## Direction retenue
**Ne pas réécrire un moteur de zéro.** SuperbRender = une couche « briques + agents + mods + éditeur » au-dessus de **Bevy** (ECS + rendu) et d'un moteur physique Rust. On ajoute ce qui manque à Bevy (éditeur, briques reliables, mods sandboxés, agents) au lieu de refaire ce qu'il fait déjà bien (rendu, ombres, ECS).

## Décision D1 — base du moteur
| Option | Besoin | Qualité | Sécurité | Coût/complexité | Réversibilité | Total /10 |
|---|---|---|---|---|---|---|
| **A. Bevy + couche SuperbRender** | 9 | 9 | 8 | 8 | 7 | **8.4** |
| B. Fyrox 1.0 + couche | 7 | 8 | 8 | 7 | 6 | 7.2 |
| C. Rust dans Godot (gdext) | 6 | 8 | 7 | 7 | 6 | 6.8 |
| D. De zéro sur wgpu | 8 | ? | 7 | 1 | 9 | 4.0 (des années de travail avant le 1er jeu) |

Choix **A**. Réversible en partie : la logique des briques et les mods WASM ne dépendent pas de Bevy (contrat WIT), seul l'adaptateur change.

## Architecture
```
            ┌──────────── Éditeur (sr_editor, app Bevy) ────────────┐
Claude Code ─MCP─► sr_mcp ─BRP─►│  Graphe de briques · Inspecteur · Play-in-editor    │
                                └──────────────────────┬───────────────┘
   Briques données (BSN, prefabs, assets à chaud) ─────┤
   Briques logiques (graphe → systèmes ECS)  ──────────┤──► sr_core (Bevy ECS, rendu, ombres, physique)
   Briques code = mods WASM (WIT, sandbox) ────────────┤
   Briques agents IA (sr_agents, asynchrones) ─────────┘
```

**Trois niveaux de briques, du plus rapide au plus puissant** — la réponse au « back dynamique » :
1. **Données** : composants, prefabs et scènes BSN rechargés à chaud. Modifier une valeur = instantané.
2. **Graphe** : nœuds reliés visuellement (événement → condition → action), compilés en systèmes ECS. Modifier un lien = sans recompiler.
3. **Code** : modules **WASM** (wasmtime, interface WIT), écrits en Rust ou autre langage, rechargés à chaud, **isolés** (un mod qui plante ne fait pas planter le moteur, budget CPU « fuel », accès limités aux capacités déclarées).
Rust n'ayant pas d'ABI stable, les plugins natifs `.dll` sont réservés au cœur du moteur (compilés), jamais aux briques.

**Agents IA** — deux usages de « sur la base de toi » :
- **Claude construit le jeu** : `sr_mcp` expose l'éditeur en serveur MCP (créer une entité, relier des briques, lancer, capturer). Base existante à évaluer : `bevy_brp_mcp`.
- **PNJ / systèmes pilotés par IA** : une brique `Agent` (composant) = un prompt + une liste d'**outils autorisés** (les mêmes commandes que les briques) + une mémoire. Fournisseurs : API Claude, ou modèle local (Ollama) pour le hors-ligne. L'agent tourne **hors de la boucle de frame** (tâche asynchrone) : il perçoit un instantané du monde, propose des actions, le moteur les valide. Une réponse lente ne fait jamais chuter les FPS. Budget de coût et limites d'appels par agent.
- **Éditeur de code intégré (v2)** : panneau d'édition des scripts WASM, rechargés à chaud ; Claude s'y branche par MCP (`sr_mcp`, sur `bevy_remote`) ou par une CLI (`sr`). Le moteur **génère sa propre documentation pour l'IA** (briques, composants, commandes, contrats WIT) : Claude lit comment le jeu est construit au lieu de le deviner.

**Créer sans savoir coder (v3, 2026-12-11, décisions D9 et D10 proposées)** — Demande du créateur (2026-12-11) : le moteur reste tout en Rust, mais les gens qui font des jeux ne connaissent pas Rust. Ils connaissent au mieux Python ou Lua, et beaucoup ne codent pas du tout. Il faut donc des briques toutes faites dont on règle l'apparence sans toucher la logique (exemple : un HUD), des blocs à relier façon n8n ou Scratch, un langage simple « parallèle » à Rust, et un éditeur complet.

**Quatre niveaux, une seule API.** Chaque niveau fait les mêmes actions du moteur, et Claude (MCP) agit à tous les niveaux :

| Niveau | Pour qui | Comment | Modèle repris |
|---|---|---|---|
| 0 · Placer et régler | tout le monde | glisser-déposer des assets et des **appareils** prêts (HUD, porte, spawner, compteur de score…) dont on règle l'apparence et les paramètres dans un panneau ; la logique est déjà codée | appareils de Fortnite Creative / UEFN, Explorer + Properties de Roblox Studio |
| 1 · Relier | débutant | **graphe de nœuds** : événement → condition → action, chaque nœud est une action du moteur | n8n, Blueprints d'Unreal, feuilles d'événements de GDevelop |
| 2 · Écrire | qui connaît un peu Lua ou Python | **langage simple** avec exactement les mêmes fonctions que les nœuds (une action du moteur = une fonction, même nom, même doc) ; bouton « voir ce graphe en code » | Luau de Roblox, Lua de Garry's Mod |
| 3 · Étendre | développeur | briques Rust (plugins Bevy) | Bevy, mods WASM (D2) |

**D9 — registre d'actions unique (proposé, à figer avant les contrats de S2).** Chaque action du moteur est déclarée une fois en Rust (nom, paramètres typés, doc, exemple). De cette déclaration sont générés : les nœuds du graphe, les fonctions du langage simple, les commandes MCP de Claude et la documentation IA (S4). C'est le contrat des briques : il se fige avec D7 et D8. Sans registre, chaque niveau aurait sa propre API et dériverait.

**D10 — langage simple (proposé, tranché par un essai mesuré en S2).** Contrainte D5 : pas d'interpréteur C/C++ dans la boucle de jeu. Restent deux familles : une VM écrite en Rust, ou un interpréteur exécuté dans le bac à sable WASM (wasmtime, déjà prévu pour les mods par D2).

| Option | Langage connu | D5 | Isolation (critère #3) | Risque principal | Note /10 |
|---|---|---|---|---|---|
| **Lua dans wasmtime** (interpréteur Lua compilé en WASM) | oui (Garry's Mod, Roblox) | oui | oui, le bac à sable des mods | pas de composant Lua prêt à l'emploi ni de mesure publiée : à construire et mesurer | 8 |
| Python dans wasmtime (componentize-py, Bytecode Alliance) | oui, le plus connu | oui | oui | composant lourd (CPython entier), démarrage et coût d'appel inconnus | 7 |
| Rune ou Rhai (VM en Rust) | non, syntaxe à apprendre | oui | limites d'instructions de l'hôte | personne ne connaît ces langages ; Rhai mesuré 2 à 3 fois plus lent que Python 3 par son propre banc | 5 |
| Luau via mlua (bevy_mod_scripting 0.24) | oui | **non** (runtime C++) | erreurs Lua captées, plantage C fatal | contraire à D5 | 4 |

Proposition : **Lua**, exécuté dans wasmtime. L'essai de S2 mesure Lua et Python côte à côte : coût d'un appel vers le moteur, rechargement (< 1 s), taille, mémoire, script qui plante. Le langage ne change rien au registre D9 : changer de langage = changer de générateur.

**Éditeur (niveau 0, à maquetter avant S3).** Ce que le créateur a décrit, à conserver dans les trois maquettes :
- barre latérale d'assets classés par catégories et sous-catégories ;
- barre d'outils en haut ; l'outil de mapping règle la taille de grille en un clic, avec aimantation (repris de Hammer, l'éditeur de Source 2) ;
- panneau de propriétés de l'objet choisi (le « front » d'un appareil) ;
- bouton Jouer pour tester tout de suite.
Briques d'interface : `bevy_egui` 0.43.1 (Bevy 0.20, egui 0.36) avec `egui-snarl` 0.12.0 pour le graphe (la 0.13 demande egui 0.37) ; Bevy 0.20 fournit les widgets `feathers` mais pas d'éditeur.

**Coût sur la roadmap.** Le graphe et l'éditeur passaient en S9 (horizon 3). Ils remontent dans l'horizon 1 : un lot de plus (S4b, graphe de nœuds) et un S3 plus gros (coque d'éditeur et premiers appareils). Le multijoueur (S5) arrive donc un lot plus tard.

**« Mods d'autres jeux »** — lecture retenue : (a) tout jeu fait avec SuperbRender est moddable par conception (briques WASM) ; (b) plus tard, des **exporteurs** vers les formats de mod officiels de jeux ciblés (ex. Minecraft data packs, glTF pour assets). **Non-objectif** : s'injecter ou se brancher dans le binaire d'un autre jeu.

**Import d'assets (v2)** — un asset d'un autre moteur ou d'un autre jeu entre par un **format d'échange** : glTF/GLB d'abord (chargeur glTF de Bevy déjà compilé, rendu d'un vrai `.glb` texturé à vérifier au lot S3 ; exporteurs officiels : glTFast côté Unity, exporteur glTF intégré côté Unreal), FBX ensuite (`ufbx`), USD plus tard (`openusd`). **Limite fixe** : seulement du contenu dont l'utilisateur a les droits (ses créations, assets sous licence qui permet l'usage hors du moteur d'origine) ; **aucune extraction** d'archives protégées d'un jeu, aucun contournement de DRM, pas de lecture des formats natifs `.uasset` ou prefabs Unity (lecteurs Rust non maintenus, conditions de licence non vérifiées).

**Multijoueur (v2, décision D6)** — serveur Rust **headless et autoritaire** : il garde en mémoire la position de toutes les entités, mais n'envoie à chaque joueur que ce qu'il peut percevoir (**pertinence par zone**) et met en sommeil les zones où personne ne regarde (S1 : tous corps posés 2,4 ms par frame contre ~13 ms éveillés). Côté client, Bevy ne dessine déjà pas ce qui sort du champ de la caméra (culling par frustum, par défaut) ; occlusion GPU (`OcclusionCulling`) et niveaux de détail par distance (`VisibilityRange`) sont disponibles et seront branchés. Crates candidates compatibles Bevy 0.20 : `lightyear` 0.31 (gestion d'intérêt ; son intégration physique ne couvre qu'Avian, or D4 a retenu Rapier) ou `bevy_replicon` 0.45 (+ renet, indépendant du moteur physique), départagés par mesure au lot serveur.

**Grands mondes (v2, décision D7 à trancher avant de figer les contrats S2)** — en `f32`, l'écart entre deux positions voisines vaut ~0,06 mm à 1 km de l'origine, ~1 mm à 10 km, ~4 mm à 50 km (avant cumul d'erreurs) : au-delà de quelques km, il faut une **origine flottante**. Piste : `big_space` 0.14 (grille d'entiers + `f32` local, compatible Bevy 0.20) pour le rendu, physique `f32` locale autour des joueurs ; alternative : physique en `f64` (bascule globale, coûte tout le moteur ; variante `f64` de Rapier à vérifier).

**4K / 8K (v2)** — Bevy 0.20 fournit TAA, SMAA, FXAA, affûtage CAS et DLSS (GPU RTX + Vulkan) ; s'y ajoutent la résolution dynamique et la **capture 8K hors écran** (pas besoin d'un écran 8K pour obtenir une image 8K).

**Optimisation** : ECS parallèle, rendu GPU de Bevy, profilage Tracy, tests headless en CI et **mesure de perf locale à chaque brique** (pas de GPU sur les runners CI ; un lot qui dégrade le temps de frame est refusé).

**Scalabilité** : workspace cargo, un crate par module, contrats explicites entre eux (événements, WIT), aucun module ne lit les internes d'un autre.

## Critères d'acceptation (testables)
1-5 : P0 de la v1 · 6-8, 13 et 14 : horizon 1 (bac à sable) · 9-10 : horizon 2 · 11-12 : horizon 3 (docs/03).
1. Scène 3D avec ombres dynamiques et 10 000 corps physiques à ≥ 60 FPS sur la machine de dev (mesuré).
2. Modifier une brique donnée ou un lien du graphe s'applique en < 1 s sans redémarrer.
3. Un mod WASM rechargé à chaud ; un mod qui panique ou boucle est stoppé, le jeu continue.
4. Une brique Agent (Claude) pilote un PNJ ; temps de frame p99 inchangé (±5 %) pendant les appels.
5. Claude Code, via MCP, crée une scène jouable (entité + physique + brique) de bout en bout.

Ajoutés en v2 (« non mesuré » tant qu'un lot ne l'a pas prouvé ; les seuils chiffrés sont des propositions, à valider par le créateur) :
6. **Tous les PC Windows** : un adaptateur graphique est trouvé sur chaque chemin (GPU dédié, iGPU, rendu logiciel) sans plantage brut ; l'exe livré n'importe que des DLL système (aucun runtime à installer) ; réglages adaptés au matériel avec un plancher de temps de frame mesuré par chemin. — non mesuré
7. **Import** : un `.glb` exporté de Unity (glTFast) et un d'Unreal (exporteur glTF) deviennent des objets physiques du bac à sable en moins de 2 minutes, matériaux PBR conservés. — non mesuré
8. **Bac à sable** : faire apparaître, saisir, déplacer, figer, souder des objets ; annuler ; sauvegarder et recharger la scène. — non mesuré
9. **Serveur** : un serveur headless tient 10 000 entités et 16 clients puis 64 à 60 Hz (p99 du tick < 16,67 ms) ; le débit par client dépend de ce qu'il perçoit, pas de la taille du monde. — non mesuré
10. **Indicateurs de puissance** : l'éditeur estime CPU, GPU, VRAM, RAM et débit serveur nécessaires d'une scène à ±25 % de la mesure, sur 3 configurations. — non mesuré
11. **Monde géant** : une carte de 16 × 16 km traversée à 300 km/h sans frame > 33 ms, précision 1 mm partout. — non mesuré
12. **4K / 8K** : 4K à p99 ≤ 16,67 ms sur RTX 5070 Ti dans la scène du bac à sable ; capture 8K en une commande. — non mesuré
13. **Sans connaissance** : une personne qui n'a jamais fait de jeu crée un mini-jeu jouable en moins d'1 h avec Claude. — non mesuré (test utilisateur)

Ajouté en v3 :
14. **Une action, quatre formes** : chaque action du registre D9 existe comme nœud, comme fonction du langage simple, comme commande MCP et dans la documentation IA. Un test automatique vérifie qu'une même logique (par exemple « touche E → ouvrir la porte ») écrite en nœuds et en langage simple donne le même résultat. Un appareil prêt (HUD) se règle sans code. — non mesuré

## Non-objectifs
Moteur de rendu maison · consoles et mobile · injection dans d'autres jeux · extraction d'assets protégés ou lecture des formats natifs Unity/Unreal · marketplace de mods. (Le multijoueur, non-objectif en v1, entre dans le périmètre en v2 : décision D6.)

## Risques
Bevy 0.x casse son API à chaque version (mitigation : adaptateur isolé dans `sr_core`) · Component Model WASM jugé lent pour des appels très fréquents (mitigation : appels par lot, mesure au lot S2) · coût des appels LLM (budgets par agent).
