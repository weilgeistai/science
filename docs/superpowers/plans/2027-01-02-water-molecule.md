# 水分子构造动态电子（water_molecule）实现计划

> **For agentic workers:** 按任务逐条实现、逐条验证；任务之间保持可编译。

**Goal:** 新增 3D 模拟 `water_molecule`：水分子 H₂O 的 10 个电子按区域随机闪现 + 残影，共用 0.4–120 次/秒速度滑块，带 O/H 标签、键角 104.5° 标注、颜色图例、暂停/重新开始。

**Architecture:** 新模块 `crates/sci-sims/src/water_molecule/`：`cloud.rs` 区域云抽样 + 电子配色/区域定义；`mod.rs` 状态机（10 个电子的相位、抽样、残影、暂停/重启）、动作、读数；`scene.rs` 主场景（几何、动态电子、标签、图例）。接入 `lib.rs` / `home.rs` / `simulation.rs` / README。

**Tech Stack:** Rust workspace（sci-core / sci-sims / sci-app），egui headless 测试。

**Spec:** `docs/superpowers/specs/2027-01-02-water-molecule-design.md`

## Global Constraints

- 颜色钉死：H 电子白 `(255,255,255)`；O 内层黄 `(250,204,21)`；O 成键红 `(239,68,68)`；孤对蓝 `(59,130,246)`、绿 `(34,197,94)`、灰 `(156,163,175)`、紫 `(168,85,247)`。
- 10 个电子：H 2 白、O 内层 2 黄、O 成键 2 红、孤对 4（蓝/绿/灰/紫各 1）。
- 速度滑块 id `appear_rate`，标签「电子出现速度 (appear speed)」，0.4–120 次/秒，默认 0.8，步长 0.1，单位「次/秒」。
- 残影：每电子上限 48、总上限 480；寿命 `period.max(min(rate/120×3.0, 48/rate))`；残影峰值透明度 0.55。
- 键角 104.5°，O–H 键长 3.4；O 核橙 `(249,115,22)` 半径 0.62，H 核灰蓝 `(100,116,139)` 半径 0.38。
- 库代码非测试部分禁用 unwrap/expect/panic；`cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace` 全绿。

## Review Focus

- 速度从 0.8 突然拉到 120：相位错开的 10 个电子不能同时卡住或漏抽样（guard 64 后取模，残影平滑衰减不突兀弹出）。
- 暂停后 speed 改变或 step：暂停期间时钟/残影/点都不动；继续后按新速度运行。
- 重新开始：清空残影并恢复运行（即使暂停中也恢复）。
- 非有限时间/dt：step(NaN)、step(-1)、重置后状态有限，场景全有限。
- 图例/标签与电子颜色一致：图例色球不参与电子位置测试（按 x 位置/颜色区分）。

---

### Task 1：区域云 + 模型（cloud.rs / mod.rs）

**Files:**
- Create: `crates/sci-sims/src/water_molecule/cloud.rs`
- Create: `crates/sci-sims/src/water_molecule/mod.rs`
- Modify: `crates/sci-sims/src/lib.rs`（`pub mod water_molecule;`）

**Interfaces:**
- `cloud.rs`:
  - `pub(crate) const REGION_POINTS: usize = 200;`
  - `pub(crate) const COLOR_ELECTRON_H/INNER/BOND/BLUE/GREEN/GRAY/PURPLE: Rgba`
  - `pub(crate) const H_POSITIONS: [Vec3; 2]`（±2.688,0,2.081）、`LONE_PAIR_CENTERS: [Vec3; 2]`（0,±2.265,-1.470）
  - `pub(crate) struct RegionCloud { pub(crate) points: Vec<Vec3> }` / `pub(crate) fn build_region_clouds() -> [Vec<Vec3>; 7]`（顺序：h1,h2,red1,red2,inner,lobe1,lobe2）
  - `pub(crate) fn electron_colors() -> [Rgba; 10]`（顺序：H1,H2 白；红1,红2；黄,黄；蓝,绿；灰,紫）
  - `pub(crate) const ELECTRON_CLOUD: [usize; 10] = [0,1,2,3,4,4,5,5,6,6];`
- `mod.rs`:
  - `pub fn descriptor() -> SimDescriptor`；`id="water_molecule"`, `subject=Subject::Chemistry`, `branch="分子结构 (Molecular Structure)"`
  - `pub struct WaterMoleculeSim`（`new()`, `reset(seed)`, `step(dt)`, `output()`, `actions()`, `trigger_action`, `active_actions`, `initial_view`）
  - `pub(crate) struct DynamicElectron { pub(crate) cloud: usize, pub(crate) color: Rgba, pub(crate) sample_time: f64, pub(crate) born_at: f64, pub(crate) point_index: usize, pub(crate) ghosts: VecDeque<SampleGhost> }`
  - `pub(crate) struct SampleGhost { pub(crate) point: Vec3, pub(crate) born_at: f64 }`
  - `pub(crate) fn ghost_lifetime(rate: f64) -> f64`
  - `pub(crate) fn appear_rate(&self) -> f64`; `sample_period`; `sampled_visuals() -> impl Iterator<Item=(Vec3, f32, Rgba)>`; `afterimages() -> impl Iterator<Item=(Vec3, f32, Rgba)>`
  - `pub(crate) fn electron_cloud(electron_index: usize) -> &[Vec3]`

