# Task 4 Review Findings — 球的自适应着色（解析 ↔ Gouraud 网格）

- Reviewer: fresh independent subagent (read-only on repo; no git; no GUI; scratch scripts only under `/tmp/review_t4/`, nothing written into the repo except this file)
- Plan: `docs/superpowers/plans/2026-12-26-rendering-upgrade.md`, Task 4 (lines 160–190) + Review Focus 4/5
- Implementer report: `.superpowers/sdd/2026-12-26-rendering-upgrade/task-4-report.md`
- Files reviewed: `crates/sci-viz/src/scene.rs`（唯一 Task-4 改动文件）, `crates/sci-viz/src/lighting.rs`,
  `crates/sci-viz/src/theme.rs`, `crates/sci-viz/src/camera.rs`, `crates/sci-viz/src/lib.rs`,
  `crates/sci-viz/src/inset.rs`, `crates/sci-sims/src/reaction/molecules.rs`（透明锚点球）,
  egui/epaint/ecolor/egui_glow/egui-wgpu 0.38.1 源码（`/Users/weltgeist.ai/dev/rust/cargo/registry/src/index.crates.io-1949cf8c6b5b557f/`）。

## Verdict

- **Spec: ❌** — 钉死 API/常量/阈值、解析路径、预算、alpha-0、每球独立 mesh、预乘 alpha
  全部按计划落地；但**网格路径（大球，>12 px）的实际渲染结果是错的**（Finding 1，High）：
  epaint 无背面剔除、无深度缓冲，网格三角形按索引顺序覆盖写入，当前三角形顺序让**背面半球
  的着色覆盖了整个可见半球**（默认相机下高光出现在光源的相反方向）。大球外观不满足
  「Gouraud 网格逐顶点光照」的目标与 Review Focus 的「有体积」意图，需要修。
- **Quality: Needs fixes** — 1 个 High（mesh 球背面覆盖正面，视觉错误），4 个 Low 覆盖缺口，
  2 个 nit。解析路径、预算、alpha-0 修复、既有测试/范围均无问题。

## Findings

### F1 [High] 网格球：背面三角形覆盖正面 → 大球光照方向反了（高光跑到光源对面）

- 位置：`crates/sci-viz/src/scene.rs:348-372`（逐顶点法线/着色）与 `scene.rs:375-388`
  （三角形生成顺序：`row 0..lat` 外循环、`col 0..lon` 内循环，`add_triangle(a,b,c)` +
  `add_triangle(a,c,d)`）。
- 原因：一个封闭球的经纬网格里，**每个像素的投影圆盘内**都同时被「正面半球」和「背面半球」的
  三角形覆盖（两个半球各自双射到整个圆盘）。epaint 的 `Shape::Mesh` 按索引顺序逐个三角形
  光栅化并直接覆盖写入：
  - `epaint-0.38.1/src/tessellator.rs:1591-1607` 对 `Shape::Mesh` 只做 `out.append_ref(&mesh)`，
    不重排、不剔除；
  - `egui_glow-0.38.1/src/painter.rs:308` `gl.disable(gl::CULL_FACE)`；
  - `egui-wgpu-0.38.1/src/renderer.rs:398-399,426` `depth_write_enabled: false`、
    `depth_compare: Always`、`cull_mode: None`。
  因此**最后一个覆盖该像素的三角形**决定最终颜色。球心固定、极点沿世界 z，行为（θ 从 0 到 π，
  z 从 +1 到 −1）意味着背面点通常有更小的 z → 更大的 θ → **更大的 row**。默认相机
  `pitch = 0.22`（`v_z = sin 0.22 = +0.218 > 0`，相机在球上方）时，任一点 `n` 与背面点
  `n_b = n − 2(n·v)v` 满足 `n_b.z < n.z` → `row_b > row_f`，于是背面三角形**总是后画**、
  总是覆盖正面三角形。`shade` 的双面光照对背面法线用 `lit_normal = -n_b`，所以高光被翻到
  屏幕对侧、漫反射随 x/z 反向变化。
