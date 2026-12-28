# Fix-Round Review Findings — O-1 fixed 10 ms oscilloscope window

Reviewer: fresh independent scoped re-reviewer (read-only; only this findings file written).
Date: 2026-12-27.
Workspace root: `/Users/weltgeist.ai/dev/yzak_adventure/science` (not a git repo; no commits).
Scope: O-1 fix round for the acoustics traveling-wave / chord-dash task. Read prior
`task-review-findings.md` (O-1, L-1, L-2, L-3), `task-report.md` Fix round section, `progress.md`
(ruling at line 12), and the files modified after 21:00: `crates/sci-sims/src/acoustics/mod.rs`
(21:06), `crates/sci-viz/src/chart.rs` (21:05), `README.md` (21:05). No other source file changed
(`find crates README.md -newermt "2026-12-27 21:00:00"`).

---

## VERDICT

**Accept fix round**

- O-1 resolved: adaptive `2.5/f` window logic is fully removed; a single fixed
  `WAVE_WINDOW_SECONDS = 0.010` (10 ms) is used for span, prune_log and all waveform series/tests.
- All 36 keys now draw distinct wavelengths on the same x scale (independent half-periods
  3.8223 ms → 0.5062 ms; adjacent-semitone ratio = 2^(1/12) ± 1.7e-5; strictly decreasing).
- L-1 (cycle-count docs/hint), L-2 (cross-vertex dash/gap test) and L-3 (36-key test stepped
  before reading) are addressed.
- Chart y-range ±1.0, 0.25 Hz slow phase, 20× envelope slowmo, 181 points, white dashed chord sum
  over colored solid components, and single-tone blue solid line are all unchanged and tested.
- No stale adaptive-window claims in `crates/sci-sims/src/acoustics/mod.rs` or `README.md`; no
  flow/geometry edits.
- Commands: acoustics 48/48, chart 6/6, sci-app sound_waves 2/2, clippy exit 0, fmt exit 0.
- One Low documentation nit (README states C4 crosses zero 5 times; at the test's 0.2 s sample the
  fixed 10 ms window yields 6). Non-blocking; no behavior impact.

---

## Commands actually run

| Command | Actual result |
|---|---|
| `cargo test -p sci-sims acoustics` | **48 passed; 0 failed; 0 ignored** (277 filtered), 0.20 s |
| `cargo test -p sci-viz chart` | **6 passed; 0 failed** (52 filtered) |
| `cargo test -p sci-app sound_waves` | **2 passed; 0 failed** (38 filtered) |
| `cargo clippy --workspace --all-targets -- -D warnings` | **exit 0**, no warnings (`Finished dev profile`) |
| `cargo fmt --all -- --check` | **exit 0**, empty output (workspace clean, including the concurrent flow file at this time) |
| Independent Python replication | fixed-window cycle counts, 36-key measured half-period table, crossing counts at test timestamps; see below |
| `grep` for removed symbols / stale claims | only design spec and one contrasting test comment; details below |

---

## Verification against the requested checklist

### 1. Adaptive window removed; fixed `WAVE_WINDOW_SECONDS = 0.010` used everywhere

- Constant: `crates/sci-sims/src/acoustics/mod.rs:60-62` — doc + `const WAVE_WINDOW_SECONDS: f64 = 0.010;`.
- `prune_log()`: `mod.rs:1087-1092` uses `RELEASE_SECS * ENVELOPE_SLOWMO + WAVE_WINDOW_SECONDS`.
- `wave_window_span()`: `mod.rs:1115-1124` returns `(WAVE_WINDOW_SECONDS, 0.0)`; no `f_min`, no clamp.
- `wave_series()`: `mod.rs:1131-1177` sets `let window = WAVE_WINDOW_SECONDS;` at `:1133` and uses it for
  silence, single tone, sum and every component.
- `series_points()`: `mod.rs:637-645` maps 181 points over `0..window*1000` ms (0..10 ms).
- `grep` for `WAVE_WINDOW_MAX|WAVE_WINDOW_MIN|WAVE_CYCLES|fn wave_window\b|f_min|clamp(2.5|2.5/f`
  across `crates/` → zero hits (only a doc hit in the unchanged design spec, see Info).
