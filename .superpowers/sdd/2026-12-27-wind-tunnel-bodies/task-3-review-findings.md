# Task 3 Review Findings — 去掉「风洞宽度」滑块 + 全部试验件整体放大一号（×1.35）

Reviewer: fresh independent reviewer (read-only; no source files modified)
Scope reviewed: `crates/sci-sims/src/flow/bodies.rs`, `crates/sci-sims/src/flow/mod.rs`, `crates/sci-app/src/simulation.rs` (test only), vs brief `.superpowers/sdd/2026-12-27-wind-tunnel-bodies/task-3-brief.md` and ledger ruling (scope extension to sci-app test).

## Verdicts

- **Spec compliance: ✅** — every brief/global-constraint item verified against code and tests; no missing or altered requirement found.
- **Quality: Approved** — no Critical/Important issues. 3 Minor non-blocking observations (stale pre-existing comments/docs, one pre-existing approximate test expectation scaled per brief, tunnel-fit test covers yaw 0°/90° only as specified).

## Scope check

- No git in `science/`; used mtimes against README baseline (README mtime 19:02:40, unchanged). Only `.rs` files newer than README: `crates/sci-sims/src/flow/bodies.rs` (19:10:59), `crates/sci-sims/src/flow/mod.rs` (19:11:34), `crates/sci-app/src/simulation.rs` (19:15:19), plus `crates/sci-sims/src/biology/mitosis.rs` (concurrent unrelated agent, not touched by Task 3). No other source/config files changed.
- README left untouched as allowed (known deferred to Task 9); stale mentions confirmed at `README.md:64,71,289,311,657,745,1194`.
- `crates/sci-app/src/simulation.rs` change is test-only; app production code untouched.

## Spec checklist with evidence

### 1. `BODY_SCALE = 1.35` + uniform geometry scaling

- `crates/sci-sims/src/flow/bodies.rs:15` — `pub const BODY_SCALE: f32 = 1.35;`.
- `crates/sci-sims/src/flow/bodies.rs:475-492` — `fn scale_profile(profile: &mut BodyProfile, s: f32)`: scales every `faces` vertex (`478`), `ball_radius` (`481-483`), every `planes` offset (`484-486`), and every `parts` block offset (`487-491`). Normals are never touched. `id`/`name`/`cd_base`/`streamline`/`nose_angle`/`color`/`face_materials` untouched.
- `crates/sci-sims/src/flow/bodies.rs:901-906` — applied once at end of `profiles()`; single-convex planes are computed from unscaled faces first (`903`), then face vertices and plane offsets are both scaled by 1.35 (mathematically exact: scaling vertices about origin and scaling `off = n·c` by `s` leaves `n·(s·p) − s·off = s(n·p − off)`). Compound `parts` offsets are likewise scaled exactly once. Future Task 4–8 entries pushed before this loop are automatically scaled.
- No change to `body_sdf` (`bodies.rs:930+`), `drag_coefficient` (`1026`), `drag_force` (`1044`), `wake_factor` (`1056`), or flow particle/vortex/shock/plasma logic in `mod.rs`.

### 2. Independent arithmetic verification of scaled values

| Quantity | Base geometry (source) | ×1.35 | Test expectation | Match |
|---|---|---|---|---|
| cube side | 8 (`geometry/solids.rs:298`, `s=4, h=8`, centered by `net_faces`) | 10.8 (half 5.4) | `10.8` (`bodies.rs:1299`) | ✅ |
| cube SDF at origin | −4 | −5.4 | `-5.4 ±0.2` (`bodies.rs:1210-1211`) | ✅ |
| cube SDF at (8.1,0,0) | 8.1 − 5.4 = 2.7 | — | `2.7` (`bodies.rs:1212-1216`) | ✅ |
| cube yaw 45° SDF at (8.1,0,0) | true `8.1/√2 − 5.4 = 0.3275` | expected `8.1 − 5.4√2 = 0.4632` (old approx `6 − 4√2` × 1.35, diff 0.136 < 0.2) | `±0.2` (`bodies.rs:1220-1224`) | ✅ (see Minor 2) |
| cube tilt 90° SDF at (8.1,0,0) | 2.7 | — | `2.7` (`bodies.rs:1226-1227`) | ✅ |
| standing cube SDF at (0,0,8.1) | 2.7, normal +z | — | `2.7`, `n.z==1` (`bodies.rs:1233-1238`) | ✅ |
| sphere radius | 3 (`bodies.rs:591-592`) | 4.05 | `4.05 ±0.01` (`bodies.rs:1318-1319`) | ✅ |
| sphere SDF (6.75,0,0) / origin | 6.75−4.05 = 2.7 / −4.05 | — | `2.7`, `-4.05` (`bodies.rs:1239-1245`) | ✅ |
| sphere SDF (5,0,0) | 5−4.05 = 0.95 | — | `5.0 − 3.0*1.35`, ±1e-3 (`bodies.rs:1320-1325`) | ✅ |
| cylinder axial length / diameter | 8 (half_len 4) / 6 (r 3) (`bodies.rs:565`, `prism_faces`, vertex at φ=0) | 10.8 / 8.1 | `10.8` yaw 0°, `8.1` yaw 90° (`bodies.rs:1309-1311`) | ✅ |
| cone length / diameter | 7.5 (`3.0 − (−4.5)`) / 6 (`r 3`) (`bodies.rs:578`) | 10.125 / 8.1 | h0=`8.1`, h90=`10.125`, w90=`8.1` (`bodies.rs:1275-1282`) | ✅ |
| cube 45° frontal width | 8√2 | 10.8√2 | `10.8 * SQRT_2` (`bodies.rs:1300-1303`) | ✅ |
| sphere frontal width | 6 | 8.1 | `8.1` (`bodies.rs:1305`) | ✅ |
| airliner wingspan | 4.8×2 = 9.6 (`bodies.rs:692-698`) | 12.96 | `>= 6.4` (`bodies.rs:1352-1354`) | ✅ |
| tunnel fit (all 14 profiles, yaw 0°/90°) | half-extent ≤ 5.4 (cube/pyramid corner 5.4; airliner wing y 6.48) | max radial reach `4√2×1.35 = 7.636` (cube/pyramid corner), max x-extent `5.4×1.35 = 7.29` (airliner/j20 nose) | `|y|<10 && |z|<10` (`bodies.rs:1326-1347`) | ✅ margin ≥ 2.36 in all orientations |

