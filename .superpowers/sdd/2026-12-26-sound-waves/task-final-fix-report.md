# Task final-review fix report — 琴键与声波 / sound_waves

Fix round 1/1 for the NOT READY final review (`task-final-review-findings.md`).
Date: 2026-12-27 ~16:20–17:30 HKT. Workspace: `/Users/weltgeist.ai/dev/yzak_adventure/science` (no git).
Files touched (scope respected): `crates/sci-sims/src/acoustics/mod.rs`, `crates/sci-app/src/simulation.rs`,
`README.md` (L3 wording + measured test count). Other agents' files (`biology/mitosis.rs`,
`sci-viz/src/scene.rs`, `sci-viz/src/theme.rs`) untouched.

## C1 (Critical) — root cause

`sync_song` recomputed the song origin every step as `origin = self.time - elapsed`, where `self.time` and
`elapsed` are two independently accumulated sums of `dt` (`step` adds `dt` to each). For any song started at
`t > 0`, `fl(time − elapsed)` differs from the true origin by ULPs as `elapsed` grows. Every gate time
(`gate_start`, `gate_end`) is derived from that drifted origin, while dedupe/close used exact float equality
(`r.start == gate_start`). Consequence: a ULP-different `gate_start` pushes a duplicate `ToneRecord`, and records
created with earlier `gate_start` values never match the close branch, leaving `stop: None` forever. `prune_log`
retains every `stop.is_none()` record, so ghosts accumulate without bound (156 tones at 0.5 s when started after
60 fixed steps); `active_tones`/`sound`/`lit_keys`/wave chart all see the duplicates.

## Fix (diff summary)

`crates/sci-sims/src/acoustics/mod.rs`:
- Added field `song_origin: f64` to `PianoWaveSim`, initialized to `0.0`.
- `trigger_action(ACTION_PLAY_SONG)` start branch sets `self.song_origin = self.time` (before/alongside
  `self.song = Some(0.0)`).
- `stop_song` and `reset` clear `self.song_origin = 0.0`.
- `sync_song(&mut self)` now starts with `let origin = self.song_origin;`; the `elapsed` argument was removed
  (`step` still accumulates `elapsed` for the 15 s auto-stop). `gate_start`/`gate_end` are therefore bit-identical
  on every step, so the existing exact equality dedupe/close checks work and no record with `stop: None` is left
  behind.
- Hardened dedupe: the `exists` predicate now also requires `r.stop.is_none()`. A previously stopped record that
  happens to share `(role, start, frequency)` (e.g. restarting the song at a timestamp equal to an earlier gate
  start) can no longer suppress the new note. Closing already required `stop.is_none()`.

No algorithm redesign; total gate logic unchanged.

## RED → GREEN evidence (start_steps × t_song, fixed dt = 1/120 s)

Regression test `acoustics::tests::song_started_after_t0_stays_clean` steps `start_steps` fixed steps before
`play_song`, then checks `0.5 / 2 / 5 / 10 s` into the song.

RED — old code (`origin = self.time - elapsed`), `cargo test -p sci-sims --lib acoustics::tests::song_started_after_t0_stays_clean`:

| start_steps | t=0.5 s | t=2.0 s | t=5.0 s | t=10.0 s |
|---|---|---|---|---|
| 0 | tones=4 series=5 (pass) | 4 / 6 (pass) | 4 / 6 (pass) | 4 / 9 (pass) |
| 1 | **28 / 29** | **32 / 34** | **36 / 38** | **40 / 45** |
| 30 | **124 / 125** | **123 / 125** | **231 / 233** | **215 / 220** |
| 60 | **156 / 157** | **152 / 154** | **341 / 343** | **388 / 393** |

All failures also had `open=tones` (never-closing ghosts) and `unique=false`; e.g. `start_steps=60 t_song=0.5`
listed `C4` repeated 31×, `E4` 31×, `G4(旋律)/G4` alternating 48× (156 tones, 157 chart series). Numbers match
the final reviewer's independent reproduction exactly.

