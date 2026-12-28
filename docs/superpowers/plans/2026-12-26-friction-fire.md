# 摩擦生火（钻木取火）模拟 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 在科学模拟平台新增第 15 个模拟「摩擦生火·钻木取火」：按住画布拖动搓木棍，摩擦做功升温 → 冒烟 → 出火种 → 吹气点燃火绒。

**Architecture:** 新模块 `sci-sims/src/fire/`（单文件 `mod.rs`，含模型 + 场景输出 + 单元测试），实现 `sci_core::Simulation`；`catalog()` 登记后 UI（参数面板/图表/读数/主菜单卡片）自动生效；`sci-app` 补主菜单分组测试与 headless 整屏测试；README 增补文档。

**Tech Stack:** Rust (edition 2024)、sci-core 契约（`Simulation`/`SimOutput`/`ParamSet`/`SimRng`）、egui 平台既有绘图原语（spheres/lines/polygons/chart/readouts）。

**Spec:** `docs/superpowers/specs/2026-12-26-friction-fire-design.md`

## Global Constraints

- 本目录**不是 git 仓库**：所有任务不做 commit；验证一律跑
  `cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`
  （README「开发与验证」三连）。
- workspace lints：`unsafe_code = "forbid"`、`clippy::all = deny`；`sci-sims` 非测试代码禁用
  `unwrap/expect/panic/todo/unimplemented`（crate 级 `cfg_attr` 已配置）——`ParamSet::new(...)`
  用 `.unwrap_or_default()`（照 `earth/delta.rs` 先例），测试代码里 `unwrap` 可用。
- 不新增任何依赖；`sci-sims` 只依赖 `sci-core` + `rand`。
- 面向孩子的所有文字用「中文术语 (English term)」格式；代码标识符与 doc comment 用英文。
- 模拟必须确定性：同 seed 同输入序列 → 逐位一致；所有输出数值有限。
- 模拟数据流：`step(dt)` 推进模型（`dt` 需 `dt.min(0.05)` 防大步长），`output()` 只读状态产纯数据。

## Review Focus

Spec 暗示但常规路径测试不到的输入（每行已挂到所属任务的测试）：

1. **极端/非有限拖动输入**（NaN、一帧几万 px）——期望：非有限分量被忽略、温度保持有限有界，
   不 panic 不 NaN → Task 1 `non_finite_drag_is_ignored` + `extreme_rubbing_stays_finite`。
2. **没有火种时狂点吹气**——期望：永远点不着（`lit` 恒 false）、火种累计吹气时间不受影响，
   读数提示「吹气无效」→ Task 1 `blow_without_ember_does_not_light`。
3. **火种存续与温度解耦**——温度掉回阈值以下后火种不应瞬间消失，仍可吹燃，直到
   `EMBER_LIFE_S` 耗尽 → Task 1 `ember_survives_cooling_and_can_still_light`。
4. **transport 重置后一切归零**（火焰熄灭、温度回 20°C、做功 0、历史只剩 1 点）→
   Task 1 `reset_clears_everything`。
5. **长时间连续运行**（搓几分钟不松手）→ 历史点数有界、数值有限 →
   Task 1 `history_stays_bounded`。

---

### Task 1: fire 模块——物理模型、阶段状态机、图表与读数（无场景绘制）

**Files:**
- Create: `crates/sci-sims/src/fire/mod.rs`
- Modify: `crates/sci-sims/src/lib.rs`（只加 `pub mod fire;`）

**Interfaces:**
- Consumes: `sci_core::{Simulation, SimMetadata, SimOutput, SimDescriptor, ParamSet, ParamSpec, ParamSpec 参数, ActionSpec, Chart, Series, ReferenceLine, Readout, Rgba, CameraPreset, SimRng, SimError, Subject, Vec3}`（全部已存在于 sci-core）。
- Produces（Task 2/3/4 依赖）：
  - `pub struct FireDrillSim`，`impl FireDrillSim { pub fn new() -> Self }` + `impl Default`
  - `pub(crate) const METADATA: SimMetadata`（见下，Task 3 登记用）
  - `pub fn descriptor() -> SimDescriptor`（照 `water/mod.rs` 的写法）
  - 字段（Task 2 场景渲染按这些状态画）：`temp_c: f64`、`ember: Option<EmberState>`、
    `lit: bool`、`char_amount: f64`（0..=1 木屑量）、`blow_timer: f64`、
    `no_ember_hint_timer: f64`、`rub_speed: f64`、`work_j: f64`、`time: f64`
  - `pub(crate) struct EmberState { life: f64 }`
  - 常量：`SMOKE_TEMP_C = 180.0`、`EMBER_TEMP_C = 300.0`、`COLOR_EMBER = Rgba::rgb(255,120,40)`、
    `COLOR_SMOKE_RGB = (148,163,184)`（`pub(crate) const`，Task 2 测试按颜色找球）、
    `COLOR_FLAME_OUTER = Rgba::rgb(249,115,22)`、`COLOR_FLAME_GLOW = Rgba::rgb(251,146,60)`

**模型常数（全部钉死，调试目标：默认压力下约 8–10 秒中速搓动出火种）：**

