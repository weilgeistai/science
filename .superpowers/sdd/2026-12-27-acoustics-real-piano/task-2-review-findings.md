# Task 2 Review Findings — 声学 36 键模型、真实钢琴几何与射线拾取

Reviewer: independent fresh review (read-only; no source edits).
Date: 2026-12-27

## Verdicts

- **Spec compliance: ✅ PASS** — every pinned item in `task-2-brief.md` and the design's keyboard/interaction/chord/actions sections is implemented and pinned by tests.
- **Quality: Approved** — no Blocker / Critical / Major / Medium defects found. Remaining items are Low/Info (documented below); none causes wrong sound, wrong picking, stuck keys, panics, or scope regression.

Changed file reviewed: `/Users/weltgeist.ai/dev/yzak_adventure/science/crates/sci-sims/src/acoustics/mod.rs` (3324 lines).

## Commands run (evidence)

| Command | Result |
|---|---|
| `cargo test -p sci-sims acoustics` | **47 passed; 0 failed**; 274 filtered out (42 adapted + 5 pinned) |
| `cargo clippy -p sci-sims --all-targets -- -D warnings` | **clean** (`Finished dev profile`, no warnings) |
| `cargo fmt -p sci-sims -- --check` | only `src/flow/bodies.rs:1842` differs (unrelated concurrent flow edit); **acoustics/mod.rs clean** |
| `cargo test -p sci-sims` | 321 passed; 3 failed — all in `flow::bodies::tests::{airliner_uses_airfoil_wings_and_nacelles, van_has_glass_wheels_and_loft_body}` and `flow::tests::body_outline_lines_are_thin` (unrelated concurrent flow state; every acoustics test green, 0 acoustics failures) |
| Independent Python recomputation | key boxes, frequencies, camera projection, ray picking, overlay peak, spring curve, chord pitch classes, label screen positions, pinned METADATA sentences (all numbers below) |

`sci-app` was not counted against T2 (Task 3 was in flight; current `crates/sci-app/src/simulation.rs` already wires `scene_pointer` and has updated `sound_waves_*` tests; not part of this verdict).

## Spec compliance checklist

