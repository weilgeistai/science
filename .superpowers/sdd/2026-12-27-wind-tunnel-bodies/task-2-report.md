# Task 2 Report: 几何辅助库（放样 / NACA 翼型 / 物理凸块解耦 / 球极盖修复）

**Status:** DONE

## Files changed
- `/Users/weltgeist.ai/dev/yzak_adventure/science/crates/sci-sims/src/flow/bodies.rs` (only source file touched)

## Helper signatures (implemented)
```rust
const LOFT_SEGMENTS: usize = 16;
pub(crate) struct LoftSection { pub x: f32, pub half_w: f32, pub half_h: f32, pub z_center: f32 }
fn loft_ring(section: &LoftSection) -> Vec<Vec3>;
fn quad_is_coplanar(a: Vec3, b: Vec3, c: Vec3, d: Vec3) -> bool;
fn loft_x(sections: &[LoftSection]) -> PartFaces;
fn naca4_loop(thickness: f32, camber: f32, camber_pos: f32, n: usize) -> Vec<(f32, f32)>;
pub(crate) struct AirfoilStation { pub x_le: f32, pub y: f32, pub z: f32, pub chord: f32 }
fn wing_from_airfoil(loop_: &[(f32, f32)], root: AirfoilStation, tip: AirfoilStation) -> PartFaces;
fn compound_with_physics(
    render_parts: Vec<PartFaces>,
    physics_blocks: Vec<PartFaces>,
) -> (Vec<Vec<Vec3>>, Vec<PartPlanes>);
```
All signatures/constants/field names match the brief verbatim. `compound_parts` now delegates to `compound_with_physics(parts.clone(), parts)`.
`prism_faces` call `16 → 24`, `cone_faces` call `12 → 24`, `sphere_mesh` call `(3.0, 14, 6) → (3.0, 24, 10)`; geometry dimensions/SDF semantics unchanged (cylinder r3 len8, cone −4.5..3.0 r3, sphere exact r3 SDF).

## Decisions on non-pinned details
1. **`loft_x` rings & faces**: ring `i` at `phi = i/16 * TAU` maps to `(x, half_w·cos φ, z_center + half_h·sin φ)` (matches `cylinder_x_at` convention). For each pair of adjacent rings, quad order `[a_i, a_j, b_j, b_i]`; `quad_is_coplanar` takes the plane of the first three vertices and checks the 4th vertex distance `< 1e-4` (first three degenerate → treat as non-coplanar → split `[a_i, a_j, b_j]` + `[a_i, b_j, b_i]`). Homothetic/paraffin-section rings yield coplanar convex trapezoid quads, twisted sections yield triangles. Caps: first ring reversed, last ring as-is (outward normals if sections ascend in x). Empty slice returns empty faces.
2. **`naca4_loop`**: standard NACA 4-digit thickness formula with **closed trailing-edge** coefficient `-0.1036` (instead of `-0.1015`) so TE is exactly `(1, 0)` and the loop closes cleanly; cosine spacing `x = 0.5·(1 − cos(π i / n))` for `i = 0..=n` (n panels per surface → n+1 samples each). Shared LE/TE vertices counted once → `2n` points (n=12 → 24). Loop order: TE (lower/upper shared) → upper interior → LE → lower interior → wraps back to TE; CCW in local `(x, y)`, adjacent points including the wrap are distinct. Camber line is standard NACA 4-digit piecewise quadratic (front `< p`, rear `≥ p`); camber 0 or `camber_pos` outside `(0, 1)` → zero camber. `n` clamped to at least 2 to avoid degenerate loops / division by zero. Note: for the brief's `naca4_loop(0.12, 0.0, 0.4, 12)`, max |y| = 0.05941 (within 0.06±0.005).
3. **`wing_from_airfoil`**: local airfoil `x` maps to world `x_le + ax·chord` (LE at `x_le`, TE at `x_le + chord`); local thickness `y` maps along the span-perpendicular direction in the y–z plane `(ty, tz)` with `(ty, tz) = (-dz/span, dy/span)` flipped so `tz ≥ 0` — horizontal wings always thicken toward +z (so left wings built with `y_tip < 0` keep positive camber up); zero span falls back to +z. Position `= (x_le + ax·chord, y + ay·chord·ty, z + ay·chord·tz)`. Skin: for each loop edge `i→j`, two triangles `[r_i, t_i, t_j]` and `[r_i, t_j, r_j]`; end caps: root loop as-is, tip loop reversed.
4. **`compound_with_physics`**: `faces` = flattened `render_parts`; `planes` = `convex_planes_from_faces(block)` for each `physics_blocks` entry. Physics planes are computed only from `physics_blocks` (render geometry never contributes to SDF).
5. **`sphere_mesh`**: interior latitude rings are `j = 1..=lats-1`; quads only between consecutive interior rings (`lats-2` bands); south/north caps are `lons` triangles each using a single pole vertex (`(0, ±radius, 0)`) plus two adjacent ring-1/ring-(lats-1) points. `sphere_mesh(3.0, 24, 10)` has 8×24 quads + 2×24 triangles = 240 faces (all non-degenerate). Old code's pole rings collapsed onto the pole and produced duplicate-vertex cap polygons and degenerate last-band quads; removed.
6. **Dead-code attributes**: the loft/airfoil helpers are only called by the new tests in this task (Tasks 4–9 will call them from `profiles()`), so `LOFT_SEGMENTS`, `LoftSection`, `loft_ring`, `quad_is_coplanar`, `loft_x`, `naca4_loop`, `AirfoilStation`, `wing_from_airfoil` carry `#[allow(dead_code)]` with a short comment noting they are for subsequent tasks. `compound_with_physics` is live via `compound_parts` and has no allow.
7. Extra test helpers `newell` / `assert_planar_convex` added in `tests`; pinned tests include a few extra guards on top of the brief's list (loft test asserts both quads and triangles appear for the chosen sections; NACA test asserts loop starts at TE; sphere test uses pairwise distance > 1e-4 for duplicate vertices).

