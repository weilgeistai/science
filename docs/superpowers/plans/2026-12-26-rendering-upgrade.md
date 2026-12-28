# 渲染升级（光照 / 着色 / 接触阴影 / 抗锯齿）Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.
> **本仓库特例**：`science/` 不是 git 仓库——没有 commit 步骤。每个 Task 完成后写
> `.superpowers/sdd/2026-12-26-rendering-upgrade/task-N-report.md`，主会话记 `progress.md` 台账；
> 每个 Task 派全新实现者 + 全新复审员。

**Goal:** 给平台渲染器加真光照与材质（面法线 Lambert + Blinn-Phong 高光 + 轮廓光、按投影半径自适应的
球着色、接触阴影、背景渐变、凹多边形正确填充），让全部模拟一次性从「平面示意图」变成「有体积的软件」。

**Architecture:** 纯 CPU 着色，零新依赖，不改 `Scene3D` 的既有图元语义。`sci-core` 只**增两个可选字段**
（`shadows` / `unlit_polygons`）；`sci-viz` 新增 `lighting.rs`（纯函数光照数学，可无头单测），
`scene.rs` 的绘制路径改为「先算光照 → 再画」，多边形凹形走耳切三角化兜底。

**Tech Stack:** Rust workspace；egui/epaint 0.38（自带 `egui::Hsva`，无 HSL 助手）。

**Spec:** `docs/superpowers/specs/2026-12-26-rendering-upgrade-design.md`（含 builder check 8 问裁定节）。

## Global Constraints

- **零新依赖**；`unsafe_code = "forbid"`；clippy `-D warnings`；非测试代码无 unwrap/expect/panic。
- `Polygon` **绝不加字段**（无 `Default`，全仓 33 处构造点）；只有 `Scene3D` 可加字段（9 处构造点均写了
  `..Scene3D::default()` → 免费）。
- **本项目 z 是竖直轴**（相机 `up = (0,0,1)`）→ 地面在 **XY 平面**。
- `collect_items` 的「每个图元一个 item」结构**不变**（`sci-viz` 自己的两个测试断言 `items.len()`）；
  着色颜色**在绘制时计算**，不写回 `ItemKind`（既有颜色断言不受影响）。
- 深度排序与半透明规则不变；标签后画规则不变；`draw_images` 仍是最底层。
- 验证三件套全绿：`cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings
  && cargo test --workspace`。
- **所有模拟的源码一行不改**（除非该模拟自己声明 `shadows`/`unlit_polygons`，那是各自项目的事）。

## Review Focus

1. **教学配色不被破坏**：C 灰 / O 红 / H 白 / Na 紫 / Fe 灰黑等必须仍可辨 → 亮度调整只改 HSV 的 V，
   S≥0.2 时 |ΔH| ≤ 2°，S<0.2 用 RGB 距离判定。（T1 测试）
2. **退化几何不能产生 NaN 颜色**：风洞 `sphere_mesh` 的极盖是 25 个重合点（面积 0）→ Newell 法线 ≈ 0 →
   必须跳过光照、用原色，且**不得丢弃该多边形**（否则画面出洞）。（T1/T3）
3. **双面光照**：绕向不一致的几何（`extrude_*` 两盖同向、`mirror_y` 翻转）不能导致半边高光反常 →
   高光半程向量须把法线翻向相机。（T1）
4. **画家顺序不被破坏**：mesh 没有深度缓冲 → 大球必须**各自独立 mesh**，不得合成全局 mesh
   （否则风洞粒子与车身的前后关系会错）。（T4）
5. **透明锚点球不再画黑环**：`draw_sphere` 的描边环写死 `rgba(0,0,0,90)`，不看球自身 alpha →
   反应模拟的 alpha=0 锚点球今天仍画出一圈黑环；新代码必须尊重 alpha。（T4）

---

### Task 1: `lighting.rs` 光照数学（纯函数，无头可测）

**Files:**
- Create: `crates/sci-viz/src/lighting.rs`
- Modify: `crates/sci-viz/src/lib.rs`（`pub mod lighting;`（或 `pub(crate) mod`——需被 scene.rs 用；
  单测在同 crate 内即可 → `pub(crate)` 足够））

