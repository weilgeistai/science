# Task review findings — 凸多边形 miter 尖刺修复（sci-viz/src/scene.rs）

**Reviewer:** fresh independent reviewer (read-only on source; only this file written)
**Date:** 2026-12-27
**Scope:** `.superpowers/sdd/2026-12-27-polygon-stroke-spikes/` task; changed code in
`crates/sci-viz/src/scene.rs` only.
**Workspace:** `/Users/weltgeist.ai/dev/yzak_adventure/science` (not a git repo)

## Verdicts

| | Verdict |
|---|---|
| **Spec compliance** | ✅ |
| **Quality** | **Approved** |

No blocking findings. The safety criterion is mathematically right and empirically
spike-free for all constructed counterexamples; the regression test is non-vacuous (reproduced
the exact old RED vertex); the mesh fallback fills convex polygons exactly; `sci-viz` fmt / clippy
/ 52 tests are clean. One **Medium latent** risk remains outside the declared scope
(`draw_shadows` still uses raw `Shape::convex_polygon`; proven spike/NaN at reachable camera
pitches, but no scene populates shadows today). Plus one documentation inaccuracy and two nits.

---

## What was verified (with evidence)

### 1. Exact epaint mechanics and the safety bound — correct

`epaint-0.38.1/src/tessellator.rs:432-479` (`Path::add_line_loop`):
- `n0 = rot90(normalize(points[i] - points[i-1]))`, `n1 = rot90(normalize(points[i+1] - points[i]))`
- `normal = (n0 + n1) * 0.5`, `length_sq = normal.length_sq()`
- `CUT_OFF_SHARP_CORNERS = false` (line 461), so line 474 always emits `normal / length_sq`.
- `Shape::convex_polygon` → `PathShape { closed: true, .. }` (`shapes/shape.rs:266-272`,
  `shapes/path_shape.rs:54-65`); `Stroke::new(0.6, fill)` → `PathStroke { width: 0.6,
  kind: StrokeKind::Middle }` (`stroke.rs:223-235`), so points are not pre-shifted.

With `dot = e_in · e_out = n0 · n1 = cos θ`:

```
|normal|² = length_sq = (1 + dot) / 2 = cos²(θ/2)
|normal / length_sq| = sqrt(length_sq) / length_sq = 1 / sqrt(length_sq) = sec(θ/2)
```

At the chosen threshold `MIN_MITER_CORNER_DOT = -0.5` (turn θ = 120°):
`length_sq = 0.25`, and the emitted miter vector has magnitude **2**, not 4 (`1/length_sq = 4`
multiplies `|normal| = 0.5`). The comment's key facts (`|n|² = 0.25`, bound 2) are right.

**Actual worst-case vertex displacement** for the existing `Stroke::new(0.6, fill)` path
(`stroke_and_fill_path`, tessellator.rs:1131-1184): at `pixels_per_point = 1.0` feathering is
1 pt and `0.6 ≤ 0.9·feathering`, so the thin-line branch shifts points by
`0.5·(feathering − 0.6)·miter` and emits the outer vertex at `p + feathering·miter`:

```
outer offset = (0.5·(1 − 0.6) + 1.0) · |miter| = 1.2 · 2 = 2.4 pt
```

Measured (probe, controlled trapezoid with base interior 60.01°, turn 119.99°, dot −0.4998):

| ppp | max Euclidean vertex offset (pt) | in physical px |
|---|---|---|
| 1.0 | 2.400 | 2.400 |
| 2.0 | 1.100 | 2.200 |

General bound for this stroke: `3 − 0.6·ppp` physical px for `ppp < 1.5` (→ ≤ 3 px), and
`0.6·ppp + 1` px for the thick-line branch (linear in ppp, i.e. just the 0.6 pt stroke width;
no singularity). Fill-only (`Stroke::NONE`, `fill_closed_path` tessellator.rs:910-921,
`dm = 0.5·feathering·normal`) is ≤ `0.5·|miter| = 1 px` independent of ppp.

So the bound is bounded and proportional to the stroke/feather, and the pathological growth
`sec(θ/2) → ∞` as `dot → −1` is excluded.

### 2. Counterexample search — none found

Probe `/tmp/spike_probe` (egui 0.38.1, real `sci_viz::draw_scene` plus a verbatim copy of the new
`polygon_shape` logic; copy agrees 100% with the real path on all fixed cases when given the same
projected points, 0 mismatches):

