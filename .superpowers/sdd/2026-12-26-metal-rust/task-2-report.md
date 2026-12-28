# Task 2 report — metals 主场景（scene.rs）

Plan: docs/superpowers/plans/2026-12-26-metal-rust.md Task 2（晶格球、晶胞线框、图例、氧化染色、
漂浮分子、酸滴、相机预设）。无 git（平台惯例），本文件即台账。

## 改动文件

- **Create** `crates/sci-sims/src/metals/scene.rs`（~510 行实现 + ~400 行测试）
  - `pub(crate) fn add_scene(sim: &MetalRustSim, scene: &mut Scene3D)`：纯读 sim，按钉死规则画
    ①每个晶格原子一球（Fe 0.55 灰黑 / 锈 178,74,58 / C 0.28 / Cr / Ni；不锈钢成膜后
    （`film_progress ≥ PASSIVATION_SECS`）**表面原子**整体 `COLOR_FILM`，膜上不出现锈色——
    膜色判定优先于 oxidized）②每胞 12 条淡色边线（alpha 30、宽 0.06、角点即晶胞角点）
    ③六原子图例（球 x=−28.0 r 0.40 / 文字 x=−24.0 size 13.0 `COLOR_LABEL`，z 行
    24.0/21.8/19.6/17.4/15.2/13.0，文案逐字「Fe 铁」「C 碳」「Cr 铬」「Ni 镍」「O 氧」「H 氢」，
    无分隔线）④6 O₂（双红球距 0.6，r 0.30）+ 4 H₂O（一红两白，H r 0.18）漂浮分子：
    出生块顶上方 x/y∈±6、z∈[9,13]，1.5 u/s 匀速漂向最近表面点（顶面投影），进入表面 0.4 内
    原位淡出、重生于顶部；相位=黄金比例拆散散列（`hash01`，无 rng），不锈钢成膜后改为
    飘到膜上方 0.6 停住轻微盘旋（水平盘旋，z 恒定）不消失 ⑤酸窗口内 3 颗半透明柠檬酸滴
    （z 随 `time·3.0 + i` 循环下落）。
  - 11 个钉死颜色常量 + 钉死半径/线宽/图例常量全部 `pub(crate)`（T5 headless 断言用）。
  - 8 个场景测试（表内钉死测试名）。
- **Modify** `crates/sci-sims/src/metals/mod.rs`
  - `pub(crate) mod scene;`；`output()` 的 scene 改为 `scene::add_scene(self, &mut scene)`；
  - `initial_view()` 覆写 = yaw 0.5 / pitch 0.28 / distance 42.0 / target (0,0,7.5)；
  - `BLOCK_BASE_Z`、`PASSIVATION_SECS` 改 `pub(crate)`（scene.rs 复用，沿用 T1 把
    cell_dims/is_surface 开 pub(crate) 的先例）；use 增加 `CameraPreset`；
  - 模块 doc 的「Task 1 scope」段更新为模型+主场景现状；
  - 新测试 `camera_preset_is_pinned`（其余 8 个在 scene.rs）。

## TDD

- **RED**：先写 9 个钉死测试 + `add_scene` 空实现 →
  `cargo test -p sci-sims metals`：`FAILED. 16 passed; 9 failed`（8 个场景测试全因空场景失败：
  球数 0≠219、线数 0≠180、图例 0≠6、酸滴 0≠3、漂分子 0≠16、膜色列表空；`camera_preset_is_pinned`
  因未覆写 `initial_view` panic "preset"）。
- **GREEN**：实现 `add_scene` + `initial_view` → 25 passed（T1 16 + T2 9）。

## 验证（实测）

- `cargo fmt --all -- --check`：0 diff（过程中 acoustics/mod.rs 曾有并行实现者留下的 fmt diff，
  未动其文件；收尾时已消失）。
- `cargo clippy --workspace --all-targets -- -D warnings`：干净。
- `cargo test -p sci-sims metals`：**25 passed**。
- `cargo test --workspace`：**337 passed**（sci-app 35 / sci-core 15 / sci-sims 264 / sci-viz 23；
  声学并行任务已并入测试）。第一次 workspace 全量跑出过 3 个失败，重跑全绿（并行 acoustics
  实现者当时正在改文件，非本任务文件）。

## 实测场景内容（供 T5/T6 参考）

- 铁单质：球 249（晶格 219 + 漂浮 24 + 图例 6），线框 900 条，标签 6。
- 碳素钢：球 261（219 Fe + 12 C + 24 + 6），线框 900 条。
- 不锈钢：球 314（284 + 24 + 6），线框 576 条；6 s 后表面 162 原子全膜色、锈色球 0。
- ⚠️ **T5 提醒**：plan T5 首测断言「场景球数 > 400」——按钉死晶格数碳素钢主场景只有约 261 球
  （不锈钢 314），加 inset 也远小于 400，该断言需在 T5 落地时按实测调整（只许改 metals/ 或改
  断言口径，供 T5 实现者与主会话裁定）。

## 偏离与裁定（需主会话/复审确认）

1. **线框条数 900/576，不是 plan 表的 180/144**：plan 场景规则写「每胞 12 条边（BCC 15 胞
   180 条；不锈钢 12 胞 144 条）」，但其自身 T1 钉死的晶胞数是 [5,5,3]=75 / [4,4,3]=48
   （15=5×3、12=4×3 恰是漏乘 nx 的 y×z 切片数）。按钉死规则「每胞 12 条」× 钉死晶胞数执行：
   铁/钢 75×12=900、不锈钢 48×12=576；测试断言 900/900/576 且 `总条数 == 晶胞数×12`。
   builder-check 裁定（淡色晶胞线框做结构提示）不受影响；alpha 30 保持「不喧宾夺主」。
2. **`COLOR_ACID_DROPLET = with_alpha(190,242,100,170)`**：plan Interfaces 写 `rgb(190,242,100)`，
   但场景规则要求「半透明小滴」——RGB 三通道按钉死值，alpha 170 实现半透明（与
   `COLOR_LATTICE_LINE` 用 rgba 写法同理）。
3. **`BLOCK_BASE_Z`、`PASSIVATION_SECS` 开 `pub(crate)`**：scene.rs 画晶胞线框/膜色判定必须用
   钉死常量，沿用 T1 先例（cell_dims/is_surface 为 T2 开 pub(crate)）。
4. **漂浮分子不画键线**：plan 场景规则只钉球数与间距（「双红球」「一红两白」），晶胞线框是
   场景里唯一的线；不引入 reaction/molecules.rs 的键线风格（spec：不共享私有常量）。
5. **未钉死小参数（本任务拍板，记录备查）**：酸滴半径 0.35、下落行程 4.0/起点块顶+4.3、
   横向间距 2.5；水 H 偏移 (±0.15, 0, 0.13)；悬停盘旋半径 0.35、角速度 1.2 rad/s；淡出时长
   0.5 s、淡出到 30% 半径后重生；出生散列乘数 7/131/黄金比例。
6. **不锈钢成膜瞬间的分子跳变**：add_scene 是纯状态函数，膜完成时漂浮分子从「淡出节奏」切换到
   「cycle-0 飞行路径」（一次性小跳变，随后各就各位悬停盘旋）。纯函数约束下的取舍，视觉一次姓。
7. **中途中断**：本任务曾被 API 429 打断一次；恢复时 scene.rs 已实现、mod.rs 已接线、25 测中
   23 绿，剩余 2 失败（上面偏离 1 的旧断言 180/144、水分子按「近旁有白 H」误判 O₂ 球）——分别
   改为 900/576 口径与「精确 (0.6,0,0) 配对法」后全绿。
