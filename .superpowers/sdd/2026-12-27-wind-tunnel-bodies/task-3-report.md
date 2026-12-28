# Task 3 Report: 去掉「风洞宽度」滑块 + 全部试验件整体放大一号（×1.35）

**Status:** DONE
（flow/bodies 全部实现并 GREEN；按 coordinator 后续裁定把 scope 扩到 `crates/sci-app/src/simulation.rs`，删掉既有测试里加宽风洞的 `tunnel_width` 调用与镜头拉远断言；`cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo test -p sci-app wind_tunnel`、`cargo test --workspace` 全绿。）

## Files changed
- `/Users/weltgeist.ai/dev/yzak_adventure/science/crates/sci-sims/src/flow/bodies.rs`
- `/Users/weltgeist.ai/dev/yzak_adventure/science/crates/sci-sims/src/flow/mod.rs`
- `/Users/weltgeist.ai/dev/yzak_adventure/science/crates/sci-app/src/simulation.rs`（仅测试，coordinator 裁定扩展 scope）
- 报告：`/Users/weltgeist.ai/dev/yzak_adventure/science/.superpowers/sdd/2026-12-27-wind-tunnel-bodies/task-3-report.md`

未改 README、`progress.md`、`biology/mitosis.rs` 或任何其他 crate。

## Changes

### `crates/sci-sims/src/flow/bodies.rs`
- 新增 `pub const BODY_SCALE: f32 = 1.35;`（:15）。
- 新增 helper `fn scale_profile(profile: &mut BodyProfile, s: f32)`（:475）：所有 `faces` 顶点 `* s`、`ball_radius` `* s`、`planes` 与 `parts` 中每条 `(n, off)` 的 `off *= s`（法线不变）；不动 `id` / `name` / `cd_base` / `streamline` / `nose_angle` / `color` / `face_materials`。
- `profiles()` 末尾（:899–908）：单凸体先算好 `planes_from_faces`，再对每个 profile 调 `scale_profile(profile, BODY_SCALE)`（只放大一次）。
- 未改 `body_sdf` / `drag_coefficient` / `wake_factor` / `front` 等计算逻辑，未改几何辅助函数。

### `crates/sci-sims/src/flow/mod.rs`
- 删除 `PARAM_TUNNEL_WIDTH` 常量、`TUNNEL_WIDTH_DEFAULT` 常量、`ParamSpec { id: PARAM_TUNNEL_WIDTH, … }`（参数规格 4→3）、`reset()` 中对它的 `set`、`output()` 中 `tunnel_width_display` 及读数「风洞宽度 (tunnel width)」。
- `tunnel_half_y()` / `tunnel_half_z()` 直接返回 `TUNNEL_HALF_DEFAULT`（10.0，固定边长 20；:220–226）。
- METADATA `hint` 删除「用「风洞宽度」滑块把洞变宽，」；模块头文档删除「The tunnel cross-section can be widened with a slider」；相关陈旧注释（`step_particles`「随洞宽变化」、`emit_tunnel` 底面网格、`initial_view`「洞越宽镜头越远」）同步改为固定洞宽措辞。
- 保留固定风洞其余几何/物理/渲染逻辑原样。

### `crates/sci-app/src/simulation.rs`（仅测试 `wind_tunnel_screen_renders_headlessly_with_rotation`）
- 删除「切到火箭并加宽风洞」段里 `.set("tunnel_width", 36.0).expect("widen tunnel")`（原 :683–688）与 `session.view.camera.distance > default_distance * 1.1` / 「wider tunnel should pull the camera back…」断言（原 :697–702），以及只被该断言使用的 `let default_distance = session.view.camera.distance;`（原 :646）。
- 保留 `trigger_action("rocket")`、120 帧推进与无头渲染检查，以及后面 airfoil 超音速（马赫 2）和 j20 高超声速（马赫 10）全部分支与断言；注释改为「切到火箭：风洞尺寸固定，仍能无头渲染。」（:676）。

## Updated / new tests and expected values (old → new)

