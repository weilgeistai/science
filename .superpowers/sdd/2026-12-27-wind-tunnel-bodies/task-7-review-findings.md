# Task 7 Review Findings — 白帝空天战机 (baidi)

**Reviewer:** fresh independent task reviewer (read-only on source; only this file written)
**Date:** 2026-12-28
**Inputs:** `task-7-brief.md`, `task-7-report.md`, `progress.md`, `crates/sci-sims/src/flow/bodies.rs`, `crates/sci-sims/src/flow/mod.rs`

## Verdicts

| | Verdict |
|---|---|
| **Spec compliance** | ✅ **PASS** — every brief item verified independently; no spec drift, no weakened tests. |
| **Quality** | **Approved** — 0 Critical, 0 Important. 5 non-blocking Minor items + 3 Info/follow-ups (all pre-existing conventions or sub-0.02-world visual nits; renders are clean and recognisable). |

---

## Commands run (all in `/Users/weltgeist.ai/dev/yzak_adventure/science`)

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | `FMT_OK` (exit 0) |
| `cargo clippy -p sci-sims --all-targets -- -D warnings` | `Finished` (0 warnings) |
| `cargo clippy --workspace --all-targets -- -D warnings` | `Finished` (0 warnings) |
| `cargo test -p sci-sims flow` | **48 passed; 0 failed** (280 filtered out) |
| `cargo test --workspace` | **443 passed; 0 failed** (sci-app 40 / sci-core 17 / sci-sims 328 / sci-viz 58; doc-tests 0) |

Matches the report's claimed counts exactly (flow 47→48 = +1 new test; workspace 442→443 = +1).

