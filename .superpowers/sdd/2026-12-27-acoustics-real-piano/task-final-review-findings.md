# Final Review Findings — 琴键与声波：真实钢琴键盘（Tasks 1–4）

Reviewer: fresh independent FINAL reviewer (read-only; only this findings file written).
Date: 2026-12-27 ~20:33–20:40 HKT.
Workspace root: `/Users/weltgeist.ai/dev/yzak_adventure/science` (not a git repo; no commits).
Scope: `docs/superpowers/specs/2026-12-27-acoustics-real-piano-design.md`,
`docs/superpowers/plans/2026-12-27-acoustics-real-piano.md`, ledger `progress.md`, task 1–4
reports/reviews, and code in
`crates/sci-core/src/{sim.rs,lib.rs}`, `crates/sci-viz/src/{camera.rs,scene_view.rs}`,
`crates/sci-sims/src/acoustics/mod.rs`, `crates/sci-app/src/simulation.rs`, `README.md`.

File mtimes at review time: `acoustics/mod.rs` 20:07:51, `sci-app/src/simulation.rs` 20:14:42,
`camera.rs` / `scene_view.rs` 19:51:30, `sim.rs` 19:50:45, `README.md` 20:30:51 (README edited
after code; all line numbers below are as of 20:39 HKT).

---

## VERDICT: NOT READY

No code, behavior, test, or regression defects were found: all Tasks 1–3 deliverables and all
existing behaviors are correct and independently verified, `fmt` / `clippy` / `cargo test --workspace`
are green (437 passed), and every coordinator-listed residual is non-blocking.

**One Low-severity documentation defect (F-1) blocks only the Task-4 acceptance item
"README accurate":** after expanding the keyboard to 3 octaves C3–B5, `README.md` still claims in
5 places that the adaptive oscilloscope window shows **"2.5–4 个周期"**. That range was correct for
the old C4–B4 keyboard (B4 = 3.95 cycles) but is false for the new top octave: the unchanged
`clamp(2.5/f, 8 ms, 30 ms)` window shows **2.50 cycles at C3 up to 7.90 cycles at B5** (C5 = 4.19,
G5 = 6.27, A5 = 7.04, B5 = 7.90), because 20 of the 36 keys hit the 8 ms lower clamp. The
implementation is exactly as specified (plan non-goal: do not change oscilloscope math); only the
README text is stale. A README-only edit is required to reach READY — no source or test change.

Everything else is READY; see findings F-2/F-3 (optional README wording nits) and the
residual-risk table below.

---

## Coverage matrix per task

Legend: ✅ delivered & verified; ⚠️ delivered with noted deviation; ❌ acceptance item failed.

### Task 1 — 平台画布指针射线契约 (sci-core + sci-viz)

| Spec / brief requirement | Evidence | Status |
|---|---|---|
| `PointerPhase { Press, Drag, Release }` with derives, `Simulation::scene_pointer` default no-op | `crates/sci-core/src/sim.rs:24-33`, `:67-73` | ✅ |
| Root re-export `sci_core::PointerPhase` | `crates/sci-core/src/lib.rs:43` | ✅ |
| `Camera3D::ray(pos, rect) -> Option<(Vec3, Vec3)>`; origin = eye; dir = normalize(`forward*focal + right*(x−cx) − up*(y−cy)`) identical focal to `project` | `crates/sci-viz/src/camera.rs:288-311`, focal `:261` vs `:300` | ✅ |
| `ray` guards: invalid camera, non-finite/zero rect, pos outside rect (edges inclusive), non-finite eye/dir → `None`; unit direction | `camera.rs:201-210`, `:289-309` | ✅ |
| `Camera3D::ray` is inverse of `project` (independent Python replication, 4 cameras × 6 points; pinned test includes asymmetric offset to catch up-sign/focal-width bugs) | `camera.rs:462-512`; independent check matches | ✅ |
| `CanvasPointer { phase, pos, rect }` + `SceneInput.pointer: Option<CanvasPointer>`, existing fields unchanged | `crates/sci-viz/src/scene_view.rs:10-35` | ✅ |
| `show()` collects primary non-Shift Press / held Drag / Release (position via `interact_pointer_pos().or(latest_pos)`); Shift/secondary/middle orbit never produces pointer; existing drag/orbit/zoom/reset untouched | `scene_view.rs:77-154`; pinned egui test `:204-368` | ✅ |
| Pinned tests non-vacuous | `camera_ray_is_inverse_of_project`, `camera_ray_rejects_degenerate_input`, `scene_input_reports_primary_pointer_phases` all present & pass | ✅ |
| No fallback needed inside Sci-viz; drag-out Release delivered with release position | `scene_view.rs:99-109`; handled in Task 3 | ✅ |

