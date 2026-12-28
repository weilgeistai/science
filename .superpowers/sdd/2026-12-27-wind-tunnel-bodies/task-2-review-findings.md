# Task 2 Review Findings — 几何辅助库（放样 / NACA 翼型 / 物理凸块解耦 / 球极盖修复）

Reviewer: fresh independent reviewer (read-only; only this findings file written)
Date: 2026-12-27
Workspace: `/Users/weltgeist.ai/dev/yzak_adventure/science` (no git; no textual diff available from VCS)

## Verdicts

- **Spec compliance: ✅** — every Task 2 interface/constant/field name matches the brief verbatim; the 5 pinned tests exist with exact names, pass, and are non-vacuous (the sphere test genuinely rejects the old repeated-vertex pole cap; the physics-decoupling test genuinely rejects using render faces for SDF; the loft/NACA/wing tests reject the obvious wrong implementations); simple-solid dimensions/SDF semantics are unchanged; only `flow/bodies.rs` was modified for this task; all pre-existing tests are unmodified and green.
- **Quality: Approved** — minimal, surgical, readable change; fmt/clippy green; flow + bodies tests green; no blocking issues. Two non-blocking downstream caveats for T4–T9 (`loft_x` zero-radius end section; high-camber NACA cap convexity) and several minor test-strength/winding notes are listed below.

## Findings by severity

### Critical
None.

### Important
None blocking.

### Minor / downstream caveats (non-blocking, worth passing to T4–T9 implementers)

1. **`loft_x` emits degenerate/duplicate-vertex faces when an end section is a point (`half_w == 0 && half_h == 0`), which later tasks are likely to try for pointed noses/tails.**
   - Evidence: `crates/sci-sims/src/flow/bodies.rs:263-275` (`loft_ring` returns 16 coincident points when both radii are 0) and `bodies.rs:298-315` (`loft_x` always emits a 16-gon cap and tests coplanarity of `a_i, a_j, b_j`).
   - Repro (Python mirror of the exact code): sections `[(0, 0, 0, 0), (2, 0.8, 0.8, 0)]` (zero **start** section) → 34 faces, of which 17 have zero Newell normal (16 degenerate triangles `[a_i, a_j, b_j]` with `a_i == a_j`, plus a zero-area 16-gon start cap) and 17 have duplicate vertices. Sections `[(0, 0.8, 0.8, 0), (2, 0, 0, 0)]` (zero **end** section) → 18 faces: 16 quads `[a_i, a_j, P, P]` with a repeated tip vertex and 1 zero-area 16-gon cap (17 faces with duplicate vertices). A tiny non-zero tip (`0.02`) is clean: 18 faces (16 coplanar quads + 2 caps), no degenerate/duplicate faces.
   - Why it matters: T5 says「尾锥尖」, T4 says「鼻锥细」, T6 says「尖锥圆滑过渡」, T9 says「整流罩圆锥」— all naturally invite a `{ half_w: 0.0, half_h: 0.0 }` section. Consequences: (a) violates the plan's "every render face is a planar convex polygon or triangle" spirit; (b) burns up to 17 extra faces per pointed end against the 420-face vehicle budget (F1 is already tight: a 6-section non-homothetic loft is up to `5×16×2 + 2 = 162` faces, plus `4×26 = 104` wheel faces); (c) existing `vehicle_profiles_are_built_from_convex_planar_blocks` would **not** catch it (the `normalized_or((0,0,1))` fallback yields deviation 0 for coincident points), and the renderer degrades gracefully (degenerate normal → base color, zero-area fill), so it could slip in silently.
   - Suggested mitigation (either is enough): handle a zero end section in `loft_x` (emit a fan from the single point to the adjacent ring and skip that cap), or tell T4–T9 to use small non-zero tip radii (≥0.02) and add one sentence to the `loft_x` doc comment.