**Interfaces（钉死）：**
```rust
pub(crate) const LIGHT_DIR: Vec3 = Vec3::new(-0.4511, -0.5513, 0.7017); // 世界空间主光（左上前方），已归一化
pub(crate) const AMBIENT: f32 = 0.35;        // 环境补光占比
pub(crate) const DIFFUSE: f32 = 0.85;        // 主光漫反射上限
pub(crate) const SPECULAR: f32 = 0.35;       // 高光强度
pub(crate) const SHININESS: f32 = 24.0;      // 高光指数
pub(crate) const RIM: f32 = 0.25;            // 轮廓光强度
pub(crate) const RIM_POWER: f32 = 2.0;

/// 面的世界空间法线（Newell，对全部角点平均）。退化（长度 < 1e-6）返回 None。
pub(crate) fn face_normal(corners: &[Vec3]) -> Option<Vec3>;

/// 给定基色与法线，返回着色后的颜色（保色相）。
pub(crate) fn shade(base: Rgba, normal: Vec3, view: Vec3) -> Rgba;

/// 亮度调整（只改 V，保 H/S）；S < 0.2 时按 RGB 等比缩放。
pub(crate) fn adjust_value(base: Rgba, factor: f32) -> Rgba;
```
- `face_normal` 用 **Newell**：法线长度 < 1e-6 → `None`（退化）。
- `shade`：
  - `n = normal.normalized()`；`l = LIGHT_DIR`；`v = view.normalized()`（由调用方给相机→点方向）；
  - 漫反射 `d = AMBIENT + DIFFUSE * |n·l|`（**双面**：取绝对值，背面不全黑）；
  - 高光：`h = (l + v).normalized()`；**把 n 翻向 v**：`n2 = if n·v < 0 { -n } else { n }`；
    `s = SPECULAR * (n2·h).max(0)^SHININESS`；
  - 轮廓光：`rim = RIM * (1 - |n2·v|)^RIM_POWER`；
  - 输出 = `adjust_value(base, d)`，再叠加**保色相的高光与轮廓光**（加白后用 `egui::Hsva` 把 H 还原为
    基色相、S 夹紧到 ≤ 基色 S × 1.15 上限——**具体公式由实现者定，但必须满足：加光后 |ΔH| ≤ 2°**，
    且 S<0.2 时 RGB 距离 ≤ 6/255）。
- `adjust_value`：用 `egui::Hsva::from_srgba_unmultiplied` → 改 V → `to_srgba_unmultiplied`；
  S < 0.2 时改为 RGB 等比缩放（避免近灰色相不稳）。

**测试（钉死）：**
- `face_normal_is_independent_of_winding`（同一组角点正反序 → 法线方向相反、长度相同）
- `face_normal_of_degenerate_polygon_is_none`（全重合点 → None）
- `face_normal_of_non_planar_quad_is_finite_and_normalized`
- `shading_preserves_hue_for_saturated_colors`（S ≥ 0.2 的基色，shade 后 |ΔH| ≤ 2°）
- `shading_preserves_rgb_for_near_gray`（S < 0.2：RGB 距离 ≤ 6/255）
- `specular_is_hue_preserving_and_brightens`（高光侧更亮且 |ΔH| ≤ 2°）
- `backface_is_not_black`（法线背对光时亮度 ≥ AMBIENT × 基色）
- `flipped_winding_gives_same_diffuse`（双面光照）
- `adjust_value_never_changes_hue_or_saturation_direction`

- [ ] **Step 1: 写 `lighting.rs` 骨架 + 9 个测试** → RED（`cargo test -p sci-viz lighting` 编译失败）。
- [ ] **Step 2: 实现** → GREEN（9 passed）。
- [ ] **Step 3: 验证** — fmt/clippy + `cargo test -p sci-viz` + workspace 全绿。
- [ ] **Step 4: 台账** — `task-1-report.md`（无 git）。

---

### Task 2: `sci-core` 扩展（两个可选字段 + `Shadow`）

**Files:** Modify `crates/sci-core/src/output.rs`

**Interfaces（钉死）：**
```rust
/// 贴地接触阴影（世界坐标；本项目 z 是竖直轴，地面在 XY 平面）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shadow { pub center: Vec3, pub radius_x: f32, pub radius_y: f32, pub alpha: u8 }
```
- `Scene3D` 增：`pub shadows: Vec<Shadow>`、`pub unlit_polygons: Vec<Polygon>`。
- `Scene3D` 已有 `#[derive(Default)]` → 两个新字段自动为空，**9 处构造点无需改动**。
- `Shadow`/`unlit_polygons` 不得加进 `PartialEq` 之外的任何 trait 约束；`Polygon` 不动。

