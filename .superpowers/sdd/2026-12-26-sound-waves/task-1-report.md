# Task 1 Report: sci-core Sound Contract

## What I implemented

Added the platform-wide sound contract to `sci-core`, exactly as specified in the task brief:

1. **Created `crates/sci-core/src/sound.rs`**
   - `Tone { pub frequency: f64, pub gain: f32 }` — derives `Debug, Clone, Copy, PartialEq`.
     Doc comment: frequency in Hz; non-finite or non-positive values are ignored by the
     audio layer; gain is linear `0..=1`, clamped by the audio layer.
   - `SoundState { pub tones: Vec<Tone> }` — derives `Debug, Clone, PartialEq, Default`.
     Doc comment: empty tone list means "silent right now".
   - `#[cfg(test)] mod tests` with the two tests from the brief.

2. **Modified `crates/sci-core/src/sim.rs`**
   - Added `use crate::sound::SoundState;`.
   - Added two defaulted trait methods at the end of `Simulation`:
     - `fn sound(&self) -> Option<SoundState> { None }` — doc comment explains that `None`
       means "cannot make sound at all" while `Some(SoundState { tones: vec![] })` means
       "has sound capability but is silent right now".
     - `fn active_actions(&self) -> Vec<&'static str> { Vec::new() }` — doc comment explains
       it returns ids of toggle actions currently in the "on" state.

3. **Modified `crates/sci-core/src/lib.rs`**
   - `pub mod sound;` inserted alphabetically between `sim` and `subject`.
   - `pub use sound::{SoundState, Tone};` added to the re-export list.

4. **Did NOT touch `progress.md`** — per the task instruction, the controller writes the ledger.

