# Task 5 review findings — background gradient + contact shadows

**Reviewer:** fresh independent reviewer (read-only on source; only this file written)
**Date:** 2026-12-27
**Scope:** Task 5 of `docs/superpowers/plans/2026-12-26-rendering-upgrade.md`
(`theme.rs` constants, `scene.rs` `background_shape` / `shadow_ellipse` / `draw_shadows` /
`draw_items` ordering / 4 pinned tests / shared `rendered_shapes` helper).
**Workspace:** `/Users/weltgeist.ai/dev/yzak_adventure/science` (not a git repo)

## Verdict: **Approved**

No High, Medium or blocking Low findings in Task 5's own changes. All pinned constants,
behaviour, ordering, geometry and tests are correct and non-vacuous. Findings below are
1 pre-existing out-of-scope API gap (Task 2), optional test-coverage gaps, and documentation /
accepted-deviation nits. None require changes inside Task 5's files to accept the task.

---

## Findings by severity

### High

None.

### Medium

None.

### Low

**L1 — `Shadow` is not re-exported at the `sci_core` crate root (pre-existing Task 2 omission; out of Task 5 scope).**
- Evidence: `crates/sci-core/src/lib.rs:33-39` re-exports every other output contract type
  (`Sphere`, `Polygon`, `Label`, `Line`, `InsetScene`, `SceneImage`, …) but not `Shadow`.
  `Shadow` exists only at `crates/sci-core/src/output.rs:124`; `output` is `pub` so the path
  `sci_core::output::Shadow` works.
- Task 5 correctly avoided touching `sci-core` (scope: only `sci-viz` `scene.rs` + `theme.rs`)
  and imported via `use sci_core::output::Shadow;` (`crates/sci-viz/src/scene.rs:9`).
  Report `task-5-report.md` §7 already flags this.
- Impact: any future simulation writing `use sci_core::{Scene3D, Shadow, …}` (the pattern used
  for every other contract type) will fail to compile. No simulation uses shadows yet, and the
  workspace compiles and tests cleanly today.
- Recommendation (follow-up / Task 6, one line): add `Shadow` to the `pub use output::{…}`
  list in `crates/sci-core/src/lib.rs`, then optionally switch `scene.rs:9` to
  `sci_core::Shadow`. Not a Task 5 blocker.

**L2 — Pinned tests do not cover several defensive skip branches / non-default alpha / inset path.**
- Implementation verified correct by inspection, but the 4 pinned tests only exercise the happy
  paths plus NaN-center and zero-`radius_x` (`scene.rs:2184-2194`). Not covered by any test:
  - input `Shadow.alpha == 0` and post-falloff rounding to 0 → skipped (`scene.rs:728-732`);
  - non-finite `radius_y` / negative radii (`scene.rs:714-721`);
  - a shadow vertex behind the camera (`camera.project` returns `None` at `camera.rs:258`,
    `draw_shadows` skips the whole shadow at `scene.rs:760-772`);
  - non-default `Shadow.alpha` (e.g. 200) honoured instead of `SHADOW_ALPHA` (code uses
    `f32::from(shadow.alpha)` at `scene.rs:728` — correct);
  - shadow ordering in an **inset** scene (shared `draw_items` at `crates/sci-viz/src/inset.rs:144`
    → `crates/sci-viz/src/scene.rs:955`; correct by inspection);
  - `background_shape` `None` branch for degenerate rect (`scene.rs:668-677`) is unreachable via
    `draw_scene` because `draw_scene_internal` guards first (`scene.rs:917-923`).
- The plan pinned exactly 4 tests and all 4 exist and are strong; these are optional hardening
  gaps, not missing requirements.

### Nits (non-blocking)

**N1 — Inaccurate doc comment on `shadow_falloff` (`crates/sci-viz/src/scene.rs:700-701`).**
- Comment says "halving every `SHADOW_FALLOFF_HEIGHT` world units", but the formula
  `H / (H + z)` is reciprocal, not exponential: `z = 4 → 0.5`, `z = 8 → 1/3` (not 0.25).
  The constant's own doc (`scene.rs:26-28`, "at which a shadow's radius and opacity halve") and
  the test (0 / 2 / 8 strictly decreasing, `scene.rs:2067-2097`) are correct. Fix wording to
  "halves at `z = SHADOW_FALLOFF_HEIGHT`" whenever convenient.