2. **`naca4_loop` cap convexity depends on camber; high camber makes the wing end caps non-convex.**
   - Evidence: `crates/sci-sims/src/flow/bodies.rs:333-349` uses the standard camber line; `wing_from_airfoil` (`bodies.rs:398-399`) emits the raw loop as the root/tip cap.
   - Repro (2D convexity check of the loop polygon): convex for `(0.12, 0.02, 0.4, n)` at n = 10/12/16/24 and for `(0.06, 0, 0.4, n)`; non-convex for `(0.10, 0.03, 0.4, 12)` and `(0.12, 0.04, 0.4, 12)` (lower surface around index 16 flips cross-product sign, as expected since `yc'' - yt'' < 0` there).
   - Why non-blocking: T5 uses camber 0.02 (`naca4_loop(0.12, 0.02, 0.4, 10)`, verified convex), T6 uses NACA 0006 (symmetric), T7/T8 plan thin symmetric wings. Keep camber ≤ 0.02 or raise `n` only if the loop stays convex.

3. **Left-wing skin/cap winding is inverted relative to the right wing (geometry and thickness direction are correct).**
   - Evidence: `wing_from_airfoil` (`bodies.rs:364-401`); loop order is fixed (`naca4_loop` TE→upper→LE→lower), and mirroring the span to `tip.y < root.y` reverses the handedness.
   - Python check with the pinned test stations: right wing (`tip.y = +4`) upper triangles +z (18/18), lower −z (19/19), root cap −y (outward), tip cap +y (outward); left wing (`tip.y = −4`) geometry is identical (`z ∈ [−0.119, 0.119]`, i.e. **thickness/camber still +z, matching the right wing**), but every normal flips (upper −z, lower +z; root cap −y and tip cap +y now point inward).
   - Why non-blocking: `crates/sci-viz/src/lighting.rs:104-106` shades two-sided (`n.dot(l).abs()` and flips the normal toward the viewer for specular/rim); `crates/sci-viz/src/scene.rs:473-480,490` never culls and falls back to base color for degenerate normals; and the pre-existing `extrude_xy(&mirror_y(...))` left wings (e.g. `bodies.rs:674-678`) already have flipped winding. Only relevant if a future test checks outward winding or the renderer ever adds culling.

4. **`loft_x` winding assumes sections ascend in `x`; caps/faces face outward only in that case.**
   - Evidence: `bodies.rs:303-314` (quads `[a_i, a_j, b_j, b_i]` with `a = ring at x_a`, `b = ring at x_b`; caps: first reversed, last as-is). With ascending `x` I verified outward normals (homothetic frustum normal points outward, first cap −x, last cap +x); descending sections flip everything inward. A single section emits two coincident opposite caps (degenerate solid); `&[]` returns empty.
   - Why non-blocking: same two-sided renderer as #3; T4–T9 will naturally list nose→tail (ascending `x`). Documenting "sections should be ascending in x" would be nice.

