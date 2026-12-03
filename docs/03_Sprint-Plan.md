# 03 — Plan de sprints (v1, 2026-12-03)

Le moteur grandit brique par brique (docs/04). Chaque lot = une tranche testable, vérifiée et notée avant le suivant. P0 = tranche verticale ; le reste est la feuille de route.

| Lot | Contenu | Critère (docs/02) | Priorité |
|---|---|---|---|
| S0 | Installer Rust (rustup + outils MSVC), workspace cargo + `sr_core`, CI (fmt, clippy, tests, audit, secrets) ; les autres crates naissent dans leur lot | build vert en CI | P0 |
| S1 | Briques 0-2 (docs/04) : socle, lumières + ombres, physique (Rapier vs Avian mesurés), 3 commits sur une branche | #1 | P0 |
| S2 | `sr_bricks` données à chaud + `sr_mods` WASM (WIT, sandbox, rechargement) | #2, #3 | P0 |
| S3 | `sr_agents` (brique Agent, outils autorisés, async, budgets) + `sr_mcp` | #4, #5 | P0 |
| S4 | `sr_graph` + `sr_editor` (graphe visuel, inspecteur) — 3 maquettes avant | #2 (liens) | P0 |
| S5 | Démo jouable + dossier de livraison | tous | P0 |
| S6+ | Ombres/GI avancées, animation, audio spatial, réseau, exporteurs de mods | — | stretch |