- 定量验证（scratch 脚本，完全复刻 `camera.rs` 投影 + `scene.rs` 12×8 / 24×16 网格 + 三角形
  光栅化顺序 + `shade` 的关键项；6000 个圆盘内采样点，默认相机）：
  | 网格 / 相机 | 最后覆盖像素的三角形是背面的比例 | 实际 vs 正确正面着色（漫反射相关系数） | 高光质心（归一化圆盘，x 右 y 下） |
  |---|---|---|---|
  | 12×8，默认相机 yaw=0.6 pitch=0.22 | **90.2%** | **−0.095**（基本反向） | 实际 (+0.301, +0.288) vs 正确 (−0.385, −0.367)；屏幕光方向 (−0.684, −0.641) |
  | 24×16，默认相机 | **99.9%** | **−0.225** | 实际 (+0.383, +0.351) vs 正确 (−0.385, −0.367) |
  | 12×8，相机在球下方 pitch=−0.3 | 2.0% | 0.961（正确） | — |
  即：**相机在球上方（默认视角、绝大多数模拟）时大球着色几乎是反的**（高光在光源对面的
  右下、暗带横穿圆盘）；相机在球下方时才碰巧正确 → 转到某个 pitch 还会整球翻变。半透明大球
  的背面也会后混合到正面之上。
- 为什么测试没抓到：`large_spheres_use_mesh_path`（`scene.rs:1221-1277`）只断言顶点数
  `13*9`、索引数 `12*8*2*3`、mesh 个数 2；`rendered_shapes` 只数字 `Shape::Mesh` 个数。
  没有任何断言检查三角形顺序、面朝向或顶点颜色分布；headless 性能/不 panic 测试也看不到。
- 建议修复（任选其一，均为纯 CPU、零新依赖）：
  1. **背面剔除**（不透明球足够）：发射三角形前检查面是否朝向相机，例如用三角形质心法线
     `n · view_tri <= 0` 跳过，或三个顶点 `normal · view <= 0` 时跳过。球面凸，正面三角形在
     投影上互不重叠且正好铺满圆盘。注意当前绕向在右手世界坐标下是「从外看顺时针」
     （见「已核对项」），所以**用 `n·view` 判断，不要依赖绕向符号**。
  2. **按深度从远到近排序三角形**（对半透明球也正确）：给每个三角形一个 key（如三个顶点
     相机深度之和/最大值），排序后按远 → 近 `add_triangle`；球面凸，背面先画、正面后画，
     192/768 个三角形排序开销可忽略（≤300 球/帧）。
  3. 同时补一个能抓到该缺陷的测试，例如：对默认相机下的 mesh 球断言「最后覆盖球心像素的
     三角形是正面（`n·view > 0`）」或「三角形按深度非增序发射」，或断言光源侧顶点颜色
     比背光侧更亮/高光顶点位于 `screen_light` 方向。

### F2 [Low] 透明球仍占用 `MESH_SPHERE_BUDGET` 名额

- 位置：`scene.rs:48-63`（`sphere_modes_for_frame` 只看半径）与 `scene.rs:778-785`
  （`draw_items` 收集 `sphere_radii` 时不过滤 `color.a`）；对比 `scene.rs:270-272`
  （alpha 0 在 `sphere_shapes` 里直接返回空）。
- 若一帧里有 >300 个投影半径 >12 px 的球，其中 alpha=0 的球会消耗预算并把可见大球挤到解析
  路径，而它们自己什么都不画。当前 `reaction/molecules.rs:447-455` 的锚点球半径 0.01
  （投影 <1 px，永远不会进 mesh 候选），所以今天不会触发；属于潜在缺陷。
- 建议：`draw_items` 收集候选半径时跳过 `color.a == 0`（或 `sphere_modes_for_frame` 的签名
  不改、在调用处过滤）。不影响钉死签名。

