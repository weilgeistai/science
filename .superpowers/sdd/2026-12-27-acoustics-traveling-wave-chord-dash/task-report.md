# Task Report — 声学：取消按住驻波（始终行波）+ 和弦总波形白色虚线

Status: **DONE** (initial round DONE_WITH_CONCERNS on the adaptive-window contradiction; resolved by
the coordinator-approved Fix round O-1 below: fixed 10 ms window for all keys).

Date: 2026-12-27. Workspace: `/Users/weltgeist.ai/dev/yzak_adventure/science` (not a git repo).

## What changed

### 1. Platform `Series.dashed` (sci-core)
- `crates/sci-core/src/output.rs`: added `pub dashed: bool` to `Series` (doc: screen-space dashes in
  the chart).
- Updated every `Series { ... }` literal in the workspace to include `dashed: false`, except the
  acoustics values set explicitly below. Actual count: 28 literal sites exist after deleting the
  standing-wave chart (the design's "31" included the struct definition and the 2 deleted standing
  literals). 23 mechanical `dashed: false` insertions across 14 files:
  - `crates/sci-viz/src/histogram.rs` (1)
  - `crates/sci-sims/src/biology/bacteria.rs` (2)
  - `crates/sci-sims/src/biology/basepair.rs` (1)
  - `crates/sci-sims/src/biology/dnacut.rs` (1)
  - `crates/sci-sims/src/biology/mitosis.rs` (1 — only the field added, per scope)
  - `crates/sci-sims/src/circuits/compare.rs` (3)
  - `crates/sci-sims/src/circuits/sim.rs` (2)
  - `crates/sci-sims/src/circuits/transformer.rs` (2)
  - `crates/sci-sims/src/earth/delta.rs` (2)
  - `crates/sci-sims/src/fire/mod.rs` (1)
  - `crates/sci-sims/src/metals/mod.rs` (1)
  - `crates/sci-sims/src/mixtures/sim.rs` (2)
  - `crates/sci-sims/src/reaction/mod.rs` (2)
  - `crates/sci-sims/src/water/sim.rs` (2)
  - plus `crates/sci-viz/src/chart.rs` test literal (1; manually updated).
- `flow/` and `geometry/` contain no `Series` literals and were not touched.

### 2. Dashed stroke rendering (`crates/sci-viz/src/chart.rs`)
- Added `DASH_LEN = 7.0` px, `DASH_GAP = 5.0` px and `dash_polyline(points, dash, gap)`.
- `dash_polyline` walks each contiguous screen-space polyline by arc length, emitting `[start, end]`
  dash segments and carrying the dash/gap phase across polyline joints, so a dash crossing a vertex
  stays continuous. Hard caps: non-finite/short segments skipped, non-positive dash/gap or <2 points
  return empty (no panics).
- `draw_chart` series loop now collects contiguous valid-point runs (resetting at non-finite points,
  same as before). `dashed == false` draws the same `windows(2)` solid line segments as before;
  `dashed == true` draws the `dash_polyline` segments, same `Stroke::new(2.2, color)`, same
  `with_clip_rect(plot)` clipping and single-point dot behavior.

### 3. Acoustics always traveling wave (`crates/sci-sims/src/acoustics/mod.rs`)
- Deleted `standing_wave_chart` and the now-unused `VISUAL_DIVISOR` constant (and `PI`-based standing
  math; `PI` remains used by envelope/spring).
- `output()` always emits the 「声波波形 (Waveform)」 chart (`x_label = "时间 (ms · 慢放)"`,
  `y_label = "振幅"`, `y_range = Some((-1.0, 1.0))`, `series = self.wave_series()`), held or not.
- `wave_series()`:
  - silence → `静音 (silence)`, `COLOR_SILENCE`, `dashed: false`;
  - single tone → `"{name} ({freq:.1} Hz)"`, `COLOR_TOTAL` blue, `dashed: false` (also while held);
  - ≥2 tones → `[0]` `总波形 (sum)`, `COLOR_SUM = Rgba::rgb(255, 255, 255)`, `dashed: true`;
    components keep `COLOR_COMPONENTS`, `dashed: false`.