### `bodies.rs`
- `sdf_is_negative_inside_and_positive_outside`（探针坐标与期望值同乘 1.35）：
  - cube 中心距离期望 `-4.0`（`d_in + 4.0`）→ `-5.4`（`d_in + 5.4`，容差 ±0.2 不变）
  - cube 轴向探针 `(6.0,0,0)`、期望 `2.0`（面 x=4）→ `(8.1,0,0)`、期望 `2.7`（面 x=5.4）
  - cube 偏航 45° 探针 `(6.0,0,0)`、期望 `6.0 − 4.0√2` → `(8.1,0,0)`、期望 `8.1 − 5.4√2`（容差 ±0.2 不变）
  - cube 俯仰 90° 探针 `(6.0,0,0)`、期望 `2.7`（原 `2.0`）
  - 立起立方体上方探针 `(0,0,6.0)`、期望 `2.0` → `(0,0,8.1)`、期望 `2.7`
  - 球探针 `(5.0,0,0)`、期望 `2.0` → `(6.75,0,0)`、期望 `2.7`（半径 3→4.05）
  - 球心 SDF 期望 `-3.0` → `-4.05`
- `tilt_can_stand_the_cone_axis_up_against_the_horizon`：
  - 水平锥高 h0 期望 `6.0` → `8.1`
  - 立起锥高 h90：原仅断言 `h90 > h0 + 1.0`（保留原阈值 1.0，未删弱）；新增精确断言 `approx(h90, 10.125)`（7.5×1.35）
  - 立起锥宽 w90 期望 `6.0` → `8.1`
  - 中间角 45° 仍断言 `h0 < h45 < h90`
- `frontal_width_matches_geometry`：
  - cube 0°：`8.0` → `10.8`
  - cube 45°：`8.0√2` → `10.8√2`
  - sphere（30°,20°）：`6.0` → `8.1`
  - cylinder 0°：`8.0` → `10.8`
  - cylinder 90°：`6.0` → `8.1`
- 新增 `body_scale_makes_every_body_larger_and_fits_tunnel`：
  - cube `frontal_width(0,0) == 8.0×1.35 = 10.8` ±0.01
  - sphere `ball_radius == 3.0×1.35 = 4.05` ±0.01
  - sphere `body_sdf((5,0,0)) == 5 − 4.05 = 0.95` ±1e-3
  - 全部 14 个 profile 偏航 0°/90° 的所有顶点 `|y| < 10` 且 `|z| < 10`
  - airliner 抽测：`frontal_width(0,0)`（翼展 4.8×2×1.35 = 12.96）`>= 6.4`

### `mod.rs`
- `metadata_declares_physics_fluid_sim`：参数规格数断言 `4` → `3`
- `initial_state_has_full_3d_tunnel_and_wind`：读数 `"风洞宽度 (tunnel width)"` 期望 `"20 m"` → `"<missing>"`
- 新增 `tunnel_width_control_is_gone`：
  - param specs 中没有 id `"tunnel_width"`；且 `param_set_mut().set("tunnel_width", 36.0).is_err()`
  - `trigger_action("tunnel_width")` → `Err(SimError::UnknownAction(_))`
  - 读数「风洞宽度 (tunnel width)」为 `"<missing>"`
  - 风洞线框固定边长 20：`WALL_COLOR && width == 0.3` 的 12 条棱，端点 `max |y| == 10.0`、`max |z| == 10.0`、`2×max_y == 20.0`（容差 1e-4）

## RED → GREEN evidence

### RED (tests written/updated first, implementation not yet touched)
`cargo test -p sci-sims flow` → **33 passed; 7 failed** (272 filtered out):
```
flow::bodies::tests::body_scale_makes_every_body_larger_and_fits_tunnel  — cube width 8
flow::bodies::tests::frontal_width_matches_geometry                      — approx(frontal_width(&cube, 0.0, 0.0), 10.8)
flow::bodies::tests::sdf_is_negative_inside_and_positive_outside         — cube center: -4
flow::bodies::tests::tilt_can_stand_the_cone_axis_up_against_the_horizon — horizontal cone height 6
flow::tests::metadata_declares_physics_fluid_sim                         — left: 4, right: 3
flow::tests::initial_state_has_full_3d_tunnel_and_wind                   — left: "20 m", right: "<missing>"
flow::tests::tunnel_width_control_is_gone                                — tunnel_width param should be removed
```
（测试用字面量缩放值而非 `BODY_SCALE`，因此 RED 是运行时断言失败，而非编译失败。）

