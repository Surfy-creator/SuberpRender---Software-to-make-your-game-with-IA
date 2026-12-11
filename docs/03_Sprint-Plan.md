# 03 — Plan de sprints (v2, 2026-12-11)

Le moteur grandit brique par brique (docs/04). Chaque lot = une tranche testable, vérifiée et notée avant le suivant. La v2 réordonne le plan autour du **premier test : un bac à sable façon Garry's Mod** (docs/02, cap v2). Les critères sont ceux de docs/02.

## Horizon 1 — bac à sable jouable en solo (P0)
| Lot | Contenu | Critère | État |
|---|---|---|---|
| S0 | Rust + workspace cargo + `sr_core`, CI (fmt, clippy, tests, audit, secrets) | build vert en CI | fait, à pousser |
| S1 | Briques 0-2 (docs/04) : socle, lumières + ombres, physique (Rapier contre Avian mesurés, D4) | #1 | vérifié (8,5/10), à pousser |
| S1b | Tous les PC Windows : mesure de base (GPU dédié, iGPU, rendu logiciel, DX12/Vulkan, 4 threads, ombres on/off), adaptateur trouvé partout sans plantage brut, exe sans runtime à installer, qualité automatique selon le matériel, **décision D4 rouverte** (Avian réglé contre Rapier, avec rendu) | #6 | prochain |
| S2 | Système de briques : données à chaud + mods WASM (WIT, sandbox, rechargement). **Avant de figer les contrats** : D7 coordonnées (origine flottante) et D8 autorité (serveur headless) | #2, #3 | — |
| S3 | Bac à sable v0 : import glTF/GLB par glisser-déposer (Unity, Unreal, Blender), menu d'apparition, saisir / déplacer / figer / lancer, souder et charnière, annuler, sauvegarder / recharger — 3 maquettes d'interface avant | #7, #8 | — |
| S4 | Claude dans le moteur : serveur MCP (`sr_mcp`), CLI `sr`, documentation IA générée par le moteur, éditeur de code intégré (scripts WASM à chaud) | #5, #13 | — |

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
| S9 | Graphe visuel de logique + éditeur complet, brique Agent (PNJ pilotés par Claude ou un modèle local), démo jouable + dossier de livraison | #2, #4 | — |
| S10+ | Animation, audio spatial, Linux, exporteurs de mods, GI (`bevy_solari`) | — | stretch |
