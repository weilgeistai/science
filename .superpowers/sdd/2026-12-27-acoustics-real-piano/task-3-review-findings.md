# Task 3 Review Findings — sci-app 指纹接线 + 无头点击测试

Reviewer: independent fresh review (read-only; no source files modified)
Date: 2026-12-27
Scope: `.superpowers/sdd/2026-12-27-acoustics-real-piano/task-3-brief.md` vs implementation in
`crates/sci-app/src/simulation.rs` (verified against Task 1 contract in `sci-viz/src/camera.rs`,
`sci-viz/src/scene_view.rs` and Task 2 behavior in `sci-sims/src/acoustics/mod.rs`).

## Verdicts

- **Spec compliance: ✅** — both main-canvas branches forward `input.pointer` through
  `camera.ray` → `scene_pointer`; `ray == None` forwards `Release` with the pinned fallback ray
  and skips `Press`/`Drag`; existing drag/orbit/zoom/reset paths are untouched; the song test is
  updated without weakening; the pinned click test exists, goes through real egui pointer events,
  and is non-vacuous.
- **Quality: Approved** — clean helper, safe borrows/ordering, test-only instrumentation is
  `#[cfg(test)]`-gated with no production impact, and all relevant checks are green. Only
  informational/low notes below; no fixes required.

## Verified against the brief

| Brief / review requirement | Evidence | Result |
|---|---|---|
| Forward pointer in both main-canvas branches (no-panel and side-panel layout) | `crates/sci-app/src/simulation.rs:185` (no panels), `:212` (with panels); both immediately after `view.show` | ✅ |
| Only main canvas wired; inset / side panel views not given pointer events | `view.show` branches only; `inset_view.show_at` (`:186-190`, `:213-217`) and `panel_view.show` (`:227`) return/ignore input; `scene_pointer` call sites only in helper (`:258`, `:262`) | ✅ |
| `camera.ray(p.pos, p.rect)` → `scene_pointer(p.phase, origin, dir)` for `Some(ray)` | `simulation.rs:257-258`; `CanvasPointer` carries the canvas rect (`scene_view.rs:93-97`) | ✅ |
| `ray == None`: `Release` always forwarded with fallback ray `origin = target − forward·distance`, `dir = forward`, `forward = axes().2` | `simulation.rs:259-263`; `camera.rs:219` defines `forward = -back`, `camera.rs:218` `eye = target + back·distance`, so `target − forward·distance == eye` exactly; `axes()` returns `(right, up, forward)` (`camera.rs:230-240`) | ✅ |
| `ray == None`: `Press`/`Drag` skipped (avoid fallback ray hitting keyboard center) | `simulation.rs:257` `if` / `:259` `else if p.phase == PointerPhase::Release` → other phases are no-ops | ✅ |
| Existing drag / orbit / zoom / reset behavior unchanged | `simulation.rs:179-191`, `:206-218`, `:235-237` are the pre-existing blocks; only the `deliver_scene_pointer` calls were inserted; `cargo test -p sci-app` (incl. `wind_tunnel_screen_renders_headlessly_with_rotation`) passes | ✅ |
| Borrow / ordering safe | Helper takes `&Scene3DView` + `&mut SimRunner` (`:249-253`); `view`, `runner`, `inset_view` are disjoint destructured fields (`:28-34`); `input` is owned; called after `drag` and before `inset_view`, matching the existing order | ✅ |
| Test-only rect recording does not affect production or panic | `#[cfg(test)]` thread_local + `Cell` (`simulation.rs:15-23`), recording also `#[cfg(test)]` (`:177-178`); `Cell::set` cannot panic; non-test build omits both; only the new test reads it immediately after its own probe frame | ✅ |
| `sound_waves_screen_renders_headlessly_through_song` rewritten meaningfully, no weakening | `simulation.rs:1085-1220`; line-by-line comparison below | ✅ |
| `sound_waves_canvas_click_presses_and_releases_a_key` pinned, non-vacuous, real egui events | `simulation.rs:1223-1468`; analysis below | ✅ |

## Detailed checks

### 1. Pointer wiring and fallback semantics

- `deliver_scene_pointer` (`simulation.rs:249-264`) is the only path in `sci-app` that calls
  `sim.scene_pointer` (`grep` over `crates/sci-app/src` shows calls only at `:258` and `:262`).