**N2 — Square background corners replace the old 8 px rounding.**
- Old: `rect_filled(rect, 8.0, CANVAS_BG)`; new: fan mesh clipped to square `rect`
  (`scene.rs:924-925`). Plan/Q8 pins the 32-triangle fan, which cannot itself round corners;
  `sci-app` draws the canvas with `CentralPanel::no_frame()` and no rounded frame
  (`crates/sci-app/src/simulation.rs:162-228`), so the difference is a cosmetic 8 px corner.
  Already documented in `task-5-report.md` §6.1. Accepted.

**N3 — Spec goal "底部略暗" not implemented.**
- Design goal line 40 mentions "径向渐变 + 底部略暗", but builder-check Q4 and plan Task 5 pin
  "中心亮 → 边缘暗" radial fan only. Implementation follows the binding Q4/plan ruling.
  Documented in `task-5-report.md` §6.2. Accepted.

**N4 — `draw_images` sits between background and shadows.**
- Order in `draw_scene_internal` (`scene.rs:924-930`): background → `draw_images` → `draw_items`
  (shadows → primitives) → hint. Spec Q4 says "shadows first after background"; global constraint
  says `draw_images` stays the bottom-most scene layer. Current order keeps images lowest and
  puts shadows on top of ground textures (so contact shadows remain visible over painted ground)
  while staying under all 3D primitives. No simulation declares both images and shadows today.
  Documented in `task-5-report.md` §6.4. Accepted.

**N5 — `scene_bounds` ignores `shadows` (`crates/sci-viz/src/camera.rs:61-118`).**
- Only used for inset auto-framing; a shadow much larger than the framed spheres/lines could be
  partly outside the inset view. `camera.rs` is explicitly outside the spec's allowed files
  (constraint 3) and no simulation declares shadows yet. Optional future note.

---

## What I independently verified

### 1. Pinned constants (exact)

`crates/sci-viz/src/theme.rs`:
- `:10` `pub const CANVAS_BG_CENTER: Color32 = Color32::from_rgb(22, 32, 56);` — matches plan.
- `:12` `pub const CANVAS_BG_EDGE: Color32 = Color32::from_rgb(8, 12, 24);` — matches plan.
- `:18` `pub const SHADOW_ALPHA: u8 = 90;` — matches plan.
- Old `CANVAS_BG` (`:8`, rgb(10,16,30)) kept for API compatibility; no remaining production
  reference in the workspace (import at `scene.rs:7` uses only CENTER/EDGE).
- `theme` module is `pub` (`crates/sci-viz/src/lib.rs:24`), so all three constants are reachable.

### 2. Background fan geometry & colour

`background_shape(rect)` at `scene.rs:662-698`:
- Returns `None` for non-finite / non-positive rect; builds `egui::Mesh::default()` with
  1 centre vertex + 32 rim vertices and 32 triangles (indices `0, 1+i, 1+(i+1)%32`), 96 indices:
  33 vertices / 96 indices / 32 triangles as pinned.
- Centre vertex at `rect.center()`, colour `CANVAS_BG_CENTER`; rim vertices colour
  `CANVAS_BG_EDGE`; both opaque (`from_rgb`, alpha 255), so premultiplied == straight and the
  epaint premultiplied-alpha caveat does not apply.
- Rim radius `half_diagonal / cos(π / 32)` (`scene.rs:674`): the 32-gon's apothem equals
  `half_diagonal`, so its inscribed circle contains all four rect corners (minimum corner
  margin on viewport 800×600 ≈ 0.48 px; ≥ 0 on worst-case aspect).
- Drawn first, clipped: `painter.with_clip_rect(rect).add(background)` (`scene.rs:924-925`),
  before `draw_images` and `draw_items`.
- epaint untextured-mesh check (external source read): `Mesh::default()` → `TextureId::
  Managed(0)` (font atlas) and the code uses `uv = Pos2::ZERO`; epaint's
  `WHITE_UV = pos2(0.0, 0.0)` and `TextureAtlas::new` explicitly makes pixel (0,0) fully white
  with clamping sampler, so the mesh renders as pure vertex colours with no texture artefact.
  `Shape::mesh`'s debug validity only requires indices < vertex count, which holds.

