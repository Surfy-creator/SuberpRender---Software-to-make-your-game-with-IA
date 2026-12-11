# 02 — Proposition et architecture (v1, 2026-12-03)

## Problème et utilisateurs
Créer des jeux — et des mods — vite, en reliant des **briques** modifiables à chaud, avec des **agents IA** branchables en quelques clics, sur un moteur Rust rapide. Utilisateur principal : un créateur solo assisté par Claude (Claude Code pilote l'éditeur) ; ensuite des moddeurs.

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

**« Mods d'autres jeux »** — lecture retenue : (a) tout jeu fait avec SuperbRender est moddable par conception (briques WASM) ; (b) plus tard, des **exporteurs** vers les formats de mod officiels de jeux ciblés (ex. Minecraft data packs, glTF pour assets). **Non-objectif** : s'injecter ou se brancher dans le binaire d'un autre jeu.

**Optimisation** : ECS parallèle, rendu GPU de Bevy, profilage Tracy, tests headless en CI et **mesure de perf locale à chaque brique** (pas de GPU sur les runners CI ; un lot qui dégrade le temps de frame est refusé).

**Scalabilité** : workspace cargo, un crate par module, contrats explicites entre eux (événements, WIT), aucun module ne lit les internes d'un autre.

## Critères d'acceptation P0 (testables)
1. Scène 3D avec ombres dynamiques et 10 000 corps physiques à ≥ 60 FPS sur la machine de dev (mesuré).
2. Modifier une brique donnée ou un lien du graphe s'applique en < 1 s sans redémarrer.
3. Un mod WASM rechargé à chaud ; un mod qui panique ou boucle est stoppé, le jeu continue.
4. Une brique Agent (Claude) pilote un PNJ ; temps de frame p99 inchangé (±5 %) pendant les appels.
5. Claude Code, via MCP, crée une scène jouable (entité + physique + brique) de bout en bout.

## Non-objectifs (v1)
Moteur de rendu maison · réseau multijoueur · consoles et mobile · injection dans d'autres jeux · marketplace de mods.

## Risques
Bevy 0.x casse son API à chaque version (mitigation : adaptateur isolé dans `sr_core`) · Component Model WASM jugé lent pour des appels très fréquents (mitigation : appels par lot, mesure au lot S2) · coût des appels LLM (budgets par agent).
