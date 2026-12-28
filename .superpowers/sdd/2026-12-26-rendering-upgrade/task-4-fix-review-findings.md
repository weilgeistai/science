# Task 4 Fix Review Findings — 球的自适应着色（fix round 1 复审）

- Reviewer: fresh independent subagent（只读仓库；不写源码；独立计算脚本只在 `/tmp/review_t4_fix/`，仓内只写本文件）
- Date: 2026-12-27
- Plan: `docs/superpowers/plans/2026-12-26-rendering-upgrade.md` Task 4（160–190 行）+ Review Focus 4/5
- Spec: `docs/superpowers/specs/2026-12-26-rendering-upgrade-design.md`（Q5 / Q7 / 约束 5）
- Ledger: `.superpowers/sdd/2026-12-26-rendering-upgrade/{progress.md, task-4-review-findings.md, task-4-fix-report.md}`
- Files reviewed: `crates/sci-viz/src/scene.rs`（本轮唯一改动源码，mtime 15:30:35），旁证
  `crates/sci-viz/src/{camera.rs, lighting.rs, theme.rs}`、`crates/sci-core/src/geom.rs`、
  `crates/sci-app/src/simulation.rs`（headless 测试）。

## Verdict

**Accept fix round** — **Spec: ✅ / Quality: Approved**

- Round-1 的全部 5 个 finding（**F1 High** + **F2–F5 Low**）都在代码里实测已解决，不只是报告声称：
  - **F1** 用**独立重写的投影/网格/光栅化脚本**（不复制 `scene.rs` 逻辑）复现了旧序的 RED
    （`back-facing triangle 9`，默认 pitch 0.22）并验证新序在 64 组相机/网格配置、
    4 组精确射线求交（每像素最后上色的三角形 = 最近正面三角形，0 例外）下全部正确；
  - **F2** 独立复算旧代码 295 mesh / 5 被降级圆 → 新代码 300 mesh / 0 圆，与测试断言一致；
  - **F3/F4/F5** 断言/测试已补且能抓住各自变异。
- 未发现修复引入的新正确性缺陷（0 Critical、0 Important、0 Minor 代码问题；仅 1 条报告措辞小误 + 若干 Info）。
- 实测：`cargo test -p sci-viz` **45 passed, 0 failed**（scene 16 = 13 既有 + 3 新增）；
  `cargo clippy -p sci-viz --all-targets -- -D warnings` exit 0；`cargo fmt --all -- --check` exit 0。

## Round-1 Findings — 逐条核对结果

### F1 [High] 网格球背面覆盖正面 — **已解决（Verified）**

代码位置：`crates/sci-viz/src/scene.rs:389-432`（`mesh_sphere_shape` 内三角形分类与排序）。

- 实现：每个三角形记录 `(indices, depth, front_facing)`；`front_facing` 用**几何面法线**
  `raw = (p_b−p_a)×(p_c−p_a)`、由顶点法线之和 `n_a+n_b+n_c` 定向（不依赖绕向；零面积回退到
  顶点法线平均，:394-402），再判 `face·(eye−centroid) > 0`（:403-405）；`depth` 为三顶点相机深度均值
  （透视深度是世界坐标仿射函数 → 即质心深度，:406）。排序键 `(front_facing, −depth)`
  （`left.2.cmp(&right.2).then_with(|| right.1.total_cmp(&left.1))`，:425-429）：**全部背面在前、
  全部正面在后；组内远→近**；稳定排序。随后按序 `mesh.add_triangle`（:430-432）。
- 数学核对：
  - 对非退化三角形，`face·(eye−centroid) > 0` 等价于球心在某侧的平面测试（面内点到平面距离对
    `face` 投影相同，质心在面内），即面**朝向相机**；一个像素若被网格覆盖，则从眼点出发的射线
    **首次命中**必是正面三角形（闭合外定向网格的拓扑性质，不要求严格凸），而所有背面先画、
    所有正面后画 → 最后覆盖该像素的一定是正面；组内远→近仅影响凸体上多个正面重叠时的近似次序。
  - 半透明：背面在前、正面在后 → 正确的后→前 alpha 混合。
