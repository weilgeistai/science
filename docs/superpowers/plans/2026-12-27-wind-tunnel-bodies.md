# 风洞试验件加细（F1 / 白帝 / 雪风两代 / 既有 5 件 + 火箭 + 整体大一号 + 去洞宽滑块）实施计划

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 把风洞模拟的 9 个车辆试验件（F1 赛车替换原赛车、面包车、客机、F-16、歼-20、白帝空天战机、FFR-31MR/D 超极希露芙、FFR-41MR Mave、火箭）从粗凸块换成放样/翼型/逐面材质细节模型；所有试验件整体放大一号（×1.35）；删除没用的「风洞宽度」滑块与读数；全程不动绕流物理。

**Architecture:** 渲染几何与物理几何解耦：`BodyProfile.faces` 是精细渲染面片（带 `face_materials` 逐面配色），`BodyProfile.parts` 只由独立的粗略凸块生成（SDF 并集）。新增 `loft_x` / `naca4_loop` / `wing_from_airfoil` 三个几何辅助函数、`BodyMaterial` 材质枚举与 `BODY_SCALE` 整体缩放；`flow/mod.rs` 只在绘制上色、动作按钮、参数/读数、METADATA 上做最小接线。

**Tech Stack:** Rust 2024 workspace（sci-core / sci-sims / sci-viz / sci-app），无新依赖；无 git 仓库（用 `.superpowers/sdd/<plan>/progress.md` 手动台账，不 commit）。

**Spec:** `docs/superpowers/specs/2026-12-26-wind-tunnel-bodies-design.md`（含用户 2026-12-27 追加：F1 替换赛车、白帝、雪风两代、A 插队先做、整体放大一号、去掉风洞宽度滑块）

## Global Constraints

- 只改 `crates/sci-sims/src/flow/bodies.rs` 与 `crates/sci-sims/src/flow/mod.rs`（；其余 crate 仅 Task 3 改 sci-app 风洞 headless 测试一处；不改 `body_sdf` / `drag_coefficient` / `wake_factor` / 粒子 / 涡街 / 激波 / 黑障计算逻辑（`BODY_SCALE` 只是把已算好的几何统一放大）。
- 不新增 `sci-core` 类型；逐面颜色只用现有 `Polygon.color`；不导入 glTF/贴图/新依赖。
- 每个渲染面必须是**平面凸多边形或三角形**（Newell 法线与顶点偏差 < 0.05，三角化保证平面）；面数预算：单个车辆渲染面 ≤ 420，全部 17 个试验件渲染面合计 ≤ 3200。
- 每个车辆 `parts`（物理凸块）非空、原点 `(0,0,0)` 在体内（`body_sdf < 0`）、`faces` 非空、`face_materials` 若为 `Some` 则长度 == `faces.len()`。
- 所有放大后的试验件顶点必须落在固定风洞内：|y| < 10、|z| < 10（半宽/半高 10，边长 20）。
- 科幻 IP 注记：白帝/超极希露芙/Mave 的名字或动作说明中必须出现「科幻」或「虚构」字样（白帝：科幻 IP 概念机；雪风：动画《战斗妖精雪风》虚构机体）。
- 验证三件套每个任务收尾全绿：`cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`。
- README 计数一律实测（本计划开工基线 405：app 39 / core 17 / sims 300 / viz 49）。

## 追加要求（用户 2026-12-27 晚）

- **辅助黑线调细**：`emit_body` 轮廓线 `width: 0.22 → 0.07`（圆锥等多面体不再发黑），隧道线框宽度不动；Task 5 加测试钉住试验件描边 width ≤ 0.1。
- **形状尽量接近真实**：车辆/飞机/火箭外形与比例贴近真实型号（真实长宽高比例与标志性特征），在 420 面上限内优先保证可辨识度与真实比例；科幻 IP 机体按公开设定近似。

## Review Focus

