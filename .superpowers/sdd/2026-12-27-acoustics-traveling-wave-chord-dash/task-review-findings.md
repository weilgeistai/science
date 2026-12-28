# Task Review Findings — 声学：取消按住驻波（始终行波）+ 和弦总波形白色虚线

Reviewer: fresh independent task reviewer (read-only; only this findings file written).
Date: 2026-12-27.
Workspace root: `/Users/weltgeist.ai/dev/yzak_adventure/science` (not a git repo; no commits).
Scope: `docs/superpowers/specs/2026-12-27-acoustics-traveling-wave-chord-dash-design.md`,
ledger `progress.md`, `task-report.md`, the real-piano final-review findings (F-1/F-2/F-3), and the
changed files: `crates/sci-core/src/output.rs`, `crates/sci-viz/src/{chart.rs,histogram.rs}`,
the 13 `crates/sci-sims/src/**` files with mechanical `dashed: false`, `crates/sci-sims/src/acoustics/mod.rs`,
`crates/sci-app/src/simulation.rs` (sound_waves tests only), `README.md`.

---

## VERDICTS

- **Spec compliance: ✅ PASS** — every normative design item (1–5) and all three success criteria are
  implemented. The one internal arithmetic contradiction in the spec (`C5 4.78 ms / 2.5 周期`) was
  correctly resolved in favour of the unchanged `clamp(2.5/f_min, 8 ms, 30 ms)` formula and documented
  as a deviation; tests/README use the accurate values (C4 9.556 ms / 2.50 cycles, C5 8.000 ms /
  4.186 cycles, B5 7.902 cycles, C3→C4 window ratio 2.000).
- **Quality: Approved** — no Blocker / Critical / High / Medium implementation defects. `Series.dashed`
  is complete (0 missing literal fields), dashed rendering is correct, the standing-wave mode is fully
  removed with no dead code, behavior matches the spec, and fmt / clippy / all 440 workspace tests are
  green. Remaining items are Low/Info plus one user-visible spec-level observation (O-1) flagged for
  the coordinator/user; none is a code-behavior defect or blocks acceptance.

---

## Commands actually run (workspace, ~21:00–21:10 HKT)

| Command | Actual result |
|---|---|
| `cargo test -p sci-viz chart` | **6 passed; 0 failed** (52 filtered); includes `chart::tests::dash_polyline_breaks_a_stroke_into_dashes_and_gaps`, `chart::tests::dashed_series_draws_more_segments_than_solid` |
| `cargo test -p sci-sims acoustics` | **48 passed; 0 failed; 0 ignored** (277 filtered), 0.21 s |
| `cargo test -p sci-app sound_waves` | **2 passed; 0 failed** (38 filtered) |
| `cargo test --workspace` | **440 passed; 0 failed; 0 ignored** — sci-app 40, sci-core 17, sci-sims 325, sci-viz 58, doc-tests 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0, no warnings (`Finished dev profile`) |
| `cargo fmt --all -- --check` | `FMT_EXIT=0` (clean; the concurrent `flow/bodies.rs` diff was gone at review time) |
| Independent Python scans | 29 `Series {` occurrences in `crates/**` = 1 struct def + 28 live literals → **0 missing `dashed`**; 22 live `Series` literals in the 13 sci-sims files (matches the mechanical update list); per-key window/cycle table; traveling-wave replication; dash reset-vs-continuous simulation |

---

## Spec compliance checklist