### Task 2 — 声学 36 键模型、真实钢琴几何与射线拾取

| Spec / brief requirement | Evidence | Status |
|---|---|---|
| MIDI 48–83, 36 keys = 21 white + 15 black; `key = midi − 48`; names C3…B5 / C♯3…A♯5; `note_frequency` A4=440 | `crates/sci-sims/src/acoustics/mod.rs:81-87`, `:129-133`, `:147-158`, `:570-587`; test `:2887-3011` | ✅ |
| White PCs {0,2,4,5,7,9,11}, black {1,3,6,8,10}; 2-3 grouping pairs {0,1},{1,2},{3,4},{4,5},{5,6}, none at E–F / B–C | `:151-172`, `:174-207`; test `:2973-3009`; independently recomputed all 3 octaves | ✅ |
| Horizontal piano geometry: `WHITE_W 5.6`, `WHITE_GAP 0.15`, `WHITE_LEN 30`, `WHITE_TOP 1.2`; `BLACK_W 3.4`, `BLACK_LEN 18` (y 12..30), `BLACK_TOP 2.6`; width 120.6, x_left −60.3 | `:88-116`, `:174-207` | ✅ (BLACK_TOP +1.4 above white vs spec prose +1.2 — plan-pinned value) |
| AABB `KeyBox` + `key_boxes()`; black boxes span gap & both adjacent whites; rendered faces match AABBs | `:136-145`, `:174-207`, `:864-1019`; independent recomputation | ✅ |
| White top/front/sides (7 quads), black top/front/sides (4 quads), 207 polygons total; black near-black rgb(30,30,34); active `COLOR_KEY_ACTIVE`; text lit color | `:118-123`, `:864-1019`; tests `:2098-2170`, `:2172-2229` | ✅ |
| Thin edge lines `COLOR_KEY_EDGE`, width 0.08–0.12 (0.10) | `:106-110`, `:729-737`; tests `:2155-2163`, `:3263-3273` | ✅ |
| Labels: C3/C4/C5 size 11 at front y≈3, letters D–B size 8 at y≈2, z=top+0.6; lit text white | `:113-116`, `:1000-1017`; tests `:2105-2153`, `:3229-3247` | ✅ |
| Press dip `PRESS_DIP=0.45` (white 1.2→0.75, black 2.6→2.15), spring rebound `SPRING_SECS=0.18` via `spring_u` (r=0.5 → 1.29/2.69), song-lit keys do not dip, reset clears | `:103-105`, `:649-654`, `:834-858`; tests `:2382-2506` | ✅ |
| `held_key`, `key_released_at[36]`, `ToneRecord { key 0..36, midi, role }`, gain 0.30 | `:270-310`, `:740-753`, `:802-832` | ✅ |
| `scene_pointer`: Press nearest positive-t hit (black priority on equal t); Drag → switch old→new, idempotent on same key, leave keyboard → release; Release releases (ray ignored, idempotent); reset clears | `:209-268`, `:1391-1409`, `:1252-1260`; pinned test `:3013-3126`, overlap `:3128-3169` | ✅ (Drag without prior Press presses key — known Low, see R-1) |
| Only `play_song` action, dynamic label 播放歌曲/停止播放; old ids rejected; `active_actions` only play_song while playing | `:41-45`, `:1374-1387`, `:1424-1430`; tests `:1814`, `:1935-1946` | ✅ |
| Song: melody 67–77 unchanged, low-octave chords 48..59 mapped `key = midi − 48`; `lit_keys() -> [bool; 36]`; real-octave lighting; overlay manual allowed | `:312-568`, `:585-587`, `:793-799`, `:1034-1086`, `:1062-1071`; tests `:1865-1933`, `:2053-2096`, `:2231-2253` | ✅ |
| Chord readout: pitch-class set (MIDI mod 12, dedup) of all active tones; six triads exact match C/Dm/Em/F/G/Am else 未识别; silence —; single note 未识别 | `:656-678`, `:1096-1106`; tests `:1655-1691`, `:3286-3323`; independent triad/song-time check | ✅ |
| Readouts: 5 labels/formats preserved; notes frequency-ascending; λ=340/f | `:1296-1359`; tests `:1693-1724`, `:1786` | ✅ |
| METADATA summary/hint/note updated (3 octaves, black keys, click-to-hold/release, play song); pinned note sentences preserved | `:21-31`; review task 2 verified verbatim | ✅ |
| `initial_view`: yaw 0, pitch 0.85, distance 230, target (0,15,0) | `:112`, `:1432-1441`; test `:2255-2267` | ✅ (distance is constant 230, not viewport-derived — within brief example 210–240, fits 800×600 with >200 px margins; see R-8) |
| 42 existing acoustics tests retained/adapted (not deleted/weakened) + 5 pinned new tests = 47 | `cargo test -p sci-sims acoustics` → 47 passed; spot-audit of changed assertions + task-2 review audit | ✅ |
| Default view fits & labels visible | `:3171-3284`; independent projection 398.5×76.6 px centred at 800×600, all 36 keys pick correctly | ✅ |