1. **物理几何与渲染几何混淆**：如果 `parts` 仍从精细 `faces` 推导（`convex_planes_from_faces`），精细外形会把 SDF 变成凹/自交，粒子穿模——物理块必须独立于渲染面。
2. **非平面四边形**：放样/翼型相邻剖面顶点不共面时凸多边形填充会画错；非平面处必须拆成三角形（测试用 Newell 法线逐面检查）。
3. **材质数组错位/越界**：`face_materials` 与 `faces` 顺序一一对应；长度不符或 `BodyMaterial::Body` 颜色回归会导致整车变色或 panic（长度断言 + 既有纯色体回归测试）。
4. **缩放漏项**：`BODY_SCALE` 必须同时作用于 `faces` 顶点、`ball_radius`、`planes` 偏移、`parts` 偏移；漏掉任何一项会出现「画得大但碰撞小」或球体 SDF 与网格尺寸不符。
5. **动作/参数/标签联动**：新增 3 个 id（`baidi` / `super_sylph` / `mave`）、`race_car` 改名、删除 `tunnel_width` 参数与读数后，动作按钮、`body_switch_actions_cover_all_test_bodies`、参数个数断言（4→3）、读数断言、METADATA 提示、README 必须同步。

---

### Task 1: 材质数据契约与渲染接线

**Files:**
- Modify: `crates/sci-sims/src/flow/bodies.rs`（`BodyProfile` 加字段 + `BodyMaterial` + `material_color`）
- Modify: `crates/sci-sims/src/flow/mod.rs`（`emit_body` 逐面上色）

**Interfaces:**
- Produces:
  ```rust
  #[derive(Debug, Clone, Copy, PartialEq, Eq)]
  pub enum BodyMaterial { Body, Glass, Tire, Light, Engine, Dark, StripeBlue, StripeRed }
  pub fn material_color(m: BodyMaterial) -> Rgba; // Body 以外的固定色；Body 由调用方用 profile.color
  pub struct BodyProfile { /* 既有字段不变 */ pub face_materials: Option<Vec<BodyMaterial>> }
  ```
- 固定色（`material_color`；`Body` 分支返回 `Rgba::rgb(0, 0, 0)` 且不被使用）：`Glass = rgb(30, 58, 95)`、`Tire = rgb(26, 26, 30)`、`Light = rgb(253, 224, 71)`、`Engine = rgb(100, 116, 139)`、`Dark = rgb(45, 55, 72)`、`StripeBlue = rgb(59, 130, 246)`、`StripeRed = rgb(239, 68, 68)`。
- `emit_body`：有 `face_materials` 且 `index < len` 时 `Body => self.body_color`、其余 `material_color(m)`；否则 `self.body_color`；最终仍 `translucent(color, 210)`。描边线不变。

- [ ] **Step 1: 写失败测试**（bodies.rs tests）
  - `material_colors_are_distinct`：7 个非 `Body` 材质的 RGB 两两不同，且都 ≠ `profiles()` 里所有车辆主色。
  - `materialized_profiles_align_with_faces`：`profiles()` 中凡 `face_materials.is_some()`，其长度 == `faces.len()`（当前恒为空过；后续任务变成真护栏）。
- [ ] **Step 2: 写失败测试**（flow/mod.rs tests）
  - `face_materials_color_the_rendered_polygons`：拿 `race_car`，直接把 `sim.body_body.face_materials = Some(vec![BodyMaterial::Tire; faces.len()])`，`output()` 断言试验件多边形颜色全为 `translucent(material_color(Tire), 210)`；再设回 `None` 断言全部为 `translucent(body_color, 210)`。先跑 `cargo test -p sci-sims flow` 确认 RED。
- [ ] **Step 3: 实现** 枚举、`material_color`、`BodyProfile.face_materials: Option<Vec<BodyMaterial>>`（14 个现有构造点全部填 `None`）、`emit_body` 逐面上色。
- [ ] **Step 4: 验证** —— 三件套全绿；bodies/flow 既有测试零改动。

---

### Task 2: 几何辅助库（放样 / NACA 翼型 / 物理凸块解耦 / 球极盖修复）

**Files:** Modify `crates/sci-sims/src/flow/bodies.rs`

