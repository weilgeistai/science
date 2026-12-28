# 科学模拟平台（框架 + 水的三态 3D 模拟）实施计划

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 用 Rust 搭起可复用的科学模拟平台（模型契约 + 自研 egui 绘图层 + 应用外壳），并实现首个 3D 模拟：烧杯中 200 个水分子的冰→水→汽→水→冰循环。

**Architecture:** 方案 A「数据契约分离」。`sci-core` 定义对象安全的 `Simulation` trait、自动参数 `ParamSet`、纯数据输出 `SimOutput { Scene3D, Chart, Readouts }`、固定步长 `SimRunner`；`sci-viz` 只消费 `SimOutput`（3D 透视投影 + `egui::Painter` 绘制、2D 图表、自动控件）；`sci-sims::water` 由能量型热力学层 + 冰 Ih 晶格 + 分子运动层组成，不依赖 egui；`sci-app` 只做组装与布局。

**Tech Stack:** Rust 1.100（edition 2024）、eframe/egui 0.38（glow 后端）、rand 0.9（SmallRng）、thiserror 2；内置 OFL 字体 ZCOOL KuaiLe。

**Spec:** `docs/superpowers/specs/2026-12-19-science-platform-design.md`

## Global Constraints

- 依赖仅限：`eframe`、`egui`、`rand`（`small_rng`）、`thiserror`；禁止物理/数学/图表库。
- `unsafe_code = "forbid"`；`clippy::all` deny；库代码非测试部分禁止 `unwrap/expect/panic!/todo!/unimplemented!`。
- 模型 crate 不依赖 egui；viz 不认识任何具体模拟；依赖方向 `core ← sims / viz`，`app` 依赖三者。
- 世界坐标：z 轴向上，单位 Å；容器内半径 9.5 Å，高 72 Å，分子中心约束半径 8.2 Å。
- 热力学常数（1 atm）：冰比热 2.09、水 4.18、蒸汽 2.01 J/(g·K)；熔化热 333.5、汽化热 2256 J/g；熔点 0°C、沸点 100°C；参考点 −20°C 冰 Q=0；加热功率 52 J/(g·s) × heat∈[−1,1]。
- 分子数 200；原子球 600（O 红 0.50 Å，H 蓝 0.30 Å）；O–H 键长 0.9584 Å，键角 104.5°；冰 Ih a=4.52 Å、c=7.36 Å。
- 模拟固定步长 `FIXED_DT = 1/120 s`；速度钳制 [0.25, 4.0]；单帧 `wall_dt` 上限 0.1 s、最多 32 步。
- 界面中文；初始化默认 −15°C 冰、200 个固态分子、heat 默认 0.0。
- 项目目录不是 git 仓库：不执行 git init / commit；每完成一个任务以 `cargo fmt/clippy/test` 验证。

## Review Focus

1. **非有限值输入**（滑块写入 NaN/Inf、`wall_dt` 非有限、相机拖拽/滚轮非有限、直接调用 `step` 传 0/NaN）：应被拒绝或忽略，不污染状态、不 panic。
2. **退化绘图数据**（空场景、空图表/单点/零跨度/NaN 点、零尺寸画布、相机后方的点）：应安全渲染或跳过，不 panic。
3. **能量钳制与相变边界**（heat 长时间 ±1、Q 顶到 0 或 Q_MAX、加热中途反向冷却）：相分数、整数分子计数、晶格位点占用始终一致，无越界索引。
4. **长时间粒子稳定性**（3 万步以上走完整循环）：无 NaN、分子中心不出容器、同一晶格位点不被两个固态分子占用、不卡在错误相态。
5. **极端视图与窗口**（窗口极小、双击/缩放极值、相机穿入球体）：绘制不 panic。

---

### Task 1: Workspace 与 lint 骨架

**Files:**
- Create: `Cargo.toml`（workspace + workspace.dependencies + workspace.lints）
- Create: `crates/sci-core/Cargo.toml`、`crates/sci-viz/Cargo.toml`、`crates/sci-sims/Cargo.toml`、`crates/sci-app/Cargo.toml`
- Create: 各 crate 最小 `src/lib.rs` / `src/main.rs`

**Interfaces:**
- Produces: 四个 crate 名 `sci-core`、`sci-viz`、`sci-sims`、`sci-app`；workspace edition 2024。

- [ ] 写 workspace 配置与空 crate，运行 `cargo check --workspace` 通过
- [ ] 写 `.gitignore`（`/target`）
- [ ] 验证：`cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`

### Task 2: `sci-core` 基础类型、参数、数据契约、运行器

**Files:**
- Create: `crates/sci-core/src/lib.rs`、`geom.rs`、`color.rs`、`error.rs`、`params.rs`、`output.rs`、`sim.rs`、`rng.rs`、`runner.rs`

**Interfaces:**
- Produces:
  - `Vec3 { x, y, z: f32 }`，`new/zero/dot/cross/length/length_squared/normalized_or/is_finite` + `Add/Sub/Neg/Mul<f32>`
  - `Rgba { r, g, b, a: u8 }`，`const fn rgb/rgba`
  - `SimError { UnknownParam(String), NonFiniteValue { id: String, value: f64 }, InvalidParamSpec { id: String, reason: String } }`
  - `ParamSpec { id, label, description, min, max, default, step, unit }`，`validate()`
  - `ParamSet::new(Vec<ParamSpec>) -> Result<Self, SimError>`、`specs()->&[ParamSpec]`、`get(&str)->Option<f64>`、`set(&str, f64)->Result<f64, SimError>`、`reset_to_defaults()`
  - `SimMetadata { id, title, category, summary, hint: &'static str }`
  - `Sphere { center, radius, color }`、`Line { from, to, color, width, dashed }`、`Scene3D { spheres, lines }`
  - `Series { name, color, points: Vec<[f64;2]> }`、`ReferenceLine { y, label, color }`、`Chart { title, x_label, y_label, series, reference_lines, y_range: Option<(f64,f64)> }`、`Readout { label, value }`
  - `SimOutput { scene, chart: Option<Chart>, readouts: Vec<Readout> }`
  - `trait Simulation { metadata, param_set, param_set_mut, reset(u64), step(f64), output() -> SimOutput }`
  - `SimRng::from_seed(u64)`，`unit()->f64`、`unit_f32()->f32`、`signed()->f32`、`range(lo,hi)->f64`、`unit_vec3()->Vec3`、`gaussian()->f32`
  - `SimRunner::new(Box<dyn Simulation>, seed)`、`sim()/sim_mut()`、`is_paused()/toggle_paused()/set_paused(bool)`、`speed()/set_speed(f64)`、`sim_time()`、`advance(wall_dt)->usize`、`step_once()`、`reset()`
  - 常量 `FIXED_DT=1/120`、`MAX_STEPS_PER_FRAME=32`、`MAX_FRAME_DT=0.1`、`MIN_SPEED=0.25`、`MAX_SPEED=4.0`