| Requirement (design spec) | Evidence | Status |
|---|---|---|
| 1. Delete standing-wave mode: `standing_wave_chart`, `VISUAL_DIVISOR`, standing readouts/titles/branches | grep: no `standing_wave_chart` / `VISUAL_DIVISOR` / `Standing` / `驻波` in any production line of `acoustics/mod.rs` (only test names/comments contrasting with the removed behavior, `mod.rs:1688,2243,2258,2280,2346,2352,2640,2670,2680`); no `驻波`/`Standing` in METADATA (`mod.rs:22-32`); no dead code (clippy `-D warnings` clean on all targets) | ✅ |
| 1. `output()` always emits 「声波波形 (Waveform)」: `x_label="时间 (ms · 慢放)"`, `y_range=±1.0`, no reference lines, regardless of held key | `mod.rs:1237-1247` builds one unconditional `Chart`; no `held_key` branch anywhere in `output()`; `wave_series()` `mod.rs:1147-1193` | ✅ |
| 1. Window `clamp(2.5/f_min, 8 ms, 30 ms)` unchanged; traveling wave `gain·env(time)·sin(TAU·f·x − TAU·0.25·time)` | `mod.rs:60-68` constants unchanged; `wave_window` `:1117-1129`; `traveling_value` `:626-638`; `series_points` `:640-648`; independent recomputation matches C4 9.556 ms / 2.500 cycles, C5 8.000 ms / 4.186, B5 7.902 | ✅ |
| 2. ≥2 tones → `Series[0]` `总波形 (sum)`, `Rgba::rgb(255,255,255)`, `dashed: true`; components keep colored solid; single tone blue solid; silence gray solid | `COLOR_SUM` `:69-71`; `wave_series` `:1150-1192`; tests `chord_sum_is_white_dashed_over_colored_components` `:2360-2417`; sum == components `<1e-9` per point | ✅ |
| 3. `Series` gains `pub dashed: bool`; all literal sites updated | `crates/sci-core/src/output.rs:157-166` (`dashed` at `:165`); 28 live literals all carry `dashed` (verified by brace-matched scan: 0 missing); 22 in 13 sci-sims files + 1 histogram test (`histogram.rs:286-291`) + 1 chart test (`chart.rs:408-413`) + 4 acoustics (`mod.rs:1151,1160,1168,1185`) | ✅ |
| 3. `chart.rs` draws `dashed == true` as screen-space 7 px dash / 5 px gap along the polyline, arc-length phase continuous across joints, same color/width 2.2; solid path unchanged | `DASH_LEN/DASH_GAP` `chart.rs:138-141`; `dash_polyline` `:148-188` (phase accumulates across point pairs, wraps at period; degenerate/short/non-finite skipped); series loop `:342-384`; solid branch still `run.windows(2)` `:355-357`; `clipped` painter `:309` used for both | ✅ |
| 4. METADATA `hint`/`note`: standing-wave sentences removed; describe white dashed sum + colored components + held traveling wave | `mod.rs:7-12` module doc; `mod.rs:28-31` summary/hint/note; `grep 驻波` in METADATA → none; envelope-tail and 教学简化 sentences kept (`mod.rs:30`) | ✅ (one Low wording issue in hint, L-1) |
| 4. README acoustics section synced: no standing-wave descriptions; white dashed sum; held still traveling wave | `README.md:103-105`, `440-449`, `652-653`, `1093-1104`, `1260-1281`; `grep 驻波/Standing` → 0 acoustics hits; `grep 2.5–4` → 0 hits | ✅ (L-1 wording nit) |
| Real-piano F-1: 5 README cycle-count claims corrected to 2.5–7.9 / 8 ms clamp facts | `README.md:103` (2.5–7.9 + 8 ms), `:441-442` (C3 19 ms/2.5, high 4–8, overall 2.5–7.9), `:653` (2.5–7.9, lower 8 ms), `:1103-1104` (C3 2.5 … B5 7.9, overall 2.5–7.9), `:1274-1275` (2.5–7.9, 8–30 ms, C3 19.11/2.5, C4 9.56, C5+ 8 ms, B5 7.9, C3/C4 ≈2) | ✅ |
| Real-piano F-2: 「按住期间任意推进时间不下沉」 → correct pressed-height wording | `README.md:1268-1269`: 「按住期间保持按下高度不回弹」 | ✅ |
| Real-piano F-3: stale "standing-wave superposition verifiable in chart" sentence removed | `grep 可在图表里验证/1/n/多条分量 README.md` → none; `:1094-1095` now describes the actual white-dashed sum in the normal chart | ✅ |
| Test count matches measured | `README.md:1190` "440 个测试覆盖"; measured 40+17+325+58 = 440 | ✅ |
| Pinned T8/T9 note sentences kept sensible | Old T8/T9 standing-wave-switch sentences removed as required; envelope-tail sentence 「画面上连音的起止（包络）也放慢了，方便看清楚。」 and 教学简化 sentence remain (`mod.rs:30`) | ✅ |
| Non-goals: no changes to sound frequency/gain/envelope/song schedule/keyboard geometry/picking; other sims `dashed: false` | Constants `mod.rs:47-78,82-124` unchanged vs real-piano review; `other_simulations_keep_solid_series` `:2420-2447` passes; keyboard/scene tests unchanged & green | ✅ |