**Interfaces:**
- Produces:
  ```rust
  const LOFT_SEGMENTS: usize = 16;
  pub(crate) struct LoftSection { pub x: f32, pub half_w: f32, pub half_h: f32, pub z_center: f32 }
  fn loft_x(sections: &[LoftSection]) -> PartFaces; // 椭圆环沿 x 放样：相邻环四边若共面(<1e-4)用四边形，否则拆两个三角形；首尾用椭圆环多边形封口
  fn naca4_loop(thickness: f32, camber: f32, camber_pos: f32, n: usize) -> Vec<(f32, f32)>; // 闭合翼型环，x∈[0,1] 弦向、y 厚度，n 为每表面点数，首尾在尾缘相接（不重复点）
  pub(crate) struct AirfoilStation { pub x_le: f32, pub y: f32, pub z: f32, pub chord: f32 }
  fn wing_from_airfoil(loop_: &[(f32, f32)], root: AirfoilStation, tip: AirfoilStation) -> PartFaces; // 每环点对应 root→tip 的蒙皮拆三角形，两端面用翼型环多边形封口
  fn compound_with_physics(render_parts: Vec<PartFaces>, physics_blocks: Vec<PartFaces>) -> (Vec<Vec<Vec3>>, Vec<PartPlanes>); // faces 来自 render_parts，planes 来自 physics_blocks
  ```
- `sphere_mesh` 极盖改为 `lons` 个三角形（单一极点顶点 + 环上相邻两点），不再拼重复顶点多边形；简单立体分段：`prism_faces` 圆柱 16→24、`cone_faces` 圆锥 12→24、`sphere_mesh` 14×6 → 24×10（几何/物理语义不变：圆柱仍 r3 长 8，圆锥仍 −4.5..3.0 r3，球 SDF 仍精确半径 3）。
- `compound_parts` 保留给翼型（或内部委托 `compound_with_physics(parts.clone(), parts)`）。

**测试（钉死）：**
- `loft_faces_are_planar_and_convex`：三截面放样，每个面顶点数 ≥3、顶点到自身平面 < 0.05、投影到法线平面后为凸（叉积同号；三角形天然通过）。
- `naca4_loop_matches_thickness_and_is_closed`：`naca4_loop(0.12, 0.0, 0.4, 12)` 点数 24、最大 |y| 在 0.06±0.005、最大 x 与最小 x 分别接近 1.0 与 0.0（1e-3），无相邻重复点。
- `wing_from_airfoil_has_planar_triangles_and_taper`：根弦 2.0 梢弦 1.0、半展 4：存在三角形且全部平面；梢部顶点 y≈4、根≈0，梢端弦向跨度约为根的 1/2（容差 10%）。
- `compound_with_physics_ignores_render_faces_for_sdf`：渲染面片是远离原点（x=8..9）的盒子，物理块是 |x|≤2 的盒子；`body_sdf((6,0,0))` ≈ +4（物理块决定）、`(0,0,0)` 在体内。
- `sphere_mesh_polar_caps_have_no_degenerate_faces`：所有面 Newell 法线长度 > 1e-4 且面内无重复顶点（旧极盖会红）。

- [ ] RED（写测试先跑 `cargo test -p sci-sims bodies`）→ 实现 → GREEN（含既有 `profiles_cover_solids_and_vehicles` 与 `frontal_width_matches_geometry` 仍绿）。

---

### Task 3: 去掉「风洞宽度」滑块 + 全部试验件整体放大一号（×1.35）

**Files:** Modify `crates/sci-sims/src/flow/bodies.rs`、`crates/sci-sims/src/flow/mod.rs`、`crates/sci-app/src/simulation.rs`（风洞 headless 测试里删掉 widen-tunnel 块）

**sci-app（simulation.rs）：** `wind_tunnel_screen_renders_headlessly_with_rotation` 里删除设置 `tunnel_width=36` 与「镜头拉远」断言（参数已不存在），保留切到火箭与后续翼型/超音速断言。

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

### Task 4: F1 赛车（替换 `race_car`）

**Files:** Modify `crates/sci-sims/src/flow/bodies.rs`（`race_car` 段）、`crates/sci-sims/src/flow/mod.rs`（动作标签/说明）