Independent orientation check beyond the test: max `sqrt(x²+y²)` over all profiles is 7.636 (cube/pyramid corner) and max `|x|` is 7.29 (airliner/j20 nose, 5.4×1.35); rotating/tilting any current profile cannot push a vertex past ±10, even though the test only checks yaw 0°/90° per brief (see Minor 3).

### 3. Tunnel-width removal (clean)

- `crates/sci-sims/src/flow/mod.rs:50-52` — only `PARAM_WIND`, `PARAM_ANGLE`, `PARAM_TILT` remain; `PARAM_TUNNEL_WIDTH` and `TUNNEL_WIDTH_DEFAULT` gone.
- `crates/sci-sims/src/flow/mod.rs:154-185` — 3 `ParamSpec`s (wind/angle/tilt), no tunnel width.
- `crates/sci-sims/src/flow/mod.rs:219-226` — `tunnel_half_y()` / `tunnel_half_z()` return `TUNNEL_HALF_DEFAULT` (10.0, `:74`) with no params lookup.
- `crates/sci-sims/src/flow/mod.rs:916-918` — `reset()` sets only wind/angle/tilt.
- `crates/sci-sims/src/flow/mod.rs:1007-1009` and readouts list `:1040-1101` — no `tunnel_width_display`, no「风洞宽度 (tunnel width)」readout.
- `crates/sci-sims/src/flow/mod.rs:45` hint — no「风洞宽度」sentence; module header `:1-11` — no "cross-section can be widened with a slider" sentence.
- `crates/sci-sims/src/flow/mod.rs:885-895` `initial_view` derives distance from fixed `tunnel_half_y()`, no param dependency.
- Grep across `crates/` for `tunnel_width|TUNNEL_WIDTH_DEFAULT|PARAM_TUNNEL_WIDTH|风洞宽度` returns only intended test references:
  `crates/sci-sims/src/flow/mod.rs:1179,1186,1192,1193,1196,1197,1200,1204` (missing-readout and `tunnel_width_control_is_gone` assertions).

### 4. Tests updated / added, non-vacuous, nothing weakened

- `mod.rs:1155` — param count `4 → 3` (matches 3 specs).
- `mod.rs:1179` — `initial_state_has_full_3d_tunnel_and_wind` now asserts readout is `<missing>`.
- `mod.rs:1186-1233` — `tunnel_width_control_is_gone`: (a) no `tunnel_width` in specs; (b) extra `set("tunnel_width", 36.0).is_err()`; (c) `trigger_action("tunnel_width")` is `UnknownAction`; (d) readout `<missing>`; (e) exactly 12 wall edges with `color == WALL_COLOR && width == 0.3` (`emit_tunnel` at `:578-614` emits exactly the 12 wireframe edges with that color/width; other `WALL_COLOR` lines are translucent α130/90 or width 0.14/0.12; arrows use `COLOR_SLOW`), and endpoints hit `max|y| == 10.0`, `max|z| == 10.0`, side length 20. Non-vacuous: an empty filter fails the `len()==12` assert; a re-added param/readout or changed half-extent fails.
- `bodies.rs:1313-1354` — `body_scale_makes_every_body_larger_and_fits_tunnel`: cube width 10.8±0.01, sphere radius 4.05±0.01, sphere SDF (5,0,0) = 0.95±1e-3, all profiles yaw 0°/90° vertices inside ±10, airliner span ≥ 6.4. Non-vacuous: without scaling, cube width 8, radius 3, and SDF 2.0 all fail.
- Updated existing tests match brief values ×1.35 exactly, tolerance unchanged: `bodies.rs:1208-1246` (sdf), `:1274-1296` (tilt), `:1297-1312` (frontal width). `tilt_can_stand...` retains old `h90 > h0 + 1.0` inequality and adds exact `approx(h90, 10.125)`; no assertion removed.
- Report notes literal scaled numbers rather than `BODY_SCALE` in tests so RED is runtime failure (matches report RED evidence: 7 failed / 33 passed before implementation).
- `crates/sci-app/src/simulation.rs:638-733` — `wind_tunnel_screen_renders_headlessly_with_rotation`: widen block (`set("tunnel_width", 36.0)`), camera pullback assertion, and orphaned `default_distance` removed; rocket switch + 120 frames + headless render kept (`:676-689`), airfoil Mach 2 (`:690-709`), j20 Mach 10 plasma (`:710-730`), final `spheres.len() > 420` (`:733`) kept. Other `default_distance` at `:515` belongs to a different (DNA) test and is intact.