### Task 3 — sci-app 接线 + 无头点击测试

| Brief requirement | Evidence | Status |
|---|---|---|
| `input.pointer` → `camera.ray` → `sim.scene_pointer` in both main-canvas branches (no-panel & side-panel layout) | `crates/sci-app/src/simulation.rs:185`, `:212`, helper `:249-264` | ✅ |
| `ray == None`: Release always delivered with fallback ray `origin = target − forward·distance`, `dir = forward` (`axes().2`); Press/Drag skipped to avoid central-key mis-hit | `simulation.rs:257-263`; `camera.rs:217-240` confirms origin == eye | ✅ |
| Inset / side panel views do not receive pointer; existing drag/orbit/zoom/reset untouched | `simulation.rs:179-237`; grep shows `scene_pointer` only at `:258`, `:262`; panel view input discarded `:227` | ✅ |
| `sound_waves_screen_renders_headlessly_through_song` updated (play_song only, new camera/readouts/real-octave names) without weakening song time/progress/auto-stop assertions | `simulation.rs:1084-1220`; line-by-line comparison in task-3 review; passes | ✅ |
| New pinned `sound_waves_canvas_click_presses_and_releases_a_key`: real `show` + egui pointer events; C4 press (readout C4/262 Hz/standing wave/1 tone 261.63 Hz/gain 0.3), release (—/silent/waveform), black C♯4 (277.18 Hz), drag-out no switch, release-outside stops | `simulation.rs:1222-1468`; runs 2/2 in `cargo test -p sci-app sound_waves` | ✅ |
| Test-only rect capture `#[cfg(test)] LAST_CANVAS_RECT`, no production impact | `simulation.rs:15-23`, `:177-178` | ✅ (comment vs no-panel-only recording — known Low, see R-3) |

### Task 4 — README + 全量收尾

| Requirement | Evidence | Status |
|---|---|---|
| Item 17 overview, run instructions, architecture rows, "新增一个模拟" hook, science basis, coverage list updated to 3 octaves / black keys / canvas click / only play_song / pitch-class triads / real-octave lighting | `README.md:99-107`, `424-456`, `621-636`, `650-654`, `675-679`, `685-693`, `1081-1111`, `1254-1274` | ✅ |
| Old wording gone (7 keys, key_* buttons, release_all, C4–B4, 高八度, 同名琴键) | grep shows only explicit "没有琴键按钮/没有「全部松开」" statements (`:101`, `:433`) | ✅ |
| Test count matches measured | `README.md:1188` "437 个测试覆盖"; measured 40+17+324+56 = **437** | ✅ |
| README acoustics text accurate for the new 3-octave keyboard | `README.md:103`, `:440`, `:652`, `:1102`, `:1269` still say **2.5–4 个周期** (actual 2.50–7.90 for C3–B5) | ❌ F-1 |
| Coverage numbers for keyboard geometry/preset/dip/spring match code | `README.md:1262-1270` vs `mod.rs:88-116`, `849-854` | ✅ |