| Case | Old (`convex_polygon` + 0.6 stroke) | New (real `draw_scene`) |
|---|---|---|
| cone triangle `(362,293),(427,275),(431,274)` | vertex `[-1233.2, 733.6]`, escape 1595.25 px | `Mesh`, 3 verts at `[362..431]`, escape 0 |
| thin sliver | escape 538.79 px | `Mesh`, escape 0 |
| needle | escape 292.80 px | `Mesh`, escape 0 |
| duplicate closing point | escape 1.20 px | dedup→4, `Path`, escape 1.20 px |
| adjacent duplicates | escape 1.20 px | dedup→4, `Path`, escape 1.20 px |
| triple duplicate | escape 1.20 px | dedup→4, `Path`, escape 1.20 px |
| **closing + adjacent duplicate at index 0** | **3 non-finite vertices** | dedup→4, `Path`, 0 non-finite |
| collinear `(0,0),(50,0),(100,0)` | 6 non-finite vertices | `Mesh`, 0 non-finite |
| collinear backtrack | 6 non-finite vertices | `Mesh`, escape 0 |
| two points + dup | 3 non-finite vertices | `None` (nothing drawn) |
| tiny edge (1.001e-3) rect | escape 1.20 px | `Path` or `Mesh` depending on projected edge length, escape ≤ 1.2 px |
| tiny-edge needle (1.001e-3) | **escape 48,167,856 px** | `Mesh`, escape 0 |
| non-adjacent near-dup (0.0005 px) | **escape 1,199,994 px** | `Mesh` (ear_clip), escape 0 |
| reversed winding cone | escape 1595.25 px | `Mesh`, escape 0 |
| exact boundary interior 60.0° | escape 2.08 px | replicated `Path`, escape 2.08 px |

- **Near-epsilon edges**: both the check and epaint operate on the same f32 points; emath's
  `Vec2::length` uses `hypot` (`emath-0.38.1/src/vec2.rs:190-192`), so no overflow/underflow for
  magnitudes in `[1e-3, 3e38]`. Dedup guarantees every edge is `> 1e-3`, so epaint's
  `normalized()` never returns the exact-zero vector. Rounding mismatch between
  `dot/(|a||b|)` and epaint's `normalize`-then-average is ~1e-7, far from `dot = −0.5`
  (margin 0.5), and at the boundary the miter is 2 regardless of which side an f32 ulp lands.
- **Huge coordinates** (`1e6, 1e9, 1e15, 1e19, 1e20`): at ≥1e20 the products overflow to
  `inf/NaN`; `!dot.is_finite()` routes to `MeshFan` (conservative); 0 non-finite output
  vertices, max_abs = input scale. (Production projection filters non-finite screen points in
  `polygon_item`, scene.rs:215-217.)
- **Random fuzz**: 6,000 convex hulls with anisotropic projection (aspect 1e-4..1), random
  rotation/winding:
  - OLD: 4,767 / 6,000 had escape > 8 px or non-finite vertices; max escape **12,884,902 px**.
  - NEW: 0 / 6,000 escape > 8 px, 0 non-finite, max escape **2.395 px**.
  - All 207 `Path` cases had min corner dot **−0.49830** (never below −0.5; 0 violations);
    all 5,793 `Mesh` cases were non-convex or had min dot below −0.5.
- **Boundary sweep**: interior 60.01° → `Path` (offset 2.400 pt); 59.99° → `MeshFan` (offset 0).
  At exactly 60.0° (dot −0.5000) f32 projection jitter picks either branch, both bounded.
- Self-intersecting star polygons can pass the pre-existing local-sign `is_convex` (e.g. {7/2}
  heptagram, turn 102.9° > safe, all cross same sign) and then either `Path` (pre-existing) or
  `MeshFan` with a fan that does not match the non-simple interior. Malformed input, not a
  regression, no spike. Not a finding.

### 3. Fill correctness and callers — correct

- `triangle_fan_mesh` (scene.rs:551-565): fan `(0, i, i+1)` covers a convex polygon exactly for
  either winding. Probe: 2,000 random convex hulls (both windings) — fan triangle area ==
  polygon area and 40 sampled points per polygon matched point-in-polygon vs point-in-fan;
  **0 failures**.
- epaint does not cull mesh triangles in either backend (`egui_glow-0.38.1/src/painter.rs:308`
  `disable(CULL_FACE)`, `egui-wgpu-0.38.1/src/renderer.rs:426` `cull_mode: None`), so reversed
  winding is safe. `to_color32` (`theme.rs:41-43`) is used identically for `Path` and `Mesh`
  fills.