```rust
const AMBIENT_C: f64 = 20.0;
const FRICTION_MU: f64 = 0.35;      // 摩擦系数（示意值）
const HEAT_CAPACITY: f64 = 1.2;     // J/°C
const COOL_RATE: f64 = 0.055;       // 牛顿冷却比例系数 /s
const EMBER_LIFE_S: f64 = 20.0;     // 火种闷烧寿命（不吹气）
const BLOW_BOOST_S: f64 = 0.6;      // 每次点击「吹气」补的秒数
const BLOW_HEAT_RATE: f64 = 120.0;  // 吹气时升温速率 °C/s
const BLOW_IGNITE_S: f64 = 2.4;     // 点燃火绒需要的累计吹气秒数
const PX_TO_ANGSTROM: f32 = 0.25;   // 拖动像素 → 搓动距离
const HISTORY_SAMPLE_DT: f64 = 0.25;
const HISTORY_MAX_POINTS: usize = 600;
const PARAM_PRESSURE: &str = "pressure";
```

**METADATA（钉死文案）：**

```rust
pub(crate) const METADATA: SimMetadata = SimMetadata {
    id: "fire_drill",
    title: "摩擦生火·钻木取火 (Fire by Friction)",
    subject: Subject::Physics,
    branch: "热学 (Thermal Physics)",
    tags: &["摩擦做功 (friction work)", "钻木取火 (fire drill)", "燃烧三要素 (fire triangle)"],
    summary: "按住画布来回拖动搓木棍 (fire drill)，看看摩擦做功 (friction work) 怎样让接触点升温、冒烟、出火种 (ember)，再吹气 (blow) 补氧气把火绒点燃。",
    hint: "按住左键在画布上**来回拖动**就是在搓火棍：拖得越快越久，接触点升温越快；「用力大小 (pressure)」滑块控制压力。温度超过约 180°C 会冒烟 (smoke)，超过约 300°C 缺口处的木屑炭化出**火种 (ember)**；这时点「吹气 (blow)」按钮补氧气，连续吹约 2–3 秒就能点燃旁边的火绒束 (tinder)。停手不搓会慢慢降温，火种久不吹气会闷熄——记住燃烧三要素：可燃物、氧气、着火点！",
    note: "小知识：摩擦生热的本质是**克服摩擦力做功，机械能转化为内能**——搓动距离越长、压力越大，产生的热量越多（Q = μ·F·d）。钻木取火正是远古人类利用这条原理：搓到木头炭化 (~300°C) 产生火种，火种是保持高温的小炭堆，**吹气补充氧气**让它达到火绒的着火点，火绒（可燃物）就被点燃——燃烧三要素 (fire triangle)：可燃物、氧气、着火点，缺一不可。没有火种光吹气是吹不出火的。教学简化：冒烟/火种温度阈值为示意值（真实木材炭化点约 250–350°C，钻木取火通常需数分钟，这里压缩到约 10 秒）；火焰为示意动画，不模拟燃烧化学反应与火势蔓延。",
    canvas_hint: "按住左键来回拖动搓火棍 · Shift/右键拖拽旋转视角 · 滚轮缩放 · 双击复位",
};
```

**状态机与物理（`step(dt)` 内的推进顺序，`dt` 先 `dt.min(0.05)`）：**

1. 结算搓动：`let px = self.pending_rub_px; self.pending_rub_px = 0.0;`
   `let dx = (px * PX_TO_ANGSTROM) as f64;`（`pressure` 读参数并 clamp 到 0.5..3.0、非有限回退默认 1.0）
   `let work = pressure * FRICTION_MU * dx; self.work_j += work; self.temp_c += work / HEAT_CAPACITY;`
   搓速读数低通滤波：`let instant = dx / dt.max(1e-3); self.rub_speed += (instant - self.rub_speed) * (1.0 - (-dt / 0.2).exp());`
2. 吹气：`if self.blow_timer > 0.0 { self.blow_timer -= dt; if self.ember.is_some() { self.temp_c += BLOW_HEAT_RATE * dt; self.blow_total += dt; if self.blow_total >= BLOW_IGNITE_S { self.lit = true; } } }`
   `self.no_ember_hint_timer` 同步递减。
3. 冷却（恒开）：`self.temp_c += (AMBIENT_C - self.temp_c) * COOL_RATE * dt;`
4. 火种：`if self.temp_c >= EMBER_TEMP_C && self.ember.is_none() { self.ember = Some(EmberState { life: EMBER_LIFE_S }); }`；
   `if let Some(ember) = &mut self.ember { ember.life -= dt * if self.blow_timer > 0.0 { 0.25 } else { 1.0 }; if ember.life <= 0.0 { self.ember = None; } }`
   木屑：`if self.temp_c > SMOKE_TEMP_C { self.char_amount = (self.char_amount + dt * 0.15).min(1.0); }`
5. 采样历史：`sample_timer` 累计到 `HISTORY_SAMPLE_DT` 时 push `[time, temp_c]`，超 600 弹头。

`drag()`（屏幕水平为主，camera 轴不用，参数保留下划线）：

```rust
fn drag(&mut self, drag_pixels: [f32; 2], _camera_right: Vec3, _camera_forward: Vec3) {
    let (dx, dy) = (drag_pixels[0], drag_pixels[1]);
    if dx.is_finite() { self.pending_rub_px += dx.abs(); }
    if dy.is_finite() { self.pending_rub_px += 0.5 * dy.abs(); }
}
```