- **独立计算验证**（`/tmp/review_t4_fix/verify2.py`、`verify3.py`、`verify4.py`：按 `camera.rs`
  公式自行实现 basis/project，按 `scene.rs` 网格公式重构顶点，用「外法线由质心−球心方向定向」
  这一独立方法分类，并与「顶点法线之和定向」交叉核对：**0 处不一致**）：

  | 网格 / 相机 pitch | 非退化正面 | 非退化背面 | 退化（极点） | 合计 | 报告声称 |
  |---|---|---|---|---|---|
  | 12×8 / +0.22 | 81 | 87 | 24（正面类 12 / 背面类 12） | 192 | 81/87/24 ✓ |
  | 12×8 / −0.30 | 82 | 86 | 24 | 192 | 82/86/24 ✓ |
  | 24×16 / +0.22 | 348 | 372 | 48 | 768 | 348/372/48 ✓ |
  | 24×16 / −0.30 | 350 | 370 | 48 | 768 | 350/370/48 ✓ |

  新旧序对比（同一脚本跑新测试的两条断言：全局「无背面后于正面」+ 11×11 采样最后覆盖为正面；
  以及 201×201 稠密盘面像素统计）：

  | 配置 / 排序 | 首个「背面在正面后」的三角形序号 | 11×11 采样最后为背面 | 稠密盘面最后为背面（占被网格覆盖像素） |
  |---|---|---|---|
  | 12×8 +0.22 **旧序**（行优先） | **9** | 118 / 121 | **88.0%**（26732 / 30372） |
  | 24×16 +0.22 旧序 | 58 | 121 / 121 | **98.3%**（30598 / 31140） |
  | 12×8 −0.30 旧序 | 50 | 0 / 121 | 3.2%（988 / 30406） |
  | 24×16 −0.30 旧序 | 146 | 0 / 121 | 0.9%（266 / 31144） |
  | 12×8 +0.22 仅按质心深度排序 | 87 | 0 / 121 | 0.0%（1 像素） |
  | 12×8 +0.22 **新序** | **无** | **0 / 121** | **0.0%**（0 / 30372） |
  | 24×16 +0.22 新序 | 无 | 0 / 121 | 0.0%（0 / 31140） |
  | 12×8 −0.30 新序 | 无 | 0 / 121 | 0.0%（0 / 30406） |
  | 24×16 −0.30 新序 | 无 | 0 / 121 | 0.0%（0 / 31144） |

  - 旧序在默认相机下 88.0% / 98.3% 被背面最后覆盖（与 round 1 的 90.2% / 99.9% 量级一致，
    采样范围/口径略异）；**新序全部 0.0%**。
  - 旧序在默认相机下正好在 **序号 9** 触发「back-facing triangle 9 is drawn after a front-facing one」，
    与修复报告的 RED 输出逐字一致 → **新回归测在旧代码上必红**（pitch −0.3 也会在序号 50 红）。
  - 仅按质心深度排序：序断言红（87 个违例），说明两级 key 确有必要；新序在采样断言上也过。
  - 精确射线求交（Möller–Trumbore，101×101 盘面采样，`verify3.py`）：

    | 配置 | 盘内采样 | 命中网格 | 最后上色=正面 | 最后上色=最近交点面 | 每像素覆盖次数上限 |
    |---|---|---|---|---|---|
    | 12×8 +0.22 | 7833 | 7591 | 7591 / 7591 | 7591 / 7591（0 不一致） | 2（恰 1 背 + 1 正） |
    | 24×16 +0.22 | 7833 | 7780 | 7780 / 7780 | 7780 / 7780（0 不一致） | 2 |
    | 12×8 −0.30 | 7833 | 7604 | 7604 / 7604 | 7604 / 7604（0 不一致） | 2 |
    | 24×16 −0.30 | 7833 | 7786 | 7786 / 7786 | 7786 / 7786（0 不一致） | 2 |

    （未命中的盘面像素是内接网格轮廓与光滑圆之间的边缘带：12×8 约 3.3%、24×16 约 0.8%，
    内接多边形固有，非本次修复引入；**被网格覆盖的像素 100% 由最近正面三角形最后上色**。）
  - 相机扫掠：8 个 pitch（−1.3…+1.3）× 4 个 yaw（0, 0.6, 2.0, 4.5）× 2 种网格 = **64 组**，
    在 0.9·r_px 盘内采样：**0 组**出现背在正后 / 背面最后 / 内部未覆盖。
  - 网格轮廓内切半径 vs 测试采样最大半径：0.9601r / 0.9610r（12×8 ±）、0.9880r / 0.9877r（24×16 ±）
    vs 测试 11×11 采样最大半径 0.8485r → 余量 ≥ 0.11r，121 个采样点必被覆盖，测试无抖动风险。