- No other crate references `WAVE_WINDOW_SECONDS` / `wave_window_span`; `wave_window_span` is
  `#[cfg(test)]`.

### 2. Independent numbers (recomputed from `note_frequency = 440·2^((midi−69)/12)`, 10 ms window)

| Key | f (Hz) | half-period = 1000/(2f) ms | cycles in 10 ms |
|---|---|---|---|
| C3 | 130.8128 | 3.8223 | **1.3081** |
| C4 | 261.6256 | 1.9111 | **2.6163** |
| C5 | 523.2511 | 0.9556 | **5.2325** |
| B5 | 987.7666 | 0.5062 | **9.8777** |

- Report/METADATA/README numbers (1.308/1.31, 2.616/2.62, 5.233/5.23, 9.877/9.88/9.9) are accurate
  roundings (`mod.rs:61,29-30`; `README.md:103-105,441-442,1104-1106,1277`).
- Sample grid 181 points over 10 ms → Δx = 0.0556 ms; B5 still ≥18 samples/cycle.
- 36-key independent simulation at the test's 0.35 s hold (all 36 keys):
  - measured `half_period_ms` from zero-crossing midpoints vs `1/(2f)`: **max relative error 1.34e-5**
    (≪ test tolerance 5%).
  - strictly decreasing: **True**.
  - adjacent semitone ratio vs `2^(1/12) = 1.059463`: **max |error| 1.66e-5** (≪ test tolerance 0.02).
  - crossings per window range 3 (C3) to 20 (B5); C3 passes the helper's `xs.len() >= 2` check.
  - Thus no two keys can produce the same on-screen wavelength/density; all 36 are distinct.
- C4/C5 half-period ratio 2.000 and cycle ratio 2.000; C3/C4 half-period ratio 2.000.

### 3. Preserved behavior (unchanged)

- Chart: always Waveform (`mod.rs:1221-1231`), `x_label = "时间 (ms · 慢放)"`, `y_label = "振幅"`,
  `y_range = Some((-1.0, 1.0))`, `reference_lines = empty`.
- Constants unchanged: `ENVELOPE_SLOWMO = 20.0` (`:56`), `SLOW_PHASE_HZ = 0.25` (`:64`),
  `WAVE_POINTS = 181` (`:65`), `KEY_GAIN = 0.30` (`:57`).
- Traveling formula unchanged (`mod.rs:623-635`: `env(time)·sin(TAU·f·x_ms/1000 − TAU·0.25·time)`).
- Single tone: `COLOR_TOTAL` blue, `dashed: false`, name `"{name} ({freq:.1} Hz)"` (`:1142-1149`).
- ≥2 tones: `[0]` `总波形 (sum)`, `COLOR_SUM = rgb(255,255,255)`, `dashed: true`, pointwise sum of
  components; components `COLOR_COMPONENTS`, `dashed: false` (`:68-74`, `:1151-1175`). Tests
  `chord_sum_is_white_dashed_over_colored_components` (`:2392-2450`) and `chord_waveform_is_sum_of_components`
  (`:1707-1729`) pass.
- Silence: gray solid line, 181 points span 10 ms (`:1134-1140`; test `:1652-1670`).

### 4. METADATA / README stale-claim grep

- `grep -rn "WAVE_WINDOW_MAX|WAVE_WINDOW_MIN|WAVE_CYCLES|fn wave_window\b|f_min|自适应窗口|8–30|8 ms 下限|2\.5 个周期|2\.5/f|clamp(2\.5|2\.5–7\.9|2\.5–4" crates README.md docs`
  - Zero hits in `crates/**` except a *contrasting* test comment
    `mod.rs:2328` 「不再是和 C4 一样密的 2.5 个周期」 (describes old behavior; factual).
  - Zero hits in `README.md` for acoustics claims. (Other hits are unrelated: 「自适应球着色」 at
    `README.md:631,1166,1195`, boba/CO₂ "2.5 s" passages.)
  - Only `docs/superpowers/specs/2026-12-27-acoustics-traveling-wave-chord-dash-design.md:16-17`
    still has the old formula (Info; ledger ruling supersedes it).