`trigger_action("blow")`：`if self.ember.is_some() { self.blow_timer += BLOW_BOOST_S; } else { self.no_ember_hint_timer = 1.5; }`，返回 `Ok(())`；未知 id 返回 `SimError::UnknownAction`。`ACTIONS: [ActionSpec { id: "blow", label: "吹气 (blow)", description: "给火种 (ember) 补充氧气 (oxygen)：连续吹约 2–3 秒点燃火绒束 (tinder)；没有火种时吹气无效" }]`。

阶段函数（私有，返回 `&'static str`，顺序即优先级）：

```rust
fn stage_label(&self) -> &'static str {
    if self.lit { "生火成功！(lit)" }
    else if self.ember.is_some() { "有火种了！(ember)" }
    else if self.temp_c > SMOKE_TEMP_C { "冒烟 (smoking)" }
    else if self.rub_speed > 5.0 { "搓动中 (rubbing)" }
    else { "等待搓动 (idle)" }
}
```

读数（5 个，label→value 格式钉死）：`阶段 (stage)`→stage_label；`接触点温度 (temperature)`→`{:.0} °C`；`累计摩擦做功 (work done)`→`{:.0} J`；`搓动速度 (rub speed)`→`{:.0} Å/s`；`吹气 (blow)`→ 依次判断：lit→`已点燃 (lit)`；`blow_timer > 0 && ember.is_some()`→`吹气中！补氧气 (blowing)`；`no_ember_hint_timer > 0`→`没有火种，吹气无效 (no ember)`；否则→`未吹气 (not blowing)`。

图表：title `摩擦生火：接触点温度`，x `时间 (s)`，y `温度 (°C)`，一条 series `接触点温度`（`Rgba::rgb(251,146,60)`，points 取 history），参考线 `(180.0, "冒烟 ~180 °C", Rgba::rgb(148,163,184))`、`(300.0, "火种 ~300 °C", Rgba::rgb(239,68,68))`，`y_range: Some((0.0, 600.0))`。

`initial_view()`：`Some(CameraPreset { yaw: 0.0, pitch: 0.30, distance: 48.0, target: Vec3::new(0.0, 0.0, 7.0) })`（正面视角）。

`reset(seed)`：全字段归零/归默认（temp=AMBIENT_C、work=0、lit=false、ember=None、char=0、history 只含 `[0.0, AMBIENT_C]`），`rng = SimRng::from_seed(seed)`；Task 2 的木屑布局也在这里预生成。

Task 1 的 `output()`：`scene: Scene3D::default()`（Task 2 填充），其余（chart/readouts）如上。

