# Task 3 Review Findings — 多边形光照接入 + 凹多边形耳切兜底

- Reviewer: fresh independent subagent (read-only; no git; no GUI)
- Plan: `docs/superpowers/plans/2026-12-26-rendering-upgrade.md`, Task 3 (lines 129–156)
- Files reviewed: `crates/sci-viz/src/scene.rs` (modified by Task 3), `crates/sci-viz/src/lighting.rs`,
  `crates/sci-viz/src/lib.rs`, `crates/sci-viz/src/theme.rs`, `crates/sci-viz/src/inset.rs`,
  `crates/sci-viz/src/camera.rs`, `crates/sci-core/src/output.rs`, `crates/sci-core/src/geom.rs`,
  polygon construction sites in `crates/sci-sims/src/*`, epaint 0.38.1 / ecolor 0.38.1 sources in
  `/Users/weltgeist.ai/dev/rust/cargo/registry/src/index.crates.io-1949cf8c6b5b557f/`.

## Verdict

- **Spec: ✅** — all Task 3 pinned interfaces and behaviours are present on disk and match the plan.
- **Quality: Approved** — no functional defects found. Only Low test-coverage gaps and cosmetic nits
  (see Findings); none require code changes to accept the task.

## Measured verification commands

Run from `/Users/weltgeist.ai/dev/yzak_adventure/science`:

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | exit 0 (clean) |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 (clean, no warnings) |
| `cargo test -p sci-viz` | **37 passed, 0 failed** (32 existing incl. 3 in `scene.rs` + 5 new) |
| `cargo test --workspace` | **375 passed, 0 failed**, exit 0: sci-app 35, sci-core 17, sci-sims 286, sci-viz 37, doc-tests 0 |

Notes on counts: sci-viz 37 = baseline 23 + Task 1 (9) + Task 3 (5) — exact match.
sci-core 17 = baseline 15 + Task 2 (2) — exact match.
sci-sims 286 vs baseline 268 (+18) is from concurrent agents working in `sci-sims`; no failures,
and Task 3 changed no file under `crates/sci-sims`.

No `task-3-report.md` exists (as stated); `progress.md` already records Task 3 implemented
(sci-viz 37, workspace 375), which matches my measurements. This review is based on the on-disk
files only.

## What was checked

### 1. Pinned conformance — all ✅

- `pub(crate) fn is_convex(points: &[Pos2]) -> bool` — `crates/sci-viz/src/scene.rs:290`.
- `pub(crate) fn ear_clip(points: &[Pos2]) -> Vec<[Pos2; 3]>` — `scene.rs:327`.
  Both signatures match the plan verbatim.
- `draw_polygon` chain: `polygon_color(world, base, eye, unlit)` (`scene.rs:221`) →
  `face_normal(world)` (`scene.rs:234`, Task 1 `lighting.rs:57`) → `Some` ⇒ `shade(base, normal, view)`
  (`scene.rs:240`, `lighting.rs:99`); `None` ⇒ returns `base` (`scene.rs:235`). `view` is computed
  from the world centroid toward `eye` (`scene.rs:237-239`, `eye` from
  `camera.basis().0` at `scene.rs:586`). ✓
- Convex → `egui::Shape::convex_polygon(points, fill, Stroke::new(0.6, fill))` (`scene.rs:250-251`);
  verified `Shape::convex_polygon` returns `Shape::Path(PathShape)` in epaint
  (`epaint-0.38.1/src/shapes/shape.rs:266-272`), i.e. the anti-aliased path fill. ✓
- Concave → `ear_clip(points)` → per-triangle vertices into `egui::Mesh` → `Shape::mesh(mesh)`
  (`scene.rs:253-269`). Empty ear-clip result falls back to convex path (`scene.rs:254-256`). ✓
- `unlit_polygons`: `collect_items` pushes them with `unlit=true` (`scene.rs:110-114`, vs. lit
  `false` at `scene.rs:102-106`); `draw_items` forwards `unlit` (`scene.rs:595-600`);
  `polygon_color` short-circuits `if unlit { return base; }` (`scene.rs:231-233`) — lighting fully
  skipped, base colour + alpha preserved. ✓
- Degenerate normal → base colour and still drawn: `face_normal → None` returns `base`
  (`scene.rs:234-236`); `polygon_item` (`scene.rs:132-166`) only skips `<3` corners, non-finite
  corners, behind-camera/non-finite projections — never filters on area/normal, so a polygon with
  zero-area/normal still produces an Item and is drawn with base fill. ✓