---

## Verification commands actually run (workspace, ~20:35–20:39 HKT)

| Command | Actual result |
|---|---|
| `cargo fmt --all -- --check` | exit 0, no output (`FMT_EXIT=0`) |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0; `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 0.48s`; no warnings |
| `cargo test --workspace` | exit 0; **437 passed, 0 failed, 0 ignored**; no failures outside acoustics; breakdown below |
| `cargo test -p sci-sims acoustics` | exit 0; **47 passed, 0 failed** (277 filtered out) |
| `cargo test -p sci-app sound_waves` | exit 0; **2 passed, 0 failed** (38 filtered out) |
| `cargo test -p sci-viz` (pointer/camera tests) | exit 0; 56 passed; `camera_ray_is_inverse_of_project`, `camera_ray_rejects_degenerate_input`, `scene_input_reports_primary_pointer_phases` all ok |
| `cargo test -p sci-core` | exit 0; 17 passed |

`cargo test --workspace` breakdown:

```
sci-app  (src/main.rs):  40 passed; 0 failed
sci-core (src/lib.rs):   17 passed; 0 failed
sci-sims (src/lib.rs):  324 passed; 0 failed   (acoustics subset = 47)
sci-viz  (src/lib.rs):   56 passed; 0 failed
doc-tests (3 targets):    0 passed; 0 failed
Total:                  437 passed; 0 failed
```

Independent numerical check (Python replication of constants/camera/picking; not workspace code):

```
octave 0/1/2 pairs: [(0,1),(1,2),(3,4),(4,5),(5,6)]   (all 3 octaves, no E-F/B-C)
top-center pick mismatches across all 36 keys: []
projected bbox at 800x600: x 200.76..599.24 (w 398.48 px), y 260.48..337.08 (h 76.61 px)
C#4 slanted ray pick: 13; same x at front y=5 pick: 12 (C4)
keys 36: 21 white + 15 black
```

Window-cycle recomputation for the new range (`clamp(2.5/f, 8 ms, 30 ms)`):

```
C3  130.8128 Hz -> 19.111 ms -> 2.500 cycles
C4  261.6256 Hz ->  9.556 ms -> 2.500
B4  493.8833 Hz ->  8.000 ms -> 3.951
C5  523.2511 Hz ->  8.000 ms -> 4.186
D5  587.3295 Hz ->  8.000 ms -> 4.699
G5  783.9909 Hz ->  8.000 ms -> 6.272
A5  880.0000 Hz ->  8.000 ms -> 7.040
B5  987.7666 Hz ->  8.000 ms -> 7.902
```

---

## Findings by severity

### Critical / High / Medium

None.

### Low

**F-1 (Task-4 acceptance blocker; Low impact, documentation only) — README still says the
oscilloscope window shows "2.5–4 个周期"; for the new C3–B5 keyboard it is 2.5–7.9 cycles.**

- Evidence in README (5 occurrences, all in acoustics text touched by Task 4):
  - `README.md:103` — "底部示波器画按音高自适应窗口（2.5–4 个周期）的慢放行波"
  - `README.md:440` — "放 2.5 个最低音的周期、夹在 8–30 ms，画出来是 2.5–4 个周期"
  - `README.md:652` — architecture: "自适应窗口（2.5–4 个周期）的慢放行波"
  - `README.md:1102` — science basis: "（2.5–4 个周期）"
  - `README.md:1269` — coverage: "示波器窗口按音高自适应（2.5–4 个周期，夹在 8–30 ms）"
- Source (unchanged by design, plan non-goal "不改示波器/驻波/包络/慢放行波数学"):
  `crates/sci-sims/src/acoustics/mod.rs:59-64` (`WAVE_WINDOW_MAX=0.030`, `WAVE_WINDOW_MIN=0.008`,
  `WAVE_CYCLES=2.5`) and `:1118-1128` (`(WAVE_CYCLES / f_min).clamp(8 ms, 30 ms)`).
