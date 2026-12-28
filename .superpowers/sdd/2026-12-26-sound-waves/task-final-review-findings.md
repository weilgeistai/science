# Task final review findings — 琴键与声波 / sound_waves

Reviewer: fresh independent FINAL reviewer (read-only; workspace untouched except this file).
Date: 2026-12-27 ~15:52–16:00 HKT.
Scope: sound_waves feature after T1–T10 including T8 rework (key dip/spring + standing-wave mode) and
T9 rework (3 rounds: slow traveling wave, slowed envelope, adaptive window, x_label).
Workspace root: `/Users/weltgeist.ai/dev/yzak_adventure/science` (not a git repo).
Evidence below uses repo-relative paths; README line numbers are as of 15:58 (README is being edited
concurrently by another plan — its mtime moved to 15:57:39 during this review and line numbers shifted
by ~80 lines vs the first read; sound-waves paragraphs were intact at review time; sound-waves code
files were untouched after 15:32).

## VERDICT: NOT READY

One blocking correctness bug (**C1**, Critical) was found by independent reproduction: when the song
is started at any simulation time `t > 0` — i.e. the normal user flow — `sync_song()` accumulates
dozens to hundreds of duplicate, never-closing `ToneRecord` "ghost" notes. At 2 s into the song there
are 32–152 sounding tones instead of 4; at 10 s, 388 tones and 393 chart series (measured; see C1).
Readouts, waveform chart, keyboard lighting and audio are all corrupted for the whole 15 s song.
All automated checks (fmt / clippy / workspace tests, 396 passed) are green because every test that
inspects song tone counts starts the song at `t = 0`, and the two tests that do start the song at
`t > 0` (determinism; T7 headless) do not inspect tones/readouts/series.

Everything else in T1–T10 is delivered, consistent with plan/spec/T8/T9 briefs, and verified (matrix
below); remaining items are Low/Info test-quality and documentation issues.

---

## Verification actually run (workspace, 15:52–15:55 HKT)

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | exit 0, no output (clean) |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0; log `/tmp/final-review-clippy.log` ends `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 0.25s`; no warnings/errors |
| `cargo test --workspace` | exit 0; log `/tmp/final-review-test.log`; **396 passed, 0 failed, 0 ignored** |

Test breakdown from the run (matches README.md:1132 `396 个测试覆盖`):

| Target | Passed |
|---|---|
| sci-app (src/main.rs) | 39 |
| sci-core (src/lib.rs) | 17 |
| sci-sims (src/lib.rs) | 295 (of which `acoustics::tests` = 40, all ok) |
| sci-viz (src/lib.rs) | 45 |
| doc-tests (3 targets) | 0 |
| **Total** | **396** |

No failures outside sound-waves; no concurrent-work breakage observed in this run. `find crates -name '*.rs'
-newer /tmp/final-review-test.log` was empty at 15:58 (code stable since the run; README changed at 15:57:39
by concurrent metal README work, count still 396).

### Independent reproduction of C1 (scratch copy, workspace untouched)

Copied `Cargo.toml`, `Cargo.lock`, `crates/sci-core`, `crates/sci-sims` to `/tmp/soundwaves-review-check`
(members trimmed to sci-core + sci-sims), added integration test
`/tmp/soundwaves-review-check/crates/sci-sims/tests/ghost_tones.rs` using only public API
(`sci_core::Simulation`, `sci_sims::acoustics::PianoWaveSim`; `sim.step(1.0/120.0)` — identical to
`SimRunner` fixed dt), run with `CARGO_TARGET_DIR=/tmp/soundwaves-review-target`. Observed:

