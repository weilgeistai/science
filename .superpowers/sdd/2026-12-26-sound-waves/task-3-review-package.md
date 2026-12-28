# Task 3 review package — sci-app 音频引擎（rodio + SynthCore）

No git: review files directly on disk.
Task brief: `.superpowers/sdd/2026-12-26-sound-waves/task-3-brief.md`
Implementer report: `.superpowers/sdd/2026-12-26-sound-waves/task-3-report.md`

## Files changed
- NEW: `crates/sci-app/src/audio.rs` — `SynthCore` (pure logic: oscillator bank, 15 ms attack / 25 ms release, master 0.6, tanh soft clip, MAX_TONES 32; `new/set_targets/next_sample/is_silent`), `AudioEngine` (`start() -> Option<Self>` via `rodio::DeviceSinkBuilder::open_default_sink()`, silent fallback; `set_tones`, `silence`), `SynthSource` implementing rodio `Source`; 5 unit tests.
- MODIFIED: `crates/sci-app/src/app.rs` — `ScienceApp.audio: Option<AudioEngine>`; after `simulation::show` in Simulation arm sync `runner.sim().sound()` (lazy start, set_tones; None → silence); on transition silence first.
- MODIFIED: `crates/sci-app/src/main.rs` — `mod audio;`
- MODIFIED: `crates/sci-app/Cargo.toml` — `rodio = { version = "0.23", default-features = false, features = ["playback"] }`.

## Notes / deviations to weigh
1. Brief said "one oscillator per frequency", but pinned test `synth_sums_two_tones_without_overflow` requires two same-frequency tones to sum in phase (peak ≈ tanh(0.6×0.6)=0.345); implementer used one oscillator per requested tone, reusing by frequency to keep phase. 
2. `SynthCore::is_silent` has no non-test caller → `#[cfg_attr(not(test), allow(dead_code))]` added.
3. `simulation::show` / `SimSession` untouched — headless tests never initialize audio. (File crates/sci-app/src/simulation.rs was concurrently edited by the co2-molecular plan — not part of this task; ignore.)

## Verification (implementer ran)
`cargo fmt --all -- --check` clean; `cargo clippy -p sci-app --all-targets -- -D warnings` clean; `cargo test -p sci-app audio` → 5 passed; `cargo test -p sci-app` → 28 passed (includes co2 molecular test updates from a concurrent task).

Read-only review; do not mutate; do not dispatch subagents.
