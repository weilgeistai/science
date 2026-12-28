# Task report — 凸多边形描边 miter 尖刺修复（2026-12-27）

Status: **DONE**

## Root cause confirmation

epaint 0.38.1 `Tessellator::add_line_loop`
(`.../epaint-0.38.1/src/tessellator.rs:432-479`) computes each corner's join
normal from the two rotated edge unit normals:

- `n0 = rot90(normalize(points[i] - points[i-1]))`
- `n1 = rot90(normalize(points[i+1] - points[i]))`
- `normal = (n0 + n1) / 2`, `length_sq = |normal|²`
- `CUT_OFF_SHARP_CORNERS = false`, so it always takes the miter branch
  `self.add_point(points[i], normal / length_sq)`.

`sci-viz/src/scene.rs::polygon_shape` drew every convex polygon via
`Shape::convex_polygon(points, fill, Stroke::new(0.6, fill))` (T3 seam
smoothing). For a needle-like corner (interior angle ≈ 0, common for 3D
triangles/quads projected edge-on, e.g. the cone side triangle) the turn
angle is ≈ 180°, `length_sq → 0`, and `normal / length_sq` shoots the AA
feather vertex thousands of pixels away. Omitting the stroke does not help:
the fill feathering uses the same normals. Concave polygons already used
`ear_clip` → `Shape::mesh`, which has no AA feather/stroke, so they never
spiked.

### Exact safety criterion (math)

Let θ be the turn angle between consecutive edge directions
(`e_in = current - prev`, `e_out = next - current`). Since rotation by 90°
preserves angles, `n0 · n1 = cos θ`, and

```
length_sq = |(n0 + n1) / 2|² = (1 + cos θ) / 2 = cos²(θ/2)
miter magnitude = |normal| / length_sq = cos(θ/2) / cos²(θ/2) = 1 / cos(θ/2) = sec(θ/2)
```

epaint places feather vertices at `pos ± 0.5 · feathering · normal / length_sq`
(`dm = 0.5 * feathering * p1.normal` in `fill_closed_path_with_uv`), so the
feather offset is `0.5 · feather · sec(θ/2)`.

Chosen bound: require `cos θ ≥ -0.5` (`MIN_MITER_CORNER_DOT = -0.5`), i.e.
turn angle `θ ≤ 120°` (interior angle `≥ 60°`), which gives
`length_sq ≥ 0.25` and a miter factor `≤ 2`. Every reported spike came from
needle corners with `θ` near 180° (`cos θ ≈ -1`, `length_sq ≈ 0`), far
outside this bound. Edges must also be non-degenerate; consecutive points
within `POLYGON_POINT_EPSILON = 1e-3` px are deduplicated (including closing
duplicate `last == first`) before classification, and corner edge lengths are
rechecked against the same epsilon.

## Changes (`crates/sci-viz/src/scene.rs` only)

1. `polygon_shape(points, color)` now returns `Option<egui::Shape>`:
   - First runs `dedup_polygon_points(points)`: drops consecutive corners
     within `1e-3` px and a closing corner equal to the first. Fewer than 3
     distinct corners → `None` (draws nothing; no panic, no NaN geometry).
   - Convex + `has_safe_miter_corners` (every turn `θ ≤ 120°`, non-degenerate
     edges) → existing AA path:
     `Shape::convex_polygon(points, fill, Stroke::new(0.6, fill))`.
   - Convex but unsafe (any corner `cos θ < -0.5`, or collinear/zero-area) →
     `triangle_fan_mesh` (fan from vertex 0, plain fill, `Shape::mesh`; no AA
     feather, no stroke, never spikes, covers a convex polygon exactly).
   - Concave → existing `ear_clip` mesh path on the deduped points; if
     `ear_clip` ever returns empty → `triangle_fan_mesh` fallback (previously
     fell back to the spiky `convex_polygon` path).
2. `draw_polygon` only calls `painter.add(shape)` when `polygon_shape` returns
   `Some`.
3. `draw_shadows` (follow-up review finding): the projected 16-gon ground
   ellipse now also goes through `polygon_shape(&points, Rgba::with_alpha(0, 0, 0, alpha))`
   and is skipped on `None`, instead of raw `egui::Shape::convex_polygon(..., Stroke::NONE)`.
   Shadow alpha/colour/order are unchanged; near/at the ground plane the
   projected ellipse's needle-like tips now take the triangle-fan mesh path.
