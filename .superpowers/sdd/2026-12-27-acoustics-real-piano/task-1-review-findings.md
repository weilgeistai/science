# Task 1 Review Findings — 平台画布指针射线契约（sci-core + sci-viz）

Reviewer: independent fresh review (read-only; no source files modified)
Date: 2026-12-27
Scope: `.superpowers/sdd/2026-12-27-acoustics-real-piano/task-1-brief.md` vs implementation in
`crates/sci-core/src/sim.rs`, `crates/sci-core/src/lib.rs`,
`crates/sci-viz/src/camera.rs`, `crates/sci-viz/src/scene_view.rs`.

## Verdicts

- **Spec compliance: ✅** — all pinned interfaces, formulas, guards, widget semantics, and the 3 pinned tests are present and match the brief.
- **Quality: Approved** — clean, minimal, well-commented, no blocking defects. Two low-severity edge-state notes and one downstream integration risk (for Task 3, not a Task 1 defect) are listed below.

## Verified against the brief

| Brief item | Evidence | Result |
|---|---|---|
| `PointerPhase { Press, Drag, Release }` (`Debug, Clone, Copy, PartialEq, Eq`) | `crates/sci-core/src/sim.rs:24-33` | ✅ |
| `Simulation::scene_pointer(&mut self, _phase, _ray_origin, _ray_dir)` default no-op | `crates/sci-core/src/sim.rs:67-73` | ✅ |
| Root re-export `sci_core::PointerPhase` | `crates/sci-core/src/lib.rs:43` | ✅ |
| `CanvasPointer { phase, pos, rect }` (`Debug, Clone, Copy, PartialEq`) | `crates/sci-viz/src/scene_view.rs:10-19` | ✅ |
| `SceneInput.pointer: Option<CanvasPointer>`; existing fields unchanged (`drag`, `orbit`, `zoom`, `reset`) | `crates/sci-viz/src/scene_view.rs:21-35` | ✅ |
| `Camera3D::ray(pos, rect) -> Option<(Vec3, Vec3)>`, origin = eye, dir = `normalize(forward*focal + right*(pos.x−cx) − up*(pos.y−cy))` | `crates/sci-viz/src/camera.rs:288-311`; focal identical to `project` (`camera.rs:261`, `camera.rs:300`) | ✅ |
| `ray` guards: invalid camera, non-finite/zero/negative rect, `pos` outside rect (edges inclusive) → `None`; unit dir; finite eye/dir | `camera.rs:201-210` (`is_valid`), `camera.rs:289-303`, `camera.rs:307-309`; egui `Rect::contains` is inclusive (`emath-0.38.1/src/rect.rs:274-276`) | ✅ |
| `show()` press/drag/release capture, primary non-Shift only; Shift/secondary/middle orbit never produces pointer; existing orbit/zoom/reset/drag blocks untouched | `scene_view.rs:77-130` (new block), `scene_view.rs:132-154` (unchanged existing blocks) | ✅ (normal gestures; see Low-1 for a residual edge) |
| Position source: `interact_pointer_pos()` follows pointer during drag, fallback `latest_pos()` for release/cleanup | `scene_view.rs:89`, `scene_view.rs:100`; egui `Response::interact_pointer_pos` docs/impl (`response.rs:620-635`) confirm it tracks the moving pointer during a drag | ✅ |
| 3 pinned tests, non-vacuous | `camera.rs:463-512` (`camera_ray_is_inverse_of_project`), `camera.rs:515-599` (`camera_ray_rejects_degenerate_input`), `scene_view.rs:205-368` (`scene_input_reports_primary_pointer_phases`) | ✅ |
| No root re-export of `CanvasPointer` | `sci-viz/src/lib.rs:39` only `Scene3DView, SceneInput`; type is public at `sci_viz::scene_view::CanvasPointer` | ✅ brief listed it under `scene_view`; nit below |

### `ray` ↔ `project` inverse check (independent)

