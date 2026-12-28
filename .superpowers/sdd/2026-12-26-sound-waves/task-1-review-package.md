# Task 1 review package — sci-core 声音输出与动作激活态契约

No git in this repo: review the files directly on disk (they contain the complete change).
Task brief: `.superpowers/sdd/2026-12-26-sound-waves/task-1-brief.md`
Implementer report: `.superpowers/sdd/2026-12-26-sound-waves/task-1-report.md`

## Files changed
- NEW: `crates/sci-core/src/sound.rs` — `Tone { frequency: f64, gain: f32 }`, `SoundState { tones: Vec<Tone> }`, unit tests `tone_and_sound_state_are_plain_data`, `default_sound_and_active_actions_are_inert`.
- MODIFIED: `crates/sci-core/src/sim.rs` — `Simulation` trait gained defaulted methods `sound(&self) -> Option<SoundState>` (default None) and `active_actions(&self) -> Vec<&'static str>` (default empty); `use crate::sound::SoundState;`.
- MODIFIED: `crates/sci-core/src/lib.rs` — `pub mod sound;` + `pub use sound::{SoundState, Tone};`.

## Verification (implementer ran; you may spot-check)
`cargo fmt --all -- --check && cargo clippy -p sci-core --all-targets -- -D warnings && cargo test -p sci-core`
→ 15 passed (13 pre-existing + 2 new), output pristine; `cargo check --workspace --all-targets` passes.

Read-only review: do not mutate the working tree; do not dispatch subagents.