- METADATA `hint`/`note` (`mod.rs:29-30`) now say fixed 10 ms window, all keys share the scale,
  C3 ≈ 1.3 / C4 ≈ 2.6 / C5 ≈ 5.2 / B5 ≈ 9.9 cycles, higher = shorter wavelength / more cycles.
  Accurate.
- README acoustics passages synchronized: `README.md:103-105, 436-449, 654-655, 1086-1112, 1271-1279`;
  all say fixed 10 ms and list accurate cycle counts; no 8/30 ms clamp or 2.5-cycle claims.

### 5. Test quality for the fix items

- L-1 (docs): fixed as above; the only leftover numeric inaccuracy is the README C4 crossing
  count (Low below).
- L-2 (dash across corner): `crates/sci-viz/src/chart.rs:480-509` now asserts:
  - dash crossing a 90° corner at arc length 5 px: `across[0]` ends exactly at corner (5,0),
    `across[1]` starts at corner (5,0), and combined length == 7.0 ± 1e-3 (`:486-495`). A
    reset-at-joint implementation would emit 5 px + 7 px = 12 px and fail.
  - gap crossing a corner at arc length 10 px: arc lengths from dash end to corner plus corner to
    next dash start == 5.0 ± 1e-3 (`:497-509`). Reset-at-joint would give 3 px + 0 = 3 px and fail.
  - Implementation `dash_polyline` (`:148-188`) still carries `phase` across `windows(2)` and wraps
    at `period`; all 6 chart tests pass.
- L-3 (36-key loop): `mod.rs:2341-2389` now creates a fresh `PianoWaveSim` per key, presses,
  steps 7 × 0.05 s = 0.35 s (attack completes at 15 ms × 20 = 0.3 s), and for each key asserts:
  Waveform title, no 驻波/Standing, single non-dashed series, name starts with key name, 181 points,
  10 ms span, full-amplitude wave (`|y| > 0.2`, not silence), half-period within 5% of `1/(2f)`,
  strictly decreasing across keys, adjacent ratio ≈ `2^(1/12)`. Non-vacuous.
- `oscilloscope_phase_travels_one_way` (`mod.rs:2797-2854`): `wave_phase` (`:1544-1562`) uses an
  exact 2×2 least-squares fit for non-integer-cycle windows; rate assertion still hardcodes
  `TAU * 0.25 * interval` ±0.05 and checks one-way sign/crest motion. Not weakened.
- `single_tone_waveform_matches_frequency_and_gain` (`:1672-1705`): held G4 392 Hz × 10 ms =
  3.92 cycles → crossings 7–9, span 10 ms; independent count at t = 0.6 s is 8. Good.
- `oscilloscope_window_shows_few_cycles` (`:2750-2795`): C4 span 10 ms, crossings 4–6; A4 same span,
  crossings 8–10 and > C4; independent counts at t = 0.2 s: C4 = 6, A4 = 9. Good.
- `oscilloscope_window_is_stationary` (`:2856-2886`) and `..._not_anchored_at_note_start` (`:2949-2984`)
  assert window = `WAVE_WINDOW_SECONDS`, start 0.
- `sci-app` click test (`crates/sci-app/src/simulation.rs:1223-1365`): 20 frames after press
  (~0.33 s, fills slowmo attack), then asserts held chart title `声波波形 (Waveform)`,
  `x_label == "时间 (ms · 慢放)"`, 1 series starting `C4`, `!dashed`, 181 points (`:1304-1318`);
  release still Waveform. Still valid; passes.

### 6. Scope

- Files changed after 21:00: only `crates/sci-sims/src/acoustics/mod.rs`, `crates/sci-viz/src/chart.rs`,
  `README.md`. `crates/sci-core/src/output.rs` (20:45) untouched in this round.
