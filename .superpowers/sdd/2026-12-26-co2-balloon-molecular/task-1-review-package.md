# Task 1 review package — reaction 模块分子化重写（molecules.rs + mod.rs）

No git in this repo: review the files directly on disk (they contain the complete change).
Task brief: `.superpowers/sdd/2026-12-26-co2-balloon-molecular/task-1-brief.md`
Implementer report: `.superpowers/sdd/2026-12-26-co2-balloon-molecular/task-1-report.md`
Design spec: `docs/superpowers/specs/2026-12-26-co2-balloon-molecular-design.md`

## Files changed
- NEW: `crates/sci-sims/src/reaction/molecules.rs` — ball-and-stick geometry tables + push helpers for NaHCO₃ (6 atoms), CO₂ (3 atoms), C₆H₈O₇ (21 atoms; acidic-H visibility `i >= 3 - protons_left`), `acid_hydrogen_position`, `push_legend`, `build_inset_scene` (4 transparent bounds anchors + looping close-up), 7 unit tests.
- REWRITTEN: `crates/sci-sims/src/reaction/mod.rs` — molecular model (66 citric acid molecules, 66 NaHCO₃ per scoop, 198 CO₂ cap, reaction interval 0.08 s, flight 2.5 s, delivered-driven balloon, reaction links + acid flash, history/chart, 5 readouts, scene, inset wiring, camera preset 40/13.5, metadata rewritten), 26 unit tests incl. catalog test.
- NOT changed: crates/sci-core, sci-viz, sci-sims/src/lib.rs, sci-app, README, ledger.

## Verification (implementer ran)
`cargo test -p sci-sims reaction` → 33 passed (7 molecules + 26 mod), 0 failed; `cargo clippy -p sci-sims --all-targets -- -D warnings` clean; the two files rustfmt-clean. NOTE: full `cargo fmt --all -- --check` currently fails only on `crates/sci-app/src/audio.rs`, which is being written concurrently by an unrelated sound-waves task (audio.rs was not touched by this task). The existing `crates/sci-app/src/simulation.rs` co2 headless test still asserts old values (Task 2 will update it).

Read-only review: do not mutate the working tree; do not dispatch subagents. You may run focused tests if needed.