```
start_steps=  0 t_song~ 0.5s -> tones=  4 series=  5 sounding=C4 · E4 · G4(旋律) · G4
start_steps=  0 t_song~ 2.0s -> tones=  4 series=  6 sounding=C4 · E4 · G4 · C5(旋律)
start_steps=  0 t_song~ 5.0s -> tones=  4 series=  6 sounding=D4 · F4 · A4 · D5(旋律)
start_steps=  0 t_song~10.0s -> tones=  4 series=  9 sounding=C4 · E4 · A4 · C5(旋律)
start_steps=  1 t_song~ 0.5s -> tones= 28 series= 29   (duplicate C4/E4/G4/G4...)
start_steps=  1 t_song~ 2.0s -> tones= 32 series= 34
start_steps=  1 t_song~ 5.0s -> tones= 36 series= 38
start_steps=  1 t_song~10.0s -> tones= 40 series= 45
start_steps= 30 t_song~ 0.5s -> tones=124 series=125
start_steps= 30 t_song~ 5.0s -> tones=231 series=233
start_steps= 30 t_song~10.0s -> tones=215 series=220
start_steps= 60 t_song~ 0.5s -> tones=156 series=157
start_steps= 60 t_song~ 2.0s -> tones=152 series=154
start_steps= 60 t_song~ 5.0s -> tones=341 series=343
start_steps= 60 t_song~10.0s -> tones=388 series=393
before stop: tones=152
after stop: tones=0 active_actions=[]
manual key only: tones=1 sounding=C4
```

Exact T7 headless sequence mirrored (1 `show` frame = 2 fixed steps, + 30 advances = 60 steps →
`play_song` → 60 advances = 120 steps, i.e. ~1.0 s into song):

```
T7-like at 1.0s into song: tones=92 series=97 readout_len_chars=549
sounding head: C4 · C4 · C4 · C4 · C4 · C4 · C4 · C4 · C4 · C4 · C4 · C4 · C4 · C4 · C4 · C4 · C4 ...
clean at 1.0s: tones=4 series=9 sounding=C4 · E4 · G4 · C5(旋律)
```

At 5 s with `start_steps=1`, ghost notes from the opening bar (C4, E4, G4 melody, C5 melody, etc.)
are still listed and sounding although their gates ended seconds earlier. Only `stop_song` (manual
stop or the 15 s auto-stop) clears them because it closes every non-Key open record.

---

## Findings by severity

### Critical

**C1 — Song started at t > 0 accumulates duplicate, never-closed ghost `ToneRecord`s (breaks core song playback in normal use).**

