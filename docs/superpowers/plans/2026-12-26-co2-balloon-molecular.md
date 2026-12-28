# 小苏打 + 柠檬酸吹气球（分子化） Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 把第 16 个模拟 `co2_balloon` 升级为分子层面：瓶内 66 个柠檬酸分子 + 每勺 66 个 NaHCO₃ 分子（真实 3:1 计量，满量 198 个 CO₂）按「水的三态」画风（小球原子 + 细键线 + 不同颜色区分原子）漂浮；每 0.08 s 一次反应把小苏打就地变成直线形 CO₂ 分子，飞进瓶口气球、气球随到达鼓起来；右上角「分子特写」小窗放大循环演示 1 个柠檬酸 + 1 个小苏打的 H⁺ 转移与 C+2O → CO₂。

**Architecture:** `crates/sci-sims/src/reaction/` 拆成 `mod.rs`（模型 + 主场景 + 小窗装配 + 单元测试）与 `molecules.rs`（原子/键几何表、分子绘制函数、图例、小窗特写场景生成 + 单元测试）；`crates/sci-app/src/simulation.rs` 两个 co2 无头测试改到新口径；README 相关小节改写。

**Tech Stack:** Rust (edition 2024)、sci-core 契约（含 `InsetScene`）、egui 既有绘图原语；无新增依赖。

**Spec:** `docs/superpowers/specs/2026-12-26-co2-balloon-molecular-design.md`（取代 `2026-12-26-co2-balloon-design.md` 中宏观颗粒/1:1 计量部分）。本计划另有两处对 spec 意图的精确化（spec 允许计划钉死数值）：① 柠檬酸酸性 H 可见规则 = 槽位 `i >= 3 − protons_left` 时可见（左 0 先消失）；② 初始视角 target = (0, 0, 13.5)（spec 写 ≈13.0：13.0 时气球标签离上沿 < 8% 画布，13.5 满足上下留白与均衡）。

## Global Constraints

- `science/` 不是 git 仓库：不做 commit；每个任务验证
  `cargo fmt --all -- --check && cargo clippy -p sci-sims --all-targets -- -D warnings && cargo test -p sci-sims reaction`
  （Task 2 用 `-p sci-app`；Task 3 用全量 `cargo test --workspace`）。台账：`.superpowers/sdd/2026-12-26-co2-balloon-molecular/progress.md`
  （Task 1 创建），记账用「文件 + 测试命令 + 结果」；台账目录不删。
- workspace lints：`unsafe_code = "forbid"`、`clippy::all = deny`、非测试代码禁 `unwrap/expect/panic/todo/unimplemented`。
- 不新增依赖；不修改 `crates/sci-core`、`crates/sci-viz`、`crates/sci-sims/src/lib.rs`（id / branch / catalog 次序不变）。
- 确定性：同 seed 同步进同结果；`step` 先 `if !dt.is_finite() || dt <= 0.0 { return; }` **再** `let dt = dt.min(0.05);`。
- 面向孩子的文案「中文术语 (English term)」，不用半角双引号；代码标识符/doc comment 英文。
- 与声学计划并行执行：**只能改本任务列出的文件**（尤其 `README.md`、`crates/sci-app/src/simulation.rs` 在别的任务里可能被同时改动，动手前先读最新内容、只改自己的段落）。

## Review Focus

1. **停止条件与限制试剂**：5 勺时 H⁺ 先用完（198 个 CO₂、剩 132 个完整 NaHCO₃ 分子仍在瓶里）；1 勺时小苏打先用完（66 个 CO₂、剩 132 个 H⁺）；3 勺恰好 198/198/100% →
   Task 1 tests `one_scoop_exhausts_soda_first`、`five_scoops_is_limited_by_acid`、`three_scoops_uses_everything_exactly`。
2. **气球只随到达变大 + 飞行滞后**：生成（CO₂ 生成 %）领先于到达（气球大小 %）；每到达 1 个只加 3.4/198 半径；封顶不超过 100% → Task 1 `reaction_timing_and_flight`、`chart_series_are_two_different_quantities`、`balloon_grows_only_on_arrival`。
3. **分子计数与结构**：每个 NaHCO₃ 6 原子、柠檬酸 21 原子（酸性 H 随反应逐个消失，规则 `i >= 3 − protons_left`）、CO₂ 3 原子；场景原子颜色计数与模型计数一致（图例/透明锚点要排除在计数外） →
   Task 1 `molecular_counts_match_stoichiometry`、`citric_acid_loses_hydrogen_one_slot_per_round`；molecules 模块结构测试。
4. **小窗特写不抖**：inset 场景在 0..7.2 s 任意时刻包围盒恒定（4 个透明锚点固定），循环演示各阶段原子数/颜色/位置正确 → Task 1 `inset_*` 测试 + `molecules.rs` `inset_bounds_are_stable`。
5. **乱序/重复按钮、加料后改滑块、Done 后长时间运行、非有限 dt、重置、同 seed 确定性** → Task 1 对应测试（沿用旧版语义，改新口径）。

---

### Task 1: reaction 模块分子化重写（`molecules.rs` 新建 + `mod.rs` 重写）

**Files:**
- Create: `crates/sci-sims/src/reaction/molecules.rs`
- Rewrite: `crates/sci-sims/src/reaction/mod.rs`（保留 `METADATA` id/title/subject/branch/tags、`PARAM_SODA` 滑块、`ACTION_ADD_SODA`/`ACTION_POUR_ACID`、`HINT_*`、`descriptor()`、catalog 测试不变；其余重写）
- Create: `.superpowers/sdd/2026-12-26-co2-balloon-molecular/progress.md`（台账，首行 `# SDD ledger — plan: docs/superpowers/plans/2026-12-26-co2-balloon-molecular.md`；控制器也会写，实现者可只留空或写任务笔记）

**Interfaces（Task 2/3 依赖已钉死；模块内部可自行组织）**

`crates/sci-sims/src/reaction/molecules.rs`（`mod molecules;` 在 mod.rs 顶部声明）：

```rust
pub(crate) const COLOR_CARBON: Rgba = Rgba::rgb(107, 114, 128);
pub(crate) const COLOR_OXYGEN: Rgba = Rgba::rgb(239, 68, 68);
pub(crate) const COLOR_HYDROGEN: Rgba = Rgba::rgb(241, 245, 249);
pub(crate) const COLOR_SODIUM: Rgba = Rgba::rgb(168, 85, 247);
pub(crate) const COLOR_BOND: Rgba = Rgba::rgb(148, 163, 184);
pub(crate) const RADIUS_C: f32 = 0.22;
pub(crate) const RADIUS_O: f32 = 0.20;
pub(crate) const RADIUS_H: f32 = 0.13;
pub(crate) const RADIUS_NA: f32 = 0.26;
pub(crate) const BOND_WIDTH: f32 = 0.07;
pub(crate) const DOUBLE_BOND_GAP: f32 = 0.06;
pub(crate) const INSET_TITLE: &str = "分子特写 (molecular close-up)";
pub(crate) const INSET_CAPTION_SODA: &str = "小苏打 NaHCO₃：紫 Na 灰 C 红 O 白 H";
pub(crate) const INSET_CAPTION_REACTION: &str = "H⁺ 转移 · C 与 2 个 O 变成 CO₂（循环）";
pub(crate) const INSET_LOOP_SECS: f64 = 7.2;
pub(crate) const INSET_CYCLE_SECS: f64 = 2.4;

/// 在锚点处画一个完整的 NaHCO₃ 分子（XZ 平面，y = anchor.y）。
pub(crate) fn push_sodium_bicarbonate(scene: &mut Scene3D, anchor: Vec3, scale: f32);
/// 在锚点处画一个 CO₂ 分子（直线 O=C=O，XZ 平面）。
pub(crate) fn push_co2(scene: &mut Scene3D, anchor: Vec3, scale: f32);
/// 在锚点处画一个柠檬酸分子；protons_left ∈ 0..=3，酸性 H 槽位 i 可见当且仅当 i >= 3 - protons_left。
pub(crate) fn push_citric_acid(scene: &mut Scene3D, anchor: Vec3, protons_left: u8, scale: f32);
/// 酸性 H 槽位（0 左 / 1 右 / 2 下）相对锚点的位置（用于反应连线）。
pub(crate) fn acid_hydrogen_position(anchor: Vec3, slot: usize) -> Vec3;
/// 画布左侧的原子颜色图例（4 个半径 0.40 的球 + 4 个标签）。
pub(crate) fn push_legend(scene: &mut Scene3D);
/// 右上角分子特写小窗的场景（确定性、仅由 time 与 acid_present 决定）。
pub(crate) fn build_inset_scene(time: f64, acid_present: bool) -> Scene3D;
```

