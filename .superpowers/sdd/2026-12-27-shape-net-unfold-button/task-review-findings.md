# Task review findings — shape-net unfold button (2026-12-27)

Reviewed inputs:
- Spec: `docs/superpowers/specs/2026-12-27-shape-net-unfold-button-design.md`
- Ledger: `.superpowers/sdd/2026-12-27-shape-net-unfold-button/progress.md`
- Report: `.superpowers/sdd/2026-12-27-shape-net-unfold-button/task-report.md`
- Code: `crates/sci-sims/src/geometry/mod.rs`, `crates/sci-app/src/simulation.rs` (shape_nets headless test only)

## Verdicts

- **Spec compliance: ✅** — all design bullets and pinned-test requirements are met; commands pass.
- **Quality: Approved** — no blocking or medium findings. Four low-severity notes below (none requires a code change for this task).

## Method and baseline (no git)

`science/` is not a git repository. A pre-task snapshot by mtime exists at
`/tmp/metal_fix_mut/crates/sci-sims/src/geometry/mod.rs` (mtime 17:35:53) and
`/tmp/metal_fix_mut/crates/sci-app/src/simulation.rs` (17:35:53). That snapshot
predates both this task (files 19:48) and the concurrent `2026-12-27-shape-net-lines`
task, so its diff contains the prior EDGE_WIDTH change plus every change of this task.
All hunks were reviewed:

- geometry/mod.rs diff: module doc, METADATA summary/hint (note byte-identical), constants
  (`PARAM_UNFOLD`/`ACTION_AUTO`/`CYCLE_LEN`/`auto_unfold` removed, `ACTION_UNFOLD`/`UNFOLD_SECONDS`
  added), struct fields (`cycle_time`/`auto`/`last_synced` → `unfold_target`), `new`, `reset`, `step`,
  readout 「演示模式」→「展开状态」, `trigger_action`, action 8, tests; plus 12 `EDGE_WIDTH` width
  substitutions that belong to the prior shape-net-lines task. No other rendering/geometry hunks.
- README mtime is 19:02:40, older than this task's files; untouched (see Low-1).

## Verification commands (actual)

```
$ cargo fmt --all -- --check
FMT_EXIT=0
(no output)

$ cargo clippy -p sci-sims --all-targets -- -D warnings
Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.12s
CLIPPY_SIMS_EXIT=0

$ cargo clippy -p sci-app --all-targets -- -D warnings   # extra check (test file touched)
Checking sci-core ...
Checking sci-sims ...
Checking sci-viz ...
Checking sci-app ...
Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.00s
CLIPPY_APP_EXIT=0

$ cargo test -p sci-sims geometry
running 23 tests
...
test result: ok. 23 passed; 0 failed; 0 ignored; 0 measured; 293 filtered out; finished in 0.00s
TEST_SIMS_EXIT=0

$ cargo test -p sci-app nets
running 1 test
test simulation::tests::nets_screen_renders_headlessly_and_switches_solids ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 38 filtered out; finished in 0.00s
TEST_APP_EXIT=0

$ cargo test -p sci-app     # extra regression check
test result: ok. 39 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.35s
TEST_APP_FULL_EXIT=0
```

Dead-code grep in the changed files:

```
$ rg -n "PARAM_UNFOLD|ACTION_AUTO|CYCLE_LEN|auto_unfold|cycle_time|\bauto\b|last_synced" \
    crates/sci-sims/src/geometry crates/sci-app/src/simulation.rs
crates/sci-sims/src/geometry/mod.rs:8:  //! ... Labels are auto-placed outside ...
crates/sci-sims/src/geometry/mod.rs:650: "old auto-demo wording left: {text}"   (test assertion text)
crates/sci-sims/src/geometry/mod.rs:697: assert!(!ids.contains(&"auto"), ...)   (test assertion text)
```

No listed symbol/field/const remains in the geometry module or in the sci-app test.

## Spec compliance checklist