**测试（钉死）：**
- `scene3d_default_has_no_shadows_and_no_unlit_polygons`
- `scene3d_literal_with_default_still_compiles`（构造点零改动：用现有字面量写法编译通过即可，
  由 workspace 全量编译保证）

- [ ] **Step 1: 写 2 个测试** → RED。**Step 2: 实现** → GREEN。
- [ ] **Step 3: 验证** — `cargo test -p sci-core` + workspace 全绿（**9 处 Scene3D 字面量必须零改动**）。
- [ ] **Step 4: 台账** — `task-2-report.md`。

---

### Task 3: 多边形光照接入 + 凹多边形耳切兜底

**Files:** Modify `crates/sci-viz/src/scene.rs`（`draw_polygon` 与绘制流程）

**Interfaces：** 用 Task 1 的 `face_normal` / `shade` / `adjust_value`；新增
```rust
/// 耳切三角化：把任意简单多边形（XY 投影后）切成三角形顶点列表。
pub(crate) fn ear_clip(points: &[Pos2]) -> Vec<[Pos2; 3]>;
/// 凸性判定（用于选择抗锯齿路径）。
pub(crate) fn is_convex(points: &[Pos2]) -> bool;
```
- 绘制流程：`draw_polygon` 取世界角点 → `face_normal` → `Some` 则 `shade`、否则用原色 →
  投影后的多边形若 `is_convex` → 走 `Shape::convex_polygon`（**有抗锯齿**）；
  否则 → `ear_clip` → 画成 `Shape::mesh`（无抗锯齿但形状正确）。
- `unlit_polygons` 走同一条绘制路径但**跳过光照**（只做 alpha 混合）。
- **顺序**：`unlit_polygons` 与 `polygons` 一起进深度排序（按同样规则），标签后画规则不变。

**测试（钉死）：**
- `convex_polygon_uses_antialiased_shape`（凸形 → 产出 `Shape::convex_polygon` 路径）
- `concave_polygon_is_triangulated_into_correct_triangles`（凹形 → 三角形数量 = n−2，
  且三角形的总面积 ≈ 多边形面积，容差 1%）
- `degenerate_polygon_keeps_base_color`（法线 None → 颜色 == 原色）
- `lit_polygon_color_differs_from_base`（有光的面 ≠ 原色）
- `unlit_polygon_keeps_base_color`

- [ ] **Step 1: 写 5 个测试** → RED。**Step 2: 实现** → GREEN。
- [ ] **Step 3: 验证** — `cargo test -p sci-viz` + workspace 全绿（既有 sci-viz 两个测试**不改**）。
- [ ] **Step 4: 台账** — `task-3-report.md`。

---

### Task 4: 球的自适应着色（解析 ↔ Gouraud 网格）

**Files:** Modify `crates/sci-viz/src/scene.rs`（`draw_sphere` 与球绘制流程）

**Interfaces（钉死）：**
```rust
pub(crate) const SMALL_SPHERE_PX: f32 = 12.0;   // 投影半径 ≤ 此值 → 解析着色
pub(crate) const DETAIL_SPHERE_PX: f32 = 40.0;   // > 此值 → 24×16 分段，否则 12×8
pub(crate) const MESH_SPHERE_BUDGET: usize = 300; // 每帧 mesh 球上限（超出时最小的退回解析）
```
- 逐球按**投影半径**决策（不是按帧内总数 → 不会跨阈值整场跳变）。
- 解析路径：保留现有 3 段结构（基色圆 + 朝光侧受光圆 + 深色描边环），但
  - 受光圆的颜色 = `shade(base, normal, view)`；
  - **高光屏幕偏移由相机基向量实时算出**（光在世界空间固定 → 屏幕偏移不能写死；现在写死 `(-0.28,-0.30)`）；
  - **描边环尊重球的 alpha**（alpha == 0 → 不画环）。
- 网格路径：每个大球**独立一个** `Shape::mesh`（不做跨球批处理 → 画家顺序不受影响），
  逐顶点法线 → 逐顶点颜色（**注意 epaint 的顶点色是预乘 alpha**，不透明球无影响）；
  网格球**不画描边环**（轮廓由着色给出）。
- 全局 mesh 球计数 > `MESH_SPHERE_BUDGET` 时，**投影半径最小**的球退回解析路径。