- [ ] 测试（TDD，先失败后通过）：
  - `ParamSet`：非法 spec（min>=max、default 越界、step<=0、NaN）返回 `InvalidParamSpec`；`set` 越界钳制、NaN/Inf 返回 `NonFiniteValue`、未知 id 返回 `UnknownParam`；`reset_to_defaults`
  - `Vec3`：点积/叉积/长度/`normalized_or` 零向量回退/`is_finite`
  - `SimRng`：同种子序列一致、不同种子不同；`range` 在界内且 lo>=hi 时回退 lo；`gaussian` 有限
  - `SimRunner`：用测试替身 `StubSim`（记录 step 次数）；`advance(0.05)` 在 1× 下执行 6 步（0.05×120=6，余 0）；速度 2× 翻倍；暂停 0 步；`wall_dt` NaN/Inf/负数 0 步；`advance(10.0)` 最多 32 步并丢弃积压（再 `advance(0.0)` 仍 0 步）；`step_once` 恰好 1 步且推进 `sim_time`；`reset` 调用 `sim.reset(同 seed)` 且清零时间；`set_speed` 钳制与非有限忽略
- [ ] 验证：`cargo test -p sci-core`、`cargo clippy -p sci-core --all-targets -- -D warnings`

### Task 3: `sci-viz` 相机、3D 渲染、图表、自动控件

**Files:**
- Create: `crates/sci-viz/src/lib.rs`、`theme.rs`、`camera.rs`、`scene.rs`、`chart.rs`、`scene_view.rs`、`chart_view.rs`、`panel.rs`

**Interfaces:**
- Produces:
  - `Camera3D { target: Vec3, yaw: f32, pitch: f32, distance: f32, fov_y: f32, min_distance: f32, max_distance: f32 }`，`Default`（target (0,0,32)、distance 130、fov 45°）、`project(Vec3, Rect) -> Option<Projected { pos: Pos2, depth: f32, pixels_per_world: f32 }>`、`orbit(f32,f32)`、`zoom(f32)`、`reset(&mut self)`
  - `scene::draw_scene(&Painter, Rect, &Scene3D, &Camera3D)`
  - `chart::draw_chart(&Painter, Rect, &Chart)`、`chart::nice_ticks(min, max, target) -> Vec<f64>`
  - `Scene3DView { camera: Camera3D }::show(&mut self, &mut Ui, &Scene3D)`（中央画布自适应，拖拽旋转/滚轮缩放/双击复位，角标提示）
  - `ChartView::show(&mut egui::Ui, &Chart, height: f32)`
  - `ParamPanel::show(&mut Ui, &mut ParamSet) -> bool`
  - `ReadoutStrip::show(&mut Ui, &[Readout])`
  - `TransportBar::show(&mut Ui, paused: bool, speed: &mut f64, sim_time: f64) -> TransportAction`，`enum TransportAction { None, TogglePause, StepOnce, Reset }`

- [ ] 测试：
  - 相机：target 投影到视口中心；更近的点 `pixels_per_world` 更大；相机后方点 `None`；`project` 对 NaN/零尺寸 rect `None`；`orbit` 俯仰钳制 ±80°、NaN 忽略；`zoom` 距离钳制、NaN 忽略
  - 刻度：`nice_ticks(0,100,5)` 步长 20（含 0 与 100）；`nice_ticks(-30,150,6)` 全在界内且等步长；非有限/反转范围返回空
  - 绘图不 panic（用 `egui::Context::run` 无头调用）：空场景、含 NaN/负半径/零长度线段的场景、空图表、单点、零跨度、NaN 点、零尺寸 rect
  - 深度排序：远球先于近球
- [ ] 验证：`cargo test -p sci-viz`、`cargo clippy -p sci-viz --all-targets -- -D warnings`

### Task 4: `sci-sims::water` 热力学层

**Files:**
- Create: `crates/sci-sims/src/lib.rs`、`water/mod.rs`、`water/thermo.rs`

**Interfaces:**
- Produces（`water::thermo`）：
  - 常量 `NUM_MOLECULES=200`、`T_MIN_C=-20`、`T_MAX_C=140`、`T_INITIAL_C=-15`、`MELT_C=0`、`BOIL_C=100`、`C_ICE=2.09`、`C_WATER=4.18`、`C_STEAM=2.01`、`L_FUSION=333.5`、`L_VAPOR=2256`、`HEAT_POWER=52`、`Q_ICE_WARM=41.8`、`Q_MELT_END=375.3`、`Q_WATER_WARM_END=793.3`、`Q_BOIL_END=3049.3`、`Q_MAX=3129.7`
  - `ThermoState { q, temperature_c, solid_fraction, liquid_fraction, gas_fraction }::from_q(f64)`、`q_initial()->f64`（10.45）、`counts(usize)->PhaseCounts { solid, liquid, gas }`、`stage()->PhaseStage { SolidIce, Melting, LiquidWater, Boiling, Steam }`
  - `advance_q(q: f64, heat: f64, dt: f64) -> f64`

- [ ] 测试：
  - 边界值：Q=0→−20°C；41.8→0°C 全固；208.55→0°C 固液各半；375.3→0°C 全液；584.3→50°C；793.3→100°C 全液；1921.3→100°C 气液各半；3049.3→100°C 全气；3129.7→140°C
  - Q 扫描 2000 点：温度单调不减、三分数∈[0,1] 且和为 1；Q 越界/NaN 被钳制
  - 计数：任意状态 200 总数且 `solid+gas<=200`；全固/全液/全气边界
  - `advance_q`：heat=1 满加热总时长 ≈ Q_MAX/52 ≈ 60.19 s；heat=−1 可回到 q_initial；heat=0 不变；非有限 heat/dt 安全
- [ ] 验证：`cargo test -p sci-sims thermo`、clippy

### Task 5: `sci-sims::water` 冰 Ih 晶格

**Files:**
- Create: `crates/sci-sims/src/water/lattice.rs`

**Interfaces:**
- Produces：
  - 常量 `BEAKER_RADIUS=9.5`、`BEAKER_HEIGHT=72.0`、`MOLECULE_RADIUS_LIMIT=8.2`、`BASE_Z=0.8`、`LID_Z=71.0`、`ICE_A=4.52`、`ICE_C=7.36`、`O_H_LENGTH=0.9584`、`HOH_ANGLE_DEG=104.5`
  - `LatticeSite { position: Vec3, directions: [Vec3; 4] }`
  - `ice_lattice_sites() -> Vec<LatticeSite>`（恰好 200 个，按 z 升序，最低点 z=BASE_Z，水平半径 ≤ 8.0，每个 site 有 4 个单位四面体方向）
  - `neighbor_pairs() -> Vec<(usize, usize)>`（晶格 O–O 距离在 2.4–3.1 Å 的位点对，用于氢键虚线）
  - `site_orientation(site: &LatticeSite, choose: [usize; 2]) -> [Vec3; 2]`（按 104.5° 夹角、沿所选两个四面体方向的平分面生成两个 H 方向单位向量）

