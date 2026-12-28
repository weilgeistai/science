# Task 4 review findings — acoustics 模块（PianoWaveSim）

Reviewer: fresh independent reviewer (fable). Date: 2026-12-26. Not a git repo — reviewed files on disk; mutation experiments done in an APFS copy under /tmp (real tree untouched, re-verified `KEY_GAIN = 0.30` on disk afterwards).

## Verdict

- **Spec: ✅** — METADATA verbatim, constants verbatim, both song tables byte-identical to the brief, types/helpers/method behaviors conform, `descriptor()`/`initial_view`/catalog correctly absent, scope exactly the three allowed files.
- **Quality: Approved** — 0 Critical / 0 Important. 4 deferred Minors + 2 informational notes (all spec-conformant or suite-level gaps, none block Task 5/6/7).

## Measured numbers (all green, measured before concurrent molecular-T6 edits began)

```
cargo fmt --all -- --check                                        # OK
cargo clippy --workspace --all-targets -- -D warnings             # clean
cargo test --workspace                                            # 292 passed, 0 failed
  sci-app 34 / sci-core 15 / sci-sims 220 / sci-viz 23
cargo test -p sci-sims acoustics                                  # 20 passed, 200 filtered out
cargo test -p sci-app co2_balloon                                 # 2 passed, 32 filtered out
```

Matches the implementer report exactly (acoustics 20, sci-sims 220, workspace 292, sci-app 34). Brief's "19 passed / sci-app 22" expectations were stale; report already flags this.

## Pinned-value conformance (mechanical, not eyeball)

- METADATA block (brief lines 21–31 vs mod.rs 20–30): whitespace-collapsed diff → **IDENTICAL** (id/title/subject/branch/tags/summary/hint/note/canvas_hint).
- Constants block (brief 37–69 vs mod.rs 32–75): token-level diff shows exactly two deltas, both benign:
  1. `const BEAT_SECONDS` → `pub(crate) const BEAT_SECONDS` — the brief's **Interfaces row itself pins `pub(crate)`** ("pub(crate) const BEAT_SECONDS: f64 = 0.6;"，供 Task 5)，code follows Interfaces. Conformant.
  2. rustfmt trailing commas in `ACTION_KEY_IDS` / `KEY_LABELS` / `COLOR_COMPONENTS` literals. Formatting only.
  All values verified: 0.6 / 25.0 / 15.0 / 0.06 / 0.1 / 0.015 / 0.025 / 0.30 / 0.30 / 0.15 / 0.030 / 181 / colors 56,189,248 · 251,191,36 · 167,243,208 · 244,114,182 · 196,181,253 · 148,163,184.
- MELODY_EVENTS: extracted all 30 `(midi, start, dur)` triples from code and brief — **30/30 identical** (only `.0` float-literal formatting differs). All `role: Melody`.
- CHORD_DEFS: 10/10 rows identical (label/midis/start/dur; names C,C,F,Dm,G,Em,Am,Dm,G,C).
- Pinned tests: token-level diff of the whole test module (brief 167–453 vs mod.rs 902–1253) → single semantic delta `let mut run` → `let run` (recorded deviation), everything else rustfmt re-wrapping. All 20 tests present, `#[grep -c #[test]]` = 20.
- Helpers: `note_frequency` (440·2^((m−69)/12) exact expression), `note_name` whitelist (60–77 + `"?"`), `key_index_for_midi` (midi%12 map incl. `_ => 6`), `gate_len` (`(dur*BEAT − GAP).max(MIN)`) — all per pin.
- Types: `ToneRole` derives Debug/Clone/Copy/PartialEq/Eq; `SongEvent`/`ChordDef` pub(crate) fields per pin; private `ToneRecord` with all 7 pinned fields.

## Behavior conformance