| Spec item | Result | Evidence |
| --- | --- | --- |
| `unfold` ParamSpec removed; `ParamSet` empty (no slider/scroll bar) | ✅ | `geometry/mod.rs:102` `params: ParamSet::default()`; `:452-458`; test `unfold_slider_param_is_gone` `:660-670` (empty specs + `UnknownParam`); sci-app test `simulation.rs:612` |
| Auto-demo loop dead code removed | ✅ | `PARAM_UNFOLD`, `ACTION_AUTO`, `CYCLE_LEN`, `auto_unfold`, `cycle_time`, `auto`, `last_synced` all absent (grep above); old snapshot had them at `:62-80,93-99,496-518` |
| Exactly one new action `unfold_toggle`, last of 8, exact label/description | ✅ | `geometry/mod.rs:45,568-609`; test `:690-703` asserts len 8, last id, no `auto`, exact label `展开 / 折叠 (unfold / fold)` and description `按一下把立体沿棱展开摊平，再按一下折回立体` |
| Initial state folded | ✅ | `unfold: 0.0, unfold_target: 0.0` at `:104-105`; `reset` `:460-466`; tests `:673-679`, `:687-689` |
| Trigger toggles target (also mid-animation) | ✅ | `:550-554` flips `unfold_target` 0↔1 (`== 0.0 → 1.0 else 0.0`); `step` moves toward it |
| 1.5 s animation, monotonic, clamped to target, reaches exactly 0/1, eased render | ✅ | `UNFOLD_SECONDS = 1.5` `:63-64`; `step` `:468-484` uses `min/max` with target; render `fold_amount = 1 - ease(unfold)` `:160-162`; numeric f32 check: 30×0.05 s and 180×(1/120) s both reach 1.0 exactly at 1.5 s; test `:706-766` monotonic/no-jump/partial/endpoints |
| Switching solid folds | ✅ | `:555-562` resets `unfold = 0.0`, `unfold_target = 0.0`; test `switching_solid_keeps_unfolded_button_folded` `:782-797`; all-kinds loop `:800-808` |
| Reset folds | ✅ | `:460-466`; test `:1024-1053` (incl. reset cancels in-flight unfold) |
| Readout 「展开状态 (state)」 with 折叠 / 展开中 / 已展开 / 折叠中 | ✅ | `:523-534` mapping covers all 4 states; tests assert all 4 (`:679,707,729,733,742,763,766`) |
| METADATA summary/hint updated, no slider/auto wording; note unchanged | ✅ | `:39-40`; note at `:41` is byte-identical to pre-task snapshot; test `:644-656` asserts no 滑块/自动演示 and contains 展开 / 折叠 |
| EDGE_WIDTH (0.065) untouched | ✅ | `:51` `const EDGE_WIDTH: f32 = 0.065`; all 12 edge sites use it; prior shape-net-lines report set 0.065; `edge_outlines_are_thin` passes |
| Existing geometry rendering/labels/readouts preserved | ✅ | Diff hunk list: `emit_poly`/`emit_cylinder`/`emit_cone`/`emit_sphere` geometry unchanged (only width constant from prior task); labels `:495-508` unchanged; camera `initial_view` `:443-450` unchanged; readouts keep 当前立体 / 展开程度 / 面的形状 and replace only 演示模式 with 展开状态 |
| Non-goals: other sims / sci-viz / sci-core untouched | ✅ | Changed files are only geometry/mod.rs + sci-app shape_nets test (per report and mtime); no other references to shape_nets unfold/auto in `crates/` |
| 3 pinned tests exist and are non-vacuous | ✅ | `unfold_slider_param_is_gone` `:660`, `unfold_button_toggles_with_smooth_animation` `:687`, `switching_solid_keeps_unfolded_button_folded` `:782`; all assert concrete state/readouts/labels |
| Existing geometry tests updated without weakening | ✅ | See table below; 22 → 23 tests; only two deleted tests belonged to deleted features; all geometry assertions retained |
| sci-app shape_nets test still meaningful / not weakened | ✅ | See below; old only set param + switched + rendered + asserted subject; new asserts empty params, action success, 已展开 state and net label before render |

