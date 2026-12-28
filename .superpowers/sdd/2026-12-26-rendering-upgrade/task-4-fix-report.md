# Task 4 修复报告（fix round 1）— 球的自适应着色

**状态：** DONE（F1 High + F2–F5 全部修复）

唯一源码改动文件：`crates/sci-viz/src/scene.rs`（另加本报告）。
未碰 `lighting.rs`、`lib.rs`、`sci-core`、任何模拟或其它 sci-viz 文件。
既有 42 个 sci-viz 测试**未改动任何断言**，全部保持通过；钉死常量/阈值/`sphere_render_mode` 语义未动。

## F1 [High] — 网格球背面覆盖正面：修复方案（排序，而非剔除）

**选择：** 保留全部三角形（不剔除背面），按画家顺序发射——
**先背面三角形，再正面三角形；每组内部按深度从远到近**。
`mesh_sphere_shape` 现在额外记录每个网格顶点的世界位置、外法线和相机深度，构造三角形时：

1. 用几何面法线 `(p_b − p_a) × (p_c − p_a)` 判断面朝向，并用三个顶点法线之和
   `n_a + n_b + n_c` 把它翻向外侧——**完全不依赖绕向**（本代码库网格从外看是 CW）。
   零面积三角形（极点那 2·lon 个退化三角形）回退到顶点法线平均。
2. `front_facing = face_normal · (eye − centroid) > 0`（质心到相机方向）。
3. 深度 key = 三个顶点投影深度的平均（透视深度是世界坐标的仿射函数 → 等于三角形质心深度）。
4. 排序：`left.2.cmp(&right.2)`（`false` 背面在前、`true` 正面在后，即 **back → front**），
   同组内 `right.depth.total_cmp(&left.depth)`（远 → 近）。稳定排序，同深度顺序确定。
5. 排序后逐个 `mesh.add_triangle`。

**为什么排序而不是背面剔除：**

- **既有测试保持不变**：`large_spheres_use_mesh_path` 断言
  `mesh.indices.len() == 12 * 8 * 2 * 3`（576）。剔除背面会砍掉约一半索引（12×8 仅剩
  81 个正面 + 24 退化 = 105 个三角形，315 个索引），会破坏该既有断言；约束要求既有 42 个
  测试不变通过。
- **半透明大球**：排序让背面先画、正面后画，alpha 正确地从后往前混合（评审 F1 提到
  「半透明大球的背面也会后混合到正面之上」）；单纯剔除则丢掉背面。
- **凸体正确性证明**：球是凸的；对任意像素（圆盘内），射线与球面交于前后两点。所有正面
  三角形的投影并集恰好覆盖整个投影圆盘（射线首次命中球面的面必是正面），且任意覆盖同一
  像素的正面三角形深度都小于背面三角形。因此「全部背面先、全部正面后」保证**每个像素的
  最后一个覆盖三角形都是正面**，与相机在上方/下方无关。
- **为什么不用纯深度排序**：12×8 网格的三角形较粗，轮廓附近的正面/背面三角形质心深度可能
  轻微交错（质心深度差 ≤ r·|Δn|，而平滑面法线与质心方向可差 ~12°），纯质心深度排序在
  轮廓细条上不保证正面最后；两级 key（朝向 + 深度）彻底消除交错，且组内仍保持远→近。

**回归测试：** 新增 `mesh_sphere_front_faces_are_painted_last`（确定性、纯 CPU、不依赖 GPU）：

- 对默认相机（pitch 0.22，球上方）与 `pitch: -0.3`（球下方）两个相机：
  - 用测试内独立重建的网格世界顶点（索引 → row/col → θ/φ）对每个发射三角形分类
    front / back / degenerate（几何面法线由顶点法线定向，不依赖绕向）；
  - **顺序断言**：不允许出现「正面之后又画背面」（`seen_front` 后再遇 `Some(false)` 即失败），
    且正面/背面两类都存在；
  - **采样光栅化断言**：在投影圆盘内部 `11×11 = 121` 个采样点上，按发射顺序找最后一个
    覆盖该点的三角形（屏幕空间，跳过零面积三角形，用 `point_in_triangle`），断言其必为
    正面且 121 个采样点全部被覆盖。

## Low findings（全部采纳）