Independent Python recomputation of the fan (same formula, 32 triangles):
- 800×600: r = 502.419 px, apothem = r·cos(π/32) = 500.000 = half diagonal.
- Dense coverage test (51×51 grid samples + 4 corners + centre) over 6 rects
  `(0,0,800,600)`, `(0,0,300,200)`, `(10,20,1234,567)`, `(0,0,100,1000)`,
  `(0,0,1000,100)`, `(5.5,7.25,900.75,400.5)`: **0 uncovered samples** in every rect.
- Luma (2126·R + 7152·G + 722·B): centre 316068 (31.6068) > edge 120160 (12.0160); per-channel
  deltas +14, +20, +32. Centre strictly brighter than rim.

### 3. Contact shadows

Constants (`scene.rs:23-28`): `BACKGROUND_FAN_TRIANGLES = 32`, `SHADOW_SIDES = 16`,
`SHADOW_FALLOFF_HEIGHT = 4.0` (plan left these unpinned except 32 triangles/16-gon; self-chosen
and documented in `task-5-report.md` §3).

`shadow_falloff` (`scene.rs:702-705`): `H / (H + z)` with `z` clamped to 0; monotonic
decreasing in `z ≥ 0`, `z = 0 → 1`, `z = 4 → 0.5`.

`shadow_ellipse` (`scene.rs:713-746`):
- Rejects non-finite centre/radii and `radius_x <= 0 || radius_y <= 0` (`:714-721`).
- `radius_x/y` and alpha scaled by the same falloff (`:722-730`), preserving aspect ratio.
- `alpha == 0` (input 0 or rounded effective 0) → `None` (`:731-732`), as are non-finite scaled
  radii.
- 16 vertices at angles `i·TAU/16`, `(center.x + rx·cos, center.y + ry·sin, 0.0)` — an ellipse
  in the world XY ground plane (`z = 0`), `center.z` used only as height (`:734-744`).

`draw_shadows` (`scene.rs:753-780`):
- Projects each world vertex with `camera.project`; any `None` (behind camera: depth ≤
  `NEAR_PLANE = 0.05`, `camera.rs:9,258`) or non-finite screen pos skips the whole shadow
  (`:760-770`); then draws `Shape::convex_polygon(points, Color32::from_rgba_unmultiplied(0,0,0,
  alpha), Stroke::NONE)` (`:774-778`). epaint's `fill_closed_path` reverses winding if
  `cw_signed_area < 0`, so either screen winding fills correctly; AA feathering is outward from
  the polygon with transparent black, no artefact.
- `alpha` is the per-shadow effective value, never clamped to `SHADOW_ALPHA`: non-default
  `Shadow.alpha` is honoured (`:728`). `SHADOW_ALPHA` is the documented nominal/ground default
  for simulations only (`theme.rs:13-18`), matching the plan's pinned constant.

Ordering (`scene.rs:909-1012`):
- Main: background (`:924-925`) → `draw_images` (`:927-929`) → `draw_items` (`:930`), where
  `draw_shadows(&clipped, …)` runs **before** `collect_items` and before any item draw
  (`:953-955`, `:969-1011`); hint drawn last (`:931-939`). Labels remain depth-sorted items
  exactly as before (Task 5 did not touch `collect_items` or item draw order).
- Inset: `paint_inset` draws its own background/title/caption, then calls the same `draw_items`
  (`crates/sci-viz/src/inset.rs:143-144`) → shadows after inset background, before all inset
  primitives. Inset background itself stays flat per Q8 (inset.rs untouched).
- Shadows are not in `collect_items` / depth sorting; "one item per primitive" structure intact.
- `draw_shadows` gets the `clipped` painter (`draw_items` `:953-955`), so shadows clip to
  `rect` in both main and inset.

Independent Python recomputation of the shadow math (same formula, `H = 4.0`):
- `Shadow{alpha: 90, rx: 4, ry: 2}`:

  | z | falloff | rx | ry | alpha |
  |---|---|---|---|---|
  | 0 | 1.00000 | 4.0000 | 2.0000 | 90 |
  | 0.5 | 0.88889 | 3.5556 | 1.7778 | 80 |
  | 2 | 0.66667 | 2.6667 | 1.3333 | 60 |
  | 4 | 0.50000 | 2.0000 | 1.0000 | 45 |
  | 8 | 0.33333 | 1.3333 | 0.6667 | 30 |
  | 16 | 0.20000 | 0.8000 | 0.4000 | 18 |
  | 100 | 0.03846 | 0.1538 | 0.0769 | 3 |
  | 1e6 | ~0 | ~0 | ~0 | 0 (skipped) |

  Strict decrease verified for z ∈ {0, 0.1, 0.5, 1, 2, 3, 4, 8, 16}.