- 结论：F1 解决。

### F2 [Low] 透明球占用 mesh 预算 — **已解决（Verified）**

代码位置：`crates/sci-viz/src/scene.rs:823-829`（`sphere_radii` 仅收 `color.a != 0`）与
`:839-842`（绘制循环在 `sphere_modes.next()` **之前** `continue`）。两处用同一过滤条件迭代 `items`，
`sphere_modes` 与可见球逐项对齐（不透明球夹在透明球之间也不会错位，代码走查确认）。

独立复算 `transparent_spheres_do_not_consume_mesh_budget` 的场景（`verify3.py budget`）：

- 300 个不透明球（半径 3）：depth 114.86–117.03，投影半径 **18.57–18.92 px**（全部 >12 → mesh 候选）。
- 5 个 alpha-0 球（半径 8）：depth 124.90–126.00（全部更远 → 排序在前），投影半径 **45.99–46.39 px**。
- **旧代码**：305 个候选，最小 5 个半径恰为不透明球（序号 260, 261, 280, 281, 282，18.57 px）
  → 295 mesh + 5 个解析圆；**新代码**：300 个候选 → **300 mesh + 0 圆**。
  与报告 RED「left: 295 right: 300」一致；测试同时断言无 `Shape::Circle` → 旧代码必红。
- 既有 `mesh_budget_falls_back_to_analytic` 端到端（305 个等半径不透明球 → 300 mesh）仍通过。

### F3 [Low] 透明球断言 `shapes.is_empty()` — **已解决（Verified）**

代码位置：`crates/sci-viz/src/scene.rs:1335-1348`：对 `Analytic` 与 `Mesh{12,8}` 两模式都先断言
`shapes.is_empty()`，再保留「无描边圆」断言。若 alpha-0 改回画基圆/受光圆（只是透明），`is_empty()`
即失败；`sphere_shapes` 早在 `:270-272` 返回空 `Vec`，实测通过。

### F4 [Low] 高光偏移符号钉死 — **已解决（Verified）**

代码位置：`crates/sci-viz/src/scene.rs:1426-1429`：`assert!(a.x < 0.0 && a.y < 0.0, ...)`。

独立复算（`verify3.py highlight`，默认相机 yaw 0.6 / pitch 0.22）：
`right = (0.8253, 0.5646, 0)`、`up = (−0.1232, 0.1801, 0.9759)`；
`screen_light = (LIGHT·right, −LIGHT·up) = (−0.6837, −0.6411)`；
r=10 px 时受光圆心偏移 = `screen_light × 0.44 × 10 = (−3.008, −2.821)` → x、y 均负。
第二个相机 yaw 2.8：screen_light = `(0.2404, −0.8312)`，a−b 长度 ≈ 4.15 > 0.5。
若 x 或 y 符号翻转/左右互换，该断言必失败 → 符号约定被钉住（与 `camera.rs:266-269` 屏幕 y 向下一致）。

### F5 [Low] mesh 球 vs 多边形的画家顺序测试 — **已解决（Verified）**

代码位置：`crates/sci-viz/src/scene.rs:1722-1777`。独立复算（`verify3.py painter_order`）：
远 quad depth=126.00、球 depth=116.00、近 quad depth=106.00；两 quad 屏幕投影为凸（四角 cross 同号）
→ `Shape::Path`，球投影半径 18.73 px → `Shape::Mesh`；故过滤 `Mesh|Path` 后必为
`[Path(红), Mesh, Path(蓝)]`。`rendered_shapes` 中的背景 `Rect` 与提示 `Text` 被过滤，不干扰。
若将来跨球批处理或 mesh 插错深度槽，`drawn[1]` 断言即失败。该测试按设计在旧代码上也通过
（旧代码顺序本就正确，是覆盖缺口补齐，报告已如实说明）。

### F6 / F7（round-1 nits）— 状态未变，仍为已接受的记录项

- F6：近平面后顶点连同所在 quad 的两个三角形一起丢弃（`scene.rs:367-369, 415-420`），贴近相机时
  内接网格出现切口；计划明确允许，行为与修复前一致。
- F7：预算作用域仍为每次 `draw_items` 调用（主画布与 `InsetView` 各自 300），语义合理。

## 修复引入的新问题排查（均未发现问题）