Independent harnesses (outside the repo, path-linked to the current workspace sources):
- `/tmp/baidi_review` (own `main.rs`): re-derived fuselage superellipse, per-component face/material ranges, face planarity/convexity/dups, attachment vs fuselage, tunnel fit, physics union SDF, `body_sdf`, `frontal_width/height`.
- `/tmp/baidi_render` (copy of T6's headless `sci_viz::Camera3D` z-buffered rasterizer): rendered 25 views of `baidi` from the real `WindTunnelSim::output()` scene (`/tmp/baidi_render/out/crop_*.png`); inspected front34, sideR, profile, top, rear34, tail34, high34, under34, front_true, nose_f34, nose_under_f34, tail_top, rear_under, canopy_side, tail_side.

---

## Spec compliance — item-by-item (independent evidence)

| Requirement | Independent result | Evidence (file:line) |
|---|---|---|
| Profile `baidi` exists between `j20` and `rocket` | ✅ `ids = [cube, tetrahedron, octahedron, pyramid, cylinder, cone, sphere, race_car, van, airliner, f16, j20, **baidi**, rocket, airfoil]` (15) | `bodies.rs:2323-2719` (j20 ends 2321, rocket starts 2721) |
| name contains 白帝 & 科幻 | ✅ `"白帝空天战机 (Baidi space fighter · 科幻概念)"` | `bodies.rs:2709` |
| color `rgb(203,213,225)` | ✅ stored `Rgba{r:203,g:213,b:225,a:255}` | `bodies.rs:2710` |
| `cd_base = 0.40`, `nose_angle = Some(0.0)`, `streamline = 0.8` | ✅ 0.4 / `Some(0.0)` / 0.8 | `bodies.rs:2711,2714,2715` |
| action id `baidi`, label/description per brief, 科幻/虚构 present | ✅ id `baidi`; label `"白帝空天战机 (Baidi · 科幻概念)"`; desc contains 科幻 + 虚构; `ACTIONS` len **15** | `mod.rs:869-873`, `808` |
| diamond chine nose + wide flat stealth fuselage | ✅ 8-section n=3.0 superellipse loft, w/h const 1.62 (diamond-ish chine, wide-flat), 12-seg, 86 faces; nose starts r=0.030 (no zero-radius end) | `bodies.rs:2328-2344` |
| swept variable-geometry main wings via NACA airfoil | ✅ `naca4_loop(0.07, 0.0, 0.4, 6)` + `wing_from_airfoil`, root `x_le −1.60, y ±0.76, chord 3.65` → tip `x_le 1.30, y ±4.80, chord 1.00`; LE sweep `atan(2.90/4.04)=35.66°` (~35°); 26 faces/side; 48 Body wing triangles at `|y|>2.4·scale`; tip thickness 0.0693 base = 0.0936 world | `bodies.rs:2436-2467`, helper `482-519`, `442-470` |
| wing-root pivot marker (Dark small fairing) | ✅ 2 Dark blocks at `y=±0.98`, `x −0.55..0.25`, w 0.22→0.18 / h 0.11→0.09, zc 0.08; 8 faces each | `bodies.rs:2468-2492` |
| canards (small triangular thin airfoil) | ✅ `naca4_loop(0.05,0,0.4,3)` + `wing_from_airfoil`; root `x_le −2.85, y ±0.48, z 0.16, chord 1.45` → tip `x_le −1.80, y ±1.75, z 0.10, chord 0.55`; sweep 39.6°; 14 faces/side | `bodies.rs:2404-2435` |
| 20° canted twin tails (airfoil) | ✅ `naca4_loop(0.06,0,0.4,4)` + `wing_from_airfoil`; root `(1.95, ±0.54, 0.28)` chord 1.40 → tip `(3.05, ±1.275, 2.30)` chord 0.72; cant `atan(0.735/2.02)=19.99°`; 18 faces/side | `bodies.rs:2493-2524` |
| twin 2D nozzles (thin box, Dark/Engine) | ✅ 1.35-acceptable deviation: superellipse n=4.0, w/h=2.0 loft (flat 2:1 box-like) Engine outer 8 faces/side + Dark inner/throat 9 faces/side, at `y=±0.42, zc=0.12`; `x 3.55..4.65` | `bodies.rs:2525-2570` |
| semi-recessed Dark intakes | ✅ n=3 superellipse, w/h 1.35, at `y=±0.56`: Body outer 7 faces/side (open front) + Dark inner/throat 7 faces/side; outer protrudes max 0.079 base (0.107 world) at rear, inner side embedded 0.19 base → half-buried | `bodies.rs:2571-2615` |
| Glass canopy | ✅ 25 Glass: windshield 8 + bubble 17; Dark frame ring 8 | `bodies.rs:2360-2403` |
| StripeRed markings | ✅ 4 faces (2 shoulder pairs) `loft_patch_super` lift 1.015; standoff 1.5 % of local radius = max 0.017 world | `bodies.rs:2635-2663` |
| `face_materials` aligned, ≥4 kinds | ✅ len **326 == faces 326**; 5 kinds: Body 223 / Dark 58 / Glass 25 / Engine 16 / StripeRed 4 (matches report table) | `bodies.rs:2664-2705` |
| faces ≤ 420 | ✅ **326** | — |
| budget 15 profiles ≤ 3200; 603 left for T8 | ✅ total **2597**; non-baidi **2271** (identical to T6 total → no existing geometry changed); 3200−2597 = **603** | — |
| faces planar / convex / no dup | ✅ independent: max Newell deviation **6.318e-6**, non-convex **0**, zero-area **0**, duplicate vertices in face **0**, duplicate face sets **0**; sizes `{3:104, 4:196, 6:13, 8:7, 12:6}` (all convex caps) | helper `3997-4046` |
| 4 physics blocks independent, origin inside | ✅ `parts.len()=4`, plane counts `[14, 6, 6, 6]` (12-seg cylinder + 2 caps; wing slab 6; 2 canted fin slabs 6 each); `body_sdf(0,0,0) = −0.7563`; blocks are distinct non-degenerate solids (`bodies.rs:2693-2704`) | — |
| 45° tunnel fit | ✅ 4 corner combos (yaw ±45 / tilt ±45): max `|y|` **6.162**, max `|z|` **5.794** world (margins 3.84 / 4.21); full grid (±45/0/45/90 yaw × tilt): max **7.290**, margin 2.710 | — |
| `frontal_width(0,0) > 8.0·1.35 = 10.8` | ✅ **12.9609** (height 3.7463); bbox world `13.568 × 12.961 × 3.746`, span/L 0.955 | — |
| high-z tails both signs, `|y| > 0.9·scale = 1.215` | ✅ `z > 2.025`: **64** verts (+32 / −32), min `|y|` = **1.6970**, max z = **3.1138** (margin 0.482) | — |
| action count 15 | ✅ 15 (`ACTIONS`, `actions().len()` asserted 15) | `mod.rs:808, 1157` |
| profile order test 15 ids incl. baidi | ✅ | `bodies.rs:3017-3040` |
| vehicle list updated | ✅ `vehicle_profiles_are_built_from_convex_planar_blocks` includes `baidi` | `bodies.rs:3053-3056` |
| new pinned test | ✅ `baidi_is_fictional_stealth_fighter_with_swept_wings` asserts order, name, action, materials ≥4, faces ≤420, planar convex, frontal width, high-z both signs, origin inside, 45° tunnel, total ≤3200 | `bodies.rs:3716-3813` |
| no other test weakened | ✅ flow 47→48 (+1); workspace 442→443 (+1); `metadata_declares_physics_fluid_sim` 14→15 **plus** `baidi` assertion; `body_switch_actions_cover_all_test_bodies` adds `("baidi","白帝")`; supersonic/finite body lists add `baidi`; existing assertions intact | `mod.rs:1151-1162, 1511-1546, 1807-1838, 1859-1877` |
| METADATA enumeration deferred to T9 | Acceptable per brief; NOTE module doc `mod.rs:4` also still says "five vehicles (race car, van, airliner, fighter jet, rocket …)" — carry to T9 | `mod.rs:4, 39-44` |

**Spec verdict: ✅ PASS.**

---

## Quality — independent assessment

### Visual / realism (headless renders + geometry)
- Renders clearly read as a 白帝-style stealth space-fighter concept: pointed chined nose, dark-blue split canopy with Dark frame, small swept canards, large ~36° swept wings with visible NACA thickness and round LE / sharp TE, Dark pivot fairings on both wing roots, 20° outward-canted twin tails (clear V from the front), twin flat 2D Engine/Dark nozzles, dark intake mouths on the fuselage sides, red shoulder dashes, light blue-gray body. No detached/floating parts seen in any of the 15 views.
- Color `rgb(203,213,225)` is a light blue-gray that reads as "white/light gray" 白帝; contrast with Dark/Glass/Engine/StripeRed is good.
- Span/L = 0.955 is wide vs real fighters (~0.66), but this is pinned by the brief (`|y|≈4.8`, `frontal_width > 8.0·scale`); acceptable as a wide-wing concept. (Report §7.6 already notes it.)
- Nozzle superellipse n=4 loft (vs brief's thin box): **acceptable** — n=4 with 2:1 w/h gives flat top/bottom and rounded sides, reads as a 2D TVC nozzle, costs 34 faces vs ~30 for boxes, matches the T6 J-20 nozzle helper convention. Disclosed in report §7.2.
- Symmetric NACA 0007 (camber 0) for wings: **acceptable** — camber >0 triggers the known `naca4_loop` non-convex TE cap (T2 reminder); NACA 0007 keeps 7 % thickness, round LE, sharp TE, tip thickness 0.094 world, and passes convexity. Disclosed in report §7.1.
- Wing root/tail/canard attachments: canard root 24/24 verts inside fuselage; fin root 32/32 inside (embedded 0.06–0.23 base = 0.09–0.32 world); wing root 44/48 inside; pivot fairings straddle the wing upper surface. The only root gap is the wing LE corner (see m1, 0.0175 world < 0.02).
- Livery/sensor patches stand off surface by 1.5 % radius = ≤0.017 world (sub-0.02, good).

### Findings

#### Minor (non-blocking; none affect spec, tests, or recognisability)

**m1 — Wing root leading edge is slightly proud of the fuselage (0.0175 world, under the 0.02 threshold).**
`bodies.rs:2438-2451`: wing root `y=0.76`, `x_le=−1.60`; fuselage half-width at `x=−1.60` is `0.7471` (`bodies.rs:2339-2340` interpolated), so `gap = 0.0129 base = 0.0175 world` at the root LE vertex (top and bottom, both sides = 4/48 root verts outside). The fuselage catches `y=0.76` at `x=−1.442`, so only the forward ~4 % (0.157 base) of the root chord is outside; the remaining 44/48 root verts are inside by up to 0.047 base (0.063 world). Not visible as a floating gap in the renders. Optional polish: `y=0.745` or move root `x_le` aft ~0.16.

**m2 — Three open shell rims protrude slightly above the fuselage (no visible hole in renders, but cleanable in ≤330 faces).**
- Spine `bodies.rs:2617-2634`: front cap removed (`remove(len-2)`), but the top of the front ellipse is 0.081 base (0.110 world) above the fuselage at `x=−1.25` (8/12 ring verts outside). Open mouth faces forward ~0.135 world behind the canopy tail, width ~0.45 world. Hidden/occluded from most views; optional: bury front at `x≈−1.45` where fuselage top ≈0.55 or cap it (+1 face).
- Nozzle outer front ring `bodies.rs:2527-2546`: front cap removed; at `x=3.55`, 3/8 ring points sit outside the tapering fuselage on the outboard side by up to 0.073 base (0.098 world) over a ~0.32 base (0.43 world) tall arc (`phi=0°, ±45°, 315°`); the Dark inner starts 0.30 base behind. Reads as part of the nacelle in the renders; optional: cap the front (+2 faces) or start outer at `x=3.85`.
- Windshield front ring `bodies.rs:2367-2375`: both caps removed; front ring top at `x=−4.05` is 0.0228 base (0.0308 world) above the fuselage top (0.36 vs 0.337). Small forward-facing open lip under the canopy front; not visible in renders. Frame/windshield junction (`x=−3.66`, `bodies.rs:2376-2394`) has a coplanar 0.0097 base (0.013 world) radial step between two open rings — sub-pixel.

**m3 — Coarse physics collider does not cover the visual nose/canopy/outer wing/nozzles (same class as T6 Info I4; brief prescribes "机身粗棱柱 + 翼薄板 + 尾翼薄板").**
`bodies.rs:2695-2704`: cylinder `r=0.62, x −3.00..4.20`, wing slab `extrude_xy([(-1.60,±0.76),(2.35,±4.80)], z −0.08..0.10)`, 2 canted fin slabs. Independent SDF vs render:
- Nose `x −5.40..−3.00` = 2.40 base = **3.24 world (23.9 % of length)** completely outside the collider (`body_sdf` at nose tip = +3.24).
- Canopy top 0.958 base vs collider top 0.66 → **+0.40 world** above collider.
- Outer wing leading edge ahead of slab: y=2.80 → 0.72 world; y=4.00 → 1.14 world; tip LE (y=4.80) → 1.42 world (`body_sdf` at tip LE = **+1.01**).
- Nozzle rear top: **+0.61 world** outside; intakes: +0.31 world.
- Fin tip: physics tip at `y=1.224, z=2.179` vs render `y=1.275, z=2.30` → **0.163 world lower, 0.069 world inboard** (`body_sdf` at render tip = +0.177). This is the existing `canted_fin_xz` convention (`bodies.rs:175-191`, `pivot_z=0.3`; J-20 at 22.8° has the same ~0.15 base gap) — see m4 note on the report wording.

Consequence: smoke particles can pass through the visual nose/canopy/outer wing LE/nozzle region (colliders are only a coarse landing/union SDF). Matches T4/T5/T6 coarse-SDF design and the brief's 3–5 coarse blocks; noting for T9's teaching-simplification note if desired, not a T7 action item.

**m4 — Report inaccuracies (non-code; code is correct).**
- §3.5 "覆盖翼根约 6%–69% 弦长": actual pivot `x −0.55..0.25` vs root chord `x −1.60..2.05` = **28.8 %–50.7 %** of root chord (~31.5 %–47.8 % at `y=0.98`). Pivot around mid-chord is realistic; only the stated percentages are wrong.
- §3.12 "45° 实际最大约 5.5 world": independent max at the four ±45/±45 combos is **6.162 world `|y|`** (5.794 `|z|`); full grid max 7.290. Still well inside ±10 (margin ≥ 2.71).
- §7.4 "`canted_fin_xz` pivot_z 固定 0.3，与渲染略差几毫米": actual fin-tip delta is **0.121 base = 0.163 world** in z and 0.051 base = 0.069 world in y (same convention as J-20), not millimetres.

**m5 — Visual coverage of `under` view / intake prominence is modest.** From under34 the semi-recessed intakes read as small side boxes near the wing-root LE and the belly is otherwise flat; acceptable, no defect. The spine is subtle (7 faces). No action.

#### Info / follow-ups for T9
- I1: `METADATA` summary/hint/note (`mod.rs:39-44`) and module doc (`mod.rs:4`, "five vehicles …") still omit 白帝 — deferred to T9 by brief, but module doc is not listed in the brief; add it there.
- I2: README counts not updated (T9).
- I3: T8 has **603 faces** left for 2 bodies (≈301 each) to stay ≤3200; the new test in `bodies.rs:3810-3812` already enforces `total <= 3200`, so T8 cannot regress this.

---

## Independent numbers vs report (summary)

| Metric | Report | Independent | Match |
|---|---|---|---|
| faces | 326 | 326 | ✅ |
| materials | Body223/Dark58/Glass25/Engine16/StripeRed4 | same | ✅ |
| total / remaining | 2597 / 603 | 2597 / 603 (non-baidi 2271) | ✅ |
| max planar dev | 6.32e-6 | 6.318e-6 | ✅ |
| origin `body_sdf` | −0.756 | −0.7563 | ✅ |
| `frontal_width(0,0)` | 12.961 | 12.9609 | ✅ |
| high-z verts / min `|y|` | 64 (32+/32−) / 1.697 | 64 (32+/32−) / 1.6970 | ✅ |
| math 45° max | "约 5.5 world" | **6.162 world** | ⚠️ understated (still safe) |
| pivot fairing chord coverage | "6%–69%" | **28.8%–50.7%** | ⚠️ mis-stated |
| physics fin tip delta | "几毫米" | **0.163 world z / 0.069 world y** | ⚠️ understated |
| flow / workspace tests | 48 / 443 | 48 / 443 | ✅ |

## Bottom line
- **Spec compliance: ✅** — all pinned fields, geometry elements, materials, budgets, tunnel fit, high-z tail test, action/test updates verified independently.
- **Quality: Approved** — no blocking defects; renders show a coherent, recognisable 白帝 variable-sweep stealth concept with airfoil wings, canards, canted twin tails, twin 2D nozzles, intakes, Glass canopy and red markings; no floating gaps ≥ 0.02 world (max 0.0175 at wing root LE). Minor polish options (m1 wing root LE, m2 open rims, m3 coarse colliders, m4 report wording) are optional and consistent with T4–T6 conventions.