- `polygon_shape` is private; only caller is `draw_polygon` (`scene.rs:461`), which handles
  `None` by skipping `painter.add`. No public API/ABI change. Tests were updated accordingly.
- Post-dedup `<3` points (e.g. an edge-on triangle projected to 2 distinct screen points) now
  draws nothing instead of the old degenerate self-colored stroke / possible NaN path. Acceptable
  improvement.
- Tradeoff confirmed and documented: convex polygons with a corner interior < 60° lose AA and
  the 0.6 pt self-color seam stroke (flat mesh). Adjacent faces share the exact same projected
  corners, so there are no cracks, only aliasing. `Path` for safe corners is unchanged from T3.

### 4. Tests — non-vacuous, intent preserved

- Reproduced the reported RED exactly with the old implementation: cone triangle tessellates to
  extreme vertex **`[-1233.2, 733.6]`** (raw bbox x 362..431, y 274..293), escape 1595.25 px vs
  the 8 px margin in `assert_tessellation_stays_within` (`scene.rs:1367-1388`) → the regression
  test `sharp_projected_polygon_does_not_spike_after_tessellation` (`:1390-1441`) would fail on
  old code. Current code passes.
- Covers cone triangle, sliver, needle, duplicate closing, adjacent duplicates, collinear.
- `sharp_convex_polygon_uses_mesh_shape` (`:1443-1482`): verified the geometry — safe quad corner
  turn 110° (dot −0.342), sharp quad turn 130° (dot −0.643); needle triangle is convex, unsafe,
  and emits `Mesh`. Accurate.
- `degenerate_polygon_after_dedup_emits_no_shape` (`:1484-1501`) exercises empty / 2-point /
  repeated / near-coincident; matches dedup semantics.
- Existing updates do not weaken intent: `convex_polygon_uses_antialiased_shape` still asserts
  `Shape::Path`, `concave_polygon_is_triangulated_into_correct_triangles` still asserts
  `Shape::Mesh`, now wrapped in `Some(...)`.
- Low coverage gap: the regression test does not include (a) closing duplicate + adjacent
  duplicate at the wrap-around (old emitted 3 NaN vertices), or (b) non-adjacent near-duplicate
  (old 1.2M px spike). The dedup code handles both and the probe confirms; optional additions.

### 5. Verification commands (actual outputs)