**要求（渲染 `faces`，全部用 Task 2 辅助；坐标按放大前基准写，统一由 `BODY_SCALE` 放大）：**
- 车身：`loft_x` 6 段扁圆截面（鼻锥细 → 座舱段宽 → 引擎盖收窄 → 尾段），x 约 −5.0..4.4，宽 ≤1.5、高 ≤1.0。
- 前翼：两片薄翼面 + 左右端板（x≈−4.6..−3.6，y 到 ±2.2）；鼻锥从车体伸出。
- 尾翼（大、高）：主翼面 + 左右端板 + 鹅颈支柱（x≈3.4..4.6，z≈1.8..2.2，y 到 ±2.0）。
- 4 个外露轮胎：沿 y 的圆柱（24 段，半径约 0.75，后轮更宽），位于前后轴、车体外侧 y≈±1.65，配轮毂盖（Engine）。
- 座舱：开口深色面（Dark）、头盔小凸块（StripeRed 或 Light）、halo 保护架（3 段细薄凸块跨过座舱上方）。
- 侧箱进气口（Dark）、底板/扩散器（Dark/Engine）、前后灯面（Light）。
- 物理块 `parts`（独立于渲染）：3–5 个粗略凸块（主体棱柱 / 前翼薄板 / 尾翼薄板 / 鼻锥楔），原点在体内。
- `face_materials`：主色 `Body`（`color = RED`）+ 至少用到 Tire、Engine、Dark、Light、Glass、StripeRed 六种非 Body 材质。
- `id` 保持 `"race_car"`；`name` 改 `"F1 赛车 (F1 car)"`；`cd_base = 0.7`、`streamline = 0.35`、`nose_angle = None`；flow/mod.rs 动作 label `"F1 赛车 (F1 car)"`、description「开轮式 F1 赛车：前翼、大尾翼和大后轮带来下压力，也带来不小的阻力——转一转看空气怎么绕过尾翼」。

**测试（钉死）：**
- `f1_car_has_wheels_wings_and_materials`：Tire 面 ≥ 4 且 Tire 顶点 y 有正有负、x 有前后（后轮更宽：后轴 Tire 顶点 x 跨度 > 前轴？按实际实现断言「前轴与后轴都能找到 Tire 面」即可）；全部面最高 z > 1.8·BODY_SCALE（尾翼）；非 Body 材质种类 ≥ 5；渲染面 ≤ 420。
- `f1_car_name_and_action_mention_f1`：`race_car.name` 含 `"F1"`，`WindTunnelSim::actions()` 里 `race_car` label 含 `"F1"`。
- 既有通用测试（平面/中心在体内/迎风尺寸/阻力/旋转）对 `race_car` 仍绿。

---

### Task 5: 面包车 + 民航客机加细

**Files:** Modify `bodies.rs`（`van`、`airliner` 段）

**面包车：** 车头 3 段 `loft_x` 放样（前保险杠、斜挡风玻璃、直立车厢）；侧窗带（Glass）/挡风玻璃（Glass）；4 轮胎（Tire，圆柱 24 段）+ 轮拱（Dark）；前格栅/保险杠（Dark）、前后灯（Light）；侧滑门缝与把手（Dark 细面）。物理块：3–4 个粗略凸块（车头楔 + 车厢盒 + 底盘）。`cd_base = 0.7`、`streamline = 0.0` 不变；`face_materials` 用 Body/Glass/Tire/Dark/Light/Engine。

**客机：** 机身 `loft_x` 旋转体（圆机头 → 等径机身 → 尾段收细上翘 → 尾锥尖）；驾驶舱窗带（Glass）；NACA 四位机翼 `naca4_loop(0.12, 0.02, 0.4, 10)` + `wing_from_airfoil` 左右翼（后掠、小上反、翼梢小翼竖片）、平尾、垂尾（StripeBlue 或 Body）；2 个发动机短舱（`loft_x` 圆柱 + 进气唇环，Dark 内壁）挂翼下；主色 `BLUE` + Glass 窗带 + StripeBlue 尾翼条纹。物理块：机身粗圆柱近似 + 翼薄板 + 尾翼薄板。`cd_base = 0.38`、`streamline = 0.8`、`nose_angle = Some(0.0)` 不变。

