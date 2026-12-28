# Final Review Findings — rendering upgrade (T1–T6)

- Reviewer: fresh independent final reviewer (read-only on source; only this file written)
- Date: 2026-12-27
- Scope: `docs/superpowers/plans/2026-12-26-rendering-upgrade.md` (T1–T6),
  `docs/superpowers/specs/2026-12-26-rendering-upgrade-design.md`, ledger + all task reports/reviews,
  `crates/sci-viz/src/{lighting,scene,theme,lib}.rs`, `crates/sci-core/src/{output,lib}.rs`,
  `docs/superpowers/visual-audit-2026-12-27.md`, `README.md` rendering parts.
- Workspace: `/Users/weltgeist.ai/dev/yzak_adventure/science` (not a git repo).

## Verdict: **READY**

Every T1–T6 plan/spec deliverable is present on disk and consistent with the plan and spec. All three
verification gates pass on the final on-disk state (405 tests, 0 failed). No correctness bug was found
in the lighting math, polygon path, sphere paths (including the F1 front/back painter-order fix),
background/shadow rendering, or the data contract. No vacuous pinned test was found. The remaining
items are documentation/test-coverage nits and the already-recorded accepted deviations — none is
release-blocking (judgement on each recorded residual is in §5).

### Final-state note (concurrency)

`README.md` and `crates/sci-app/src/home.rs` were touched at 17:54 by the concurrent main-menu project
after T6 (README rendering section content unchanged; line numbers shifted +1 vs `task-6-report.md`,
and one unrelated menu sentence changed). Rendering files were unchanged during this review
(`scene.rs` 17:34, `theme.rs` 17:34, `lighting.rs` 11:18, `sci-core/output.rs` 11:16,
`sci-core/lib.rs` 17:38, `visual-audit` 17:48, `progress.md` 17:48). The full verification was run
twice: once at ~17:49 and again after the 17:54 edit (~17:56–18:02); both runs were all green.

---

## 1. Actual verification outputs

Run from `/Users/weltgeist.ai/dev/yzak_adventure/science` (2026-12-27).

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | **exit 0** (clean) |
| `cargo clippy --workspace --all-targets -- -D warnings` | **exit 0**, `Finished dev profile`, 0 warnings |
| `cargo test --workspace` | **exit 0**: sci-app **39** / sci-core **17** / sci-sims **300** (86.41 s first run, 115.78 s second) / sci-viz **49** / doctests 0 → **405 passed, 0 failed, 0 ignored** |
| Re-run of the three gates on final state after 17:54 README/home.rs edit | fmt exit 0, clippy exit 0, workspace **405 passed, 0 failed**, exit 0 |

No failure in any concurrently-edited file (`mitosis.rs` etc.) occurred in any run.

Targeted checks:

| Check | Result |
|---|---|
| `rg "shadows\|unlit_polygons\|Shadow\|SHADOW_ALPHA\|CANVAS_BG_CENTER" crates/sci-sims crates/sci-app` | **0 hits** — zero simulations declare the new fields (matches audit G1/G2 and README "当前模拟尚未声明") |
| Re-measure of README headless timings (warm build) | `co2_balloon_screen_renders_headlessly_through_full_reaction`: **0.28 s**; `simulation_screen_renders_headlessly_and_stays_open`: **0.68 s** (README says 0.11 s / 0.39 s — see Low-2) |
| Projected-convexity script (`/tmp/check_concavity.py`, independent of `scene.rs`) | geometry sphere gores 16×6 × 5 fold amounts = **480 projected polygons, 0 concave**; geometry caps 0 concave; flow sphere caps are zero-area degenerate (see Low-5) |
| `Cargo.toml` deps / lint | untouched (mtime 19 Dec); `sci-viz` deps = `sci-core` + `egui` only; `unsafe_code = "forbid"`; no new dependency |
| `TODO/FIXME/dbg!/println!` in rendering files | none |

Test breakdown (sci-viz 49 = camera 8, chart 4, histogram 2, inset 3, lighting 9, panel 2, scene 20, textures 1):
scene 20 = 3 pre-existing + 5 T3 + 5 T4 + 3 T4-fix + 4 T5. All pinned test names from the plan are
present verbatim (see matrix).

---

## 2. Coverage matrix (plan/spec deliverables)

