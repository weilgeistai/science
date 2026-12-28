# ### Task 3: 去掉「风洞宽度」滑块 + 全部试验件整体放大一号（×1.35）

## Global Constraints（本任务同样适用）

- 只改 `crates/sci-sims/src/flow/bodies.rs` 与 `crates/sci-sims/src/flow/mod.rs`（以及 Task 3 的 `crates/sci-app/src/simulation.rs` 风洞 headless 测试一处、README 与台账）；不改 `body_sdf` / `drag_coefficient` / `wake_factor` / 粒子 / 涡街 / 激波 / 黑障计算逻辑（`BODY_SCALE` 只是把已算好的几何统一放大）。
- 不新增 `sci-core` 类型；逐面颜色只用现有 `Polygon.color`；不导入 glTF/贴图/新依赖。
- 每个渲染面必须是**平面凸多边形或三角形**（Newell 法线与顶点偏差 < 0.05，三角化保证平面）；面数预算：单个车辆渲染面 ≤ 420，全部 17 个试验件渲染面合计 ≤ 3200。
- 每个车辆 `parts`（物理凸块）非空、原点 `(0,0,0)` 在体内（`body_sdf < 0`）、`faces` 非空、`face_materials` 若为 `Some` 则长度 == `faces.len()`。
- 所有放大后的试验件顶点必须落在固定风洞内：|y| < 10、|z| < 10（半宽/半高 10，边长 20）。
- 科幻 IP 注记：白帝/超极希露芙/Mave 的名字或动作说明中必须出现「科幻」或「虚构」字样（白帝：科幻 IP 概念机；雪风：动画《战斗妖精雪风》虚构机体）。
- 验证三件套每个任务收尾全绿：`cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`。
- README 计数一律实测（本计划开工基线 405：app 39 / core 17 / sims 300 / viz 49）。

---

### Task 3: 去掉「风洞宽度」滑块 + 全部试验件整体放大一号（×1.35）

**Files:** Modify `crates/sci-sims/src/flow/bodies.rs`、`crates/sci-sims/src/flow/mod.rs`、`crates/sci-app/src/simulation.rs`（风洞 headless 测试里删掉 widen-tunnel 块：设置 `tunnel_width=36` 与「镜头拉远」断言，保留火箭/翼型/超音速断言）

**bodies.rs：**
- `pub const BODY_SCALE: f32 = 1.35;`
- 在 `profiles()` 末尾对每个 profile 做统一缩放（helper `fn scale_profile(profile: &mut BodyProfile, s: f32)`）：`faces` 每个顶点 `* s`；`ball_radius` 乘 `s`；`planes` 与 `parts` 里每条 `(n, off)` 的 `off *= s`（法线不变）。不改变 `id`/`name`/`cd_base`/`streamline`/`nose_angle`。
- 断言 `BODY_SCALE` 后所有 profile 顶点 |y|、|z| < 10（测试）。

**flow/mod.rs（删洞宽滑块）：**
- 删除 `PARAM_TUNNEL_WIDTH` 常量、`ParamSpec{ id: PARAM_TUNNEL_WIDTH, … }`（参数规格 4→3）、`reset()` 里对它的 `set`、`output()` 里 `tunnel_width_display` 与读数「风洞宽度 (tunnel width)」。
- `tunnel_half_y()` / `tunnel_half_z()` 直接返回 `TUNNEL_HALF_DEFAULT`（不再查 params）；删除 `TUNNEL_WIDTH_DEFAULT` 或只在需要处用 `2.0 * TUNNEL_HALF_DEFAULT`。
- METADATA `hint` 删除「用「风洞宽度」滑块把洞变宽，」；模块头文档「The tunnel cross-section can be widened with a slider」删掉。
- 测试更新：`metadata_declares_physics_fluid_sim` 参数个数 4→3；`initial_state_has_full_3d_tunnel_and_wind` 删除/改写 `风洞宽度` 读数为 `assert_eq!(readout(&output, "风洞宽度 (tunnel width)"), "<missing>")`；新增 `tunnel_width_control_is_gone`（参数 id 里没有 `tunnel_width`、`sim.trigger_action("tunnel_width")` 为 `UnknownAction`、读数缺该项、风洞线框宽度固定 20）。
- bodies.rs 既有被缩放影响的期望值按 `BODY_SCALE` 改写（不得删弱）：`sdf_is_negative_inside_and_positive_outside`（cube 中心 −4→−4·1.35、面 x=4→5.4、球半径 3→4.05、立起测试坐标同乘）、`frontal_width_matches_geometry`（8→10.8、圆柱 8/6→10.8/8.1、球 6→8.1）、`tilt_can_stand_the_cone_axis_up`（6→8.1、7.5→10.125 等，按 1.35 换算）。
- 新增 `body_scale_makes_every_body_larger_and_fits_tunnel`：cube `frontal_width` == 8·1.35 ±0.01；sphere `ball_radius` == 3·1.35 ±0.01 且 `body_sdf((5,0,0))` == 5−4.05；每个 profile 旋转 0°/90° 的所有顶点 |y|<10 且 |z|<10；非 cube 车辆抽测（如 airliner 翼展 ≥ 6.4）。

- [ ] RED（先写新/改后的测试）→ 实现 → GREEN；三件套全绿。

---