### F3 [Low] `transparent_sphere_draws_no_outline` 没有钉死「alpha 0 完全不出形状」

- 位置：`scene.rs:1280-1331`。测试只断言「没有任何带 stroke 的圆」；若有人把 alpha-0 改回
  「画基圆/受光圆但不画环」，测试仍会通过（只是颜色 alpha 0 不可见）。报告主张的
  「alpha 0 → 空形状」未被任意测试固定。
- 建议：在循环里加 `assert!(shapes.is_empty(), ...)`（实现当前确实返回空 `Vec`，会通过）。

### F4 [Low] 高光偏移测试没有钉死方向/符号约定

- 位置：`scene.rs:1333-1376`。测试只断言默认相机偏移非零、两个相机偏移不同；把
  `screen_light = vec2(LIGHT_DIR.dot(right), -LIGHT_DIR.dot(up))` 的 y 符号写反或左右写反，
  测试仍通过（两个相机的偏移仍不同）。
- 人工核对：`camera.rs:266-269` 屏幕映射为 `dx ∝ δ·right`、`dy ∝ −δ·up`（y 向下），
  所以 `(LIGHT_DIR·right, −LIGHT_DIR·up)` 正确；默认相机算出 `(−0.684, −0.641)`（左上），
  ×0.44 = `(−0.301, −0.282)`，与原硬编码 `(−0.28, −0.30)` 一致。实现正确，只是缺方向断言。
- 建议：加一条 `assert!(a.x < 0.0 && a.y < 0.0)`（默认相机下光源在左上）。

### F5 [Low] 「mesh 球夹在两个多边形之间仍保持画家顺序」没有测试

- 位置：`scene.rs:786-803`（代码正确：按深度排序后的 `items` 顺序逐个 `clipped.extend`）。
  `large_spheres_use_mesh_path` 只断言两个大球产出 2 个 mesh，不断言 mesh 与多边形的相对顺序。
- 现有 `polygons_are_depth_sorted_and_degenerate_ones_skipped` + 共享的 `draw_items` 循环已经
  间接保证；另 `collection order = depth order` 也有测试。属于覆盖缺口，不阻塞。

### F6 [Nit] 大球跨越近平面时网格被挖掉一块（行为变化，计划允许）

- `scene.rs:356-387`：近平面后顶点连同三角形一起丢弃，网格球贴近相机/相机在球内时会出现
  切口，而旧解析路径始终画整圆。计划明确写了「近平面后的顶点连同三角形跳过」，且不 panic，
  可接受；若后续视觉巡检觉得难看再单独处理。

### F7 [Nit] 预算的作用域是「每次 `draw_items` 调用」而非全帧

- 主画布与 `InsetView`（`inset.rs:144`）各自调用 `draw_items`，各自拥有 300 预算。语义合理
  （每块画布独立），仅与计划字面「每帧全局」略有出入，记录备查。

## Deviations 裁定（报告记录的 6 条）

1. **未归一化屏幕投影 ×0.44** — 接受。世界光方向在屏幕上的透视/正投影本来就是这个二维向量，
   模长 = sin(光与视轴夹角)；默认相机 `|screen_light| ≈ 0.937`，偏移与原硬编码一致；
   光沿视轴时偏移收拢为 0，是更正确的行为。`0.44 + 0.56 = 1.0` 保证受光圆不出球。
2. **alpha 0 返回空形状；半透明环 alpha = `90·a/255`** — 接受。直接解决 Review Focus 5
   （透明锚点球不再画黑环），环在 `a=128` 时 45、`a=1..2` 时为 0（不画）。
3. **保留内层小高光 `lighten(lit, 0.5)`（半径 0.22·r，偏移再 +0.17·r）** — 接受。
   `lighten` 保留 alpha；保留旧的 2 层高光观感；内层中心 0.61r + 0.22r = 0.83r < r，不出球。