| Task | Deliverable | On-disk evidence | Pinned tests | Status |
|---|---|---|---|---|
| **T1** | `lighting.rs`: constants `LIGHT_DIR/AMBIENT/DIFFUSE/SPECULAR/SHININESS/RIM/RIM_POWER`; `face_normal` (Newell, len<1e-6→None); `shade` (two-sided Lambert, normal flipped to viewer, Blinn-Phong, rim, hue-preserving white add); `adjust_value` (HSV V only, S<0.2 RGB proportional); `lib.rs` module | `lighting.rs:40-52` constants exact (`LIGHT_DIR=(-0.4511,-0.5513,0.7017)` len≈0.9999), `:57-70` face_normal, `:77-91` adjust_value, `:99-143` shade; `lib.rs:25` `pub(crate) mod lighting;` (stale `#[allow(dead_code)]` removed) | 9/9 present & pass: `lighting.rs:186-332` (winding, degenerate, non-planar, saturated hue, near-gray, specular, backface, flipped winding, adjust_value) | ✅ Delivered |
| **T2** | `Shadow { center, radius_x, radius_y, alpha }` (Debug, Clone, Copy, PartialEq); `Scene3D.shadows`, `Scene3D.unlit_polygons`; `Polygon` untouched; Scene3D literals unaffected | `output.rs:117-134` Shadow; `:149-152` fields; `:64-70` Polygon unchanged; `Scene3D` derives Default; all literal sites compile | 2/2: `output.rs:282-303` | ✅ Delivered (RED evidence in `task-2-report.md:55-72`) |
| **T3** | Polygon lighting (`face_normal`→`shade`, degenerate→base, not dropped); convex→AA `Shape::convex_polygon`, concave→`ear_clip`→`Shape::mesh`; `unlit_polygons` skip lighting, same depth sort; labels last; 5 tests | `scene.rs:166-178` unlit collection, `:196-230` polygon_item, `:447-509` draw_polygon/polygon_color/polygon_shape, `:528-548` is_convex, `:550-630` point_in_triangle/ear_clip, `:941-1012` draw_items | 5/5: `scene.rs:1231-1307` | ✅ Delivered (Low coverage gaps remain, see Low-3) |
| **T4** | `SMALL_SPHERE_PX=12`, `DETAIL_SPHERE_PX=40`, `MESH_SPHERE_BUDGET=300`; per-sphere mode; analytic path (ring respects alpha, alpha-0 no shape, highlight offset from camera basis); mesh path per-sphere `Shape::mesh`, per-vertex normals/shading premultiplied; front/back painter order (fix round); alpha-0 no budget slot; 5 + 3 tests | `scene.rs:14-70` constants/mode/budget, `:268-334` analytic, `:336-445` mesh (classify `:396-429`, sort `:430-436`), `:961-989` budget wiring; fix verified against independent ray tests in `task-4-fix-review-findings.md` | 5 pinned (`:1359-1654`) + 3 fix regressions (`:1713-1917`) all pass | ✅ Delivered |
| **T5** | `CANVAS_BG_CENTER=rgb(22,32,56)`, `CANVAS_BG_EDGE=rgb(8,12,24)`, `SHADOW_ALPHA=90`; 32-triangle vertex-colour radial fan; 16-gon world-XY shadow ellipse, height shrinks radius+alpha, drawn after background before all primitives; 4 tests | `theme.rs:8-18`; `scene.rs:21-27` constants, `:656-697` background_shape, `:699-746` falloff/ellipse, `:748-780` draw_shadows, `:924-930` order, `:953-955` shadows before items | 4/4: `scene.rs:1948-2195` | ✅ Delivered |
| **T6** | 18-sim visual audit; README「渲染与视觉」+ architecture/Polygon wording + measured count + coverage; T5 follow-ups (Shadow re-export, comment fix, doc link) | Audit `docs/superpowers/visual-audit-2026-12-27.md` 343 lines: 18 sections in catalog order (`crates/sci-sims/src/lib.rs:45-64`), each with 现状/影响/建议/是否单独开项目, G1–G5 (`:31-37`), P0–P3 table (`:327-339`); README `:1127-1151` section, `:617-621` architecture, `:773-777` Polygon, `:1163-1168` count 405 + coverage; T5 follow-ups: `sci-core/lib.rs:35` re-exports `Shadow`, `scene.rs:9` imports `sci_core::Shadow`, `scene.rs:699-705` falloff comment now states `H/(H+z)` (1 at z=0, halves at z=H, 1/3 at z=2H), `theme.rs:16` doc link `sci_core::Shadow` | 405 tests = README 405 (exact); README explicitly states shadows/unlit are not declared (`:1145`, `:1149`) — no false claim of visible use; README avoids claiming a current sim benefits from shadows/unlit | ✅ Delivered (two README accuracy nits, Low-1/Low-2) |