5. **Pinned-test strength gaps (all implementation behaviour is correct; tests are the brief's pinned assertions).**
   - `loft_faces_are_planar_and_convex` (`bodies.rs:1373-1407`) checks quads exist, triangles exist, and every face is planar/convex, but does not assert that the two end caps exist (a `loft_x` that returned only side faces would pass). Implementation does emit both caps (`bodies.rs:311-314`), verified by inspection + Python (16-gon caps, planar deviation 0, convex).
   - `wing_from_airfoil_has_planar_triangles_and_taper` (`bodies.rs:1433-1483`) likewise runs `assert_planar_convex` over all faces but would pass without end caps; implementation emits root/tip caps (`bodies.rs:398-399`), verified convex/planar. It also does not pin thickness sign (`+z` vs `−z`) or camber direction; implementation is `+z` for both left and right horizontal wings (verified in Python).
   - `naca4_loop_matches_thickness_and_is_closed` (`bodies.rs:1409-1431`) cannot distinguish the closed-TE coefficient `−0.1036` from classic open-TE `−0.1015`: sampled max |y| is ≈0.0594 for both and the wrap-around adjacency check passes either way (open TE gives a 0.0177 gap near the trailing edge, still > 1e-4). Closed TE is verified statically: `0.2969 − 0.1260 − 0.3516 + 0.2843 − 0.1036 = 0`, `loop_[0] == (1, 0)`, TE and LE each appear exactly once (`bodies.rs:344-349`).
   - `compound_with_physics_ignores_render_faces_for_sdf` (`bodies.rs:1485-1520`) is strong: `faces == render` kills "faces from physics"; `parts.len() == 1` kills "union of render + physics"; at `(6,0,0)` render-box SDF would be `+2` (and origin would be outside, `+8`), so both SDF assertions kill "render used for SDF".
   - `sphere_mesh_polar_caps_have_no_degenerate_faces` (`bodies.rs:1522-1541`) is non-vacuous: replaying the old `sphere_mesh` (reconstructed from the pre-Task-1 snapshot) at 24×10 gives 26 faces with duplicate vertices and 2 faces with Newell ≤ 1e-4 under this test (at 14×6: 16 dup + 2 Newell). Note the pairwise duplicate check is the load-bearing assertion: old pole quads `[P, P, c, d]` have a **non-zero** Newell normal (they are effectively triangles), so the Newell check alone would not reject them.

### Nit

- `naca4_loop`'s `-0.1036` (`bodies.rs:332`) is the only non-obvious magic constant (closed trailing edge) and has no inline comment; the doc comment says "闭合环" but a one-line note would help T4–T9 readers.
- `#[allow(dead_code)]` on `LOFT_SEGMENTS` / `LoftSection` / `loft_ring` / `quad_is_coplanar` / `loft_x` / `naca4_loop` / `AirfoilStation` / `wing_from_airfoil` (`bodies.rs:247-363`) is acceptable and documented (`bodies.rs:247-248`); `compound_with_physics` is live via `compound_parts` and intentionally has no allow. T4 should remove the relevant allows as helpers become used.
- `compound_parts` now clones the whole `parts` vector before moving it (`bodies.rs:230`). Output is byte-for-byte identical to the old implementation (see diff below); only a negligible extra allocation for 7 small vehicle profiles.
- `loft_x` splits any band whose 4th-vertex deviation is ≥ 1e-4 into 2 triangles (per brief). For T4's F1 a 6-section non-homothetic loft is up to 162 faces; implementers should keep adjacent sections homothetic (or budget carefully) to stay under 420.

## Spec compliance matrix

| Requirement | Evidence | Result |
|---|---|---|
| Only `crates/sci-sims/src/flow/bodies.rs` modified for this task | mtimes: `bodies.rs` 18:52; `mod.rs` 18:32 (T1); README 18:01; `Cargo.*` older. Diff vs pre-Task-1 snapshot `/tmp/metal_fix_mut/crates/sci-sims/src/flow/bodies.rs` (17:35, 1065 lines) contains only T1 + T2 hunks. `biology/mitosis.rs` 19:02 is a concurrent unrelated agent (documented in `progress.md`) | ✅ |
| `const LOFT_SEGMENTS: usize = 16` | `bodies.rs:251-252` | ✅ |
| `pub(crate) struct LoftSection { x, half_w, half_h, z_center }` | `bodies.rs:255-261` (field order/names/types verbatim) | ✅ |
| `fn loft_x(sections: &[LoftSection]) -> PartFaces` — ellipse rings along x; coplanar quads (<1e-4) else two triangles; end caps as ellipse polygons | `bodies.rs:263-316`. Python mirror on the pinned 3 sections: 16 quads (band 0 homothetic, exactly coplanar) + 32 triangles (band 1 deviation ≈0.5) + 2 caps; max planarity deviation 5.6e-16; all convex; min Newell 0.509 | ✅ |
| `fn naca4_loop(thickness, camber, camber_pos, n) -> Vec<(f32, f32)>` — closed loop, x∈[0,1] chord, y thickness, n per surface, TE shared once | `bodies.rs:318-350`; n=12 → 24 points; max\|y\| = 0.05941; x ∈ [0.0, 1.0]; TE `(1, 0)` single vertex; LE `(0, 0)` single vertex; TE→upper→LE→lower order; no adjacent duplicates incl. wrap | ✅ |
| `pub(crate) struct AirfoilStation { x_le, y, z, chord }` | `bodies.rs:352-359` | ✅ |
| `fn wing_from_airfoil(loop_, root, tip) -> PartFaces` — root→tip skin split into triangles; end faces use the airfoil loop | `bodies.rs:361-401`; pinned stations → 48 skin triangles + 2 caps = 50 faces; all planar (max dev 4.4e-16), all convex; y ∈ [0, 4]; chord spans 2.0 / 1.0 (ratio 0.5); thickness perpendicular to span with +z preferred (left & right both +z) | ✅ |
| `fn compound_with_physics(render_parts, physics_blocks) -> (Vec<Vec<Vec3>>, Vec<PartPlanes>)` — faces from render, planes from physics | `bodies.rs:233-245`; test `bodies.rs:1485-1520` | ✅ |
| `compound_parts` kept, delegating to `compound_with_physics(parts.clone(), parts)` | `bodies.rs:228-231`; old implementation (snapshot line 200-208) was `planes.push(convex_planes_from_faces(&part)); faces.extend(part)` in order — new flatten/map produces identical order/content for all 7 existing callers | ✅ |
| `sphere_mesh` caps = `lons` triangles (single pole vertex + two adjacent ring points), no duplicate-vertex polygons | `bodies.rs:443-469`; new 24×10: 8×24 quads + 2×24 triangles = 240 faces; all 4-corner faces exactly planar (≤8.9e-16; opposite latitude chords are parallel) and convex; min Newell 0.225; no duplicate vertices | ✅ |
| Simple-solid segments: `prism_faces` 16→24, `cone_faces` 12→24, `sphere_mesh` 14×6→24×10 | calls `bodies.rs:542` (`prism_faces(3.0, 4.0, 24)`), `:555` (`cone_faces(-4.5, 3.0, 3.0, 24)`), `:568` (`sphere_mesh(3.0, 24, 10)`); other callers untouched (`:666,:668,:690,:691,:719,:760,:762,:763,:811`) | ✅ |
| Simple solids' geometry/SDF semantics unchanged (cylinder r3 len8; cone −4.5..3.0 r3; sphere exact r3) | `:542`, `:555`, `:568-569` (`ball_radius: Some(3.0)`); `body_sdf` sphere branch `:907-910`; `frontal_width_matches_geometry`, `tilt_can_stand...`, `sdf_is_negative...` all green; 7 simple solids total = 6+4+8+5+26+25+240 = 314 faces | ✅ |
| Pinned tests (names verbatim) | `loft_faces_are_planar_and_convex` `:1373`; `naca4_loop_matches_thickness_and_is_closed` `:1409`; `wing_from_airfoil_has_planar_triangles_and_taper` `:1433`; `compound_with_physics_ignores_render_faces_for_sdf` `:1485`; `sphere_mesh_polar_caps_have_no_degenerate_faces` `:1522` | ✅ |
| Red→green evidence / non-vacuous tests | See "Pinned-test strength" above and command outputs below | ✅ |
| Existing flow/bodies tests unchanged and green | Snapshot diff shows existing tests (`profiles_cover_solids_and_vehicles` … `streamlined_shapes_reduce_vortex_shedding`) and `mod.rs` tests untouched (only T1 additions in between); `cargo test -p sci-sims flow` → 38 passed | ✅ |
| Global: every loft/wing face planar (<0.05) and convex or triangle | Pinned test inputs: verified via Python mirror + tests; see downstream caveats #1/#2 for non-pinned inputs | ✅ (with caveats) |
| No `sci-core` types / glTF / new deps; no `body_sdf` / drag / wake / particle logic changes | Diff vs snapshot: only T1 (`BodyMaterial`, `material_color`, `face_materials`) + T2 hunks; `body_sdf`/`drag_*`/`wake_factor` identical in diff | ✅ |
| Report accuracy | All counts/claims checked: 38 flow, 17 bodies-matched, 314 simple-solid faces, 240 sphere, NACA 0.05941, Python sanity checks reproduced. Only nuance: the report's `cargo test --workspace` 414 was green at 18:54; at 19:02 a concurrent `biology/mitosis.rs` edit briefly made sims 309/310 fail during my run — see command outputs | ✅ |

## Actual command outputs

### `cargo fmt --all -- --check`
```
FMT_EXIT=0
```
(no output)

### `cargo clippy -p sci-sims --all-targets -- -D warnings`
```
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.31s
CLIPPY_EXIT=0
```

### `cargo clippy --workspace --all-targets -- -D warnings`
```
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.41s
CLIPPY_WS_EXIT=0
```

### `cargo test -p sci-sims flow`
```
running 38 tests
test flow::bodies::tests::naca4_loop_matches_thickness_and_is_closed ... ok
test flow::bodies::tests::compound_with_physics_ignores_render_faces_for_sdf ... ok
test flow::bodies::tests::loft_faces_are_planar_and_convex ... ok
test flow::bodies::tests::sphere_mesh_polar_caps_have_no_degenerate_faces ... ok
test flow::bodies::tests::wing_from_airfoil_has_planar_triangles_and_taper ... ok
... (all flow + bodies tests incl. profiles_cover_solids_and_vehicles, frontal_width_matches_geometry) ...
test result: ok. 38 passed; 0 failed; 0 ignored; 0 measured; 271 filtered out; finished in 4.02s
TEST_FLOW_EXIT=0
```

### `cargo test -p sci-sims bodies`
```
running 17 tests
... (all 15 bodies tests + flow::tests::body_switch_actions_cover_all_test_bodies + output_stays_finite_across_bodies_angles_and_winds) ...
test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 292 filtered out; finished in 0.08s
TEST_BODIES_EXIT=0
```

### `cargo test --workspace`
```
test result: ok. 39 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.59s   (sci-app)
test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s   (sci-core)
test result: FAILED. 309 passed; 1 failed; 0 ignored; 0 measured; ... finished in 154.59s      (sci-sims)
error: test failed, to rerun pass `-p sci-sims --lib`
WORKSPACE_EXIT=101
```
Context: `biology/mitosis.rs` was modified by a concurrent agent at **19:02:49**, during this 154 s run (mtime census confirms it is the only other source file newer than 18:52; `progress.md` documents the concurrent mitosis agent). Immediate re-run after the concurrent edit settled:

```
cargo test -p sci-sims --lib
test result: ok. 310 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 151.81s
SIMS_EXIT=0
```
and the other crates:
```
cargo test -p sci-app -p sci-core -p sci-viz
sci-app  39 passed; 0 failed
sci-core 17 passed; 0 failed
sci-viz  49 passed; 0 failed
OTHER_EXIT=0
```
All flow/bodies tests are green in the latest run (log `/tmp/sims_full.log`); current workspace total 39+17+310+49 = 415 (the +1 vs report's 414 is the concurrent mitosis test).

### Static/geometry verification (Python mirror of the Rust code)
```
LOFT pinned 3 sections: quads 16 tris 32 caps 2 total 50; max planarity dev 5.55e-16; all convex true; min Newell 0.509
LOFT zero start: total 34 degenerate 17 dup-vertex 17
LOFT zero end:   total 18 (16 quads + 2 caps) degenerate 1 dup-vertex 17
LOFT tiny end 0.02: total 18 quads 16 tris 0 degenerate 0 dup-vertex 0
NACA(0.12,0,0.4,12): len 24 max|y| 0.0594075 maxx 1.0 minx 0.0; convex true; TE (1, 0)
NACA convex: (0.12,0.02,0.4,10/12/16/24) true; (0.1,0.03,0.4,12) false; (0.12,0.04,0.4,12) false
WING pinned stations (right): faces 50 all convex true; skin max dev 4.44e-16; caps dev 0; upper tri +z 18/18; lower tri -z 19/19; root cap normal (0,-0.646,0); tip cap (0,+0.162,0)
WING left (tip.y=-4): y -4..0; z -0.1188..0.1188 (same +z upper); all skin/cap normals flipped (benign, two-sided renderer)
SPHERE new 24x10: faces 240 (192 quads + 48 tris); all convex true; max quad dev 8.88e-16; max tri dev 1.78e-15; min Newell 0.2253
SPHERE old standalone under new test (24x10): 218 faces, newell-fail 2, dup-fail 26 (so the test is RED on the old cap)
```

### Scope/diff evidence
- Pre-Task-1 snapshot: `/tmp/metal_fix_mut/crates/sci-sims/src/flow/bodies.rs` (2026-12-27 17:35:53, 1065 lines). `diff -u` against current `crates/sci-sims/src/flow/bodies.rs` shows **only**: T1 additions (`BodyMaterial`, `material_color`, `face_materials: None` on 14 profiles, 2 `#[cfg(test)]` tests, plus T2's test literal field) and T2 changes (`compound_parts` → `compound_with_physics`, helper block `bodies.rs:247-401`, `sphere_mesh` rewrite `:443-469`, 3 count updates `:542,:555,:568`, 5 new tests + 2 test helpers `:1311-1541`). No pre-existing test, geometry constant, or function outside the Task 2 scope was edited.
- `crates/sci-sims/src/flow/mod.rs` was last modified 18:32:48 (Task 1) and is not part of Task 2; no `BodyProfile`/`bodies::` symbol additions beyond T1 are present.

## Mutation analysis (static + Python mirror; no source files modified)

- `loft_x` always emits quads (no coplanarity check) → killed: band 1 quads have ≈0.5 deviation (>0.05) and no triangles remain.
- `loft_x` always splits into triangles → killed by the extra `any(len == 4)` guard in `loft_faces_are_planar_and_convex`.
- `loft_x` returns only side faces (caps omitted) → **not killed** (Minor #5); implementation emits caps at `bodies.rs:311-314`.
- `quad_is_coplanar` tolerance semantics reversed/wrong → for band 1 the deviations (~0.5) are far above any plausible tolerance; for band 0 first three points are non-degenerate and deviation is exact 0, so the test is robust.
- `naca4_loop` thickness scaled wrong (e.g. `0.06` half-thickness or factor of 2) → killed by `max |y| ≈ 0.06 ± 0.005`.
- `naca4_loop` includes LE/TE twice or returns 2n+2 points → killed by `len == 24` and adjacency distance > 1e-4.
- `naca4_loop` open TE (`-0.1015`) → **not killed** (Minor #5); implementation uses closed TE (`-0.1036`).
- `wing_from_airfoil` constant chord / swapped root-tip / thickness mapped onto y → killed by max_y (4 vs 4.06), chord spans (root 2, tip 1), and ratio (0.5 vs 1.0 / 2.0).
- `wing_from_airfoil` thickness sign `-z` → **not killed** (implementation is `+z`; requirement only says +z is the chosen convention).
- `compound_with_physics` uses render faces for SDF → killed: at (6,0,0) render box gives +2 (not +4) and origin is outside (+8).
- `compound_with_physics` returns planes for both render and physics → killed by `parts.len() == 1`, `faces == render`, and the SDF at (6,0,0) = min(-2, 4) = -2.
- Old `sphere_mesh` repeated-vertex pole caps → killed by pairwise duplicate distance check (Python replay: 26 dup faces at 24×10); Newell check alone would miss the degenerate old pole quads.
- Simple-solid regularization: 24-gon cylinder/cone still span exactly ±3 in y/z at φ = 0/90/180°, so `frontal_width`/`frontal_height` remain exactly 8/6; sphere SDF is exact (`ball_radius: Some(3.0)`), so SDF semantics are unchanged.