- Non-default alpha 200: z = 0 → 200, 2 → 133, 4 → 100, 8 → 67 (uses input alpha).
- `z = 3`, `center=(1,-2,3)`, `rx=4`, `ry=2`: falloff 4/7, rx 2.285714, ry 1.142857,
  alpha 51, 16 vertices, all `z == 0`, mean (1, −2), aspect 2.0 = 4/2, max ellipse residual
  4.4e-16, max_x 2.2857 < input 4. Matches `shadow_projects_to_a_flat_ellipse`'s geometry.
- Because `shadow_ellipse` emits world points at `z = 0`, the only projection is
  `camera.project` in `draw_shadows`; with all vertices in front of a camera not lying in the
  ground plane, the perspective image of the convex 16-gon stays convex and `convex_polygon` is
  valid.

### 4. Pinned tests (names exact, non-vacuous)

All 4 exist in `crates/sci-viz/src/scene.rs:mod tests`:

| Pinned name | Location | Would fail on old code / wrong impl |
|---|---|---|
| `background_is_drawn_as_a_gradient_fan` | `:1948-2007` | Old code has no mesh/constants (compile fail). Fails if first shape not mesh (e.g. old flat Rect), ≠ 32 triangles (96 indices), ≠ 33 vertices, triangles don't all use centre vertex 0, centre pos ≠ `rect.center()`, centre colour ≠ `CANVAS_BG_CENTER`, any alpha ≠ 255 (catches premultiplied mistake), rim ≠ `CANVAS_BG_EDGE`, luma not brighter, or any of 4 corners+centre not covered by a fan triangle (catches circumradius = half-diagonal bug). |
| `shadows_are_drawn_before_primitives` | `:2009-2054` | Fails if background not first; if no translucent black `Path` (no shadow drawn / wrong colour); if shadow index ≠ 1 (drawn after images/primitive) or not < first `Circle`; if not 16 points or fill alpha ≠ `SHADOW_ALPHA`. |
| `shadow_scales_and_fades_with_height` | `:2056-2141` | At z = 0/2/8 asserts strict shrink of world rx & ry and alpha, z=0 equality with input radii and `SHADOW_ALPHA` (catches constant radius/alpha, wrong ground alpha, wrong direction); end-to-end `draw_scene` path bounding-box width/height shrink and `fill.a()` drop (catches geometry/alpha computed but not wired to drawing). |
| `shadow_projects_to_a_flat_ellipse` | `:2143-2195` | Asserts 16 vertices, all z = 0 (±1e-6), centroid = (cx, cy), radii shrink with height, aspect ratio preserved (catches circle-instead-of-ellipse / swapped axes), every vertex on axis-aligned ellipse, NaN centre and zero radius → `None` (catches NaN geometry). |

Notes on the helper: `all_rendered_shapes` (`:1920-1931`) renders via `draw_scene` and returns
all shapes including the background; `rendered_shapes` (`:1345-1357`) removes only the **first**
shape if it is a `Mesh` with exactly `BACKGROUND_FAN_TRIANGLES + 1 = 33` vertices and
`BACKGROUND_FAN_TRIANGLES * 3 = 96` indices. A mesh sphere has 117 (12×8) or 425 (24×16)
vertices, so no legitimate primitive can be masked; if the background fan or ordering regresses
the helper stops matching and affected tests fail (loud, not silent).

### 5. The 5 existing tests using `rendered_shapes` — still assert what they did

Test bodies were not altered; only the helper's first-shape filter was added (consistent with
`task-5-report.md` §4 and Task 4's own descriptions in `task-4-report.md` / `task-4-fix-report.md`):