GREEN — after fix (actual values printed from the same test, then print removed):

| start_steps | t=0.5 s | t=2.0 s | t=5.0 s | t=10.0 s |
|---|---|---|---|---|
| 0 | 4 tones / 5 series | 4 / 6 | 4 / 6 | 4 / 9 |
| 1 | 4 / 5 | 4 / 6 | 4 / 6 | 4 / 9 |
| 30 | 4 / 5 | 4 / 6 | 4 / 6 | 4 / 9 |
| 60 | 4 / 5 | 4 / 6 | 4 / 6 | 4 / 9 |

`open=4` and `unique=true` in all 16 rows; names identical across `start_steps`:
- 0.5 s: `C4 · E4 · G4(旋律) · G4`
- 2.0 s: `C4 · E4 · G4 · C5(旋律)`
- 5.0 s: `D4 · F4 · A4 · D5(旋律)` (opening-bar ghosts gone)
- 10.0 s: `C4 · E4 · A4 · C5(旋律)`

Mutation check (reintroduced `origin = self.time - self.song.unwrap_or(0.0)`, then restored; verified line is
`let origin = self.song_origin;`): all three strengthened tests fail on the bug —
- `song_started_after_t0_stays_clean`: `start_steps=1 t_song=0.5: tones=28 …`
- `deterministic_same_steps_same_output`: `assertion left == right failed: t > 0 起播后应只有 4 个正在响的音`
- `sound_waves_screen_renders_headlessly_through_song`: `assertion left == right failed: t > 0 起播 1 s 后应只有 4 个正在响的音（无幽灵音）`

## Test changes

`crates/sci-sims/src/acoustics/mod.rs`:
- **New** `song_started_after_t0_stays_clean` (C1 regression, above; also asserts `open` records == 4, exact
  series 5/6/6/9, exact readout names and uniqueness).
- **New** `restarted_song_does_not_reuse_stopped_records`: stops and restarts at the exact same timestamp
  (beat 13 = 7.8 s, where an old stopped Em chord record shares `start` with the new C chord E4/G4); asserts 4
  active tones and readout `C4 · E4 · G4(旋律) · G4` / C major. Guards the `stop.is_none()` dedupe hardening.
- `stopping_song_midway_returns_to_idle`: prepends `sim.step(0.2)` so the song starts at t > 0; adds
  `assert_eq!(sim.song_origin, 0.0)` after stop. Existing assertions unchanged.
- `reset_clears_everything`: prepends `sim.step(0.2)` before `play_song` so `song_origin` is nonzero (0.2) before
  reset; adds `assert_eq!(sim.song_origin, 0.0)` after reset. Existing assertions unchanged.
- **M1** `deterministic_same_steps_same_output` (song starts at 0.4 s): keeps `a == b` output/sound equality and
  adds `sound().tones.len() == 4`, no duplicate names in 「正在响的音」, and `chart.series.len() <= 12`
  (4 active + 4 opening-bar/release-tail song components + 3 manual-key release tails + 1 sum).
- **L2** `manual_key_can_overlay_song_and_peaks_stay_finite`: holds C/E/G for 0.35 s (7 × 0.05 s, longer than the
  300 ms slow-mo attack) before release, so the overlay really stresses the fixed ±1.0 axis. Keeps
  `series.len() == 8`; asserts total-wave peak `> 1.0` and `<= 1.65 + 1e-9`, all finite. (Recomputed analytic
  peak at release t = 0.45 s ≈ 1.544.) The old 0.05 s hold gave attack factor ≈ 0.067 and peak ≈ 0.8.
- **L1** `oscilloscope_window_is_not_anchored_at_note_start`: adds output-level checks
  `points[0][0] == 0.0` and `points[180][0] == window * 1000.0` (±1e-9), so a re-anchor inside `wave_series()`
  would now be caught. (`oscilloscope_window_is_stationary` still reads `wave_window_span()` whose start is the
  literal 0.0; its start assertions remain tautological in isolation, but the actual chart x-anchor is now pinned
  by the output-level checks.)