- [ ] **Step 1: 写失败测试**

`cargo test -p sci-sims water_molecule` 失败（模块不存在）。测试钉死：元数据/初始视角；5 条读数默认文案；1 个参数规格；2 个动作（pause 双标签、restart）；pause 冻结时钟/残影/点且读数变暂停、active_actions=["pause"]；restart 清残影并恢复运行；reset/未知动作/非有限 dt；7 朵云各 200 点有限确定；颜色数组与 10 电子映射；ghost_lifetime 0.8→1.25、2→0.5、30→0.75、60→0.8、120→0.4；默认速度残影不积累；120 次/秒 60 步后每电子残影 > 20 且总 ≤ 480、全部来自各自云、透明度 ≤ 0.55；同种子确定性；暂停不动；重启清空；NaN 安全。

- [ ] **Step 2: 实现 cloud.rs / mod.rs**

抽样：内层云用 1s 径向拒绝抽样（cutoff 5.5，显示半径 1.15）；其余椭球在单位球均匀采样后按（沿轴, 垂直, 垂直）缩放并平移。动态逻辑见 spec。初始相位用 `SimRng` 均匀取 `[0, period)`。`step` 中 `if self.paused { return; }`；残影队列每电子 trim。`output()` 组装 5 条读数 + `scene::add_molecule_scene`（Task 2 前先返回空场景占位，或 Task 1 与 Task 2 连续完成）。

- [ ] **Step 3: 验证 + 提交**

Run: `cargo test -p sci-sims water_molecule` → PASS。
Commit：`water_molecule: electron regions and dynamic sampling model`。

### Task 2：主场景（scene.rs）

**Files:**
- Create: `crates/sci-sims/src/water_molecule/scene.rs`
- Modify: `crates/sci-sims/src/water_molecule/mod.rs`（`mod scene;` + output 调用）

**Interfaces:**
- `scene.rs`: `pub(crate) fn add_molecule_scene(sim: &WaterMoleculeSim, scene: &mut Scene3D)`；
  - 常量 `BOND_LENGTH`, `HOH_ANGLE_DEG=104.5`, `COLOR_O_NUCLEUS`, `COLOR_H_NUCLEUS`, `COLOR_BOND`, `COLOR_ARC`, `TITLE`, `SUBTITLE`, `LEGEND_TITLE`, 图例行文案；
  - `pub(crate) fn push_electron(scene, center: Vec3, local: Vec3, color: Rgba, envelope: f32)`（亮核 0.16 + 光晕 0.36）。

- [ ] **Step 1: 写失败测试**

scene.rs 测试钉死：O 核位置/半径/颜色；两个 H 核位置满足键长 3.4、键角 104.5°；2 条 O–H 键线；键角弧 ≥ 12 段；标签含标题、副标题、`O 氧 (oxygen)`、2 个 `H 氢 (hydrogen)`、`键角 104.5°`、图例标题与 5 行；图例 8 个色球（白/黄/红/蓝/绿/灰/紫）位于分子右侧且颜色与电子色一致；默认帧有 7 种颜色电子亮点；120 次/秒 60 步后各色残影大量出现（白/黄/红/蓝/绿/灰/紫核心均 > 10）且全部落在对应区域云内；暂停后场景不变；重启清残影；全状态有限/NaN 安全。

- [ ] **Step 2: 实现 scene.rs**

静态几何/弧/标签/图例 + 动态电子（当前 `sampled_visuals()` 与 `afterimages()`）。图例色球放在 x≥7.0 的右侧列，避免与分子/电子混淆。

- [ ] **Step 3: 验证 + 提交**

Run: `cargo test -p sci-sims water_molecule` → PASS。
Commit：`water_molecule: molecule scene with labeled atoms, bond angle and legend`。

### Task 3：平台接入 + 文档

**Files:**
- Modify: `crates/sci-sims/src/lib.rs`（catalog 加 `water_molecule::descriptor()` 于 `water_filter::descriptor()` 后）
- Modify: `crates/sci-app/src/home.rs`（化学合并组 ids 加 `"water_molecule"`）
- Modify: `crates/sci-app/src/simulation.rs`（新增 headless 测试）
- Modify: `README.md`（33→34、第 34 条、运行/架构树、科学依据、测试覆盖、计数）

- [ ] **Step 1: 接 catalog / home 测试**
- [ ] **Step 2: 写 headless 测试 `water_molecule_screen_renders_headlessly_through_dynamics`**：默认打开 → 读数/按钮/滑块存在 → 120 次/秒跑帧 → 场景含 7 种电子色 → 暂停读数与画面冻结 → 重新开始恢复。
- [ ] **Step 3: README 更新**
- [ ] **Step 4: 全量验证 + 提交 + push**

Run: `cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace` → 全绿（34 个模拟）。
Commit：`water_molecule: register simulation, headless test and README` + push。