### Existing geometry test changes (old snapshot → current)

| Old test | Current test | Assessment |
| --- | --- | --- |
| `metadata_declares_math_geometry_sim` (actions 8, specs len 1) | actions 8, specs empty + summary/hint wording assertions | Strengthened |
| `initial_state_is_folded_cube_with_auto_demo_on` | `initial_state_is_folded_cube`: adds `unfold == 0`, keeps 0 %, state 折叠, 6 polygons | Updated for replaced readout; not weakened |
| `auto_demo_folds_and_unfolds_and_loops` | removed (feature deleted) | Replacement: toggle test covers monotonic motion, partial frames and exact endpoints |
| `slider_moves_unfold_and_disables_auto` | removed (slider deleted) | Replacement: `unfold_slider_param_is_gone` + toggle test; intermediate unfold coverage remains in finite/labels tests (`sim.unfold = i/10`) |
| `actions_switch_solids_and_toggle_auto` | `actions_switch_solids_and_unknown_action_errs`: solids loop + UnknownAction kept; auto toggle removed | Not weakened for remaining feature; switch-while-unfolded added in `switching_solid_keeps_unfolded_button_folded` |
| `sphere_folds_back_onto_a_real_sphere_and_flattens_into_gores` (param set + step) | button + `run(1.6)` + `unfold == 1.0`; all sphere/gores assertions kept | Strengthened / equivalent |
| `reset_restores_folded_cube_auto_and_deterministic` | `reset_restores_folded_cube_and_is_deterministic`: deterministic unfold run, reset restores folded, in-flight cancel, invalid dt + time check | Strengthened |
| `edge_outlines_are_thin` (prior task; param set + step) | button + `run(1.6)`; `<= 0.1` width assertion on all EDGE_COLOR lines kept | Equivalent |
| `unfolding_cylinder_flattens_side_to_circumference_width` (param set) | button fold/unfold + `run(1.6)` + exact 1/0 asserts; 2πr and 2r assertions kept | Strengthened |
| Other geometry/solids tests (`output_stays_finite`, `every_polyhedron_face...`, `face_counts...`, `labels_stay_clear...`, 7 solids tests) | unchanged | Preserved |

Test count: 22 → 23. RED 9 failures reported in report matches the set of updated/new tests; GREEN re-verified above.

### sci-app `nets_screen_renders_headlessly_and_switches_solids`

- Baseline (`/tmp/metal_fix_mut/crates/sci-app/src/simulation.rs:603-630`): set old `unfold` slider to 0.5, trigger `cone`, advance 150 frames, render headlessly, assert only subject == Math.
- Current (`crates/sci-app/src/simulation.rs:602-651`): asserts empty param specs, triggers `cone`, triggers `unfold_toggle`, advances 120 frames (2 s wall at 60 fps → 240 fixed steps), asserts readout 「展开状态」 == 「已展开」 and `展开图 (net)` label, then renders headlessly and asserts subject.
- Not weakened; meaningfully improved. See Low-5 for one optional strengthening.

## Findings by severity

### Blocking / Medium

None.

### Low (non-blocking, no fix required for this task)

**Low-1 — README still documents the removed slider / auto demo (out-of-spec stale docs).**
`README.md:56,59` describe 「展开程度」滑块 / 自动演示; `README.md:316-318` describes the old ~9 s auto cycle and 「自动演示 (auto)」 button; `README.md:329` lists 演示模式 readout; `README.md:654` architecture says `mod 展开程度滑块、自动演示循环、立体切换动作`; `README.md:1188` test-coverage list says `立体切换与自动演示/手动滑块`.
README mtime is 19:02:40, before this task (19:48), and the report explicitly says README untouched. The spec only mandates METADATA summary/hint/note, and the repo's convention (cf. wind-tunnel Task 3 review) defers README to a sync task. Recommend updating these sections in the README sync follow-up; not a spec violation.