- `new()`: `ParamSet::new(Vec::new()).unwrap_or_default()`; 7 key actions + play_song at index 7 + release_all at index 8 (label `"全部松开"`). ✓
- `trigger_action`: key toggle via `key_on[i].take()`, stop matching `(role==Key, key==i, stop.is_none())` at `time`; else push record with `note_frequency(KEY_MIDIS[i])` / KEY_GAIN. ✓ `play_song` start = `release_keys` + `song = Some(0.0)` + label STOP; stop = `stop_song(time)` (non-Key open records → stop at time, `song = None`, label PLAY). ✓ `release_all` only releases keys. ✓ Unknown → `UnknownAction`. ✓
- `step`: non-finite/≤0 guard, `dt.min(0.05)`, song advance, `>= SONG_SECONDS` → `stop_song`, else `sync_song(elapsed)`, then `prune_log`. ✓
- `sync_song`: `origin = time − elapsed`; melody + per-chord-midi events; gates `[gate_start, gate_end)`; push only if no `(role, start==gate_start, frequency)` record; close open matching records at `gate_end`; gains MELODY/CHORD by role (reads `e.role`, no hardcoding). ✓
- `prune_log`: `stop.is_none_or(|s| s + RELEASE_SECS + WAVE_WINDOW >= time)` — pinned formula verbatim. ✓
- `sound()`: always `Some`; filter `stop.is_none() && start <= time`; `gain as f32`. ✓
- `active_actions()`: keys C→B then `play_song`. ✓
- `output()`: empty `Scene3D` (via stub `add_scene`), chart title/labels/`y_range Some((-1.0, 1.0))`/`reference_lines vec![]`, 5 readouts with pinned labels. ✓
- Readout formats: 正在响的音 joins `" · "` with `"{name}(旋律)"` for melody; 频率/波长 numeric-join + single trailing unit (see deviation 1); 和弦 current-bar → manual 3-key → `"—"`; 播放歌曲 `"We Wish You a Merry Christmas · {e:.1} / 15.0 s"` / `"未播放"`. ✓
- `wave_series()`: silence 181×0 with `points[180][0] == 30.0`; single → `"{name} ({:.1} Hz)"` COLOR_TOTAL; ≥2 → `"总波形 (sum)"` + per-record components, `COLOR_COMPONENTS[idx % 4]`, names 旋律/和弦/裸名. Envelope math (`attack`/`release` raised-cosine, `sin(TAU·f·age)`, `att.min(rel)`) per pin. ✓
- `lit_keys()` from `active_tones()` key indices; scoped `#[allow(dead_code)]`. ✓
- `descriptor()` NOT defined; `initial_view` NOT overridden; catalog untouched (16 entries, no acoustics). ✓

## Scope

