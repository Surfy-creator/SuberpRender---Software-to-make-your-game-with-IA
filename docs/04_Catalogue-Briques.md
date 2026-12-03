# 04 — Catalogue des briques (v1, 2026-12-03)

SuperbRender grandit **une brique à la fois**. Une brique = un plugin Bevy activé par une feature cargo (une brique absente n'est pas compilée, coût nul). Le manifeste (dépendances, réglages à chaud) et l'interrupteur dans l'éditeur arrivent avec le système de briques (S2).

Chaque brique est livrée avec : une démo, un test, une mesure de perf, une PR.

| # | Brique | Feature cargo | Lot | État |
|---|---|---|---|---|
| 0 | Socle : fenêtre, diagnostics (`SocleBrick`) | (toujours) | S1 | livrée |
| 1 | Lumières + ombres en cascades (`ShadowsBrick`) | `shadows` | S1 | livrée |
| 2 | Physique Avian, pas fixe 60 Hz (`PhysicsBrick`) | `physics` | S1 | livrée |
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

## Résultats S1 (2026-12-03, i7-11800H, RTX 3070 Laptop, Windows 11)

**D4 — Avian contre Rapier** (sans affichage, même scénario, 600 pas à 60 Hz, réglages par défaut : Avian 6 sous-pas, Rapier `TimestepMode::Fixed` 1 sous-pas, parallélisme activé) :

| Moteur | Chute (100 premiers pas) | Piles posées | Mise en veille |
|---|---|---|---|
| Avian 0.8.0 | 13,1 ms/pas | 0,6 ms/pas | dès le pas 100 |
| Rapier 0.37.0 | 13,3 ms/pas | 0,9 ms/pas | après le pas 200 |

Choix : **Avian**.

**Critère #1** (`SR_FRAMES=600 cargo run --release -p sr_core --example s1_demo`, horloge réelle, 10 premières frames exclues) : **p50 5,9 ms · p99 8,7-9,5 ms** sur 2 runs → atteint.
Réserves :
- démarrage : les 20 premières frames font ~100 ms en moyenne (pire frame 320-335 ms), cause supposée (compilation des shaders, apparition de 10 000 entités), non mesurée ;
- cas plus dur, piles qui s'effondrent (une couche sur deux décalée de 0,3 m) : p99 180-210 ms → à traiter dans une brique de performance (îlots, CCD, LOD physique).