- [ ] 测试：
  - 长度恰 200；全部在半径 8.0 内、z∈[0.8, ~34]；z 升序；任意两 site 距离 > 2.0 Å
  - 每个 site 的 4 个方向单位长度且两两夹角 ≈109.47°（±1°）；最近邻 O–O 距离 ≈ 2.77 Å（±0.1）
  - 六方对称检查：投影到 xy 平面最近邻数为 3 左右/配位数正确（用 3D 配位数 = 4 检查）；`neighbor_pairs` 非空且索引不重复
  - `site_orientation` 两向量夹角 ≈104.5°（±0.5°），长度 1
- [ ] 验证：`cargo test -p sci-sims lattice`

### Task 6: `sci-sims::water` 分子运动层、相变与输出

**Files:**
- Create: `crates/sci-sims/src/water/sim.rs`、`crates/sci-sims/src/water/mod.rs`（导出 `WaterSim`、`descriptor()`）、`crates/sci-sims/src/lib.rs`（`catalog() -> Vec<SimDescriptor>`）

**Interfaces:**
- Produces：
  - `SimDescriptor { id, title, category, summary, factory: fn() -> Box<dyn Simulation> }`、`catalog()`
  - `WaterSim` 实现 `Simulation`；`WaterSim::new()`；id `"water"`；唯一参数 `heat`（label `"加热 / 冷却"`，[−1,1]，步长 0.05，默认 0）
  - 内部常量与模型见设计文档 §8.3–8.6（固态弹簧+噪声、液态重力+软核排斥/弱吸引+朗之万恒温、气态弹道+弹性壁碰撞；相变由目标计数驱动：熔化选最高 z 固态分子、凝固选离最低空位最近的液态分子、沸腾选最高 z 液态分子、凝结选最低 z 气态分子；每步最多 8 次相变）
  - 输出：600 球 + 共价键线 + 固态氢键虚线 + 烧杯线框；温度历史的 `Chart`（参考线 0/100，y_range (−30,150)，0.1 s 采样，最多 1800 点）；4 个 `Readout`（温度/状态/分子数/热源）

- [ ] 测试：
  - 初始：200 固态、600 球；温度 −15°C；所有分子有唯一 site；readouts 含 "固态"；图表 1 个点
  - 加热 8 s：经过熔化平台（0°C 期间多步 T=0）并全部变液态；相态计数与 `ThermoState::counts` 一致
  - 完整循环（heat=+1 至 70 s → 全气；heat=−1 至 140 s → 全固）：中途经历沸腾（T=100 且气态增加）与凝结；结束时 200 固态、site 唯一、分子在 site 附近（<1.5 Å，静置 5 s 后）；所有分子中心在容器内、数值有限
  - 反向/边界：Q 顶满继续加热、Q 归零继续冷却均不 panic；heat 中途反向正常工作
  - 确定性：同 seed 同输入 600 步后分子位置速度完全一致；不同 seed 不同
  - 随机扰动稳定性：以固定 seed 随机切换 heat 跑 30 000 步无 NaN、不出容器、无重复 site
  - 性能冒烟：1000 步耗时在合理范围（不设硬阈值，记录即可）
- [ ] 验证：`cargo test -p sci-sims`、clippy

### Task 7: `sci-app` 应用外壳与冒烟测试

**Files:**
- Create: `crates/sci-app/src/main.rs`、`crates/sci-app/src/app.rs`
- 已有：`crates/sci-app/assets/fonts/ZCOOLKuaiLe-Regular.ttf`、`OFL.txt`

**Interfaces:**
- Produces：`ScienceApp` 实现 `eframe::App`；`install_fonts(&egui::Context)`；每帧 `runner.advance` → `SimOutput` → 顶栏/左侧面板（提示+自动参数面板+读数+简化说明）/中央 3D 画布/底部（控制条+温度图表）；错误目录显示中文提示；冒烟测试构造目录第一个模拟并推进 300 帧不 panic，输出非空。

- [ ] 验证：`cargo fmt --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo test --workspace`、`cargo build -p sci-app`
- [ ] 手工运行 `cargo run -p sci-app` 检查窗口、中文字体、3D 画面与全循环

---

### Task 8（追加迭代，已完成）：直接操作、绝对零度、宽烧杯与视觉增强

- **烧杯倾斜**：`Simulation` 增加可选钩子 `drag` / `reset_interaction`；`Scene3DView` 返回
  `SceneInput { drag, orbit, zoom, reset }`，左键拖拽倾斜烧杯（水平投影相机轴，无角度上限，可完全倒置），
  Shift/右键/中键拖拽旋转视角，双击复位；重力在烧杯局部坐标中作用，固态锚定不流动、液态流向低处
  （倒置时落到杯盖）；渲染围绕枢轴旋转。
- **绝对零度**：`T_MIN_C = -273.15`，Q 分段边界更新（570.8835 / 904.3835 / 1322.3835 / 3578.3835 /
  3658.7835），图表 Y 范围 (-290, 150) 并新增绝对零度参考线；到 0 K 时读数 "-273.15 °C"、状态
  "绝对零度（冰）"，分子振动/速度降至 0。
- **更宽的烧杯 + 更多分子**：内半径 27 Å、1600 个分子、晶格位点半径 ≤ 24.5 Å；分子间作用改用
  均匀空间网格（边长 = R_ATTR）从 O(N²) 降到近似 O(N)；冻结选位改为离液态分子质心最近的空位点。
- **结冰表现**：移除主画布粗晶体连线（`overlay_lines` 方案已回退）；新冻结分子短暂放大回落；
  新增 `InsetScene` / `InsetView`，右上角小窗展示最小冰 Ih 晶体团簇（约 29 分子，六元环，自转），
  仅在有冰/结冰时显示。
- **热源视觉**：只用线段（不增加球体）。`heat > 0.02` 时杯底绘制橙/黄火焰轮廓；
  `heat < -0.02` 时绘制蓝色向上箭头；随模拟时间动画并随烧杯倾斜。
- **验证**：`cargo fmt --check`、`cargo clippy --workspace --all-targets -- -D warnings` 通过；
  `cargo test --workspace` 共 53 个测试通过；重新截取冰/熔化火焰/冷风箭头/沸腾/倒置画面核对。
- **小窗交互（追加）**：晶体示范窗缩小约 1/3、自动取景紧贴包围球（4% 边距）、移除模型端自转；`InsetView` 改为前台 `Area` 交互控件，支持小窗内拖拽旋转/滚轮缩放/双击复位且不影响主画布；测试增至 56 个。

---