### GREEN (after implementation; post-fmt re-run included)
- `cargo test -p sci-sims flow` → `test result: ok. 40 passed; 0 failed; 0 ignored; 0 measured; 272 filtered out; finished in 4.57s`
  - `flow::bodies::tests::body_scale_makes_every_body_larger_and_fits_tunnel ... ok`
  - `flow::tests::tunnel_width_control_is_gone ... ok`
- `cargo test -p sci-sims --lib bodies` → 18 passed, 0 failed（16 个 `flow::bodies::tests` + 2 个名字含 bodies 的 flow 测试）
- `cargo test -p sci-core -p sci-sims -p sci-viz` → sci-core 17 passed / sci-sims 312 passed / sci-viz 49 passed，0 failed（fmt 之后运行，包含全部 flow 测试）

## Test counts
- `cargo test -p sci-sims flow`：**40 passed**（Task 2 基线 38；+2 新增：`tunnel_width_control_is_gone`、`body_scale_makes_every_body_larger_and_fits_tunnel`）。其中 `flow::tests` 19、`flow::bodies::tests` 16，另有 5 个其他模块测试因名字含 `flow` 被该过滤器选中。
- `sci-sims` lib 共 **312 passed**（Task 2 报告 309；+2 本任务 = 311，另有 1 个并发其他模块测试变更被观测到，非本任务改动）。
- `cargo test -p sci-app wind_tunnel`：**1 passed, 0 failed**（`wind_tunnel_screen_renders_headlessly_with_rotation`）。
- `cargo test --workspace`：**417 passed, 0 failed** — sci-app 39 / sci-core 17 / sci-sims 312 / sci-viz 49（Doc-tests 0）。

## Verification outputs (final state)
- `cargo fmt --all -- --check` — exit 0（`FMT_EXIT=0`）
- `cargo clippy -p sci-sims --all-targets -- -D warnings` — exit 0，`Finished` 无警告
- `cargo clippy --workspace --all-targets -- -D warnings` — exit 0，`Finished` 无警告（含 sci-app）
- `cargo test -p sci-sims flow` — `test result: ok. 40 passed; 0 failed; 0 ignored; 0 measured; 272 filtered out`
- `cargo test -p sci-app wind_tunnel` — `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 38 filtered out`
- `cargo test --workspace` — 全绿：sci-app 39 / sci-core 17 / sci-sims 312 / sci-viz 49 passed，0 failed

## Deviations / notes
1. **Coordinator 裁定扩展 scope 到 `crates/sci-app/src/simulation.rs`（仅测试）**：删掉 `tunnel_width` 参数后，既有 `wind_tunnel_screen_renders_headlessly_with_rotation` 在 `set("tunnel_width", 36.0)` 处 panic（`UnknownParam("tunnel_width")`）。按裁定只删除加宽风洞的 `set` 与镜头拉远断言（及孤立的 `default_distance` 变量），保留 rocket 切换与后续 airfoil/j20 断言；未改 sci-app 生产代码。修复后 workspace 全绿。
2. 测试中的缩放期望值使用字面量（`8.1` / `10.8` / `4.05` / `10.125` 等）而非直接引用 `BODY_SCALE`，以保证 RED 是运行时行为失败；实现中 `BODY_SCALE` 唯一来源，供后续 Task 4–9 的测试引用。
3. `scale_profile` 在 `profiles()` 末尾、单凸体 `planes_from_faces` 计算之后调用，平面偏移只缩放一次；复合体 `parts` 的偏移同样只缩放一次。
4. 新增测试 `tunnel_width_control_is_gone` 在 brief 要求外多加了一条 `param_set_mut().set("tunnel_width", 36.0).is_err()` 断言；线框宽度用 `WALL_COLOR && width == 0.3` 过滤 12 条洞体棱验证 `±10` / 边长 20。
5. `tilt_can_stand...` 补了 brief 提及的 `h90 == 10.125` 精确断言（旧测试只有不等式）；原不等式阈值 `h0 + 1.0` 保留未改（仍通过：`10.125 > 9.1`），未删弱。
6. README 中仍有「风洞宽度」相关旧文案（`README.md:64,71,289,311,657,745,1194`），按 scope 与 Task 9 安排未改。