- For a valid camera, the fallback ray equals the camera eye looking at `target`
  (`camera.rs:217-219`); this is a *concrete* ray, not a sentinel: on the acoustics default view it
  hits the keyboard near `(0, 15)` → white key F4 (white ordinal 10: `x0 = -60.3 + 10·5.75 = -2.8`,
  `x1 = 2.8`; `y = 15` is in the white box and outside the F♯4 black box `x ∈ [0.825, 4.225]`).
  This is why the revision note's rule "skip Drag on `None`" matters: forwarding Drag with the
  fallback would switch the held C4 to F4. The test's drag-out section (`:1412-1467`) exercises
  exactly this.
- `Release` forwarded with the fallback hits `acoustics::scene_pointer`'s `Release` arm which
  ignores the ray and releases the held key (`acoustics/mod.rs:1391-1410`), so drag-out + release
  cannot leave a stuck tone.
- `Press`/`Drag` with `ray == None` are dropped. `Press` with a valid `CanvasPointer` can only be
  outside the rect in degenerate-camera/edge cases (`scene_view.rs:87-98` filters `rect.contains`),
  so nothing normal is lost.
- `PointerPhase` derives `PartialEq` (`sci-core/src/sim.rs`), so the `==` check is valid.
- No mutation of `SceneInput`, `Scene3DView`, inset, or panel behavior was introduced.

### 2. Click test coordinates match Task 2 geometry

Task 2 constants (`crates/sci-sims/src/acoustics/mod.rs`):
`WHITE_W=5.6`, `WHITE_GAP=0.15` (`WHITE_STEP=5.75`), `WHITE_LEN=30`, `WHITE_TOP=1.2`,
`BLACK_W=3.4`, `BLACK_Y0=12`, `BLACK_TOP=2.6`, `BLACK_SHIFT=0.35`, `X_LEFT=-60.3`
(`mod.rs:88-103`). Layout in `layout_box` (`mod.rs:174-203`), `white_ordinal` (`:161`),
`black_shift` (`:166`).

- **White C4** (`key = 12`, `white_ordinal = 7`): `x0 = -60.3 + 7·5.75 = -20.05`,
  `x1 = -20.05 + 5.6 = -14.45`, center `x = -17.25`; `y = 15` (inside `0..30`, outside the black
  key band with x-range `[-16.425, -13.025]`); rest top `z = 1.2`. Test
  `simulation.rs:1259-1262` uses `(-17.25, 15.0, 1.2)` — exact.
- **Black C♯4** (`key = 13`, pitch class 1, `lower_white = 7`):
  `boundary = -60.3 + (7+1)·5.75 − 0.075 = -14.375`; shift `-0.35` → center `-14.725`;
  `y = 12..30` → `21`; top `2.6`. Test `simulation.rs:1353-1356` uses `(-14.725, 21.0, 2.6)` —
  exact. The ray passes the C♯4 top (z=2.6) before the overlapping C4 white top (z=1.2), so
  `pick_key`'s nearest-t AABB selection (`acoustics/mod.rs:210-269`) chooses C♯4.
- Expected frequencies: C4 = `440·2^((60−69)/12) = 261.6256` (test `261.63 ± 0.01`), C♯4 =
  `277.1826` (test `277.18 ± 0.01`); `frequency` readout `{:.0}` = `"262"`; `KEY_GAIN = 0.30`
  (`acoustics/mod.rs:56`); chart titles `"驻波 (Standing Wave)"` / `"声波波形 (Waveform)"`
  (`acoustics/mod.rs:1229`, `:1286`); readout labels/value `"正在响的音"` → `"C4"` / `"C♯4"` /
  `"—"` (`acoustics/mod.rs:1280-1356`). All asserted values are consistent with Task 2.

### 3. Click test is genuinely non-vacuous

- It drives only `ctx.run_ui` → `simulation::show` (`simulation.rs:1235-1246`); it never calls
  `scene_pointer`, `trigger_action`, or mutates sim state directly. The only route from the
  `Event::PointerButton` press to `held_key` is:
  egui pointer state → `Scene3DView::show` (`scene_view.rs:87-98` emits `Press` with `rect`) →
  `deliver_scene_pointer` (`simulation.rs:257-258` `ray` + `scene_pointer`) →
  `acoustics::scene_pointer` (`acoustics/mod.rs:1391-1410`) → `press_manual_key` (`:802-821`).
  Without the wiring the readout stays `"—"`, matching the implementer's pre-wiring RED
  (`left: "—", right: "C4"`).
