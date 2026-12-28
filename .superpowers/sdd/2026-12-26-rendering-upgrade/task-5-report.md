# Task 5 报告：背景渐变 + 接触阴影

**状态：** DONE

## 改动文件

- `crates/sci-viz/src/theme.rs`（常量）
- `crates/sci-viz/src/scene.rs`（背景 mesh 扇形、接触阴影、4 个新测试、测试 helper 的必要更新）
- 本报告

未改动 `README.md`、`inset.rs`、`sci-core`、任何模拟或 `progress.md`。

## 1. 钉死常量（`theme.rs`）

```rust
pub const CANVAS_BG_CENTER: Color32 = Color32::from_rgb(22, 32, 56);
pub const CANVAS_BG_EDGE:   Color32 = Color32::from_rgb(8, 12, 24);
pub const SHADOW_ALPHA: u8 = 90;
```

- `CANVAS_BG` 原常量保留（公共 API 兼容），文档注明是历史纯色、已被径向渐变取代；全仓无其它引用。
- `SHADOW_ALPHA = 90` 是「声明阴影时的名义/默认 alpha」：`theme.rs` 文档写明模拟可在
  `Shadow.alpha` 里使用它；**渲染路径直接尊重每个 `Shadow.alpha`**（见下），不会悄悄截断
  `Shadow.alpha` 的 `0..=255` 契约（`output.rs` 文档为 "Opacity in 0..=255"）。
  测试用 `SHADOW_ALPHA` 作为地面满不透明基准。

## 2. 背景渐变（`scene.rs`）

- `pub(crate) fn background_shape(rect: Rect) -> Option<egui::Shape>`：
  - 32 个三角形（`BACKGROUND_FAN_TRIANGLES = 32`）组成的顶点着色 mesh 扇形；
    共享中心顶点 + 32 个 rim 顶点 = 33 顶点、96 索引。
  - 中心顶点 `rect.center()`，颜色 `CANVAS_BG_CENTER`（不透明）；rim 顶点颜色 `CANVAS_BG_EDGE`
    （不透明）→ 无预乘 alpha 问题。
  - rim 圆半径 = `half_diagonal / cos(π / 32)`，使 32 边形内切圆半径 ≥ 矩形半对角线
    → **整个矩形（含四角）都被覆盖**（测试对四角 + 中心做三角形包含断言）。
  - 退化 / 非有限 `rect` 返回 `None`。
- `draw_scene_internal`：原先 `painter.rect_filled(rect, 8.0, CANVAS_BG)` 改为
  `painter.with_clip_rect(rect).add(background_shape)`，**最先绘制**；然后 `draw_images`
  → `draw_items`（阴影 + 图元）→ hint。
- 绘制层级：背景渐变 → 纹理图（`draw_images` 仍为场景内容最底层）→ 接触阴影 → 图元 → hint。
- 按 Spec Q8，背景渐变**仅主画布**（`inset.rs` 未动，仍用自己的纯色背景）。

## 3. 接触阴影（`scene.rs`）

### 新增常量（plan 未钉死，实现自定并文档化）

```rust
pub(crate) const BACKGROUND_FAN_TRIANGLES: usize = 32;
pub(crate) const SHADOW_SIDES: usize = 16;
pub(crate) const SHADOW_FALLOFF_HEIGHT: f32 = 4.0;
```

### 高度衰减公式（plan 未钉死，取简单单调函数）

```rust
fn shadow_falloff(height: f32) -> f32 {
    let height = height.max(0.0);
    SHADOW_FALLOFF_HEIGHT / (SHADOW_FALLOFF_HEIGHT + height)
}
```

- 地面为 `z = 0`（本项目 z 是竖直轴）；`center.z` 视为离地高度，负值夹到 0。
- 衰减因子：`z = 0 → 1`；`z = SHADOW_FALLOFF_HEIGHT(4) → 0.5`；随 z 增大严格单调递减。
- 有效半径：`radius_x * falloff`、`radius_y * falloff`（两轴同比例 → 保持椭圆长宽比）。
- 有效 alpha：`round(Shadow.alpha as f32 * falloff)`，夹在 `0..=255`。
- `alpha` 衰减到 0（极高阴影）或输入非有限 / 半径 ≤ 0 → 跳过该阴影（返回 `None`，不产生 NaN）。

### 几何与绘制

