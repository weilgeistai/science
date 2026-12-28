# Task 6 Review Findings — F-16 + J-20 refinement + thinner smoke lines

**Reviewer:** fresh independent reviewer (read-only on source; only this file written)
**Date:** 2026-12-27
**Scope reviewed:** `crates/sci-sims/src/flow/bodies.rs`, `crates/sci-sims/src/flow/mod.rs`; brief / report / ledger.

## Verdicts

| | Verdict |
|---|---|
| **Spec compliance** | **✅ PASS** — every pinned requirement and the appended requests (#2 realism/NACA wings, #3 thinner smoke) are implemented and verified; no requirement violated. |
| **Quality** | **Approved** — 0 Critical, 0 Important, 6 non-blocking Minor items + 6 Info/follow-ups. No correctness, test, physics or visible-detachment defect. The J-20 canted-fin root undercut and the F-16 long canopy are the two most visible realism deltas if the coordinator wants an optional polish pass before T7. |

---

## Commands run (all green)

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy -p sci-sims --all-targets -- -D warnings` | exit 0 (`Finished`, 0 warnings) |
| `cargo test -p sci-sims flow` | **47 passed; 0 failed** (280 filtered) |
| `cargo test -p sci-sims` | **327 passed; 0 failed** (73 s; doc-tests 0) |

Independent verification harness (outside the repo, path-linked to the current workspace): `/tmp/t6check/proj` (geometry/components/roots/smoke bins + z-buffered headless renders using `sci_viz::Camera3D`; images in `/tmp/t6check/png/`). Renders inspected: F-16/J-20 default, front/rear 3/4, side profiles, top, under, nose/tail close-ups, rear view.

---

## Independent measurements (recomputed from live `profiles()`, not copied from report)

### Profiles / budget
- 14 ids, order unchanged: `cube, tetrahedron, octahedron, pyramid, cylinder, cone, sphere, race_car, van, airliner, f16, j20, rocket, airfoil`.
- Face counts: race_car 393, van 309, airliner 374, **f16 389**, **j20 397**, rocket 77, airfoil 20, sphere 240, cylinder 26, cone 25, others 4–8 → **TOTAL 2273 ≤ 3200**.
- Headroom for T7/T8/T9: **927 faces** (= 3200 − 2273).

### F-16 (`bodies.rs:1546-1935`)
| Check | Measured |
|---|---|
| faces / materials | 389; aligned; 6 distinct: Body 255, Glass 42, Dark 40, Engine 12, StripeRed 26, StripeBlue 14 |
| `color / cd_base / streamline / nose_angle` | STEEL(148,163,184) / 0.45 / 0.62 / `Some(0.0)` |
| parts | 3 coarse blocks (fuselage cylinder `r0.58 x−3.40..3.85`; wing slab `z−0.06..0.10`; fin slab `z0.35..2.45`), independent of render mesh |
| world bbox | L 13.446 × span 8.843 × H 4.285; **span/L 0.6576** (real 0.661), H/L 0.3187 (real 0.338) |
| `body_sdf(0,0,0)` | −0.6911 (inside) |
| planarity / convex / dup | max Newell deviation 8.57e-6; nonconvex 0; dup faces 0; min area 2.187e-3 (nose tip cap, non-degenerate); min edge 0.0140; **no zero-radius end** (nose r=0.02) |
| 45° yaw/tilt fit | max \|y\| 4.889, max \|z\| 5.871 (< 10) |
| airfoil wings | NACA 0006 `naca4_loop`+`wing_from_airfoil`; 48 Body triangles (24 R + 24 L); wingtip z-thickness **0.0577 world** (flat plate = 0) |
| single fin | high-z (z>1.9·scale) 96 verts; max \|y\| **0.078 world** ≤ 0.4·scale = 0.54; fin StripeRed reaches z 2.45, StripeBlue tip present |
| Mach 2 output | 2102 lines (< 3000) |

### J-20 (`bodies.rs:1937-2345`)
| Check | Measured |
|---|---|
| faces / materials | 397; aligned; 6 distinct: Body 299, Glass 34, Dark 40, Engine 20, StripeRed 2, StripeBlue 2 |
| `color / cd_base / streamline / nose_angle` | STEEL(148,163,184) / 0.42 / 0.75 / `Some(0.0)` |
| parts | 4 coarse blocks (fuselage cylinder `r0.62 x−3.00..4.40`; wing slab; canted left/right fin slabs 22.8°), independent of render mesh; **4 > 3** |
| world bbox | L 14.040 × span 8.776 × H 4.055; **span/L 0.6251** (real 0.662), **H/L 0.2888** (real 0.218) |
| `body_sdf(0,0,0)` | −0.7563 (inside) |
| planarity / convex / dup | max Newell deviation 3.69e-7; nonconvex 0; dup faces 0; min area 2.187e-3; min edge 0.0140; **no zero-radius end** (nose r=0.02, sting r 0.024/0.020) |
| 45° yaw/tilt fit | max \|y\| 5.543, max \|z\| 5.747 (< 10) |
| airfoil wings | NACA 0006 `naca4_loop`+`wing_from_airfoil`; 64 Body triangles (32 R + 32 L); wingtip z-thickness **0.0688 world** |
| canted twin fins | high-z 64 verts; min \|y\| **1.532 base = 2.068 world** > 0.9·scale = 1.215; +y 32 / −y 32; fins at y ±0.72→±1.55 over z 0.28→2.25 (22.8° cant) |
| Mach 2 output | 2142 lines (< 3000) |

### Smoke / line widths (`mod.rs`)
- `emit_body` outline: `mod.rs:702` width **0.07** (T5); T6 did not touch.
- `emit_smoke`: trail `Line.width = 0.07` (`mod.rs:725`), dot `Sphere.radius = 0.10` (`mod.rs:730`).
- Vortex arcs 0.28 (`mod.rs:404`), arrow heads 0.32 (`mod.rs:426`); tunnel 0.30/0.14/0.12/0.26 (`mod.rs:614,625,635,646,659,666,673`); shock 0.12/0.07 — **all unchanged**.
- Live output at default wind, 10 steps: F-16 1976 lines at 0.07 = **1556 face-edge outlines + 420 smoke trails**; 420 spheres all radius 0.10; J-20 2016 lines at 0.07 = 1596 + 420; 420 dots 0.10. Cube at 300 steps: vortex 0.28 (10) + 0.32 (2); tunnel widths intact; spheres 0.10 only. F-16 Mach~2: 2102 lines; J-20 Mach~2: 2142 lines.

### Component / attachment audit (connected-component + ray inside + point-triangle distance, base units unless noted)
- **F-16**: 18 render components. Wings root 12/12 verts inside fuselage; LERX 6/6; fin 12/12; pitot 6/12 inside; canopy 20/40, windscreen 6/16, frame 6/16, intake outer 12/30, intake inner 8/22, nozzle outer 5/24 attached (some verts inside fuselage; min surface dist ≤0.02). **Stabilators: 5/8 root verts inside; 3 outside (x 3.486/3.750) at 0.039–0.082 base = 0.053–0.111 world** from fuselage. **Wingtip rails: 0 inside, 0.015 base = 0.020 world from wing tip.** Dark nozzle inner cone is freestanding inside the outer shell (0.100 base from fuselage; hidden; concentric).
- **J-20**: 24 render components. Canards 8/8 root verts inside; wings 16/16; ventral fins 6/6; canopy 22/40; inlets outer 12/24, inner 8/16; nozzle outers 5/20; sting touches body rear cap (0.000); nose/body overlap (min dist 0, 7/6 verts inside each other). **Canted fins: 3/8 root verts inside (LE at 2.10, upper root at 2.342 & 2.925), 5/8 outside: gaps 0.039, 0.052, 0.118, 0.144, 0.178 base = 0.053, 0.071, 0.159, 0.194, 0.240 world (max at trailing root x=3.75); attached only over the forward ~half of the root.** Livery red patches 0 inside, 0.026 base = 0.035 world off surface; blue patches 0.001 base (touch/intersect fin root).
- No component is fully floating; no see-through holes; no duplicate faces.

---

## Spec checklist (brief + appended)

| Requirement | Status | Evidence |
|---|---|---|
| F-16 nose radome/loft, pointed smooth, no zero radius | ✅ | `bodies.rs:1559-1617`; r=0.02 at x=−5.00; continuous 9-section loft |
| F-16 single-engine fuselage | ✅ | `1559-1617` |
| F-16 belly intake Dark liner + lip | ✅ | outer `1793-1820` (Body 21, superellipse n=4), inner `1821-1840` (Dark 11 + throat) |
| F-16 bubble canopy Glass | ✅ | windshield 9 + main 33 Glass; Dark frame 8 (`1618-1659`) |
| F-16 LERX + cropped delta NACA 0006 wings L/R | ✅ | `1660-1690` (NACA 0006, 24 tris/side, thickness 0.0577 world), LERX `1695-1725` (NACA 0004) |
| F-16 single large fin StripeRed + stabilators | ✅ | fin `1759-1774` NACA 0008, StripeBlue tip stripe `1776-1791`; stabs `1727-1757` NACA 0005 |
| F-16 single nozzle Engine/Dark | ✅ | outer `1842-1863` Engine 12, inner `1864-1884` Dark 13 |
| F-16 physics: fuselage + wing slab + fin slab; cd/streamline/nose unchanged | ✅ | `1908-1920`; 0.45 / 0.62 / `Some(0.0)` |
| J-20 sleek lofted nose | ✅ | `1940-1968`; r 0.02→0.47 |
| J-20 wide flat stealth fuselage (STEEL) | ✅ | `1969-2001`, superellipse n=3, w/h=1.4; `2336 color: STEEL` |
| J-20 canards (thin, NACA) | ✅ | `2022-2052`, NACA 0005, 18 faces/side |
| J-20 big swept delta (NACA) | ✅ | `2054-2084`, NACA 0006 n=8, 34 faces/side |
| J-20 canted twin fins (thin) | ✅ | `2086-2116`, NACA 0006 along 22.8° cant; canted physics `2328-2329` |
| J-20 twin nozzles Engine/Dark; serrated or delta tail | ✅ | nozzles `2199-2241`; sting `2243-2263`; delta wing + sting (brief allows “或三角尾部”; report deviation #4) |
| J-20 Glass canopy | ✅ | `2011-2020` Glass 34 |
| J-20 physics: fuselage + wing slab + twin fin slabs; cd/streamline unchanged | ✅ | `2319-2330`; 0.42 / 0.75 |
| Materials ≥4 each & aligned; ≤420 faces | ✅ | 6 each; 389/397; aligned (test + independent) |
| 14 ids unchanged | ✅ | verified live + tests |
| Total ≤3200 | ✅ | 2273; 927 left |
| F-16 single-fin / J-20 canted-twin test | ✅ | `bodies.rs:3186-3338`; independent high-z numbers above |
| `j20.parts.len() > f16.parts.len()` preserved | ✅ | 4 > 3 (`streamlined_shapes_reduce_vortex_shedding` passes) |
| 45° tunnel fit | ✅ | independent max ≤5.871 |
| Planar/convex/no-dup | ✅ | independent 0 nonconvex, 0 dup, dev ≤8.57e-6 |
| Smoke trail width 0.07, dot radius 0.10; vortex/tunnel unchanged | ✅ | `mod.rs:725,730`; live histograms; 0.28/0.32/0.30/0.14/0.12/0.26 intact |
| New `smoke_trails_are_thin` non-vacuous | ✅ | `mod.rs:1342-1395`: 420 trails matched by endpoint (old 0.2 > 0.1 fails), 420 dots (old 0.16 > 0.12 fails), 12 tunnel edges at 0.3 |
| NACA airfoils on all F-16/J-20 lifting surfaces (not flat plates) | ✅ | `naca4_loop` + `wing_from_airfoil` used for wings, LERX, stabs, fin, fin tip, canards, ventrals (`1660-1790`, `2022-2148`) |
| J-20 color change PURPLE→STEEL per brief | ✅ | brief line 22 & plan line 161 explicitly say `STEEL` 主色 (`bodies.rs:2336`); no PURPLE/j20 references elsewhere break (only `geometry/solids.rs` PURPLE for other solids); README does not state a J-20 color |
| Realism / proportions | ✅ (with Minors below) | see Independent measurements + renders; F-16 reads clearly as F-16; J-20 reads clearly as J-20 (canards, delta, canted twins, DSI inlets, twin nozzles, ventral fins, livery patches) |

### Pinned test non-vacuity
- `f16_and_j20_are_refined_with_distinct_materials` (`bodies.rs:3186-3338`): would fail on any of — dropped `face_materials`, <4 distinct, missing Body/Glass/Dark/Engine, face_materials length mismatch, >420 faces, non-planar/non-convex face, flat-plate wings (0 triangles or 0 tip thickness), wrong single/canted fin geometry, or 45° tunnel escape. Margins are healthy: wing tris 48/64 (≥20); tip thickness 0.058/0.069 world (>0.03); F-16 high-z max \|y\| 0.078 vs 0.54 limit; J-20 high-z min \|y\| 2.068 vs 1.215 limit.
- `streamlined_shapes_reduce_vortex_shedding` (`bodies.rs:3488-3509`): unchanged; 4>3 parts; wake factor assertions pass.
- `smoke_trails_are_thin`: see table; counts are exact (420), not a `<=` on an empty set.
- Existing tests not weakened: `profiles_cover_solids_and_vehicles` (14 ids), `vehicle_profiles_are_built_from_convex_planar_blocks`, `body_scale_makes_every_body_larger_and_fits_tunnel`, `supersonic_output_stays_bounded_for_every_body` all pass unchanged.

---

## Findings

### Critical
None.

### Important
None.

### Minor (non-blocking)

**M1 — J-20 canted-fin root is only embedded over the forward half; aft root undercuts up to 0.18 base / 0.24 world.**
Evidence: `bodies.rs:2086-2116` fin root `(x_le 2.10, y 0.72, z 0.28, chord 1.65)`, tip `(3.05, 1.55, 2.25, chord 0.72)`; `bodies.rs:1982-1999` body tapers to half-width 0.756 at x=2.90 and 0.476 at x=4.30.
Independent root-ring audit (right fin; left symmetric): 8 root verts — inside body: `(2.100,0.720,0.280)` (depth 0.001 base), `(2.342,0.680,0.297)` (0.033), `(2.925,0.680,0.297)` (0.018); outside: `(2.342,0.760,0.263)` gap 0.039 base / 0.053 world, `(2.925,0.760,0.263)` 0.052 / 0.071, `(3.508,0.705,0.286)` 0.118 / 0.159, `(3.508,0.735,0.274)` 0.144 / 0.194, `(3.750,0.720,0.280)` **0.178 / 0.240**.
Why Minor, not Important: the fin is still solidly attached near the leading root; the body's widest silhouette at those x is y≈0.54–0.63 vs root y 0.71–0.76, so the 3D gap is an undercut pocket under the root, not a see-through hole: top-view silhouette gap grows from 0 to 0.134 base (0.18 world at the trailing corner), hidden from pure side view by the body and from rear view by the nozzles; rendered top/side/rear 3/4 views read as attached. Real J-20 fins sit on wider tail booms/nacelles at this station.
Optional cheap fix if a polish round happens: move fin root inboard (e.g., root y 0.72→0.52–0.55, tip y 1.55→1.35–1.38, same 22.8° cant) — high-z |y| stays ~1.18–1.23 base = 1.60–1.66 world > 1.215 test floor; or add a midpoint body section near x≈3.5 with w≈0.74/h≈0.53 (+12 faces → 409 ≤ 420) so the root sits on the tail.

**M2 — J-20 nose/body junction is an abrupt flat step at x=−2.80 (no transition).**
Evidence: `bodies.rs:1960-1968` nose ends circular r=0.47 at x=−2.80; `bodies.rs:1969-1975` body starts superellipse 0.56×0.40 n=3 at the same x. Independent: 6/12 nose ring verts outside the body front superellipse (top/bottom: nose z +0.50/−0.44 vs body +0.43/−0.37 = 0.07 base = 0.095 world protrusion); 10/12 body front ring verts outside the nose circle (sides: 0.56 vs 0.47 = 0.09 base = 0.12 world ledge). The two coplanar caps overlap, so there is no hole; the exposed annular ledge is up to 0.12 world.
Why Minor: renders show the top protrusion is hidden under the canopy (canopy spans x −3.95..−0.70, half-width 0.27 at the seam) and the side ledge is small; only a subtle radome seam/notch on the belly/underside. A clean fix exists with zero face-count change: make the nose's last section match the body front (0.56/0.40, superellipse n=3) so the rings coincide.

**M3 — F-16 Glass canopy runs far aft over the wing root (~61% of fuselage length).**
Evidence: `bodies.rs:1646-1659` main canopy sections at x −2.17, −1.40, −0.35, +0.35, +0.90 with top z 1.02→1.32→1.26→0.96→0.64; fuselage top at those x is 0.613, 0.656, 0.695, 0.683, 0.673 (`bodies.rs:1559-1617`). Visible Glass (above skin) from windshield front x=−2.70 to crossing ≈+0.84 → 24%–61% of fuselage length (x −5.00..4.58) and across ~82% of the wing-root chord (root −1.55..1.35, `bodies.rs:1661-1675`). Real F-16 clear canopy ends around the wing-root leading edge (~35–40% of length) with an opaque dorsal spine behind.
Why Minor: renders read as a long bubble/spine; still clearly recognisable as an F-16. Optional polish: split the main canopy loft so the aft taper (x≳−0.35 or −0.6) is `BodyMaterial::Body` (opaque spine); face count unchanged or +1 (F-16 has 31 spare).

**M4 — J-20 height proportion +32% vs real, span −5.5%; test floor partly constrains it.**
Evidence: world H 4.055 / L 14.040 = **0.2888** vs real 4.45/20.4 = **0.218**; span/L 0.625 vs 0.662. Fin tip base z 2.25 (`bodies.rs:2098`), ventral tip z −0.74 (`bodies.rs:2130`), body top 0.61. Report deviation #7 acknowledges.
Why Minor: test pins high-z vertices at z > 1.9 base, so H/L cannot reach 0.218 while keeping ventral fins and that threshold; optional trim (fin tip 2.25→2.05, ventral −0.74→−0.62) would give H/L ≈ 0.264 without touching the test margin.

**M5 — Small root/decal/rail clearances.**
- F-16 stabilator root: 5/8 inside; trailing 3 verts outside by 0.039–0.082 base = **0.053–0.111 world** at x 3.486/3.750 (`bodies.rs:1727-1757` vs tail cone section `1609-1614`); acceptable as all-moving tail surfaces and not visible as a gap in side/top renders.
- F-16 wingtip rails: 0 inside, min surface distance 0.015 base = **0.020 world** to wing tip (`bodies.rs:1692-1693`; rail y ±3.22, r 0.055 vs tip y 3.15) — sub-line-width; reads attached; could move center to ±3.205 for overlap.
- J-20 red/blue livery patches: 0.026 base = **0.035 world** standoff over the body (planar quad on curved superellipse, lift 1.02; `bodies.rs:2265-2292`); slightly above T5's ≤0.02 world window standoff; T5-review Minor-level.
- J-20 blue patch (x 1.46–2.48, y ±0.75–0.79, z 0.15–0.30) intersects the fin root region (x 2.10–2.48, y 0.68–0.76, z 0.26–0.30): min dist 0.001 base to the fin. The patch is partially occluded by the fin root; no visual glitch in renders.
- Intake lips have no explicit annular face joining outer shell edge to dark inner lip: F-16 outer front at x=−2.95, inner lip at x=−2.93, 0.96 scale (radial slit 0.011 base / 0.015 world); J-20 same pattern (x −2.35 vs −2.33, 0.94 scale). Hidden inside the mouth; only visible as a thin rim.
- Intake outer rear caps are flat and protrude below the belly at x=1.10 (F-16, ~0.18 base = 0.24 world lower) / x=0.90 (J-20, ~0.08 base = 0.11 world lower); small step under the wing root; not noticeable in profile renders.
- F-16/J-20 dark nozzle inner cones are freestanding inside the outer shells (F-16 0.100 base from fuselage; J-20 7/20 verts inside body but shell not closed); concentric and occluded; by design.

### Info / follow-ups (not T6 defects)

**I1 — Face budget headroom for T7/T8/T9: 927 remaining, ~309 average for three new aircraft.**
2273/3200 used. `task-7-brief.md`, `task-8-brief.md`, `task-9-brief.md` only repeat per-body ≤420 and total ≤3200; they do **not** carry the 927/309 reminder (only `progress.md:39` reminds T7). If baidi, super_sylph and mave each follow T6's ~390–400-face detail level, the total becomes ~3440–3460 and T9 must cut. Recommend adding “T7+T8 combined ≤ 927 faces (≈309 each), keep T9 rocket ≤ ~77–100” to the T8 and T9 dispatch prompts now.

**I2 — README is stale for T6 (ledger defers README to T9; verify T9 catches these).**
- `README.md:285`: J-20 “双外倾垂尾（绕机体轴外倾 **18°**）+ **水平尾翼** …” → actual 22.8° cant, no horizontal tail, has ventral fins (and low-vis red/blue shoulder patches).
- `README.md:1192`: “**440 个测试**覆盖” → workspace now 442 (report: app 40 / core 17 / sims 327 / viz 58; sci-sims alone 327).
- `README.md:290-291`: still mentions 「风洞宽度」 slider (pre-existing T3 stale item).
- `README.md:279-285`: still lists “赛车 (race car)” and “六种车辆/飞行器”; F1/白帝/雪风两代 pending T7/T8/T9. `mod.rs` METADATA summary/hint also still says “赛车” and lists only up to 火箭 (T9 per plan line 212).
- `README.md:281-283` F-16 description is accurate for the new model (single fin, LERX, cropped delta, bubble canopy, stab, nozzle); `README.md:1220` test description (“单垂尾 / 鸭翼+双外倾垂尾+双发 / 部件数不同”) still accurate.

**I3 — J-20 color PURPLE→STEEL is explicitly required, breaks nothing.**
Brief line 22 / plan line 161: “宽扁隐身机身（`STEEL` 主色）”; `bodies.rs:2336 color: STEEL`. README/tests/app have no J-20 purple assertion; `PURPLE` const (`bodies.rs:89`) remains used by other profiles/solids. F-16 and J-20 are both STEEL(148,163,184); distinguished by planform (single fin vs canted twins/canards), red fin vs low-vis patches.

**I4 — Coarse physics colliders (per brief) do not cover the visual nose/canopy/tail surfaces; smoke can pass through them.**
F-16 cylinder x −3.40..3.85 (`bodies.rs:1909`) vs visual nose x −5.00 (1.6 base = 16% of length uncovered) and tail/nozzle to 4.58; J-20 cylinder x −3.00..4.40 (`bodies.rs:2322`) vs visual nose −5.30 (2.3 base = 22% uncovered) and tail/sting to 5.10. Canopy tops (F-16 z 1.32 base vs collider top 0.63; J-20 1.00 vs 0.66), F-16 stabs, LERX and J-20 canards/ventral fins are not in the colliders. This matches the brief's “机身粗圆柱 + 翼薄板 + 垂尾薄板” and T4/T5's coarse-SDF design; noting only because smoke particles will pass through the visual radome/canopy region (not caught by `particles_fill_3d_volume_stay_outside_the_body`, which tests the collider SDF). Not a T6 action item; mention in T9's teaching-simplification note if desired.

**I5 — F-16/J-20 face counts are not pinned by tests (only ≤420) and nobody pins the 14-profile total until T9.**
`all_vehicles_stay_within_face_budget_and_have_materials` is a T9 test (`task-9-brief.md:30`). Current 2273 is verified; fine as long as T9 adds it.

**I6 — Ledger arithmetic nit (no T6 action).**
T6 report says old F-16 95 + J-20 113 = 208, net +578 → pre-T6 total 1695; `progress.md:35/36` recorded T5 total 1693. My live count of the other 12 profiles is 1487, so 1487+208=1695. Likely a stale T5 total by 2 faces; current measured total **2273** is authoritative.

---

## Realism / visual assessment (headless z-buffered renders)

Renders (distance 41, viewport 1600×1200, `sci_viz::Camera3D`, outlines at 0.07 world): F-16 — pointed nose + pitot, long bubble canopy, LERX, cropped delta with visible airfoil thickness/round LE/sharp TE, red single fin with blue tip, stabilators, belly intake (dark mouth from front), single Engine/Dark nozzle, wingtip rails. J-20 — long pointed nose, bubble canopy, canards, big delta, 22.8° canted twin fins, ventral fins, twin Engine/Dark nozzles, dark DSI inlet mouths, tail sting, low-vis red/blue shoulder dashes. Both are immediately recognisable as F-16 / J-20, far from “积木”, with no visibly detached parts.

Note on renders: at close zoom every triangle of the NACA wings/fins is outlined (by design of `emit_body`), so the airfoil surfaces show a visible triangulation fan of dark lines; at the app's default camera distance (≈95 world, ~15 px/world) the 0.07-wide outline is ~1 px and subtle. This is the same behaviour as the T5 airliner; not a T6 regression.

## Bottom line
- **Spec compliance: ✅** — all pinned tests, budget, ids, materials, geometry checks, smoke widths and non-vacuity verified independently.
- **Quality: Approved** — clean, well-tested, visually strong. M1 (J-20 fin root aft undercut) and M3 (F-16 long Glass canopy) are the only items a strict realism pass might touch; both are local, low-risk edits with face-budget room (F-16 31 spare, J-20 23 spare), and neither blocks T7/T8.