| Requirement (brief) | Evidence | Status |
|---|---|---|
| MIDI 48..=83, 36 keys = 21 white + 15 black | `mod.rs:82-87`, `129-133`, `156-158`, test `2887-3011` | ✅ |
| White PCs {0,2,4,5,7,9,11}, black {1,3,6,8,10}; names C3..B5 / C♯3..A♯5; `note_frequency` A4=440 | `mod.rs:129-133`, `147-158`, `571-582`; test `2898-2934` | ✅ |
| 2-3 grouping: pairs {0,1},{1,2},{3,4},{4,5},{5,6}; none at E–F / B–C | `mod.rs:161-202`; test `2973-3009`; independently verified all 3 octaves | ✅ |
| Geometry: WHITE_W 5.6, GAP 0.15, LEN 30, TOP 1.2; BLACK_W 3.4, LEN 18 (y 12..30), TOP 2.6; width 120.6, x_left −60.3 | `mod.rs:89-102`, `174-207`; test `2935-2972` | ✅ |
| AABB `KeyBox {key,x0,x1,y0,y1,z0,z1}` + `key_boxes()`; black box spans gap and both adjacent whites | `mod.rs:136-145`, `174-207`; test `2960-3000`; independent check: C♯4 x [−16.425, −13.025] vs C4 x1 −14.45 / D4 x0 −14.30 (overlaps both) | ✅ |
| White: top + front + sides; black: top + front (+sides); `COLOR_KEY_WHITE`, `COLOR_KEY_BLACK=rgb(30,30,34)`, `COLOR_KEY_ACTIVE`, `COLOR_KEY_TEXT_LIT` | `mod.rs:118-123`, `864-1019`; tests `2099-2170`, `2173-2229` | ✅ |
| Edge lines `COLOR_KEY_EDGE`, width 0.08–0.12 | `mod.rs:107`, `729-737`; width 0.10; tests `2155-2163`, `3264-3273` | ✅ |
| Labels C3/C4/C5 size 11 at y≈2–3, letters D..B size 8; lit text colour | `mod.rs:113-116`, `1000-1017`; tests `2105-2123`, `2145-2169`, `3229-3283` | ✅ |
| Press dip `PRESS_DIP` on white/black, spring rebound via existing `spring_u`, song-lit keys do not dip | `mod.rs:104-105`, `652-654`, `838-858`; tests `2383-2439`, `2466-2491`, `2494-2506` | ✅ |
| `held_key`, `key_released_at`, `tone_log.key` 0..36, `ToneRecord.midi`, `ToneRole::Key`, gain 0.30 | `mod.rs:298-310`, `740-753`, `802-832` | ✅ |
| `scene_pointer`: Press nearest positive-t hit; Drag switch/idempotent/leave→release; Release releases; reset clears | `mod.rs:1391-1409`, `1252-1260`; tests `3014-3126`, `3129-3169`, `2442-2463` | ✅ (see Low-1 for Drag-without-Press) |
| Nearest hit + black priority on overlap (ray/AABB coherent with rendered faces) | `mod.rs:210-268`; test `3129-3169`; independent pick matrix below | ✅ |
| `actions()` only `play_song`; `trigger_action` rejects `key_*`, `release_all`, `auto`; dynamic label 播放歌曲/停止播放 | `mod.rs:41-45`, `1370-1387`; test `1936-1946`, `1788-1789`, `1814` | ✅ |
| `active_actions` optional/empty | `mod.rs:1424-1430` returns `["play_song"]` only while playing (allowed「可空」; keeps toggle highlight; report deviation 6) | ✅ |
| Song: melody 67–77, chords 48..59 mapped `key = midi − 48`; `lit_keys() -> [bool; 36]`; no same-name mapping | `mod.rs:313-568`, `585-587`, `793-799`, `1062-1071`; test `2054-2096`; independent PC check below | ✅ |
| Chord readout: pitch-class set mod 12, exact six triads else 未识别 / — | `mod.rs:657-678`, `1098-1106`; tests `1656-1691`, `3287-3323`; independent check below | ✅ |
| Readouts: 5 labels/format preserved, freq ascending | `mod.rs:1296-1359`; tests `1694-1724`, `1786`, `2836-2841` | ✅ |
| METADATA summary/hint/note updated; 3 octaves/black keys/direct click/hold-to-sound/release-to-stop; pinned note tail preserved verbatim | `mod.rs:21-31`; independent substring check (below) | ✅ |
| `initial_view` yaw 0, pitch 0.85, distance 230 (in 210–240), target (0,15,0); fits keyboard | `mod.rs:112`, `1434-1441`; test `3172-3284`; independent projection below | ✅ (see Info-3) |
| Sound / `sound()` / waveform / standing wave / envelope logic preserved | `mod.rs:599-654`, `1034-1094`, `1108-1236`, `1411-1422`; oscilloscope/envelope tests `2284-2883` all preserved | ✅ |
| 42 existing acoustics tests adapted, not deleted/weakened; 5 pinned new tests | 47 `#[test]`; pinned at `2887`, `3013`, `3128`, `3171`, `3286`; audit below | ✅ |

### Independent numbers (Python recomputation)

**Keyboard layout** (`WHITE_STEP=5.75`, `X_LEFT=-60.3`):
- C3 box x [−60.3, −54.7]; C♯3 x [−56.675, −53.275]; D3 x [−54.55, −48.95]; D♯3 x [−50.225, −46.825]; last white B5 x [54.7, 60.3].
- C4 box x [−20.05, −14.45]; C♯4 x [−16.425, −13.025]; D4 x [−14.3, −8.7].
- Black key center offset from white boundary: C♯/F♯ −0.35, D♯/A♯ +0.35, G♯ 0; all black boxes cover the 0.15 gap and overlap both adjacent whites (verified programmatically).
- Grouping per octave: `[(0,1),(1,2),(3,4),(4,5),(5,6)]`, no `(2,3)` / `(6,0)`.