- [ ] **Step 1: 写失败测试**——新建 `crates/sci-sims/src/fire/mod.rs`，先只写 `tests` 模块（文件其余部分留到 Step 4；tests 引用的类型/常量在同一文件，编译失败即测试失败）：

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use sci_core::Simulation;

    fn rub_frame(sim: &mut FireDrillSim, px: f32) {
        sim.drag([px, 0.0], Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, -1.0, 0.0));
        sim.step(1.0 / 120.0);
    }

    fn rub_to_ember(sim: &mut FireDrillSim) {
        for _ in 0..600 {
            rub_frame(sim, 20.0);
        }
    }

    #[test]
    fn rubbing_heats_then_produces_ember() {
        let mut sim = FireDrillSim::new();
        rub_to_ember(&mut sim);
        assert!(sim.temp_c >= EMBER_TEMP_C, "temp {}", sim.temp_c);
        assert!(sim.ember.is_some());
        assert!(sim.char_amount > 0.0);
    }

    #[test]
    fn stopping_rubbing_cools_toward_ambient() {
        let mut sim = FireDrillSim::new();
        rub_to_ember(&mut sim);
        let hot = sim.temp_c;
        for _ in 0..120 * 60 {
            sim.step(1.0 / 120.0); // 静置 60 s
        }
        assert!(sim.temp_c < hot);
        assert!((sim.temp_c - AMBIENT_C).abs() < 5.0, "temp {}", sim.temp_c);
    }

    #[test]
    fn blow_without_ember_does_not_light() {
        let mut sim = FireDrillSim::new();
        for _ in 0..400 {
            rub_frame(&mut sim, 6.0); // 升温但到不了火种阈值
        }
        assert!(sim.ember.is_none());
        for _ in 0..20 {
            sim.trigger_action("blow").unwrap();
            for _ in 0..36 {
                sim.step(1.0 / 120.0);
            }
        }
        assert!(!sim.lit);
        assert_eq!(sim.blow_total, 0.0, "没有火种时吹气不累计点燃进度");
        assert!(sim.output().readouts.iter().any(|r| r.value.contains("吹气无效")));
    }

    #[test]
    fn blowing_an_ember_lights_the_fire() {
        let mut sim = FireDrillSim::new();
        rub_to_ember(&mut sim);
        assert!(sim.ember.is_some());
        let mut elapsed = 0.0;
        while !sim.lit && elapsed < 10.0 {
            sim.trigger_action("blow").unwrap();
            for _ in 0..36 {
                sim.step(1.0 / 120.0);
            }
            elapsed += 0.3;
        }
        assert!(sim.lit, "连续吹约 2.4 s 应点燃火绒");
        assert!(sim.output().readouts.iter().any(|r| r.value.contains("生火成功")));
    }

    #[test]
    fn ember_survives_cooling_and_can_still_light() {
        let mut sim = FireDrillSim::new();
        rub_to_ember(&mut sim);
        for _ in 0..120 * 10 {
            sim.step(1.0 / 120.0); // 静置 10 s：温度掉回阈值下，火种还在
        }
        assert!(sim.temp_c < EMBER_TEMP_C);
        assert!(sim.ember.is_some(), "火种存续期与温度解耦");
        while !sim.lit {
            sim.trigger_action("blow").unwrap();
            for _ in 0..36 {
                sim.step(1.0 / 120.0);
            }
        }
        assert!(sim.lit);
    }

    #[test]
    fn ember_smolders_out_without_blowing() {
        let mut sim = FireDrillSim::new();
        rub_to_ember(&mut sim);
        for _ in 0..120 * 22 {
            sim.step(1.0 / 120.0); // 超过 EMBER_LIFE_S
        }
        assert!(sim.ember.is_none());
        assert!(!sim.lit);
    }

    #[test]
    fn reset_clears_everything() {
        let mut sim = FireDrillSim::new();
        rub_to_ember(&mut sim);
        sim.trigger_action("blow").unwrap();
        sim.reset(7);
        assert_eq!(sim.temp_c, AMBIENT_C);
        assert_eq!(sim.work_j, 0.0);
        assert!(sim.ember.is_none());
        assert!(!sim.lit);
        assert_eq!(sim.char_amount, 0.0);
        assert_eq!(sim.history.len(), 1);
        assert_eq!(sim.output().readouts[0].value, "等待搓动 (idle)");
    }

    #[test]
    fn same_seed_same_result() {
        let mut a = FireDrillSim::new();
        let mut b = FireDrillSim::new();
        a.reset(7);
        b.reset(7);
        for _ in 0..400 {
            rub_frame(&mut a, 17.0);
            rub_frame(&mut b, 17.0);
        }
        assert_eq!(a.temp_c, b.temp_c);
        assert_eq!(a.work_j, b.work_j);
        assert_eq!(a.history, b.history);
    }

    #[test]
    fn non_finite_drag_is_ignored() {
        let mut sim = FireDrillSim::new();
        sim.drag([f32::NAN, f32::INFINITY], Vec3::ZERO, Vec3::ZERO);
        sim.step(1.0 / 120.0);
        assert_eq!(sim.work_j, 0.0);
    }

    #[test]
    fn extreme_rubbing_stays_finite() {
        let mut sim = FireDrillSim::new();
        sim.drag([100_000.0, 0.0], Vec3::ZERO, Vec3::ZERO);
        sim.step(1.0 / 120.0);
        assert!(sim.temp_c.is_finite());
        assert!(sim.temp_c < 100_000.0);
    }

    #[test]
    fn history_stays_bounded() {
        let mut sim = FireDrillSim::new();
        for _ in 0..120 * 120 {
            rub_frame(&mut sim, 20.0); // 连搓 2 分钟
        }
        assert!(sim.history.len() <= HISTORY_MAX_POINTS);
        assert!(sim.temp_c.is_finite());
        assert!(sim.work_j.is_finite());
    }

    #[test]
    fn unknown_action_is_rejected() {
        let mut sim = FireDrillSim::new();
        assert!(sim.trigger_action("shake").is_err());
        assert!(sim.trigger_action("blow").is_ok());
    }

    #[test]
    fn output_has_chart_and_readouts_before_scene_exists() {
        let sim = FireDrillSim::new();
        let out = sim.output();
        assert!(out.chart.is_some());
        assert_eq!(out.readouts.len(), 5);
        assert!(out.inset.is_none());
        assert!(out.panels.is_empty());
    }
}
```

- [ ] **Step 2: 跑测试确认失败**

Run: `cargo test -p sci-sims fire`
Expected: FAIL——`FireDrillSim` 等尚不存在（编译错误即未通过）。

- [ ] **Step 3: 实现模型**——在同一文件写模块本体：`METADATA`、全部常数、
  `FireDrillSim`（字段：`params, rng, time, sample_timer, temp_c, work_j, pending_rub_px: f32,
  rub_speed, blow_timer, blow_total, no_ember_hint_timer, ember: Option<EmberState>,
  char_amount, lit, history: VecDeque<[f64; 2]>, dust_offsets: Vec<Vec3>`（本任务先建空））、
  `new()/Default/reset/param_set(_mut)/step/drag/reset_interaction(空)/actions/trigger_action/
  initial_view/output`（按上面钉死的顺序与公式）；`ParamSet::new(vec![ParamSpec { id: PARAM_PRESSURE,
  label: "用力大小 (pressure)", description: "搓火棍时往下压的力：越大升温越快，但现实中太用力反而容易把火种压灭哦",
  min: 0.5, max: 3.0, default: 1.0, step: 0.1, unit: "×" }]).unwrap_or_default()`；
  并在 `crates/sci-sims/src/lib.rs` 加一行 `pub mod fire;`（按字母序放 biology 之后、circuits 之前）。
  `descriptor()` 照 `water/mod.rs` 原样（`metadata: METADATA, factory: || Box::new(FireDrillSim::new())`）。

- [ ] **Step 4: 跑测试确认通过**

Run: `cargo test -p sci-sims fire`
Expected: 全部 PASS。

- [ ] **Step 5: lint 干净**

Run: `cargo fmt --all -- --check && cargo clippy -p sci-sims --all-targets -- -D warnings`
Expected: 无输出（通过）。fmt 有差异就 `cargo fmt --all` 后重跑。

---

### Task 2: 场景绘制——木板/火棍/木屑/烟/火种/火绒/火焰

**Files:**
- Modify: `crates/sci-sims/src/fire/mod.rs`（`output()` 的 `scene` 部分新增私有 `fn add_scene(&self, scene: &mut Scene3D)` 及绘制辅助）

**Interfaces:**
- Consumes: Task 1 的字段（`temp_c/ember/lit/char_amount/blow_timer/rub_speed/time/dust_offsets/rng`）、
  常数 `COLOR_EMBER/COLOR_SMOKE_RGB/COLOR_FLAME_OUTER/COLOR_FLAME_GLOW`、`SimOutput.scene`
  的 `spheres/lines/polygons` 契约。
- Produces: 完整可渲染输出（Task 4 的 headless 测试依赖「有火种时场景含火种色球、点燃后多边形变多」）。

**布局与颜色（全部钉死；世界 z 轴向上，正面视角）：**

```rust
const BOARD_HALF_X: f32 = 11.0;
const BOARD_HALF_Y: f32 = 7.0;
const BOARD_TOP_Z: f32 = 1.2;
const SOCKET_X: f32 = -3.0;              // 钻窝/火棍位置
const SPINDLE_TOP_Z: f32 = 13.4;
const SPINDLE_RADIUS: f32 = 0.9;
const SPINDLE_BEADS: usize = 14;
const CAP_RADIUS: f32 = 2.2;             // 顶部压板（多边形圆片）
const DUST_CENTER: (f32, f32) = (3.4, 0.0); // 缺口末端木屑堆
const DUST_MAX: usize = 24;
const DUST_RADIUS: f32 = 0.35;
const TINDER_CENTER: (f32, f32) = (7.5, 0.0);
const TINDER_BEADS: usize = 16;
const TINDER_RADIUS: f32 = 0.45;
const SMOKE_COUNT: usize = 10;
const EMBER_COUNT: usize = 5;
const FLAME_GLOW_COUNT: usize = 6;
```

颜色：`COLOR_BOARD_TOP = Rgba::rgb(170,120,75)`、`COLOR_BOARD_SIDE = Rgba::rgb(140,95,55)`、
`COLOR_WOOD = Rgba::rgb(150,100,60)`（火棍）、`COLOR_DUST = Rgba::rgb(214,178,122)`、
`COLOR_TINDER = Rgba::rgb(180,140,90)`、烟用 `COLOR_SMOKE_RGB` 配 alpha 60–150、
火种 `COLOR_EMBER`、火焰三层 `COLOR_FLAME_OUTER` / `Rgba::rgb(253,224,71)` / `Rgba::rgb(254,240,138)`。

绘制规则：

- 底板：顶面 1 个多边形（四角 `±BOARD_HALF_X/±BOARD_HALF_Y`，z=BOARD_TOP_Z）+ 4 个侧面多边形（z 0→BOARD_TOP_Z）。
- 火棍：从 z=BOARD_TOP_Z 到 SPINDLE_TOP_Z 均匀放 SPINDLE_BEADS 个球（半径 SPINDLE_RADIUS、COLOR_WOOD）；
  搓动时摆动：`tilt = 0.10 * rub_speed.clamp(0.0, 60.0) / 60.0 * (time * 8.0).sin()`，
  珠心 x 偏移 = `tilt.sin() * (z - BOARD_TOP_Z)`；顶部压板为 1 个水平圆片多边形（12 边形，
  半径 CAP_RADIUS，圆心跟随最顶珠），静止时 tilt 为 0。
- 钻窝：socket 处 1 个深色小球（`Rgba::rgb(60,40,25)`，半径 1.1，z=BOARD_TOP_Z）。
- 木屑堆：`dust_offsets` 在 `reset` 里用 `self.rng` 预生成 DUST_MAX 个偏移
  （x=gaussian×1.3、y=gaussian×0.8、z=1.2+unit×1.6，全部加到 DUST_CENTER 上）；
  显示前 `(char_amount * DUST_MAX as f64) as usize` 个，COLOR_DUST。
- 烟：`temp_c > SMOKE_TEMP_C` 时画 SMOKE_COUNT 个球：第 i 个相位 `phase = time * 0.9 + i * 0.37`，
  `z = 4.0 + (phase * 2.2) % 8.0`，`x = SOCKET_X + (phase * 1.7).sin() * 1.5`，y 同理小幅摆动，
  半径 `0.5 + (z - 4.0) / 8.0 * 0.8`，alpha 随 z 从 150 线性降到 60（`Rgba::with_alpha(COLOR_SMOKE_RGB...)`）。
- 火种：`ember.is_some()` 时画 EMBER_COUNT 个球在木屑堆中心附近（z=BOARD_TOP_Z+0.4 起），
  半径 `0.4 + 0.12 * ((time * 11.0 + i as f32 * 2.1).sin())`（闪烁），COLOR_EMBER。
- 火绒束：TINDER_BEADS 个固定小球（reset 里用 rng 预生成同样式偏移），COLOR_TINDER。
- 火焰（`lit` 时）：火绒上方 3 层多边形三角/菱形（外层高 `8.0 + (time*9.0).sin()*1.2`、
  中层 0.6×、内层 0.35×，宽度 3.0/1.8/1.0，内层最亮），加 FLAME_GLOW_COUNT 个
  COLOR_FLAME_GLOW 上升光球（相位同烟的写法、更快更小）。

`output()` 改为调用 `add_scene(&mut scene)`。

- [ ] **Step 1: 写失败测试**（加进 `tests` 模块）：

```rust
    #[test]
    fn idle_scene_has_board_spindle_and_tinder() {
        let sim = FireDrillSim::new();
        let out = sim.output();
        assert_eq!(out.scene.polygons.len(), 6, "顶面 + 4 侧板 + 压板");
        assert!(out.scene.spheres.len() >= 30, "火棍珠 + 钻窝 + 火绒束");
        assert!(out.scene.spheres.iter().all(|s| s.color.a == 255));
        assert!(!out.scene.spheres.iter().any(|s| s.color == COLOR_EMBER));
    }

    #[test]
    fn smoking_scene_has_translucent_smoke() {
        let mut sim = FireDrillSim::new();
        for _ in 0..360 {
            rub_frame(&mut sim, 10.0); // 约 3 s：250°C 左右，冒烟未出火种
        }
        assert!(sim.temp_c > SMOKE_TEMP_C && sim.temp_c < EMBER_TEMP_C, "temp {}", sim.temp_c);
        let out = sim.output();
        assert!(
            out.scene
                .spheres
                .iter()
                .any(|s| (s.color.r, s.color.g, s.color.b) == COLOR_SMOKE_RGB && s.color.a < 255),
            "应有半透明烟球"
        );
        assert!(sim.ember.is_none());
    }

    #[test]
    fn ember_scene_has_glowing_ember_spheres() {
        let mut sim = FireDrillSim::new();
        rub_to_ember(&mut sim);
        let out = sim.output();
        assert!(sim.ember.is_some());
        assert!(
            out.scene.spheres.iter().filter(|s| s.color == COLOR_EMBER).count() >= EMBER_COUNT,
            "缺口处应有闪烁的火种球"
        );
    }

    #[test]
    fn lit_scene_adds_flame_polygons_and_glow() {
        let mut sim = FireDrillSim::new();
        rub_to_ember(&mut sim);
        let base = sim.output().scene.polygons.len();
        while !sim.lit {
            sim.trigger_action("blow").unwrap();
            for _ in 0..36 {
                sim.step(1.0 / 120.0);
            }
        }
        let out = sim.output();
        assert!(out.scene.polygons.len() >= base + 3, "火焰三层多边形");
        assert!(
            out.scene.spheres.iter().any(|s| s.color == COLOR_FLAME_GLOW),
            "火焰上升光球"
        );
    }

    #[test]
    fn reset_regenerates_dust_and_tinder_layouts() {
        let mut a = FireDrillSim::new();
        let mut b = FireDrillSim::new();
        a.reset(3);
        b.reset(3);
        assert_eq!(a.dust_offsets.len(), DUST_MAX);
        assert_eq!(a.dust_offsets, b.dust_offsets);
        assert!(a.dust_offsets.iter().all(|o| o.is_finite()));
    }
