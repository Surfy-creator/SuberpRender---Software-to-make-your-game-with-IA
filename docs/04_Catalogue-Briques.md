# 04 — Catalogue des briques (v1, 2026-12-03)

SuperbRender grandit **une brique à la fois**. Une brique = un plugin Bevy activé par une feature cargo (une brique absente n'est pas compilée, coût nul). Le manifeste (dépendances, réglages à chaud) et l'interrupteur dans l'éditeur arrivent avec le système de briques (S2).

Chaque brique est livrée avec : une démo, un test, une mesure de perf, une PR.

| # | Brique | Feature cargo | Lot | État |
|---|---|---|---|---|
| 0 | Socle : plugins Bevy par défaut + fenêtre (`Socle`) | (toujours) | S1 | livrée |
| 1 | Lumières + ombres en cascades (`ShadowsBrick`) | `shadows` | S1 | livrée |
| 2 | Physique Avian sur le pas fixe du jeu, rendu interpolé (`PhysicsBrick`) | `physics` | S1 | livrée |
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
- Les cubes apparaissent après 60 frames de chauffe (compilation des shaders, non mesurée).
- Résultat rapporté : chaque frame de l'apparition à la mise en veille de tous les corps, puis 600 frames posées ; par phase p50, p99, pire frame, nombre de frames au-dessus de 16,67 ms avec le rang et la durée des 10 premières ; la mesure sort en erreur si les corps ne dorment pas en 120 s ; matériel (CPU, GPU).
- La mesure FPS est locale (pas de GPU en CI) ; la CI exécute les tests headless.

## Résultats S1 (Windows 11 ; matériel indiqué à chaque mesure)

**D4 — Avian contre Rapier** (`tools/physbench`, sans affichage, **scène du critère #1** : 25 × 25 × 16 cubes de 1 m, couche basse à 3 m au-dessus d'un sol dont le dessus est à y = 0, 600 pas à 60 Hz, réglages par défaut : Avian 6 sous-pas, Rapier `TimestepMode::Fixed` 1 sous-pas, parallélisme activé). 2026-12-11, Ryzen 7 9800X3D, 2 runs :

| Moteur | Pas 1-100 | 101-200 | 201-300 | 301-400 | 401-500 | 501-600 | Moyenne | p99 |
|---|---|---|---|---|---|---|---|---|
| Avian 0.8.0 | 5,5 ms | 9,3 ms | 7,3 ms | 9,2 ms | 11,8 ms | 11,2 ms | 9,0-9,1 ms | 13,9-14,1 ms |
| Rapier 0.37.0 | 4,3 ms | 3,6 ms | 1,3 ms | 0,6 ms | 0,6 ms | 0,6 ms | 1,8-1,9 ms | 6,0-7,7 ms |

Avian ne met pas les piles de 16 cubes en veille en 600 pas (10 s ; dans la démo, il y parvient vers 10 s, d'où la longue phase « éveillée ») ; Rapier les endort vers le pas 300. Les relevés précédents (2026-12-03, puis 2026-12-11 matin) partaient d'une scène fausse — couche basse enfoncée de 0,4 m dans le sol, piles serrées à 1,1 m — qui donnait l'avantage à Avian : ils sont écartés.

**D4 rouvert** : dans la scène du critère, Rapier coûte 5 fois moins en moyenne et a un p99 plus bas. Avian reste en place jusqu'à la décision, prise au lot S1b après réglage d'Avian (sous-pas, seuils de mise en veille) et mesure des deux moteurs avec rendu. À peser aussi : `lightyear` s'intègre à Avian 0.8 (multijoueur, lot S5).

**Critère #1** (2026-12-10, Ryzen 7 9800X3D + RTX 5070 Ti, `SR_FRAMES=600 cargo run --release -p sr_core --example s1_demo`, horloge réelle, 3 runs) :

| Phase | Frames | p50 | p99 | Frames > 16,67 ms |
|---|---|---|---|---|
| Corps éveillés (chute, impact, mise en veille) | 4 227-4 300 | 2,03 ms | 13,2-13,6 ms | 4 à 9, dont 2 à l'apparition |
| Tous posés | 600 | 1,9 ms | 2,4 ms | 0 |

Adaptateur utilisé (log Bevy, 2026-12-11) : RTX 5070 Ti, backend Vulkan (préféré par wgpu à DX12).

Sensibilité à la charge (2026-12-11, même machine avec d'autres applications ouvertes) : p99 14,0-14,6 ms et 11-12 frames au-dessus sur 2 runs ; p99 18,6 ms et 61 frames au-dessus sur un run lancé juste après un build ; un run plafonné à ~60 Hz (16,6 ms même tout posé, fenêtre sans doute occultée : mesure écartée). Le pas physique (~13 ms sur 16,67 ms) laisse peu de marge dès que le CPU est partagé. Le nombre de frames éveillées et la position des pics varient aussi avec la charge (vérificateur indépendant, même jour : 4 045 frames, 9 au-dessus, dont des pics isolés entre #1487 et #2938).

Lecture retenue : **atteint au sens p99 sur les runs du 2026-12-10** (99 % des frames sous 16,67 ms dans chaque phase ; charge du PC non relevée ce jour-là), **pas sous charge** (runs du 2026-12-11). **Pas atteint au sens strict** (chaque frame sous 16,67 ms) :
- apparition des 10 000 corps : frame #2 de 98-102 ms (premier pas physique avec tous les corps), #3 de 21-22 ms (rattrapage du pas fixe) ;
- pendant les impacts des couches sur le sol (frames #579-740, attribution supposée d'après le rang) : 1 à 6 frames de 17-29 ms ;
- une frame isolée de 19-21 ms vers #3110-3200, cause non identifiée.

Réserves :
- la brique 1 (ombres) n'a pas encore de mesure séparée : la démo mesure les briques 1 et 2 ensemble (ombres activées/désactivées au lot S1b) ;
- cas plus dur, piles qui s'effondrent (une couche sur deux décalée de 0,3 m) : p99 180-210 ms → à traiter dans une brique de performance (îlots, CCD, LOD physique).

**D5 — profil de build** (2026-12-10, même démo, 3 runs par profil) : le profil `dist` (`lto = "fat"`, `codegen-units = 1`) fait p50 1,89 ms et p99 12,6-12,8 ms corps éveillés (contre 2,03 ms et 13,2-13,6 ms en `release`), 1,77 ms posés (contre 1,92 ms), binaire 66 Mo (contre 77 Mo), mais 9 min 28 de build complet. Gardé pour les builds livrés et les mesures ; la CI et le travail courant restent en `release`. `panic = "abort"` écarté : une panique côté hôte arrêterait tout le jeu, contraire au critère #3.
