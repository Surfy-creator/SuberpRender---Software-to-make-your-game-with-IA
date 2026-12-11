# 01 — Benchmark (2026-12-03)

Versions vérifiées par recherche web le 2026-12-03 ; les mentions « non vérifié » sont à confirmer au lot S0.

| Produit | Ce qu'il fait le mieux | À reprendre | À éviter |
|---|---|---|---|
| **Bevy 0.20** (Rust, oct. 2026) | ECS parallèle très rapide, rendu PBR moderne (ombres, atmosphère, Solari ray tracing), scènes BSN (0.19), Bevy Remote Protocol (JSON-RPC sur l'ECS) | Base moteur complète : ECS, rendu, assets à chaud, BRP pour l'éditeur et les agents | Pas d'éditeur officiel terminé ; API qui casse à chaque version (0.x) |
| **Fyrox 1.0** (Rust, mars 2026) | Premier moteur Rust stable avec éditeur intégré (FyroxEd) | L'ergonomie de l'éditeur (inspecteur, hiérarchie, play-in-editor) | Graphe de scène plutôt qu'ECS ; écosystème plus petit |
| **Godot 4** | Éditeur léger, scènes imbriquées, signaux qui relient des nœuds | « Relier des briques » par signaux ; scènes réutilisables | Moteur C++ : pas une base Rust |
| **Unreal (Blueprints)** | Programmation visuelle par nœuds, modification sans recompiler | Graphe de logique visuel pour les briques | Lourdeur, temps de compilation, coût de licence |
| **Roblox / Garry's Mod** | Le jeu est la plateforme de mods ; scripts sandboxés | Mods sandboxés, chargés à chaud, partageables | Langage imposé (Lua) |
| **Wasvy 0.0.9** (Rust) | Mods WASM dans Bevy via wasmtime + Component Model (WIT), rechargement à chaud | Le principe de mods multi-langages isolés | Expérimental : à évaluer, pas à dépendre aveuglément |

**Physique Rust** (versions crates.io du 2026-12-03, compatibles Bevy 0.20) : Rapier (bevy_rapier3d 0.37.0, le plus utilisé) et Avian (avian3d 0.8.0, natif ECS Bevy). Choix mesuré au lot S1 : Avian (D4, docs/04).

Sources : [Bevy 0.20](https://bevy.org/news/bevy-0-20/) · [Bevy 0.19](https://bevy.org/news/bevy-0-19/) · [Bevy 6e anniversaire](https://bevy.org/news/bevys-sixth-birthday/) · [Fyrox 1.0](https://gamefromscratch.com/after-7-years-of-development-fyrox-1-0-is-here/) · [Rapier](https://github.com/dimforge/rapier) · [Avian](https://lib.rs/crates/avian3d) · [Wasvy](https://docs.rs/crate/wasvy/latest) · [bevy_remote](https://docs.rs/bevy_remote) · [bevy_brp_mcp](https://lib.rs/crates/bevy_brp_mcp)