```

- [ ] **Step 2: 跑测试确认失败**

Run: `cargo test -p sci-sims fire`
Expected: FAIL——场景为空（polygons == 0 等）。

- [ ] **Step 3: 实现 `add_scene`**（含 reset 里预生成 `dust_offsets` 与火绒偏移；
  火绒偏移存 `tinder_offsets: Vec<Vec3>`，同样 rng 预生成）。

- [ ] **Step 4: 跑测试确认通过**

Run: `cargo test -p sci-sims fire`
Expected: 全部 PASS（Task 1 的测试不回归）。

- [ ] **Step 5: lint 干净**

Run: `cargo fmt --all -- --check && cargo clippy -p sci-sims --all-targets -- -D warnings`
Expected: 通过。

---

### Task 3: 登记目录 + 主菜单分组测试

**Files:**
- Modify: `crates/sci-sims/src/lib.rs`（`catalog()` 加一行）
- Modify: `crates/sci-sims/src/fire/mod.rs`（加目录测试）
- Modify: `crates/sci-app/src/home.rs:266-267`（热学组断言 1→2）

**Interfaces:**
- Consumes: Task 1 的 `fire::descriptor()`、`METADATA`。
- Produces: `catalog()` 里 `water` 之后紧跟 `fire_drill`（home.rs 分组顺序依赖这个位置）。

- [ ] **Step 1: 写失败测试**

`fire/mod.rs` tests 里加：

```rust
    #[test]
    fn catalog_exposes_fire_drill_next_to_water() {
        let catalog = crate::catalog();
        let index = catalog
            .iter()
            .position(|d| d.metadata.id == "fire_drill")
            .expect("fire_drill in catalog");
        assert_eq!(catalog[index].metadata.subject, sci_core::Subject::Physics);
        assert_eq!(catalog[index - 1].metadata.id, "water", "与水的三态变化同属热学组");
        let sim = (catalog[index].factory)();
        assert_eq!(sim.metadata(), catalog[index].metadata);
    }