**测试（钉死）：**
- `van_has_glass_wheels_and_loft_body`：Glass 面 ≥2、Tire 面 ≥4、Dark 面 ≥3，渲染面 ≤420，物理块 ≤ 5。
- `airliner_uses_airfoil_wings_and_nacelles`：渲染面含三角形翼面 + Dark/Glass/StripeBlue 材质；face total ≤420；`body_sdf` 中心在体内；翼展 `frontal_width(&p, 0.0, 0.0) ≥ 6.4`（1.35×4.8 左右）。
- 既有 `streamlined_shapes_reduce_vortex_shedding` 对 airliner 仍绿。

---

### Task 6: F-16 + 歼-20 加细

**Files:** Modify `bodies.rs`（`f16`、`j20` 段）

**F-16：** 机头雷达罩 `loft_x`（尖锥圆滑过渡）、单发机身、腹部进气道（Dark 内壁 + 唇环）、气泡座舱（Glass）、边条翼（lerx）、切尖三角翼（NACA 0006 薄翼 `wing_from_airfoil` 左右）、单大垂尾（StripeRed）、水平尾翼、单尾喷口（Engine/Dark）。物理块：机身粗圆柱 + 翼薄板 + 垂尾薄板。`cd_base = 0.45`、`streamline = 0.62`、`nose_angle = Some(0.0)` 不变。

**歼-20：** 修长机头放样、宽扁隐身机身（`STEEL` 主色）、鸭翼（薄翼）、大后掠三角翼（NACA 薄翼）、双外倾垂尾（薄）、锯齿尾缘（或三角尾部）、双发尾喷口（Engine/Dark）、Glass 座舱。物理块：机身 + 翼薄板 + 双垂尾薄板。`cd_base = 0.42`、`streamline = 0.75` 不变。

**测试（钉死）：**
- `f16_and_j20_are_refined_with_distinct_materials`：两者 `face_materials` 各含 ≥4 种材质且长度 == faces.len()；渲染面各 ≤420；F-16 只有 1 个垂直尾翼（z>1.9·scale 的顶点 y 全在 ±0.4·scale 内），J-20 有外倾双垂尾（高 z 顶点 y 有正有负且 |y|>0.9·scale）。
- 既有 `streamlined_shapes_reduce_vortex_shedding` 里 `j20.parts.len() > f16.parts.len()` 保持成立。

---

### Task 7: 白帝空天战机（新试验件）

**Files:** Modify `bodies.rs`（新增 profile，插在 `j20` 之后）、`flow/mod.rs`（动作按钮 + METADATA 文案）

**定义：** `id = "baidi"`，`name = "白帝空天战机 (Baidi space fighter · 科幻概念)"`，`color = Rgba::rgb(203, 213, 225)`，`cd_base = 0.40`，`nose_angle = Some(0.0)`，`streamline = 0.8`。
- 渲染：菱形棱线机头 + 宽扁隐身机身放样（`loft_x`，x ≈ −5.4..4.2）；**可变后掠主翼**：左右各一片 NACA 薄翼（后掠角取中间位置 ~35°，翼根转轴位置用深色小凸块标出）；鸭翼（小三角薄翼）；**外倾双垂尾**（`canted_fin_xz` ±20°）；双发二维扁喷口（薄盒，Dark/Engine）；半埋式进气道（Dark）；Glass 座舱盖；浅灰主色 + StripeRed 标识面；翼展 |y| 约 4.8（放大前）。
- 物理块：机身粗棱柱 + 翼薄板 + 尾翼薄板（3–5 块，原点在体内）。
- 动作：`ActionSpec { id: "baidi", label: "白帝空天战机 (Baidi · 科幻概念)", description: "南天门计划科幻 IP 概念机（虚构，不是真实装备）：可变后掠翼 + 隐身棱线机身 + 外倾双垂尾" }`。METADATA `summary`/`hint` 只做枚举名更新（见 Task 9）。

