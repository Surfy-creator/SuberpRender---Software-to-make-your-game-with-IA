# SuperbRender

Moteur de jeu et de mods en Rust, à briques reliables et modifiables à chaud, avec agents IA intégrés.
Proposition : `docs/02_Proposition-Architecture.md`. Plan : `docs/03_Sprint-Plan.md`.

## Stack (décision D1, voir docs/02)
Rust (workspace cargo) sur Bevy · physique Avian 0.8 (décision D4, docs/04) · mods WASM (wasmtime, Component Model/WIT) · agents IA asynchrones hors boucle de frame · serveur MCP pour piloter l'éditeur.

## Layout prévu
- `crates/` — un crate par module (`sr_core`, `sr_bricks`, `sr_graph`, `sr_mods`, `sr_agents`, `sr_mcp`, `sr_editor`)
- `crates/<crate>/examples/` — démos · `crates/<crate>/tests/` — tests d'intégration · catalogue des briques : `docs/04_Catalogue-Briques.md`
- `docs/` — documents numérotés · `dossier/` — dossier de livraison
- Temporaire : `.pipeline/scratch/` uniquement

## Naming
- Dossier projet : `NN - Nom` (convention du dossier parent, ex. `97 - SuperbRender`)
- Document : `NN_Sujet[_YYYY-MM-DD][_vN].md` (ex. `01_Benchmark.md`)
- Capture : `dossier/screens/NN_Ecran-Etat.png` (ou `.jpg`)
- Code : noms imposés par Rust/cargo (snake_case, `Cargo.toml`)

## Démo
`SR_FRAMES=600 cargo run --release -p sr_core --example s1_demo` (sans `SR_FRAMES` : fenêtre libre, vsync)

## Commandes (vérifiées en CI, .github/workflows/ci.yml)
`cargo fmt --all --check` · `cargo clippy --workspace --locked --all-targets -- -D warnings` · `cargo test --workspace --locked` · `cargo build --workspace --locked --release` · `cargo audit --deny warnings` et gitleaks (en CI)
Toolchain épinglée : `rust-toolchain.toml` (1.100.1). Chaque crate est créé dans le lot qui en a besoin et ajouté à `members` dans `Cargo.toml`.

<!-- pipeline:start -->
## Pipeline mode
If `.pipeline/PIPELINE.md` exists and says `Mode: ACTIVE`, every request in this repository runs
through the `project-pipeline` skill (plugin project-pipeline): read that file first, continue
from its `Now` block, and update it after each step. `/pipeline off` ends the mode.
`.pipeline/` is private and git-ignored: never commit it.
<!-- pipeline:end -->