- Why the old text was accurate and is now wrong: the old keyboard was C4–B4 (261.6–493.9 Hz)
  → max 3.95 cycles (pinned in `.superpowers/sdd/2026-12-26-sound-waves/task-9-fix2-review-findings.md:48`).
  The new keyboard adds C5–B5 (523.3–987.8 Hz); 20 of the 36 keys are clamped to 8 ms and show
  **4.19 (C5) … 7.90 (B5) cycles** (computed table above). Also, with the lowest key C3 = 130.81 Hz
  the effective window lengths are 8.00–19.11 ms, so the 30 ms upper clamp is never reached in this
  simulation.
- Impact: no code/behavior bug; user-facing/coverage documentation misstates what the oscilloscope
  displays for the entire high octave, and Task 4's acceptance item "README accurate" fails.
  The prior sound-waves project treated exact wording of this cycle range as a finding
  (`task-9-fix2-brief.md` F3).
- Fix (README only, no source/test): change the five occurrences to e.g. "2.5–8 个周期" or
  "2.5–7.9 个周期（高音受 8 ms 窗口下限限制）", and optionally avoid implying an effective 30 ms
  upper end (e.g. "下限 8 ms，高音约 4–8 个周期"). Then rerun `cargo fmt --all -- --check` (unchanged)
  and mark READY.

**F-2 (Low, pre-existing wording in a paragraph Task 4 edited) — README:1265-1266 says
"按住期间任意推进时间不下沉", which contradicts the documented dip.**

- `README.md:1265-1266`: "琴键按下下沉（白 1.2 → 0.75、黑 2.6 → 2.15）与松开 0.18 s 过冲回弹
  （r=0.5 → ≈1.29 / 2.69、之后静止 1.2 / 2.6、按住期间任意推进时间不下沉、重置清空回弹状态）".
- The corresponding test `spring_only_runs_after_release` (`acoustics/mod.rs:2494-2506`) asserts the
  key stays **at the pressed height** (`WHITE_TOP - PRESS_DIP`) while held — i.e. it does not spring
  back; it is already sunk. Suggested wording: "按住期间保持按下高度不回弹". Not a code defect.

**F-3 (Low/Info, optional) — README:447 "可在图表里验证多条分量的和" is not reachable in the UI.**

- `README.md:446-448`: with the new single-manual-key interaction (`held_key: Option<usize>`,
  `mod.rs:740-753`, `:1283-1295`), the chart draws exactly one standing wave; the multi-key 1/n
  superposition branch (`mod.rs:1209-1227`) and its test (`:2311-2336`) exist only at helper level.
  Suggest "叠加数学仍保留（由测试验证）" instead of "可在图表里验证". Info only.

### Known non-blocking residuals (coordinator list) — release-blocking judgment