- Code: `crates/sci-sims/src/acoustics/mod.rs:681-730` (`sync_song`):
  - line 682 `let origin = self.time - elapsed;` recomputed every step from two independently accumulated
    sums (`self.time += dt` at 935; `elapsed = elapsed + dt` at 937; also `crates/sci-core/src/runner.rs:96-101`
    feeds the fixed `1/120 s` step).
  - lines 694-695 `let gate_start = origin + start_beats * BEAT_SECONDS; let gate_end = gate_start + gate_len(...)`.
  - lines 701-716: dedupe uses exact `r.start == gate_start` (`mod.rs:705`); if the recomputed `origin`
    differs by even 1 ULP, a new record is pushed with the new `gate_start`.
  - lines 718-728: closing uses exact `record.start == gate_start` (`mod.rs:721`); records created with
    an earlier ULP-different `gate_start` never match again and stay `stop: None`.
  - `prune_log` (`mod.rs:733-738`) retains every `stop.is_none()` record forever, so the ghosts are
    not bounded by pruning (the T4 review's "bounded by prune" assumption was wrong).
- Why it triggers: for any `T > 0` accumulated from `1/120` steps, `fl(T + E) − E` drifts by ULPs as
  `E` grows. Measured with Python and reproduced in Rust: even `start_steps = 1` (1 fixed step before
  pressing play) already loses exact equality; in the real app the first frame runs `runner.advance(dt)`
  before the sidebar can be clicked, so nearly every user click hits this path. Only `T = 0` (all
  T4 song tests) is exact.
- Impact (measured, see table): at 2 s into song 32–152 tones instead of 4; at 10 s up to 388 tones and
  393 chart series; `"正在响的音"` / `"频率"` / `"波长"` readouts become hundreds of characters of repeated
  names; chart sums dozens of duplicate components (heavy clipping against fixed ±1.0); `lit_keys()`
  keeps all keys lit; audio is not merely visual: `SynthCore::set_targets` folds same-frequency tones
  by summing gains and clamping to 1.0 (`crates/sci-app/src/audio.rs:61-82`), so the mix is far louder
  and distorted than the intended tanh(0.6·0.75) ≈ 0.42.
- Why tests missed it: all song unit tests (`mod.rs:1294-1409`) start `play_song` at `t = 0`;
  `deterministic_same_steps_same_output` (`mod.rs:1474-1492`) starts the song at ≈0.4 s but only
  compares two runs; T7 headless (`crates/sci-app/src/simulation.rs:1043-1127`) starts the song after
  30 advances (≈0.52 s) and asserts only chord readout, progress readout and subject — it passes with
  92 tones / 97 series rendered. The bug was previously noted in `task-4-review-findings.md` item 4 and
  deferred as "Minor / surface-level, bounded by prune, audio unaffected"; that impact analysis is
  incorrect on all three counts (not bounded, notes not stopped, audio gain summed/clamped to 1.0).
- Suggested minimal fix (one state field, no algorithm redesign):
  - record the song origin when the song starts (e.g. `song_origin: f64` stored by `trigger_action`
    `ACTION_PLAY_SONG` at `mod.rs:1067-1076`, cleared in `reset` `mod.rs:921-928`), and in `sync_song`
    use `let origin = self.song_origin;` (or carry `(elapsed, origin)` in `self.song`). Then
    `gate_start`/`gate_end` are bit-identical across steps and both exact-match branches work.
  - Keep the algorithm otherwise unchanged; alternatively key records by `(role, midi, start_beats)`
    instead of derived floats.
  - Add regression tests: start song after at least 1 and 30 fixed steps (`1/120 s`), advance 1–2 s,
    assert `sound().tones.len() == 4`, `"正在响的音"` has exactly one of each current name (no
    duplicates), chart series count is sane (≤10 at 1 s), and at 5 s the opening C chord/G4/C5 ghosts
    are gone (only Dm + D5 melody). Also add a tone-uniqueness/series assertion inside the T7 headless
    test so that path is no longer blind.
  - **Fix validated in the scratch copy**: adding `song_origin: f64` (set in the `play_song` start
    branch, cleared in `stop_song`/`reset`, used by `sync_song`) yields identical clean results for
    `start_steps ∈ {0, 1, 30, 60}` at 0.5/2/5/10 s (4 tones; series 5/6/6/9; sounding names as in the
    `start_steps=0` table), and all 40 existing `acoustics` unit tests still pass
    (`cargo test -p sci-sims --lib acoustics` → 40 passed; 0 failed).

### Medium

**M1 (test gap, tied to C1) — Headless screen test and determinism test exercise a post-t=0 song start but assert nothing about tone list / readout / series count.**
`crates/sci-app/src/simulation.rs:1043-1127` runs the exact sequence that produces 92 tones/97 series at
1 s and still passes; `crates/sci-sims/src/acoustics/mod.rs:1474-1492` starts the song at ≈0.4 s and
compares outputs only to each other. Both should assert the observable song state (at minimum
`sound().tones.len() == 4` and no duplicate names in the `"正在响的音"` readout mid-song) so C1-class
regressions fail the suite. (Not counted as a separate code defect; fixing it is part of C1's test plan.)

### Low

**L1 — `oscilloscope_window_is_stationary` / `oscilloscope_window_is_not_anchored_at_note_start` "window start == 0" assertions are tautological.**
`wave_window_span()` (`mod.rs:804-808`) returns the literal `(window, 0.0)`; the tests assert
`start == 0.0` (`mod.rs:1968-1969`, `1979-1980`, `2063-2067`), which cannot fail unless the helper itself
changes. The window length is genuinely pinned and the not-anchored test also checks non-zero waveform
samples, so behavior is correct, but a regression that re-anchored the x axis inside `wave_series()`
would not be caught by the start assertion. Cheap hardening: assert `chart.series[0].points[0][0] == 0.0`
and span == `window * 1000.0` from `output()`.

**L2 — Overlay-peak test no longer stresses the overlay after T8/T9.**
`manual_key_can_overlay_song_and_peaks_stay_finite` (`mod.rs:1371-1391`) presses C/E/G at t=0.1 and
releases them at t=0.15; with `ENVELOPE_SLOWMO = 20` (`mod.rs:74`, `452-476`) the attack factor at read
time is only `0.5·(1−cos(π·(0.05/20)/0.015)) ≈ 0.067`, so each manual component contributes ~0.02 and
the total stays around 0.8, far below the asserted 1.65 bound. The README claim (README.md:431
"跟着弹叠加时峰顶会被裁剪") is still reachable (hold ≥0.3 s, then release and read the oscilloscope
during the 0.5 s release tail), but the test does not demonstrate it. Suggest holding the keys for
≥0.3 s (song still playing) before releasing, or exercising the chart while held, and asserting a peak
both > 1.0 (clipped by fixed ±1.0 axis) and ≤ 1.65.

**L3 — README says audio and display use "同一包络形状" (same envelope shape), which is inaccurate after T9.**
README.md:1080-1081: "音频合成用连续相位振荡器 + 15 ms 淡入 / 25 ms 淡出防爆音 … 与画面波形用同一包络形状
但不要求采样级同步". Code: audio ramps linearly (`crates/sci-app/src/audio.rs:110-124`), display uses
raised-cosine (`mod.rs:457-470`) and is stretched 20× (`ENVELOPE_SLOWMO = 20` → 300 ms / 500 ms on
screen; audio stays 15/25 ms). Wording was carried from the T10 brief; consider "同样的淡入淡出时间与
包络意图（画面慢放 20 倍）" instead.

**L4 — METADATA note says the melody uses "高八度的 C5–F5"; actual melody range is G4–F5.**
`mod.rs:29` (note) vs `MELODY_EVENTS` midi 67–77 = G4–F5 (`mod.rs:149-330`); README correctly says
G4–F5 (README.md:104, 446, 1078). Already recorded in the ledger as known/not changed; low-risk
kid-facing inaccuracy; suggest "G4–F5（高八度的 C5–F5）" or similar if touched.

### Info

- **I1** `Tone::gain` doc says out-of-range values "are clamped" (`crates/sci-core/src/sound.rs:9-11`),
  while non-finite / ≤ 0 gains are dropped before clamping (`crates/sci-app/src/audio.rs:65-74`). Ledger
  T1 minor, doc wording only.
- **I2** README.md:1075 "表观约慢 1000 倍" is C4-specific (C4 1046×, A4 1760×, B4 1976×); accepted in
  T9 re-review as approximate; no change needed.
- **I3** METADATA note now contains two near-duplicate "按住琴键时…驻波" sentences (T8 sentence at
  `mod.rs:29` and T9 sentence added verbatim per brief). Both were brief-pinned; harmless redundancy.
- **I4** T8 `release_all` and song-start release both set `key_released_at` (`mod.rs:656-667`) and thus
  animate the spring, but only the toggle path (and reset) has spring assertions; `release_all` spring
  is verified by reading only. Optional extra test.
- **I5** `wave_window_span()` is `#[cfg(test)]` and only used for window-length assertions (F6 cleanup);
  `is_silent()` is only used in tests with a scoped `allow(dead_code)` (`audio.rs:143-146`); both fine.

---

## Coverage matrix (plan + T8/T9 briefs, final state)

| Task | Requirement | Evidence | Status |
|---|---|---|---|
| T1 | `Tone` / `SoundState`, `Simulation::sound()` default `None`, `active_actions()` default empty, re-exports, 2 tests | `crates/sci-core/src/sound.rs:1-82`; `crates/sci-core/src/sim.rs:75-89`; `crates/sci-core/src/lib.rs:26,44` | PASS (I1 doc wording) |
| T2 | `ActionBar::show(ui, actions, active)`; amber fill `(217,119,6)` for active, blue otherwise; shape-count test; call site wired | `crates/sci-viz/src/panel.rs:93-122, 252-286`; `crates/sci-app/src/simulation.rs:118-119`; 45 sci-viz tests pass | PASS |
| T3 | rodio 0.23 `playback` only; `SynthCore` (single oscillator per unique frequency, folded target clamped 1.0, continuous phase, 15/25 ms attack/release, tanh, invalid tones ignored, MAX_TONES); `AudioEngine::start() -> Option`; latch on failure; silence on screen switch; headless never touches audio | `crates/sci-app/Cargo.toml:16`; `crates/sci-app/src/audio.rs:1-536`; `crates/sci-app/src/app.rs:64-71, 123-132, 172-192`; `crates/sci-app/src/main.rs:12`; 9 audio tests + 2 app latch tests pass | PASS |
| T4 | Model/actions/song/readouts/oscilloscope per plan; guards; reset; determinism; long-run; 20 baseline tests (T8/T9 adjusted) | `crates/sci-sims/src/acoustics/mod.rs:41-107, 447-500, 681-761, 908-1117`; tests `mod.rs:1165-1520` | **FAIL (C1)** — baseline is literal plan/spec, but song sync breaks for any song started at t > 0. All other T4 items PASS. |
| T5 | 7-key 3D scene (7 polygons, 28 edges, 7 letters), lighting, press dip aware, initial view yaw 0 / pitch 0 / distance 72 / target (0,0,12), 4 tests | `mod.rs:598-653, 1108-1116, 1522-1601`; `simulation.rs:1052-1054` | PASS |
| T6 | `descriptor()`; catalog acoustics right after flow; home.rs physics 4 groups (`physics[3] == 声学`, `sound_waves`); catalog test | `mod.rs:33-39, 1603-1615`; `crates/sci-sims/src/lib.rs:44-64`; `crates/sci-app/src/home.rs:263-280`; tests pass | PASS |
| T7 | Headless screen test: front view, C/E/G chord readout + active_actions, play song, `/ 15.0 s`, render mid-song, auto-stop at 15 s, render, subject Physics | `crates/sci-app/src/simulation.rs:1043-1127` | PASS as written; M1 (blind to C1: passes with 92 tones / 97 series) |
| T8 | Press dip (top 22.5), continuous spring `u(r)=1−(1−r)²+0.9(1−r)sin(πr)` → 22.5 / 24.3 / 24.0 peak ≈24.301 @ r≈0.516; held-key standing-wave chart (single `C4 驻波`, multi `总波形 (驻波叠加)` + 1/n components, end nodes, ≤1.0, sum equality); release restores oscilloscope; song-lit keys do not dip; spring only after release; reset clears spring state (sensitive test); METADATA T8 sentence verbatim | `mod.rs:29, 100-101, 502-507, 578-596, 855-905, 922-928, 1071, 1603-1794`; 7 T8 tests pass (incl. `reset_clears_spring_state`) | PASS (I4 minor) |
| T9 r1/r2/r3 | `VISUAL_DIVISOR = 246.94` standing-wave slow phase (C4 1.0595 Hz, A4 1.7818, B4 2.0), spatial pattern/nodes/normalization unchanged; adaptive oscilloscope window `clamp(2.5/f_min, 0.008, 0.030)` s (C4 9.556 ms / 2.5 cycles, A4 8 ms / 3.52, B4 8 ms / 3.95); stationary phase-space window (start 0, no drift); slow one-way traveling wave `gain·env(time)·sin(TAU·f·x − TAU·0.25·time)` with real spatial f; `SLOW_PHASE_HZ = 0.25` pinned by 0.25 s and 0.75 s interval assertions (expected `TAU·0.25·interval`, ±0.05; 0.4/0.5 mutations fail); analytic crest `x=(φ+π/2)/k` monotonic; only `env > 0` components; `x_label = "时间 (ms · 慢放)"` pinned; display envelope slow-mo `ENVELOPE_SLOWMO = 20.0` (300 ms attack / 500 ms release, audio unaffected, prune window widened); T9/T8/F4 METADATA sentences verbatim; 181 points, series names/colors preserved | `mod.rs:29, 72-88, 447-500, 777-853, 951-963, 1671-2080`; 40 acoustics tests pass | PASS (L1 tautological start asserts; I2) |
| T10 | README: count 18 + item 17, run-notes merged single subsection with T8/T9 content and Low-1 envelope limitation + clipping caveat, architecture lines (sci-core/sci-viz/sci-sims acoustics/sci-app audio.rs), `新增一个模拟` sound()/active_actions() sentence, `### 琴键与声波（声学）` science section, coverage list incl. T8/T9, count 396 matching measured 396, rodio dependency line; "点侧栏琴键按钮" matches spec non-goal | README.md:7, 99-105, 421-448, 614, 620, 637-641, 661-663, 675-676, 1063-1082, 1132, 1194-1209, 1223-1224 (current lines; shift with concurrent metal README edits) | PASS (L3/L4 wording; D1/D3/D4 accepted) |

### Specific cross-checks requested

- Catalog ordering: `flow` → `acoustics` → `space` (`lib.rs:54-56`); `home.rs` physics groups 4 with
  `[3] == "声学 (Acoustics)"` / `sound_waves` (`home.rs:265, 278-280`). PASS.
- UI/sidebar action ids: `key_c..key_b`, `play_song`, `release_all`; labels `C (do)..B (si)`,
  `播放歌曲`/`停止播放`, `全部松开`; `active_actions()` keys C→B then `play_song` (`mod.rs:41-64, 1097-1106`);
  sidebar receives `active_ids` (`simulation.rs:118-119`). PASS.
- Keyboard rendering & animation: polygons/edges/labels, `lit_keys`, dip 22.5, spring 0.18 s, song keys
  no dip. PASS.
- Standing-wave mode while held; traveling-wave formula with real spatial f and −ωt; envelope 20×;
  adaptive window 2.5–4 cycles (8–30 ms). PASS.
- Quiet input guards: `step` rejects non-finite/≤0 before clamp (`mod.rs:931-934`); unknown action →
  `UnknownAction` (`mod.rs:1081`); audio drops invalid tones (`audio.rs:65-74`); no-device fallback latched
  (`app.rs:123-132, 175`). PASS.
- Determinism & reset: `reset` clears time/key_on/key_released_at/song/tone_log/label (`mod.rs:921-928`);
  determinism test passes. PASS (but note determinism test starts song at t≈0.4 and silently creates
  ghosts; both runs identical).
- Song schedule 15 s auto-stop (`SONG_BEATS 25`, `BEAT_SECONDS 0.6`, `SONG_SECONDS 15.0`; `mod.rs:65-67,
  938-943`), stop midway, release manual keys on start, release_all keeps song. PASS (at t=0).
- Audio fallback without device; headless tests never open a device (`app.rs` only; `simulation::show`
  does not touch audio). PASS.

### Prior ledger items — disposition

- T4 deferred minor (a) release tail not observed: effectively closed by T9 `oscilloscope_shows_attack_envelope`
  (reads `wave_series()` release tail; still not via `output()` while held, by design).
- (b) `NOTE_GAP`/`MIN_GATE` not bound by tests; (c) song table typos not fully pinned — unchanged, low.
- **(d) `sync_song` exact float equality — REOPENED as C1.** Earlier "surface-level / bounded by prune /
  audio unaffected" assessment is wrong; it is user-visible in normal play.
- T9 re-review Low-1 (README attack visibility wording) — fixed in README.md:441-443; PASS.
- T9 re-review Low-2 (count 383/388 vs 396) — README.md:1132 says 396 and this run measured 396; PASS
  (re-check if concurrent plans add/remove tests before merge).
- Accepted deviations re-verified: README "点侧栏琴键按钮" (no canvas click per spec non-goal; plan prose
  said "或画布键"); README 18 sims / item 17 + 18 metal due to concurrent metal plan; G4–F5 melody in
  README (code tables midi 67–77); traveling-wave `−φ` sign matches one-way right-moving requirement and
  is pinned by tests; local-segment envelope slow-mo rather than absolute `time/20`; F4 note sentence;
  F5 fixed ±1.0 y-axis.

---

## Reproduction artifacts (outside workspace)

- Scratch workspace: `/tmp/soundwaves-review-check` (copy of `Cargo.toml`, `Cargo.lock`, `crates/sci-core`,
  `crates/sci-sims`; members trimmed).
- Test file: `/tmp/soundwaves-review-check/crates/sci-sims/tests/ghost_tones.rs`.
- Target dir: `/tmp/soundwaves-review-target`.
- Command: `cd /tmp/soundwaves-review-check && CARGO_TARGET_DIR=/tmp/soundwaves-review-target cargo test -p sci-sims --test ghost_tones -- --nocapture`.
- Workspace files were not modified by this review except this findings file.

## Bottom line

Automated suite is green (fmt / clippy / 396 tests) and T1–T10 (including T8/T9 reworks and README T10)
are otherwise delivered as specified, but **C1 breaks the central 「播放歌曲」 flow whenever the song is
started after time 0** (readouts, chart, lit keys, audio). Fix C1 (store song origin or non-float gate
identity) + add post-t=0 song regression assertions (and strengthen T7/determinism tests), then re-run
fmt/clippy/workspace tests and re-review. Until then: **NOT READY**.