| Command | Result |
|---|---|
| `cargo fmt -p sci-viz -- --check` | **exit 0** (sci-viz clean) |
| `cargo fmt --all -- --check` | exit 1 — **only** diffs in `crates/sci-sims/src/geometry/mod.rs:681,730` (mtime 19:41, another agent's in-flight file; nothing in `sci-viz`/`sci-core`/`sci-app`) |
| `cargo clippy -p sci-viz --all-targets -- -D warnings` | **exit 0**, no warnings |
| `cargo test -p sci-viz` | **52 passed, 0 failed**, 0 ignored (incl. the 3 new tests) |

Scope: within `sci-viz`, only `crates/sci-viz/src/scene.rs` has a current-task mtime (19:36);
other changed files in the workspace (`sci-sims/src/geometry/mod.rs` 19:41, `flow/*` 19:28,
`biology/mitosis.rs` 19:02, `sci-app/src/simulation.rs` 19:15, …) belong to other queued tasks.
No git metadata exists, so a true diff cannot be produced; the changed functions described in
the report are all present in `scene.rs` and nothing else in `sci-viz` changed.

---

## Findings by severity

### High

None.

### Medium

**M1 — `draw_shadows` still uses raw `Shape::convex_polygon(..., Stroke::NONE)`; proven spike/NaN
at reachable camera angles (latent, out of declared scope).**
- Evidence: `crates/sci-viz/src/scene.rs:874-878`. The 16-gon ground ellipse (radius 6×4 at
  `z = 0`) is projected and passed directly as a path with no dedup or miter-safety check.
  `Stroke::NONE` still feathers through the same miter normals (`fill_closed_path`,
  tessellator.rs:895-926). The report already flags this as an out-of-scope observation.
- Probe through the real `draw_scene` (ppp = 1.0, viewport clip), shadow `center=(0,0,0)`,
  `rx=6, ry=4`, yaw 0.6:
  - eye-in-ground-plane pitch = `-asin(target_z / distance)` (always reachable: `MAX_PITCH = 80°`,
    orbit clamped at `camera.rs:7,169-172`):
    - `distance=116, target_z=31` (default target/dist!), pitch **−15.50°** → escape
      **93,631 px** + 2 non-finite vertices; ±0.1° → ~69 px; ±0.5° → ~13.8 px;
      on-screen (bbox y≈501).
    - `distance=116, target_z=0`, pitch 0° → 4 non-finite vertices; pitch ±0.1° → 71 px;
      ±0.5° → 14 px.
    - `distance=40/320`, `target_z=0/5/31`: same pattern (12.5–63 px near the plane, NaN/inf at it).
  - With the default `Camera3D` (target z=31, pitch 0.22 rad): safe (escape 0.57 px), and for
    target_z ≥ 5 at pitch ≥ 10° safe (≤ 0.8 px). Only near-horizontal / eye-in-plane pitches
    spike.
- Production impact today: **none** — `grep -rn "shadows:" crates` shows no simulation sets
  `Scene3D.shadows` (only `scene.rs` tests and `sci-core` defaults). Severity is Medium only
  because it is the exact same root cause on a public renderer feature: any future scene that
  adds contact shadows will show spikes/NaN when the user orbits through the ground plane.
- Suggested follow-up (small, same file): route shadow polygons through the same dedup +
  safe-miter/mesh logic (e.g. call `polygon_shape(points, Rgba::with_alpha(0,0,0,alpha))`, or at
  minimum dedup and collapse to a triangle-fan mesh when `has_safe_miter_corners` is false).
  Acceptable to defer as a separate task; does not affect acceptance of this fix.

### Low / Nit

**N1 — Doc comment / report overstates feather offset by 2× (code comment only).**
`scene.rs:492-499` (`MIN_MITER_CORNER_DOT`) says "the feather offset is `1 / cos(θ/2)` times the
feather width". `1/cos(θ/2)` is the **miter vector magnitude**; the actual fill feather offset is
`0.5 · feathering · sec(θ/2)` (tessellator.rs:913), and with the 0.6 pt thin stroke the outer
vertex is at `(0.5·(feathering − 0.6) + feathering) · sec(θ/2)` (`= 2.4` at the bound for
feathering 1.0). The threshold (`dot ≥ −0.5`, `|miter| ≤ 2`) and all behavior are correct; only
the wording in the comment and in `task-report.md` "Exact safety criterion (math)" is off by 0.5×.
Suggest: "miter vector magnitude is `sec(θ/2)`; fill feather offset is `0.5·feathering·sec(θ/2)`".

**N2 — Leftover debug print in the new test.**
`scene.rs:1439`: `eprintln!("{name}: ok");` inside `sharp_projected_polygon_does_not_spike_after_tessellation`.
Suppressed by default but noisy under `--nocapture`; remove.

**N3 — Unreachable defensive fallback (harmless).**
`scene.rs:592-595`: `ear_clip` always emits `n − 2 ≥ 1` triangles for `n ≥ 3`
(`scene.rs:666-730`), and `polygon_shape` returns `None` for `< 3` points, so the
`triangles.is_empty()` → `triangle_fan_mesh` branch is dead code. Fine to keep defensively, or
simplify; not a bug.

**N4 — Regression-test coverage gaps (optional).**
Missing explicit cases for (a) closing duplicate + adjacent duplicate at the wrap-around (old
produced 3 NaN vertices) and (b) non-adjacent near-duplicate (old 1.2M px spike). Both are
handled by `dedup_polygon_points` / `ear_clip` and verified in the probe; adding them would pin
the behavior.

---

## Summary for the coordinator

- **Spec compliance: ✅** — Fix is in `sci-viz/src/scene.rs` only; criterion matches epaint
  (`length_sq = (1+dot)/2 ≥ 0.25`, miter ≤ 2, actual max outer offset 2.4 px at ppp=1); unsafe
  convex polygons and degenerate edge cases go to a spike-free triangle-fan mesh; dedup and
  `Option` return are wired correctly; regression test fails on old code (exact RED vertex
  `[-1233.2, 733.6]` reproduced) and passes; `sci-viz` fmt/clippy/52 tests clean.
- **Quality: Approved** — No blocking issues. One Medium latent finding (`draw_shadows` still
  raw `convex_polygon`, proven spikes/NaN near horizontal camera but no current production scene
  uses shadows; recommended follow-up), plus comment-wording nit, leftover test `eprintln!`, dead
  fallback nit, and optional test gaps.