### Task 9（追加，已完成）：主菜单、学科分类与元数据升级

- `sci-core`：新增 `Subject` 枚举（数学/物理/化学/生物/经济/太空，`key()`/`label()`/`ALL`）；
  `SimMetadata` 用 `subject + tags` 取代自由字符串 `category`。
- `sci-sims`：`SimDescriptor { metadata: SimMetadata, factory }`，主菜单无需实例化即可显示；
  水的元数据 `subject = Physics`、`tags = ["化学", "物态变化"]`；目录测试保证工厂元数据一致。
- `sci-app`：拆分为 `app.rs`（`Screen::Home / Screen::Simulation(SimSession)`、屏幕切换与 dt 处理）、
  `home.rs`（按学科分区 + 顶部筛选标签 + 可点击卡片 + 空状态）、`simulation.rs`（原模拟界面 + 顶栏"返回目录"
  与"物理 · 化学 · 物态变化"副标题）；`sci-viz::theme` 增加共享 `BODY_TEXT`。
- 测试增至 61 个（sci-core 12、sci-viz 16、sci-sims 26、sci-app 7），含卡片点击的指针事件模拟与主菜单筛选渲染；
  截图核对主菜单与模拟页；README / 设计文档同步。

---

### Task 10（追加，已完成）：第二个模拟「油水不溶与盐的溶解」

- `sci-core`：`Simulation` 增加可选动作接口 `actions()/trigger_action(id)`、`ActionSpec`、`SimError::UnknownAction`；
  `SimMetadata` 增加 `note`（教学说明，取代 UI 写死的简化说明）与 `canvas_hint`（画布底部控制提示）。
- `sci-viz`：新增动作按钮条 `ActionBar`；`draw_scene_with_hint` / `Scene3DView::show(..., hint)` 支持按模拟显示画布提示。
- `sci-sims::mixtures`：新模块 `oil.rs`（220 水 + 56 油链，两相排斥/内聚/浮力/乳化与再分层）、
  `salt.rs`（220 水 + 27 离子 NaCl 晶体，离子–偶极吸引/水合屏蔽/水合层排斥/自动溶解）、
  `sim.rs`（双瓶协调、`shake` 动作、进度图表与 4 个读数、元数据与测试）；注册进 `catalog()`，主菜单自动出现"化学"分区。
- 测试增至 69 个（sci-core 13、sci-viz 16、sci-sims 32、sci-app 8）；截取主菜单、双瓶初始/摇匀/静置画面核对；
  README / 设计文档同步。
- **追加打磨**：Na+ 改为亮黄色（原紫色与水分子红/蓝难分辨），并按真实离子半径比例显示大小（Na⁺ 0.92 Å vs Cl⁻ 1.62 Å ≈ 102/181 pm，Na⁺ 明显更小）；新增 `Scene3D.labels` 文字标签原语（渲染器深度排序绘制，始终面向观察者），每个离子球叠加 "+"/"-" 电荷标记；靠近离子的水分子按最近离子取向（O 朝向 Na⁺、H 朝向 Cl⁻）；测试增至 70 个（sci-app 8、sci-core 13、sci-sims 33、sci-viz 16）。
- **加盐与裂解（追加）**：右瓶初始只有水；新增「加盐」动作，从瓶口上方投放完整的 3×3×3 NaCl 晶体（空气段刚体下落，落水后参与相互作用并逐渐裂解为 Na+ / Cl-）；离子新增永久 `dissolved` 标记使溶解进度单调；摇晃时削弱晶格吸引加速溶解；状态读数增加"还没有加盐 / 盐正落入水中"；测试更新为 71 个（sci-sims 34）。

---

### Task 11（追加，已完成）：第三个模拟「交流电与直流电」与按模拟初始视角

- `sci-core`：新增 `CameraPreset { yaw, pitch, distance, target }` 与 `Simulation::initial_view() -> Option<CameraPreset>`
  （默认 `None` 使用平台默认 3/4 视角）。
- `sci-viz`：`Camera3D::from_preset`（非有限字段回退、俯仰钳制）；`Scene3DView` 增加 `reset_camera` 与
  `set_reset_camera`，双击恢复到预设相机；修复图表小数步长刻度标签把每个刻度与第 2 个刻度求差导致
  `0.0, 0, 1.0, 2, 2, 2` 的缺陷（改为统一用相邻刻度间距格式化），补 `fractional_tick_labels_keep_one_decimal` 测试。
- `sci-app`：`SimSession::new` 应用 `runner.sim().initial_view()` 预设；新增交直流页面无头渲染测试。
- `sci-sims::circuits`：圆角矩形双回路（金属原子导线、36 电子/回路、红箭头约定电流、交流正弦源与直流电池、
  灯泡亮度 ∝ 电流²、电压曲线与 5 个读数）；默认正面视角预设；默认换向间隔 5 s（0.1 Hz）；两个开关动作
  「切换交流开关」「切换直流开关」（右侧缺口 + 触点 + 铰链刀片，断开时断路、灯灭、箭头消失、电子停止）；
  电子缩小为半径 0.42、横向偏移 0.66 使导线截面能并排通过 2 个电子；注册进 `catalog()`，主菜单物理分区新增卡片。
- 文档：README 增加第三个模拟的截图（正面峰值、断开开关、负半周）、操作说明与科学依据；设计文档增加 9B 节与
  契约/相机/测试表更新；截图 `docs/images/screenshot-circuits-ac-peak.png`、`-switch-open.png`、`-ac-negative.png`。
- 测试增至 81 个（sci-core 13、sci-viz 18、sci-sims 41、sci-app 9）。

---

### Task 12（追加，已完成）：第四个模拟「串联与并联」

- `sci-sims::circuits::compare`：新模块 `SeriesParallelSim`，物理模型为 4 V 电池 + 两个 4 Ω 相同灯泡：
  串联 0.5 A / 每盏 25% 亮度；并联支路 1.0 A / 100%、干路 2.0 A，电子流量比 4 : 1。
  采用等密度（间距 ~2.9 Å）电子传送带模型，电子漂移速度 ∝ 电流（串联 1.4、支路 2.8、干路 5.6 Å/s），
  并联电路拆成 4 条电子路径（两侧干路 + 顶部支路 + 中间支路）并在节点汇合/分叉；红箭头方向与电子相反、
  大小/透明度随电流变化；三条电流曲线的图表与 5 个读数；默认正面视角；注册进 `catalog()`，主菜单物理分区新增卡片。
- `sci-app`：主菜单测试物理条目数更新为 3 并包含 `series_parallel`；新增串联并联页面无头渲染测试（验证正面相机预设）。
- 文档：README 增加第四个模拟说明、截图与科学依据；主菜单截图更新为 4 个模拟；设计文档增加 9C 节与测试表；
  新增截图 `docs/images/screenshot-series-parallel.png`，更新 `docs/images/screenshot-home.png`。