- `collect_items` keeps one `Item` per primitive: spheres → lines → polygons → unlit_polygons →
  labels (`scene.rs:49-126`). Stable descending-depth sort unchanged (`scene.rs:124`).
  Labels still pushed after primitives, so equal-depth labels draw on top (`scene.rs:118-122`). ✓
- `unlit_polygons` share the same depth rule: both go through the same `polygon_item`
  (mean projected depth, `scene.rs:154`) and the same sort call. ✓

### 2. Ear-clip correctness — logic verified statically; L-shape verified by the passing test

- **Triangle count = n−2**: by construction — each `while vertices.len() > 3` iteration emits exactly
  one triangle and removes one vertex (`scene.rs:338-386`); the final 3 vertices emit one more
  (`scene.rs:387-389`); `n == 3` yields 1; `n < 3` yields empty. Invariant holds for any input,
  including the fallback path.
- **Area**: every emitted triangle is a corner triple `(prev, i, next)` of the remaining polygon
  (or the final 3), so the triangulation partitions the polygon; the test asserts
  `|Σ area − polygon area| / polygon area ≤ 1%` for the L-shape (`scene.rs:851-858`, passes).
- **Simple concave polygon**: the L-shape hexagon test (`scene.rs:809-818`, `841-866`) passes;
  the ear test correctly blocks the ear at `(0,0)` because the diagonal `(0,40)–(40,0)` would pass
  through the reflex vertex `(20,20)` (`point_in_triangle` uses inclusive `>= -1e-9` bounds,
  `scene.rs:315-319`) — I verified this by hand, and this is exactly why the blocked check uses
  `-1e-9` rather than a strict interior test.
- **Clockwise vs counter-clockwise winding**: `ear_clip` normalizes with
  `if signed_area(&vertices) < 0.0 { vertices.reverse(); }` (`scene.rs:334-336`), so CW input is
  reversed to CCW before clipping; the reflex test `cross3(prev, current, next) < -1e-9`
  (`scene.rs:346`) therefore has a fixed sign regardless of input winding.
  `is_convex` is winding-agnostic: it records the first non-zero turn sign and rejects only
  opposite signs (`scene.rs:295-307`), so CW convex polygons still return `true`.
  `signed_area` uses `(a.x*b.y − b.x*a.y)/2` (`scene.rs:278-287`) — correct sign convention.
  egui's path fill auto-reverses CW paths (epaint `tessellator.rs:1064`), so the convex path is
  also winding-safe.
- **Collinear vertices**: `is_convex` skips `|cross| ≤ 1e-9` (`scene.rs:298`); `ear_clip` treats
  collinear corners as non-reflex (cross ≈ 0 is not `< -1e-9`) and may clip them as a zero-area
  ear; a collinear vertex strictly on a candidate diagonal is caught by `point_in_triangle`'s
  inclusive bounds. I traced an L-shape with an added collinear midpoint on the straight edge:
  it produces one degenerate ear (zero area) and the remaining quadrilateral triangulates
  correctly; count is still n−2 and total area is preserved.
- **Self-intersecting / broken input**: `ear_clip` never panics — `n < 3` returns early, and if no
  ear is found (all blocked) it clips the most convex corner (`max_by` on cross, no `unwrap`),
  guaranteeing a vertex is removed each iteration (`scene.rs:360-385`).
  Note (non-blocking): the `1e-9` tolerances are in screen-space px²; for coordinates around
  ~1e3 px f32 rounding error on an exactly-collinear cross can reach ~0.05–0.1 px², so a vertex
  exactly on a diagonal may not be treated as blocked. The resulting sliver is sub-1e-4 px wide —
  visually irrelevant, no fix needed.

### 3. Winding / two-sided lighting — ✅

- `shade` is two-sided: `diffuse = AMBIENT + DIFFUSE * n.dot(l).abs()` and
  `lit_normal = if n.dot(v) < 0.0 { -n } else { n }` for specular/rim (`lighting.rs:104-112`).
  Task 1's `flipped_winding_gives_same_diffuse` pins exact equality (`lighting.rs:305-312`).
- `face_normal` is winding-dependent in sign only, which `shade` absorbs. No face culling anywhere
  in `scene.rs`; epaint meshes explicitly do not cull backfaces (`epaint-0.38.1/src/mesh.rs:65`).
  So inconsistent vertex winding in simulation geometry cannot produce dark or missing faces. ✓
- Degenerate-normal policy keeps the base colour rather than dropping the face (`scene.rs:234-236`).✓

