> Reviewed 2026-12-10 by Claude Opus 5.5 (claude-opus-5-5) · project-pipeline 2.20.0

# SuperbRender

Moteur de jeu et de mods en Rust, à briques reliables et modifiables à chaud, avec agents IA intégrés.
Proposition : `docs/02_Proposition-Architecture.md` · plan : `docs/03_Sprint-Plan.md` · briques : `docs/04_Catalogue-Briques.md`.

## Stack (décision D1, docs/02)
Rust (workspace cargo) sur Bevy 0.20 · physique Rapier (`bevy_rapier3d` 0.37, D4, docs/04) · mods WASM (wasmtime, Component Model/WIT) · agents IA asynchrones hors boucle de frame · serveur MCP pour piloter l'éditeur.

## Commandes (vérifiées en CI, `.github/workflows/ci.yml`)
- `cargo fmt --all --check`
- `cargo clippy --workspace --locked --all-targets -- -D warnings`, puis la même avec `--no-default-features` et avec `--all-features` (chaque brique est optionnelle)
- `cargo test --workspace --locked` · `cargo build --workspace --locked --release`
- `dumpbin /dependents` sur l'exe de démo release : échoue s'il importe le runtime Visual C++ (`VCRUNTIME`, `MSVCP`, `api-ms-win-crt`)
- `cargo audit --deny warnings` (ignores justifiés dans `.cargo/audit.toml`) · gitleaks (CI seulement)

Hors CI (en local, GPU) :
- Démo et mesure du critère #1 : `SR_FRAMES=600 cargo run --release -p sr_core --example s1_demo` (sans `SR_FRAMES` : fenêtre libre, vsync)
- Variantes matériel (S1b, docs/04) : `WGPU_ADAPTER_NAME=radeon` (iGPU), `WGPU_BACKEND=dx12`, `WGPU_FORCE_FALLBACK_ADAPTER=1` (rendu logiciel), `SR_THREADS=4` (réserves Bevy d'un CPU à 4 threads), `SR_CUBES`, `SR_SHADOWS=0`, `SR_CASCADES=2` ; une mesure dépassant 120 s sort en code 1. Petit CPU fidèle : masque d'affinité `0x55` (4 cœurs / 4 threads) hérité du shell PowerShell, plus `RAYON_NUM_THREADS=4` ; physbench accepte `THREADS` et `SUBSTEPS`
- Build livré : `--profile dist` au lieu de `--release` (LTO fat, D5 ; ~10 min de build complet, environ 5 % plus rapide à l'exécution)
- Banc physique D4 : `cargo run --release -- avian` (ou `rapier`) dans `tools/physbench` (workspace séparé : ni fmt, ni clippy, ni audit de la CI)

Toolchain épinglée : `rust-toolchain.toml` (1.100.1).

## Layout
- `crates/` — un crate par module (`sr_core`, puis `sr_bricks`, `sr_graph`, `sr_mods`, `sr_agents`, `sr_mcp`, `sr_editor`), chacun créé dans le lot qui en a besoin et ajouté à `members` dans `Cargo.toml`
- `crates/<crate>/examples/` — démos · `crates/<crate>/tests/` — tests d'intégration headless (tournent en CI)
- `tools/` — outils de mesure hors moteur, chacun avec son propre `[workspace]`
- `docs/` — documents numérotés · `dossier/` — dossier de livraison
- Temporaire : `.pipeline/scratch/` uniquement

## Conventions
- Tout en Rust (D5) : aucun runtime non-Rust dans la boucle de jeu (mods en WASM, agents IA hors boucle de frame) ; chaque brique est mesurée en `--release`, et un réglage de perf n'est gardé que si son gain est mesuré.
- Brique par brique (D3) : une brique = un plugin Bevy dans son module, derrière une feature cargo, livrée avec une démo, un test headless, une mesure de perf et sa PR.
- Exception : le socle (`Socle`) n'est pas une brique, il est toujours présent et renvoie les plugins Bevy par défaut configurés.
- Une brique ne modifie aucune ressource globale de l'app (`Time<Fixed>`, lumière ambiante…) : ces réglages appartiennent au jeu.
- API Bevy / Rapier vérifiées dans les sources des crates (`~/.cargo/registry/src/`), jamais de mémoire : Bevy casse son API à chaque 0.x.
- `unsafe_code = "deny"` dans tout le workspace.

## Naming
- Dossier projet : `NN - Nom` (convention du dossier parent, ex. `97 - SuperbRender`)
- Document : `NN_Sujet[_YYYY-MM-DD][_vN].md` (ex. `01_Benchmark.md`)
- Capture : `dossier/screens/NN_Ecran-Etat.png` (ou `.jpg`), zone de rendu seulement (dépôt public)
- Code : noms imposés par Rust/cargo (snake_case, `Cargo.toml`)

## Décisions
D1 Bevy + couche SuperbRender · D2 briques à chaud : données + graphe + WASM (WIT), pas de dylib Rust · D3 brique par brique · D4 Rapier (tranché en S1b le 2026-12-11 : 7 fois moins cher qu'Avian sur 4 cœurs ; brique portée) · D5 Rust partout, perf mesurée.
Dépôt GitHub public : tout push est public. `main` = production, on n'y arrive que par PR.

<!-- pipeline:start -->
## Pipeline mode
If `.pipeline/PIPELINE.md` exists and says `Mode: ACTIVE`, every request in this repository runs
through the `project-pipeline` skill (plugin project-pipeline): read that file first, continue
from its `Now` block, and update it after each step. `/pipeline off` ends the mode.
`.pipeline/` is private and git-ignored: never commit it.
<!-- pipeline:end -->