4. **暴露 `pub(crate) fn sphere_modes_for_frame`** — 接受。纯函数，仅测试与 `draw_items` 使用，
   让预算策略可单测；不破坏钉死 API。
5. **`ItemKind::Sphere` 加 `world_center` / `world_radius`** — 接受。`ItemKind` 是私有枚举；
   `color` 仍是基色；`collect_items` 仍一图元一 item、排序不变；既有测试解构 `color, ..` 原样通过。
6. **极点退化三角形** — 接受。`row=0` 的 `(i00,i10,i11)` 与 `row=lat-1` 的 `(i00,i11,i01)`
   零面积；每个极点 quad 的另一半三角形有效，极帽被完整覆盖，法线 `(0,0,±1)` 正确；
   epaint 光栅化零面积三角形无害。报告说「去重」未做，保持 117/425 顶点可预测。

## 已核对项（逐条对照 Verify 1–7）

### 1. 钉死一致性 — 全部 ✅（除 F1 渲染结果）

- 常量：`scene.rs:15-20` — `SMALL_SPHERE_PX = 12.0`、`DETAIL_SPHERE_PX = 40.0`、
  `MESH_SPHERE_BUDGET = 300`，均为 `pub(crate) const`，数值逐字一致。
- `SphereMode`：`scene.rs:24-30` — `pub(crate) enum SphereMode { Analytic, Mesh { lon, lat } }`，
  字段 `usize`；`sphere_render_mode`：`scene.rs:33-41` — 非有限或 `≤12` → `Analytic`，
  `>40` → `Mesh{24,16}`，否则 `Mesh{12,8}`（12.0 解析、40.0 仍是 12×8、40.1 → 24×16）。✓
- 预算：`scene.rs:48-63` — 先逐球定模式；只统计 Mesh 候选；超出时 `sort_by(total_cmp)`
  （`sort_by` 稳定 → 同半径按原顺序确定）把最小 `len−300` 个改成 `Analytic`；小解析球不占名额。✓
- 每球独立 mesh 且保持画家顺序：`scene.rs:334-394` 每球构造一个 `egui::Mesh` → 一个
  `Shape::Mesh`；`draw_items`（`scene.rs:786-803`）在按深度排序后的 item 循环里逐个
  `clipped.extend(...)`，不批处理；`sphere_modes` 迭代器与 `sphere_radii`（只按相同顺序收集
  Sphere item）逐项对齐，无错位。✓（渲染结果错误见 F1）
- 解析路径：`scene.rs:286-327` — 基圆 `circle_filled(center, r, to_color32(color))`；
  环 `90*a/255`（`scene.rs:300-310`，`a == 0` 在 `sphere_shapes:270-272` 提前返回空）；
  受光圆 `shade(color, LIGHT_DIR, view)`，`view = (eye − world_center).normalized_or(+z)`
  （`scene.rs:291,311-320`）；高光偏移 `screen_light = vec2(LIGHT_DIR·right, −LIGHT_DIR·up)`，
  `center + screen_light · (r · 0.44)`（`scene.rs:314-315`），内层 `+ screen_light · r·0.17`（:322）。✓
- `collect_items`：`scene.rs:104-183` — 仍是每个球/线/多边形/未光照多边形/标签各一 item，
  同一稳定降序排序；`ItemKind::Sphere` 在 `:123-128` 带 `world_center`/`world_radius`，
  `color: sphere.color` 为基色。既有 `far_spheres_are_drawn_before_near_ones` 未改动。✓

### 2. alpha-0 修复 — ✅

- `sphere_shapes`（`scene.rs:264-279`）开头 `if sphere.color.a == 0 { return Vec::new(); }`，
  解析/网格两条路都不产出任何形状；`transparent_sphere_draws_no_outline` 验证解析与网格
  模式均无带 stroke 的圆、不透明球仍有环、`a=128` 环 alpha ∈ (0,90)。reaction 的透明锚点球
  （`molecules.rs:447-455`，`Rgba::with_alpha(0,0,0,0)`）现在零绘制调用。✓（覆盖缺口见 F3/F2）