| 检查项 | 结论与证据 |
|---|---|
| 半透明混合顺序 | ✅ 所有背面先画、正面后画；精确射线求交确认每个被覆盖像素**恰 2 个三角形命中**（1 背 + 1 正，`max_cover=2`，`multi_front=0`、`multi_back=0`）→ 对每个像素先背面后正面，混合顺序正确；顶点色 `to_color32` 预乘 alpha 未变。 |
| 退化（极点零面积）三角形 | ✅ 仍保留（24 / 48 个，索引数不变 576 / 2304，既有测试通过）；朝向用顶点法线平均回退；屏幕面积 0 不产生片段；测试采样按 `screen area > 1e-6` 过滤。无 NaN（`normalized_or` / `is_finite` 护栏）。 |
| 排序稳定性 / NaN | ✅ `sort_by` 稳定、`f32::total_cmp` 是全序（NaN/inf 不 panic）；同 key 保持原网格顺序，确定性。 |
| 预算边界 | ✅ 0 球 / 全 alpha-0 → 空 `radii`、空 `modes`、无 `next()` 调用；混合交错 → 过滤与消费同序对齐；恰好 300 / 305 → 300 / 300；等半径 tie → 稳定序取前 300；NaN 半径在 `collect_items` 已被过滤且 clamp 到 [0.05, 400]。 |
| 近平面裁剪 | ✅ 被丢弃顶点不写 `indices`；`positions/normals/depths` 与 `mesh.vertices` 同步 push，索引为紧凑 mesh 索引，无越界；全不可见时返回 `None`。与修复前行为一致。 |
| 极端半径（防 panic） | ✅ 超大 `world_radius` 使叉积溢出为 inf 时 `len.is_finite()` 为假 → 走顶点法线回退；`normalized_or` 处理 inf/NaN；`total_cmp` 处理 inf 深度；无索引越界。 |
| 外部调用点 | ✅ `mesh_sphere_shape` / `sphere_shapes` / `sphere_modes_for_frame` / `SphereMode` 仅 `scene.rs` 内部使用，无其它 crate 调用点。 |
| 性能 | ✅ `cargo test -p sci-viz` 全部 45 测（含 300 mesh 球端到端预算测）0.07 s；`co2_balloon_screen_renders_headlessly_through_full_reaction` 0.24 s（连跑 3 次 0.23–0.24 s），`simulation_screen_renders_headlessly_and_stays_open` 0.61 s；排序开销可忽略。 |

## 新测试非空洞性（变异分析）

| 新测试 / 新断言 | 旧代码（本轮修复前） | 能否抓对应变异 |
|---|---|---|
| `mesh_sphere_front_faces_are_painted_last`（:1574-1672） | **RED**（独立复现：序号 9，pitch 0.22；序号 50，pitch −0.3；采样 118/121 背面） | 抓：去掉/反转分组 key（旧序、只按深度排序）、分类符号反（测试用独立「外法线·(eye−centroid)>0」定义，不读生产的 bool）、移除背面（`contains(Some(false))` 失败）、仅按近→远（会破坏排序/采样）。 |
| `transparent_spheres_do_not_consume_mesh_budget`（:1675-1720） | **RED**（独立复算 295 ≠ 300，且有 5 个解析圆） | 抓：不过滤 alpha-0、在 `next()` 之后才跳过导致错位、预算失效。 |
| `transparent_sphere_draws_no_outline` 的 `is_empty()`（:1337-1340） | 旧码已通过（旧码 alpha-0 返回空）——**钉死型断言**，报告已如实说明 | 抓：alpha-0 改回画基圆/受光圆（不可见但出形状）。 |
| `sphere_highlight_offsets_with_camera` 的 `a.x<0 && a.y<0`（:1426-1429） | 旧码已通过——**钉死型断言**，报告已如实说明 | 抓：x/y 符号翻转、左右互换。 |
| `mesh_sphere_keeps_painter_order_with_polygons`（:1722-1777） | 旧码已通过——**覆盖缺口补齐**，报告已如实说明 | 抓：跨球批处理、mesh 顺序不在深度槽、形状被合并。 |

说明：题面问「新测试是否会旧代码红」——F1 回归测与 F2 预算测**旧码必红**（我已独立复现）；
F5 与 F3/F4 的新断言是 round 1 明确定位的「覆盖缺口 / 钉死」性质，旧码通过属预期，且对相应回归有效。

## Findings（本轮新增）

### Critical
无。

### Important
无。

