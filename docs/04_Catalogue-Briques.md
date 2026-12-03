# 04 — Catalogue des briques (v1, 2026-12-03)

SuperbRender grandit **une brique à la fois**. Une brique = un plugin Bevy activé par une feature cargo (une brique absente n'est pas compilée, coût nul). Le manifeste (dépendances, réglages à chaud) et l'interrupteur dans l'éditeur arrivent avec le système de briques (S2).

Chaque brique est livrée avec : une démo, un test, une mesure de perf, une PR.

| # | Brique | Feature cargo | Lot | État |
|---|---|---|---|---|
| 0 | Socle : fenêtre, caméra, scène 3D, diagnostics | (toujours) | S1 | en cours |
| 1 | Lumières + ombres | `shadows` | S1 | en cours |
| 2 | Physique (moteur choisi par mesure, D4) | `physics` | S1 | en cours |
| — | Système de briques : manifeste, réglages à chaud, mods WASM | — | S2 | — |
| 3 | Contrôles + caméras (FPS, TPS, orbite) | `input` | S3+ | — |
| 4 | Personnage (contrôleur) | `character` | | — |
| 5 | Matériaux + post-effets (bloom, SSAO, ciel) | `post` | | — |
| 6 | Animation (squelettes glTF) | `animation` | | — |
| 7 | Audio spatial | `audio` | | — |
| 8 | Interface de jeu (menus, HUD) | `game_ui` | | — |
| 9 | Graphe de logique | `graph` | | — |
| 10 | Mods WASM | `mods` | S2 | — |
| 11 | IA classique (navigation, comportements) | `ai_nav` | | — |
| 12 | Agent IA (Claude / local) | `ai_agent` | S3 | — |
| 13 | Sauvegarde / chargement | `save` | | — |
| 14+ | Terrain, végétation, réseau, GI, exports de mods | — | stretch | — |

## Scénario de mesure du critère #1 (S1)
- 10 000 cubes dynamiques (1 m) tombant en pile sur un sol statique, tous éveillés puis en contact.
- Physique à pas fixe 60 Hz, réglages par défaut de chaque moteur, parallélisme activé.
- Build `--release`, vsync désactivée, 1 lumière directionnelle avec ombres en cascades.
- Résultat rapporté : temps de frame p50 et p99 sur 600 frames, matériel (CPU, GPU).
- La mesure FPS est locale (pas de GPU en CI) ; la CI exécute les tests headless.