## RED → GREEN evidence
- **RED** (5 pinned tests + helpers added first, before any implementation):
  `cargo test -p sci-sims bodies` → compile failure, 10 errors:
  `E0422` `LoftSection` not found (3×), `AirfoilStation` not found (2×), `E0425` `loft_x`, `naca4_loop` (2×), `wing_from_airfoil`, `compound_with_physics` not found; `could not compile sci-sims (lib test) due to 10 previous errors`.
- **First implementation pass**: compiled and all 5 new tests passed; clippy flagged one `clippy::needless_range_loop` in `naca4_loop` (`for i in 1..n { loop_.push(lower[i]); }`), fixed by iterating slices; rustfmt reformatted two spots.
- **GREEN** (`cargo test -p sci-sims bodies` after implementation):
  ```
  running 17 tests
  test flow::bodies::tests::loft_faces_are_planar_and_convex ... ok
  test flow::bodies::tests::naca4_loop_matches_thickness_and_is_closed ... ok
  test flow::bodies::tests::wing_from_airfoil_has_planar_triangles_and_taper ... ok
  test flow::bodies::tests::compound_with_physics_ignores_render_faces_for_sdf ... ok
  test flow::bodies::tests::sphere_mesh_polar_caps_have_no_degenerate_faces ... ok
  ... (existing bodies tests incl. profiles_cover_solids_and_vehicles, frontal_width_matches_geometry all ok)
  test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 292 filtered out
  ```
  (`bodies` filter also matches 2 flow tests containing "bodies" in their names; all 17 pass.)

## Test counts
- `cargo test -p sci-sims flow`: **38 passed, 0 failed** (Task 1 was 33; +5 new pinned tests).
- `cargo test --workspace`: **414 passed, 0 failed** — sci-app 39 / sci-core 17 / sci-sims 309 / sci-viz 49.
  - Ledger baseline 405 → Task 1 added 3 → 408 (+1 concurrent `biology/mitosis.rs` test observed in Task 1 → 409) → Task 2 adds 5 → 414 (sims 304 → 309). Matches.

## Verification outputs (final state)
- `cargo fmt --all -- --check` — exit 0 (`FMT_OK`)
- `cargo clippy -p sci-sims --all-targets -- -D warnings` — exit 0, `Finished` no warnings
- `cargo clippy --workspace --all-targets -- -D warnings` — exit 0, `Finished` no warnings
- `cargo test -p sci-sims flow` — `test result: ok. 38 passed; 0 failed; 0 ignored; 0 measured; 271 filtered out`
- `cargo test --workspace` — all suites green (39/17/309/49 passed, 0 failed)
- Sanity checks (Python, `~/dev/env/bin/python`): sphere 24×10 quads planar deviation < 1e-14 and convex; NACA 2412 (`0.12, 0.02, 0.4, 10`, planned for airliner wings) and NACA 0006 loops planar/convex caps.

## Deviations / notes
1. No signature/value deviations from the brief. All 5 pinned tests are present with the exact names from the brief.
2. `sphere_mesh` face count increases as intended: 24×10 sphere now emits 240 faces (was 14×6 with degenerate caps); cylinder 26 faces (was 18), cone 25 faces (was 13). Running total for the 7 simple solids = 314 faces; still well within the per-body 420 / total 3200 budgets before Tasks 4–9 rebuild vehicles.
3. `naca4_loop` uses the closed-TE `-0.1036` thickness coefficient and `n.max(2)` guard; `wing_from_airfoil` thickness direction is span-perpendicular with `+z` preference (decision details above). Neither is pinned by the brief; documented for Tasks 4–9 authors.
4. No changes to `flow/mod.rs`, `biology/mitosis.rs`, README, or other crates. Did not edit `progress.md`.
5. Workspace `cargo test` took ~118 s for sci-sims (all green); no failures observed outside flow/bodies.