- Hold → press dip / spring rebound, traveling formula (`traveling_value`), window
  `clamp(2.5/f_min, 8 ms, 30 ms)`, `SLOW_PHASE_HZ = 0.25`, `ENVELOPE_SLOWMO = 20`, `WAVE_POINTS = 181`
  are unchanged.
- Module doc and METADATA `hint`/`note`: removed the standing-wave sentences; now describe that the
  oscilloscope always draws the slowed traveling wave (different keys → different wavelength) and
  that ≥2 tones draw the summed waveform as a white dashed line over colored components. Kept the
  still-accurate envelope tail sentence (`画面上连音的起止（包络）也放慢了，方便看清楚。`) and the
  teaching-simplification sentence.

### 4. Tests
- Platform chart tests (`crates/sci-viz/src/chart.rs`, 4 → 6):
  - `dash_polyline_breaks_a_stroke_into_dashes_and_gaps` (100 px straight line, gap check, arc drawn
    length, bent polyline, degenerate inputs).
  - `dashed_series_draws_more_segments_than_solid` (renders both via egui; solid = 40 segments for 41
    points; dashed = 91 segments; countsLineSegment shapes with the series color and width 2.2).
- Acoustics tests (47 → 48; 5 rewritten/renamed, 4 adapted):
  - `held_key_renders_standing_wave_with_end_nodes` → **`held_key_shows_traveling_wave_not_standing_wave`** (pinned):
    hold C4 0.35 s → title `声波波形 (Waveform)`, x label `时间 (ms · 慢放)`, y label `振幅`,
    y_range ±1, 1 series named `C4 (261.6 Hz)`, `COLOR_TOTAL`, `dashed == false`, 181 points, x span
    9.556 ms; samples 20 steps to prove endpoints are not permanent nodes; hold C5 0.35 s →
    `C5 (523.3 Hz)`, window 8.000 ms (8 ms lower clamp), cycle count 4.19 vs C4 2.5, wavelength
    (half-period spacing) ratio C4/C5 ≈ 2, curves differ; hold C3 → window C3/C4 ≈ 2; loop all 36 keys
    held → always the Waveform chart, single solid series (no 驻波/Standing title anywhere).
  - `standing_wave_chart_superposes_two_keys` → **`chord_sum_is_white_dashed_over_colored_components`** (pinned):
    3-tone and 2-tone charts: `series[0]` = `总波形 (sum)`, `Rgba::rgb(255,255,255)`, `dashed == true`,
    pointwise equal to component sum; components `dashed == false`, distinct from white, keep
    `COLOR_COMPONENTS`; single tone blue solid; silence gray solid.
  - `standing_wave_oscillates_visibly_slowly` → `held_traveling_wave_oscillates_visibly_slowly`:
    held traveling wave changes slowly (0.05 s delta < 0.05), fixed point crosses zero ~2× per 4 s
    slow phase cycle, endpoints not constant nodes.
  - `standing_wave_frequency_scales_with_pitch` → `held_wave_wavelength_scales_with_pitch`:
    half-period spacing matches `1000/(2f)` for C4 (<2%), C4/A4 ratio ≈ 440/261.63, C4/C5 ≈ 2.
  - `released_key_restores_oscilloscope` → `released_key_keeps_oscilloscope`: held/released/silence
    all stay on the Waveform chart; release tail fades to `静音 (silence)` after 0.6 s; D4 also Waveform.
  - `single_tone_waveform_matches_frequency_and_gain`: reads chart while held (no release), checks
    title/blue/solid.
  - `oscilloscope_x_label_says_slowed`: checks idle, held immediately, held after step, released.
  - `oscilloscope_window_shows_few_cycles`: reads while held (C4 2.5 cycles, A4 more crossings).
  - `oscilloscope_window_is_not_anchored_at_note_start`: reads chart while held.
  - `manual_key_can_overlay_song_and_peaks_stay_finite`: asserts chord sum white/dashed + components solid.
  - `silence_readouts_and_chart_placeholder`: asserts gray/solid.
  - New `other_simulations_keep_solid_series`: steps every non-`sound_waves` catalog sim 20 × 0.05 s
    and asserts all chart/histogram-curve series have `dashed == false` (seen > 0).