- Algebraic: `project` gives `(pos.x−cx) = focal·(rel·right)/depth`, `(pos.y−cy) = −focal·(rel·up)/depth`. Substituting into the ray expression gives `dir = (focal/depth)·rel`, normalized, so `origin + dir·|hit−eye| = hit`; `project(ray(screen))` returns `screen` exactly. The sign of the `up` term and the height-based focal match `project` (`camera.rs:257-269`).
- Numeric replication of both formulas in Python over 500 random valid cameras × 20 random screen points in 800×600 (both constant-distance hits and hits built at a prescribed forward depth): worst round-trip error **1.26e-10 px**; unit-direction and origin=eye held.
- Pinned test covers 4 cameras (default, yaw=0/pitch=0, yaw=-1.3/pitch=0.7, yaw=2.4/pitch=-1.1) × 6 screen points (center, all 4 corners, 2 asymmetric interior points); the asymmetric y-offset point `(cx+120, cy−90)` would catch an `up`-sign or focal-width bug, so the test is non-vacuous. Degenerate test covers zero width, zero height, `inf`, `NaN` rects, 7 invalid camera variants, 4 outside points, and all 4 corners as inclusive edges — non-vacuous.
- `scene_view` test asserts: hover → `None`; press → `Press` at press pos with rect, zero drag/orbit; drag → `Drag` at moved pos, same rect, `drag == delta` (existing direct-manipulation intact), zero orbit; release → `Release` at release pos; next frame → `None`; wheel → zoom changed and `pointer == None`; Shift+primary drag → no pointer, `drag == 0`, `orbit == delta`, camera yaw/pitch changed; secondary drag → no pointer, orbit delta, camera changed. Non-vacuous.

### `pointer_active` state analysis (reviewer questions)

- Normal press→drag→release and press→release across frames: armed on press, disarmed on release; post-release frame emits `None` (asserted by test).
- Drag/Release outside the widget rect: egui keeps `is_pointer_button_down_on`/`drag_stopped` true for the pressed widget so `interact_pointer_pos()` returns the release point; `CanvasPointer.pos` may legitimately be outside `rect` (drag-out). `Camera3D::ray` then returns `None` — see Integration note.
- Overlapping widgets/insets: `interact_pointer_pos()` is only `Some` when this response is the interaction target (`context.rs:1841-1861`), so a press captured by an inset or sidebar widget cannot arm/emit `Press`; the extra `.filter(rect.contains)` is a safe belt-and-braces check.
- Widget temporarily not shown / lost release: on next `show()`, `pointer_active` is still true; if button is up (`!primary_down`, `!primary_released`) the code falls into the cleanup branch (`scene_view.rs:118-129`) and emits `Release`, so the flag does not stay stuck.

## Findings by severity

### Medium — Integration risk for Task 3 (NOT a Task 1 defect; no Task 1 change required)

**Release/Drag outside `rect` are emitted by Task 1 but `Camera3D::ray` returns `None`, and Task 3's planned wiring would drop the Release.**

- Evidence: `scene_view.rs:99-128` emits `Drag`/`Release` at `interact_pointer_pos().or(latest_pos)` even when that position is outside `rect` (normal drag-out-then-release-outside). `camera.rs:295` rejects `pos` outside `viewport` → `None`. Task 3 brief (`task-3-brief.md:18`) prescribes:
  `if let Some((origin, dir)) = camera.ray(p.pos, p.rect) { sim.scene_pointer(p.phase, origin, dir); }`
- Consequence: press a piano key, drag the pointer off the canvas, release outside → the final `Release` has `pos` outside `rect` → `ray` is `None` → `scene_pointer(Release, …)` is never called → the manually held key can stay lit/sounding until the next canvas press replaces it.
- This is the contract the brief itself pins (ray rejects outside-rect; Release carries release pos), so Task 1 is compliant. Recommendation for Task 3: when `ray` returns `None`, still notify the model — e.g. clamp `p.pos` into `p.rect` before `ray`, or call `scene_pointer(p.phase, eye, forward)` (a ray guaranteed to miss the keys) so Task 2's "Drag misses key / Release → release held key" rule runs. Also note that `Drag` is emitted every frame while held, so Task 2's handler must be idempotent on unchanged rays.

### Low-1 — Residual stale `pointer_active` path can emit a pointer for a Shift press or an outside-canvas press

- Evidence: `scene_view.rs:87-99`:
  ```rust
  if primary_pressed && !shift {
      if let Some(pos) = response.interact_pointer_pos().filter(|pos| rect.contains(*pos)) { ... }
  } else if self.pointer_active { ... }
  ```
- Two edge paths, both requiring `pointer_active == true` on entry to a new `primary_pressed` frame (i.e. after a same-frame press+release that left the flag armed, or a missed/lost release):
  1. `Shift` + primary press: the first branch is false (`!shift`), so the `else if self.pointer_active` branch runs and emits `Drag` (and later `Release`) for the Shift gesture — a pointer event for Shift+primary, against the "Shift drag never produces pointer" rule.
  2. New non-Shift primary press outside `rect` (e.g. on the sidebar): the first branch is taken, the inner `if` fails, but `pointer_active` is not cleared; the following frame(s) with button down emit `Drag` at `latest_pos` (sidebar position) with `rect` = canvas.
