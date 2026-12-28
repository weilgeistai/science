# Task 4 报告：球的自适应着色（解析 ↔ Gouraud 网格）

**状态：** DONE

唯一源码改动文件：`crates/sci-viz/src/scene.rs`（另加本报告）。
未碰 `lighting.rs`、`lib.rs`、`sci-core`、任何模拟或其它 sci-viz 文件。

## 交付内容（全部在 `scene.rs`）

### 1. 钉死常量 / 模式判定

```rust
pub(crate) const SMALL_SPHERE_PX: f32 = 12.0;
pub(crate) const DETAIL_SPHERE_PX: f32 = 40.0;
pub(crate) const MESH_SPHERE_BUDGET: usize = 300;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SphereMode {
    Analytic,
    Mesh { lon: usize, lat: usize },
}

pub(crate) fn sphere_render_mode(radius_px: f32) -> SphereMode
```

- `radius_px <= 12.0`（或非有限）→ `Analytic`；`12 < r <= 40` → `Mesh { lon: 12, lat: 8 }`；
  `r > 40` → `Mesh { lon: 24, lat: 16 }`。
- 额外暴露 `pub(crate) fn sphere_modes_for_frame(radii: &[f32]) -> Vec<SphereMode>`：
  先逐球按半径定模式，再统计 mesh 候选；超过 `MESH_SPHERE_BUDGET = 300` 时把**投影半径最小**的
  `count - 300` 个退回 `Analytic`（按 `total_cmp` 排序，半径相同时顺序确定）。
  `draw_items` 每帧对全部球调用它，再做一次深度序遍历，因此**每个球仍在自己的画家顺序槽位绘制**。

### 2. 解析路径（小球，≤ 12 px）

- `analytic_sphere_shapes` 保留原有 3 段观感：
  1. 基色实心圆 `to_color32(color)`；
  2. 深色描边环：**尊重球 alpha** —— `ring_alpha = 90 * color.a / 255`，为 0 则不画环；
  3. 朝光侧受光圆（半径 `0.56·r`）+ 内部小高光（半径 `0.22·r`，`lighten(lit, 0.5)`）。
- **受光圆颜色** = `shade(color, LIGHT_DIR, view)`：法线就是世界空间指向主光的方向
  `LIGHT_DIR`（光在世界空间固定），`view = (eye - world_center).normalized_or(+z)`。
- **高光屏幕偏移由相机基向量实时算出**（取代写死的 `(-0.28, -0.30)`）：

  相机 `camera.basis()` 给出 `(eye, right, up, forward)`；`Camera3D::project` 的屏幕映射是
  `x += focal·(p-eye)·right/depth`、`y -= focal·(p-eye)·up/depth`（屏幕 y 向下），所以世界方向
  `LIGHT_DIR` 的屏幕投影为

  ```rust
  screen_light = vec2(LIGHT_DIR.dot(right), -LIGHT_DIR.dot(up));
  highlight = center + screen_light * (radius * 0.44);
  inner     = highlight + screen_light * (radius * 0.17);
  ```

  推导核对：默认相机（yaw 0.6, pitch 0.22）下 `screen_light ≈ (-0.684, -0.641)`（左上），
  ×0.44 ≈ `(-0.301, -0.282)`，与原写死 `(-0.28, -0.30)` 的方向/幅度一致；
  因为 `screen_light` 本身是相位角的投影（模长 = sin(光-视轴夹角)），相机会转时方向随基向量
  改变，光接近视轴时偏移自然收拢为 0；偏移 0.44 + 受光圆半径 0.56 = 1.0，受光圆始终不越出球体。
- 完全透明球（`color.a == 0`）：`sphere_shapes` 直接返回空形状 → **无黑环、无任何绘制**。

### 3. 网格路径（大球，> 12 px）

- `mesh_sphere_shape`：每个大球**独立**构造一个 `egui::Mesh` 并包成自己的 `Shape::mesh`
  （`sphere_shapes` 每球返回 1 个 mesh，`draw_items` 按 item 顺序 `clipped.extend(...)`），
  **不做跨球批处理**，画家顺序完全保持。
- 球面按 `lon × lat` 分段（极点沿世界 z，逐顶点单位法线 `(sinθ cosφ, sinθ sinφ, cosθ)`），
  世界点 = `world_center + normal * world_radius`，逐顶点用 `camera.project` 投影（近平面后的
  顶点连同引用它的三角形一起跳过）；逐顶点 `view = (eye - point).normalized()`，
  `shade(color, normal, view)` → `to_color32(shaded)` 写入
  `epaint::Vertex.color`（`to_color32` 走 `from_rgba_unmultiplied`，即 epaint 需要的预乘 alpha）。
- 网格球**不画描边环**（轮廓由着色给出）。
- 顶点/三角形数：12×8 → `13×9 = 117` 顶点、`12·8·2 = 192` 三角形；
  24×16 → `25×17 = 425` 顶点、`24·16·2 = 768` 三角形。

### 4. `collect_items` 结构

- 仍是「每个图元一个 item」、同样排序；`ItemKind::Sphere` 新增两个字段
  `world_center: Vec3`、`world_radius: f32`（供着色/网格用），`color` 仍是**基色**，
  着色颜色全部在绘制时计算。既有测试 `far_spheres_are_drawn_before_near_ones` 的
  `ItemKind::Sphere { color, .. }` 解构原样通过。

## TDD：5 个钉死测试与 RED / GREEN

先写测试（位于 `scene.rs` 的 `mod tests`）：