- App test (`crates/sci-app/src/simulation.rs`, `sound_waves` only):
  - `sound_waves_canvas_click_presses_and_releases_a_key`: after pressing C4, runs 20 frames so the
    display attack fills (0.3 s slowmo), then asserts held chart = `声波波形 (Waveform)`, x label
    `时间 (ms · 慢放)`, 1 series starting `C4`, `dashed == false`, 181 points; release remains Waveform.
    Other `sound_waves_screen_renders_headlessly_through_song` assertions unchanged (still pass).

### 5. README (`README.md`)
- Item 17 overview (lines ~103–107), run notes (~440–452), architecture row (~652), 科学依据
  (~1095–1112), coverage list (~1260–1282): removed all standing-wave descriptions; documented that
  held keys continue to show the traveling-wave oscilloscope and ≥2 tones draw a white dashed sum
  over colored components; added dashed-series coverage.
- Final-review F-1 fixed: all 5 「2.5–4 个周期」 claims replaced with accurate wording — window
  `clamp(2.5/f, 8–30 ms)` → 2.5 cycles at C3 up to 7.90 cycles at B5, "2.5–7.9 个周期" (C5 4.19,
  B5 7.90; 8 ms lower clamp).
- F-2 fixed: 「按住期间任意推进时间不下沉」 → 「按住期间保持按下高度不回弹」.
- F-3 resolved by the rewrite: the multi-tone superposition is now visible in the normal chart
  (song chords / ≥2 tones) as the white dashed sum, and the stale "standing-wave superposition
  helper verifiable in chart" sentence was removed.
- Test count updated 437 → 440 (measured).

## RED → GREEN evidence

1. Tests written first (new `Series.dashed` assertions + `dash_polyline` tests + catalog test).
   `cargo test -p sci-sims acoustics` → compile failure: `E0609 no field dashed on type Series` (14
   errors) plus `E0560` on chart literal; `cargo test -p sci-viz chart` → `E0425 dash_polyline not
   found` and `E0609 no field dashed` (20 errors). RED confirmed.
2. Implemented `Series.dashed`, all literals, chart dashes, acoustics rewrite.
3. First GREEN run exposed 3 test/assertion issues (all fixed without weakening):
   - chart dashed test expected >3× segments; measured 91 vs solid 40 → assertion tightened to the
     meaningful `dashed_segments > solid_segments * 2` (solid == 40 exact).
   - `released_key_keeps_oscilloscope`: `SimRunner`/`step` clamps `dt` to 0.05, so `step(0.6)` only
     advanced 50 ms → looped 12 × 0.05 s; also D4 press needed 7 steps for the 0.3 s slowmo attack.
   - app click test read the chart on the same frame as the press (envelope attack = 0 → silence);
     added 20 frames after press to fill the display attack.

## Verification (final)

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | exit 0 (`FMT_OK`) right after our edits; final re-check reports **only** `crates/sci-sims/src/flow/bodies.rs` (7 diffs from the concurrent flow agent; untouched by us). All our changed `.rs` files pass `rustfmt --edition 2024 --check` (`OUR_FILES_FMT_OK`). |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0, no warnings (re-run at end) |
| `cargo test -p sci-sims acoustics` | **48 passed**, 0 failed (277 filtered; total 325) |
| `cargo test -p sci-viz chart` | **6 passed**, 0 failed (52 filtered) |
| `cargo test -p sci-app sound_waves` | **2 passed**, 0 failed (38 filtered) |
| `cargo test --workspace` | **440 passed**, 0 failed, 0 ignored (re-run at end) |