- **F2**（透明球占预算）：`draw_items` 收集 `sphere_radii` 时过滤 `color.a != 0`；绘制循环里
  `color.a == 0` 的 `ItemKind::Sphere` 在 `sphere_modes.next()` **之前** `continue`（保持
  `sphere_modes` 迭代器与可见球逐项对齐，且不构建 mesh）。
  新增测试 `transparent_spheres_do_not_consume_mesh_budget`：5 个 alpha-0 大球（半径 8，
  投影 ~46 px，在收集顺序上排在前面）+ 300 个不透明大球（半径 3，投影 ~18.7 px）→ 恰好
  `MESH_SPHERE_BUDGET` 个 `Shape::Mesh`，且没有任何 `Shape::Circle`（无球被挤回解析路径）。
- **F3**：`transparent_sphere_draws_no_outline` 的解析/网格两模式循环里加
  `assert!(shapes.is_empty(), ...)`（保留原有无描边环断言）。
- **F4**：`sphere_highlight_offsets_with_camera` 加 `assert!(a.x < 0.0 && a.y < 0.0)`，
  钉死默认相机下高光在左上（`(LIGHT·right, −LIGHT·up)` 符号）。
- **F5**：新增 `mesh_sphere_keeps_painter_order_with_polygons`：远多边形（红，+forward·10）/
  网格球（半径 3，世界 `camera.target`）/近多边形（蓝，−forward·10）→ 过滤出
  `Path`/`Mesh` 后恰为 `[Path, Mesh, Path]`，并断言远路径偏红、近路径偏蓝。

## RED / GREEN 证据

**RED**（先写测试，未改实现时 `cargo test -p sci-viz`）：

```
test scene::tests::mesh_sphere_front_faces_are_painted_last ... FAILED
   panicked at crates/sci-viz/src/scene.rs:1567:36:
   back-facing triangle 9 is drawn after a front-facing one
test scene::tests::transparent_spheres_do_not_consume_mesh_budget ... FAILED
   left: 295  right: 300  (alpha-0 spheres must not consume mesh budget slots)
test result: FAILED. 43 passed; 2 failed
```

（`mesh_sphere_keeps_painter_order_with_polygons` 在旧代码上已通过——评审确认该处代码本身
正确，本测试是覆盖缺口补齐；F3/F4 的增强断言在旧代码上也通过。）

**GREEN**（修复后）：

```
cargo test -p sci-viz        → 45 passed; 0 failed（42 既有 + 3 新增）
cargo fmt --all -- --check   → exit 0
cargo clippy --workspace --all-targets -- -D warnings → exit 0
cargo test --workspace       → exit 0
```

`cargo test --workspace` 汇总（本次实测，含并发 agent 新增的测试）：

| crate | passed | failed |
|---|---|---|
| sci-app | 39 | 0 |
| sci-core | 17 | 0 |
| sci-sims | 295 | 0 |
| sci-viz | 45 | 0 |
| **合计** | **396** | **0** |

（评审时基线 388 = 35+17+294+42；并发 agent 给 sci-app +4、sci-sims +1，非本任务改动。）

## 实测三角形计数（12×8 与 24×16，球世界半径 3，yaw 0.6）

| 网格 / 相机 pitch | 正面 | 背面 | 退化（极点零面积） | 合计（= indices/3，未变） |
|---|---|---|---|---|
| 12×8 / 0.22（默认，球上方） | 81 | 87 | 24 | 192 ✓ |
| 12×8 / −0.3（球下方） | 82 | 86 | 24 | 192 ✓ |
| 24×16 / 0.22 | 348 | 372 | 48 | 768 ✓ |
| 24×16 / −0.3 | 350 | 370 | 48 | 768 ✓ |

顶点数仍为 117 / 425，索引数仍为 576 / 2304（既有 `large_spheres_use_mesh_path` 断言原样通过）。

## 偏差 / 实现决策

1. **排序 key 为 (背面在前, 深度远→近) 而非全局纯深度**：原因见 F1 节（轮廓附近纯质心
   深度会交错；凸球正确性需要保证所有背面先于正面）。组内仍按深度从远到近。
2. **不剔除背面**：为保持既有索引计数测试不变，也让半透明球能正确前后混合。
3. **零面积极点三角形**仍保留并参与排序（朝向按顶点法线平均判定；光栅化为零面积无害）。
4. **F3/F4/F5** 只加断言/测试，未改实现语义。
5. 性能：每球 ≤768 个三角形排序（`sort_by`，300 球/帧上限），CPU 开销可忽略；
   `cargo test -p sci-viz` 全部 45 测试 0.05 s，headless 渲染测试无回退。
