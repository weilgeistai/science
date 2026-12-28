# Task 1 Report: 平台画布指针射线契约（sci-core + sci-viz）

**Status:** DONE_WITH_CONCERNS (implementation/test complete; `cargo fmt --all -- --check` still reports pre-existing/concurrent formatting diffs in `crates/sci-viz/src/scene.rs`, which was out of scope and not touched)

## Files changed

- `crates/sci-core/src/sim.rs`
  - Added `PointerPhase { Press, Drag, Release }` (`Debug, Clone, Copy, PartialEq, Eq`).
  - Added `Simulation::scene_pointer(&mut self, _phase: PointerPhase, _ray_origin: Vec3, _ray_dir: Vec3) {}` default no-op.
- `crates/sci-core/src/lib.rs`
  - Re-exported `PointerPhase` from the crate root (`pub use sim::{CameraPreset, PointerPhase, Simulation};`).
- `crates/sci-viz/src/camera.rs`
  - Added `Camera3D::ray(&self, pos: Pos2, viewport: Rect) -> Option<(Vec3, Vec3)>`:
    - Guards invalid camera (`is_valid`), non-finite `pos`, non-finite/zero-size viewport, and `!viewport.contains(pos)` (edges inclusive) → `None`.
    - `origin = eye`, `dir = normalize(forward*focal + right*(pos.x-cx) - up*(pos.y-cy))`, matching `project`'s focal (`height*0.5 / tan(fov_y*0.5)`).
    - Guard for non-finite eye/dir and degenerate normalized direction.
  - Added pinned tests `camera_ray_is_inverse_of_project` and `camera_ray_rejects_degenerate_input`.
- `crates/sci-viz/src/scene_view.rs`
  - Added `CanvasPointer { phase: PointerPhase, pos: Pos2, rect: Rect }` (`Debug, Clone, Copy, PartialEq`).
  - Added `SceneInput::pointer: Option<CanvasPointer>` (default `None`).
  - Added private `Scene3DView::pointer_active: bool` to track an armed non-Shift primary press across frames.
  - `Scene3DView::show()` collects primary-button pointer contact:
    - Press: `pointer.primary_pressed()` with `!modifiers.shift` and `response.interact_pointer_pos()` inside `rect` → `Press`, arms gesture.
    - Drag: while armed and `pointer.primary_down()` → `Drag` at `interact_pointer_pos().or(latest_pos)`.
    - Release: while armed and `pointer.primary_released()` (or button no longer down, covering same-frame press+release / missed release) → `Release`, disarms.
    - Shift+primary, secondary and middle drags do not arm or emit `pointer`; existing `drag`/`orbit`/`zoom`/`reset` logic untouched.
  - Added pinned test `scene_input_reports_primary_pointer_phases` (driven via `egui::Context::run_ui`, `CentralPanel::no_frame`, pointer events, `ModifiersChanged`, and a `MouseWheel` event).
  - Updated doc comments on `Scene3DView`.

No changes to `scene.rs`, `acoustics`, `flow`, `geometry`, `sci-app`, or `progress.md`.

## TDD evidence

### RED (tests written first, before implementation)

`cargo test -p sci-viz --no-run` failed to compile with 25 errors, including:

- `E0599`: no method `ray` on `Camera3D` (`camera_ray_is_inverse_of_project`, `camera_ray_rejects_degenerate_input`).
- `E0432`: unresolved import `sci_core::PointerPhase`.
- `E0609`: no field `pointer` on `SceneInput` (`available fields are: drag, orbit, zoom, reset`).

### GREEN

```
cargo test -p sci-viz camera_ray
running 2 tests
test camera::tests::camera_ray_is_inverse_of_project ... ok
test camera::tests::camera_ray_rejects_degenerate_input ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 54 filtered out

cargo test -p sci-viz scene_input_reports_primary_pointer_phases
running 1 test
test scene_view::tests::scene_input_reports_primary_pointer_phases ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 55 filtered out
```

## Test counts

- `sci-core`: 17 passed, 0 failed (unchanged; 0 new tests in this crate).
- `sci-viz`: 56 passed, 0 failed (was 53; +3 new pinned tests).
- Doc-tests: 0 in both crates.

## Verification outputs

- `cargo fmt --all -- --check`: fails only on `crates/sci-viz/src/scene.rs:1526` and `:1535` (pre-existing/concurrent edits by another agent; not touched). All four files in this task's scope are rustfmt-clean after running `rustfmt --edition 2024` on `camera.rs` and `scene_view.rs` only.
- `cargo clippy -p sci-core -p sci-viz --all-targets -- -D warnings`: clean (`Finished dev profile`).
- `cargo test -p sci-core`: `test result: ok. 17 passed; 0 failed`.
- `cargo test -p sci-viz`: `test result: ok. 56 passed; 0 failed`.

## Deviations / notes

- Added the private `pointer_active` flag (not named in the brief) so a Shift+primary press/release or right/middle drag can never emit a stray `Release`/`Drag` without a `Press`; and so a press+release collapsed into one frame still closes the gesture on the next frame.
- `CanvasPointer` is defined in `sci_viz::scene_view` per the listed scope (`crates/sci-viz/src/lib.rs` was not in scope, so it is not re-exported at the `sci_viz` root). Task 3 only needs `input.pointer` fields and `camera.ray(p.pos, p.rect)`, so no root re-export is required; if later tasks want `sci_viz::CanvasPointer`, add `CanvasPointer` to the existing `pub use scene_view::{...}` line.
- Existing `Scene3DView` double-click camera reset behavior is unchanged; note that a fast double primary click on a canvas model will therefore both emit Press/Release twice and reset the camera (pre-existing platform behavior).