Breakdown: sci-app 40, sci-core 17, sci-sims 325 (acoustics 48), sci-viz 58 (chart 6), doc-tests 0.
Baseline was 437 = 40 + 17 + 324 + 56; delta = +1 acoustics/catalog test + 2 chart tests = +3.

## Deviations / concerns

- ~~**C4 vs C5 "window ratio ≈ 2" is impossible under the pinned window clamp.**
  `clamp(2.5/f, 8 ms, 30 ms)` gives C4 `2.5/261.626 = 9.556 ms` (2.5 cycles) but C5
  `2.5/523.251 = 4.778 ms` is clamped to **8.000 ms** (4.186 cycles). So C4/C5 window ratio is
  9.556/8.000 ≈ 1.19, not ≈2; the design spec's "C5 4.78 ms/2.5 周期" contradicts the preserved
  clamp (the final-review findings F-1 already computed C5 = 8 ms / 4.19 cycles, B5 = 7.90).
  Per the brief's "keep adaptive window clamp unchanged" and spec non-goal, no math was changed.
  The pinned test instead asserts the accurate, stronger physics: C4/C5 **wavelength (half-period
  spacing) ratio = 2.0** (spatial frequency doubles), cycle counts 2.5 vs 4.19, C4 window 9.556 ms vs
  C5 8.000 ms, and C3/C4 window ratio 2.0 (unclamped octave pair, 19.111 ms vs 9.556 ms).~~
  **Resolved in Fix round O-1: the adaptive clamp was removed and replaced by a fixed 10 ms window
  shared by all keys (see below).**
- The design's "31 处既有构造点" count includes the struct definition and 2 deleted standing-wave
  literals; actual mechanical updates were 23 non-acoustics literals in 14 files + 4 acoustics + 1
  chart test literal (28 live literal sites, verified 0 missing `dashed`).
- `other_simulations_keep_solid_series` instantiates/steps the whole catalog (including flow/geometry)
  read-only at test time; no flow/geometry files were modified. The acoustics suite still finishes in
  ~0.22 s; the full sci-sims run's ~100 s comes from pre-existing heavy sims, not this test.
- Concurrent flow-agent edits appeared while finishing (unformatted `flow/bodies.rs`; no `Series`
  field or acoustics logic touched). Workspace tests and clippy still pass; workspace fmt check now
  flags only that unrelated file, reported rather than fixed per scope.

## Fix round (O-1): fixed 10 ms oscilloscope window

Reviewer approved the first round (Spec ✅ / Quality Approved). Coordinator ruling on O-1: the adaptive
`2.5/f` window made the 16 unclamped low keys C3–D♯4 plot pixel-identical (exactly 2.5 cycles each),
so the user's original complaint was still true for low keys. Replaced it with a fixed 10 ms window
shared by all keys.

### Code changes (`crates/sci-sims/src/acoustics/mod.rs`)
- Removed `WAVE_WINDOW_MAX`, `WAVE_WINDOW_MIN`, `WAVE_CYCLES`, `wave_window()` and all `f_min` logic.
- Added `const WAVE_WINDOW_SECONDS: f64 = 0.010;` used by `wave_series()`, `prune_log()`, and
  `wave_window_span()` (now `(WAVE_WINDOW_SECONDS, 0.0)`). Kept 181 points, `SLOW_PHASE_HZ = 0.25`,
  `ENVELOPE_SLOWMO = 20` and the traveling formula unchanged.
- Fixed-window cycle counts: C3 1.308, C4 2.616, C5 5.233, B5 9.877 (10 ms / period).
- METADATA `hint`/`note`: removed cycle/clamp claims; now say fixed 10 ms window, C3 ≈ 1.3, C4 ≈ 2.6,
  C5 ≈ 5.2, B5 ≈ 9.9 cycles, so higher notes show shorter wavelength / more cycles per screen.