1. `small_spheres_use_analytic_path` — 半径边界（4 / 12 / 12.1 px），小区场景
   item 投影半径 ≤ 12 → `Analytic`，形状无 `Shape::Mesh`、有 `Shape::Circle`；
   受光圆 fill == `to_color32(shade(base, LIGHT_DIR, view))`；整帧 `draw_scene` 无 mesh。
2. `large_spheres_use_mesh_path` — 12/40 px 边界与 24×16 档位；世界半径 3 的球
   （投影 ≈18.7 px）产出恰好 1 个 `Shape::Mesh`，顶点数 117、索引数 576；
   场景里两个大球渲染出 **2 个独立** `Shape::Mesh`（不批处理）。
3. `transparent_sphere_draws_no_outline` — alpha 0 的球在解析/网格两种模式下都无描边
   （解析路径形状里没有任何非空 stroke）；不透明球仍有环；alpha 128 的球环 alpha = 45
   （0 < α < 90，随球 alpha 衰减）。
4. `sphere_highlight_offsets_with_camera` — 同一球在默认相机与 `yaw + 2.2` 相机下，
   解析形状中最大实心圆（球体）中心不变、次大实心圆（受光圆）相对偏移改变（> 0.5 px）。
5. `mesh_budget_falls_back_to_analytic` — 50 个 ≤12px 球不占预算；5 个 13px + 300 个 30px →
   300 mesh / 5 analytic 且退回的是最小的 5 个；端到端 305 个大球场景渲染出恰好 300 个
   `Shape::Mesh`。

**RED**（实现前跑 `cargo test -p sci-viz`）：

```
error[E0433]: cannot find type `SphereMode` in this scope
   --> crates/sci-viz/src/scene.rs:1007:13
error[E0422]: cannot find struct `SphereDraw` in this scope
error[E0425]: cannot find function `sphere_render_mode` in this scope
... (E0026: `ItemKind::Sphere` 缺 `world_center` / `world_radius`)
error: could not compile `sci-viz` (lib test) due to 57 previous errors
```

**GREEN**（实现后）：

```
test scene::tests::small_spheres_use_analytic_path ... ok
test scene::tests::large_spheres_use_mesh_path ... ok
test scene::tests::transparent_sphere_draws_no_outline ... ok
test scene::tests::sphere_highlight_offsets_with_camera ... ok
test scene::tests::mesh_budget_falls_back_to_analytic ... ok
test result: ok. 42 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

（42 = 既有 37 + 新 5：既有 scene/camera/chart/histogram/inset/panel/textures/lighting 测试全过，未改动。）

## 实测验证（改动落地后重跑）

```
cargo fmt --all -- --check                             → exit 0
cargo clippy --workspace --all-targets -- -D warnings  → exit 0（Finished，无告警）
cargo test -p sci-viz                                  → 42 passed / 0 failed
cargo test --workspace                                 → exit 0（全绿）
```

当前 workspace 测试计数（`cargo test -p <crate> -- --list`）：
sci-app 35 + sci-core 17 + sci-sims 294 + sci-viz 42 = **388**（doc-tests 0）。
说明：`cargo test --workspace` 本次运行约 9 分钟，耗时来自并发 agent 正在改的
`sci-sims` 测试二进制（与 sci-viz/sci-core 无关）；exit code 0，无失败。

## 性能 sanity（气球 ~3400 球 / 水 4800 球）

- `co2_balloon_screen_renders_headlessly_through_full_reaction`（滚动 1200 步 + 两次整屏
  无头渲染，含气球分子世界）：**0.11 s**（`test result ... finished in 0.11s`，real 0.21s）。
- `simulation_screen_renders_headlessly_and_stays_open`（water 模拟 `3×1600 = 4800` 球，
  两次整屏无头渲染）：**0.39 s**（finished in 0.39s，real 0.47s）。
- 解析路径每球仍是 4 个圆形状（与改造前相同调用数；透明球 0 个形状）；只有投影半径 > 12 px
  的少数球进入网格，且每帧最多 300 个网格球（每个 12×8 或 24×16 分段）。

## 偏差 / 实现决策（及原因）

1. **高光偏移用未归一化的屏幕投影 × 0.44**：不把 `screen_light` 归一化，保留其模长
   （= 光与视轴的 sin 夹角）。默认相机下幅度与原 `(-0.28,-0.30)` 一致；光接近视轴时偏移
   自然收拢到 0，且转动相机时偏移平滑变化；`0.44 + 0.56 = 1.0` 保证受光圆不出球。
2. **alpha 0 球返回空形状**（不仅是不画环）：透明锚点球完全不可见，直接零绘制调用；
   半透明球的描边环 alpha 按 `90·a/255` 衰减（而不是永远 90）。
3. **内层小高光仍保留**（`lighten(lit, 0.5)`，半径 0.22·r）：保持原解析球的 2 层高光观感；
   计划文字写「3 段结构（基色圆 + 受光圆 + 描边环）」，这里的受光圆即外层高光圆，
   内层只是提亮细节。
4. **暴露 `sphere_modes_for_frame`**：除钉死的 `sphere_render_mode` 外，把预算降级决策抽成纯函数，
   让 `mesh_budget_falls_back_to_analytic` 能断言「最小的球退回」而不依赖像素。
5. **`ItemKind::Sphere` 加两个字段**（`world_center` / `world_radius`）：网格顶点需要世界坐标、
   解析着色需要世界中心算 `view`；item 数量与排序不变，`color` 仍存基色，既有测试未改。
6. **网格球极点产生退化三角形**（与常见经纬球做法一致）：epaint 不做背面剔除，零面积三角形
   无害；未做去重以保持实现简单。