- `pub(crate) fn shadow_ellipse(shadow: &Shadow) -> Option<(Vec<Vec3>, u8)>`：
  - 16 边形（`SHADOW_SIDES = 16`）世界坐标椭圆，全部顶点 **`z = 0.0`**（XY 地面平面）；
  - 圆心 = `(center.x, center.y)`，半径 = 上述有效 `radius_x/radius_y`。
- `fn draw_shadows(...)`：对每个 `shadow_ellipse` 顶点做 `camera.project`；任一顶点在相机后 /
  投影非有限 → 跳过整条阴影；否则绘制为半透明黑色凸多边形
  `Shape::convex_polygon(points, Color32::from_rgba_unmultiplied(0, 0, 0, alpha), Stroke::NONE)`
  （16 边形凸形 → AA 路径）。
- **绘制顺序**：`draw_items` 开头先调用 `draw_shadows`，然后才收集/绘制图元
  → 所有球/线/多边形/标签都压在阴影上。
  - 主画布：背景 → images → **shadows** → 图元 → hint（满足「阴影在背景之后、所有图元之前」，
    且 `draw_images` 仍是场景内容最底层）。
  - `InsetView` 也调用 `draw_items`，因此 inset 场景若声明 `shadows` 同样会在其自身纯色背景上
    先画阴影再画图元（未改 `inset.rs`；inset 背景按 Q8 保持原样）。
- 阴影只通过 `draw_items` 绘制，不进 `collect_items` / 深度排序，不改变「每图元一 item」结构
  与既有排序规则。

## 4. TDD 证据（RED → GREEN）

### RED（先写 4 个钉死测试）

`cargo test -p sci-viz` 编译失败，25 个错误：

```
error[E0425]: cannot find value `BACKGROUND_FAN_TRIANGLES` in this scope          (×4)
error[E0425]: cannot find value `CANVAS_BG_CENTER` in this scope                  (×1)
error[E0425]: cannot find value `CANVAS_BG_EDGE` in this scope                    (×2)
error[E0425]: cannot find value `SHADOW_ALPHA` in this scope                      (×5)
error[E0425]: cannot find value `SHADOW_SIDES` in this scope                      (×2)
error[E0425]: cannot find function `shadow_ellipse` in this scope                 (×4)
error[E0422]: cannot find struct, variant or union type `Shadow` in crate `sci_core` (×7)
error: could not compile `sci-viz` (lib test) due to 25 previous errors
```

（`Shadow` 报错的根因见「发现 / 范围外」：Task 2 未在 `sci-core/src/lib.rs` 重新导出 `Shadow`；
本任务按范围限制未改 `sci-core`，在 `scene.rs` 用 `use sci_core::output::Shadow;`。）

### 实现后、更新测试 helper 之前（真实影响）

4 个新测试全部通过；5 个既有测试因其形状计数**确实假设旧纯色 Rect 背景不产生 Mesh/Path** 而失败：

```
scene::tests::small_spheres_use_analytic_path        FAILED  "a small sphere must not draw a mesh"
scene::tests::large_spheres_use_mesh_path            FAILED  left: 3, right: 2
scene::tests::mesh_budget_falls_back_to_analytic     FAILED  left: 301, right: 300
scene::tests::transparent_spheres_do_not_consume_mesh_budget  FAILED  left: 301, right: 300
scene::tests::mesh_sphere_keeps_painter_order_with_polygons   FAILED  left: 4, right: 3
test result: FAILED. 44 passed; 5 failed
```

### 必要的既有测试改动（最小、仅 helper 一处）

仅在 `scene.rs` 的测试 helper `rendered_shapes` 开头丢弃首个背景 fan mesh（识别方式：
`Shape::Mesh` 且 33 顶点 / 96 索引），并复用新 helper `all_rendered_shapes`。
上述 5 个测试的**测试体一行未改**，继续断言场景图元/网格数量与顺序。

### GREEN

4 个钉死测试（按名运行）：

```
test scene::tests::background_is_drawn_as_a_gradient_fan ... ok
test scene::tests::shadows_are_drawn_before_primitives ... ok
test scene::tests::shadow_scales_and_fades_with_height ... ok
test scene::tests::shadow_projects_to_a_flat_ellipse ... ok
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 45 filtered out
```

### 4 个钉死测试的断言覆盖

- `background_is_drawn_as_a_gradient_fan`：首个 shape 为 `Mesh`；32 三角形/33 顶点；每个三角形都
  引用共享中心顶点（fan）；中心顶点在 `rect.center()` 且颜色 == `CANVAS_BG_CENTER`；所有顶点
  alpha == 255；rim 颜色 == `CANVAS_BG_EDGE`；中心亮度 > 边缘亮度；四角与中心落在扇形三角形覆盖内。