Cross-cutting spec constraints:

- Zero new deps; `unsafe_code = "forbid"`; `#![cfg_attr(not(test), deny(unwrap_used, expect_used, panic, todo, unimplemented))]` holds (clippy clean).
- Only allowed files touched: `sci-viz` `lighting.rs` (new), `scene.rs`, `theme.rs`, `lib.rs` (module reg);
  `chart.rs`/`histogram.rs`/`panel.rs`/`inset.rs`/`camera.rs` untouched; `sci-core/output.rs` + one-line
  `lib.rs` re-export (T5 L1 follow-up); audit + README. All simulation sources untouched by this feature.
- `collect_items` one-item-per-primitive and stable far→near sort unchanged; labels still pushed last;
  colours still computed at draw time (`ItemKind::Sphere.color` remains base colour).
- Painter order: per-sphere independent mesh, tested between two polygons (`scene.rs:1862-1917`).
- Alpha-0 spheres emit zero shapes (`scene.rs:277-279`, `:977-979`), ring `90*a/255` (`:306-317`).

---

## 3. Findings

### Critical
None.

### High
None.

### Medium
None.

### Low

**Low-1 — README claims contact-shadow test coverage for "非默认 alpha", but no test uses a non-default `Shadow.alpha`.**
- Evidence: `README.md:1167` lists "非默认 alpha" inside the contact-shadow coverage parentheses.
  All shadow tests pass `SHADOW_ALPHA` (`= 90`): `scene.rs:2018-2023`, `:2058-2062`, `:2103`, `:2145-2149`;
  no other `Shadow` construction exists outside `sci-viz/scene.rs` tests (`task-5-review-findings.md` L2
  records the same gap). The code does honour the per-shadow alpha (`scene.rs:728-730`), so this is a
  documentation/coverage claim mismatch, not a behaviour bug.
- Suggested fix (either): add a tiny test asserting e.g. `Shadow { alpha: 200, z: 0 }` → path fill
  `a() == 200`; or drop "非默认 alpha" from `README.md:1167`.
- Release-blocking: **No** (code correct by inspection; T5 review L2 already recorded it).

**Low-2 — README performance numbers predate the T4 F1 fix and are now ~2× optimistic.**
- Evidence: `README.md:1151` says "气球场景（约 3400 球）约 0.11 s、水场景（4800 球）约 0.39 s（开发构建）".
  Current warm-build measurements: 0.28 s and 0.68 s; `task-4-fix-review-findings.md:150` (post-fix)
  measured 0.23–0.24 s and 0.61 s. The numbers are from the pre-fix T4 report/review (0.11 s / 0.41 s).
  Still sub-second and fine; just stale.
- Suggested fix: refresh the two numbers or reword to a range ("约 0.2–0.3 s / 约 0.6–0.7 s").
- Release-blocking: **No**.

**Low-3 — T3 leftover test-coverage gaps (from `task-3-review-findings.md`, not closed).**
- `unlit_polygon_keeps_base_color` (`scene.rs:1286-1307`) checks `polygon_color(..., true) == base` and
  `items.len() == 2`, but never asserts the collected item's `unlit` flag or rendered fill. Mis-wiring
  `unlit: false` at `scene.rs:175`/`:1000` would not fail any test (code on disk is correct).
- `degenerate_polygon_keeps_base_color` (`scene.rs:1269-1277`) does not assert a zero-normal polygon
  still yields a draw item (no hole); static check of `scene.rs:196-230` confirms it is kept.
- No clockwise / collinear ear-clip test (`scene.rs:841-866` uses only the CCW L-shape); CW reversal
  (`:573-575`) and collinear handling (`:537`, `:585`) are untested.
- Release-blocking: **No** (plan pinned exactly the 5 tests, all present; implementation correct by
  inspection and hand-traced in the T3 review).

**Low-4 — T5 L2 defensive-branch tests not added (recorded residual).**
- Untested: shadow `alpha == 0` / effective-alpha rounding to 0 (`scene.rs:731-732`), behind-camera
  shadow vertex skipping (`:760-772`), non-finite `radius_y` / negative radii (`:714-721`), inset
  shadow ordering (`inset.rs:144` → `scene.rs:955`). Code is correct by inspection
  (`task-5-review-findings.md` L2); plan pinned exactly 4 tests, all present and strong.
- Release-blocking: **No**.