- 测试增至 87 个（sci-core 13、sci-viz 18、sci-sims 46、sci-app 10）。

---

### Task 13（追加，已完成）：主菜单按学科分支细分

- `sci-core`：`SimMetadata` 增加 `branch: &'static str`（学科分支，如"电学""热学""光学"）；空字符串回退为只显示学科名。
- 各模拟元数据：水 → 物理 / 热学（标签「物态变化 · 化学」）；交直流与串联并联 → 物理 / 电学（标签「交流电 · 直流电」「串联 · 并联」）；
  油水与盐 → 化学 / 溶液（标签「分子 · 溶解」）。
- `sci-app`：`home.rs` 改为 `branch_groups_for_subject` + `section_heading`，同一学科内按分支首次出现顺序分组，
  小分区标题如「物理 · 电学」「物理 · 热学」「化学 · 溶液」；模拟页副标题加入分支。
- 文档与截图：README、设计文档更新元数据字段与分区说明；重新截取主菜单 `docs/images/screenshot-home.png`。
- 测试仍为 87 个（修改主菜单分组测试，覆盖分支顺序与小分区标题、元数据 branch 非空）。

---

### Task 14（追加，已完成）：第五个模拟「变压器与高压输电」

- `sci-sims::circuits::transformer`：新模块 `TransformerSim`。同一 22 kW、0.8 Ω 输电线对比：
  上排 220 V 直达（100 A、线损 8.0 kW/36%、负载 140 V、灯亮度 40%、导线中段红热+热浪）；
  下排 220 V → 升压 1:50 到 11 kV（2 A、线损 3.2 W、几乎不发热）→ 降压 50:1 → 负载约 220 V、灯亮度 100%。
  绘制灰色闭合铁芯 + 铜色椭圆环线圈（4 圈/10 圈示意），三条独立导电回路 + 发电机侧共四条回路用等密度电子
  （间距 2.9 Å）传送带式流动，速度按 `(I/2A)^0.6` 视觉压缩体现电流差别；7 个读数（含电子密度、电子流速、
  低压/高压线损、灯亮度、匝数比）；损耗百分比曲线图表；默认正面视角；注册进 `catalog()`，物理·电学分区新增卡片。
- `sci-app`：主菜单测试物理·电学分支更新为 3 个模拟；新增变压器页面无头渲染测试（验证正面相机预设）。
- 文档与截图：README 增加第五个模拟的说明、截图、操作说明与科学依据；主菜单截图更新为 5 个模拟；
  设计文档增加 9D 节与测试表；新增 `docs/images/screenshot-transformer.png`，更新 `docs/images/screenshot-home.png`。
- 测试增至 93 个（sci-core 13、sci-viz 18、sci-sims 51、sci-app 11）。

---

### Task 15（追加，已完成）：水模拟的分子速率分布统计图与热力学统计

- `sci-core`：输出契约新增 `Histogram { title, x_label, y_label, color, bins: Vec<HistogramBin { lo, hi, value }>, curves: Vec<Series>, x_range, y_range }`，
  `SimOutput` 新增 `histogram: Option<Histogram>`（其他模拟填 `None`）。
- `sci-viz`：新增 `histogram.rs`（`draw_histogram` + `HistogramView`），柱状图 + 叠加曲线 + 刻度/坐标轴/裁剪，
  空/NaN/零跨度安全；复用图表的 `nice_ticks` 与 `format_tick`（改为 `pub(crate)`）；2 个直方图测试。
- `sci-app`：底部面板在模拟同时提供 `chart` 与 `histogram` 时左右并排显示（水模拟），单独图表保持原布局。
- `sci-sims::water`：速度模型改为统一热速度尺度 `σ(T) = 8.0·√(T/373.15) Å/s`（所有相相同）；
  凝固/熔化/沸腾/凝结/初始化均从 MB 高斯分量采样；液态/气态用精确 Ornstein–Uhlenbeck 离散恒温，
  液态壁面改弹性反射；固态 ω = 67.2 /s 使速度标准差匹配 σ(T) 且位移振幅保持约 0.18 Å；
  输出新增速率直方图（12 格 0–40 Å/s，柱=模拟占比 %，橙线=MB 理论分箱积分），元数据 hint/note 更新；
  新增统计物理测试（三态直方图 TV < 0.08、平均/均方根速率误差阈值、σ∝√T、0 K 归零）。
- 文档与截图：README 增加速率统计图说明、科学依据与测试覆盖；设计文档更新输出契约、图表渲染、
  分子运动层与测试表；主菜单外的水模拟截图 `docs/images/screenshot-ice.png` 更新为带统计图的新界面；
  新增设计文档 9D 之后的统计说明与计划 Task 15。
- 测试增至 96 个（sci-core 13、sci-viz 20、sci-sims 52、sci-app 11）。

---

### Task 16（追加，已完成）：水分子画面运动速度放慢到统计速率的 1/10

- 用户反馈水分子显示速度过快、晶格在屏幕上"发震"；新增 `DISPLAY_SPEED_SCALE = 0.1`：
  - 统计/理论速度仍为 `σ_true(T) = 8.0 · √(T/373.15) Å/s`，统计图分箱时把显示速度 `|v| / 0.1` 换算回统计速率，
    直方图坐标与理论曲线不变；
  - 动力学、相变采样、液态/气态 OU 恒温使用 `σ_display = 0.1 · σ_true`；固态谐振子频率同比缩小为
    `ω = 6.72 /s`（约 1 Hz），位移振幅仍约 0.18 Å，彻底消除高频抖动；
  - 元数据说明与 README、设计文档同步（明确画面按 1/10 统计速率显示）。
- 测试保持 96 个全部通过（统计物理测试同步按显示↔统计换算校验直方图与 MB 理论一致）。

---

### Task 17（追加，已完成）：第六个模拟「日心说与地心说」

- `sci-sims::space::solar`：新模块 `SolarModelsSim`。左日心说：太阳中心 + 水星/金星/地球/火星/木星/土星
  六条圆轨道，公转周期按真实比例（画面 1 年 = 6 秒）；右地心说 · 天圆地方：圆形天穹 + 方形大地 + 中心地球，
  太阳和行星绕地球运动，行星位置 = 行星日心位置 − 地球日心位置（托勒密本轮 + 均轮的几何），
  每颗行星绘制最近一个会合周期的地心花瓣轨迹以呈现本轮/逆行；标签径向向外避让；元数据 `subject = Space`、
  `branch = "太阳系"`；无图表、5 个读数；默认正面视角；注册进 `catalog()`。
- `sci-app`：主菜单测试更新为存在 Physics/Chemistry/Space 三个学科与「太空 · 太阳系」分支；
  新增日心地心页面无头渲染测试；主菜单截图更新为 6 个模拟（含太空筛选标签）。