No new dependencies were added to `sci-core`. All identifiers and doc comments are in English
(the only Chinese text is the pre-existing `branch: "测试"` literal carried over verbatim from
the brief's test code).

## TDD evidence

### RED

Command: `cargo test -p sci-core sound`

```
error[E0432]: unresolved import `super::SoundState`
  --> crates/sci-core/src/sound.rs:22:13
   |
22 |     use super::{SoundState, Tone};
   |            ^^^^^^^^^^^ not found in `sound`

error[E0599]: no method named `sound` found for struct `Dummy` in the current scope
  --> crates/sci-core/src/sound.rs:57:24
   |
57 |         assert_eq!(sim.sound(), None);
   |                        ^^^^^ method not found in `Dummy`

error[E0599]: no method named `active_actions` found for struct `Dummy` in the current scope
  --> crates/sci-core/src/sound.rs:58:21
   |
58 |         assert!(sim.active_actions().is_empty());
   |                     ^^^^^^^^^^^^^^
help: there is a method `actions` with a similar name

Some errors have detailed explanations: E0432, E0599.
error: could not compile `sci-core` (lib test) due to 3 previous errors
```

(The 3 errors were: missing `SoundState`/`Tone` in module `sound`, and the two missing trait
methods.)

### GREEN

Command: `cargo test -p sci-core sound`

```
   Compiling sci-core v0.1.0 (/Users/weltgeist.ai/dev/yzak_adventure/science/crates/sci-core)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 1.06s

running 2 tests
test sound::tests::tone_and_sound_state_are_plain_data ... ok
test sound::tests::default_sound_and_active_actions_are_inert ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 13 filtered out; finished in 0.00s
```

### Full verification

Command:
`cargo fmt --all -- --check && cargo clippy -p sci-core --all-targets -- -D warnings && cargo test -p sci-core`

Output (pristine, no warnings):
```
    Checking sci-core v0.1.0 (/Users/weltgeist.ai/dev/yzak_adventure/science/crates/sci-core)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.45s
   Compiling sci-core v0.1.0 (/Users/weltgeist.ai/dev/yzak_adventure/science/crates/sci-core)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.34s

running 15 tests
test geom::tests::basic_operations ... ok
test geom::tests::normalized_handles_degenerate_input ... ok
test rng::tests::ranges_and_helpers_are_safe ... ok
test runner::tests::drops_backlog_after_step_cap ... ok
test runner::tests::default_actions_are_empty_and_reject_unknown_ids ... ok
test rng::tests::same_seed_same_sequence ... ok
test params::tests::rejects_invalid_specs ... ok
test params::tests::clamps_and_validates_writes ... ok
test runner::tests::pause_and_invalid_dt_do_nothing ... ok
test runner::tests::fixed_timestep_accumulates ... ok
test runner::tests::speed_scales_steps ... ok
test runner::tests::step_once_and_reset ... ok
test sound::tests::default_sound_and_active_actions_are_inert ... ok
test sound::tests::tone_and_sound_state_are_plain_data ... ok
test subject::tests::subjects_have_unique_labels_and_keys ... ok

test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests sci_core
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

15/15 passing (13 pre-existing + 2 new), fmt clean, clippy clean with `-D warnings`.

### Regression check on the rest of the workspace

Command: `cargo check --workspace --all-targets`

```
    Checking sci-core v0.1.0 (...)
    Checking sci-viz v0.1.0 (...)
    Checking sci-sims v0.1.0 (...)
    Checking sci-app v0.1.0 (...)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.19s
```

All existing simulations still compile unchanged (the new trait methods have defaults, so no
downstream `impl Simulation` needed edits).

## Files changed

- Created: `/Users/weltgeist.ai/dev/yzak_adventure/science/crates/sci-core/src/sound.rs`
- Modified: `/Users/weltgeist.ai/dev/yzak_adventure/science/crates/sci-core/src/sim.rs`
- Modified: `/Users/weltgeist.ai/dev/yzak_adventure/science/crates/sci-core/src/lib.rs`

Not touched (per instruction): `.superpowers/sdd/2026-12-26-sound-waves/progress.md`.

## Self-review findings

- **Completeness**: all four interface items from the brief exist with the exact signatures
  (`Tone`/`SoundState` fields and derives, `sound()`, `active_actions()`), and are re-exported
  at the crate root as `sci_core::Tone` / `sci_core::SoundState` so downstream tasks (3/4/7)
  can import them directly.
- **Discipline / YAGNI**: no extra types, no helper constructors, no builder methods, no
  validation logic inside `sci-core`. Frequency/gain range policy is documented but
  deliberately *not* enforced here — enforcement belongs to the audio layer (Task 3), so
  `sci-core` stays a plain-data crate with no dependencies.
- **Clippy constraints**: the crate-level `deny` list (`unwrap_used`, `expect_used`, `panic`,
  `todo`, `unimplemented`) applies only to non-test code; the new production code contains none
  of these. The test code uses `unwrap_or_default()`, which is permitted regardless.
- **Tests**: the two tests are exactly as specified in the brief — one covers the data
  shape/derives of `Tone`/`SoundState` (including `Default` yielding empty tones), the other
  covers the inert defaults of `sound()`/`active_actions()` on a minimal `Simulation` impl.
- **Style**: matched surrounding code style; `pub mod` list kept alphabetical (`sim` → `sound`
  → `subject`); doc comments present on all public items.
- **Existing simulations unaffected**: verified via workspace-wide `cargo check --all-targets`.

## Concerns

- Minor, non-blocking: the brief's snippet was written in a non-rustfmt-canonical form
  (single-line struct literal in `assert_eq!`). `cargo fmt --all` reformatted that one
  `assert_eq!` into rustfmt's multi-line style. Semantics are identical; the test bodies
  otherwise match the brief verbatim.
- The doc comments commit to audio-layer behavior (ignore non-finite/non-positive frequencies,
  clamp gain to `0..=1`) that is not yet implemented — Task 3 (audio engine) must honor it,
  otherwise the contract and the implementation would diverge.