**Low-5 — README/audit/plan claim ear-clipping fixes visible concave shapes in current sims; current output has no visibly concave polygons.**
- Evidence: `README.md:1143` ("修复了旧版凸填充把凹形静默画错的 bug（圆锥展开扇形、退化球盖等）") and
  audit `:25`, `:174-175`. In code:
  - Geometry cone fan is pre-split into ≤180° convex blocks (`geometry/mod.rs:318-340`); sphere gores
    and caps are convex (my independent projected-convexity check over 16 gores × 6 bands × 5 fold
    amounts plus caps found 0 concave).
  - Wind-tunnel caps (`flow/bodies.rs:251-283`) are zero-area degenerate (ring at the pole + antipodal
    pole), not concave shapes; under projection they collapse to a line, so ear-clip yields invisible
    slivers at best.
  - `rg "polygons\.push"` shows only 7 files emit polygons at all (geometry, acoustics, fire, flow,
    dnacut, bacteria, reaction); none emits a visibly concave polygon today.
- Impact: ear clipping is a correct defensive fix with good unit tests, but its named "symptoms" are
  not observable in the current simulation set. Only a messaging accuracy issue.
- Release-blocking: **No**.

**Low-6 — Visual audit summary row G4 overstates ("7 个平面/剖面式模拟的多边形法线同向").**
- Evidence: `visual-audit-2026-12-27.md:12`, `:36` lists dnacut/basepair/mitosis/whalefall/delta/
  三套电路/键盘 as having coplanar polygon normals. In code, `basepair`, `mitosis`, `whalefall`,
  `delta`, `circuits`, `series_parallel`, `transformer` emit **no polygons at all** (spheres/lines/
  `SceneImage` only — cf. `rg "polygons\.push"`); among emitters only `dna_cut`, `sound_waves`
  (keys) and `bacteria` (single lock-body polygon) have all polygons coplanar; `fire`, `reaction`,
  `flow`, `geometry` have mixed normals. Individual per-simulation sections are mostly accurate, but
  G4 and the sentence "受光后所有面同向" in the circuits section (`:138`) are misleading.
- Impact: decision-support doc accuracy only; the conclusion "many scenes are flat 2D diagrams" still
  holds for spheres/lines.
- Release-blocking: **No**.

**Low-7 — Visual audit numeric slips.**
- `visual-audit-2026-12-27.md:64` says fire flame = "3 个共面三角形 + **8** 颗光晕球"; source has
  `FLAME_GLOW_COUNT = 6` (`fire/mod.rs:85`, loop `:348`).
- `visual-audit-2026-12-27.md:174-175` says the wind-tunnel cap is "**25** 个几乎重合的顶点 + 极点连成
  25 边形盖"; `sphere_mesh(3.0, 14, 6)` (`flow/bodies.rs:376`) builds `0..lons` = 14 ring points plus
  1 pole = **15** corners. (The spec Q2 "25 个重合点" is likewise stale.)
- `visual-audit-2026-12-27.md:33` says "4 个单测用到" shadows; 3 tests construct `Shadow`
  (`shadows_are_drawn_before_primitives`, `shadow_scales_and_fades_with_height`,
  `shadow_projects_to_a_flat_ellipse`); the 4th T5 test is background-only.
- Release-blocking: **No** (audit is a decision list; all main findings like `COLOR_LABEL = rgb(30,41,59)`
  at `metals/scene.rs:36`, fire spindle 14 beads, wind-tunnel `sphere_mesh(3.0,14,6)` and 420 smoke
  particles, `capsule_ring` at `biology/bacteria.rs:146`, 3000 delta grains, catalog order all check out).