- 文档与截图：README 增加第六个模拟说明、截图、操作与科学依据；设计文档增加 9E 节与测试表；
  新增 `docs/images/screenshot-solar-models.png`，更新 `docs/images/screenshot-home.png`。
- 测试增至 102 个（sci-core 13、sci-viz 20、sci-sims 57、sci-app 12）。

---

### Task 18（追加，已完成）：日心地心拆成独立双子图 + 地心说斜视角有山有水平地

- `sci-core`：新增 `ScenePanel { scene, hint, camera: Option<CameraPreset> }` 与 `SimOutput.panels: Vec<ScenePanel>`
  （独立相机侧面板；其余模拟填 `Vec::new()`）。
- `sci-app`：`SimSession` 新增 `panel_views: Vec<Scene3DView>`；`simulation.rs` 根据 `output.panels` 为主画布与
  侧面板水平等宽并排渲染，各用独立相机（面板按 `panel.camera` 初始化），拖拽/滚轮/双击只作用于所在子图；
  `Screen::Simulation` 改为 `Box<SimSession>`（避免枚举大小差异 lint）；更新日心地心无头测试验证主视图正面、
  面板斜视角两个相机同时生效。
- `sci-sims::space::solar`：重新布局为两个互不相关的坐标场景：
  - 主场景日心说居中 `(0,0,31)`，独立正面相机 `distance 45 target (0,0,35)`；
  - 侧面板地心说 · 天圆地方：地面 `z=0`、13×13 草地/水塘球、3 座带雪顶石山、方形边界，`DOME_RADIUS=22.5`
    线框半球天穹（基圆 + 3 纬线 + 4 经线），中心蓝色地球 + 虚线中轴，太阳和行星/本轮轨迹位于
    `z=13` 水平天空平面内绕地球运行，斜视角相机 `{ yaw 0.38, pitch 0.36, distance 80, target (0,0,8.5) }`。
- 文档与截图：README、设计文档 9E 更新双子图与地形说明，重新截取 `docs/images/screenshot-solar-models.png`。
- 测试保持 102 个全部通过。

---

### Task 19（追加，已完成）：日心地心山水/月亮/虚线轨迹、水蒸气加速显示、变压器交流换向

- `sci-sims::space::solar`：
  - 地心说平地升级为 15×15 四色草地 + 有机水塘（深/中/浅三层蓝、沙岸、3 圈波纹、5 个闪光点）+ 3 座 5 层岩石雪顶山 +
    7 棵小树 + 12 朵黄/粉小花；地球增加绿色陆地斑块；
  - 地心说行星轨迹改为虚线（144 采样、每 3 段留 3 段间隔形成清晰虚线，`dashed=true`），颜色更亮；
  - 两个子图都加入月亮（真实周期 27.32 天 ≈ 0.4488 s；日心说绕地球小圆轨道半径 1.35，地心说水平圆轨道半径 2.05），
    标签更新为各 9 个，hint/note/测试同步；重新截取 `docs/images/screenshot-solar-models.png`。
- `sci-sims::water`：新增 `GAS_DISPLAY_SPEED_SCALE = 0.5`——固态/液态仍按统计速率 1/10 显示，汽化成气态后按 1/2
  显示（画面速度 ×5），相变采样与气态 OU 恒温使用 `gas_thermal_sigma`，直方图按相态换算回统计速率，MB 分布测试保持通过。
- `sci-sims::circuits::transformer`：加入交流电换向——参数 `half_period`（"交流换向间隔"，2–20 s，默认 5 s），
  `phase` 以 `ω = π/half_period` 推进，所有回路电子按 `sin(phase)` 来回漂移；两条输电线加红色电流箭头随方向翻转、
  大小/透明度随 |sin| 变化；低压线红热与热浪按 `0.55+0.45 sin²` 脉动；读数新增「电流方向」（正半周/负半周/换向中，
  共 8 个）；新增 `ac_reverses_current_and_arrows` 测试，更新初始/电子测试；重新截取 `docs/images/screenshot-transformer.png`。
- 文档：README、设计文档同步；
- 测试增至 103 个（sci-core 13、sci-viz 20、sci-sims 58、sci-app 12）。

---

### Task 20（追加，已完成）：地心说改用网上名画地板 + 慢放地球自转（天穹周日旋转）

- 地面贴图：从 Wikimedia Commons 取得王希孟《千里江山图》（1113，公有领域；文件 "A Thousand Li of Rivers and
  Mountains Section 1.jpg" 为 CC0 1.0），裁剪为 900×900 山水段（青山/江水/小桥）→ 512×512 RGBA，
  略微提亮对比后内嵌为 `crates/sci-viz/assets/geocentric_landscape.rgba`（附来源说明 `geocentric_landscape_source.txt`）。
- 数据契约/渲染：`sci-core` 新增 `SceneImage { corners: [Vec3;4], texture, opacity }`、`Scene3D.images`
  与 `TEXTURE_LANDSCAPE`；`sci-viz` 新增 `textures::TextureCache`（按需从原始 RGBA 加载 GPU 纹理，无新增依赖），
  `scene.rs` 新增 `draw_images`（10×10 透视细分网格 + egui Mesh）并在 `Scene3DView::show` 中通过
  `draw_scene_with_textures` 调用；`scene_bounds` 计入贴图角点；新增贴图加载测试。
- `sci-sims::space::solar`：
  - 移除草地/水塘/岩石/树/花的球体地形与椭圆工具，改为一张 28×28（`GROUND_HALF = 14`）贴图山水画地板 + 方形边界线；
  - 加入地球自转造成的天穹周日旋转：`DAY_VISUAL_SECONDS = 4.0`，`sky_rotation(t)` 向西每日一圈，
    地心子图的天穹经线、26 颗星点、太阳/月亮/行星及虚线轨迹整体绕中轴旋转，地面与中心地球固定；
    新增读数「地球自转（慢放）：1 天 = 4 秒」，文案注明日/年比例做了视觉压缩；新增自转/贴图测试。
- 文档与截图：README、设计文档 9E/6.4/7.1/测试表与计划更新；重新截取 `docs/images/screenshot-solar-models.png`。
- 测试增至 104 个（sci-core 13、sci-viz 21、sci-sims 58、sci-app 12）。

---

### Task 21（追加，已完成）：地心说天体改为绕平地竖直圆周运动（右升左落）

- 用户反馈地心说天体运动方向不对：太阳应绕着平地转——从平地右边升起、左边落下、再升起。
- `sci-sims::space::solar`：移除水平天空平面 `ORBIT_Z`，地心说所有天体（太阳、月亮、行星及虚线轨迹）改在竖直
  x–z 平面内绕平地中心 `(0, 0, GROUND_Z)` 运动；`sky_rotation(t) = +2π·frac(t / 4 s)`（正角 = 右→上→左→下→右），
  太阳合成角速度为 `1/6 + 1/4 = 5/12 圈/秒`（周期 2.4 秒），在竖直平面内依次经过右(+5.8,0)→上(0,+5.8)→
  左(−5.8,0)→下(0,−5.8)；月亮为半径 2.05 的竖直圆轨道，行星本轮/均轮轨迹与太阳轨道圆同样绘制在 x–z 平面；
  天穹与 26 颗星点改为静态装饰；文案/note 同步“竖直圆环、右升左落、1 天 = 4 秒慢放”。