**Frequencies** (`440·2^((m−69)/12)`): C3=130.8128, C♯3=138.5913, C4=261.6256, C♯4=277.1826, A4=440.0, C5=523.2511, F5=698.4565, B5=987.7666. Matches brief tolerances.

**Default camera** (yaw 0, pitch 0.85, distance 230, target (0,15,0)): eye ≈ (0, −136.796, 172.794); forward (0, 0.65998, −0.75128). 800×600 projection of all 36 box corners: x ∈ [200.76, 599.24] (width **398.48 px**), y ∈ [260.48, 337.08] (height **76.61 px**); margin 200.8 px left/right, 260.5/262.9 px top/bottom; horizontally centred at 400.0. Matches test bounds (320–560, 50–180, ±15) and report's ~400×77.

**Ray picking (actual default-camera eye, rays to visible points):**
- Every key's top centre (white y=6/20/28; black y=12.2/21/29.8), black front face (y=12, z=1.3/1.9) and visible black sides (x=b.x2 left of centre, b.x1 right) pick the correct key: 0 mismatches across all 36 keys.
- C♯4 black box centre (x=−14.725, y=21): `pick_key` → C♯4 (black top hit t smaller by 1.4/|d.z| vs white top); front point (same x, y=5) → C4 (x < C4.x1=−14.45); y=11.9 → C4; y=12.0..12.5 within black x-range → C♯4. Boundary matches rendered black front at y=12.
- E–F gap (x=−43.125, width 0.15 ≈ 0.49 px at default): straight-down ray misses; default-camera ray at y=2..20 hits E3 side (ray passes through gap and enters E3 box at z<1.2, matching rendered white side faces which start at z=0); y=29 misses. See Info-4.
- Blank point (200, 15, 100) down → None; NaN/zero-dir rays → None (pick_key guards `mod.rs:243-246`).

**Spring / dip**: pressed white 1.2−0.45=0.75, black 2.6−0.45=2.15; `spring_u(0.5)=1.2` → z=1.29 / 2.69; `spring_u` max 1.200794 @ r=0.516; rest 1.2 / 2.6.

**Overlay test model** (t=0.45 s, window = clamp(2.5/130.8128, 0.008, 0.030) = 0.019111 s): C3+E3+G3 (0.15 each) + G4 melody (0.30) + G4 manual (0.30), all full attack → peak|sum| = **0.878223** (matches report ~0.878); song alone (4 tones) = **0.578861**; theoretical bound MELODY_GAIN+3·CHORD_GAIN+KEY_GAIN = 1.05.

**Chord pitch classes** (all CHORD_DEFS verified): C [48,52,55]→{0,4,7}; F [48,53,57]→{0,5,9}; Dm [50,53,57]→{2,5,9}; G [50,55,59]→{2,7,11}; Em [52,55,59]→{4,7,11}; Am [48,52,57]→{0,4,9}. Matches six triads; six song time points (0.3/2.5/4.3/6.1/7.9/9.7 s) independently mapped to C/F/Dm/G/Em/Am; 2.15 s maps to C,E,G,B → 未识别.

**Labels (default 800×600)**: C3/C4/C5 at screen x = 211.3 / 343.4 / 475.5, y = 325.7; D..B letters y = 328.2; adjacent label spacing 18.4–19.2 px; white key screen width ≈18.4 px; "C3/C4/C5" size-11 text ≈13 px wide → fits within key. Screen y: labels 326–328, black keys 260–307, white front top edge 335.5, front face 335.5–337.2 → no label/key overlap (checked unpressed and pressed).