**测试（钉死）：**
- `baidi_is_fictional_stealth_fighter_with_swept_wings`：`profiles()` 中位于 `j20` 后、`rocket` 前；`name` 含 `"白帝"` 与 `"科幻"`；动作 label/description 含「科幻」或「虚构」；face_materials 对齐且 ≥4 种；渲染面 ≤420；`frontal_width(&p,0,0) > 8.0·1.35`；垂尾顶点（z > 1.5·scale）y 有正有负且 |y| > 0.9·scale。
- `profiles_cover_solids_and_vehicles` 更新为 15 个 id 顺序（含 `baidi`，Task 8 再改 17）。

---

### Task 8: 战斗妖精雪风两代（Super Sylph + Mave）

**Files:** Modify `bodies.rs`（新增两个 profile，顺序 `super_sylph`、`mave` 位于 `baidi` 后 `rocket` 前）、`flow/mod.rs`（动作按钮）

**FFR-31MR/D 超极希露芙：** `id = "super_sylph"`，`name = "超极希露芙 FFR-31MR/D (Super Sylph · 雪风前代)"`，`color = Rgba::rgb(203, 213, 225)`，`cd_base = 0.42`，`nose_angle = Some(0.0)`，`streamline = 0.68`。
- 渲染：长尖机头 + 放样机身（x ≈ −5.3..4.3）；**W 形主翼**：左右各两段——内段**后掠**（NACA 薄翼，翼根到 y≈2.2）、外段**前掠**（前缘在翼梢处更靠前，y≈2.2..4.6）；座舱与双发短舱**架在翼面上方**（两个细长放样短舱 z≈0.7..1.4，y≈±1.0，配支柱薄板；喷口 Engine/Dark）；双垂尾（薄，StripeBlue）+ 腹鳍；Glass 座舱。物理块：机身 + W 翼薄板 + 短舱盒（3–5 块）。
- 动作：`label: "超极希露芙 (Super Sylph)"`, `description: "动画《战斗妖精雪风》中的虚构战机（雪风前代）：W 形翼（内段后掠 + 外段前掠）+ 翼面上方的发动机短舱"`。

**FFR-41MR Mave：** `id = "mave"`，`name = "雪风 FFR-41MR Mave (Mave · 雪风后继)"`，`color = Rgba::rgb(226, 232, 240)`，`cd_base = 0.38`，`nose_angle = Some(0.0)`，`streamline = 0.82`。
- 渲染：**无垂直尾翼**；**前掠主翼**（左右 NACA 薄翼，翼尖前缘 x < 翼根前缘 x，轻微上反）；机身上下左右 4 个进气口（Dark 内壁面）；双发**二维扁平矢量喷口**（两片扁矩形盒，Engine/Dark）；尖削机头 + Glass 座舱；浅灰白主色 + StripeRed 条纹。物理块：机身 + 前掠翼薄板 + 双喷口盒（3–5 块）。
- 动作：`label: "雪风 FFR-41MR Mave"`, `description: "动画《战斗妖精雪风》中的虚构战机（雪风后继）：无垂尾、前掠可折翼、机身四周 4 个进气口、双发二维矢量喷口"`。

**测试（钉死）：**
- `super_sylph_has_w_wing_and_raised_nacelles`：`name` 含「超极希露芙」；动作 description 含「虚构」；face_materials 对齐且 ≥4 种；外段前掠：y>4.0·scale 的最小 x < y≈2.0·scale 处的最小 x；短舱顶点最低 z > 0.5·scale；面数 ≤420。
- `mave_is_tailless_forward_swept`：`name` 含「Mave」；description 含「虚构」；前掠：y>4.0·scale 的最小 x < y≈1.0·scale 的最小 x；无垂尾：z > 1.2·scale 且 |y| < 0.4·scale 的顶点数 == 0；材质含 Dark 与 StripeRed；面数 ≤420。
- `profiles_cover_solids_and_vehicles` 更新为 17 个 id：`cube, tetrahedron, octahedron, pyramid, cylinder, cone, sphere, race_car, van, airliner, f16, j20, baidi, super_sylph, mave, rocket, airfoil`。
- `vehicle_profiles_are_built_from_convex_planar_blocks` 循环列表加入 `baidi, super_sylph, mave`。

---

### Task 9: 火箭加细 + 动作/标签/METADATA/README 收尾