### 3. 网格法线 / 绕向 / 预乘 alpha

- 逐顶点法线 `scene.rs:354`：`(sinθ cosφ, sinθ sinφ, cosθ)`，单位长度、与 `world_center`
  无关（球旋转对称）、与网格细分无关；`point = world_center + normal·world_radius`（:355）；
  `view = (eye − point).normalized_or(+z)`（:362），逐顶点朝相机；`shade(color, normal, view)`
  → `to_color32(shaded)`（:363,370）。极点 θ=0/π 法线固定 `(0,0,±1)`，正确。
- 顶点色预乘：`theme.rs:30-32` `to_color32` 用 `Color32::from_rgba_unmultiplied`；
  `ecolor-0.38.1/src/color32.rs:139-154` 确认其内部乘 alpha 并存为 premultiplied（`a=0` →
  `TRANSPARENT`，`a=255` 原样，其余 `mul_frac_round`）。`Vertex.color` 需要 premultiplied，
  与 `epaint` 其余代码（`polygon_shape`、`draw_images` 像素色）一致。`uv: Pos2::ZERO` 是
  epaint 的 `WHITE_UV`（`epaint-0.38.1/src/textures.rs:31` 约定 (0,0) 为白像素），无色偏。✓
- 绕向：`(a,b,c)` 顺序从球外看为顺时针（右手世界坐标）；epaint 不剔除，故无直接影响；
  若按 F1 建议 1 在软件端剔除，务必用几何法线判断而非绕向。
- 近平面：`camera.project` 返回 `None` 则顶点不加入、`indices` 留 `None`；`scene.rs:381-386`
  只发射四个顶点都有效的三角形。✓

### 4. 测试有效性（变异分析：这 5 个测试会不会在退化实现下失败？）

| 变异 | 会失败？ | 触发断言 |
|---|---|---|
| (a) 忽略阈值（总解析 / 总网格 / 阈值挪动） | ✅ | `small_spheres_use_analytic_path:1173-1178`（4.0、12.0、12.1 边界）+ 整帧无 Mesh（:1214-1218）；`large_spheres_use_mesh_path:1223-1234`（12.1/40.0/40.1）+ `shapes.len()==1` 且为 Mesh |
| (b) mesh 球合并成一个全局 mesh | ✅ | `large_spheres_use_mesh_path:1258-1276`：两个大球 → 恰好 2 个 `Shape::Mesh` |
| (c) 高光偏移硬编码（不随相机） | ✅ | `sphere_highlight_offsets_with_camera:1366-1375`：`(a−b).length() > 0.5`（硬编码时 a==b） |
| (d) alpha 0 仍画环 | ✅ | `transparent_sphere_draws_no_outline:1287-1296`（无任何非空 stroke 的圆）；解析/网格两模式都查 |
| (e) 忽略预算 | ✅ | `mesh_budget_falls_back_to_analytic:1400-1423`（5×13px 全退回、300 保留）、`:1443-1455`（305 大球端到端恰好 300 mesh） |

数值核对：默认相机 `focal = 300/tan(22.5°) = 724.3`，`ppw = 724.3/116 = 6.244`；
world radius 1 → 6.24 px（≤12 ✓），radius 3 → 18.73 px（12<p≤40 ✓）。
`small_spheres_use_analytic_path` 的受光圆颜色断言（:1201-1212）用 `shade(...)` 独立重算，
若受光圆不用 `shade` 而用基色会失败（实测该基色 shade 后 ≠ 基色：漫反射 1.2、加白）。
**缺口**：没有任何测试能抓到 F1（三角形顺序/背面覆盖）；若修复 F1，应补一条能观察该行为
的断言，否则同样的回归还会漏过。

### 5. 既有测试未改动 — ✅