- Why Low: with this app's continuous repaint (`sci-app/src/app.rs:139` `request_repaint()` every frame) a same-frame collapse is closed by the immediately following frame, so a new press would have to arrive in exactly that next frame; and an outside-canvas `Drag`/`Release` yields `ray == None` (see Medium note), so Task 3/2 would typically ignore it. Still, a cleaner structure would be to branch on `primary_pressed` first and only enter the armed-gesture block when no new press arrived, e.g. disarm on any outside press (emitting `Release` for the pending gesture) and ignore fresh presses while a gesture is active. Not blocking.

### Low-2 — Same-frame press+release is handled by deferring `Release` to the next frame; not covered by the pinned test

- Evidence: `scene_view.rs:87-98` emits `Press` and leaves `pointer_active = true` even if `primary_released()` is also true that frame; `scene_view.rs:118-129` emits `Release` on the next `show()` when neither `primary_pressed` nor `primary_down` holds. The pinned test (`scene_view.rs:205-368`) always separates press / move / release into three frames and never exercises the collapsed case.
- Assessment: correct for this app (continuous repaint guarantees the next frame; verified by reading `scene_view.rs` + egui `primary_down()` excludes buttons released this frame, `input_state/mod.rs:1589-1592`). Caveat for non-repainting consumers: if no next frame runs, the deferred `Release` is never delivered; if a new primary press arrives on that next frame, the pending `Release` is dropped and replaced by a fresh `Press` (safe only because Task 2's Press handler replaces any previously held key). Worth a small unit test if cheap; not required by the brief's pinned test list.

### Low-3 — Shift pressed mid-gesture keeps emitting `Drag` while the camera also orbits

- Evidence: `scene_view.rs:99-117` (armed branch ignores current `shift`) and `scene_view.rs:136-146` (`orbit_mode` checks `modifiers.shift` on every dragged frame).
- Scenario: press on a key without Shift (arms gesture), then hold Shift while moving → pointer emits `Drag` (Task 2 may switch keys) and the camera orbits simultaneously. The gesture did start as non-Shift primary, so this is arguably intended; noting for completeness. Not blocking.

### Nits (no action needed)

- `CanvasPointer` is public at `sci_viz::scene_view::CanvasPointer` but not re-exported from `sci-viz/src/lib.rs:39`; the brief places it in `scene_view`, and Task 3 only reads `input.pointer` fields, so no re-export is needed. Add it to the existing `pub use scene_view::{...}` line if a later task wants a short path.
- Pinned test covers Shift+primary and secondary drag but not middle-button drag; middle goes through the same pre-existing `dragged_by(PointerButton::Middle)` orbit branch (`scene_view.rs:138-140`) and never sets `primary_pressed`, so it cannot arm the pointer.
- Double-click camera reset still fires on fast double primary clicks (pre-existing platform behavior, `scene_view.rs:132-135`). For acoustics this only restores the initial view and calls `reset_interaction()` (default no-op); the report already flags it.

## Command outputs (run by reviewer)

```
$ cargo test -p sci-core
test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out

$ cargo test -p sci-viz camera
running 12 tests
test camera::tests::camera_ray_is_inverse_of_project ... ok
test camera::tests::camera_ray_rejects_degenerate_input ... ok
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 44 filtered out

$ cargo test -p sci-viz scene_view
running 1 test
test scene_view::tests::scene_input_reports_primary_pointer_phases ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 55 filtered out

$ cargo test -p sci-viz
test result: ok. 56 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out

$ cargo clippy -p sci-core -p sci-viz --all-targets -- -D warnings
Finished `dev` profile  (no warnings)

$ cargo fmt --all -- --check
(exit 0, no output)   # earlier scene.rs concern from the report is resolved; scene.rs is now clean

$ rustfmt --check --edition 2024 crates/sci-core/src/sim.rs crates/sci-core/src/lib.rs crates/sci-viz/src/camera.rs crates/sci-viz/src/scene_view.rs
(exit 0)

$ cargo test --workspace
sci-app:  39 passed; 0 failed
sci-core: 17 passed; 0 failed
sci-sims: 316 passed; 0 failed
sci-viz:  56 passed; 0 failed
```

## Summary

Task 1 implements the brief exactly: types/signatures/exports match, `Camera3D::ray` is the exact inverse of `project` with correct guards and unit direction, `Scene3DView::show` collects primary non-Shift Press/Drag/Release without disturbing existing drag/orbit/zoom/reset behavior, and the 3 pinned tests are present and meaningful. No blocking issues; only edge-state notes and a Task 3 wiring caveat about out-of-rect Release.