```

`crates/sci-app/src/home.rs` 测试 `subjects_present_are_ordered_and_grouped_by_branch` 里把

```rust
        assert_eq!(physics[0].0, "热学 (Thermal Physics)");
        assert_eq!(physics[0].1.len(), 1);
        assert_eq!(physics[0].1[0].1.metadata.id, "water");
```

改为

```rust
        assert_eq!(physics[0].0, "热学 (Thermal Physics)");
        assert_eq!(physics[0].1.len(), 2);
        assert_eq!(physics[0].1[0].1.metadata.id, "water");
        assert_eq!(physics[0].1[1].1.metadata.id, "fire_drill");
```

- [ ] **Step 2: 跑测试确认失败**

Run: `cargo test -p sci-sims catalog_exposes && cargo test -p sci-app subjects_present`
Expected: FAIL——目录里还没有 `fire_drill`。

- [ ] **Step 3: 登记**——`lib.rs` 的 `catalog()` 里 `water::descriptor(),` 后加 `fire::descriptor(),`。

- [ ] **Step 4: 跑测试确认通过**

Run: `cargo test --workspace`
Expected: 全部 PASS（home.rs 其余分组断言不受影响）。

- [ ] **Step 5: lint 干净**

Run: `cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings`
Expected: 通过。

---

### Task 4: sci-app headless 整屏测试（搓火 → 火种 → 吹气点燃）

**Files:**
- Modify: `crates/sci-app/src/simulation.rs`（tests 模块加一个测试）

**Interfaces:**
- Consumes: Task 1–3 的完整链路（`SimSession::new(descriptor)`、`runner.sim_mut().drag(...)`、
  `trigger_action("blow")`、`advance`、读数字符串）。
- Produces: 无（纯集成验证）。

- [ ] **Step 1: 写测试**（这是集成验证：前三个任务正确则直接通过；失败说明前面的契约没对上）：

```rust
    #[test]
    fn fire_drill_screen_renders_headlessly_through_full_sequence() {
        let ctx = egui::Context::default();
        let catalog = sci_sims::catalog();
        let descriptor = catalog
            .iter()
            .find(|d| d.metadata.id == "fire_drill")
            .expect("fire_drill in catalog");
        let mut session = SimSession::new(descriptor);
        // 正面初始视角。
        assert!(session.view.camera.yaw.abs() < 1e-6);
        assert!((session.view.camera.pitch - 0.30).abs() < 1e-3);
        // 搓火：左右来回拖动。
        for i in 0..600 {
            let px = if i % 2 == 0 { 20.0 } else { -20.0 };
            session.runner.sim_mut().drag(
                [px, 0.0],
                sci_core::Vec3::new(1.0, 0.0, 0.0),
                sci_core::Vec3::new(0.0, -1.0, 0.0),
            );
            session.runner.advance(1.0 / 120.0);
        }
        let output = session.runner.sim().output();
        assert!(
            output
                .readouts
                .iter()
                .any(|r| r.label.contains("阶段") && r.value.contains("火种")),
            "搓 5 s 后应出火种，读数 {:?}",
            output.readouts
        );
        // 连续吹气点燃。
        for _ in 0..12 {
            session
                .runner
                .sim_mut()
                .trigger_action("blow")
                .expect("blow action");
            for _ in 0..36 {
                session.runner.advance(1.0 / 120.0);
            }
        }
        let output = session.runner.sim().output();
        assert!(
            output
                .readouts
                .iter()
                .any(|r| r.label.contains("阶段") && r.value.contains("生火成功")),
        );
        // 整屏无头渲染两帧（点燃前后状态都渲染过）。
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert_eq!(
            session.runner.sim().metadata().subject,
            sci_core::Subject::Physics
        );
    }