### Success criteria

| Criterion | Result |
|---|---|
| Held single key (white/black, low/high) → traveling-wave oscilloscope; different keys differ (not identical standing wave) | ✅ implemented; see O-1 for the precise on-screen extent. C4 vs C5: 2.50 vs 4.19 cycles, half-period ratio 2.000; C4 vs B5: 2.50 vs 7.90; C3/C4 window ratio 2.000; all 36 keys hold → Waveform chart, solid single series |
| ≥2 tones → sum white dashed, components colored solid, values equal sum | ✅ `mod.rs:1167-1192`, `:2360-2417`, `:1822-1903` |
| 47 acoustics tests rewritten without weakening + new pinned tests; workspace green | ✅ 48 acoustics, 6 chart, 2 app sound_waves, 440 workspace; audit below |

---

## Findings by severity

### Critical / High / Medium (implementation defects)

None.

### Observation — spec-level / user-visible (flagged for coordinator/user; no in-scope code fix)

**O-1 — For the 16 unclamped keys C3–D♯4 the plotted curve is pixel-identical across keys (always 2.50 cycles); all visible density differences come from the 8 ms lower clamp on E4–B5 (2.64–7.90 cycles).**

- Replicated the exact formula (`mod.rs:626-638`, `:1117-1129`, `:1147-1193`) with the 181-point grid:
  - C3 (130.81 Hz, 19.111 ms), G3 (196.00 Hz, 12.755 ms), C4 (261.63 Hz, 9.556 ms), D♯4 (311.13 Hz, 8.035 ms) all yield **2.500 cycles** and identical samples at the same time, e.g. at t = 0.35 s: `y[30]=+0.263645, y[90]=+0.255792, y[150]=-0.007853` for all four.
  - E4–B5 (20 keys) hit the 8 ms floor: 2.637 (E4) → 3.520 (A4) → 4.186 (C5) → 7.902 (B5) cycles.
