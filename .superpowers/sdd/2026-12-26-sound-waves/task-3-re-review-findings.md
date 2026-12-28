# Task 3 re-review findings — fix round 1 (scoped: I1 + I2)

**Verdict: Accept fix round.** 0 Critical / 0 Important / 0 new Minor worth adopting now.
Reviewer was independent (fresh agent); on-disk implementation audited line by line, all
verification commands re-run by the reviewer, and both non-vacuousness claims re-proven
by the reviewer's own mutation experiment in an isolated /tmp clone (real tree untouched).

## Measured numbers (reviewer's own runs, real tree, 2026-12-26 ~19:4x)

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | clean, no output |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean, zero warnings |
| `cargo test -p sci-app audio` | **11 passed; 0 failed** (23 filtered out) |
| `cargo test -p sci-app` | **34 passed; 0 failed** |
| `cargo test --workspace` | sci-app **34** / sci-core **15** / sci-sims **200** / sci-viz **23** = **272 passed; 0 failed** |

Concurrency note: sci-sims is 200 vs the 199 baseline at fix time. The concurrent
molecular agent (Task 5) is editing `crates/sci-sims/src/reaction/{mod,molecules}.rs`
(mtimes 19:30/19:31, i.e. after the fix round's 19:26). Their +1 test accounts for the
delta; all 200 pass, so nothing here is attributable to this fix either way.

## I1 — fold oscillators by unique frequency: VERIFIED in code

`crates/sci-app/src/audio.rs`:

- Per-unique-frequency table: `set_targets` (audio.rs:61-107) folds cleaned tones into
  `targets: Vec<(f64, f32)>`; same frequency sums via `*sum = (*sum + gain).min(1.0)`
  (audio.rs:79); find-or-insert guarantees uniqueness.
- **Incremental min == final clamp — argument checked and holds**: the input filter
  (audio.rs:66-71) admits only `gain` finite and `> 0.0`, then `.clamp(0.0, 1.0)`
  (audio.rs:74), so every added gain g ∈ (0, 1]. Induction: s_k = min(s_{k-1} + g_k, 1.0)
  with min(min(S,1)+g, 1) = min(S+g, 1+g, 1) = min(S+g, 1) for g ≥ 0; running sum stays
  ≤ 1.0 so no f32 overflow (max intermediate 2.0); summation order identical to a
  single-pass Σ then min. Exact, not approximate.
- `set_targets` never touches phase: the only `.phase` write in the function is the
  `phase: 0.0` constructor of a *new* oscillator (audio.rs:103); the existing-oscillator
  loop (audio.rs:85-91) writes `target` only.
- New unique frequency enters at `gain: 0.0, target: <folded gain>, phase: 0.0`
  (audio.rs:99-104); add loop skips frequencies already present (audio.rs:94-97, same
  exact-equality rule as the fold).
- Absent frequencies get `target = 0.0` via `.unwrap_or(0.0)` (audio.rs:90); fade +
  removal in `next_sample` (audio.rs:125 skip, audio.rs:134-135 retain) unchanged from
  the brief-pinned behavior.
- Input cleaning preserved verbatim: brief's filter predicate, gain clamp, `take(MAX_TONES)`
  (audio.rs:66-74). `next_sample` envelope rates, removal predicate, `(sum * MASTER_GAIN).tanh()`
  all match the brief text exactly.
- The 5 pinned tests are unchanged (audio.rs:229-324): compared against the brief line by
  line — same inputs, sample counts, bounds and messages; only rustfmt struct-literal
  reformatting differs. `synth_sums_two_tones_without_overflow`: 440×2 @ 0.3 → folded
  target 0.6 → steady peak = tanh(0.6·0.6) = tanh(0.36) ≈ 0.345, inside pinned 0.30..=0.40.

## I1 test integrity: NON-VACUOUS (reviewer's own mutation experiment)

Setup: workspace cloned to /tmp with APFS copy-on-write; baseline re-run there = 11 passed.
Mutation M1: `set_targets` rewritten as the faithful pre-fix per-tone behavior (each tone
claims its own oscillator; first same-frequency tone reuses the running one, extras create
fresh phase-0 oscillators; no fold/sum/clamp). Result in the clone:

```
synth_folds_same_frequency_tones_into_one_clamped_target  FAILED  同频率折叠为一个振荡器, left: 2, right: 1
synth_keeps_one_oscillator_per_frequency_across_calls     FAILED  同频率只能有一个振荡器, left: 2, right: 1
test result: FAILED. 9 passed; 2 failed
```

Byte-for-byte the RED the fix report claims. Two conclusions, both important:

1. The two new tests fail under the reverted behavior → non-vacuous, and the phase
   reset variant would be caught by `assert_eq!(oscillators[0].phase, phase_before)`
   (audio.rs:355-358) plus the per-oscillator phase assertions in the third-frequency test
   (audio.rs:459-461).
2. **The pinned `synth_sums_two_tones_without_overflow` passes under M1** (two fresh
   phase-0 oscillators are coincidentally in phase) — independently confirming the
   review-round premise that the pinned test cannot catch I1. The new tests are the
   actual regression guard.

`synth_folds_...` (audio.rs:370-415) asserts the sum directly (0.3+0.3 → target ≈ 0.6,
unclamped) and the clamp directly (0.8+0.8 → target ≈ 1.0 exact), plus steady peak
0.50..=0.57 ≈ tanh(0.6·1.0) = 0.537. `synth_third_frequency_...` (audio.rs:418-510)
checks new-frequency entry (len 3, gain 0, phase 0), existing targets unchanged, fade-out
(retain 3 → target 0 → removed → len 2; 4800 samples ≫ the ~480 needed), survivors still
sound. The `zip(&phases_before)` correctly truncates to the two pre-existing oscillators.
All math in the tests checked (e.g. fade-out needs 0.4·1200 = 480 samples < 4800).

## I2 — audio start latched per session: VERIFIED in code

`crates/sci-app/src/app.rs`:

- `audio_attempted: bool` field (app.rs:70), `false` in `new()` (app.rs:90).
- `ensure_audio_started<E>` (app.rs:123-132): sets `attempted = true` and calls `start()`
  only when not yet attempted. Failure → `audio` stays `None` forever after; success →
  engine kept, never rebuilt. Generic `<E>` is test-only, no runtime cost.
- Call site (app.rs:175) is inside the `sound() == Some` branch only, passing the
  destructured `audio` / `audio_attempted` fields (app.rs:150-158) — verified by reading.
- `sound() == None` → `engine.silence()` (app.rs:179-181) and screen-transition silence
  (app.rs:186-188) unchanged from the brief.
- Engine silence on `sound() == None` and drop-stops-audio semantics unchanged (audio.rs:219-221).

Tests headless and both paths exercised with counting fake closures: failure
(app.rs:203-220, 3 frames → `attempts == 1`, `audio == None`) and success
(app.rs:223-235, 2 frames → `attempts == 1`, `audio` still `Some(())`, so a rebuild/replace
would also be caught by the counter). Mutation M2 in the clone (helper body replaced with
unconditional `*audio = start()`):

```
app::tests::audio_start_failure_is_latched_for_the_session      FAILED  left: 3, right: 1
app::tests::audio_start_success_keeps_the_engine_without_restarting FAILED  left: 2, right: 1
test result: FAILED. 9 passed; 2 failed
```

Matching the fix report verbatim → non-vacuous. Limitation (acceptable): the tests drive
the helper directly, not `ui()`; the one-line call site is verified by reading only.
"Real device behavior unchanged" is not headlessly testable, as the report states; risk is
covered by both paths sharing the single latched branch.

## Scope discipline: CLEAN

- Fix-round mtimes: only `crates/sci-app/src/audio.rs` and `crates/sci-app/src/app.rs`
  (both 19:26). `main.rs` 18:11, `sci-app/Cargo.toml` 18:07, `simulation.rs` 18:42 all
  predate the fix; `main.rs` still just `mod audio;` + deny attrs, `Cargo.toml` still the
  single rodio 0.23 playback dep.
- No changes to sci-core (17:23), sci-viz (17:50), or sci-sims outside the concurrently
  edited reaction files (19:30/19:31, molecular agent). No `simulation.rs` audio references
  (grep clean → headless isolation intact). No `MUTATION` leftovers anywhere in `crates/`
  (grep clean); the reviewer's mutations lived only in the /tmp clone, since deleted.
- Note: the reviewer cannot byte-diff against the pre-fix state (no git); mtime evidence +
  the fact that all previously reported behavior/tests still hold is the available proof.

## Verified independently vs trusted

Independently verified (code audit + own runs + own mutations): all of I1/I2 semantics;
incremental-min==clamp proof; pinned tests unchanged; new-test non-vacuousness for both
fixes (including that the pinned sum test passes under the mutation); fmt/clippy/test
numbers; scope via mtimes; no mutation leftovers.

Trusted (cannot be re-established without git or hardware): that the fix round touched
nothing beyond mtimes suggest; the exact text of the lost round-1 Minor findings; real-device
success-path behavior; that the interrupted earlier run's code was itself written
against this exact brief (though the audit shows it complies, which is what matters).

## Carry-over / deferred notes (none Important, no action required)

- The latch never resets: a session that fails once stays silent even if a device appears
  later. This is the adopted ruling's explicit semantics ("at most once per session");
  recorded, not a finding.
- Frequency matching is exact `f64 ==`, so two tones a fraction of a cent apart do not
  fold — this is the brief-pinned matching rule and is used consistently by both the fold
  and the oscillator table. Consistency is what matters; noted for the record.
- Phase wrap subtracts TAU once (audio.rs:129-131), so extreme frequencies keep a large
  phase (bounded output, precision loss only) — pre-existing, unchanged by this fix, out
  of scope for a fix-round re-review.
- `SynthCore::is_silent` still `#[cfg_attr(not(test), allow(dead_code))]` (audio.rs:143) —
  pre-existing, documented, consumed by Tasks 4+.
- The 2 latch tests exercise the helper rather than the `ui()` call site (call site read
  and confirmed correct; single line).
