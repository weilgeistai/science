# Task report — 立体展开图：去掉展开程度滑块，改成按钮一键展开

Spec: `docs/superpowers/specs/2026-12-27-shape-net-unfold-button-design.md`
Status: DONE_WITH_CONCERNS (workspace-wide `cargo test --workspace` is red only in another agent's in-flight `sci-viz` test refactor; all affected crates pass)

## Files changed

- `crates/sci-sims/src/geometry/mod.rs`
- `crates/sci-app/src/simulation.rs` (shape_nets headless test only)
- `.superpowers/sdd/2026-12-27-shape-net-unfold-button/task-report.md` (this report)

`progress.md`, `EDGE_WIDTH = 0.065`, other sims, `sci-viz`, `sci-core`, README untouched.

## Implementation

- `ParamSet` is now empty (`ParamSet::default()`), so no `unfold` slider / scroll bar is rendered.
- Removed auto-demo loop and its action button; `ACTIONS` has 8 entries: 7 solids + `unfold_toggle` last.
  - `id`: `"unfold_toggle"` (`ACTION_UNFOLD`)
  - `label`: `展开 / 折叠 (unfold / fold)`
  - `description`: `按一下把立体沿棱展开摊平，再按一下折回立体`
- State: `unfold: f32` (0..1), `unfold_target: f32` (0 or 1); initial and `reset` state = folded (0 / 0).
- `trigger_action("unfold_toggle")` flips target 0↔1 (also mid-animation).
- `step(dt)` advances `unfold` linearly toward target by `dt / UNFOLD_SECONDS` (`UNFOLD_SECONDS = 1.5`), clamped to target — deterministic, no overshoot, full 0↔1 in 1.5 s; existing `ease()` in `fold_amount()` still gives the rendered ease.
- Switching solids resets `unfold = 0`, `unfold_target = 0`, rebuilds model (stays folded).
- Readouts: kept 「当前立体」, 「展开程度 (unfold)」, 「面的形状」; replaced 「演示模式 (mode)」 with 「展开状态 (state)」 using the chosen mapping:
  - target 1 & unfold≥1 → `已展开`
  - target 0 & unfold≤0 → `折叠`
  - target 1 & unfold<1 → `展开中`
  - target 0 & unfold>0 → `折叠中`
- `METADATA.summary` / `hint` rewritten to remove slider & auto-demo wording and mention clicking 「展开 / 折叠」; `note` unchanged.
- Module doc comment updated (no auto demo / slider references).

## Deleted dead code

- `const PARAM_UNFOLD`
- `const ACTION_AUTO`
- `const CYCLE_LEN`
- `fn auto_unfold`
- `NetSim.cycle_time`
- `NetSim.auto`
- `NetSim.last_synced`
- `params.set` slider-sync logic in `step`/`reset`/`trigger_action`
- `ParamSpec` import (unused after empty `ParamSet`)
- 「演示模式 (mode)」 readout and auto action entry

## Tests

New pinned tests in `crates/sci-sims/src/geometry/mod.rs`:

- `unfold_slider_param_is_gone` — `param_set().specs().is_empty()`, and `param_set_mut().set("unfold", 0.5)` returns `UnknownParam`.
- `unfold_button_toggles_with_smooth_animation` — initial `unfold == 0`; 8 actions, last is `unfold_toggle`, no `auto`; label/description exact; press → 「展开中」, 0.75 s monotonic partial (no frame jump), by 1.5 s reaches 1.0 with `展开图 (net)` label, readout 100 % / 「已展开」; press again → 「折叠中」, monotonic back to 0 by 1.5 s, label gone, 「折叠」; unknown id → `UnknownAction`.
- `switching_solid_keeps_unfolded_button_folded` — unfold to 1 (`已展开`), switch to cone → `unfold == 0`, 0 %, `折叠`, stays folded while stepping.

Updated existing tests (no weakening):

- `metadata_declares_math_geometry_sim` — 8 actions, empty params, summary/hint have no 「滑块」/「自动演示」 and do contain 「展开 / 折叠」.
- `initial_state_is_folded_cube` (renamed from `initial_state_is_folded_cube_with_auto_demo_on`) — `unfold == 0`, readout 「折叠」.
- `auto_demo_folds_and_unfolds_and_loops` and `slider_moves_unfold_and_disables_auto` — removed (features deleted; covered by the new toggle tests).
- `actions_switch_solids_and_unknown_action_errs` (renamed from `actions_switch_solids_and_toggle_auto`) — solids switch + reset unfolded, unknown action errs.
- `sphere_folds_back_onto_a_real_sphere_and_flattens_into_gores` — now drives unfold via button + `run(1.6)`, checks `unfold == 1.0`.
- `edge_outlines_are_thin` — folded vs button-unfolded states instead of param writes; still asserts EDGE_WIDTH ≤ 0.1.
- `reset_restores_folded_cube_and_is_deterministic` — deterministic unfold transition, reset restores folded state, reset cancels in-flight unfold target, invalid dt ignored.
- `unfolding_cylinder_flattens_side_to_circumference_width` — button unfold/fold + `run(1.6)` instead of param writes.

`sci-app/src/simulation.rs`:

- `nets_screen_renders_headlessly_and_switches_solids` — asserts no param specs, switches to cone, presses `unfold_toggle`, advances 120 frames (2 s), asserts readout 「已展开」 and `展开图 (net)` label, then renders headlessly (removed `set("unfold", 0.5)`).

## RED → GREEN evidence

RED (tests added/updated first, old implementation):

```
test result: FAILED. 14 passed; 9 failed; 0 ignored; 0 measured; 293 filtered out
failures:
  edge_outlines_are_thin (UnknownAction("unfold_toggle"))
  initial_state_is_folded_cube ("<missing>" vs "折叠")
  metadata_declares_math_geometry_sim (param_set().specs().is_empty())
  reset_restores_folded_cube_and_is_deterministic (UnknownAction("unfold_toggle"))
  sphere_folds_back_onto_a_real_sphere_and_flattens_into_gores (UnknownAction)
  switching_solid_keeps_unfolded_button_folded (UnknownAction)
  unfold_button_toggles_with_smooth_animation (last action was "auto")
  unfold_slider_param_is_gone (param not removed)
  unfolding_cylinder_flattens_side_to_circumference_width (UnknownAction)
```

GREEN after implementation:

```
cargo test -p sci-sims geometry
test result: ok. 23 passed; 0 failed; 0 ignored; 0 measured; 293 filtered out; finished in 0.00s
```

## Verification

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | exit 0 (see concerns re: concurrent formatter) |
| `cargo clippy -p sci-sims --all-targets -- -D warnings` | Finished, no warnings |
| `cargo test -p sci-sims geometry` | 23 passed, 0 failed |
| `cargo test -p sci-app nets_screen` | 1 passed (`nets_screen_renders_headlessly_and_switches_solids`) |
| `cargo test -p sci-app` | 39 passed, 0 failed |
| `cargo test --workspace` | FAILS to compile `sci-viz` lib tests — outside scope (see concerns) |

## Deviations / concerns

1. `step()` no longer clamps `dt` to 0.05 before advancing `time`/animation (the clamp existed for the removed auto demo). This makes `unfold` honor the full `dt` so a 0↔1 transition is exactly 1.5 s of simulated time even with coarse `dt`, per the spec formula `unfold += sign * dt / 1.5`, clamped to target. `time` still ignores non-finite/non-positive dt.
2. `cargo fmt --all -- --check` initially reported diffs in our `geometry/mod.rs` plus another agent's wind-tunnel/F1 file; the working tree was reformatted externally while I was working (file-changed-on-disk notice), after which the check exits 0. No manual formatting changes beyond our own code remain by me.
3. `cargo test --workspace` currently fails in `crates/sci-viz/src/scene_view.rs` tests (`SceneInput.pointer` missing; earlier transient `sci_core::PointerPhase` / `Camera3D::ray`), apparently from another agent's in-flight `sci-viz`/`sci-core` refactor. Not touched by this task; `sci-sims` and `sci-app` suites pass.