| Test | Use | Previous meaning | Now |
|---|---|---|---|
| `small_spheres_use_analytic_path` `:1402` | all shapes not `Mesh` | background was a `Rect`, never a `Mesh` | background fan removed; still asserts full-frame primitive draw emits no mesh. Sphere meshes (117+ verts) would not be stripped. |
| `large_spheres_use_mesh_path` `:1459` | `Mesh` count == 2 | background was `Rect`, count = 2 sphere meshes | fan stripped, count = 2 sphere meshes; asserts "each large sphere its own mesh" unchanged. |
| `mesh_budget_falls_back_to_analytic` `:1645` | `Mesh` count == 300 | background was `Rect`, count = 300 | fan stripped, count = 300; end-to-end budget assertion unchanged. |
| `transparent_spheres_do_not_consume_mesh_budget` `:1847` | `Mesh` count == 300 and no `Circle` | background was `Rect`, not `Mesh`/`Circle` | fan stripped; both assertions unchanged. |
| `mesh_sphere_keeps_painter_order_with_polygons` `:1887` | filter `Mesh | Path` → `[Path, Mesh, Path]` + colours | background was `Rect`, filtered list had 3 | fan (Mesh) stripped before filtering; 3 shapes remain; far polygon / mesh sphere / near polygon order and red/blue fills unchanged. |

No weakening found. Other scene tests use `collect_items` or `render_scene` (no shape counting)
and are unaffected. No other test in the workspace asserts sci-viz shape counts.

### 6. Other checks

- `inset.rs` untouched, no gradient there (Q8); inset `scene_rect` is inset from title/caption
  (`inset.rs:136-139`), so shadows/primitives do not cover chrome.
- No `unsafe`, no `unwrap`/`expect`/`panic` in new non-test code; `clippy -D warnings` clean
  including the crate's `deny(clippy::unwrap_used, …)`.
- Hint remains after primitives at `scene.rs:931-939`; `draw_images` unchanged relative to
  background; clip-rect intersection via `Painter::with_clip_rect`.
- `cargo check --workspace --all-targets` passes (Shadow re-export not required by any current
  caller).

---

## Actual command outputs

Run on 2026-12-27 from `/Users/weltgeist.ai/dev/yzak_adventure/science`:

```
$ cargo fmt --all -- --check
EXIT=0

$ cargo clippy -p sci-viz --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.17s
EXIT=0

$ cargo test -p sci-viz
test scene::tests::background_is_drawn_as_a_gradient_fan ... ok
test scene::tests::shadow_projects_to_a_flat_ellipse ... ok
test scene::tests::shadows_are_drawn_before_primitives ... ok
test scene::tests::shadow_scales_and_fades_with_height ... ok
test result: ok. 49 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
   Doc-tests sci_viz: 0 passed; 0 failed
EXIT=0

$ cargo fmt -p sci-viz -p sci-core -- --check
(no output) EXIT=0

$ cargo check --workspace --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 3.21s
EXIT=0

$ cargo test -p sci-core
test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
EXIT=0
```

Concurrency note: an earlier `cargo fmt --all -- --check` (first run) exited 1 with diffs only
in `crates/sci-sims/src/metals/mod.rs` (unrelated, another agent's metal project); a re-run a
few minutes later exited 0 with no diff (that file was formatted by its owner). Task 5's files
(`crates/sci-viz/src/scene.rs`, `crates/sci-viz/src/theme.rs`) were clean throughout
(`cargo fmt -p sci-viz -p sci-core -- --check` exit 0 in both runs).

I did not run the full `cargo test --workspace` (sci-sims test suite takes minutes under
concurrent load); `cargo check --workspace --all-targets` and `cargo test -p sci-viz` /
`-p sci-core` independently confirm Task 5's code and the workspace compile. Final full
workspace run remains for the coordinator / Task 6 gate.

---

## Summary for coordinator

- **Task 5 verdict: Approved.**
- Constants exact (`theme.rs:10,12,18`); 32-triangle 33-vertex 96-index opaque vertex-coloured
  fan (centre rgb(22,32,56) > rim rgb(8,12,24)), covers whole rect, drawn first and clipped
  (`scene.rs:662-698, 924-925`).
- Shadows drawn after background (and images) and before every primitive in both main
  (`scene.rs:930, 955`) and inset (`inset.rs:144`) paths; 16-gon world-XY ellipse, falloff
  `4/(4+z)` shrinks radius and alpha; alpha-0 / degenerate / behind-camera skipped.
- 4 pinned tests exist, pass, and are non-vacuous; `rendered_shapes` filter does not weaken the
  5 existing tests (all still assert the same invariants).
- Follow-up (not blocking Task 5): re-export `Shadow` in `crates/sci-core/src/lib.rs:33-39`
  (Task 2 omission); optionally fix `scene.rs:700` "halving every 4 units" comment and add
  tests for alpha-0 / behind-camera / non-default-alpha / inset shadows.