- `flow/` and `geometry/`: no edits by this task (`flow/bodies.rs` 20:52 is the concurrent flow agent;
  no `Series` literal there; fmt currently clean).
- "PINNED last-time checked" sentence: none present in the task docs/README/spec; pinned numeric
  claims (C4 2.62 vs C5 5.23, half-period ratio 2, 10 ms span) still hold.

---

## Findings by severity

### Blocker / Critical / High / Medium

None.

### Low

**L-1 (new, documentation only) — `README.md:1278` says 「C4 过零 5 次」, but under the fixed 10 ms
window the test's own timestamp yields 6 crossings.**

- Evidence: `oscilloscope_window_shows_few_cycles` (`crates/sci-sims/src/acoustics/mod.rs:2751-2773`)
  presses C4 and steps 4 × 0.05 s → `time = 0.2 s`; the waveform is
  `sin(2π·261.6256·x/1000 − 2π·0.25·0.2)` for `x ∈ [0, 10]` ms, whose phase spans
  `−0.6283 → 16.124 rad` and crosses multiples of π at `0, π, 2π, 3π, 4π, 5π` → **6** crossings.
  The test accepts `4..=6` and its comment correctly says 「5（或 6）次」 (`:2769`); the README
  coverage list still states 「C4 过零 5 次」 (`README.md:1277-1278`), a leftover from the old
  ~9.56 ms/2.5-cycle window.
- The same README sentence's other numbers are correct at their test timestamps: A4 4.4 cycles →
  9 crossings (t = 0.2 s), G4 3.92 cycles → 8 crossings (t = 0.6 s).
- Suggested one-word fix: 「C4 过零 5–6 次（实测 6）」 or 「C4 过零 6 次」. No code/test change needed;
  does not affect the fix-round acceptance criteria or user-visible behavior.

### Info

- **I-1 — Design spec not updated.** `docs/superpowers/specs/2026-12-27-acoustics-traveling-wave-chord-dash-design.md:16-17`
  still describes `clamp(2.5/f_min, 8ms, 30ms)` and `C4 9.56ms/2.5 周期，C5 4.78ms/2.5 周期`.
  The coordinator ruling (`progress.md:12`) and task report supersede it; the fix round did not
  touch the spec. Fine if the spec is historical; update if it is treated as a living document.
- **I-2 — Crossing-count test ranges are slightly loose.** `oscilloscope_window_shows_few_cycles`
  accepts 4–6 crossings for C4 (2.616 cycles actually yields only 5 or 6) and 8–10 for A4
  (4.4 cycles yields only 8 or 9); `single_tone...` accepts 7–9 for G4 (3.92 cycles yields 7 or 8).
  Not a weakening of the fix: the test also pins the exact 10 ms span and `A4 crossings > C4 crossings`,
  and the 36-key loop pins half-periods to 5%.
- **I-3 — B5 adjacent-semitone spacing is tight but resolvable.** At 10 ms fixed window B5 half-period
  0.5062 ms (≈5.1% of plot width; ~40 px at 800 px) and adjacent semi-tone delta 0.028 ms
  (≈0.28% width; ~2 px at 800 px), with ~18 samples/cycle. Low keys now differ dramatically
  (C3 half-period 3.82 ms vs C4 1.91 ms), satisfying the user complaint; no action required.

---

## Bottom line

The fix round does exactly what O-1 required: the adaptive window is gone, a single fixed 10 ms
window governs `wave_series`, `prune_log`, `wave_window_span` and all tests, and independent math
confirms C3 1.308 / C4 2.616 / C5 5.233 / B5 9.877 cycles and 36 distinct, strictly decreasing
half-periods (max relative error vs 1/(2f) 1.34e-5, semitone-ratio error 1.66e-5). L-1, L-2, L-3
are fixed, all preserved behaviors (y ±1, 0.25 Hz slow phase, 20× envelope, 181 points, white
dashed chord sum, colored solid components, blue solid single tone) remain intact, and tests/clippy/fmt
are green. Accept fix round; optionally correct the one README C4 crossing-count wording.