### 4. Existing-behaviour preservation — ✅

- No git history is available; judged by file content, mtimes and tests.
  Mtimes: `scene.rs` 27 Dec 11:58 (Task 3), `lighting.rs` 11:18 (Task 1), `lib.rs` 11:34 (Task 1),
  `sci-core/output.rs` 11:16 (Task 2), `inset.rs`/`theme.rs` 19 Dec. Task 3 touched only `scene.rs`.
  `lighting.rs` content matches Task 1's report (face_normal/adjust_value/shade + 9 tests).
- Existing tests `far_spheres_are_drawn_before_near_ones` (`scene.rs:633-661`),
  `polygons_are_depth_sorted_and_degenerate_ones_skipped` (`scene.rs:663-721`) and the third
  pre-existing `drawing_degenerate_scenes_never_panics` (`scene.rs:723-796`) are intact and pass.
- Depth sort rule and tie-break (stable sort, labels pushed last) unchanged (`scene.rs:116-124`).
- `draw_images` body untouched (`scene.rs:459-542`) and still invoked before `draw_items`
  (`scene.rs:560-563`), as before.
- `inset.rs` calls `draw_items` (`inset.rs:144`) — still works (its 3 tests pass) and now benefits
  from lighting with its own camera eye.
- No edits to `lib.rs` / `sci-core` / `sci-sims` attributable to Task 3.

### 5. Test integrity (static)

| If bug were introduced… | Would the 5 new tests fail? |
|---|---|
| Lighting skipped inside `polygon_color` | **Yes** — `lit_polygon_color_differs_from_base` (`scene.rs:879-883`) asserts `shade` output ≠ base. |
| Concave polygons routed through convex path | **Yes** — `concave_polygon_is_triangulated_into_correct_triangles` asserts `!is_convex`, n−2 triangles, ≤1% area error, and `Shape::Mesh` (`scene.rs:841-866`). |
| Convex polygons routed through mesh | **Yes** — `convex_polygon_uses_antialiased_shape` asserts `Shape::Path` (`scene.rs:830-839`). |
| Unlit polygons shaded inside `polygon_color` | **Yes** — `unlit_polygon_keeps_base_color` asserts `polygon_color(..., true) == base` (`scene.rs:886-889`). |
| Degenerate normal uses lit colour | **Yes** — `degenerate_polygon_keeps_base_color` asserts `face_normal` None and `polygon_color == base` (`scene.rs:868-876`). |
| `unlit` flag mis-wired at call site (`collect_items`/`draw_polygon`) | **No** — see Finding 2 (Low). |
| Degenerate-normal polygon accidentally dropped from items | **No** — see Finding 3 (Low). |
| CW or collinear concave polygon mishandled | **No** — see Finding 1 (Low). |

The new tests exercise internal helpers (`polygon_color`, `polygon_shape`, `ear_clip`, `is_convex`)
directly rather than rendered output; that is fine for headless unit testing, and the statically
checked wiring in `draw_polygon`/`draw_items`/`collect_items` is correct. All 5 test names match the
pinned names in the plan.

### 6. Performance sanity — ✅

- `ear_clip` (O(n²)) is only reached through `polygon_shape` after `is_convex(points)` returns
  false (`scene.rs:250-253`); convex polygons never call it. `is_convex` is O(n).
- Polygon counts per frame in existing simulations are small: reaction ~32-gon surface + 12 side
  quads + 8-gon bowl + a few; geometry cylinder = 36 rim quads + 36-gon base, its sphere mesh =
  14×6 = 84 quads, other nets ≤ ~20 faces; acoustics 7 key quads; fire ~5 board quads + 12-gon cap
  + 3 flame triangles; dnacut petals are 4-gons + 12-gon disc; flow bodies tens of faces.
  Max n = 36. Even if every face were concave, 36²·(≤100) is trivial per frame.
- `polygon_item` clones `polygon.corners` into `world` per frame (`scene.rs:161`) to keep
  `collect_items`' one-item-per-primitive shape; tens of small Vecs/frame is negligible.
- Transparent/fill colour handling in `Shape::mesh`: `to_color32` builds a premultiplied `Color32`
  (`theme.rs:30-32` → ecolor `from_rgba_unmultiplied`, `color32.rs:133-149`), which is what epaint
  `Vertex.color` requires (`epaint-0.38.1/src/mesh.rs:27`); `uv: Pos2::ZERO == WHITE_UV`
  (`epaint-0.38.1/src/lib.rs:99`) and default texture `Managed(0)` has white at (0,0). So unlit
  translucent meshes alpha-blend correctly. ✓