- `shadows_are_drawn_before_primitives`：首个 shape 是背景 fan；阴影 path 索引 == 1（紧接背景）；
  `<` 首个球图元（`Shape::Circle`）索引；阴影 path 为 16 点、黑色、alpha == `SHADOW_ALPHA`。
- `shadow_scales_and_fades_with_height`：z = 0 / 2 / 8 三个高度下，`shadow_ellipse` 的 x/y 半径
  与 alpha 均严格递减；z=0 时半径等于输入、alpha == `SHADOW_ALPHA`；并用实际 `draw_scene` 的
  path 包围盒宽高与 fill alpha 再次验证高处更小更淡。
- `shadow_projects_to_a_flat_ellipse`：16 个顶点全部 `z == 0`（XY 地面）；质心 == (center.x,
  center.y)；高度缩小半径；`max_x / max_y` 保持 `radius_x / radius_y`；每个顶点满足椭圆方程；
  NaN 中心 / 零半径返回 `None`。

## 5. 验证输出

```
cargo fmt --all -- --check                                      → FMT_OK（无 diff）
cargo clippy -p sci-viz --all-targets -- -D warnings            → Finished, 0 error
cargo test -p sci-viz                                           → 49 passed, 0 failed (45 + 4)
cargo clippy --workspace --all-targets -- -D warnings           → Finished, 0 error
cargo test --workspace                                          → 402 passed, 0 failed
```

`cargo test --workspace` 分 crate（实测）：

| target | passed |
|---|---|
| sci-app bin | 39 |
| sci-core lib | 17 |
| sci-sims lib | 297 |
| sci-viz lib | 49 |
| doctests | 0 |
| **合计** | **402** |

（`sci-sims` 本次运行 179.63 s，主要是并发 workspace 测试争用 CPU；全部通过。sci-viz 0.08 s。）

## 6. 偏离 / 决策说明

1. **背景圆角**：旧 `rect_filled(rect, 8.0, CANVAS_BG)` 有 8 px 圆角；新顶点扇形的矩形四角被
   `with_clip_rect(rect)` 裁成直角。plan 钉死 32 三角形 fan，未要求保留圆角；视觉影响仅 8 px 角落。
2. **「底部略暗」**：Spec 意图节提到「径向渐变 + 底部略暗」，但 builder check Q4 与 plan Task 5 钉死
   的实现是「中心亮 → 边缘暗」的 32 三角形径向 fan；本实现按 plan 钉死口径，不做额外底部压暗。
3. **`SHADOW_ALPHA` 的使用位置**：作为 `theme.rs` 公开的名义 alpha 常量（文档写明模拟声明
   `Shadow.alpha` 时使用）；渲染器尊重每条 `Shadow.alpha` 并按高度衰减，不额外截断/缩放。
4. **阴影与 images 的层级**：`draw_images` 在背景之后、阴影之前，保持 plan 全局约束
   「`draw_images` 仍是最底层」；阴影在 images 之后、所有图元之前。当前无模拟同时声明 images 与
   shadows，故该相对顺序暂不可在现有模拟中观察到。
5. **inset 阴影**：阴影逻辑放在 `draw_items` 开头（与 inset 共享），因此 inset 若有 shadows 也会
   绘制（在 inset 自己的纯色背景上）；未改 `inset.rs`。
6. **无额外模拟改动**：没有模拟声明 `shadows`（符合全局约束）。

## 7. 发现 / 范围外

- **`sci_core::Shadow` 未重新导出**：Task 2 在 `crates/sci-core/src/output.rs` 加了 `pub struct Shadow`
  与 `Scene3D.shadows`，但 `crates/sci-core/src/lib.rs` 的 `pub use output::{...}` 列表未包含
  `Shadow`。本任务范围限定只改 sci-viz 的 `scene.rs` / `theme.rs`，故未改 `sci-core`，在
  `scene.rs` 用 `use sci_core::output::Shadow;`。后续模拟若要写 `sci_core::Shadow { .. }` 会编译失败，
  建议协调者/后续任务在 `lib.rs` 补一行 `Shadow` 导出（并与已有的 `Scene3D` 等并列）。
- 并发的其它 agent 的 `cargo test` 进程争用 CPU 使 sci-sims 测试变慢，但本任务最终
  `cargo test --workspace` 全绿（exit 0，402 passed）。