```

- [ ] **Step 2: 跑测试**

Run: `cargo test -p sci-app fire_drill`
Expected: PASS。

- [ ] **Step 3: 全量验证三连**

Run: `cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`
Expected: 全部通过；记下 `cargo test` 输出的测试总数（Task 5 要更新 README 里的计数）。

---

### Task 5: README 增补（第 15 个模拟）

**Files:**
- Modify: `README.md`（6 处）

**Interfaces:**
- Consumes: 已完成并测试通过的行为（文案必须与实际行为一致：180/300°C 阈值、2–3 秒吹气、
  用力大小滑块、约 10 秒搓动出火种）。
- Produces: 无。

- [ ] **Step 1: 目录列表**——`内置十四个模拟` 改为 `内置十五个模拟`；列表第 14 条后加：

```markdown
15. **物理 · 摩擦生火（钻木取火）**——按住画布来回拖动就是搓动竖直火棍：摩擦做功让接触点升温
    （拖得越快、压力越大升温越快），超过约 180°C 冒烟、约 300°C 缺口处木屑炭化出**火种**
    （红橙闪烁的火星）；点「吹气」按钮补氧气，连续吹约 2–3 秒点燃旁边的火绒束，「生火成功！」
    火焰摇曳。停手不搓会牛顿冷却降温，火种约 20 秒不吹气会闷熄；没有火种光吹气点不着——
    燃烧三要素缺一不可。底部曲线画接触点温度（带冒烟/火种两条参考线）。
