# 原子结构：氢原子实现计划

> **For agentic workers:** 按任务逐条实现、逐条验证；任务之间保持可编译。

**Goal:** 新增 3D 模拟 `hydrogen_atom`：左边卢瑟福行星模型（3D 轨道 + 经典坍缩演示），右边量子力学电子云（1s / 2s / 2p 概率密度点云），同屏对比；右上角电子云特写小窗。

**Architecture:** 新模块 `crates/sci-sims/src/atomic/`：
- `mod.rs`：模型、元数据、动作、读数、`HydrogenAtomSim`、固定种子生成并缓存 3 个轨道的电子云点集。
- `cloud.rs`：概率密度抽样（1s/2s/2p）、点云配色与绘制 helper（主场景与特写共用）。
- `scene.rs`：主 3D 场景（两个模型并排、卢瑟福轨道/拖尾/坍缩、量子点云、标签）。
- `inset.rs`：电子云特写小窗 + 透明锚点固定取景。

**Tech Stack:** Rust workspace（sci-core / sci-sims / sci-app），egui headless 测试。

**Spec:** `docs/superpowers/specs/2027-01-02-hydrogen-atom-design.md`（注意：2p 哑铃沿世界 z 轴，即画面竖直方向；物理上 p 轨道取向任意，此处取 p_z 便于观看）。

---

## Task 1：模型 + 电子云抽样（mod.rs / cloud.rs）

- 创建 `atomic/mod.rs`、`atomic/cloud.rs`。
- `Orbital` 枚举（OneS/TwoS/TwoP），id / 读数 / 短标签方法。
- `HyrdogenAtomSim`（见 spec 命名 `HydrogenAtomSim`）：字段 `params, time, orbital, collapse_active, collapse_time, clouds`；`new()` 用 `SimRng::from_seed(2027_0102)` 生成三个轨道云。
- 动作 4 个（坍缩开关两种 label 数组 + 3 个轨道按钮）；读数 5 条（spec 钉死文案）；`collapse_progress()`；`step` 推进 `time` 与坍缩进度（clamp 0.05）；`reset` 清时间/轨道/坍缩。
- 初始视角 yaw 0.35 / pitch 0.25 / distance 36 / target (0,0,0)。
- tests（mod.rs）：元数据/描述器/视角；默认读数与动作；轨道切换与 active_actions；坍缩三阶段读数与恢复；未知动作；reset/非法 dt；云确定性、点数、边界、1s 各向同性、2s 有内层与节点空隙、2p 双叶沿 z 轴对称且赤道稀少。
- Verify: `cargo test -p sci-sims atomic`。

## Task 2：主场景 + 特写小窗（scene.rs / inset.rs）

- `cloud.rs`：抽样常量 `CLOUD_POINTS=560`、`CLOUD_MAX_RADIUS=4.7`；1s PDF ∝ x²e^{-2x} 截断 5.5 显示半径 ×0.8；2s PDF ∝ x²(2−x)²e^{-x} 截断 14 显示 ×4.6/14；2p PDF ∝ x⁴e^{-x} 截断 10 显示 ×0.45，方向 cos²θ（θ 沿 z，cosθ = cbrt(2u−1)），拒绝采样最多 4096 次并回退 0；每点小球半径 0.09，颜色按归一化半径从 `rgb(186,230,253)` alpha 170 渐变到 `rgb(59,130,246)` alpha 70。
- `scene.rs`：
  - 左 `(-6.5,0,0)` 卢瑟福：核 r0.55 红橙 + 光晕 r0.9 alpha70；倾斜 3D 圆轨道 r3.0（36 段线宽 0.07 浅蓝 alpha160）；电子 r0.32 亮蓝青色，`θ = time*1.5`（坍缩时 `+18 p²`，半径 `3.0*(1-p)^1.5`），拖尾 6 个渐小球（半径 `0.32*(1-0.1k)`，alpha `140-20k`）；坍缩完成时电子隐藏、核处红色闪球（半径 0.85、alpha 随脉冲变化）。标签：`"卢瑟福模型 (Rutherford model)"`、`"电子在确定的轨道上绕核运动"`、`"原子核 (nucleus)"`、`"电子 (electron)"`（跟随电子）。
  - 右 `(+6.5,0,0)` 量子：原子核 r0.30 红橙；当前轨道 560 点云；标签：`"量子力学模型 (quantum model)"`、`"电子云：亮度 = 电子出现的概率 (electron cloud |ψ|²)"`、`Orbital::short_label()`、`"原子核 (nucleus)"`。
  - 主标签字号 11、副标签 8.5、器官名 8、轨道 9。
- `inset.rs`：
  - 标题 `"电子云特写 (electron cloud close-up)"`；说明 `"亮点越密 = 电子出现的概率 |ψ|² 越大；电子没有确定轨道"`；
  - 场景原点：`push_cloud` 放大 1.35× + 原子核 r0.40 + 顶部轨道短标签（z = anchor + 0.5，字号 12）+ 6 个透明锚点（半径 0.01 alpha 0；xz 四角 + y 两极点，半边长 6.5）；点云最大半径 (4.6+0.09)*1.35=6.33 < 6.5，取景稳定。
- tests：scene.rs（两个模型几何/标签、电子 3D 轨道运动与平面、坍缩收缩与恢复、轨道切换换云且形状差异、全状态有限值/NaN 安全）；inset.rs（恒有特写、标题说明、锚点与点数、切换轨道、包围盒稳定、有限值）。
- Verify: `cargo test -p sci-sims atomic` + fmt/clippy。

## Task 3：接入平台 + 文档

- `crates/sci-sims/src/lib.rs`：`pub mod atomic;`（acoustics 与 biology 之间）；catalog 在 `acoustics::descriptor()` 后插 `atomic::descriptor()`。
- `crates/sci-app/src/home.rs`：物理合并组 ids 更新为 `["wind_tunnel", "sound_waves", "hydrogen_atom"]`（len 仍 4）。
- `crates/sci-app/src/simulation.rs`：新增 headless 测试 `hydrogen_atom_screen_renders_headlessly_through_models`（初始视角、默认读数、切 2p、坍缩中途与完成、恢复）。
- `README.md`：总数 24→25、列表第 25 条、运行小节、架构树、科学依据、覆盖清单、测试计数实测更新。
- Verify: `cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`。
- Commit + push。