`crates/sci-app/src/simulation.rs`:
- **M1** `sound_waves_screen_renders_headlessly_through_song`: all existing assertions kept verbatim; at 1.0 s
  into the song (started after 30 advances ≈ 0.52 s) it now also asserts `sound().tones.len() == 4`, exact
  sounding readout `["C4", "E4", "G4", "C5(旋律)"]` (no duplicates), and chart series count in `5..=10`
  (clean value is 9 including release tails). After the 15 s auto-stop it also asserts `sound().tones.is_empty()`.

Documentation:
- **L4** `METADATA.note`: `高八度的 C5–F5` → `G4–F5（高八度部分为 C5–F5）`; verified `MELODY_EVENTS` midi range
  67–77 = G4–F5, matching README. T8/T9 sentinel sentences untouched (I3 duplicate 驻波 sentences left as-is).
- **L3** README 科学依据·琴键与声波: replaced 「与画面波形用同一包络形状但不要求采样级同步」 with
  「画面波形沿用同样的淡入淡出意图，但用更圆滑的升余弦曲线 (raised-cosine) 且慢放 20 倍，与音频不要求采样级同步」;
  audio side now explicitly says 15 ms 线性淡入 / 25 ms 线性淡出 (matches `audio.rs` linear ramps).
- README test count `396` → `402` (measured 17:25 HKT; see below).

## Verification (final state)

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | exit 0 (clean) |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0; `Finished dev profile … in 1.00s`; no warnings |
| `cargo test -p sci-sims acoustics` | **42 passed**, 0 failed (255 filtered out) |
| `cargo test -p sci-app sound_waves` | **1 passed**, 0 failed (38 filtered out) |
| `cargo test --workspace` | **402 passed, 0 failed, 0 ignored** — sci-app 39, sci-core 17, sci-sims 297 (acoustics 42), sci-viz 49; doc-tests 0; log `/tmp/final-fix-workspace-test-final.log` (final re-run after the last test edit: sci-sims unit target 117.03 s, exit 0) |

Measured at 2026-12-27 17:25 HKT (confirmed by the final re-run ~17:35 HKT with the same 402): baseline 396 → 402 = +2 acoustics tests from this fix + 4 concurrent sci-viz
tests (45 → 49); app 39 / core 17 unchanged, sims 295 → 297. README count updated to 402. If concurrent agents
change counts after this timestamp, the README number may need a final recount.

## Deviations / notes

- `sync_song` no longer takes `elapsed` (internal private method); `step` still uses `elapsed` for the 15 s
  auto-stop. No behavior change.
- Dedupe `exists` gained `r.stop.is_none()` (beyond the reviewer's minimal origin-only fix) to make stop/restart at
  the same gate timestamp robust; covered by `restarted_song_does_not_reuse_stopped_records`.
- Two existing tests (`stopping_song_midway_returns_to_idle`, `reset_clears_everything`) got a `step(0.2)` prelude
  so the new `song_origin == 0.0` assertions are actually sensitive; their original assertions are unchanged.
- Transient tooling slip: a first `rustfmt --edition 2021` invocation mis-formatted `acoustics/mod.rs` (workspace
  uses edition 2024) and errored on `simulation.rs`; re-ran `rustfmt --edition 2024` on both files and
  `cargo fmt --all -- --check` is clean. No semantic changes.
- L1's tautological `wave_window_span()` start assertions in `oscilloscope_window_is_stationary` were left (noted
  above); the meaningful output-level check lives in `oscilloscope_window_is_not_anchored_at_note_start`.
- I3 duplicate 驻波 sentences in `METADATA.note` intentionally left untouched (out of fix scope).
- `progress.md` not edited (per instructions); no git repository, no commits.