- Cause: for a single unclamped tone the window is `2.5/f`, so the spatial phase across the fixed-width plot is always `2πf·(2.5/f) = 5π` (2.5 cycles). The spec's example 「C5 4.78 ms / 2.5 周期，曲线密度翻倍」 is arithmetically self-contradictory (2.5 cycles on the same plot width cannot double in density); the visible doubling only happens because C5 is clamped to 8 ms. The implementer correctly caught the C5 clamp contradiction (`task-report.md` Deviations) but did not note this second consequence.
- Test is **not misleading**: `held_key_shows_traveling_wave_not_standing_wave` (`mod.rs:2258-2357`) asserts only true statements — C4 window 9.556 ms, C5 8.000 ms, half-period ratio 2.0, cycle counts 2.5 vs 4.19, `points[90]` differ for C4 vs C5, C3/C4 window ratio 2.0. It does not claim C3 vs C4 curve shapes differ. `held_wave_wavelength_scales_with_pitch` (`:2684-2715`) pins the real-time wavelength (half-period) ratios correctly.
- User-visible judgment (the brief asked to flag if too subtle): **C4 vs C5 / C4 vs B5 are clearly visible** (2.5 vs 4.19 / 7.90 waves across the plot, matching the brief's note). **C3 vs C4 (and all pairs within C3–D♯4) still show the same wave shape**; only the x-axis tick values (19.1 → 9.6 ms) and the frequency/wavelength readouts change, plus the wave now travels instead of being a static standing pattern. This is a direct consequence of the spec's explicitly unchanged window formula (non-goal), not an implementation deviation. If the coordinator considers the user's 「单独按不同的键图上看不出波长和频率的差别」 not fully satisfied for the lower 16 keys, it requires a follow-up design change to the window math (out of scope for this task).

### Low

**L-1 — METADATA hint says a single tone is 「约 2.5 个周期」, false for the 20 clamped keys (2.64–7.90 cycles); README/hint/note 「疏密明显不同」 overstates the unclamped keys.**

- Evidence: `crates/sci-sims/src/acoustics/mod.rs:29` — 「单音是一条约 2.5 个周期的波，不同音高波长不同（高八度波长减半）」. Actual: 16 keys = 2.500 cycles; 20 keys = 2.637…7.902 cycles (independent table; also `README.md:441-442,1274` and prior final-review F-1 table). The same task updated this hint (`task-report.md` §3) and its own README fixes say 2.5–7.9.
- Same overstatement in `mod.rs:30` (「所以不同键的波长/疏密不同」), `README.md:104`, `:447` (「按住不同键时波长/疏密明显不同」), `:1100`: on-screen density is identical for C3–D♯4; it differs only when the 8 ms clamp engages (E4+). The ms-domain wavelength does halve per octave, so the claim is defensible if read as data units, but the hint's fixed 「约 2.5」 is simply wrong for the top octave.
- Not part of the 5 F-1 README sites (all 5 are accurate). Suggested one-phrase fix: hint → 「单音是 2.5–7.9 个周期的波（高音受 8 ms 下限限制）」 or drop the exact count; optionally clarify README/hint that low keys show the same 2.5 cycles with a shorter ms window while high keys get denser. Documentation-only; no behavior change.

**L-2 — The bent-polyline dash test does not actually pin phase continuity across joints (implementation is correct).**

- `crates/sci-viz/src/chart.rs:470-479` claims 「划线沿弧长连续（跨越拐点仍分成多段）」 but only asserts `bent_dashes.len() >= 8` and `45 < drawn < 70`. Simulated reset-at-joint variant: continuous = 10 segments / 60.0 px ink (first dash after the joint is `(50,0)→(50,5)`); reset = 10 segments / 60.0 px ink (`(50,0)→(50,7)`) — both satisfy the test. (50 = 4×12 + 2 makes the totals coincide.)
- Code reading confirms correct phase carry (`chart.rs:154-185`: `phase` is declared outside the `windows(2)` loop and only wraps modulo `period`). Suggested strengthening (optional): in the bent case assert the crossing dash, e.g. a segment from `(50,0)` of length `DASH_LEN - 2` (5.0), or assert the first vertical segment length `≈5.0` / last horizontal endpoint `(50,0)`; this fails for reset (7.0).

**L-3 — In `held_key_shows_traveling_wave_not_standing_wave`, the per-key loop over all 36 keys reads the silence series (press happens at the current time, display envelope = 0), so it only validates the chart title/labels.**

- `mod.rs:2346-2355`: `pointer_press(&mut sim, key)` then immediately `sim.output()` without `step`; `tone_envelope` at `age = 0` is 0 (`mod.rs:600-609`), so `sounding_tones()` is empty and `wave_series()` returns 「静音 (silence)」.
- This is still **non-vacuous** for the core change (under the old code the chart title would be 「驻波 (Standing Wave)」 and the assertions fail), and the C4/C5/C3 sections of the same test validate actual waveforms. Suggested (optional) improvement: `sim.step(0.05)` (or enough for the 0.3 s display attack) before reading so each of the 36 keys is proven to produce its own traveling wave, not silence.

### Info

- **I-1 — `Histogram.curves` is `Vec<Series>` and now carries a `dashed` flag that `draw_histogram` ignores.** `crates/sci-viz/src/histogram.rs:20,49,211-213` draw curves solid regardless; the only curve literal (`:286-291`) is `dashed: false`, so no behavior change now. Spec item 3 scoped dashed rendering to `chart.rs` only; worth a comment or follow-up if any simulation ever wants a dashed histogram curve.
- **I-2 — Literal count discrepancy (31 in design vs 28 live) is benign and verified.** 29 `Series {` occurrences = 1 struct def (`output.rs:157`) + 28 live; mechanical updates = 22 in 13 sci-sims files + 1 `histogram.rs` test = 23, plus 1 `chart.rs` test + 4 acoustics. Matches `task-report.md`; zero missing `dashed`.
- **I-3 — Only `dashed: true` outside acoustics are pre-existing `Line` literals** (`scene.rs:1259,1266`, `reaction/mod.rs:651`, `space/solar.rs:728,800`, `biology/basepair.rs:278`, `biology/dnacut.rs:831`). No simulation chart/histogram series was accidentally switched to dashed; `other_simulations_keep_solid_series` passes.
- **I-4 — Spec's C5 arithmetic error handled correctly.** `clamp(2.5/523.251, 0.008, 0.030)` = 8.000 ms = 4.186 cycles; the test (`mod.rs:2310-2314`) asserts the clamp explicitly. The implementer's deviation note is accurate and the chosen resolution respects the non-goal (unchanged window math).
- **I-5 — `Series` doc** (`output.rs:164`) says "screen-space dashes in the chart"; matches behavior (7 px/5 px fixed regardless of data scale). Grid/reference-line dashes (`chart.rs:311-340`) are unchanged and independent of `Series.dashed`.

---

## Detailed verification notes

### 1. Platform `Series.dashed` and literal completeness

- `crates/sci-core/src/output.rs:157-166`: `pub struct Series { name, color, points, dashed: bool }`, `dashed` doc at `:164-165`; `PartialEq` derived, so tests compare it.
- Independent brace-matched scan over every `Series\s*\{` in `crates/**/*.rs`: **29 occurrences, 0 missing `dashed`**. Breakdown: `output.rs` (struct), `acoustics/mod.rs` ×4 (`:1151`, `:1160`, `:1168`, `:1185`), `chart.rs` ×1 test (`:408`), `histogram.rs` ×1 test (`:286`), 13 sci-sims files ×22 (`bacteria` 2, `basepair` 1, `dnacut` 1, `mitosis` 1, `circuits/compare` 3, `circuits/sim` 2, `circuits/transformer` 2, `earth/delta` 2, `fire/mod` 1, `metals/mod` 1, `mixtures/sim` 2, `reaction/mod` 2, `water/sim` 2).
- All non-acoustics `Series` literals are `dashed: false`; the only `Series { ... dashed: true }` is `acoustics/mod.rs:1168-1177` (sum). `flow/` and `geometry/` contain no `Series` literal (their `dashed: false` hits are pre-existing `Line` edits, e.g. `geometry/mod.rs:174-180`).
- No Rust files outside `crates/` in the workspace.

### 2. `chart.rs` dashed rendering

- Screen-space, arc-length based: `dash_polyline` works on `Pos2` after `map_x`/`map_y`; 7 px ink / 5 px gap (`:138-141`), fixed `Stroke::new(2.2, to_color32(series.color))` (`:345`) for both solid and dashed.
- Phase continuity: `phase` lives outside the `windows(2)` loop (`:154`) and advances by `step` per dash/gap interval (`:180-184`), carrying into the next segment; invariant `phase < period` maintained (single wrap).
- Safety: `points.len() < 2`, non-finite or non-positive dash/gap → empty (`:150-152`); zero-length segments skipped (`:159`); non-finite endpoints guarded (`:176`); non-finite data still splits contiguous runs (`:362-370`) and the single-point dot path is unchanged (`:379-383`).
- Solid path unchanged: `for pair in run.windows(2) { clipped.line_segment(...) }` (`:355-357`); test `dashed_series_draws_more_segments_than_solid` (`:486-502`) confirms 40 solid segments for 41 points and 91 for dashed (> 2×), same `stroke.color` and width 2.2.
- Clipping: all series segments are drawn via `clipped = painter.with_clip_rect(plot)` (`:309`, `:352`, `:356`).
- `dash_polyline` unit test (`:454-484`) verifies 100 px → ≥8 dashes, max length ≤7, first gap 5.0, monotonic x, total ink in 45..70 (actual 60), bent polyline, and degenerate inputs. Non-vacuous for breaks/gaps; bent continuity caveat in L-2.

### 3. Acoustics behavior and waveform math (independent replication)

| Key | f (Hz) | window (ms) | cycles (window·f) | half-period (ms) | clamped? |
|---|---|---|---|---|---|
| C3 | 130.81 | 19.111 | 2.500 | 3.8227 | no |
| C4 | 261.63 | 9.556 | 2.500 | 1.9114 | no |
| D♯4 | 311.13 | 8.035 | 2.500 | 1.6071 | no |
| E4 | 329.63 | 8.000 | 2.637 | 1.5169 | yes |
| A4 | 440.00 | 8.000 | 3.520 | 1.1364 | yes |
| C5 | 523.25 | 8.000 | 4.186 | 0.9556 | yes |
| B5 | 987.77 | 8.000 | 7.902 | 0.5062 | yes |

- C4/C5 half-period ratio = 2.000 (test tolerance 0.05); C4/A4 = 1.6815 vs 440/261.63 = 1.6818; C3/C4 window ratio = 2.000.
- `output()` (`:1237-1247`) always builds the Waveform chart; `wave_series()` (`:1147-1193`) branches only on `participants.len()` (0 → gray solid; 1 → blue solid named `"{name} ({freq:.1} Hz)"`; ≥2 → white dashed sum + colored solid components). Sum is computed from the same `traveling_value` and `series_points(window, ...)` as components → pointwise equality `< 1e-9` (`:2381-2386`, `:1896-1901`).
- `standing_wave_chart`/`VISUAL_DIVISOR`/old tests gone (`grep`); no unused helpers/constants (clippy `-D warnings` on all targets).
- White `rgb(255,255,255)` on `CHART_PLOT_BG = rgb(17,26,48)` (`theme.rs:22`) is high contrast; `COLOR_COMPONENTS` are all non-white.

### 4. Test-quality audit

- 5 standing-wave tests rewritten to traveling-wave counterparts (none deleted/weakened):
  - `held_key_renders_standing_wave_with_end_nodes` → `held_key_shows_traveling_wave_not_standing_wave` (`mod.rs:2258-2357`): checks title/labels/y_range/no refs, single blue solid `C4 (261.6 Hz)`, 181 pts, window, endpoints not permanent nodes, C5 name/window 8 ms/half-period ratio/cycles/curve differ, C3/C4 window ratio, all 36 keys keep the Waveform chart. Stronger than the old end-node/half-point checks.
  - `standing_wave_chart_superposes_two_keys` → `chord_sum_is_white_dashed_over_colored_components` (`:2360-2417`): now exercises the real `output()` path for 3-tone and 2-tone chords, white/dashed sum, component colors/solid, pointwise sum, single/silence colors. Stronger (old test called a helper).
  - `standing_wave_oscillates_visibly_slowly` → `held_traveling_wave_oscillates_visibly_slowly` (`:2643-2681`): per-step delta `(1e-4, 0.05)`, 4 s crossing count 1–3, endpoints not nodes.
  - `standing_wave_frequency_scales_with_pitch` → `held_wave_wavelength_scales_with_pitch` (`:2684-2715`): absolute half-period within 2%, C4/A4 within 3%, C4/C5 within 0.05 — stronger than old A4-beats-C4 temporal oscillation comparison.
  - `released_key_restores_oscilloscope` → `released_key_keeps_oscilloscope` (`:2479-2512`): held, immediate release tail, silence after 0.6 s, D4; all Waveform.
- Adapted tests keep their numeric force: `single_tone_waveform_matches_frequency_and_gain` (`:1681-1712`) now reads while held (title, blue solid, amplitude ≤0.3 and >0.25, crossings 5..7 for 392 Hz × 8 ms ≈ 3.1 cycles); `oscilloscope_window_shows_few_cycles` (`:2718-2754`) reads held (C4 2.5 cycles, A4 more crossings); `oscilloscope_window_is_not_anchored_at_note_start` (`:2910-2947`) reads held (C4 name, nonzero wave, x span = window); `manual_key_can_overlay_song_and_peaks_stay_finite` (`:1822-1903`) adds white-dashed sum + solid components + sum equality; `silence_readouts_and_chart_placeholder` (`:1661-1679`) adds `!dashed`.
- New `other_simulations_keep_solid_series` (`:2420-2447`): steps every non-acoustics catalog sim 20×0.05 s and asserts every chart/histogram-curve series is solid; `seen > 0`. Guard against accidental dashed use elsewhere.
- `crates/sci-app/src/simulation.rs` `sound_waves_canvas_click_presses_and_releases_a_key` (`:1223-1468`): after real egui press on C4, runs 20 frames (~0.33 s, fills 0.3 s display attack) and asserts held chart title `声波波形 (Waveform)`, x_label `时间 (ms · 慢放)`, 1 series starting `C4`, `!dashed`, 181 points (`:1305-1318`); release stays Waveform (`:1360-1363`). Under old behavior the title `驻波 (Standing Wave)` / series name `C4 驻波` would fail → non-vacuous. Rest of the test (readouts, frequency, black key C♯4, drag-out fallback release) unchanged.
- `sound_waves_screen_renders_headlessly_through_song` (`:1085-1220`) unchanged in substance; still asserts series count bounded 5..=10, 4 tones at 1 s, 15 s auto-stop. Passes.
- `cargo test -p sci-sims acoustics` = 48 (47 previous + 1 new catalog test; 5 renames); `sci-viz` 58 (56 + 2 chart tests); `sci-app` 40; `sci-core` 17; total 440 = README.

### 5. Scope / no unrelated edits

- Recently modified task files (mtimes 20:45–20:51) match the report exactly: `output.rs`, `histogram.rs`, 13 sci-sims files (mechanical `dashed: false` only; spot-checked `bacteria.rs:1020-1040`, `circuits/compare.rs:730-755` — only the field inserted), `chart.rs`, `sci-app/src/simulation.rs` (sound_waves tests only: `dashed`/Waveform assertions at `:1305-1318`, `:1360-1363`; production code untouched), `acoustics/mod.rs`, `README.md`.
- `flow/mod.rs` (20:51) and `flow/bodies.rs` (20:52) were modified by the concurrent flow agent (T5), not by this task; no `Series` field or acoustics logic touched there, and at review time they compile, format, and pass tests.
- No unrelated source changes found.

---

## Bottom line

The task is **spec-compliant (✅)** and **quality-Approved**: the standing-wave mode is gone (no production symbols, METADATA/README text, or dead helpers), the chart is always the traveling-wave oscilloscope, held keys show real spatial frequency (C4/C5/B5 cycle counts 2.50/4.19/7.90; half-period ratio 2.0; C3/C4 window ratio 2.0), ≥2 tones draw a white `rgb(255,255,255)` dashed sum over colored solid components equal to their sum, `Series.dashed` is complete across all 28 live literals, and 7 px/5 px screen-space dashes are correctly drawn with arc-length phase carry. All checks are green (fmt clean, clippy clean, 440 tests pass; README count 440; F-1's 5 README sites, F-2 and F-3 all fixed).

Low/Info items to consider in a quick follow-up (none blocks code acceptance):
1. **L-1** fix the user-facing hint 「单音是一条约 2.5 个周期的波」 (false for 20/36 keys; use 2.5–7.9 cycles / 8 ms clamp) and optionally qualify 「疏密明显不同」.
2. **L-2** tighten the bent-polyline dash test to actually pin phase carry across the joint (assert the crossing dash length ≈5 px or segment positions).
3. **O-1** coordinator/user decision: C3–D♯4 (16 unclamped keys) still plot identical 2.5-cycle shapes (only axis labels/readouts differ); high keys E4–B5 visibly differ. Inherent to the spec's unchanged window formula; would need a design change to alter.