**测试（钉死）：**
- `small_spheres_use_analytic_path` / `large_spheres_use_mesh_path`（构造两个场景并按内部计数断言；
  计数方式由实现者自定，但**必须在测试里可观察**——建议暴露 `pub(crate) fn sphere_render_mode(radius_px: f32) -> SphereMode`）
- `transparent_sphere_draws_no_outline`（alpha 0 → 无描边形状）
- `sphere_highlight_offsets_with_camera`（转动相机 → 受光圆的屏幕偏移改变）
- `mesh_budget_falls_back_to_analytic`（超过预算时最小的球走解析路径）

- [ ] **Step 1: 写 4 个测试** → RED。**Step 2: 实现** → GREEN。
- [ ] **Step 3: 验证** — `cargo test -p sci-viz` + workspace 全绿（**气球模拟的 ~3400 球必须不炸帧**——
  实现者用 headless 渲染测试确认无 panic 且耗时可接受）。
- [ ] **Step 4: 台账** — `task-4-report.md`。

---

### Task 5: 背景渐变 + 接触阴影

**Files:** Modify `crates/sci-viz/src/scene.rs`（背景绘制与阴影绘制）、`crates/sci-viz/src/theme.rs`（常量）

**Interfaces（钉死）：**
```rust
pub const CANVAS_BG_CENTER: Color32 = /* rgb(22,32,56) —— 比原来亮，阴影才看得见 */;
pub const CANVAS_BG_EDGE:   Color32 = /* rgb(8,12,24) */;
pub const SHADOW_ALPHA: u8 = 90;
```
- 背景：**顶点着色的 mesh 扇形**（32 三角形，不透明颜色 → 不涉及预乘 alpha），中心亮 → 边缘暗。
- 阴影：在**所有图元之前**绘制（背景之后）→ 任何物体都压在阴影上。
- 阴影几何：世界坐标 XY 平面的椭圆 → 投影成 16 边形；离地越高（`center.z` 越大）→ 半径越小、alpha 越低。

**测试（钉死）：**
- `background_is_drawn_as_a_gradient_fan`（产出 mesh 形状且顶点色中心更亮）
- `shadows_are_drawn_before_primitives`（绘制顺序断言）
- `shadow_scales_and_fades_with_height`（高处的阴影半径更小、alpha 更低）
- `shadow_projects_to_a_flat_ellipse`（所有阴影顶点共面于 XY）

- [ ] **Step 1: 写 4 个测试** → RED。**Step 2: 实现** → GREEN。
- [ ] **Step 3: 验证** — `cargo test -p sci-viz` + workspace 全绿。
- [ ] **Step 4: 台账** — `task-5-report.md`。

---

### Task 6: 全站视觉巡检 + README

**Files:** Modify `README.md`；Create `docs/superpowers/visual-audit-2026-12-27.md`

**内容：**
1. **视觉巡检报告**：逐个模拟（18 个）列出「形体糙」的具体位置（例如「烟/灰是球堆的」
   「细胞膜是半透明球看不出是膜」「染色体是棒不是 X 形」「晶格原子挤在一起看不出晶体结构」
   「风洞车身是粗凸块」），每条给出：模拟名、现状一句话、影响、建议做法、是否值得单独开项目。
   **这是给用户决策的清单，不是必须全做。**
2. **README**：加一段「渲染与视觉」说明（光照/阴影/渐变/自适应球/凹形修复），并说明「教学配色按
   色相保持原则调整亮度」；测试计数更新为实测。

- [ ] **Step 1: 巡检 18 个模拟并写报告**（逐个打开 `crates/sci-sims/src/*/`，记录形体问题）。
- [ ] **Step 2: README 更新**。
- [ ] **Step 3: 验证** — workspace 全绿；README 计数 = 实测。
- [ ] **Step 4: 台账** — `task-6-report.md`。

---

## Self-Review 记录

1. **Spec 覆盖**：光照(T1/T3)、球(T4)、阴影(T5)、背景(T5)、AA/凹形(T3)、`unlit_polygons`(T2/T3)、
   兼容性(T2)、巡检与 README(T6) —— 全部有任务与测试。
2. **类型一致性**：`face_normal/shade/adjust_value`（T1）在 T3/T4 被消费；`Shadow`（T2）在 T5 被消费；
   `unlit_polygons`（T2）在 T3 被消费。
3. **Review Focus**：5 条分别由 T1（1/2/3）、T3（2）、T4（4/5）钉住。
4. **比例**：计划 ≈ spec 同量级，钉死值为主、无函数体转录。
