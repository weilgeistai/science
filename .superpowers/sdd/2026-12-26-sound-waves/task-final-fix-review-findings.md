# Task final fix review findings — 琴键与声波 / sound_waves (round 1/1)

Reviewer: fresh independent fix-round reviewer (read-only in the workspace; only this file written).
Date: 2026-12-27 17:28–17:36 HKT.
Scope: fix round 1/1 for round-1 final review (`task-final-review-findings.md`: C1, M1, L1–L4).
Workspace root: `/Users/weltgeist.ai/dev/yzak_adventure/science` (not a git repo).

File timestamps checked at 17:36:17 HKT (line numbers below are as of then):
- `crates/sci-sims/src/acoustics/mod.rs` mtime 17:25
- `README.md` mtime 17:25, 1233 lines
- `crates/sci-app/src/simulation.rs` mtime 16:06
- `crates/sci-sims/src/metals/mod.rs` mtime 17:28, `metals/scene.rs` mtime 17:27 (concurrent metal follow-up, unrelated)

## VERDICT: Accept fix round

C1 is genuinely fixed and independently reproduced clean under normal and stress conditions
(no ULP drift, no duplicate `ToneRecord`s, no stuck `stop: None` records, restart/reset clean).
M1 assertions in T7 and determinism are meaningful and fail under a reverted-origin mutation.
L1–L4 are addressed (L4 with one small wording nit; L1's known tautology in
`oscilloscope_window_is_stationary` remains but the meaningful output-level pin the round-1 review
suggested is present). No Critical/Medium regressions found. Remaining items are Low/Info:
one concurrent README test-count drift (402 vs measured 405, caused by metal tests landing at
17:27–17:28 after README's 17:25 edit) and small doc/comment nits.

---

## Commands actually run (workspace, 17:28–17:35 HKT)

| Command | Actual result |
|---|---|
| `cargo fmt --all -- --check` | exit 0, no output |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0; `Checking sci-sims … Checking sci-app … Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 1.25s`; no warnings |
| `cargo test -p sci-sims acoustics` | exit 0; **42 passed, 0 failed, 0 ignored** (258 filtered out; 258 = 300 total − 42, 3 more than report's 255 because metal tests landed after 17:25) |
| `cargo test -p sci-app sound_waves` | exit 0; **1 passed, 0 failed, 0 ignored** (38 filtered out) |
| `cargo test --workspace` | exit 0; **405 passed, 0 failed, 0 ignored**; log `/tmp/fix-review-workspace-test.log` |

Workspace breakdown from the run (`grep "test result" /tmp/fix-review-workspace-test.log`):

| Target | Passed | Note |
|---|---|---|
| sci-app (src/main.rs) | 39 | unchanged |
| sci-core (src/lib.rs) | 17 | unchanged |
| sci-sims (src/lib.rs) | 300 | report measured 297 at 17:25; +3 from concurrent metal edits (metals/mod.rs 17:28, metals/scene.rs 17:27); acoustics still 42 |
| sci-viz (src/lib.rs) | 49 | unchanged |
| doc-tests (3 targets) | 0 | — |
| **Total** | **405** | README.md:1133 still says `402 个测试覆盖` (see Low-1) |

`cargo test --workspace` exited 0; no warnings in the log; all failures outside sound-waves: none.

---

## Independent verification (scratch copy outside the workspace; repo untouched)

Scratch workspace `/tmp/soundwaves-fix-review` (copy of `Cargo.toml`, `Cargo.lock`,
`crates/sci-core`, `crates/sci-sims`; members trimmed to those two crates),
target dir `/tmp/soundwaves-fix-review-target`. Tests used only the public `Simulation` API except
one appended `#[cfg(test)]` module in the scratch copy used to inspect private `tone_log` / `song_origin`.

### C1 — independent reproduction of the fix

Fixed code, fixed `dt = 1/120 s`, `play_song` after `start_steps` fixed steps:

| start_steps | 0.5 s | 2.0 s | 5.0 s | 10.0 s | 14.9 s |
|---|---|---|---|---|---|
| 0 | 4 tones / 5 series | 4 / 6 | 4 / 6 | 4 / 9 | 4 / 5 |
| 1 | 4 / 5 | 4 / 6 | 4 / 6 | 4 / 9 | 4 / 5 |
| 2 | 4 / 5 | 4 / 6 | 4 / 6 | 4 / 9 | 4 / 5 |
| 3 | 4 / 5 | 4 / 6 | 4 / 6 | 4 / 9 | 4 / 5 |
| 5 | 4 / 5 | 4 / 6 | 4 / 6 | 4 / 9 | 4 / 5 |
| 30 | 4 / 5 | 4 / 6 | 4 / 6 | 4 / 9 | 4 / 5 |
| 60 | 4 / 5 | 4 / 6 | 4 / 6 | 4 / 9 | 4 / 5 |
| 240 | 4 / 5 | 4 / 6 | 4 / 6 | 4 / 9 | 4 / 5 |

Every row: `listed=4`, `unique=true`, readout `频率` = 24 chars (4 frequencies), names identical
across all `start_steps`:
- 0.5 s: `C4 · E4 · G4(旋律) · G4`
- 2.0 s: `C4 · E4 · G4 · C5(旋律)`
- 5.0 s: `D4 · F4 · A4 · D5(旋律)` (no opening-bar ghosts)
- 10.0 s: `C4 · E4 · A4 · C5(旋律)`
- 14.9 s: `C4 · E4 · G4 · C5(旋律)`

Private-state check (`PRIVATE` output in scratch test), same 8 `start_steps` × 5 checkpoints = 40
rows: **`open == 4` in all 40** (no stuck `stop: None`), `tone_log` bounded (`log_total` = 4 at
0.5/14.9 s, 5 at 2/5 s, 8 at 10 s; max 8), `sounding` 4 (8 at 10 s due to release tails), 3 keys lit.

Other state checks:
- Auto-stop at ~16 s (started after 60 steps): `song_readout="未播放"`, `tones=0`,
  `chart_series=1`, `chart0="静音 (silence)"`, `active=[]`, label `"播放歌曲"`; private:
  `open=0 total=0 song_origin=0 song=None`.
- Manual stop at t>0, then restart after a gap: `after_stop=(0, "—", "未播放")`;
  `restarted=(4, "C4 · E4 · G4 · C5(旋律)", "C 大三和弦 (C major)", 9)`.
- Stop and immediate restart at the exact same simulation time: at 1 s into new song
  `(4, "C4 · E4 · G4 · C5(旋律)", "C 大三和弦 (C major)")`.
- Reset during playback at t>0: private `song_origin=0 song=None log=0`, readout `未播放`,
  `active=[]`, tones 0; replaying afterwards gives clean `(4, "C4 · E4 · G4 · C5(旋律)", "C 大三和弦 (C major)")`.
- Varied dt `{1/60, 1/120, 1/144, 0.013, 0.017, 0.05}` × pre-start `{0, 0.008, 0.137, 0.5, 1.3} s` ×
  song times `{1, 5, 10, 14.9} s` (120 rows): all `tones=4`, `unique=true`, expected names.
  (Reason: gate times are derived from the constant `song_origin`, so they are bit-identical every
  call regardless of accumulated `time`/`elapsed`.)
- Determinism (two runs, 37-step prelude, 900 steps): `output_eq=true sound_eq=true`.
- T7-mirror at 1.0 s into a song started after 62 fixed steps (`2` show-frame steps + `30` advances):
  `tones=4 names="C4 · E4 · G4 · C5(旋律)" series=9`.

### Mutation checks (scratch copy only)

1. Reverted `let origin = self.song_origin;` → `let origin = self.time - self.song.unwrap_or(0.0);`:
   - `song_started_after_t0_stays_clean` FAILS with the same numbers as round-1
     (`start_steps=1 t=0.5: tones=28 open=28 series=29`; `30 @ 0.5: 124/125`; `60 @ 0.5: 156/157`;
     `60 @ 5: 341/343`; `60 @ 10: 388/393`; `unique=false`).
   - `deterministic_same_steps_same_output` FAILS: `t > 0 起播后应只有 4 个正在响的音` left 72 / right 4.
   - T7 sequence mirrored against `PianoWaveSim` (2+60 pre steps, play, 120 steps):
     `tones=92 series=97`, readout repeats `C4 · C4 · …`; the new T7 assertions
     (`tones==4`, exact names, `series in 5..=10`) all fail. (The actual `sci-app` T7 test was not
     recompiled under mutation to avoid a from-scratch egui/rodio build; its assertions are on the
     identical `PianoWaveSim` state and the round-1 review measured 92/97 for the same sequence.)
   - Other 40 acoustics tests still pass under this mutation except those two (mutation result:
     40 passed / 2 failed).
2. Removed the new `&& r.stop.is_none()` from `sync_song`'s `exists` predicate (after restoring origin):
   `restarted_song_does_not_reuse_stopped_records` FAILS:
   `重新起播后应有 4 个音：C4 · G4(旋律)` left 2 / right 4. The dedupe hardening is covered.

### L1 / L2 / L3 / L4 + test-prelude checks

- **L1** (`mod.rs:2100-2135`): `oscilloscope_window_is_not_anchored_at_note_start` now asserts
  `points[0][0] == 0.0` and `points[180][0] == window * 1000.0` (±1e-9) from `output()` (lines
  2126-2134), with `window` from `wave_window_span()`. Passes. Residual tautology in
  `oscilloscope_window_is_stationary` (`mod.rs:2013-2014, 2024-2025`) still reads the literal 0.0
  from `wave_window_span()` (`mod.rs:812-815`), as the fix report acknowledges; the meaningful
  output-level x anchor/span pin is now present in the other test. Sound as the round-1 suggested
  cheap hardening.
- **L2** (`mod.rs:1383-1409`): manual C/E/G held `7 × 0.05 = 0.35 s` (> 0.3 s slow-mo attack)
  before release. Independent replay: `tones_held=7`, `series=8`, total-wave peak
  **1.552711132** at t = 0.4 s. (Note `step(0.1)` clamps to 0.05 s, so release is at t = 0.4 s, not
  0.45 s; see Info-1.) Peak is > 1.0 (would be ~0.4 with the old one-step hold: attack factor
  ≈ 0.067) and ≤ 1.65 + 1e-9; all finite; `series.len() == 8` kept. Meaningful.
- **L3** (`README.md:1080-1082`): now says audio uses 15 ms linear attack / 25 ms linear release,
  display uses the same fade intent but a raised-cosine curve slowed 20×, not sample-synced.
  Verified against `crates/sci-app/src/audio.rs:14,16,111-123` (linear per-sample ramps
  `1/(ATTACK_SECS*sr)`, `1/(RELEASE_SECS*sr)`) and `mod.rs:74,452-476`
  (`ENVELOPE_SLOWMO = 20.0`, raised-cosine). Old "同一包络形状" wording is gone from README.
  Accurate.
- **L4** (`mod.rs:29`): METADATA note now says `G4–F5（高八度部分为 C5–F5）`. Verified against
  `MELODY_EVENTS`: min midi 67 = G4, max midi 77 = F5; notes ≥ C5 (midi 72) span 72–77 = C5–F5.
  Accurate; README already said G4–F5. One small wording nit remains (Low-2). Pre-existing code
  comment at `mod.rs:148` still says `（G 调起句，C4–F5）` (not user-facing; Info-2).
- **Modified preludes**:
  - `stopping_song_midway_returns_to_idle` (`mod.rs:1351-1362`): only adds `sim.step(0.2)` before
    `play_song` and `assert_eq!(sim.song_origin, 0.0, "停止后应清空歌曲起点")` after stop. Original
    assertions (readout `未播放`, label `播放歌曲`, `tones.is_empty()`, `active_actions().is_empty()`)
    are unchanged. The prelude makes `song_origin` 0.2 before stop, so the new assertion is
    sensitive.
  - `reset_clears_everything` (`mod.rs:1452-1466`): only adds `sim.step(0.2)` before `play_song`
    and `assert_eq!(sim.song_origin, 0.0, "重置应清空歌曲起点")` after reset. Original assertions
    (time 0, active empty, sound empty, label, readout, silence chart) unchanged; prelude makes the
    new assertion sensitive (origin 0.2 before reset). No weakening.
- **M1**:
  - T7 (`crates/sci-app/src/simulation.rs:1099-1128, 1157-1160`): adds `sound().tones.len() == 4`,
    exact `["C4", "E4", "G4", "C5(旋律)"]`, `chart.series.len() in 5..=10`, and empty tones after
    auto-stop; all original assertions kept. Clean values 4 / 9; pre-fix values 92 / 97 fail.
  - Determinism (`mod.rs:1512-1536`): adds `tones.len() == 4`, duplicate-name check on
    `正在响的音`, `chart.series.len() <= 12`. Clean state: 4 tones, 9 series (4 active + 4
    opening-bar release tails + 1 sum); mutation fails with 72 tones. Non-vacuous.

---

## Findings by severity

### Critical
None. C1 fixed at `mod.rs:517, 554, 681, 687, 933, 1081`; verified above.

### Medium
None. M1 addressed and mutation-verified.

### Low

**Low-1 — README test count is now stale by 3 (402 vs measured 405); external concurrent cause.**
`README.md:1133` says `402 个测试覆盖`; `cargo test --workspace` at 17:29–17:32 measured
**405** (sci-app 39 / sci-core 17 / sci-sims 300 / sci-viz 49; doc-tests 0).
At the fix report's measurement time (17:25) 402 was accurate (README mtime 17:25). After that,
another agent edited `crates/sci-sims/src/metals/mod.rs` (17:28) and `metals/scene.rs` (17:27),
adding 3 tests (sci-sims 297 → 300; acoustics stayed 42, metals now 39). The fix report itself
flagged that concurrent agents could change the count. Not a sound-waves code defect, but the
README number does not match the current workspace and should be recounted (`402` → `405` or
whatever is measured) once concurrent plans settle.

**Low-2 — METADATA note's trailing "比这排 C4–B4 的琴键高" now reads as applying to all of G4–F5.**
`crates/sci-sims/src/acoustics/mod.rs:29`:
`旋律用到了 G4–F5（高八度部分为 C5–F5），比这排 C4–B4 的琴键高：…`
G4/A4/B4 are within the C4–B4 keyboard range; only the parenthetical C5–F5 part is higher.
The range fix is correct, but the clause is slightly loose for a kid-facing hint. Optional
tightening: `…旋律用到了 G4–F5，其中高八度的 C5–F5 比这排 C4–B4 的琴键高：…` (Low, non-blocking).

**Low-3 — L1 residual tautology in `oscilloscope_window_is_stationary` (acknowledged).**
`mod.rs:2013-2014, 2024-2025` still assert `start == 0.0` from `wave_window_span()` which returns
the literal `0.0` (`mod.rs:812-815`). Meaningful output-level x start/span is now pinned in
`oscilloscope_window_is_not_anchored_at_note_start` (`mod.rs:2126-2134`), so behavior is covered;
optional cleanup would move the output-level assertions into the stationary test or drop `start`
from `wave_window_span()`.

### Info

- **Info-1 — Fix report's L2 analytic peak/timestamp is slightly off; test is correct.**
  Report says "peak at release t = 0.45 s ≈ 1.544". Because `step(0.1)` clamps `dt` to 0.05 s
  (`mod.rs:942`), the sequence `step(0.1)` + press + `7 × step(0.05)` releases at **t = 0.4 s**, and
  the measured peak is **1.552711132** (matches Python grid recomputation at t = 0.4 exactly;
  at t = 0.45 it would be 1.54406). Bounds `> 1.0` and `<= 1.65 + 1e-9` are unaffected, and the
  test comment ("按住 0.35 s") is accurate.
- **Info-2 — Pre-existing inaccurate comment at `mod.rs:148`.** `/// …主旋律（G 调起句，C4–F5）`
  still says C4–F5 although `MELODY_EVENTS` is G4–F5. Not user-facing; out of fix scope.
- **Info-3 — Loose series bounds.** Determinism `series.len() <= 12` (clean 9, `mod.rs:1527-1536`)
  and T7 `5..=10` (clean 9, `simulation.rs:1119-1128`) are loose but still catch the C1
  explosion (72 tones / 97 series); tightening to e.g. `<= 10` in determinism is optional.
- **Info-4 — L1 output-level x check scope.** Pins that output x starts at 0 ms and spans the
  window; a hypothetical re-anchor that still remaps into `[0, window]` would not be caught, but
  this matches the round-1 suggested cheap hardening.
- **Info-5 — `restarted_song_does_not_reuse_stopped_records` setup.** The test sets private
  `sim.time`/`sim.song` directly (leaving `song_origin = 0`, which equals the origin); fine for a
  unit test and it does catch removal of the `stop.is_none()` dedupe check (verified).

---

## Disposition of round-1 findings

| Round-1 item | Status | Evidence |
|---|---|---|
| C1 Critical (ghost ToneRecords at t>0) | **Fixed** | `mod.rs:517,554,681,687,933,1081`; independent 40-row matrix + private `open==4`, log ≤ 8, dt sweep, restarts, reset, auto-stop; mutation reproduces old numbers |
| M1 Medium (T7/determinism blind) | **Fixed** | `simulation.rs:1099-1128,1157-1160`; `mod.rs:1512-1536`; mutations fail (72 tones; 92/97) |
| L1 Low (tautological window start) | **Addressed (residual noted)** | `mod.rs:2126-2134` output x start/span pin; `oscilloscope_window_is_stationary` tautology remains (Low-3) |
| L2 Low (overlay peak not stressed) | **Fixed** | `mod.rs:1388-1407`; measured peak 1.5527 > 1.0, ≤ 1.65; old hold would be ~0.4 |
| L3 Low (README envelope wording) | **Fixed** | `README.md:1080-1082`; matches `audio.rs:14,16,111-123` and `mod.rs:74,452-476` |
| L4 Low (METADATA melody range) | **Fixed (wording nit Low-2)** | `mod.rs:29`; matches `MELODY_EVENTS` 67–77 / 72–77 |

## Bottom line

All blocking/medium items from round 1 are resolved and independently verified; the new regression
and strengthened tests are sensitive (mutation-checked). fmt / clippy / workspace tests are green
(405 passed). Remaining items are non-blocking: recount README's test total after concurrent metal
tests settle (currently 402 vs measured 405), and two minor wording/tautology nits. Verdict:
**Accept fix round**.