**Files:** Modify `bodies.rs`（`rocket` 段）、`flow/mod.rs`（METADATA、测试）、`README.md`

**火箭：** 多级箭体（`loft_x` 变径圆柱：整流罩圆锥 → 上面级 → 级间深色段 → 芯级 → 尾裙）、4 片尾翼薄楔、内凹喷口（`loft_x` 扩张喷管 + Dark 内壁）、机身分段色带（Body/StripeRed/Engine）。物理块：芯级圆柱近似 + 4 尾翼盒（≤6 块）。`cd_base = 0.55`、`streamline = 0.6`、`nose_angle = Some(0.0)` 不变。

**flow/mod.rs 收尾：**
- `body_switch_actions_cover_all_test_bodies` 更新：`race_car` 期望 `"F1"`，新增 `("baidi", "白帝")`、`("super_sylph", "超极希露芙")`、`("mave", "Mave")`；未知 id `"torus"` 仍 `UnknownAction`。`metadata_declares_physics_fluid_sim` 动作数 14→17，并断言存在 `baidi`/`super_sylph`/`mave`。
- METADATA `summary`/`hint` 更新枚举：F1 赛车、面包车、民航客机、F-16、歼-20、白帝（科幻概念）、雪风两代（超极希露芙 / Mave）、火箭、翼型；`hint` 不再提风洞宽度；`note` 教学简化句更新为「车辆与飞机外形是精细多边形，绕流碰撞用少量凸块平面并集近似」；白帝/雪风注明虚构。
- 模块头文档与 `bodies.rs` 陈旧计数更新（「七个立体、五个车辆」→ 17 个试验件的实际描述）。
- **README**：风洞条目（新模型、F1 改名、白帝/雪风虚构注记、试验件整体放大、去掉风洞宽度滑块）、运行说明左侧按钮列表与操作、科学依据/教学简化（渲染精细 vs 碰撞凸块近似、NACA 翼型、可变后掠/前掠翼）、覆盖清单、测试计数改实测。

**测试（钉死）：**
- `rocket_has_nozzle_skirt_and_banded_body`：`face_materials` 含 Dark（喷口内壁）与 Engine/StripeRed，长度对齐；面数 ≤420；物理块 ≤6。
- `all_vehicles_stay_within_face_budget_and_have_materials`：对 9 个车辆逐个断言：`face_materials` Some 且长度 == faces.len()、非 Body 材质 ≥3 种、渲染面 ≤420；全部 17 个 profile 渲染面合计 ≤3200。

---

## Self-Review 记录

1. **Spec 覆盖**：T3 含 sci-app 风洞 headless 测试清理；9 个车辆全部有任务（T4 F1 / T5 面包车+客机 / T6 F-16+20 / T7 白帝 / T8 雪风两代 / T9 火箭）；逐面材质 T1；渲染/物理解耦 T2 `compound_with_physics`；圆滑度（24 分段 + 球极盖修复）T2；整体放大一号 + 去洞宽滑块 T3；README/Sci-IP 注记 T7/T8/T9。
2. **类型一致性**：`BodyMaterial`/`material_color`/`face_materials`（T1）被 T4–T9 使用；`loft_x`/`naca4_loop`/`wing_from_airfoil`/`compound_with_physics`（T2）被 T4–T9 使用；`BODY_SCALE`（T3）在 T4–T9 测试换算中使用；`AirfoilStation` 字段四处一致。
3. **Review Focus 对应测试**：物理/渲染解耦 → T2 `compound_with_physics_ignores_render_faces_for_sdf`；非平面 → T2 `loft_faces_are_planar_and_convex` / `wing_from_airfoil_has_planar_triangles_and_taper`；材质错位 → T1 `materialized_profiles_align_with_faces` / `face_materials_color_the_rendered_polygons` + T9 总量测；缩放漏项 → T3 `body_scale_makes_every_body_larger_and_fits_tunnel` + 既有 SDF/尺寸测按 1.35 改写；动作/参数/标签 → T3 参数与读数测试、T4/T7/T8/T9 动作测试。
4. **比例**：坐标细节留给实现（只钉死特征、尺寸范围、材质、验收断言与预算）；无转录式代码。