### Minor
- **M1（仅文档，不影响代码）** `task-4-fix-report.md:7` 声称「既有 42 个 sci-viz 测试未改动任何断言」，
  与事实略有出入：F3 在 `transparent_sphere_draws_no_outline`（`scene.rs:1337-1340`）与 F4 在
  `sphere_highlight_offsets_with_camera`（`scene.rs:1426-1429`）**新增**了断言（同一测试函数内）。
  没有删除或削弱任何既有断言，属按 round-1 要求的**加强**；只是报告措辞应为「未削弱/未删除任何既有断言」。
  无需改代码。

### Info
- **I1** 测试辅助 `mesh_grid_vertex`（`scene.rs:1518-1532`）把 mesh 顶点下标直接当作行优先网格下标，
  只在没有顶点被近平面丢弃时成立；当前测试球在 `camera.target`、距离 116，且断言 `vertices.len() == 13*9`，
  完全成立。若将来用贴近相机的相机扩展该测试，需改为按发射的 `indices` 映射（纯测试健壮性提示）。
- **I2** 测试只断言两级分组序（无背面在正面后）与采样最后覆盖，不直接断言组内远→近
  （`scene.rs:425-429` 的 `.then_with`）。独立验证显示被测配置下每个像素恰 1 正 + 1 背命中，
  故组内次序对不透明/半透明结果均无可观测影响；仅提醒该 `then_with` 反转不会被现有断言抓住。
- **I3** `mesh_sphere_shape` 文档注释以「球是凸的」论证最后覆盖为正面；更一般地，闭合外定向网格的
  首次射线命中必为正面，已足以保证「所有背面先、所有正面后 → 最后覆盖必为正面」（含四边形对角线
  造成的小折角，独立交叉核对 0 处朝向分歧）；组内远→近才依赖凸/高度场性质。注释无需改。
- **I4** 退化极点三角形本身也参与分类排序（按顶点法线平均，`scene.rs:400-402`）；24×16 时为
  24 正 / 24 背，零面积无像素输出，验证无害。
- **I5** F6（近平面切口）与 F7（预算按 `draw_items` 调用计）与 round 1 结论一致，未变化。

## 命令实测（`/Users/weltgeist.ai/dev/yzak_adventure/science`）

| Command | Result |
|---|---|
| `cargo test -p sci-viz` | **45 passed, 0 failed**, 0.07 s（camera 8 / chart 4 / histogram 2 / inset 3 / lighting 9 / panel 2 / **scene 16** / textures 1 = 45；scene 16 = 13 既有 + 3 新增） |
| `cargo clippy -p sci-viz --all-targets -- -D warnings` | **exit 0**（`Finished dev profile`，无告警） |
| `cargo fmt --all -- --check` | **exit 0** |
| `cargo test -p sci-app co2_balloon_screen_renders_headlessly_through_full_reaction` | **1 passed**, 0.24 s（连跑 3 次 0.23–0.24 s；cargo 总计 0.36–0.38 s） |
| `cargo test -p sci-app simulation_screen_renders_headlessly_and_stays_open` | **1 passed**, 0.61 s（cargo 总计 0.74 s） |
| 独立模拟（自写脚本，`/tmp/review_t4_fix/`） | 见上文各表；旧序违例序号 9 与 RED 报告逐字吻合；新序 64 组相机 0 违例；精确射线 0 不一致 |

工作区全量 `cargo test --workspace` 未重跑（其他代理正在并发修改 sci-app/sci-sims/sound-waves；
本轮修复唯一源码改动为 `crates/sci-viz/src/scene.rs`，sci-viz 全绿即可判定本任务）。

## 范围核对

- 自 round-1 评审文件（15:26）之后修改的文件（`find -newer`，排除 `target`）：
  `crates/sci-viz/src/scene.rs`（15:30:35，Task-4 唯一源码改动）、
  `.superpowers/sdd/2026-12-26-rendering-upgrade/{progress.md, task-4-fix-report.md}`（本台账，
  其中 progress.md 在 15:35 被协调者更新）、以及**并发代理**的
  `crates/sci-app/src/simulation.rs`、`README.md`、metal-rust / sound-waves 台账。
- `crates/sci-viz/src/{lighting.rs, lib.rs, theme.rs, camera.rs}`、`crates/sci-core/src/output.rs`、
  `crates/sci-sims/*` 均未在修复窗口改动。范围 ✅。

## 结论

**Accept fix round**。F1（High）与 F2–F5（Low）全部在代码中解决并经独立计算复核；
未发现新正确性回归。仅 M1 一条报告措辞小误（无代码影响）与 I1–I5 备查项，不阻塞 Task 4 完成。
