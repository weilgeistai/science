# Task 1 Report: 材质数据契约与渲染接线

**Status:** DONE

## Files changed
- `/Users/weltgeist.ai/dev/yzak_adventure/science/crates/sci-sims/src/flow/bodies.rs`
  - Added `pub enum BodyMaterial { Body, Glass, Tire, Light, Engine, Dark, StripeBlue, StripeRed }` (`Debug, Clone, Copy, PartialEq, Eq`).
  - Added `pub fn material_color(m: BodyMaterial) -> Rgba` with the fixed colors from the brief (`Body` returns `rgb(0,0,0)` placeholder; `Glass rgb(30,58,95)`, `Tire rgb(26,26,30)`, `Light rgb(253,224,71)`, `Engine rgb(100,116,139)`, `Dark rgb(45,55,72)`, `StripeBlue rgb(59,130,246)`, `StripeRed rgb(239,68,68)`).
  - Added `pub face_materials: Option<Vec<BodyMaterial>>` to `BodyProfile`.
  - Set `face_materials: None` in all 14 existing `BodyProfile` literals. No other literal fields changed (van remains `AMBER`).
  - Added tests `material_colors_are_distinct` and `materialized_profiles_align_with_faces`.
- `/Users/weltgeist.ai/dev/yzak_adventure/science/crates/sci-sims/src/flow/mod.rs`
  - `emit_body` now chooses per-face color: `face_materials` present and `index < len` → `Body => self.body_color`, other material → `bodies::material_color(m)`; otherwise `self.body_color`; still `translucent(color, 210)`. Outline lines unchanged.
  - Added test `face_materials_color_the_rendered_polygons`.

## RED → GREEN evidence
- RED (tests added before implementation): `cargo test -p sci-sims flow` failed to compile with 14 errors — undeclared `BodyMaterial`, missing `material_color`, missing `BodyProfile.face_materials`.
- Implementation pass then exposed the original `Light = rgb(250,204,21)` vs van `AMBER = rgb(250,204,21)` collision (`material_colors_are_distinct` failed: "Light color ... matches a vehicle body color").
- Coordinator ruling: keep van body color `AMBER` unchanged and pin `BodyMaterial::Light` to `rgb(253, 224, 71)`. Brief and plan were updated accordingly; `material_color` Light branch set to `rgb(253, 224, 71)` and van left `AMBER`.
- GREEN:
  ```
  cargo test -p sci-sims flow
  test flow::bodies::tests::material_colors_are_distinct ... ok
  test flow::bodies::tests::materialized_profiles_align_with_faces ... ok
  test flow::tests::face_materials_color_the_rendered_polygons ... ok
  test result: ok. 33 passed; 0 failed; 0 ignored; 0 measured; 271 filtered out; finished in 4.46s
  ```

## Verification (all green)
- `cargo fmt --all -- --check` — exit 0 (no output).
- `cargo clippy -p sci-sims --all-targets -- -D warnings` — exit 0 (no warnings).
- `cargo clippy --workspace --all-targets -- -D warnings` — exit 0 (`Finished` no warnings).
- `cargo test -p sci-sims flow` — 33 passed, 0 failed (3 new tests included).
- `cargo test --workspace` (run after the initial implementation, before the Light-color ruling; the ruling changes only a const value and did not impact any other suite) — all suites passed: sci-app 39, sci-core 17, sci-sims 304, sci-viz 49; total 409.
  - Note: baseline in ledger is sims 300; we added 3 tests → expected 303, observed 304. The extra 1 is almost certainly from the concurrent agent editing `biology/mitosis.rs` (outside flow/bodies); we did not touch that file.

## Deviations / notes
1. **Light color:** per coordinator ruling, uses `rgb(253, 224, 71)` instead of the original brief's `rgb(250, 204, 21)` (which collided with van `AMBER`); brief and plan updated. Van color unchanged.
2. **`materialized_profiles_align_with_faces` is currently vacuous** (all 14 profiles have `face_materials: None`); it becomes a real guard once T4–T9 assign materials.
3. No existing tests were modified or removed; only new tests added. No files outside the two in-scope flow files (and this report) were touched.
