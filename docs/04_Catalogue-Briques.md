# 04 — Catalogue des briques (v1, 2026-12-03)

SuperbRender grandit **une brique à la fois**. Une brique = un plugin Bevy activé par une feature cargo (une brique absente n'est pas compilée, coût nul). Le manifeste (dépendances, réglages à chaud) et l'interrupteur dans l'éditeur arrivent avec le système de briques (S2).

Chaque brique est livrée avec : une démo, un test, une mesure de perf, une PR.

| # | Brique | Feature cargo | Lot | État |
|---|---|---|---|---|
| 0 | Socle : plugins Bevy par défaut + fenêtre (`Socle`) | (toujours) | S1 | livrée |
| 1 | Lumières + ombres en cascades (`ShadowsBrick`), cascades choisies selon le type de GPU depuis S1b | `shadows` | S1, S1b | livrée |
| 2 | Physique Rapier sur le pas fixe du jeu, rendu interpolé (`PhysicsBrick`) — Avian en S1, Rapier depuis S1b (D4) | `physics` | S1, S1b | livrée |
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

## S1b — mesure de référence « tout PC Windows » (2026-12-11, avant tout changement)

Même démo et même scène (critère #1, 10 000 cubes, ombres), même machine (Ryzen 7 9800X3D, RTX 5070 Ti, iGPU AMD Radeon intégré au CPU), un run par ligne, charge CPU relevée avant chaque run entre 0 et 35 %. Variantes par variables d'environnement lues par Bevy (`WGPU_ADAPTER_NAME`, `WGPU_BACKEND`, `WGPU_FORCE_FALLBACK_ADAPTER`) et par la démo (`SR_THREADS` : réserves de threads Bevy d'un CPU à N threads). Le masque d'affinité (processus limité à 4 processeurs logiques, hérité du shell PowerShell) est ce qui approche le mieux un CPU à 4 threads : `SR_THREADS` seul laisse 16 threads matériels au thread principal, au rendu et au pool rayon de parry (feature `parallel` d'Avian). Windows ne réduit pas `available_parallelism` sous affinité : Bevy voit toujours 16 threads.

| Configuration | Adaptateur (backend) | Éveillés p50 / p99, frames > 16,67 ms | Posés p50 / p99 |
|---|---|---|---|
| Défaut | RTX 5070 Ti (Vulkan) | 2,0 / 12,6-12,8 ms, 4-5 | 1,9 / 2,4 ms |
| DX12 forcé | RTX 5070 Ti (DX12) | 2,4 / 13,2 ms, 9 (deux de 255-261 ms à la frame #111) | 2,3 / 2,6 ms |
| iGPU | AMD Radeon (Vulkan) | 12,4 / 15,2 ms, 11 | 12,4 / 13,6 ms |
| iGPU + DX12 | AMD Radeon (DX12) | 23,3 / 34,8 ms, 474 | 25,7 / 34,4 ms |
| `SR_THREADS=4` seul (2 threads de calcul, borne basse) | RTX 5070 Ti (Vulkan) | 2,6 / 147 ms, 152 | 2,5 / 3,3 ms |
| iGPU + `SR_THREADS=4` seul | AMD Radeon (Vulkan) | 12,9 / 167 ms, 150 | 12,4 / 13,1 ms |
| **CPU à 4 threads** (affinité 4 + `SR_THREADS=4`) | RTX 5070 Ti (Vulkan) | 2,9 / **251 ms**, 86 | 2,8 / 3,9 ms |
| Affinité 4, réserves par défaut (8 threads de calcul) | RTX 5070 Ti (Vulkan) | 3,7 / **35 ms**, 179 | 2,5 / 3,3 ms |
| Rendu logiciel | Microsoft Basic Render Driver (DX12, WARP) | 728 / 815-817 ms (1,4 FPS), 2 runs | 724 / 742-769 ms, arrêt à 120 s (code 1) |

Lecture :
- **Vulkan d'abord.** Bevy le choisit déjà par défaut. DX12 coûte 2 fois plus cher sur l'iGPU AMD et donne des à-coups de 255 ms sur la RTX. On le garde en secours.
- **Le GPU intégré tient 60 FPS au p99 avec peu de marge** (12,4 ms médian, la scène est limitée par le rendu). Il faudra un réglage de qualité automatique.
- **Le CPU est le vrai mur.** Sur un CPU à 4 threads, la physique de 10 000 corps éveillés passe de 13 à 251 ms au p99. Les pas fixes en retard s'accumulent d'une frame à l'autre. La décision D4 (Rapier 5 fois moins cher) pèse donc d'abord pour les petits PC.
- **Levier à mesurer : la répartition des threads.** Sur 4 threads, Bevy ne donne que 2 threads au calcul (1 aux E/S, 1 à l'asynchrone). Avec 8 threads de calcul sur les mêmes 4 processeurs, le p99 tombe à 35 ms. Un seul run par ligne, à confirmer avant d'en faire un réglage du socle.
- **En rendu logiciel forcé (proxy d'un PC sans GPU, pas encore testé sur un vrai), le moteur tourne mais n'est pas jouable** à cette échelle (WARP, 1,4 FPS). Bevy avertit (B0006) sans planter. Il faudra un budget de scène réduit dans ce cas.
- **L'exe dépend de `VCRUNTIME140.dll`** (Visual C++ Redistributable), absent d'un Windows neuf. Les `api-ms-win-crt-*` font partie de Windows 10 et 11.

**Runtime C lié dans l'exe** (`.cargo/config.toml`, `+crt-static` pour `x86_64-pc-windows-msvc`) : `dumpbin /dependents` ne liste plus que des DLL de Windows (kernel32, user32, dxgi, ole32…), ni `VCRUNTIME140.dll` ni `api-ms-win-crt-*`. `vulkan-1.dll` et `d3d12.dll` sont chargées à l'exécution par wgpu : sans pilote Vulkan, wgpu passe par DX12. Même démo après le changement (1 run par chemin) : RTX p50 2,0 / p99 12,9 ms éveillés, iGPU 12,6 / 14,4 ms, WARP 750 ms, soit les mêmes chiffres qu'avant à la marge de mesure près. Rust alloue via `HeapAlloc` de Windows, pas via le malloc du runtime C. Reste à tester : un Windows neuf, sans runtime installé ni GPU (Windows Sandbox).

**Sans GPU** : wgpu énumère l'adaptateur logiciel WARP (« Microsoft Basic Render Driver », drapeau `DXGI_ADAPTER_FLAG_SOFTWARE`) et le classe en dernier. Sur un PC sans GPU il est donc choisi sans réglage (`wgpu-hal` 30.0.2, `auxil/dxgi/factory.rs`). Bevy plante quand même (« Unable to find a GPU ») dès que la demande d'adaptateur échoue, quelle qu'en soit la cause (`bevy_render` 0.20, `renderer/mod.rs`) : WARP rend ce cas rare, il ne l'exclut pas.

**D4 sur un petit CPU** (`tools/physbench`, scène du critère #1 sans rendu, 600 pas, 3 runs par ligne, 2026-12-11). Les processeurs logiques vont par paires sur un même cœur (masques `0x3`, `0xC`…). Le masque `0x55` (un thread sur chacun de 4 cœurs) donne donc un **4 cœurs / 4 threads**, complété par `THREADS=4` (réserves Bevy) et `RAYON_NUM_THREADS=4` (Rapier et parry passent par rayon) :

| Moteur | Machine entière (16 threads) : moyenne / p99 par pas | 4 cœurs / 4 threads : moyenne / p99 par pas |
|---|---|---|
| Avian, 6 sous-pas (défaut) | 8,9-9,2 / 13,3-13,9 ms | 15,2-15,4 / 23,1-24,0 ms |
| Avian, 4 sous-pas | — | 18,7-19,5 / 27,1-29,7 ms |
| Avian, 2 sous-pas | — | 19,0-19,3 / 31,4-34,7 ms (piles en partie effondrées : 2 378 corps sous 3 m au lieu de 1 876) |
| Rapier, 1 sous-pas | 1,8 / 6,4-8,3 ms | 2,2 / 8,1-9,6 ms |

Les deux moteurs laissent les piles debout (1 876 corps sous 3 m). Rapier met ses corps en veille vers le 300e pas (0,6 ms par pas ensuite), Avian pas avant le 600e. Moins de sous-pas ne rend pas Avian moins cher : ses piles se stabilisent mal et restent actives. Seul réglage non essayé : les seuils de mise en veille d'Avian. Ils ne changeraient rien aux 100 premiers pas (chute), où Avian coûte déjà 2 fois plus (10,3 contre 5,3 ms).

**D4 tranché : Rapier** (7 fois moins cher par pas sur 4 cœurs, 5 fois sur 16 threads, mêmes piles debout). La brique physique est passée à `bevy_rapier3d` (section suivante). Point à reprendre au lot S5 : `lightyear` n'intègre qu'Avian (`lightyear_avian3d`). Avec Rapier, ce sera `bevy_replicon` (indépendant du moteur physique) ou une intégration à écrire.

**Brique physique sur Rapier** (2026-12-11). `bevy_rapier3d` 0.37 tourne dans `FixedUpdate`. La brique recopie à chaque pas la durée du pas fixe du jeu dans `TimestepMode::Fixed` : Rapier avance d'un `dt` fixe et ne lit pas `Time<Fixed>` lui-même (un test le vérifie à 30 Hz ; sans cette copie, le cube tombe 2 fois trop lentement). Le rendu est lissé entre deux pas par `bevy_transform_interpolation` 0.6, le même crate qu'utilisait Avian, sur les corps seulement (translation et rotation). Rapier ne confond pas ce lissage avec un déplacement voulu : le crate remet la pose simulée exacte au début de chaque pas, et un test vérifie que le cube posé s'endort. L'inverse n'allait pas de soi : un déplacement voulu (téléportation, réapparition) d'un corps en mouvement était effacé par ce même retour à la pose simulée, avant que Rapier ne le voie, car le crate ne détecte ce cas qu'après les pas fixes. La brique le détecte donc avant eux, sur les corps que le jeu a modifiés depuis le dernier lissage. Ce que le jeu a laissé à sa valeur lissée suit la simulation, ce qu'il a changé est un déplacement voulu. Les axes de la position et la rotation sont jugés à part : un jeu qui touche une transformation sans la changer ne change rien, un corps tiré le long de x continue de tomber, et un corps qu'on tourne garde sa position. Sans cette règle, le corps touché recevait sa pose lissée, en retard sur la simulation, comme une téléportation à chaque frame : il tombait trop lentement et ne s'endormait plus. Le crate seul le faisait déjà à 30 Hz. Ce contrôle passe avant celui du crate, par un ordre déclaré : dans l'autre ordre, le défaut revient. Deux limites restent. À un pas fixe plus lent que l'affichage, un corps tiré le long d'un axe tremble un peu sur les autres axes : jusqu'à un demi-pas, à l'affichage seulement. Les entités lissées par le jeu qui ne sont pas des corps gardent le comportement du crate. Six tests couvrent ces cas : téléportation à 30, 60 et 64 Hz, toucher sans déplacer, rotation seule, corps piloté à chaque frame (plateforme cinématique, objet tiré), lissage entre deux pas, réveil par un choc. Coût non mesurable : p99 éveillé 9,6-9,7 ms sur la RTX, 13,0-14,2 ms sur 4 cœurs / 4 threads et 16,1-16,9 ms sur 2 cœurs / 4 threads, dans la plage d'avant (2 runs par chemin). Une scène sans corps éveillé ne coûte presque rien de plus. Un corps fixe ou endormi n'est pas lissé : le lissage réécrivait les 10 000 positions à chaque frame (+0,6 ms par frame, +2,3 ms au p99). Les marqueurs d'exclusion du crate faisaient la même chose, mais déplacer 10 000 entités d'archétype quand elles s'endorment ensemble coûtait une frame de 16 ms. La brique vide donc la pose de fin des corps fixes et endormis (un test vérifie que ni le cube posé ni le sol ne sont réécrits).

Démo du critère #1 avec rendu (RTX 5070 Ti, Vulkan, 2 runs par ligne, mêmes cubes de 1 m qu'avec Avian ; `Collider::cuboid` de Rapier prend des demi-côtés) :

| Configuration | Éveillés p50 / p99, frames > 16,67 ms | Posés p50 / p99 |
|---|---|---|
| Avian (référence S1b, ci-dessus) | 2,0 / 12,6-12,8 ms, 4-5 | 1,9 / 2,4 ms |
| Rapier, tous les corps lissés | 2,2 / 11,0-11,2 ms, 3-4 | 2,1 / 4,5-4,7 ms |
| Rapier, sans lissage (diagnostic) | 1,6 / 10,6-11,3 ms, 3 | 1,4-1,5 / 2,0-2,4 ms |
| **Rapier, corps endormis non lissés (livré)** | 2,2 / 10,9-11,3 ms, 3-4 | 1,5 / 2,8-3,1 ms |
| Avian, 2 cœurs / 4 threads (affinité `0xF`, `SR_THREADS=4` ; référence S1b « CPU à 4 threads », 1 run) | 2,9 / **251 ms**, 86 | 2,8 / 3,9 ms |
| **Rapier livré, même configuration** (`0xF`, `SR_THREADS=4`) | 3,0-3,9 / **15,7-17,7 ms**, 3-12 (4 runs, dont 2 du vérificateur) | 1,7 / 3,9-4,0 ms |
| **Rapier livré, 4 cœurs / 4 threads** (`0x55`, `SR_THREADS=4`, `RAYON_NUM_THREADS=4`) | 2,7-2,8 / **13,7-15,2 ms**, 3-4 | 1,5 / 3,3 ms |

Lecture : à configuration égale, le p99 éveillé passe de 251 à 16-18 ms (environ 15 fois moins). Sur un vrai CPU à 4 cœurs / 4 threads, le critère #1 est atteint avec le rendu au sens p99 retenu en S1 (pas au sens strict : frames d'apparition). Sur 2 cœurs / 4 threads, il est à la limite (p99 15,7-17,7 ms selon le run, 3 à 12 frames au-dessus du budget, dont 3 à l'apparition). Les frames lentes restantes sont surtout celles de l'apparition des 10 000 corps (#2 à #4, 20-48 ms : création des corps dans Rapier), plus 0 à 1 frame de 17-20 ms pendant les impacts. Tous les corps s'endorment en 3 à 4 s environ (1 230-1 290 frames sur la RTX, environ 380 sur le GPU intégré, plus lent), contre une dizaine de secondes avec Avian. Un run sur 4 cœurs a une frame de 16,8 ms au moment où tout s'endort (l'autre : 7,9 ms), à surveiller. Charge CPU relevée avant les runs : 11-48 %.

**iGPU : coût des ombres** (démo, 10 000 cubes, `SR_CASCADES`, `SR_SHADOWS=0`, `SR_CUBES`, runs alternés). Les mesures sur l'iGPU varient fortement quand le PC est utilisé en même temps : plusieurs runs restent bloqués à 16,6 ms en régime posé (plafond de 60 Hz) et sont écartés. Runs non plafonnés, médianes : 4 cascades (défaut Bevy) 12,5-12,8 ms · 2 cascades 9,3-9,9 ms · 1 cascade 8,8 ms · sans ombres 6,0 ms · 2 500 cubes avec ombres 10,5 ms, sans ombres 5,2 ms. Les ombres font donc environ la moitié du coût de rendu sur l'iGPU. Passer à 2 cascades en retire un quart.

**Ombres réglées selon le GPU** (2026-12-11). Au démarrage, la brique 1 lit le type de l'adaptateur (`RenderAdapterInfo`, présent dans le monde principal dès `Startup`) et choisit : GPU dédié, virtuel ou inconnu → 4 cascades (défaut de Bevy) · GPU intégré → 2 cascades · adaptateur logiciel → pas d'ombres. Sans rendu (tests headless), elle garde 4 cascades. Le choix est écrit dans le journal (`shadows: 2 cascades for adapter type Some(IntegratedGpu)`). Un jeu qui veut d'autres ombres modifie les composants du `Sun` (la démo le fait avec `SR_CASCADES` et `SR_SHADOWS=0`). Démo du critère #1, brique physique Rapier, Vulkan sauf WARP :

| Adaptateur | Choix | Éveillés p50 / p99, frames > 16,67 ms | Posés p50 / p99 |
|---|---|---|---|
| RTX 5070 Ti | 4 cascades | 2,0 / 10,5 ms, 3 (apparition) | 1,4 / 2,6 ms |
| iGPU AMD Radeon (4 runs) | 2 cascades | 9,6-9,7 / 11,1-12,1 ms, 2 (apparition) | 9,0-9,2 / 9,7-10,0 ms |
| iGPU, même build, `SR_CASCADES=4` (2 runs alternés avec les précédents) | 4 cascades | 13,7-13,8 / 15,9 ms, 3 (apparition) | 12,3-12,4 / 13,6-13,9 ms, 2 |
| WARP, 10 000 cubes (`SR_FRAMES=10`) | pas d'ombres | 698 / 787 ms (1,4 FPS) | 684 / 691 ms |
| WARP, 1 000 cubes | pas d'ombres | 376 / 463 ms | 433 / 441 ms |
| WARP, 100 cubes (`SR_FRAMES=30`) | pas d'ombres | 369 / 373 ms (2,7 FPS) | 372 / 438 ms |

Lecture : à build égal, 2 cascades retirent 30 % du temps de frame sur le GPU intégré, qui tient désormais 60 FPS au sens p99 avec de la marge (p99 11-12 ms), sans frame au-dessus du budget hors apparition. Sur WARP, couper les ombres ne gagne que 5 % : le coût est surtout fixe par frame (370 ms même avec 100 cubes), probablement lié à la résolution (1280 × 720, non vérifié). Un PC sans GPU démarre et affiche, mais n'est pas jouable en 3D à cette résolution. La résolution dynamique est prévue au lot S8. Charge CPU relevée avant les runs : 7-24 %.