- Frame setup: probe frame records the real layout rect (`simulation.rs:1249-1256`, asserts
  `>200×150`); `PointerMoved(pos)` frame then `PointerButton { pressed: true }` frame; the press is
  consumed on that frame and assertions run immediately. Release is a separate frame plus a
  settling frame (`:1316-1325`).
- **Drag-out regression is genuinely sensitive to both halves of the fallback rule**
  (`simulation.rs:1412-1467`):
  - `outside = (canvas_rect.min.x − 40, pos.y)` is asserted outside the rect (`:1425-1426`).
  - If `Drag` with `ray == None` were *not* skipped and used the fallback, the fallback ray hits
    F4; `acoustics::scene_pointer(Drag)` would switch to F4 (or, if the ray missed, release) —
    either way `tones.len() == 1` at `261.63 Hz` (`:1428-1434`) would fail. Conversely, the fact
    that it still shows exactly C4 after the outside-move frame proves `ray` was `None` and `Drag`
    was skipped, i.e. the fallback branch was actually reached (the recorded `canvas_rect` equals
    the `CanvasPointer.rect` from `ui.allocate_exact_size` with `available_size()`).
  - If `Release` were dropped on `ray == None`, the held C4 would keep `stop == None` and the
    final `tones.is_empty()` / readout `"—"` assertions (`:1444-1466`) would fail.
- It covers white C4 press (readout `C4`, `262`, standing-wave chart, 1 tone `261.63 Hz`, gain
  0.3), release (`—`, no tones, waveform chart), black C♯4 press (`C♯4`, `277.18 Hz`, single
  tone) + release silence, and drag-out/release-outside — all requested by the brief + revision
  notes.

### 4. `sound_waves_screen_renders_headlessly_through_song` — no weakening vs pre-Task-3

Pre-Task-3 reference: `.superpowers/sdd/2026-12-26-sound-waves/task-7-brief.md:13-81` plus the
M1 additions recorded in `task-final-fix-report.md:100-104` and
`task-final-fix-review-findings.md:155-161`.

| Pre-Task-3 assertion | Now | Status |
|---|---|---|
| Default camera pins (`yaw 0`, `pitch 0`, `distance 72`) | `simulation.rs:1093-1097`: new Task 2 preset `yaw 0`, `pitch 0.85`, `distance 230`, `target (0,15,0)` | adapted (required) |
| First headless frame renders, `back == false` | `:1103-1107` | kept |
| Sidebar key actions `key_c/key_e/key_g` → C major after 30 advances | Actions deleted by Task 2; `:1098-1102` now asserts exactly one action `play_song` / label `播放歌曲`, triggers it (`:1108-1112`), asserts label `停止播放` (`:1113-1117`); chord at 0.5 s of song (`:1118-1129`) | adapted to new model |
| `active_actions().contains("key_c")` | `:1139-1143` `active_actions() == vec!["play_song"]` (stricter) | adapted |
| Progress contains `/ 15.0 s` at 1.0 s | `:1148-1157` | kept |
| Song starts at t > 0 (first frame advanced 1/60 s) | First frame before `play_song` remains (`:1103-1112`), comment `:1158` | kept |
| `sound().tones.len() == 4` (no ghost tones) | `:1159-1164` | kept |
| Exact sounding names no duplicates (old `["C4","E4","G4","C5(旋律)"]`) | `:1165-1176` `["C3","E3","G3","C5(旋律)"]` — Task 2 lowered accompaniment an octave | adapted (Task 2) |
| `chart.series.len()` in `5..=10` | `:1177-1187` | kept |
| Frame render between 1 s and auto-stop | `:1188-1192` | kept |
| 960 advances (16 s) → progress `未播放` | `:1193-1206` | kept |
| Frame render; subject `Physics` | `:1207-1215` | kept |
| `sound().tones.is_empty()` after auto-stop | `:1216-1219` | kept |

- No original assertion was dropped; the only changes are forced by Task 2 (deleted `key_*`
  actions, new camera preset, new octave-correct names, `play_song` active state) and two
  strengthenings (exact single action + dynamic label, exact action highlight).
- Determinism (`deterministic_same_steps_same_output`) lives in `sci-sims/src/acoustics`, was not
  touched by Task 3, and passes in the workspace run.