分子几何（钉死；坐标 `(dx, dz)` 相对锚点，世界 `Vec3::new(anchor.x + dx, anchor.y, anchor.z + dz)`；原子半径按元素乘 `scale`，键线宽 `BOND_WIDTH * scale`，虚线仅 Na–O）：

- **NaHCO₃**（6 原子）：C (0.0, 0.0)；O_top (0.0, 0.42)；O_left (−0.42, −0.24)；H_left (−0.75, 0.01)；O_right (0.42, −0.24)；Na (0.86, −0.20)。
  键（6 条线）：C=O_top（双键 → 2 条平行线）、C–O_left、O_left–H_left、C–O_right、O_right–Na（`dashed: true`）。
- **CO₂**（3 原子）：O_left (−0.42, 0.0)、C (0.0, 0.0)、O_right (0.42, 0.0)；键：C=O_left、C=O_right 两对平行双键（4 条线）。
- **C₆H₈O₇**（21 原子）：C1 (−1.01, −0.12)、C2 (−0.59, 0.07)、C3 (0.00, −0.16)、C4 (0.59, 0.07)、C5 (1.01, −0.12)、C6 (0.00, −0.63)、O1a (−1.20, 0.21)、O1b (−1.29, −0.45)、**H1b (−1.70, −0.36) [酸性槽位 0]**、O5a (1.20, 0.21)、O5b (1.29, −0.45)、**H5b (1.70, −0.36) [槽位 1]**、O3 (0.00, 0.26)、H3 (0.00, 0.68)、O6a (−0.35, −0.87)、O6b (0.35, −0.87)、**H6b (0.35, −1.29) [槽位 2]**、H2a (−0.54, 0.49)、H2b (−0.56, −0.35)、H4a (0.54, 0.49)、H4b (0.56, −0.35)。
  键（20 条，双键 3 条 C1=O1a / C5=O5a / C6=O6a → 画 23 条线）：C1–C2、C2–C3、C3–C4、C4–C5、C3–C6；C1=O1a、C1–O1b、O1b–H1b、C5=O5a、C5–O5b、O5b–H5b、C3–O3、O3–H3、C6=O6a、C6–O6b、O6b–H6b、C2–H2a、C2–H2b、C4–H4a、C4–H4b。
- 双键画法：沿键方向取单位向量，再取垂直偏移 `±DOUBLE_BOND_GAP` 画两条平行 `Line`（同色 `COLOR_BOND`、同宽）。
- 图例（`push_legend`，固定在画布左侧）：4 行，x = −27.0；行 z = 24.0（C 碳 (carbon)）、21.8（O 氧 (oxygen)）、19.6（H 氢 (hydrogen)）、17.4（Na 钠 (sodium)）；每行球 `center=(−27.0, 0.0, z)`、`radius=0.40`、对应元素色；标签 `at=(−26.2, 0.0, z)`、`size=13.0`、颜色 `Rgba::rgb(241, 245, 249)`。

**小窗特写场景（`build_inset_scene`，钉死）**：
- 始终先 push 4 个透明锚点球：`center = (±3.0, 0.0, −1.2)` 与 `(±3.0, 0.0, 1.4)`，`radius = 0.01`，`color = Rgba::with_alpha(0, 0, 0, 0)`（固定包围盒，防止小窗自动取景抖动）。
- 小窗原子/键线统一放大：`INSET_SCALE = 1.35`。
- `acid_present == false`（Empty/PowderAdded）：只画 1 个 NaHCO₃，锚点 `(0.0, 0.0, 0.1)`。
- `acid_present == true`：柠檬酸锚点 `(−1.0, 0.0, 0.4)`，NaHCO₃ 锚点 `(1.6, 0.0, −0.5)`；
  `phase = time.rem_euclid(INSET_LOOP_SECS)`，`slot = (phase / INSET_CYCLE_SECS).floor() as usize % 3`，`p = (phase % INSET_CYCLE_SECS) / INSET_CYCLE_SECS`：
  - `p < 0.15`：酸 3 个酸性 H 全在 + 完整 NaHCO₃；
  - `0.15 ≤ p < 0.40`：`t = (p − 0.15) / 0.25`；酸隐藏 `slot` 号酸性 H；另画一个白色 H 球从 `acid_hydrogen_position(酸锚点, slot)` 线性移到 NaHCO₃ 的 O_left 位置（`锚点 + (−0.42, 0, −0.24)`），半径 `RADIUS_H * INSET_SCALE`；完整 NaHCO₃ 仍在；
  - `0.40 ≤ p < 0.65`：`q = (p − 0.40) / 0.25`；酸隐藏 `slot` 号 H；NaHCO₃ 变形：保留 C（原地不动）、O_top（相对 `(0,0.42)` → 目标 CO₂ 左 O `(−0.42,0)`）、O_right（`(0.42,−0.24)` → `(0.42,0)`）线性插值；H_left、O_left、Na 的半径与相连键线宽乘 `(1−q)`；保留原子的键：C–O_top、C–O_right 逐渐过渡为 CO₂ 左/右双键（简化：q<0.5 画原键，q≥0.5 画 CO₂ 双键位置）；
  - `0.65 ≤ p < 0.90`：`s = (p − 0.65) / 0.25`；画 CO₂ 于 `NaHCO₃ 锚点 + (0, 0, 1.0·s)`，`scale = INSET_SCALE * (1.0 − s).max(0.05)`（升起并缩小淡出）；酸隐藏 `slot` 号 H；
  - `0.90 ≤ p < 1.0`：只画酸（隐藏 `slot` 号 H）+ 锚点。
  - 全程：非酸性 H（H3、H2a/H2b、H4a/H4b）与其余原子始终画。

`reaction/mod.rs` 常量（钉死）：

```rust
const SODA_MIN: f64 = 1.0;
const SODA_MAX: f64 = 5.0;
const SODA_DEFAULT: f64 = 2.0;
pub(crate) const SODA_PER_SCOOP: u32 = 66;
pub(crate) const ACID_MOLECULES: usize = 66;
const ACID_PROTONS: u8 = 3;
pub(crate) const CO2_CAP: u32 = 198;
const REACTION_INTERVAL: f64 = 0.08;
const FLIGHT_SECS: f64 = 2.5;
const BIRTH_GLOW_SECS: f64 = 0.25;
const LINK_SECS: f64 = 0.25;
const HISTORY_SAMPLE_DT: f64 = 0.25;
const HISTORY_MAX_POINTS: usize = 600;
const BOTTLE_HALF_W: f32 = 8.5;
const BOTTLE_BODY_TOP: f32 = 13.5;
const NECK_HALF_W: f32 = 1.6;
const NECK_TOP_Z: f32 = 17.0;
const LIQUID_TOP_Z: f32 = 10.5;
const BALLOON_SIDES: usize = 16;
const BALLOON_RADIUS_MIN: f32 = 1.4;
const BALLOON_RADIUS_GAIN: f32 = 3.4;
const BALLOON_LABEL_GAP: f32 = 1.0;
const COLOR_LIQUID: Rgba = Rgba::with_alpha(250, 240, 200, 130);
const COLOR_SPOON: Rgba = Rgba::rgb(203, 213, 225);
const COLOR_GLASS: Rgba = Rgba::rgb(148, 197, 231);
const COLOR_BALLOON_FILL: Rgba = Rgba::with_alpha(252, 165, 165, 180);
const COLOR_BALLOON_RIM: Rgba = Rgba::rgb(220, 38, 38);
const COLOR_LABEL: Rgba = Rgba::rgb(241, 245, 249);
const COLOR_POWDER: Rgba = Rgba::rgb(235, 232, 225); // 勺子里的粉末
const COLOR_LINK: Rgba = Rgba::rgb(253, 224, 71);
const COLOR_CO2_SERIES: Rgba = Rgba::rgb(96, 165, 250);
const COLOR_BALLOON_SERIES: Rgba = Rgba::rgb(252, 165, 165);
```