### Test changes
- `held_key_shows_traveling_wave_not_standing_wave`: now asserts fixed 10 ms x-span for C4/C5/C3, C4
  ≈ 2.62 cycles, C5 ≈ 5.23 cycles (ratio ≈ 2), wavelength ratio ≈ 2, C3 ≈ 1.31 cycles; all 36 keys
  held (each in a fresh sim, stepped 0.35 s so the slowmo attack is full — fixes L-3) show the
  Waveform chart, full-amplitude wave (not silence), 181 points, 10 ms span, half-period matches
  `1000/(2f)` within 5%, strictly decreases with pitch, and adjacent-semitone ratio ≈ 2^(1/12)
  (proves no two keys draw the same wavelength/density).
- `single_tone_waveform_matches_frequency_and_gain`: 392 Hz × 10 ms = 3.92 cycles → crossings 7–9
  (measured 8), span 10 ms.
- `oscilloscope_window_shows_few_cycles`: C4 span fixed 10 ms, crossings 5 (range 4–6); A4 same
  10 ms span, 4.4 cycles → crossings 9 (range 8–10), more than C4.
- `oscilloscope_window_is_stationary`: expected window = `WAVE_WINDOW_SECONDS`.
- `silence_readouts_and_chart_placeholder`: silence span 10 ms (was 30 ms).
- `oscilloscope_phase_travels_one_way`: `wave_phase` helper upgraded from direct orthogonality
  projection to exact 2×2 least-squares fit (`y = a·sin kx + b·cos kx`), because 10 ms holds a
  non-half-integer number of cycles (2.616) and raw projection leaked phase at 0.75 s intervals
  (−1.10 rad vs expected +1.178). Rate assertions unchanged (still pins 0.25 turns/s, one-way crest).
- `held_wave_wavelength_scales_with_pitch` / `held_traveling_wave_oscillates_visibly_slowly` /
  `oscilloscope_shows_attack_envelope` / `released_key_keeps_oscilloscope` / `oscilloscope_x_label_says_slowed`
  / `oscilloscope_window_is_not_anchored_at_note_start` / chord tests: pass unchanged or now read the
  fixed window via `WAVE_WINDOW_SECONDS`.
- `half_period_ms` helper relaxed from ≥4 to ≥2 crossings so C3 (1.31 cycles in 10 ms) can be measured.
- App `sound_waves` tests: pass unchanged (click test still checks title/x-label/single C4 series/181
  points; fixed window does not alter those).
- L-2 (chart): `dash_polyline_breaks_a_stroke_into_dashes_and_gaps` now also asserts a dash crossing
  a corner keeps total length 7 px and a gap crossing a corner keeps arc length 5 px
  (`crates/sci-viz/src/chart.rs`).

### README
- All acoustics passages (item 17, run notes, architecture row, 科学依据, coverage list) now describe
  the fixed 10 ms window and cycle counts C3 1.31 / C4 2.62 / C5 5.23 / B5 9.88; no "自适应窗口",
  "2.5–7.9", "2.5–4", "8–30 ms" or "8 ms 下限" acoustics text remains (L-1 fixed). Coverage now
  documents the 36-key half-period/semitone assertions and crossing dash/gap checks. Test count
  unchanged at 440.

### RED / intermediate failures
- After switching to 10 ms, `cargo test -p sci-sims acoustics` failed 2 tests: silence span still
  asserted 30 ms, and `oscilloscope_phase_travels_one_way` phase-fit leakage at 0.75 s (above). Both
  fixed; the phase rate/travel assertions were not weakened.
- Clippy flagged `needless_range_loop` in the 36-key loop → switched to `KEY_NAMES.iter().enumerate()`.

### Final verification (Fix round O-1)
| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | exit 0, no diff (all workspace files clean at final run) |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0, no warnings |
| `cargo test -p sci-sims acoustics` | **48 passed**, 0 failed (277 filtered) |
| `cargo test -p sci-viz chart` | **6 passed**, 0 failed |
| `cargo test -p sci-app sound_waves` | **2 passed**, 0 failed |
| `cargo test --workspace` | **440 passed**, 0 failed, 0 ignored (sci-app 40, sci-core 17, sci-sims 325, sci-viz 58) |

Final status: **DONE**; no remaining concerns. Flow/geometry were not touched by this task.