- Note: the 0.5 s chord assertion now comes from the song's C-major segment rather than three
  manual keys (which no longer exist); app-level manual press readout is covered by the new click
  test, and manual/chord semantics by the acoustics unit tests. Not a weakening within Task 3's
  scope.

### 5. Other sim tests

- `cargo test -p sci-app`: 40 passed, 0 failed (39 pre-existing + 1 new). This includes all
  headless screens (wind tunnel rotation/drag, DNA, nets, balloon, metals, etc.), so the added
  `scene_pointer` calls (default no-op for other sims) and the test-only rect recording did not
  break any other app test.
- Workspace run (see commands) is fully green at review time.

## Commands run

```
cargo test -p sci-app sound_waves
  running 2 tests
  test simulation::tests::sound_waves_canvas_click_presses_and_releases_a_key ... ok
  test simulation::tests::sound_waves_screen_renders_headlessly_through_song ... ok
  test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 38 filtered out

cargo test -p sci-app
  test result: ok. 40 passed; 0 failed; 0 ignored

cargo clippy -p sci-app --all-targets -- -D warnings
  Finished `dev` profile ... (exit 0)

cargo fmt -p sci-app -- --check
  (exit 0)

cargo test --workspace --no-fail-fast
  sci-app:  40 passed; 0 failed
  sci-core: 17 passed; 0 failed
  sci-sims: 324 passed; 0 failed
  sci-viz:  56 passed; 0 failed
  doc-tests: 0 passed; 0 failed (3 crates)

cargo fmt --all -- --check                 (exit 0)
cargo clippy --workspace --all-targets -- -D warnings   (exit 0)
```

- Workspace `fmt`/`clippy` are green now; the report's caveat about `sci-sims/src/flow/bodies.rs`
  no longer reproduces (concurrent flow edits at 20:19 settled).
- `sci-sims` reports **324** tests now vs **325** in the task report; `flow/mod.rs` and
  `flow/bodies.rs` were modified at 20:19:08/20:19:17, after the Task 3 report (20:18). This is a
  concurrent flow-task count change, not a Task 3 edit (`crates/sci-app/src/simulation.rs` mtime
  20:14:42; no other `crates/`/docs files from Task 3).

## Findings by severity

### Critical / High / Medium

None.

### Low-1 — `LAST_CANVAS_RECT` is recorded only in the no-panel branch, while its comment says "most recent `show`"

- `simulation.rs:15-23` comment says "Main-canvas rect allocated by the most recent `show` on this
  thread", but the write at `simulation.rs:177-178` exists only in the `output.panels.is_empty()`
  branch (`:174-191`); the panel branch (`:192-233`) does not record.
- Impact: none today — `sound_waves` has `panels: Vec::new()` (`acoustics/mod.rs:1280-1360`), the
  only reader is the new test immediately after its own probe frame, and no panel simulation test
  reads the static. A future test for a panel sim would see a stale rect from an earlier test on
  the same thread rather than `None`.
- Suggested (optional): record in both branches, or adjust the comment to say "no-panel layout".
  Not blocking.

### Info-1 — Test hardcodes Task 2 geometry in `sci-app`

- `simulation.rs:1259-1262` and `:1353-1356` duplicate the C4 / C♯4 world coordinates derived
  from `acoustics/mod.rs:88-103, 174-203`.
- This is intentional (keeps `sci-app` independent of sim internals, per report) and the numbers
  are exactly right today. If Task 2 geometry changes, the projection will miss the key and the
  test will fail loudly; just remember to update the constants together.

### Info-2 — 0.5 s chord assertion source changed from manual keys to song

- Old test pressed `key_c/key_e/key_g` then checked `"C 大三和弦"`; actions no longer exist.
  Current test (`simulation.rs:1118-1129`) checks the chord at 0.5 s of the song, then exact names
  and `active_actions() == ["play_song"]`. Manual-key readout through the app is covered by the
  new click test (`C4`), and manual/chord rules by `acoustics` unit tests. No loss within Task 3.

### Info-3 — Report line number / workspace count drift

- Report's pre-wiring RED panic cites `simulation.rs:1267`; current `C4` assertion is at
  `simulation.rs:1291` (drag-out section and comment tweaks were added after the RED run). Only
  report-reference drift; the RED outcome (`"—"` vs `"C4"`) is consistent with the code path.
- Workspace test count now 437 (sci-sims 324) vs report 438 (325), explained above.