状态（钉死）：

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Stage { Empty, PowderAdded, Reacting, Done }

#[derive(Debug, Clone, Copy)]
struct Bicarbonate { pos: Vec3, phase: f32, intact: bool }

#[derive(Debug, Clone, Copy)]
struct CitricAcid { pos: Vec3, phase: f32, protons_left: u8 }

#[derive(Debug, Clone, Copy)]
struct Co2Flight { start_pos: Vec3, spawn_time: f64 }

#[derive(Debug, Clone, Copy)]
struct ReactionLink { from: Vec3, to: Vec3, start: f64 }

pub struct BalloonReactionSim {
    params: ParamSet, rng: SimRng, time: f64, sample_timer: f64, stage: Stage,
    hint_timer: f64, hint_text: &'static str,
    history: VecDeque<[f64; 3]>,
    soda_molecules: Vec<Bicarbonate>, acid_molecules: Vec<CitricAcid>, acid_present: bool,
    reaction_timer: f64, reactions_done: u32, co2_produced: u32, co2_delivered: u32,
    co2_flights: Vec<Co2Flight>, reaction_links: Vec<ReactionLink>, acid_flash: Vec<(usize, f64)>,
}
```

行为（钉死）：

- `scoops() -> usize`：滑块 `PARAM_SODA` 取整（`.round() as usize`，clamp 1..=5，非有限用默认 2）。
- `add_soda`（仅 Empty）：用 `rng` 生成 `scoops * 66` 个 `Bicarbonate`：每个 `theta = rng.unit_f32()*TAU`，`r = rng.unit_f32().sqrt() * (BOTTLE_HALF_W - 1.3)`，`pos = (r*cos, r*sin, 0.55 + rng.unit_f32()*1.95)`，`phase = rng.unit_f32()*TAU`，`intact = true`；`stage = PowderAdded`。
- `pour_acid`（仅 PowderAdded）：用 `rng` 生成 66 个 `CitricAcid`：`theta = rng.unit_f32()*TAU`，`r = rng.unit_f32().sqrt() * (BOTTLE_HALF_W - 2.5)`，`pos = (r*cos, r*sin, 3.0 + rng.unit_f32()*6.2)`，`phase = rng.unit_f32()*TAU`，`protons_left = 3`；`acid_present = true`；`reaction_timer = 0.0`；`reactions_done = 0`；`stage = Reacting`。
- 其余动作守卫/提示文案同现状（`HINT_NEED_SODA`/`HINT_HAS_SODA`/`HINT_ACID_POURED`；未知 → `Err(SimError::UnknownAction)`）。
- 位置抖动：`fn molecule_pos(base: Vec3, phase: f32, time: f64) -> Vec3`：`base + Vec3::new(0.08*(time*1.3).sin()*... ` 具体：`x + 0.08 * (time*1.3 + phase as f64).sin()`、`y + 0.05 * (time*1.1 + phase as f64 * 1.7).sin()`、`z + 0.08 * (time*1.2 + phase as f64 * 0.7).cos()`（f64→f32）。
- `step(dt)`：守卫 → `let dt = dt.min(0.05);`；hint 计时；`time += dt`；
  - Reacting 时：
    - `if self.can_react() { self.reaction_timer += dt; }`
    - `while self.reaction_timer >= REACTION_INTERVAL && self.can_react()`：`self.reaction_timer -= REACTION_INTERVAL; self.react_once();`
    - 清理：`co2_flights.retain(|f| self.time < f.spawn_time + FLIGHT_SECS)` 之前先把满足到达的 `co2_delivered += 1`（封顶 `CO2_CAP`）；`reaction_links.retain(|l| self.time < l.start + LINK_SECS)`；`acid_flash.retain(|(_, t)| self.time < t + LINK_SECS)`；
    - 若 `!self.can_react() && self.co2_flights.is_empty()` → `stage = Done`。
  - 每 `HISTORY_SAMPLE_DT` 采样 `[time, produced/198*100, delivered/198*100]`。
- `can_react()`：`acid_present && acid_molecules.iter().any(|a| a.protons_left > 0) && soda_molecules.iter().any(|m| m.intact)`。
- `react_once()`：`k = reactions_done as usize`；`a = k % ACID_MOLECULES`；`slot = k / ACID_MOLECULES`；找离 `molecule_pos(acid[a].pos, acid[a].phase, time)` 最近的 `intact` 小苏打（距离平方比较，同距取小下标）；该分子 `intact = false`；其当前位置 `p = molecule_pos(m.pos, m.phase, time)`；`acid[a].protons_left -= 1`；push `Co2Flight { start_pos: p, spawn_time: time }`；push `ReactionLink { from: acid_hydrogen_position(acid_pos, slot), to: p, start: time }`；`acid_flash.push((a, time))`；`reactions_done += 1`；`co2_produced += 1`。
- `reset(seed)`：`rng = SimRng::from_seed(seed)`；time/sample_timer/hint/reaction_timer 归零；`stage = Empty`；清空 `history` 并 push `[0.0, 0.0, 0.0]`；清空 `soda_molecules`/`acid_molecules`/`co2_flights`/`reaction_links`/`acid_flash`；`acid_present = false`；`reactions_done = co2_produced = co2_delivered = 0`。
- 读数（标签/格式钉死）：
  1. `"阶段 (stage)"` → 现有阶段/提示文案（"空瓶 (empty)" / "已加小苏打 (powder added)" / "反应中 (reacting)" / "反应结束 (done)"）；
  2. `"气球大小 (balloon)"` → `co2_delivered >= CO2_CAP` 时 `"100 %（已封顶）"`，否则 `format!("{:.0} %", delivered as f64 / 198.0 * 100.0)`；
  3. `"已生成二氧化碳 (CO₂ produced)"` → `format!("{} / 198 个", co2_produced)`；
  4. `"剩余小苏打 (baking soda left)"` → `format!("{} 个 NaHCO₃", intact_count())`；
  5. `"剩余柠檬酸 (citric acid left)"` → `format!("{} / 198 个 H⁺", protons_left_sum())`。
- 曲线：标题 `"小苏打 + 柠檬酸：产气与气球"`；x `"时间 (s)"`；y `"CO₂ 生成 / 气球大小 (%)"`；系列 `"CO₂ 生成 (%)"`（`COLOR_CO2_SERIES`）与 `"气球大小 (%)"`（`COLOR_BALLOON_SERIES`）；参考线 y=100 `"气球满 (full)"` 色 (148,163,184)；`y_range: Some((0.0, 105.0))`。
- `add_scene(&self, scene: &mut Scene3D)`：
  - 瓶壁线：左右竖线 `(±BOTTLE_HALF_W,0,0)→(±BOTTLE_HALF_W,0,BOTTLE_BODY_TOP)`、肩部斜线到 `(±NECK_HALF_W,0,NECK_TOP_Z)`、底边线、肩部水平线 `(±NECK_HALF_W,0,BOTTLE_BODY_TOP)`、瓶口水平线 `(±NECK_HALF_W,0,NECK_TOP_Z)`，色 `COLOR_GLASS`、宽 0.25（沿用现有画法，换新尺寸）。
  - 液体：`acid_present` 时 XZ 多边形 `(±BOTTLE_HALF_W, 0, 0.2..LIQUID_TOP_Z)`，`COLOR_LIQUID`。
  - 勺子：仅 `Stage::Empty`：手柄线 `(10.2,0,8.2)→(10.2,0,10.4)`（`COLOR_SPOON`，宽 0.3）；勺碗 8 边形在 XZ 竖直平面：`(10.2 + 0.8*cos, 0.0, 8.2 + 0.8*sin)`（`COLOR_SPOON` 多边形）；粉末球 `center (10.2,0,8.45)`、半径 0.5、`COLOR_POWDER`。
  - 分子：每个 `intact` 小苏打 → `push_sodium_bicarbonate(scene, molecule_pos(m.pos, m.phase, self.time), 1.0)`；每个柠檬酸 → `scale = if acid_flash 中有该下标且未过期 {1.15} else {1.0}`，`push_citric_acid(scene, molecule_pos(a.pos, a.phase, self.time), a.protons_left, scale)`；每个飞行 CO₂ → `p = flight_position(flight, self.time, balloon_center_z, radius)`，`scale = 1.0 + 0.35 * (1.0 - elapsed/BIRTH_GLOW_SECS).max(0.0)` 当 `elapsed < BIRTH_GLOW_SECS` 否则 1.0，`push_co2(scene, p, scale)`。
  - 反应连线：每条 `reaction_links` → `Line { from, to, color: COLOR_LINK, width: 0.12, dashed: true }`。
  - 气球：`frac = delivered/198`（封顶 1）；`radius = 1.4 + 3.4*frac`；`center_z = NECK_TOP_Z + radius`；16 边形 XZ 平面 `Vec3::new(cos*radius, 0.0, center_z + sin*radius)`，填充 `COLOR_BALLOON_FILL`，16 条边 `COLOR_BALLOON_RIM` 宽 0.15；标签 `"气球 (balloon)"` 在 `(0,0,center_z + radius + 1.0)`、size 13、`COLOR_LABEL`。
  - 静态标签：intact 小苏打 > 0 时 `"小苏打 NaHCO₃ (baking soda)"` 在 `(−11.0, 0, 2.0)`；`acid_present` 时 `"柠檬酸 C₆H₈O₇ (citric acid)"` 在 `(11.0, 0, 8.5)`；`co2_produced > 0` 时 `"CO₂ (carbon dioxide)"` 在 `(3.0, 0, 15.0)`。全部 size 12、`COLOR_LABEL`。
  - `push_legend(scene)` 始终调用。
- `flight_position(flight, time, balloon_center_z, radius) -> Vec3`（钉死）：`u = ((time - spawn_time)/FLIGHT_SECS).clamp(0,1)`；`mouth = (0,0,NECK_TOP_Z + 0.4)`；
  - `u < 0.45`：`s = u/0.45`；`sway = (s*3π).sin()*0.35*(1−s)`；`(start.x*(1−s)+sway, start.y*(1−s), start.z + (mouth.z−start.z)*s)`；
  - 否则 `s = (u−0.45)/0.55`，`e = 1−(1−s)^3`，`target = (0,0,balloon_center_z − 0.35*radius)`（即 `NECK_TOP_Z + 0.65*radius`），`(0,0,mouth.z + (target.z−mouth.z)*e)`。
- `output()`：`inset = Some(InsetScene { title: INSET_TITLE.to_owned(), caption: if acid_present { INSET_CAPTION_REACTION } else { INSET_CAPTION_SODA }.to_owned(), scene: build_inset_scene(self.time, self.acid_present) })`；其余 `SimOutput { scene, inset, chart: Some(chart), histogram: None, panels: Vec::new(), readouts }`。
- `initial_view()`：`Some(CameraPreset { yaw: 0.0, pitch: 0.30, distance: 40.0, target: Vec3::new(0.0, 0.0, 13.5) })`。
- METADATA：id/title/subject/branch/tags 不变；summary/hint/note 改写为分子版（note 必须涵盖：原子颜色 C 灰/红 O/白 H/紫 Na；NaHCO₃ 与 C₆H₈O₇ 结构；真实计量 3 NaHCO₃ + 1 C₆H₈O₇ → 3 CO₂；示意上 1 勺 = 66 个 NaHCO₃ 分子、柠檬酸固定 66 个分子、最多 198 个 CO₂；水不画分子、Na⁺ 与柠檬酸根简化省略；右上角小窗是放大特写循环示意；气球随 CO₂ 分子到达而鼓起）。

**测试**

`molecules.rs`（`#[cfg(test)] mod tests`）：
- `sodium_bicarbonate_has_six_atoms_and_six_bond_lines`：`push_sodium_bicarbonate(&mut scene, Vec3::ZERO, 1.0)` → 6 球：C×1、O×3、H×1、Na×1（按颜色计数）；6 条线全为 `COLOR_BOND` 且恰 1 条 `dashed`；C 球在 (0,0,0)。
- `co2_is_linear_three_atoms_with_two_double_bonds`：3 球（C×1、O×2）；4 条线；3 个球的 z 与 y 坐标相同（直线）。
- `citric_acid_has_21_atoms_and_loses_acidic_hydrogens`：`push_citric_acid(..., 3, 1.0)` → 21 球（C6、O7、H8）、23 条线；`protons_left = 2` → 20 球（H7）、22 条线；`= 1` → 19 球、21 条线；`= 0` → 18 球（H5）、20 条线。（把场景原子按颜色计数的小工具写在测试内。）
- `legend_has_four_colored_atoms_and_labels`：`push_legend` → 4 球半径 0.40、颜色集合 = {C,O,H,Na}；4 个标签文本含 "C 碳"、"O 氧"、"H 氢"、"Na 钠"。
- `inset_soda_preview_shows_six_atom_bicarbonate`：`build_inset_scene(0.0, false)`：透明锚点 4 个（alpha == 0）+ NaHCO₃ 6 球；C 颜色球计数 == 1。
- `inset_cycle_moves_hydrogen_reforms_co2_and_rises`：`build_inset_scene(t, true)`：
  - `t = 0.12`（slot 0，p=0.05）：非锚点球 = 21 + 6 = 27；C 计数 = 7；
  - `t = 0.6`（p=0.25，转移中）：出现白色 H 球位于两条位置之间（不与任何酸 H 槽位重合），非锚点球 = 27 − 1（酸少 1 个 H）+ 1（飞行 H）= 27；`t = 1.0`（p≈0.417，变形开始）：出现半径明显小于 `RADIUS_NA*1.35` 的 Na 球（淡出中）；
  - `t = 1.8`（p=0.75，升起）：非锚点球 = 20（酸少 1 H）+ 3（CO₂）= 23，且有一个 O 球 z 高于 NaHCO₃ 锚点 z（已升起）；
  - `t = 2.3`（p≈0.958）：非锚点球 = 20（只有酸）；
  - `t = 2.4 + 0.12`（slot 1，p=0.05）：非锚点球 = 27；`slot 1` 与 `slot 0` 的差异：酸上缺失的 H 位置不同（检查距 `HO5b` 位置近的白球不存在）。
- `inset_bounds_are_stable_across_phases`：对 `acid_present = true` 的 `t ∈ {0.0, 0.36, 0.96, 1.56, 2.16, 2.5, 3.6, 5.2}` 与 `false` 的 t=0 分别算所有球心 ± 半径的 min/max（含锚点），四至稳定在锚点给定的 `[−3.01, 3.01] × [−1.21, 1.41]`（z），x/y 不变。

`reaction/mod.rs`（`#[cfg(test)] mod tests`；工具 `start_reaction`、`run_seconds`（120 步/秒）、`atom_spheres(scene)` = 半径 `> 0.0 && < 0.36` 的球、`count_color`、`balloon_span`、`readout(sim, part)`；保留不变的 `catalog_exposes_co2_balloon_next_to_mixtures`）：
- `action_order_and_repeat_are_guarded`：空瓶倒酸 & 重复加/倒只改 hint（阶段读数变提示文案、stage 不变）；未知 action → `Err(UnknownAction)`。
- `default_two_scoops_creates_132_bicarbonates`：add soda → `soda_molecules.len() == 132`、全 intact；`output()` 的 `atom_spheres` C 计数 == 132（图例球半径 0.40 不计）；stage PowderAdded；无液体多边形（无 `COLOR_LIQUID` 多边形）；无柠檬酸（不出现 21 原子团：可通过 `soda_molecules`/`acid_molecules` 内部字段断言 `acid_molecules.is_empty()`）。
- `molecular_counts_match_stoichiometry`：add soda(默认 2 勺) + pour acid → `acid_molecules.len()==66`、总 H⁺ == 198、stage Reacting；`atom_spheres` 按颜色计数：C == 132 + 66×6 = 528、O == 132×3 + 66×7 = 858、H == 132 + 66×8 = 660、Na == 132；且出现液体多边形（`COLOR_LIQUID`）。
- `reaction_timing_and_flight`：add + pour（time=0）；`step(0.04)` → `co2_produced==0`；`step(0.04)` → `co2_produced==1`、`co2_flights.len()==1`、`co2_delivered==0`；再走 `FLIGHT_SECS − 0.1`（总 2.4 s 内）`co2_delivered==0`、气球读数 `"0 %"`；再走 0.2 s → `co2_delivered>=1`；飞行数大于 0 时场景里有半径略大的 CO₂ 球（birth glow：存在 C 球半径 > 0.22，最大 ≤ 0.22×1.35+ε）。
- `balloon_grows_only_on_arrival`：add + pour；记下 t=0 的 `balloon_span`（max z == NECK_TOP_Z + 2×1.4 = 19.8）；step 到 0.1 s（已有生成未到达）气球 max z 不变；步进直到 `co2_delivered == 1`（循环 `step(1.0/120.0)` 上限 1000 次）→ 气球 max z 增加约 `2×3.4/198 ≈ 0.03434`（容差 1e-3），且 `balloon_corners` 全部 y == 0、min z == NECK_TOP_Z。
- `one_scoop_exhausts_soda_first`：滑块 1.0 → add + pour → `run_seconds(30.0)` → stage Done；`co2_produced==66`、`co2_delivered==66`；读数 气球 `"33 %"`、已生成 `"66 / 198 个"`、剩余小苏打 `"0 个 NaHCO₃"`、剩余柠檬酸 `"132 / 198 个 H⁺"`。
- `two_scoops_gives_67_percent_balloon`：默认 2 勺 → run 30 s → Done；`132/132`；气球读数 `"67 %"`；剩余小苏打 `"0 个 NaHCO₃"`；剩余柠檬酸 `"66 / 198 个 H⁺"`。
- `three_scoops_uses_everything_exactly`：滑块 3.0 → run 30 s → `198/198`；气球 `"100 %（已封顶）"`；剩余 `"0 个 NaHCO₃"`、`"0 / 198 个 H⁺"`。
- `five_scoops_is_limited_by_acid`：滑块 5.0 → run 30 s → `198/198`；气球 `"100 %（已封顶）"`；剩余小苏打 `"132 个 NaHCO₃"`（330 − 198）；剩余柠檬酸 `"0 / 198 个 H⁺"`；`atom_spheres` 的 Na 计数 == 132（剩余的完整 NaHCO₃ 分子仍在场景里）。
- `citric_acid_loses_hydrogen_one_slot_per_round`：add + pour；`while sim.reactions_done < 67 { sim.step(1.0/120.0); }` → `acid_molecules[0].protons_left == 1`、`acid_molecules[1].protons_left == 2`、其余 2；总 H⁺ == 198 − 67 = 131。
- `nearest_bicarbonate_to_acid_is_consumed_first`：add + pour（time=0）；在第一次反应前用内部数据算离 `molecule_pos(acid0)` 最近的 intact 下标 `idx`；`step(0.04); step(0.04)` → `sim.soda_molecules[idx].intact == false`，其余仍 intact。
- `reaction_link_and_acid_flash`：add + pour；`step(0.04); step(0.04)`（第一次反应）：`reaction_links.len() == 1`；`link.from` 与 `acid_hydrogen_position(molecule_pos(acid0.pos, acid0.phase, time), 0)` 接近（距离 < 1e-3）；场景有 1 条 `COLOR_LINK` 的 `dashed` 线；此时酸 0 的 C 球半径约为 `0.22 × 1.15`（找半径在 0.24..0.27 的 C 色球存在）。`run_seconds(30.0)` 到 Done 后再 `step(0.5)` → `reaction_links.is_empty()`、`acid_flash.is_empty()`，场景无 `COLOR_LINK` 线。
- `changing_scoop_param_after_adding_freezes_amount`：add（默认 2 勺，132 个）后把滑块设 5 → `soda_molecules.len()` 仍 132；run 30 s 后 `co2_produced == 132`。
- `done_state_is_stable_over_time`：3 勺 run 30 s → Done；再跑 1200 步 0.05 s：stage Done、produced/delivered 仍 198、`co2_flights.is_empty()`、读数与最后一次历史不变、所有场景坐标有限。
- `reset_clears_everything`：跑一部分后 `reset(9)`：stage Empty、`soda_molecules`/`acid_molecules`/`co2_flights`/`reaction_links`/`acid_flash` 皆空、`acid_present == false`、`reactions_done == co2_produced == co2_delivered == 0`、读数为零态（气球 `"0 %"`、`"0 / 198 个"`、`"0 个 NaHCO₃"`、`"0 / 198 个 H⁺"`）、chart 两系列各 1 个点 (0,0)。
- `same_seed_same_result`：两个模拟同 seed、同动作同步进 → `output()` 与 `history` 相等。
- `non_finite_or_zero_dt_is_ignored`：add + pour；`step(NaN/INF/0/-1)` → time 仍 0、`reactions_done == 0`、`reaction_timer == 0`；`step(1e9)` → time ≈ 0.05。
- `history_stays_bounded`：add + pour + run 200 s → `history.len() <= 600`。
- `chart_series_are_two_different_quantities`：add + pour + `run_seconds(1.0)`：`series[0].name == "CO₂ 生成 (%)"`、`series[1].name == "气球大小 (%)"`；`series_max(series[0]) > 0.0`、`series_max(series[1]) == 0.0`；`y_range == Some((0.0, 105.0))`；参考线 y == 100。
- `five_scoop_chart_stays_inside_the_plot_range`：滑块 5.0，run 30 s：两条系列所有点 `0.0 <= y <= 105.0`；末点均为 100.0（CO₂ 生成 198/198、气球 198/198）。
- `output_has_chart_and_readouts_and_inset`：5 个读数标签含 "阶段"、"气球大小"、"已生成二氧化碳"、"剩余小苏打"、"剩余柠檬酸"；`inset = Some(title == INSET_TITLE, caption 非空)`；Empty 时 caption == `INSET_CAPTION_SODA`，倒酸后 caption == `INSET_CAPTION_REACTION`。
- `empty_scene_shows_spoon_legend_and_limp_balloon`：Empty：有 `COLOR_SPOON` 多边形与线（各 ≥1）；`atom_spheres` 为空；图例球（半径 0.40）恰 4 个；气球 polygon 的 z 范围 `[17.0, 19.8]`（容差 1e-3）。
- `done_scene_keeps_liquid_and_balloon`：默认 2 勺 run 30 s：有 `COLOR_LIQUID` 多边形；无 `COLOR_SPOON` 多边形/线；气球 polygon 的 z 范围 `[17.0, 17.0 + 2*(1.4+3.4*132/198)]`（容差 1e-2）。
- `initial_view_frames_the_inflated_balloon`：`initial_view() == Some(CameraPreset { yaw: 0.0, pitch: 0.30, distance: 40.0, target: Vec3::new(0.0, 0.0, 13.5) })`。
- `flight_positions_stay_finite_and_inside_scene`：add + pour + run 2 s：场景里所有球/线坐标有限；`atom_spheres` 的 |x| ≤ 12.0、z ≤ 30.0。

（注意：`balloon_corners`/`balloon_span` 通过找 `p.color == COLOR_BALLOON_FILL` 的多边形。）

- [ ] **Step 1: 写 molecules.rs + mod.rs 与测试**（按上面钉死的接口/常量/行为/测试；可先实现再跑测试，TDD 顺序自便但报告要写清 RED/GREEN）。
- [ ] **Step 2: 验证**

Run:
```bash
cargo fmt --all -- --check && cargo clippy -p sci-sims --all-targets -- -D warnings && cargo test -p sci-sims reaction
```
Expected: `reaction::` 全部通过（molecules 6 + mod ~24，以实际为准）、0 failed、输出无警告。记录实际数入台账。

---

### Task 2: sci-app 两个 co2 无头测试改到新口径

**Files:**
- Modify: `crates/sci-app/src/simulation.rs`（只改 `co2_balloon_screen_renders_headlessly_through_full_reaction` 与 `co2_balloon_label_stays_inside_the_canvas_at_full_inflation` 两个测试，约在文件末尾；文件别处可能被声学任务改过，先读最新内容、只改这两个函数）

**Interfaces:**
- Consumes: Task 1 的 `co2_balloon`（新相机预设 distance 40 / target z 13.5；默认 2 勺 → 132 CO₂、67%、约 13 s Done；`output().inset` 为 Some；图例在画布左侧）。

- [ ] **Step 1: 更新两个测试**

`co2_balloon_screen_renders_headlessly_through_full_reaction`：
- 相机断言：yaw≈0、pitch≈0.30、`distance ≈ 40.0`、`target.z ≈ 13.5`；
- 渲染空瓶一帧；
- add_soda + pour_acid；推进 20 s（`for _ in 0..1200 { session.runner.advance(1.0/60.0); }`）；
- 读数断言：阶段含「反应结束」；气球读数含 `"67"`（默认 2 勺 132/198）；已生成读数含 `"132 / 198 个"`；
- `output.inset.as_ref().map(|i| i.title.as_str()) == Some("分子特写 (molecular close-up)")`；
- 再渲染结束态一帧；subject == Chemistry。

`co2_balloon_label_stays_inside_the_canvas_at_full_inflation`：
- 设滑块 5.0 → add + pour → 推进 20 s（1200 步 1/60）；
- 后续投影断言保持（气球标签在画布内 y>8、x 在 8..width-8；场景上下留白 > 8% 画布高、上下差 < 20% 画布高）。注意现在场景最大 z 包含气球标签与图例（图例在 z≤24，标签顶 ~27.6），min z=0；新相机 distance 40 / target z 13.5 / pitch 0.30 下应通过（预计上留白 ≈ 44 px、下留白 ≈ 53 px）。若某断言临界失败，微调该断言阈值只许放宽到物理合理值并在报告里说明，不许改相机预设。

- [ ] **Step 2: 验证**

Run:
```bash
cargo fmt --all -- --check && cargo clippy -p sci-app --all-targets -- -D warnings && cargo test -p sci-app co2_balloon
```
Expected: 2 passed；再跑 `cargo test -p sci-app` 全绿。

---

### Task 3: README 分子版改写 + 全量收尾

**Files:**
- Modify: `README.md`（只改 co2 相关段落与测试计数/覆盖清单；声学任务可能同时改 README，先读最新内容再改）

- [ ] **Step 1: 改写 README（6 处）**
  1. 目录第 16 条：改为分子版描述（瓶内 66 个柠檬酸 + 每勺 66 个 NaHCO₃ 分子，1/2/3/5 勺 → 33%/67%/100%/100% 气球，真实 3:1，198 个 CO₂ 飞进气球，右上角分子特写小窗，原子配色 C 灰 O 红 H 白 Na 紫）。
  2. 运行说明 `**第十六个模拟「小苏打与柠檬酸吹气球」**` 小节：重写要点（分子结构、真实 3:1、节拍 0.08 s、限制试剂数字：1 勺 66 个 CO₂ 33%、2 勺 132 个 67%、3 勺 198 个 100%、4–5 勺 100% 且剩 66/132 个 NaHCO₃；气球随 CO₂ 到达鼓起；小窗特写循环；读数 5 个；曲线 CO₂ 生成 vs 气球大小；原子图例）。
  3. 架构代码块 `reaction（…）` 行：改为 `reaction（molecules 球棍分子几何与绘制：NaHCO₃ / C₆H₈O₇ / CO₂、CPK 配色、图例、分子特写小窗场景；mod 小苏打+柠檬酸吹气球：真实 3:1 计量、每勺 66 个 NaHCO₃ + 66 个柠檬酸、离散反应节拍、CO₂ 分子飞行与到达驱动气球鼓起、生成 vs 到达曲线）`。
  4. `### 小苏打 + 柠檬酸吹气球（酸碱反应与限制试剂）`（或相近标题）科学依据小节：按分子版重写（3 NaHCO₃ + C₆H₈O₇ → 3 CO₂ + 柠檬酸钠 + 3 H₂O；3:1 与限制试剂；饼干/汽水毒理无需；原子颜色；1 勺=66 个分子、66 个柠檬酸、198 个 CO₂ 是示意放大；水分子不画、Na⁺/柠檬酸根省略；每 0.08 s 一次反应、飞行 2.5 s；纯示意动画不模拟真实动力学）。
  5. 开发与验证：`- <N> 个测试覆盖：` → 实际总数（以 `cargo test --workspace` 为准）；覆盖清单里气球反应那一条改写为分子版要点（分子结构原子数/颜色计数、3:1 限制试剂 1/2/3/5 勺、反应节拍与飞行、到达驱动气球、酸性 H 逐个消失、关联虚线/高亮、小窗特写循环与稳定包围盒、原子图例、重置/确定性/dt/长时间稳定、无头整屏渲染）。
  6. 若文内还有「粉末颗粒/气泡/1:1 计量/75%/约 37%」等旧口径字样，全部改掉（`grep -n "小苏打\|气球\|CO₂" README.md` 核对）。

- [ ] **Step 2: 最终验证**

Run:
```bash
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace
```
Expected: 全绿、输出无警告；测试数与 README 一致。台账记录完成；`.superpowers/sdd/2026-12-26-co2-balloon-molecular/` 保留。

---

### Task 4: 3D 玻璃瓶 + 3D 球形气球 + 到达的 CO₂ 在气球里漂浮（用户追加）

**Files:**
- Modify: `crates/sci-sims/src/reaction/mod.rs`（瓶壁 3D 旋转体、液体 3D 盘/侧面、气球改 `Sphere`、相关测试改写）
- Modify: `crates/sci-app/src/simulation.rs`（只改 `co2_balloon_label_stays_inside_the_canvas_at_full_inflation` 里的场景包围盒扫描：把 `scene.spheres` 也纳入 min_z/max_z）
- Modify: `README.md`（只把该模拟的瓶子/气球描述改成 3D 玻璃瓶 / 3D 球形气球；可 grep `气球` / `瓶` 找相关句子）
- 不动 `.superpowers/` 台账（控制器写）。

**Interfaces:**
- Consumes: Task 1 的 `reaction/mod.rs` 常量（`BOTTLE_HALF_W 8.5`、`BOTTLE_BODY_TOP 13.5`、`NECK_HALF_W 1.6`、`NECK_TOP_Z 17.0`、`LIQUID_TOP_Z 10.5`、`BALLOON_RADIUS_MIN 1.4`、`BALLOON_RADIUS_GAIN 3.4`、`BALLOON_LABEL_GAP 1.0`、`COLOR_GLASS`、`COLOR_LIQUID`、`COLOR_BALLOON_FILL`）与 `add_scene`。
- Produces: 3D 玻璃瓶线框（112 条 `COLOR_GLASS` 线：3 圈 32 段圆环 + 8 条瓶身竖线 + 8 条肩部斜线）、液面 XY 圆盘 + 12 片半透明侧面四边形 + 液面圆环（32 条 `COLOR_GLASS` 线）、气球 `Sphere`（半径 = 1.4+3.4×frac，圆心 `(0,0,NECK_TOP_Z+radius)`，色 `COLOR_BALLOON_FILL`）；删除旧 2D 液体 XZ 多边形、16 边形气球多边形与 `COLOR_BALLOON_RIM` 边线、`BALLOON_SIDES`、`COLOR_BALLOON_RIM` 常量。相机预设不变（yaw 0 / pitch 0.30 / distance 40 / target (0,0,13.5)）。

**几何（钉死）**
- 辅助 `fn push_ring(scene: &mut Scene3D, z: f32, radius: f32, color: Rgba, width: f32)`：32 段闭合 XY 圆环，线段 `from=(r cos a_i, r sin a_i, z)`、`to=(r cos a_{i+1}, r sin a_{i+1}, z)`。
- 瓶壁（始终画）：`push_ring(scene, 0.0, 8.5, COLOR_GLASS, 0.22)`、`push_ring(scene, 13.5, 8.5, COLOR_GLASS, 0.22)`、`push_ring(scene, 17.0, 1.6, COLOR_GLASS, 0.22)`；8 个角度 `a = i/8·TAU`：
  - 竖线 `(8.5 cos a, 8.5 sin a, 0) → (8.5 cos a, 8.5 sin a, 13.5)`，`COLOR_GLASS`，宽 0.18；
  - 肩线 `(8.5 cos a, 8.5 sin a, 13.5) → (1.6 cos a, 1.6 sin a, 17.0)`，`COLOR_GLASS`，宽 0.18。
  - 合计 `COLOR_GLASS` 线 = 3×32 + 16 = 112 条（无液体时）。
- 液体（`acid_present` 时）：
  - 液面圆盘 `Polygon`：32 个角 `(8.35 cos a, 8.35 sin a, 10.5)`，颜色 `COLOR_LIQUID`（半透明）。
  - 液面圆环：`push_ring(scene, 10.5, 8.35, COLOR_GLASS, 0.15)`（+32 条 `COLOR_GLASS` 线 → 有液体时共 144 条）。
  - 12 片竖直侧面四边形（`i in 0..12`，`a0 = i/12·TAU`，`a1 = (i+1)/12·TAU`）：`Polygon` 角 `(8.35 cos a0, 8.35 sin a0, 0.2)`、`(8.35 cos a1, 8.35 sin a1, 0.2)`、`(8.35 cos a1, 8.35 sin a1, 10.5)`、`(8.35 cos a0, 8.35 sin a0, 10.5)`，颜色 `Rgba::with_alpha(250, 240, 200, 36)`。液体多边形总数 = 13（1 圆盘 + 12 侧面）。
  - 原有的单个 XZ 液体多边形删除。
- 气球：`scene.spheres.push(Sphere { center: Vec3::new(0.0, 0.0, NECK_TOP_Z + radius), radius, color: COLOR_BALLOON_FILL })`；不再 push 气球多边形、气球边线。气球标签 `at = (0.0, 0.0, NECK_TOP_Z + 2.0*radius + BALLOON_LABEL_GAP)` 不变。`COLOR_BALLOON_FILL` 改为 `Rgba::with_alpha(252, 165, 165, 200)`。
- 其他（分子、粒子连线、图例、勺子、标签、`flight_position`）不变；勺碗可保持现状。
- 注意 `atom_spheres` 测试工具（半径 `> 0.0 && < 0.36`）自动排除气球球（半径 ≥ 1.4）与图例球（0.40）。

**测试（mod.rs tests 更新/新增）**
- 删除 `balloon_corners`/`balloon_span` 基于多边形气球的辅助函数，改用 `fn balloon_sphere(scene) -> &Sphere`（按 `color == COLOR_BALLOON_FILL` 找）。
- `empty_scene_shows_spoon_legend_and_limp_balloon`：气球球 `radius ≈ 1.4`（容差 1e-4）、`center == (0, 0, 17.0 + 1.4)`；`COLOR_GLASS` 线数 == 112；`COLOR_LIQUID` 多边形数 == 0；勺子、图例断言保留。
- `balloon_grows_only_on_arrival`：add+pour；t=0 气球半径 1.4；step 到 0.1 s 半径仍 1.4（未到达不鼓）；循环 `step(1.0/120.0)` 直到 `co2_delivered == 1` → 半径 ≈ `1.4 + 3.4/198`（容差 1e-4）、`center.z ≈ 17.0 + radius`、`center.x == 0.0 && center.y == 0.0`。
- `done_scene_keeps_liquid_and_balloon`：默认 2 勺 run 30 s：气球球半径 ≈ `1.4 + 3.4*132.0/198.0`（容差 1e-2）、`center.z ≈ 17.0 + radius`；`COLOR_GLASS` 线数 == 144；`COLOR_LIQUID` 多边形数 == 13；无 `COLOR_SPOON` 多边形/线。
- 新 `bottle_is_three_dimensional`：Empty 场景里 `COLOR_GLASS` 线中：存在 y 分量非零的线（|from.y| > 1.0 且 |to.y| > 1.0，如圆环段）/ 存在 8 条从 z≈13.5 到 z≈17.0 的肩线 / `COLOR_GLASS` 线段端点覆盖 z 三档 0.0、13.5、17.0（容差 1e-3）；所有坐标有限。
- 新 `liquid_is_three_dimensional`：add+pour：液体多边形（`color` 的 r==250 && g==240 && b==200 的两类 alpha 都算）数 == 13；其中恰 1 个多边形所有角 z ≈ 10.5 且 y 不全为 0（液面圆盘）；12 个侧面四边形各有两个角 z ≈ 0.2 与两个角 z ≈ 10.5 且 y 不全为 0。
- `simulation.rs` 的 `co2_balloon_label_stays_inside_the_canvas_at_full_inflation`：包围盒扫描除 polygons/lines 外也扫 `scene.spheres`（`min_z = min(center.z - radius)`，`max_z = max(center.z + radius)`）；其余断言不变（预期上留白 ≈ 58 px、下留白 ≈ 53 px，均 > 8% 且差 < 20%）。若因真实投影使上下均衡断言临界失败，只允许把「上下留白差」阈值放宽到物理合理值并在报告说明，不改相机预设 / 气球尺寸。

**气球内 CO₂ 漂浮（用户追加：「CO2 在气球里面也可以漂」）**

- 到达的 CO₂ 不再消失，而是留在气球里慢慢漂：新增状态 `balloon_co2: Vec<BalloonCo2>`，
  `struct BalloonCo2 { slot: Vec3, phase: f32 }`（`slot` 是单位球内一点、|slot| ≤ 0.72）。
- 每个 `Co2Flight` 增加 `slot: Vec3` 与 `phase: f32`：在生成时（`react_once`）用 `rng` 确定性地生成
  （球坐标：`u = rng.unit_f32()`、`theta = rng.unit_f32()*TAU`、`cos_phi = -1.0 + 2.0*rng.unit_f32()`；
  `r = u.cbrt() * 0.72`；`slot = (r*sqrt(1-cos_phi²)*cos(theta), r*sqrt(1-cos_phi²)*sin(theta), r*cos_phi)`；
  `phase = rng.unit_f32()*TAU`）。
- 飞行目标点改为 `target = (0, 0, center_z) + slot * radius`（`center_z = NECK_TOP_Z + radius`，`radius` 为当前气球半径；
  飞行中每帧随半径变化，分子正好落在自己的漂浮位）。
- 到达（`time >= spawn_time + FLIGHT_SECS`）：移除飞行、`co2_delivered += 1`（封顶 198），并把该飞行的
  `(slot, phase)` 推入 `balloon_co2`。
- 漂浮位置（`output()` 解析计算）：`pos = (0, 0, center_z) + slot*radius + radius*Vec3::new(
  0.06*(t*0.9 + phase).sin(), 0.06*(t*1.1 + phase*1.3).sin(), 0.06*(t*1.0 + phase*0.7).cos())`
  （`t = time as f32`；|偏移| ≤ 0.72+0.104 < 1，始终在气球内）；用 `push_co2(scene, pos, BALLOON_CO2_SCALE)` 画，
  常量 `BALLOON_CO2_SCALE = 0.65`（气球里较小，像气体微粒）。
- 重置清空 `balloon_co2`；`same_seed_same_result` 覆盖（rng 序列一致）。
- 测试：
  - `arrived_co2_stays_and_drifts_inside_balloon`：1 勺 add+pour，步进直到 `co2_delivered == 1`：
    `balloon_co2.len() == 1`；气球球心 `(0,0,17+radius)`；该 CO₂ 的三颗原子球（C 色 + 2 O 色，半径 ≤ 0.22*0.65+ε）
    与球心距离 `< radius`；记录这些原子位置，再 `run_seconds(0.5)`：位置发生变化（至少一个原子位移 > 1e-3）
    且新位置与球心的距离仍 < radius；总原子计数自洽：`atom_spheres` 中 C 色球数 == intact 小苏打数 + 66*6
    + 飞行中 CO₂ 数 + `balloon_co2.len()`（找一个只有 1 个漂浮 CO₂、飞行数确定的时刻：比如 1 勺跑到
    `co2_delivered == 1` 且记下 flights.len()` 后立刻断言）。
  - `five_scoops_all_fly_into_balloon_and_stay_in_it`：5 勺 run 30 s 到 Done：`co2_delivered == 198`、
    `balloon_co2.len() == 198`、所有 `slot` 长度 ≤ 0.72 + 1e-3；场景所有球坐标有限。
  - `reset_clears_everything` 追加断言 `balloon_co2.is_empty()`。
  - 其余既有测试里使用 `Co2Flight` 构造/字段的地方同步补 `slot`/`phase`。

- [ ] **Step 1: 实现 3D 瓶与球形气球并更新测试**（README 同步改瓶/气球 3D 描述）。
- [ ] **Step 2: 验证**

Run:
```bash
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace
```
Expected: 全绿（sci-sims reaction 测试数与 sci-app 计数以实际为准；如 README 测试总数变化则同步更新 README 的测试数）。

---

### Task 5: 反应后 Na⁺ 留在溶液里漂 + 图例球与文字分开 + 小窗特写里的 Na⁺（用户追加）

**Files:**
- Modify: `crates/sci-sims/src/reaction/mod.rs`（`na_ions` 状态/渲染/测试、METADATA note 改写）
- Modify: `crates/sci-sims/src/reaction/molecules.rs`（`push_legend` 位置；`build_inset_scene` 里 Na 变成留在小窗里的 Na⁺ 离子不算淡出；锚点放大）
- Modify: `README.md`（该模拟相关：Na⁺ 留在溶液里漂、柠檬酸根留下、水不画；图例）
- 不动 `.superpowers/` 台账。

**需求（钉死）**
1. **Na⁺ 留在溶液里漂**：每完成一次反应（`react_once`），被消耗 NaHCO₃ 的位置处新增一个 Na⁺ 离子（不再「消失省略」）：
   - 新状态 `struct SodiumIon { pos: Vec3, phase: f32 }`，字段 `na_ions: Vec<SodiumIon>`；`react_once` 在生成 flight 的 slot/phase 之后再取 `phase = rng.unit_f32()*TAU`，`na_ions.push(SodiumIon { pos: p, phase })`（`p` 即该小苏打当时的 `molecule_pos`）。
   - 渲染（`add_scene`）：每个离子画一个球 `Sphere { center: pos + Vec3::new(0.25*(t*0.8+phase).sin(), 0.25*(t*0.7+phase*1.3).sin(), 0.2*(t*0.9+phase*0.7).cos()), radius: RADIUS_NA, color: COLOR_SODIUM }`（`t = time as f32`；`RADIUS_NA`/`COLOR_SODIUM` 从 `molecules` 引入，`pub(crate)`）。无键线。位置仍在瓶内（小苏打 z ∈ [0.55,2.5] ± 0.2；半径 + 0.25 < 8.5）。
   - 重置清空 `na_ions`。钠原子守恒：任意时刻场景里 Na 色原子球总数 == 初始小苏打数（intact 小苏打各带 1 个 Na + 每个 Na⁺ 1 个）。
   - METADATA note 改写：去掉「Na⁺ 省略」的说法，改为「Na⁺ 留在溶液里漂；柠檬酸失去 3 个酸性 H 后变成柠檬酸根留在溶液里；生成的水不画分子」；其余口径不变。
2. **图例球与文字分开**（用户反馈重合）：`push_legend` 球心 x = −28.0（不变 y=0、z 行 24.0/21.8/19.6/17.4、半径 0.40），标签锚点 x = −24.0（同一 z、size 13.0）。测试断言标签 x − 球心 x == 4.0（≥ 3.5）。
3. **小窗特写里的 Na⁺**：`build_inset_scene` 中 Na 不再随「其余原子淡出」，而是变成留在小窗里的 Na⁺ 离子：
   - 透明锚点改为 `(±3.2, 0.0, −1.5)` 与 `(±3.2, 0.0, 1.5)`（半径 0.01、alpha 0），包围盒变为 x ∈ [−3.21, 3.21]、z ∈ [−1.51, 1.51]。
   - 自由 Na⁺ 目标位置 = `NaHCO₃锚点 + (1.05, 0.0, −0.55)`（即 (2.65, 0, −1.05)，含半径 0.351 仍在锚点盒内）。
   - 各阶段：
     - `p < 0.15`：不变（完整 NaHCO₃ 含 Na）；
     - `0.15 ≤ p < 0.40`：转移 H，不变（Na 仍在 NaHCO₃ 里）；
     - `0.40 ≤ p < 0.65`（`q = (p−0.40)/0.25`）：保留 C、O_top、O_right 变形成 CO₂（同 Task 1）；**Na 从 `(0.86, −0.20)` 线性滑到 `(1.05, −0.55)`（相对 NaHCO₃ 锚点），半径保持满值 `RADIUS_NA*INSET_SCALE`，不再缩小；它与 O_right 的键从 q>0 起不再画**；H_left、O_left 仍按 (1−q) 缩小淡出；
     - `0.65 ≤ p < 0.90`：CO₂ 升起淡出（同 Task 1）；**Na⁺ 离子留在 `NaHCO₃锚点 + (1.05, 0, −0.55)`，满半径、不淡出**；酸隐藏 `slot` 号 H；
     - `0.90 ≤ p < 1.0`：酸（隐藏 `slot` H）+ **Na⁺ 离子** + 锚点（旧的 Na⁺ 保留到本周期结束；下一周期 p<0.15 起重新从完整 NaHCO₃ 开始）。

**测试**
- `molecules.rs`：
  - `legend_has_four_colored_atoms_and_labels` 追加：每个标签 `at.x − sphere.center.x == 4.0`（容差 1e-6）、球心 x == −28.0、标签 x == −24.0。
  - `inset_soda_preview_shows_six_atom_bicarbonate`：不变（6 球 + 4 锚点）。
  - `inset_cycle_moves_hydrogen_reforms_co2_and_rises` 更新非锚点球数：t=0.12 → 27；t=0.6 → 27；t=1.0（q≈0.067）：26（酸 20 + 6），且 Na 球半径仍 ≈ `RADIUS_NA*1.35`（满值，未缩小），H_left/O_left 半径小于满值；t=1.8（p=0.75）：**24**（酸 20 + CO₂ 3 + Na⁺ 1）；t=2.3（p≈0.958）：**21**（酸 20 + Na⁺ 1）；t=2.52 → 27。
  - `inset_bounds_are_stable_across_phases`：期望 x ∈ [−3.21, 3.21]、z ∈ [−1.51, 1.51]（四至不随相位变化）。
- `mod.rs`：
  - 新 `sodium_ions_stay_in_solution`：默认 2 勺 add+pour：反应前 Na 色球数 == 132；`step(0.04); step(0.04)` 后 `na_ions.len()==1`、Na 色球数仍 == 132（守恒：131 个小苏打 + 1 个 Na⁺）；`run_seconds(30.0)` 到 Done：`na_ions.len()==132`、Na 色球数 == 132；每个离子 `(x²+y²).sqrt() <= 7.5`、`0.25 <= z <= 2.9`；记下位置，`run_seconds(0.5)` 后至少一个离子位移 > 1e-3 且仍在瓶内。
  - 更新 `five_scoops_is_limited_by_acid`：Done 时 Na 色球数 == **330**（132 个完整 NaHCO₃ + 198 个 Na⁺ 离子），`na_ions.len() == 198`。
  - `reset_clears_everything` 追加 `na_ions.is_empty()`。
  - 其它按旧口径断言 Na 数的测试（如 `molecular_counts_match_stoichiometry` 在反应前 Na==132 不变）核对后保留。
- README：该模拟段落补「Na⁺ 留在溶液里漂、柠檬酸根留在溶液里、水不画分子」；图例/小窗描述同步；测试计数 + 覆盖清单（分子版那一条补 Na⁺ 守恒与 Na⁺ 漂浮/小窗 Na⁺/图例间距）更新为实际总数。

- [ ] **Step 1: 实现并更新测试**
- [ ] **Step 2: 验证**

Run:
```bash
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace
```
Expected: 全绿；README 测试计数与 `cargo test --workspace` 一致。