## Findings

### Low — 1. `ear_clip` tests do not pin clockwise winding or collinear vertices
`crates/sci-viz/src/scene.rs:841-866` (test), `scene.rs:327-391` (impl).
The only ear-clip test uses the CCW L-shape (`concave_points`, `scene.rs:809-818`). The review
brief asks for CW and collinear cases; the code handles both (`scene.rs:334-336` reversal;
`scene.rs:298` and `scene.rs:346` collinear tolerance), which I verified by hand-tracing, but
nothing in the suite would catch a regression that removed the `signed_area` reversal or changed
the collinear thresholds. Not a defect; suggested follow-up if stricter coverage is wanted (plan
only pinned n−2 + area for one concave polygon, which is satisfied).

### Low — 2. `unlit` wiring is not asserted end-to-end by tests
`crates/sci-viz/src/scene.rs:886-906` (test), `scene.rs:110-114`, `scene.rs:221`, `scene.rs:231-233`,
`scene.rs:595-600`.
`unlit_polygon_keeps_base_color` checks `polygon_color(..., true) == base` and that
`collect_items` returns 2 items for one lit + one unlit polygon. It never asserts that the item
created from `scene.unlit_polygons` carries `unlit: true` (or that the resulting shape's fill is
the base colour). If `polygon_item(polygon, camera, rect, false)` were mistakenly used at
`scene.rs:111`, or `draw_polygon` hard-coded `false` at `scene.rs:600`, all 5 tests would still
pass. On-disk code is correct (`false` for `scene.polygons` at 103, `true` for
`scene.unlit_polygons` at 111, forwarded at 221 and 600).

### Low — 3. Degenerate normal "still drawn" is not directly pinned
`crates/sci-viz/src/scene.rs:868-876` (test).
`degenerate_polygon_keeps_base_color` only asserts `face_normal` is None and the colour equals
base; it does not assert that a degenerate-normal polygon still yields a draw item/shape (no
hole). Static check confirms `polygon_item` (`scene.rs:132-166`) has no area/normal filter, so it
is still collected and drawn with base fill, matching the pre-existing behaviour.

### Nit — 4. Stale `#[allow(dead_code)]` / comment on `lighting`
`crates/sci-viz/src/lib.rs:26-29`.
The comment says `face_normal`/`shade` are not called until Task 3/4 and the attribute suppresses
dead-code lints; with Task 3 landed, `face_normal` and `shade` are consumed by `scene.rs` (and
`adjust_value` is consumed inside `lighting::shade`), so the allow is now redundant. Harmless;
file untouched by Task 3 (mtime 11:34, Task 1).

### Nit — 5. `collect_items` capacity hint omits `unlit_polygons`
`crates/sci-viz/src/scene.rs:50-51`.
`Vec::with_capacity(spheres + lines + polygons)` does not include `scene.unlit_polygons.len()`
(or labels, pre-existing). At most a minor reallocation; no correctness impact.

### Note — 6. Convex fill gained a thin self-coloured stroke
`crates/sci-viz/src/scene.rs:251`.
Convex polygons are drawn with `Stroke::new(0.6, fill)` instead of no stroke; documented as
smoothing seams between adjacent faces. This is a deliberate, reasonable change within the plan's
"Shape::convex_polygon (AA)" requirement; it expands convex faces by ~0.3 px and for translucent
fills slightly double-blends along the outline. No action needed.

## Summary for the coordinator

Task 3 is **spec-conformant and approved**. Implementation on disk is complete and correct:
exact pinned signatures, world-space `face_normal`→`shade` lighting with degenerate fallback to
base colour without dropping the face, convex AA path vs. concave ear-clipped mesh, unlit polygons
through the same collection/sort path with lighting bypassed, unchanged existing tests/order/
`draw_images`. Ear-clip handles simple concave polygons, CW/CCW winding (via signed-area
reversal), collinear vertices, and terminates safely on broken input. Winding cannot cause dark
faces because `shade` is two-sided and no culling exists. Performance is fine (O(n²) ear-clip only
for concave polygons; ≤ ~100 small polygons/frame, max 36 corners). Verification measured:
fmt clean, clippy clean, sci-viz 37/37, workspace 375/375 (35 + 17 + 286 + 37). Remaining items
are Low test-coverage suggestions (CW/collinear ear-clip test; assert `unlit` item flag/rendered
fill; assert degenerate polygon still collected) and two cosmetic nits — none blocking.