**Pinned METADATA note sentences** (byte-level substring check): all four preserved verbatim — T8 sentence (`按住琴键时，示波器会切换成驻波…声音淡出。`), T9 sentence (`图上的波都放慢了…和持续晃动的行波不一样。`), T9-fix2 tail (`画面上连音的起止（包络）也放慢了，方便看清楚。` — still the note's last sentence), and the 教学简化 sentence. New keyboard/black-key/chord text inserted before the 教学简化 sentence.

**Geometry/AABB coherence**: rendered white polygons = X∈[x0,x1], Y∈[0,30], top z=1.2, front y=0 z∈[0,top], sides x=x0/x1 z∈[0,top]; black = X∈[x0,x1], Y∈[12,30], top z=2.6, front y=12 z∈[0,top], sides x=x0/x1. All AABBs match rendered extents (edge lines lifted 0.05 outside, negligible). Face normals: front −y, top +z, left −x, right +x (outward). Polygons 21×7 + 15×4 = 207; lines 21×9 + 15×6 = 279; labels 21. All planar/convex (test `assert_planar_convex`, `mod.rs:1577-1599`, passes). Painter ordering: white top split at y=12 (front avg depth 223.06, back 232.96) so black top (231.91) and front (226.94) draw after the back segment and before the front segment; white back edge lines (232.92) are drawn before black top/side; verified by depth arithmetic. Renderer adds a 0.6 self-coloured stroke on convex polygons (`crates/sci-viz/src/scene.rs:569-583`) to smooth seams between adjacent faces, mitigating the y=12 split seam.

## Existing-test adaptation audit (42 retained, 5 added = 47)

No test deleted. 7 renamed; all changed assertions judged below.

| Test (new line) | Change vs old | Judgment |
|---|---|---|
| `pressing_a_key_presses_and_releases_held_tone` (`1638`) | old `key_c` latch toggle → pointer Press/Release C4; adds `held_key`, `active_actions` empty | Not weakened; stronger (true hold semantics) |
| `chord_readout_recognizes_common_triads` (`1656`) | old 3-key press + non-chord `—` → song-playback six triads at 6 times + `inject_tones` CDE/two/four; non-chord now `未识别` | Preserved/expanded; wording change sanctioned by brief「未识别」/「—」 and pinned by new test |
| `frequency_and_wavelength_readouts` (`1694`) | old `key_c+key_a` → `inject_tones([60,69])` preserving exact `C4 · A4`, `262 / 440 Hz`, `1.30 / 0.77 m`; adds manual-C4 single readout | Not weakened |
| `single_tone_waveform_matches_frequency_and_gain` (`1727`) | `key_g` → pointer G4 (hold 0.6 s, release, read oscilloscope); all window/crossing/gain assertions unchanged | Not weakened |
| `chord_waveform_is_sum_of_components` (`1756`) | 3 key actions → `inject_tones([60,64,67])`; still 4 series, total=sum per point, ≤0.9, names C4/E4/G4 | Not weakened (3 manual keys impossible now) |
| `playing_song_starts_with_pickup_and_chord` (`1780`) | adds exact readout `C3 · E3 · G3 · G4(旋律)`; `actions()[0]` | Stronger |
| `song_plays_through_and_stops_after_15_seconds` (`1793`) | `actions()[7]`→`actions()[0]`; 2.5 s F chord/A4, 17.5 s stop/label/active_actions unchanged | Not weakened |
| `starting_song_releases_manual_keys` (`1818`) | pointer press; adds `held_key == None` | Stronger |
| `stopping_song_midway_returns_to_idle` (`1829`) | `actions()[0]`; keeps `step(0.2)` pre-step so `song_origin == 0` assertion stays sensitive; rest unchanged | Not weakened |
| `pointer_release_releases_keys_but_keeps_song` (`1843`) | `release_all` → pointer Release; keeps 5→4 tones, active_actions, song still playing, repeated Release idempotence, stop-song unaffected | Not weakened |
| `manual_key_can_overlay_song_and_peaks_stay_finite` (`1866`) | 3 manual keys → 1 (G4 in-phase with melody G4); holds 0.35 s, releases, reads 6 series; sum equality, finite, **peak > 0.8** (was > 1.0), **≤ 1.05** (was ≤ 1.65), bound = 0.30+3·0.15+0.30 | Adapted, non-vacuous (independent 0.8782 vs song-only 0.5789); see Low-2 |
| `song_melody_uses_high_octave_keys` (`1906`) | checks `lit_keys()` and `scene_lit_keys()` = [0,4,7,24] (C3 E3 G3 C5) at 0.7 s | Stronger |
| `unknown_action_is_rejected` (`1936`) | adds `key_c/key_e/release_all/auto` rejected; `actions().len()==1`, id `play_song` | Stronger |
| `non_finite_or_zero_dt_is_ignored` (`1949`) | pointer press C4; identical assertions | Not weakened |
| `reset_clears_everything` (`1962`) | pointer press; adds `held_key == None`, `key_released_at` all None, `lit_keys` all off; retains `step(0.2)` before play_song for `song_origin == 0` sensitivity | Stronger |
| `deterministic_same_steps_same_output` (`2008`) | pointer C4; adds exact readout `C3 · E3 · G3 · C5(旋律)`, no-dup names, ≤12 series; sound equal | Stronger |
| `song_schedule_table_is_consistent` (`2054`) | chords 48..=59, melody in 48..=83, chord PC sets match names; 30/10 events, continuity, 25 beats, 15 s unchanged | Stronger |
| `keyboard_scene_draws_36_keys_with_labels` (`2099`) | 207 polygons / 279 lines / 21 labels, C3/C4/C5 + D..B×3, face colours, label sizes/colours, line width 0.08–0.12/colour/non-dashed, x monotonic | Much stronger |
| `pressed_key_lights_only_that_key` (`2173`) | adds black C♯4 (4 active faces), label lit/dark checks | Stronger |
| `song_lights_melody_and_chord_keys_in_real_octaves` (`2232`) | real octave keys {0,4,7,24}; C3/C5 labels lit, C4 dark | Stronger |
| `initial_view_is_top_down_front_on_keyboard` (`2256`) | preset updated to yaw 0 / pitch 0.85 / distance 230 / target (0,15,0) | Equivalent |
| `held_key_renders_standing_wave_with_end_nodes` (`2284`) | pointer C4; title/labels/181 pts/end nodes/mid changes assertions unchanged | Not weakened |
| `standing_wave_chart_superposes_two_keys` (`2312`) | old two-key interaction → direct `standing_wave_chart(&[c4,e4])`; same 3 series, total colour, names, total=sum (1e-9), ≤1.0, end nodes | Same math, non-vacuous; see Info-2 |
| `oscilloscope_x_label_says_slowed` (`2339`) | pointer press/release; same labels | Not weakened |
| `released_key_restores_oscilloscope` (`2358`) | pointer C4 then D4 (instead of `release_all`); same waveform title assertions | Not weakened |
| `key_dips_and_springs_back` (`2383`) | new geometry (white 0.75, black 2.15), release instant, r=0.5 overshoot 1.29 / 2.69 **±0.01**, never below pressed, rest 1.2 / 2.6, reset; adds black key | Stronger; tolerance 0.01 is the same as pre-T2 T8-fix (±0.01), not a new weakening |
| `reset_clears_spring_state` (`2442`) | pointer press/release; adds `held_key == None`; same timestamp/top-z assertions | Stronger |
| `song_lit_keys_do_not_dip` (`2466`) | all 36 key tops checked at rest heights; lit set {0,4,7,24} | Stronger |
| `spring_only_runs_after_release` (`2494`) | pointer C4; identical loop assertion | Not weakened |
| `standing_wave_oscillates_visibly_slowly` (`2516`), `standing_wave_frequency_scales_with_pitch` (`2543`) | pointer C4/A4; identical numeric assertions | Not weakened |
| `oscilloscope_window_shows_few_cycles` (`2574`), `oscilloscope_phase_travels_one_way` (`2614`), `oscilloscope_window_is_stationary` (`2673`), `oscilloscope_shows_attack_envelope` (`2706`), `oscilloscope_window_is_not_anchored_at_note_start` (`2767`) | pointer press/release; all timing/window/crossing/envelope assertions unchanged | Not weakened |
| `restarted_song_does_not_reuse_stopped_records` (`2807`) | readout expectation `C3 · E3 · G3 · G4(旋律)`; same 4 tones / C chord / no reuse | Not weakened |
| `song_started_after_t0_stays_clean` (`2834`) | names/series counts: `C3·E3·G3·G4(旋律)`/5, `…C5`/6, `D3·F3·A3·D5`/6, `C3·E3·A3·C5`/9; start_steps {0,1,30,60}; 4 tones/open per checkpoint, no dups | Same strength; independently re-derived all four series counts (active 4 + release tails 1/1/4 + total) |
| `key_frequencies_follow_equal_temperament` (`1631`), `silence_readouts_and_chart_placeholder` (`1709`), `catalog_exposes_sound_waves_after_flow` (`2270`), `long_run_after_song_stays_stable` (`1982`) | unchanged | Preserved |

Pinned new tests (all exist, exact names, non-vacuous):
- `keyboard_has_three_octaves_white_and_black` (`2887`)
- `pointer_ray_presses_and_releases_keys` (`3013`)
- `black_key_wins_over_white_overlap` (`3128`)
- `keyboard_layout_fits_default_view_and_labels` (`3171`)
- `chord_readout_matches_six_triads_by_pitch_class` (`3286`)

## Findings

No Critical / Major / Medium findings.

### Low

**Low-1 — `Drag` without a prior `Press`/held key can start a note (slightly beyond brief's「若仍按住」).**
- Evidence: `crates/sci-sims/src/acoustics/mod.rs:1399-1404` handles `PointerPhase::Drag` with `Some(key)` by calling `press_manual_key` even when `self.held_key == None`; `press_manual_key` (`:802-820`) explicitly accepts `None`. Report deviation 9.
- Behavior: left-press on blank canvas, then drag onto a key → that key starts sounding until release. Release/leave-idempotence and single-held-key invariants still hold; no stuck key.
- Brief wording: 「Drag → 若仍按住且命中键变化，松旧按新」. A strict reading would gate Drag on `self.held_key.is_some()`.
- Recommendation: either guard with `if self.held_key.is_some()` or keep as a deliberate touch-glissando semantic and record it in progress/README. Not a functional defect; no test currently asserts blank-press-then-drag.

**Low-2 — Overlay peak assertion is weaker than pre-T2 (`> 0.8` / `≤ 1.05` vs old `> 1.0` / `≤ 1.65`).**
- Evidence: `mod.rs:1893-1901`; old scenario held 3 manual keys (peak ≈1.55); new interaction allows only 1 manual key, so the old threshold is unreachable in the same state (independent peak 0.8782; song alone 0.5789; sum bound 1.05).
- Judgment: still non-vacuous and still distinguishes overlay from song-only; sum equality per point and finite checks retained.
- Suggestion (optional): pin closer to the analytic value (e.g., `(peak - 0.878).abs() < 0.01`) or compute the song-only peak in-test and assert `peak > song_only_peak + 0.2`, so the overlay amplification is tightly pinned.

### Info

**Info-1 — `standing_wave_chart` multi-key superposition branch is unreachable from `output()` now.**
- `output()` passes at most one key (`mod.rs:1283-1295`; `held_key: Option<usize>`), so the `series.len() != 1` branch (`:1209-1227`) is exercised only by `standing_wave_chart_superposes_two_keys` (`:2312-2336`). It is dead in production but harmless and preserves the T8/T9 math/1-n superposition. If multi-key chords are ever re-enabled, it is ready.

**Info-2 — `initial_view` distance is a constant, not derived from viewport.**
- `INITIAL_DISTANCE = 230.0` (`mod.rs:112`, `:1434-1441`), within brief's example range 210–240. Verified fit: 800×600 → 398.5×76.6 px, centred, >200 px margins; app canvas ≈900×474 → ≈315×60 px, still comfortably inside. Acceptable; only note the brief's「按视口比例自动算」is realized as a fixed 230.

**Info-3 — E–F / B–C white-key gaps have no geometry.**
- `layout_box` gives white keys width 5.6 with 0.15 gap (`:89-101`, `:190-200`), and no black key covers E–F / B–C gaps. A straight-down ray exactly in a gap centre returns `None`; the default slanted camera ray through the front/mid gap enters the adjacent white key's side face (AABB z0=0 matches rendered sides) and picks the neighbour; the very back of the gap (e.g., y=29) misses. Gap is 0.15 world ≈ 0.49 px at default view, so practically unclickable. Black-key boundaries are fully covered by the black AABB (gap + overlaps). No fix needed.

**Info-4 — `key_index_for_midi` does unchecked `u8` subtraction (`midi - FIRST_MIDI`) then `lit_keys` indexes `lit[record.key]`.**
- `mod.rs:585-587`, `:797`. All production call sites are constant tables verified in-range (melody 67..77, chords 48..59; test `song_schedule_table_is_consistent`), and test helper `inject_tones` uses 48..77, so no reachable panic. Worth a `debug_assert!(midi >= FIRST_MIDI)` or `saturating_sub` if future tables expand downward.

**Info-5 — `scene_pointer` computes `pick_key` for `Release` too.**
- `mod.rs:1391-1392`: `hit` is computed before matching the phase; unused for `Release`. Harmless (handles NaN/zero rays) and cheap; could be moved into Press/Drag arms.

**Info-6 — "正在响的音" can show duplicate names when a manual key doubles an active song note.**
- E.g., holding C3 during the C chord lists `C3 · C3 · E3 · G3` (role Key + role Chord both name `C3`). Pre-existing pattern (old code had manual C4 + chord C4); no test asserts this state. Could annotate/dedupe if desired; not required by spec.

**Info-7 — Black key side faces extend z=0..top_z, below the white key top.**
- `mod.rs:892-893`. Their hidden lower portion (z<1.2) can project onto the white top in painter order at rest, but the projected width is only ≈0.2 px (constant-x face viewed from x=0), so it is a sub-pixel sliver. When pressed (side avg depth 233.05 > white back 232.96) the white top draws over it correctly. No action needed; can use `WHITE_TOP` as side-face bottom if desired.

**Info-8 — `black_key_wins_over_white_overlap` test eye is hard-coded (0, −117, 173), not the default camera eye (0, −136.8, 172.7).**
- `mod.rs:3162-3165`. Still a valid slanted ray; test is non-vacuous. No issue.

**Info-9 — T3 fallback-Drag concern from the T2 report is already resolved in the current sci-app wiring.**
- Report deviation 10 advised Task 3 to skip Drag when `Camera3D::ray` returns None; current `crates/sci-app/src/simulation.rs` does so and uses fallback ray for Release. Not counted in this T2 verdict.

## Residual visual check for Task 4 / final review

- White key tops/sides are split at y=12 to satisfy painter ordering (avg depth); the renderer's self-coloured 0.6 px stroke on convex polygons mitigates AA seams (`crates/sci-viz/src/scene.rs:569-583`). A visual glance at the y=12 line across E–F / B–C white pairs is cheap insurance.
- Edge-line lift (z+0.05 / y−0.05, `mod.rs:108-110`) and black-key side depth are tuned for the default yaw 0 view; after orbit the lift direction is fixed, but the 0.5 px minimum width and 0.2 px offsets are below noticeable sizes in the checked geometry. No visual regression flagged by code arithmetic.

## Bottom line

Spec compliant (all brief items implemented and pinned); all 47 acoustics tests pass; clippy clean; acoustics formatting clean; no correctness, picking, state, chord, reset, or determinism defects found. Approved, with Low-1/Low-2 and Info items noted; only unrelated `flow` concurrent state causes the 3 non-acoustics test failures and the one fmt diff.