- 测试：`sky_rotation` 四分之一天为 +π/2（点 (1,0)→(0,1)），新增太阳在 1.2/1.8/2.4/3.0 s 分别位于右/上/左/下；
  移除 ORBIT_Z 截面断言；重新截取 `docs/images/screenshot-solar-models.png`；README、设计文档 9E 同步。
- 测试保持 104 个全部通过。

---

### Task 22（追加，已完成）：地心说加入地轴倾角造成的星体平面季节偏移

- 用户反馈：因为地轴倾角，地心说星体运行平面应按日子/季节来回偏移。
- `sci-sims::space::solar`：新增 `AXIAL_TILT_DEG = 23.44°`、`seasonal_tilt(t) = ε·sin(2π·frac(t/6s))`（0 → +ε → 0 → −ε 随一年循环）
  与 `tilt_point(x,z,tilt) = (x, −z sin tilt, GROUND_Z + z cos tilt)`（绕左右 x 轴前后倾斜，高度按 cos 压缩）、
  `push_tilted_circle`；太阳/月亮/行星位置与标签、虚线轨迹、太阳/月亮轨道圆及地轴虚线全部按当前 tilt 倾斜；
  新增第 7 个读数「地轴倾角」（`{:+.1}°`），hint/note 说明黄赤交角与夏至/冬至路径高低变化。
- 测试：更新读数数量/项目，新增 seasonal_tilt 四分之一年、半年、四分之三年值与 tilt_point 投影公式、四分之一年读数 `+23.4°`；
  重新截取 `docs/images/screenshot-solar-models.png`（t=1.5 s 最大倾斜）；README、设计文档 9E 同步。
- 测试保持 104 个全部通过。

---

### Task 23（追加，已完成）：地心说黄道十二宫带 + 日心/地心真实椭圆轨道

- 真实椭圆轨道：`Planet` 改为存储显示半长轴 `radius`、真实周期、J2000 偏心率 `eccentricity`、近日点黄经
  `perihelion_deg`、初始平近点角 `mean_anomaly_deg`（水星 0.20563/77.456/174.795，金星 0.00677/131.564/50.416，
  地球 0.01671/102.937/−2.473，火星 0.09339/336.060/19.393，木星 0.04839/14.753/19.643，土星 0.05386/92.432/−42.478）；
  新增 `solve_kepler`（牛顿迭代 8 次）与 `orbital_plane_point`（焦点坐标 + 近日点旋转）；`heliocentric_offset` 与
  行星轨道线（`push_planet_orbit`，128 段椭圆）改用椭圆；月亮轨道改为 e=0.0549 的椭圆（`push_moon_orbit`）；
  地心说位置仍为 `geocentric = planet_helio - earth_helio`，太阳地心轨道/月亮轨道用 `push_celestial_orbit`
  在竖直平面内绘制经 `sky` 旋转、`tilt` 倾斜的椭圆。
- 黄道区域：新增 `emit_ecliptic_band`——以地球椭圆参数（反射）画半径 19.2±1.35 Å 的双层金色椭圆带，
  12 条分界扇区线 + `ZODIAC` 十二星座中文标签（白羊…双鱼，字号 7.5），随自转/季节倾斜一起变换；面板标签 9→21。
- 测试：更新太阳运动方向测试为角度持续逆时针且半径在地球椭圆范围；月亮椭圆距离范围；新增近日点/远日点、
  Kepler 残差、水星高偏心率、地球一年半径变化、黄道带 12 星座标签与金色线段断言；元数据 summary/hint/note 更新；
  重新截取 `docs/images/screenshot-solar-models.png`；README、设计文档 9E 同步。
- 测试保持 104 个全部通过。

---

### Task 24（追加，已完成）：第七个模拟「长三角冲积平原」（3000 沙粒 + 地转偏向力）

- `sci-core`：`Subject` 新增 `Earth`（label "地理"，key "earth"，`ALL` 7 项，排在 Biology 与 Economics 之间）；
  新增内嵌贴图常量 `TEXTURE_DELTA_MAP = "delta_map"`。
- `sci-viz`：`textures.rs` 支持多张贴图及不同尺寸（`delta_map` 512×320，原始 RGBA 内嵌 `assets/delta_map.rgba`，
  由脚本程序生成的河道/陆地/海面/沙滩示意地图）；贴图测试覆盖两张贴图加载。
- `sci-app`：主菜单颜色补 `Subject::Earth`（青色）；home 测试更新 4 个学科与「地理 · 河流地貌」分区；
  新增 `yangtze_delta_screen_renders_headlessly_in_map_view` 测试（俯视相机预设与无头渲染）。
- `sci-sims::earth::delta`：新模块 `DeltaSim`——3000 颗沙粒粒子（上游随机释放、河道流场横向速度偏置与向右漂移、
  河口射流随地转偏向力 ±1 弯曲并指数减速、海中高斯扩散 + 与流速负相关的随机沉降概率、到达东边界强制沉降）；
  参数 `coriolis ∈ [-1,1]` 默认 1；输出贴图地图 + 3000 个沙粒球 + 5 个地名标签、5 个读数、
  南岸/北岸累计沉积曲线图表；5 个单元测试（初始状态、流场方向与参数钳制、南北半球/零偏转非对称统计、确定性/重置、
  长时间有界）。60 s 模拟后 2990/3000 沉积，+1 时南岸 2022 vs 北岸 968（重心偏南/右岸），−1 镜像，0 时对称。
- 文档与截图：README 增加第七个模拟说明、截图（`docs/images/screenshot-yangtze-delta.png`）、操作与科学依据；
  设计文档增加 9F 节与测试表；主菜单截图更新为 7 个模拟（含「地理」标签）。
- 测试增至 110 个（sci-core 13、sci-viz 21、sci-sims 63、sci-app 13）。

---

### Task 25（追加，已完成）：第八个模拟「细菌结构与抗生素机制」

- `sci-sims::biology::bacteria`：新模块 `BacteriaSim`——3D 杆状细菌（150 球细胞壁、110 球细胞膜、46 细胞质点、
  22 核糖体、48 点 DNA 线环、24 段鞭毛、8 根菌毛、6 个结构标签），四个动作按钮：
  青霉素（2.6 s 细胞壁减弱、溶胀 1.38×、胀破飞散）、多黏菌素（2 s 膜孔洞/溶解、内容物漏出、壁保持）、
  噬菌体（吸附→注入 DNA→复制组装→3 s 裂解释放 5 个新噬菌体，线稿六边形头+尾+尾丝）、
  百浪多息（红色磺胺染料进入胞内抑制叶酸合成，壁膜保持 100%、不胀破）；壁/膜完整度双曲线图表与 5 个读数；
  6 个单元测试；注册进 `catalog()`，主菜单新增「生物」学科与「生物 · 微生物与药物」分区。
