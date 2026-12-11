# 03 — Plan de sprints (v3, 2026-12-11)

Le moteur grandit brique par brique (docs/04). Chaque lot = une tranche testable, vérifiée et notée avant le suivant. La v2 réordonne le plan autour du **premier test : un bac à sable façon Garry's Mod** (docs/02, cap v2). Les critères sont ceux de docs/02. La **v3** remonte l'éditeur et le no-code dans l'horizon 1 (demande du créateur : créer sans savoir coder) : S3 grossit, un lot S4b s'ajoute, le multijoueur arrive un lot plus tard.

## Horizon 1 — bac à sable jouable en solo (P0)
| Lot | Contenu | Critère | État |
|---|---|---|---|
| S0 | Rust + workspace cargo + `sr_core`, CI (fmt, clippy, tests, audit, secrets) | build vert en CI | fait, poussé (PR à ouvrir) |
| S1 | Briques 0-2 (docs/04) : socle, lumières + ombres, physique (Rapier contre Avian mesurés, D4) | #1 | vérifié (8,5/10), poussé (PR à ouvrir) |
| S1b | Tous les PC Windows : mesure de base (GPU dédié, iGPU, rendu logiciel, DX12/Vulkan, 4 threads, ombres on/off), adaptateur trouvé partout sans plantage brut, exe sans runtime à installer, qualité automatique selon le matériel, **décision D4** (tranchée : Rapier) | #6 | fait sur la branche `feat/s1b-tout-pc` (PR à ouvrir) : brique physique sur Rapier, cascades d'ombre selon le GPU, exe sans runtime contrôlé en CI, vérificateur 8,25 après 2 boucles. Reste : Windows neuf sans GPU (Windows Sandbox), vrai petit CPU |
| S2 | Système de briques : données à chaud + mods WASM (WIT, sandbox, rechargement). **Avant de figer les contrats** : D7 coordonnées (origine flottante), D8 autorité (serveur headless) et **D9 registre d'actions unique** ; essai mesuré du langage simple (**D10** : Lua contre Python, tous deux dans wasmtime) | #2, #3, #14 | — |
| S3 | Bac à sable v0 + **coque d'éditeur** : barre latérale d'assets par catégories, barre d'outils, outil de mapping avec taille de grille et aimantation, panneau de propriétés, bouton Jouer ; premiers **appareils prêts** (HUD, spawner, porte, score) réglés sans code ; import glTF/GLB par glisser-déposer (Unity, Unreal, Blender), saisir / déplacer / figer / lancer, souder et charnière, annuler, sauvegarder / recharger — 3 maquettes d'interface avant | #7, #8, #14 | — |
| S4 | Claude et le langage simple : serveur MCP (`sr_mcp`), CLI `sr`, documentation IA générée depuis le registre D9, éditeur de code intégré dans le langage choisi en D10 (mêmes fonctions que les nœuds), rechargement à chaud | #5, #13, #14 | — |
| S4b | **Graphe de nœuds sans code** façon n8n / Blueprints : chaque nœud est une action du registre, événement → condition → action, bouton « voir en code » | #2, #13, #14 | — |

## Horizon 2 — multijoueur et mesure de la puissance
| Lot | Contenu | Critère | État |
|---|---|---|---|
| S5 | Serveur Rust headless autoritaire : essai mesuré `lightyear` contre `bevy_replicon`, pertinence par zone, sommeil des zones sans joueur | #9 | — |
| S6 | Indicateurs de puissance : modèle de coût construit sur les mesures S1b et S5, affiché dans l'éditeur (« PC minimum / recommandé », taille du serveur) | #10 | — |

## Horizon 3 — grande échelle et image
| Lot | Contenu | Critère | État |
|---|---|---|---|
| S7 | Monde géant : origine flottante (`big_space`), chargement par cellules, niveaux de détail (`VisibilityRange`), occlusion GPU, meshlets | #11 | — |
| S8 | 4K / 8K : résolution dynamique, TAA + CAS, DLSS sur RTX, capture 8K hors écran | #12 | — |
| S9 | Brique Agent (PNJ pilotés par Claude ou un modèle local), démo jouable + dossier de livraison (le graphe et l'éditeur sont remontés en S3 et S4b) | #4 | — |
| S10+ | Animation, audio spatial, Linux, exporteurs de mods, GI (`bevy_solari`) | — | stretch |