**Low-8 — `backface_is_not_black` is a weak pin on the ambient term specifically.**
- Evidence: `lighting.rs:289-303` uses a normal perpendicular to the key light and view `+z`, where
  `n·v = 0` so the rim term alone is `RIM = 0.25`; the luminance threshold `AMBIENT * base` would still
  pass if the ambient contribution were removed. The test still pins the stated behaviour ("back face
  is not black"), and `flipped_winding_gives_same_diffuse` / `shading_preserves_*` are strong.
- Optional hardening only; release-blocking: **No**.

**Low-9 — Trivial / informational code nits (all recorded, no action needed).**
- `collect_items` capacity hint omits `unlit_polygons` (`scene.rs:112-113`) — minor realloc only.
- Convex polygons carry a 0.6 px self-coloured AA stroke (`scene.rs:490`, `:494`) — documented seam smoothing.
- `task-4-fix-report.md:7` says the existing 42 sci-viz tests "未改动任何断言" though F3/F4 added
  assertions inside existing tests (fix review M1); no assertion was weakened or deleted.
- `task-1-report.md:36-39` notes the T1 RED output was not captured (account limit interruption); all 9
  pinned tests exist, pass, and are meaningful (checked individually in this review).

### Info — accepted deviations / recorded residuals (judged non-blocking)

- Square background corners instead of old 8 px rounding (N2); spec goal "底部略暗" not implemented
  because Q4/plan pin the centre→edge radial fan (N3); `draw_images` sits between background and
  shadows (N4, keeps images bottom-most and shadows visible over ground textures); `scene_bounds`
  ignores shadows (N5, inset auto-framing only); shadow falloff `4/(4+z)` is a non-pinned, monotonic,
  documented choice (test pins strict monotonicity, not the formula); mesh-sphere near-plane clipping
  drops triangles using clipped vertices (F6); budget is per `draw_items` call (main + inset each 300,
  F7); degenerate pole triangles kept (24/48) to preserve vertex/index counts.
- Spec drift only in stale text: spec "工程修正" (`:44-51`) still says `SPHERE_MESH_BUDGET = 400` and a
  single batched mesh, superseded by builder-check Q1/Q5 (`:93-99`, `:125-130`, budget 300, per-sphere
  mesh). Code follows Q5 and the plan.
- `task-6-report.md`/`progress.md` README line numbers are now +1 (1127-1151, 617-621, 1163-1168) due to
  the 17:54 concurrent main-menu edit; rendering content unchanged.
- Terminal has no screenshot capability; audit is code-level only and says so (`audit:6-7`); images in
  `docs/images/` are pre-upgrade and not referenced as new results.

---

## 4. Spec / Review-Focus conformance (independent checks)

- Review Focus 1 (teaching colours): constants and `shade`/`adjust_value` match the pinned formulas;
  T1 hue/RGB tests pass; no hue-shifting path found (white add restores base H, clamps S ≤ 1.15·base S;
  near-gray uses ratio-preserving scaling).
- Review Focus 2 (degenerate geometry): `face_normal` returns `None` for coincident/collinear and
  non-finite input; `polygon_color` returns base colour; `polygon_item` never filters on area → face
  kept. Verified `lighting.rs:57-70`, `:473-475`, `scene.rs:196-230`.
- Review Focus 3 (two-sided lighting): `abs(n·l)` diffuse and normal flip toward viewer for
  specular/rim (`lighting.rs:104-112`); exact equality test for flipped winding.
- Review Focus 4 (painter order): each mesh sphere is its own `Shape::Mesh`; order test with two
  polygons passes (`scene.rs:1862-1917`); back-facing triangles emitted before front-facing; independent
  ray simulation in `task-4-fix-review-findings.md` shows 0/30372 pixels last-covered by a back face.
- Review Focus 5 (transparent anchor): alpha-0 spheres emit nothing in both modes; ring scales
  `90*a/255`; test asserts `shapes.is_empty()`.
- T5 follow-ups: `sci_core::Shadow` re-export (`sci-core/lib.rs:35`), `scene.rs:9` import, `theme.rs:16`
  doc link, `scene.rs:699-705` accurate reciprocal-falloff comment — all verified.

---

## 5. Judgement on recorded non-blocking residuals

| Residual | Release-blocking? | Reason |
|---|---|---|
| T4 fix-report Minor wording (`task-4-fix-report.md:7`) | No | No code effect; assertions strengthened, none weakened |
| T5 L2 optional tests (alpha-0 / behind-camera / non-finite / non-default alpha / inset order) | No | Code correct by inspection; plan pinned only 4 tests; only README's "非默认 alpha" coverage phrase is inaccurate (Low-1) |
| N2 square corners vs rounded | No | Cosmetic 8 px; accepted in T5 review |
| N5 `scene_bounds` ignores shadows | No | Inset auto-framing only; zero sims declare shadows; pre-existing function also ignores polygons |
| Falloff formula `4/(4+z)` non-pinned | No | Spec/plan left formula open; monotonic, documented, unit-tested for monotonicity |
| T3 Low coverage gaps; README perf numbers; audit G4/count slips; ear-clip "symptoms" messaging | No | Documentation/test-coverage only; implementation and all pinned tests are correct |

**Final: READY.** Recommended (optional, non-blocking) follow-ups before the next rendering project:
fix the two README accuracy points (Low-1, Low-2), correct the audit G4/count slips (Low-6, Low-7),
and consider adding the T3/T5 optional tests while touching `scene.rs` next time.