- `sci-app`：主菜单测试加入 Biology 学科/分支与筛选；新增细菌页面无头渲染测试（触发青霉素动作）。
- 文档与截图：README 增加第八个模拟说明、截图（`docs/images/screenshot-bacteria.png`）与科学依据（纠正
  「第一代染料撑死细菌」：百浪多息是磺胺染料、抑菌不裂解；青霉素才通过细胞壁缺陷让细菌吸水胀破）；
  设计文档增加 9G 节与测试表；主菜单截图更新为 8 个模拟（含「生物」标签）。
- 测试增至 117 个（sci-core 13、sci-viz 21、sci-sims 69、sci-app 14）。

---

### Task 26（追加，已完成）：细菌改为剖面式胶囊双珠圈，放大内部空间

- 用户反馈：细胞壁/细胞膜小球要更小、排列平整紧密成两圈像两条分界线，放大内部空间并去掉面向观察者一侧的壳层。
- `sci-sims::biology::bacteria`：壳体从椭球随机点云改为 x–z 平面胶囊剖面轮廓的两条紧密珠圈：
  细胞壁胶囊 `half_len=5.5, radius=5.0`、步距 0.46、珠半径 0.24（约 116 颗）；细胞膜 `half_len=4.9, radius=4.3`、
  步距 0.40、珠半径 0.21（约 117 颗）；`capsule_ring` 按等弧长采样（修正直边长度 2·half_len）；
  面向观察者一侧不画壳层，内部空间约 18.4×8.6 Å：细胞质 28 点、核糖体 20 球（半径 0.34）、DNA 56 点闭合曲线、
  鞭毛延长至 −17.7、菌毛从珠圈取样；相机改为 `{ yaw: 0.25, pitch: 0.18, distance: 33, target: (-4, 0, 0) }`，
  标签重新定位；青霉素/多黏菌素/磺胺分子改沿珠圈缩放排布，噬菌体释放用固定方向。
- 测试：更新初始结构/胶囊边界检查（每个壁/膜点都在胶囊轮廓上且 y=0，膜严格在壁内），全部 6 个细菌测试通过；
  重新截取 `docs/images/screenshot-bacteria.png`；README、设计文档 9G 同步。
- 测试保持 117 个全部通过。

---

### Task 27（追加，已完成）：第九个模拟「有丝分裂」（同步 8 轮分裂到 256 个细胞）

- `sci-sims::biology::mitosis`：新模块 `MitosisSim`——1 个细胞按 3.2 s/轮同步经历 8 轮有丝分裂到 256 个；
  阶段：间期(0–35%)、前期(35–50%)、中期(50–62%)、后期(62–80%)、末期/胞质分裂(80–100%)；
  4 条示意染色体（复制成 X 形姐妹染色单体、赤道板排列、后期移向两极）、核膜解体/重建、黄色极体与纺锤丝；
  48 Å 场地按 2 的幂交替沿 x/z 翻倍排成 1×1→2×1→…→16×16 网格（细胞半径 9→1.32 Å，母细胞中心为女儿中点）；
  输出 Scene3D、细胞数阶梯增长曲线（参考线 256）与 4 个读数；5 个单元测试；注册进 `catalog()`，
  主菜单新增「生物 · 细胞分裂」分区；修正 note 中的箭头字符为顿号避免字体缺字。
- `sci-app`：主菜单测试 Biology 分支更新为 2 个（微生物与药物、细胞分裂）；新增有丝分裂页面无头渲染测试。
- 文档与截图：README 增加第九个模拟说明、两张截图（中期 `docs/images/screenshot-mitosis.png`、完成 256 个
  `docs/images/screenshot-mitosis-256.png`）与科学依据；设计文档增加 9H 节与测试表；主菜单截图更新为 9 个模拟。
- 测试增至 123 个（sci-core 13、sci-viz 21、sci-sims 74、sci-app 15）。

---

### Task 28（追加，已完成）：第十个模拟「一鲸落，万物生」（2D 剖面图 + 网上动物照片）

- 素材：从 Wikimedia Commons 获取 6 张公有领域（NOAA / PD）照片——抹香鲸 NOAA Anim1753、太平洋睡鲨、
  盲鳗 Eptatretus stoutii、深海蟹、管状蠕虫 NOAA Expl2366、珊瑚 Paragorgia arborea；用 PIL 裁成 128×128
  圆形徽章（透明圆外 + 浅蓝边框），写成 `crates/sci-viz/assets/whalefall_{whale,shark,hagfish,crab,tubeworm,coral}.rgba`；
  另生成 256×160 海洋渐变背景 `whalefall_bg.rgba`；来源记录 `whale_fall_sources.txt`。
- `sci-core` / `sci-viz`：新增 7 个 `TEXTURE_WHALEFALL_*` 常量并注册进 `TextureCache`（贴图测试加载检查）。
- `sci-sims::biology::whalefall`：新模块 `WhaleFallSim`——2D 海洋深度剖面（0/1000/2000/3000 m 参考线、海面波浪、
  海床、沙砾、海洋雪）、鲸鱼下沉轨迹（4 s）、鲸骨线稿随清道夫阶段渐显；四个阶段（每阶段 5 s）：
  移动清道夫（鲨鱼/盲鳗/深海蟹徽章 + 约 90% 软组织）、机会主义者（小型蟹 + 扭动多毛类/骨蠕虫 + 残余碎屑骨脂）、
  化能自养（管状蠕虫徽章 + H2S 气泡 + 化能细菌）、礁石（珊瑚徽章 + 鲸骨硬底）；顶部阶段说明标签与 5 个读数
  （当前阶段/水深/主要生物/本层生物获得/持续时间）；4 个动作按钮跳转阶段；4 个单元测试；注册进 `catalog()`，
  主菜单「生物 · 深海生态」分区。
- `sci-app`：home 测试 Biology 分支更新为 3 个（微生物与药物、细胞分裂、深海生态）；新增鲸落页面无头渲染测试
  （触发清道夫动作）。
- 文档与截图：README 增加第十个模拟说明、两张截图（`docs/images/screenshot-whale-fall-scavenger.png`、
  `screenshot-whale-fall-chemo.png`，另存下沉图 `screenshot-whale-fall-sinking.png`）与科学依据；设计文档增加 9I 节与测试表；
  主菜单截图更新为 10 个模拟。
- 测试增至 128 个（sci-core 13、sci-viz 21、sci-sims 78、sci-app 16）。