| # | Residual | Evidence | Judgment |
|---|---|---|---|
| R-1 | `Drag` without prior `Press` presses a key | `mod.rs:1399-1404`; `press_manual_key` accepts `held_key == None` (`:802-820`) | **Non-blocking.** Reachable only by pressing blank canvas and dragging onto a key (touch-glissando); single-held-key invariant, leave-release (Drag miss → release, `:1405`), and Release (always releases, `:1407`) prevent stuck tones. Strict reading of "若仍按住" would gate on `held_key.is_some()`; no test asserts blank-press-drag. |
| R-2 | Overlay peak threshold `> 0.8` / `≤ 1.05` weaker than old `> 1.0` / `≤ 1.65` | `mod.rs:1865-1903`; bound `MELODY_GAIN+3·CHORD_GAIN+KEY_GAIN=1.05` | **Non-blocking.** Single manual key maxes at 0.878 (song-only ≈0.579); assertion still distinguishes overlay from song-only, total=sum per point and finite retained. Could be tightened, not required. |
| R-3 | `LAST_CANVAS_RECT` comment says "most recent `show`", recorded only in no-panel branch | `crates/sci-app/src/simulation.rs:15-23`, `:174-178` vs panel branch `:192-233` | **Non-blocking.** `#[cfg(test)]` only; sound_waves has no panels; sole reader runs right after its own probe frame. |
| R-4 | Multi-key standing-wave branch only reachable via helper/test | `mod.rs:1209-1227`, `:2311-2336` | **Non-blocking.** Intentional consequence of single-manual-key interaction; math preserved and tested per plan/brief. |
| R-5 | Duplicate readout names when a manual key doubles an active song note (e.g. C3 during C chord → `C3 · C3 · E3 · G3`) | `mod.rs:1296-1311`; `active_tones` returns both `Key` and `Chord` records | **Non-blocking.** Pre-existing pattern; audio engine folds same-frequency tones (`README.md:1108`); chord pitch-class logic unaffected; no test asserts that overlay state's names. |
| R-6 | E–F / B–C 0.15 gap has no geometry; straight-down ray at exact gap centre misses | `mod.rs:190-200`, `:174-203` | **Non-blocking.** 0.15 world ≈ 0.49 px at default view; default slanted rays through the front/mid gap hit the adjacent white side/box; back-of-gap miss is sub-pixel. |
| R-7 | `initial_view` distance is constant 230, not computed from viewport | `mod.rs:112`, `:1432-1441` | **Non-blocking/Info.** Within brief's example 210–240; verified fit at 800×600 (398.5×76.6 px, >200 px margins) and app test canvas 1000×700; platform `CameraPreset` is static (no viewport parameter). |
| R-8 | Task-1 pointer edge states (`pointer_active` stale path) and same-frame press+release deferral | `scene_view.rs:87-130`; tests `:204-368` | **Non-blocking.** Only reachable with precise same-frame sequences; app repaints continuously; out-of-rect Drag skipped and Release fallback delivered; test covers normal + Shift/secondary + zoom. |
| R-9 | Double-click on a key also resets the camera | `scene_view.rs:132-135`; acoustics does not override `reset_interaction` | **Non-blocking/Info.** Pre-existing platform behavior; each click still emits Press/Release so notes play and stop; only snaps camera back to initial view. |
| R-10 | `key_index_for_midi` unchecked `u8` subtraction | `mod.rs:585-587`; callers are constant tables (`:313-568`) verified in range by test `song_schedule_table_is_consistent` (`:2053-2096`) | **Non-blocking/Info.** No reachable panic; `debug_assert`/`saturating_sub` optional. |
| R-11 | `BLACK_TOP = 2.6` (+1.4 over white) vs spec prose "+1.2" | `mod.rs:98`; plan/task-2 brief explicitly pin 2.6 | **Non-blocking.** Plan-pinned value; tests/README consistent (2.6→2.15, overshoot 2.69). |

---

## Cross-cutting checks

- **Boundary/contract default for other sims**: only `acoustics` overrides `scene_pointer`
  (`grep scene_pointer` → trait `sci-core/src/sim.rs:73`, call sites `simulation.rs:258,262`,
  implementation `acoustics/mod.rs:1391`). `sci-app` tests for other sims all pass; wind-tunnel orbit
  test passes.
- **Spec non-goals respected**: no changes to oscilloscope/standing-wave/envelope/traveling-wave math
  (window math unchanged `mod.rs:1118-1128`; traveling `:634-637`; envelope `:599-623`);
  `audio.rs` untouched; no keyboard mapping added.
- **Test quality**: pinned tests are non-vacuous (`camera_ray` covers asymmetric points/degenerate
  inputs; `scene_input` drives real egui events; click test routes only through
  `run_ui → show → Scene3DView::show → deliver_scene_pointer → scene_pointer`, with RED behavior
  recorded in task-3 report; drag-out assertion fails under either half of the fallback rule;
  chord triad test covers inversions/octaves/duplicates/4-note/non-triad/single/silence; layout test
  checks all 36 box corners, convex/planar polygons, 207/279/21, line widths, label positions).
- **Test-count consistency**: `README.md:1188` = 437 = measured 40+17+324+56. (Task 3 report's 438 /
  sci-sims 325 was a transient concurrent-flow count; current tree is 324 and README matches.)
- **No workspace files modified by this review** except this findings file.

---

## Bottom line

Code, tests, and behavior for Tasks 1–3 and the functional content of Task 4 are complete, consistent
with spec/plan, and all checks are green (fmt/clippy/437 tests). The only remaining acceptance failure
is **F-1**: `README.md` still advertises "2.5–4 个周期" for a 3-octave keyboard whose oscilloscope
window now spans 2.5–7.9 cycles. Fix the README wording (plus optional F-2/F-3 nits) and the feature
is READY; until then: **NOT READY**.