```

- [ ] **Step 2: 运行/操作说明**——「**第十四个模拟「剪 DNA：牵牛花变色」**」小节之后、
  「**第十个模拟「一鲸落，万物生」**」之前插入：

```markdown
**第十五个模拟「摩擦生火·钻木取火」**

- 默认正面视角；**按住左键在画布上来回拖动 = 搓火棍**（水平拖动最有效），拖得越快越久、
  「用力大小 (pressure)」滑块越大（0.5–3.0×），接触点升温越快（Q = μ·F·d：摩擦做功转化为内能）
- 阶段链：等待搓动 → 搓动中 → 冒烟 (smoking)（~180°C，灰色半透明烟球上升）→
  有火种了！(ember)（~300°C，V 形缺口木屑堆里出现红橙闪烁火星）→
  连续点「吹气 (blow)」约 2–3 秒 → 生火成功！(lit)（火绒束上三层火焰摇曳 + 上升光球）
- 火种约 20 秒不吹气会闷熄；温度掉下来火种也不会立刻消失（炭堆保温），但仍可吹燃；
  没有火种时点吹气只会在读数提示「吹气无效」
- 读数：阶段、接触点温度、累计摩擦做功 (J)、搓动速度、吹气状态；底部温度曲线带
  「冒烟 ~180°C」「火种 ~300°C」两条参考线；旋转视角/缩放/双击复位与其他模拟相同
```

- [ ] **Step 3: 架构段**——`crates/sci-sims/` 列表里 `water（…）` 行后加：

```markdown
│               fire（摩擦生火·钻木取火：拖动搓火、摩擦做功 Q=μFd 生热、牛顿冷却、
│                 冒烟/火种/吹气点燃阶段链、木屑烟球火焰粒子、温度曲线）
```

- [ ] **Step 4: 科学依据与简化**——文件末尾「科学依据与简化」最后一个 `###` 小节后追加：

```markdown
### 摩擦生火（钻木取火）

- 摩擦生热的本质是**克服摩擦力做功，机械能转化为内能**：Q = μ·F·d——摩擦系数 μ、压力 F、
  搓动距离 d 越大，产生的热量越多。模拟里每帧按「压力 × 摩擦系数 × 搓动速度」把做功累加成
  接触点温度（热容 1.2 J/°C），停手后按牛顿冷却降温。
- **燃烧三要素 (fire triangle)**：可燃物（火绒/木屑）、氧气（吹气）、着火点（温度）。
  搓到约 300°C 木头炭化产生**火种 (ember)**——一小堆保持高温的炭；吹气补充氧气让火种温度
  冲上火绒的着火点，火绒被点燃。没有火种光吹气点不着，火种不吹气也会闷熄（约 20 秒），
  这正是三要素缺一不可的直观演示。钻木取火、火锯、火犁都是世界各古文明独立发明的取火方式。
- **教学简化**：冒烟（180°C）与火种（300°C）阈值为示意值（真实木材炭化点约 250–350°C，
  着火点 400–500°C，真实钻木取火需数分钟，这里压缩到约 10 秒）；火焰为示意动画，
  不模拟燃烧化学反应、火焰温度场与火势蔓延；吹气按「每次点击补 0.6 秒氧气冲量、
  点燃需累计 2.4 秒」的简化规则处理。
```

- [ ] **Step 5: 开发与验证**——覆盖清单 bullet 里（DNA/风洞那条列举之后合适位置）追加
  `摩擦生火：搓动升温与冷却回落、冒烟/火种阈值、无火种吹气无效、火种闷熄与解耦存续、
  吹气点燃、重置归零、同种子确定性、非有限/极端拖动输入防护、历史有界、
  主菜单热学分组（water, fire_drill）、无头整屏渲染`；并把「197 个测试覆盖」的数字改成
  Step 3（Task 4）里 `cargo test --workspace` 的实际总数。

- [ ] **Step 6: 全量验证**

Run: `cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`
Expected: 全部通过。

---

## Self-Review 记录

- 规格覆盖：交互（拖动搓火/滑块/吹气按钮）→ Task 1；物理模型（做功/冷却/阈值/闷熄）→ Task 1；
  场景（板/棍/缺口/木屑/烟/火种/火绒/火焰）→ Task 2；图表与读数 → Task 1；登记与分组测试 →
  Task 3；headless 整屏 → Task 4；README（含科学依据）→ Task 5。设计文档「留给实现者的自由度」
  （拖动换算、阈值、绘制细节）已全部钉死为具体常数。
- 类型一致性：`EmberState { life }`、字段名、常量名在各任务间一致（COLOR_EMBER 等 Task 1 定义、
  Task 2 测试引用）；读数 label「阶段」与 Task 4 断言一致；`fire::descriptor()` Task 1 产出、
  Task 3 消费。
- Review Focus 五条全部落在 Task 1 的测试里。