## Commands run (actual outputs)

```
$ cargo fmt --all -- --check
FMT_EXIT=0

$ cargo clippy -p sci-sims --all-targets -- -D warnings
CLIPPY_SIMS_EXIT=0
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.04s

$ cargo clippy --workspace --all-targets -- -D warnings
CLIPPY_WS_EXIT=0
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.23s

$ cargo test -p sci-sims flow
test flow::bodies::tests::body_scale_makes_every_body_larger_and_fits_tunnel ... ok
test flow::tests::tunnel_width_control_is_gone ... ok
...
test result: ok. 40 passed; 0 failed; 0 ignored; 0 measured; 272 filtered out; finished in 3.03s

$ cargo test -p sci-app wind_tunnel
test simulation::tests::wind_tunnel_screen_renders_headlessly_with_rotation ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 38 filtered out; finished in 0.37s

$ cargo test -p sci-app   (extra check that no other app test depends on removed param)
test result: ok. 39 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.16s
```

## Findings

### Critical
None.

### Important
None.

### Minor (non-blocking)

1. **Pre-existing comments/docs still mention a wider/tunnel-width slider after the feature was removed** — outside the 3 allowed files or known-deferred README:
   - `crates/sci-app/src/app.rs:26-27` — `view_preset` doc: "(e.g. DNA length, tunnel width)".
   - `crates/sci-app/src/simulation.rs:136` — "a wider wind tunnel" as an example of a param-dependent camera preset.
   - `crates/sci-sims/src/flow/mod.rs:616` — comment "按洞宽比例铺开" (generic, functionally still correct: grid scales with fixed `half_y`); report said this comment was reworded to fixed-width wording, it still says「洞宽」— purely cosmetic.
   - `README.md:64,71,289,311,657,745,1194` — known deferred to Task 9 per scope/ledger.
   None affects behavior or tests; suggest folding `app.rs`/`simulation.rs` comments and README into Task 9 cleanup.

2. **`sdf_is_negative_inside_and_positive_outside` yaw-45 expectation is a pre-existing approximation, scaled by 1.35 per brief** (`crates/sci-sims/src/flow/bodies.rs:1220-1224`). True SDF there is `8.1/√2 − 5.4 = 0.3275`; test expects `8.1 − 5.4√2 = 0.4632`; difference 0.136 < unchanged tolerance 0.2. Old test had the same approximation (`6 − 4√2` vs true `0.2426`, diff 0.101). This matches the brief's explicit instruction ("期望 `6.0 − 4.0√2` → `8.1 − 5.4√2`（容差 ±0.2 不变）"), tolerance was not loosened, and the test still catches missing scaling (unscaled actual 0.2426 vs expected 0.4632 → 0.221 > 0.2). Observation only; if touched later, exact expectation would be `8.1/√2 − 5.4` with a tight tolerance.

3. **Tunnel-fit loop checks only yaw 0°/90° at tilt 0** (`crates/sci-sims/src/flow/bodies.rs:1326-1347`), exactly as the brief specifies ("每个 profile 旋转 0°/90° 的所有顶点 |y|<10 且 |z|<10"). For current 14 profiles this is sufficient: independent extents show max radial reach 7.636 (cube/pyramid corner) and max x-extent 7.29 (airliner/j20 nose), so even 45° yaw or 90° tilt stay ≥ 2.36 inside the ±10 walls. Forward-looking note for Task 4–8: new bodies (F1/白帝/雪风) are scaled automatically by the `profiles()` loop, but a body whose 0°/90° extents pass could still exceed ±10 at 45° yaw/tilt; consider extending this test to 45° yaw + 90° tilt when adding new bodies (or in Task 9).

## Notes / positives

- Scaling is centralized once at the end of `profiles()` after single-convex plane computation, so `planes`/`parts` offsets scale exactly once and future Task 4–8 bodies inherit `BODY_SCALE` automatically.
- Extra `param_set_mut().set("tunnel_width", 36.0).is_err()` assertion and precise wireframe (12 edges, `WALL_COLOR && width == 0.3`) check strengthen `tunnel_width_control_is_gone` beyond the brief minimum.
- `tunnel_half_y()`/`tunnel_half_z()` kept as methods returning the constant, exactly as brief requested; clippy clean.