**Low-2 — Pinned animation test checks the endpoint at 1.55 s while its message says "by 1.5 s".**
`geometry/mod.rs:709-731`: 15 steps × 0.05 = 0.75 s, then `run(&mut sim, 0.8)` = 16 × 0.05 = 0.80 s → assertion at 1.55 s. Same on the fold path (`:744-765`). The implementation itself reaches exactly 1.0 / 0.0 at step 30 (1.50 s; verified by f32 accumulation check for both 0.05 and 1/120 steps), and the test already proves a partial frame at 0.75 s and per-step jump < 0.2, so behavior matches spec. Nit: use `run(&mut sim, 0.75)` (total 1.50 s) or assert `< 1.0` at 29 steps and `== 1.0` at 30 to pin the duration exactly; report lines 51/64 also say "by 1.5 s".

**Low-3 — Pre-existing `NetSim.time` field remains write-only in production code.**
`geometry/mod.rs:81,103,461,472-475`; only read by test `:1047-1051`. It was already never consumed in the pre-task snapshot (`:93,126,486,501-503`; old auto demo used `cycle_time`, not `time`), so this task did not create the dead state. Per surgical-scope convention, leaving it is acceptable; if cleaned up separately, the invalid-dt test can instead hold a non-zero `unfold` and assert it does not advance.

**Low-4 — Evaluation of dropping `dt.min(0.05)`: accept, no step-loop needed.**
- `SimRunner` (`crates/sci-core/src/runner.rs:6,10,93-101,110`) always calls `sim.step(FIXED_DT)` with `FIXED_DT = 1/120 s`; `advance` clamps wall dt to `MAX_FRAME_DT = 0.1` and caps steps at 32. `step_once` also uses `FIXED_DT`. So the app and headless tests never pass a coarse dt; the old clamp was a no-op there and had no production effect after the auto demo was removed.
- Direct `step(dt)` callers (`geometry/mod.rs:468-484`): non-finite and `dt <= 0` are rejected first. For any finite positive dt, `delta = (dt / 1.5) as f32`; if dt is huge enough that the cast saturates to `f32::INFINITY`, `(unfold + INF).min(target)` / `(unfold - INF).max(target)` return the finite target, never NaN; no panic path. `self.time += dt` keeps its pre-existing finite guard (`:472-475`). Safety is therefore fine.
- Determinism: same dt sequence → same f32 result (no RNG); endpoints are exact via clamp; the determinism test passes. Varying dt granularity only changes intermediate f32 rounding, consistent with a fixed-step runner and the old time-based behavior.
- Semantics: a large single dt completes the 1.5 s animation, which honors simulated-time semantics (`unfold += dt/1.5` clamped) and matches the spec; frame-spike protection already lives in `SimRunner`/`MAX_FRAME_DT`. A `loop { step(min(dt, 0.05)) }` would add code for a caller that does not exist in production and alter nothing at 120 Hz.
- Recommendation: accept as-is; no clamp restoration required.

**Low-5 — sci-app test doesn't assert the switched solid is actually cone.**
`crates/sci-app/src/simulation.rs:613-617` triggers `cone`, but the assertions at `:626-641` (已展开 + net label) would also pass if the switch were a silent no-op on a cube. Old test had the same gap (and fewer assertions), and geometry tests cover switching (`actions_switch_solids_and_unknown_action_errs`, `switching_solid_keeps_unfolded_button_folded`), so this is only an optional strengthening: assert the 当前立体 readout contains 「圆锥 (cone)」. Not a regression.

### Observations (not findings)

- The raw `unfold` progress is linear and `ease` is applied in `fold_amount()` before rendering, so the visual animation is eased and reuses the pre-existing render path as specified. The percentage readout reflects linear progress; that is consistent with the spec's "unfold 0..1" wording.
- The generic side-panel `ScrollArea` in `crates/sci-app/src/simulation.rs:110` is app chrome shared by all sims; shape_nets no longer contributes any parameter/slider, so the per-sim unfold scroll bar is gone as requested.
- `format!`/clippy/fmt are clean; no unrelated source changes were introduced by this task.