- Files referencing `sound_waves|acoustics|PianoWaveSim` in `crates/` + README: only `crates/sci-sims/src/acoustics/mod.rs` and one `pub mod acoustics;` line in `crates/sci-sims/src/lib.rs:16` (alphabetically first, before `biology`). home.rs has no 声学/physics-group change (Task 6), README unreferenced (Task 8). ✓
- `crates/sci-app/src/simulation.rs`: only the ActionBar call site — `let active_ids = runner.sim().active_actions();` (line 118) + `ActionBar::show(ui, &actions, &active_ids)` (line 119), replacing Task 2's `&[]`, inside the `if !actions.is_empty()` block exactly as pinned. Both co2_balloon tests intact: yaw≈0 / pitch 0.30 / distance 40.0 (line 875) / target.z 13.5 (line 880) / 阶段=反应结束 / 气球 67% thresholds. ✓
- Dependencies: rodio only in sci-app (Task 3's global row); sci-sims deps still sci-core + rand; no new deps. ✓
- `#[allow]` count in the new module: exactly 1 (scoped, line 512). ✓

## Test non-vacuity (empirical mutations, /tmp copy, real tree untouched)

| Mutation | Result | Verdict |
|---|---|---|
| M1: `KEY_GAIN 0.30 → 0.25` | `pressing_a_key_toggles_held_tone` + `single_tone_waveform…` FAIL (2) | suite catches wrong gains |
| M2: prune `s + RELEASE + WINDOW >= time` → `s >= time` (release tail dropped) | **20/20 pass** | gap — see Minor 1 |
| M3: `gate_len` without `NOTE_GAP` | **20/20 pass** | gap — see Minor 2 |
| M4: series rule `len() == 1` → `len() >= 1` (off-by-one) | `chord_waveform_is_sum_of_components` + `manual_key_can_overlay…` FAIL (2) | suite catches series-rule regressions |
| M5: in-range chord typo (G-chord midi 62→63 at beats 10–13) | **20/20 pass** | gap — see Minor 3 |

Plus report's RED evidence (3/17 fail before trait methods implemented) is consistent: only the pure-table/pure-function/unknown-action tests could pass a stub.

## Findings (severity, file:line, failure scenario)

1. **[Minor, deferred] Pinned suite never observes a released record's tail.** `prune_log` (`crates/sci-sims/src/acoustics/mod.rs:601-606`) is only exercised on its "keep" side; M2 shows an over-aggressive prune that erases release tails from the oscilloscope passes all 20 tests. The design doc explicitly lists 「释放段保留在窗口」 as a test intent, but no pinned test asserts a chart containing a `stop = Some(...)` record. Failure scenario: a future refactor of `prune_log` (or of the `wave_series` participant filter, `mod.rs:651`) silently shortens waveform tails after note-off. Implementation on disk is correct (pinned formula verbatim) — this is a suite gap, not a code fault. Cheap future fix: one test that presses+releases a key and asserts the series is not yet silence while `time < stop + RELEASE_SECS`.
2. **[Minor, deferred] `NOTE_GAP`/`MIN_GATE` are pinned constants the suite cannot see.** M3: removing `NOTE_GAP` from `gate_len` (`mod.rs:411-413`) passes 20/20 — gate shortening never crosses any pinned assertion time. `MIN_GATE = 0.1` additionally never binds at all with the pinned tables (shortest gate = gate_len(0.5) = 0.24 s). Implementation matches the pinned formula exactly, so nothing to fix in code; the constants are duplicated into behavior only via review.
3. **[Minor, deferred] In-range song-table typos in unobserved bars are invisible to the suite.** M5: a wrong pitch inside the G chord (beats 10–13 s) passes 20/20 (`song_schedule_table_is_consistent` only checks contiguity + midi range 60..=71; no pinned assertion reads beats 10–13). Same for an in-set melody typo, e.g. (74,7,1)→(77,7,1). Mitigation: I transcribe-checked both tables mechanically — all 30 melody triples and 10 chord rows are byte-identical to the brief, so the shipped table is correct. Optional future hardening: assert every chord midis triple is one of the six pinned triads.
4. **[Minor, deferred] `sync_song` dedup/close uses exact float equality on derived times** (`r.start == gate_start`, `mod.rs:573` and `mod.rs:589`, with `origin = time − elapsed` recomputed each frame at `mod.rs:550`). Under variable frame dt (real app vsync), `time − elapsed` can drift by ULPs between frames, and a ULP-mismatched `gate_start` would fail the `==` match → a duplicate record pushed for an already-open note (double-amplitude line in the chart, note listed twice in 「正在响的音」; bounded by prune; audio unaffected because Task 3 folds by frequency). Important context: **the brief itself pins this exact algorithm** (`若 tone_log 中没有 (role, start == gate_start, frequency …) 的记录`), so the implementation is spec-conformant, and uniform-dt pinned tests cannot exhibit it. Ruling: spec-conformant; if ghost doubles ever appear on the oscilloscope, switch to an epsilon match in a follow-up, not in this task.
5. **[Info] Unreachable defensive fallback** in `chord_readout` (`mod.rs:619`): `.or_else(manual_chord_label)` while the song plays can never trigger — CHORD_DEFS tiles beats [0, 25) contiguously (pinned by `song_schedule_table_is_consistent`) and `elapsed < 15.0` whenever `song.is_some()`. Brief prose specifies no fallback; the superset is harmless. No action.
6. **[Info] The brief's sketched test helper `fn wave(sim) -> &Series` could never compile** (it would need to return a reference into a local `SimOutput`). Omission (deviation 4) is the only sound choice; corroborated by no pinned test calling it.

## Deviation rulings (implementer's 5 ledger deviations)

1. **频率/波长 readout format** — **Justified.** Pinned tests `frequency_and_wavelength_readouts` really do pin `"262 / 440 Hz"` / `"1.30 / 0.77 m"` (mod.rs:955-956, verbatim). House rule: pinned tests win. No contradicting text: the design doc's own examples are 「262 / 330 / 392 Hz」 and 「1.30 / 1.03 / 0.87 m」 — unit once at the end — so the brief prose ("each `format!("{:.0} Hz")` joined with " / "") is the internal anomaly of the three documents. Code (`mod.rs:756-775`) matches test + design doc.
2. **Scoped `#[allow(dead_code)]` on `lit_keys`** — **Justified.** `lit_keys` is genuinely unused in non-test builds today (grep: only caller is pinned test `song_melody_uses_high_octave_and_letter_key`, mod.rs:1140); Task 5's `add_scene` will consume it; the brief pins it as a Task 4 produce and Task 5-consumed API. Scoped to the single method with an explanatory comment; clippy `-D warnings` otherwise clean.
3. **`let run` vs `let mut run`** — **Justified.** The pinned closure captures nothing mutably (takes `&mut PianoWaveSim` as a parameter); `let mut run` is an `unused_mut` warning, denied by `-D warnings`. Mechanical necessity, not a spec change.
4. **Omitted unused `wave` helper** — **Justified**, and doubly so: besides being uncalled by all 20 pinned tests (dead_code under `-D warnings`), the brief's sketch is unsound as written (see Info 6).
5. **Brief says "19 passed" but lists 20 tests** — **All 20 implemented, all 20 pass.** Counted `#[test]` = 20 in both brief and code; brief's "19" is its own arithmetic slip (report already flagged). Correct to implement all 20.

(Report's numbered items 5 "add_scene 空实现" and 7 "未触碰 files" are ruling-conformant behavior, not deviations: empty scene matches the T5 ruling, and `descriptor()` per the T6 ruling.)

## Concurrency note

Coordinator flagged, mid-review: a molecular-plan Task 6 implementer was starting edits to `crates/sci-sims/src/reaction/*` and `README.md`. My full workspace test run (292 passed) completed **before** those edits began; the tree was quiet during measurement. All subsequent checks were read-only greps/reads and do not overlap reaction/* or README. None of the numbers above are affected by that work.

## What I checked (summary)

Brief + report + progress rulings + design doc; full `crates/sci-sims/src/acoustics/mod.rs` (1255 lines); `crates/sci-sims/src/lib.rs`; `crates/sci-app/src/simulation.rs` call site + both co2_balloon tests; mechanical whitespace-collapsed/token-level diffs of METADATA, constants, both song tables, and the 20-test module; 5 empirical mutations in a /tmp copy; fmt/clippy/workspace/filtered test runs; dependency and cross-file reference scope sweeps.