4. Added tests in `scene.rs`:
   - `sharp_projected_polygon_does_not_spike_after_tessellation`: tessellates
     the cone triangle `(362,293),(427,275),(431,274)` plus thin sliver,
     needle, duplicate closing point, adjacent duplicates and collinear cases
     through an `egui::Context` (boot `run_ui` + `textures_delta.clear()`, then
     `ctx.tessellate`), asserting every tessellated vertex is finite and
     inside the polygon bbox + 8 px.
   - `sharp_convex_polygon_uses_mesh_shape`: needle triangle uses `Mesh`;
     checks safe (~110° turn) vs unsafe (~130° turn) quad corners.
   - `degenerate_polygon_after_dedup_emits_no_shape`: empty/2-point/repeated/
     near-coincident corners return `None`.
   - `near_ground_plane_shadow_does_not_spike_after_tessellation`: draws a
     shadow through `draw_shadows` with the default camera target and
     `pitch ∈ {-15.5°, -15.6°, -15.0°}` (eye at/near the ground plane),
     tessellates the emitted shapes and asserts every vertex is finite and
     within the projected 16-gon bbox + 8 px.
   - Updated existing `convex_polygon_uses_antialiased_shape` (now
     `Some(Shape::Path)`) and `concave_polygon_is_triangulated_into_correct_triangles`
     (now `Some(Shape::Mesh)`) for the `Option` return type. Semantics for
     normal convex/concave polygons are unchanged.
   - Removed leftover debug `eprintln!` from the spike test; corrected the
     `MIN_MITER_CORNER_DOT` doc comment to state the feather offset
     `0.5 · feather · sec(θ/2)` and the miter magnitude `sec(θ/2)`.

## RED → GREEN evidence

RED — new regression test run against the old implementation (before any
fix; only the test was added):

```
running 1 test
thread 'scene::tests::sharp_projected_polygon_does_not_spike_after_tessellation' panicked at crates/sci-viz/src/scene.rs:1280:13:
vertex [-1233.2 733.6] escaped the polygon bbox (354..439, 266..301)
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 49 filtered out
```

(Spike vertex is far outside the bbox; exact coordinate differs from the
probe's `(-758.2, 594.2)` because of context/tessellation options, but both
confirm the unbounded miter feather.)

GREEN — after the fix:

```
test scene::tests::sharp_projected_polygon_does_not_spike_after_tessellation ... ok
test scene::tests::sharp_convex_polygon_uses_mesh_shape ... ok
test scene::tests::degenerate_polygon_after_dedup_emits_no_shape ... ok
test result: ok. 52 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

Follow-up shadow test RED (new test run against the old raw
`Shape::convex_polygon(..., Stroke::NONE)` in `draw_shadows`):

```
thread 'scene::tests::near_ground_plane_shadow_does_not_spike_after_tessellation' panicked at crates/sci-viz/src/scene.rs:1539:17:
pitch -15.5°: shadow vertex [19444.8 500.9] escaped the projected bbox (356.02716..445.19473, 492.85852..508.8587)
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 55 filtered out
```

GREEN after routing `draw_shadows` through `polygon_shape`: the new shadow
test passes; the full `cargo test -p sci-viz` run is 56 passed, 0 failed
(52 prior + shadow test + tests added concurrently by other agents in sci-viz).

## Verification

- `cargo fmt --all -- --check` → `FMT_OK`
- `cargo clippy -p sci-viz --all-targets -- -D warnings` → clean
- `cargo test -p sci-viz` → 56 passed, 0 failed
- `cargo test --workspace` →
  - sci-app: 39 passed
  - sci-core: 17 passed
  - sci-sims: 316 passed
  - sci-viz: 56 passed
  - doc tests: 0 failed

## Deviations / notes

- `polygon_shape` signature changed `egui::Shape → Option<egui::Shape>` so
  fully degenerate (post-dedup <3 points) polygons emit no shape at all; two
  existing tests updated to match `Some(...)`.
- Minor visual tradeoff: safe convex polygons (normal quads/rectangles/
  pentagons, equilateral triangles, etc.) keep the AA path + seam stroke;
  convex polygons with a corner interior < 60° (many projected 3D triangles,
  and quads with a sharp corner) now render as flat mesh without AA edge or
  stroke, which is the spike-free path.
- Shadows now also receive `polygon_shape`'s 0.6 px self-coloured stroke when
  they stay on the safe AA path (previously `Stroke::NONE`); alpha, colour,
  draw order and the existing shadow tests are unchanged. Near the ground
  plane they switch to the stroke-free triangle-fan mesh.
- Note on concurrent edits: other agents were editing `camera.rs`,
  `scene_view.rs`, `sci-core` during this follow-up; the workspace tests above
  were run after those edits compiled cleanly, and no files outside
  `crates/sci-viz/src/scene.rs` (plus this report) were changed by this task.