- `scene.rs` 共 13 个测试 = 3 个既有（`far_spheres_are_drawn_before_near_ones`
  `:847-875`、`polygons_are_depth_sorted_and_degenerate_ones_skipped` `:877-935`、
  `drawing_degenerate_scenes_never_panics` `:937-1010`）+ 5 个 Task-3
  （`convex_polygon_uses_antialiased_shape`、`concave_polygon_is_triangulated_into_correct_triangles`、
  `degenerate_polygon_keeps_base_color`、`lit_polygon_color_differs_from_base`、
  `unlit_polygon_keeps_base_color`，`:1044-1120`）+ 5 个 Task-4（`:1171-1456`）。
  既有两测的解构/内容与 Task 3 review 描述一致；5 个 Task-3 测试名与计划逐字一致且全过。
  `far_spheres_are_drawn_before_near_ones` 仍断言 `items[0]` 的 `ItemKind::Sphere { color, .. }`
  是远处蓝色球（基色未变）。✓

### 6. 范围 — ✅

- 无 git，按 mtime 与内容判断：`crates/sci-viz/src/scene.rs` mtime `15:07:14`（Task 4 窗口内
  唯一改动源码），报告 `15:16:56`。`lighting.rs` `11:18:54`、`lib.rs` `13:12:08`（Task 3 复审后
  协调者移除陈旧 `#[allow(dead_code)]`，此前已记录）、`sci-core/output.rs` `11:16:57`、
  `theme.rs`/`camera.rs`/`inset.rs` 均为 12-26 或更早；`crates/sci-sims/*` 在 Task-4 窗口内无
  改动（`metals/mod.rs`、`sci-app/src/home.rs` 的 `15:24` 是并发 agent 的工作）。
  `README.md` `15:18:49` 是并发项目更新（未含渲染升级章节），非 Task 4 所为。
  `scene.rs` 内新符号只被本文件使用；`inset.rs:144` 只调用既有 `draw_items`，签名未变。✓

### 7. 命令实测（`/Users/weltgeist.ai/dev/yzak_adventure/science`）

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | **exit 0**（干净） |
| `cargo clippy --workspace --all-targets -- -D warnings` | **exit 0**（无告警） |
| `cargo test -p sci-viz` | **42 passed, 0 failed**（13 scene = 3 既有 + 5 T3 + 5 T4），0.04 s |
| `cargo test --workspace` | **388 passed, 0 failed**, exit 0，约 2 min 02 s：sci-app 35、sci-core 17、sci-sims 294（119.15 s）、sci-viz 42、doc-tests 0 |
| perf：`cargo test -p sci-app co2_balloon_screen_renders_headlessly_through_full_reaction` | **0.11 s**（与报告一致） |
| perf：`cargo test -p sci-app simulation_screen_renders_headlessly_and_stays_open` | **0.41 s**（报告 0.39 s，噪声范围内） |

计数核对：sci-viz 42 = 37（Task 3 后）+ 5；workspace 388 = 35 + 17 + 294 + 42，与报告一致。
并发 agent 未造成失败（本次一次通过，无需重试）。

## 结论 / 需要修的内容

必须修（F1）：网格路径必须在发射三角形时保证「远 → 近」的绘制顺序，或剔除背面三角形
（用 `n·view`，不要依赖绕向）；否则默认相机下所有投影半径 >12 px 的球（行星、气球皮、
细胞核、风洞粒子等）光照方向都是反的（高光在光源对面的右下，漫反射与正确结果负相关）。
同时给 F1 补一个可观察三角形顺序/面朝向或颜色分布的回归测试。

其余 Low/nit 不阻塞：F2（透明球占预算，当前模拟不触发）、F3（alpha-0 `shapes.is_empty()`）、
F4（高光方向符号断言）、F5（球与多边形相对画家顺序断言）、F6/F7 备查。
所有 6 条偏差均裁定为可接受。
