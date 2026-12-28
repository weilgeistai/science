# 金属与生锈（metal_rust）Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.
> **本仓库特例**：`science/` 不是 git 仓库——没有 commit 步骤。每个 Task 完成后写
> `.superpowers/sdd/2026-12-26-metal-rust/task-N-report.md`（改动文件 + 测试命令 + 实测结果），
> 主会话记录 `progress.md` 台账；每个 Task 派全新实现者 + 全新复审员（subagent-driven 的人工台账变体，沿用
> friction-fire / co2-balloon / sound-waves 先例）。

**Goal:** 新增第 17 个模拟 `metal_rust`：铁单质 / 碳素钢 / 不锈钢三种晶体结构（原子球 + 晶胞线框），
自动生锈（碳素钢最快、纯铁慢、不锈钢铬钝化膜几乎不锈），「倒一些酸」柠檬酸除锈，全程原子层面。

**Architecture:** 沿用 co2_balloon / sound_waves 的三层结构——`metals/mod.rs`（模型：晶格数据、
生锈/酸洗动力学、动作、读数、曲线）→ `metals/scene.rs`（主 3D 场景：晶格球、晶胞线框、图例、
O₂/H₂O 漂浮分子）→ `metals/inset.rs`（右上角特写小窗三个循环）→ catalog/home.rs 登记 →
sci-app headless 渲染测试 → README。

**Tech Stack:** Rust workspace（sci-core trait、sci-sims 模拟、sci-viz Scene3D、sci-app egui + headless 测试）。

**Spec:** `docs/superpowers/specs/2026-12-26-metal-rust-design.md`（含 builder check 三问裁定：
淡色晶胞线框 + 特写单晶胞；材料按钮激活态用已落平台的 `active_actions()`；倒酸无顺序守卫）。

## Global Constraints

- 不得引入新依赖；`unsafe_code = "forbid"`；clippy `-D warnings` 全程干净；非测试代码无
  unwrap/expect/panic/todo!。
- `cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings &&
  cargo test --workspace` 每个 Task 收尾全绿（本计划假设在声学计划完成后执行：届时基线约
  296+ 测试；README 计数一律以实测为准）。
- 时间加速：1 秒真实 = 1 天（仅文案口径，模型用真实秒）。
- 材料切换 = 重置（重建晶格、清空锈/酸/曲线/提示，`time = 0`）。
- 原子守恒：任意时刻晶格原子总数与各类原子数恒等于该材料初值（生锈 = 变色，不消失）。
- `step` 守卫沿用平台惯例：非有限或 `dt <= 0` 忽略；`dt = dt.min(0.05)`。
- 无 `sound()` 覆写（用 trait 默认 `None`）；`active_actions()` 覆写返回当前材料按钮 id。
- 特写小窗、图例「球 x=−28.0 / 文字 x=−24.0」间距规则、`canvas_hint` 文案与平台既有完全一致。

## Review Focus

1. ** stainless 的「几乎不生锈」必须可见**：膜成膜期（0–3 s）锈蚀可涨、成膜后封顶
   ≈1.4% 且永不回升——若实现成「完全 0%」或「继续慢涨」都违背教学点。
   （T1 `stainless_passivates_and_caps`；T5 stainless headless 断言读数封顶。）
2. **酸窗口的节奏**：倒酸后曲线应「回落 → 暂停 → 再爬升」三段可见；窗口结束后生锈必须恢复。
   （T1 `acid_dissolves_then_rust_resumes`。）
3. **三种材料一眼可辨**：BCC/FCC 线框 + 配色 + 晶体结构读数三路冗余；线框透明度太深会喧宾夺主。
   （T2 `cell_wireframes_faint_and_complete` + `lattice_spheres_pinned_counts`。）
4. **不锈钢倒酸绝不能清钝化膜**（倒酸对膜无任何效果），也不能在膜上出现锈色。
   （T1 `pour_on_stainless_gives_hint_and_no_window`；T3 钝化特写循环不被酸循环替换除非酸窗口。）
5. **非 Rust 代码字体/全角空格混入文案**：METADATA/读数/按钮文案含下标（Fe₂O₃、Cr₂O₃、H⁺、C₆H₈O₇）
   与中文括号——复制粘贴时半角/全角混用会导致 headless 文案断言失败。
   （T1 readouts/METADATA 钉死文案测试逐字断言。）

---

### Task 1: metals 模型——材料、晶格生成、生锈/酸洗动力学、动作、读数、曲线

**Files:**
- Create: `crates/sci-sims/src/metals/mod.rs`
- Modify: `crates/sci-sims/src/lib.rs`（`pub mod metals;`，字母序放 `flow` 之后 `mixtures` 之前）
- Test: `crates/sci-sims/src/metals/mod.rs` 内 `#[cfg(test)] mod tests`

**Interfaces:**
- Consumes: `sci_core::{ActionSpec, Chart, Readout, Rgba, Scene3D, Series, SimError, SimMetadata,
  SimOutput, ParamSet, Simulation}`；`crate::SimMetadata`/`Subject`。
- Produces（T2/T3/T4/T5 依赖，钉死）：
  - `pub enum Material { Iron, CarbonSteel, Stainless }`（`Copy, Clone, PartialEq, Debug`）；
    `impl Material { pub const ALL: [Material; 3] = [...]; pub fn label(&self) -> &'static str` →
    「铁单质」/「碳素钢」/「不锈钢」; `pub fn crystal_label(&self) -> &'static str` →
    「体心立方 BCC」/「体心立方 BCC」/「面心立方 FCC」；`pub fn action_id(&self) -> &'static str` →
    `metal_iron` / `metal_carbon_steel` / `metal_stainless` }
  - `pub struct LatticeAtom { pub pos: Vec3, pub kind: AtomKind, pub oxidized: bool }`、
    `pub enum AtomKind { Iron, Carbon, Chromium, Nickel }`（Copy）
  - `pub struct MetalRustSim` + `new() -> Self`（默认 `Material::Iron`）+ `impl Default`；
    字段（pub(crate)，T2/T3 测试读）：`material: Material`、`atoms: Vec<LatticeAtom>`、
    `time: f64`、`rusted: f64`（已锈表面原子数，浮点累计）、`surface_len: usize`、
    `film_progress: f64`、`acid_left: f64`（0 = 无酸窗口）、`acid_pours: u32`、
    `hint: Option<(&'static str, f64)>`、`samples: Vec<(f64, f64)>`、`actions: Vec<ActionSpec>`、
    `params: ParamSet`
  - `pub(crate) const` 钉死（见下）。
  - `pub fn rust_fraction(&self) -> f64`（`rusted / surface_len * 100.0`）。

**常量（钉死）：**

```rust
const CELL_A: f64 = 2.2;              // BCC 晶胞边长
const CELL_A_FCC: f64 = 2.6;          // FCC（不锈钢）晶胞边长
const BLOCK_BASE_Z: f64 = 0.2;        // 金属块底面 z
const IRON_CELLS: [usize; 3] = [5, 5, 3];    // 铁单质 / 碳素钢
const STEEL_CELLS: [usize; 3] = [5, 5, 3];   // 同铁，加 12 个间隙 C
const STAINLESS_CELLS: [usize; 3] = [4, 4, 3]; // FCC
const STEEL_INTERSTITIAL_C: usize = 12;
const SURFACE_SKIN: f64 = 0.35;       // 距块表面 ≤ 0.35 算表面原子
const OXIDIZE_PER_SEC: [f64; 3] = [7.0, 12.0, 1.0]; // Iron / CarbonSteel / Stainless(成膜期)
const PASSIVATION_SECS: f64 = 3.0;    // 不锈钢成膜时长
const RUST_CAP_STAINLESS: f64 = 3.0;  // 不锈钢锈蚀原子数封顶（约 1.4%）
const ACID_WINDOW_SECS: f64 = 8.0;    // 一份酸窗口时长
const ACID_DISSOLVE_PER_SEC: f64 = 20.0;
const HINT_NO_RUST: &str = "现在还没有锈可以除，酸在表面待一会儿";
const HINT_STAINLESS: &str = "钝化膜耐柠檬酸，不锈钢表面基本无变化";
```

**晶格生成（钉死规则）：**
- BCC（Iron/CarbonSteel）：晶胞 `(i,j,k)` ∈ `0..nx × 0..ny × 0..nz`，体心晶格点 =
  角点网格 `(i·a, j·a, k·a)`（i∈0..=nx …）+ 体心 `(i·a + a/2, j·a + a/2, k·a + a/2)`；
  生成顺序：先角点网格（i,j,k 字典序），后体心（i,j,k 字典序）；整体平移使块中心
  x=y=0、z 底 = `BLOCK_BASE_Z`。铁单质 219 个 Fe（角点 6·6·4=144 + 体心 5·5·3=75）。
- 碳素钢：同上 219 Fe + 12 个 C：位置 = 体心位置 + `(a/2, 0, 0)`（即 `(i·a + a, j·a + a/2, k·a + a/2)`
  的间隙位点），取 `(i+j+k)` 为偶数的晶胞按字典序前 12 个；`kind = Carbon`。
- 不锈钢 FCC：角点网格 `(i·A, j·A, k·A)`（4×4×3 → 5·5·4=100）+ 三组面心：
  `(i·A + A/2, j·A + A/2, k·A)`（z 面 4·4·4=64）、`(i·A + A/2, j·A, k·A + A/2)`（y 面 4·5·3=60）、
  `(i·A, j·A + A/2, k·A + A/2)`（x 面 5·4·3=60）；顺序：角点 → z 面 → y 面 → x 面（各自字典序）。
  替换：按生成序下标 `idx % 8 == 0` → `Chromium`（36 个），否则 `idx % 16 == 8` → `Nickel`
  （17 个），其余 `Iron`（231 个）。总 284。
- `surface_len`：`|x| ≥ nx·a/2 − SURFACE_SKIN` 或 `|y| ≥ ny·a/2 − SURFACE_SKIN` 或
  `z ≤ BLOCK_BASE_Z + SURFACE_SKIN` 或 `z ≥ nz·a + BLOCK_BASE_Z − SURFACE_SKIN` 的原子数
  （C 不计入；不锈钢 C 无 → 全部金属原子参与）。
- 氧化顺序 `surface_order: Vec<usize>`：表面原子按「到块角 `(−nx·a/2, −ny·a/2, BLOCK_BASE_Z)` 的
  距离，距离相同按下标」升序。确定性，无 rng。

**METADATA（钉死）：**

```rust
pub(crate) const METADATA: SimMetadata = SimMetadata {
    id: "metal_rust",
    title: "金属与生锈 (Metals & Rusting)",
    subject: Subject::Chemistry,
    branch: "材料 (Materials)",
    tags: &["晶体结构 (crystal)", "生锈 (rust)", "钝化膜 (passivation)"],
    summary: "选一块铁单质、碳素钢或不锈钢，看它们的晶体结构（体心立方 / 面心立方）；金属会自动慢慢生锈——表面原子一个个变成红棕色的铁锈，碳素钢最快、纯铁慢、不锈钢几乎不生锈（铬钝化膜的功劳）；点「倒一些酸」，柠檬酸把红锈溶解掉露出金属，锈蚀曲线先回落再重新爬升。",
    hint: "侧栏选材料：铁单质 / 碳素钢 / 不锈钢（切换会重新开始）。生锈自动开始（1 秒 ≈ 1 天）：看表面原子变红、锈蚀百分比爬升；不锈钢几秒后长出钝化膜就几乎不锈了。「倒一些酸」溶解红锈——趁曲线回落观察特写小窗里 H⁺ 怎么把锈「吃掉」。",
    note: "小知识：铁在潮湿的空气里和氧气、水慢慢反应，变成红棕色的铁锈（主要成分 Fe₂O₃）；碳素钢里的碳让生锈更快；不锈钢里的铬会在表面形成一层致密的 Cr₂O₃ 钝化膜，把里面的金属和氧气、水隔开，所以几乎不生锈。柠檬酸的 H⁺ 可以溶解铁锈（Fe₂O₃ + 6H⁺ → 2Fe³⁺ + 3H₂O），露出新金属——但钝化膜耐柠檬酸，不锈钢「倒一些酸」基本没反应。教学简化：铁锈其实含结晶水（Fe₂O₃·xH₂O），这里画成 Fe₂O₃；电子转移不画，只演示原子变色。",
    canvas_hint: "Shift/右键拖拽旋转视角 · 滚轮缩放 · 双击复位",
};
```

**动作（钉死）：** `actions` = 3 个材料按钮（id=`Material::action_id()`、label=`Material::label()`、
description 分别钉死：「切换到铁单质：体心立方晶格，生锈较慢」「切换到碳素钢：体心立方 + 间隙碳，
生锈最快」「切换到不锈钢：面心立方 + 铬/镍，钝化膜几乎不生锈」）+ 第 4 个 `ActionSpec {
id: "pour_acid", label: "倒一些酸", description: "倒一份柠檬酸溶液：溶解红锈、暂时抑制生锈（8 s 窗口）" }`。

**方法（钉死）：**
- `trigger_action`：材料 id → 切换（重建晶格/清空一切/`time=0`/`hint=None`），返回 `Ok(())`；
  `pour_acid` → `acid_pours += 1`；不锈钢：`hint = Some((HINT_STAINLESS, 4.0))`，不进酸窗口；
  `rust_fraction() == 0` 的铁/碳素钢：仍进酸窗口（`acid_left = ACID_WINDOW_SECS`）+
  `hint = Some((HINT_NO_RUST, 4.0))`；否则 `acid_left = ACID_WINDOW_SECS`、清 hint。
  其它 id → `Err(SimError::UnknownAction(_))`。
- `step(dt)`：守卫 → `dt.min(0.05)`；`time += dt`；hint 计时递减归零清 None；
  - `acid_left > 0`：`acid_left -= dt`（到 0 截断）；`dissolve = (ACID_DISSOLVE_PER_SEC·dt).min(rusted)`；
    `rusted -= dissolve`；**不生锈**（酸抑制）。
  - 否则不锈钢：`film_progress < PASSIVATION_SECS` 时 `film_progress += dt` 且
    `rusted = ((rusted + OXIDIZE_PER_SEC[2]·dt).min(RUST_CAP_STAINLESS)).min(surface 占比 1.5% 上限)`；
    成膜后 `rusted` 不变。
  - 否则铁/碳素钢：`rusted = (rusted + OXIDIZE_PER_SEC[material]·dt).min(surface_len as f64)`。
  - 采样：每跨过 0.5 s 整数倍 push `(time, rust_fraction())` 到 `samples`，上限 600 条（超出丢最旧）。
- `reset(seed)`：按当前 `material` 重建初态（等价于重按当前材料按钮）。
- `output()`：`scene` 由 T2/T3 填充——本 Task 返回 `Scene3D::default()` 与 `inset: None`；
  `chart = Some(Chart { title: "锈蚀百分比 (Rust)", x_label: "时间 (s)", y_label: "锈蚀 (%)",
  series: samples 折线（name "锈蚀 (%)", 颜色 rgb(178,74,58)）, reference_lines: [100 "锈满 (full)"],
  y_range: Some((0.0, 105.0)) })`（`samples` 为空时给一条 `[(0.0,0.0);2]` 占位）。
- 读数 5 个（label 钉死）：「材料」= `Material::label()`；「晶体结构」= `crystal_label()`；
  「锈蚀百分比」= `format!("{:.0} %", rust_fraction())`；「表面状态」= 酸窗口内且 dissolved>0 →
  「除锈中」，酸窗口内 → 「酸抑制生锈」，不锈钢 film_progress≥3 → 「钝化膜完好」，不锈钢成膜中 →
  「成膜中」，`rust_fraction()==0` → 「未生锈」，否则「生锈中」；「已倒酸」= `format!("{} 份", acid_pours)`。
- `active_actions()`：`vec![material.action_id()]`。
- `impl Simulation for MetalRustSim`：`metadata()` → METADATA；param/actions 惯例同其它模拟；
  `initial_view` 留 T2（本 Task 不覆写）。

- [ ] **Step 1: 写模块骨架 + 全部单测**（钉死测试名与断言口径）：

| 测试 | 断言要点 |
|---|---|
| `lattice_counts_are_pinned` | Iron 219 Fe / CarbonSteel 219 Fe + 12 C / Stainless 284（Cr 36 + Ni 17 + Fe 231）；坐标有限且在块包围盒内 |
| `surface_len_matches_rule_and_positive` | 三种材料的 `surface_len` 等于按 SURFACE_SKIN 规则重算的值，且 > 50 |
| `oxidation_order_is_deterministic` | 两次构建 `surface_order` 逐位相等；首元素是距角点最近的表面原子 |
| `default_is_iron_and_reads_pinned` | 默认材料铁；读数「材料」=「铁单质」、「晶体结构」=「体心立方 BCC」、「锈蚀百分比」=「0 %」、「表面状态」=「未生锈」、「已倒酸」=「0 份」 |
| `rusting_progresses_and_conserves_iron` | steel step 累计 2 s → `rust_fraction() > 0` 且 atoms.len()/Fe 数不变；最终可到 100 % |
| `steel_rusts_faster_than_iron` | 相同步长 2 s：steel > iron |
| `stainless_passivates_and_caps` | 2 s 时「成膜中」且 rusted > 0；6 s 时「钝化膜完好」且 rusted ≤ 3；再跑 20 s 不变 |
| `acid_dissolves_then_rust_resumes` | steel 锈到 ~30% → pour_acid → 2 s 内明显回落 → 窗口内暂停 → 10 s 后重新上升 |
| `pour_on_clean_iron_gives_hint` | `rusted==0` 倒酸：pours=1、hint=HINT_NO_RUST、酸窗口仍启动 |
| `pour_on_stainless_gives_hint_and_no_window` | 不锈钢倒酸：pours=1、hint=HINT_STAINLESS、`acid_left == 0`、film 不受影响 |
| `material_switch_resets_everything` | 锈到一半切材料 → atoms/time/rusted/acid/samples 全部重建 |
| `active_actions_reflects_material` | 各材料 `active_actions() == vec![对应 id]` |
| `unknown_action_is_rejected` | `Err(SimError::UnknownAction(_))` |
| `non_finite_or_zero_dt_is_ignored` | 平台惯例守卫 |
| `chart_samples_every_half_second_and_caps` | 0.5 s 间隔采样；y_range (0,105)；参考线 100；600 条上限 |
| `deterministic_same_steps_same_output` | 同操作两实例 output 相等 |

- [ ] **Step 2: RED** — `cargo test -p sci-sims metals` → 编译失败/全红。
- [ ] **Step 3: 实现到 GREEN**（本 Task `output()` 的 scene/inset 用默认值）。
- [ ] **Step 4: 验证** — `cargo fmt --all -- --check && cargo clippy -p sci-sims --all-targets
  -- -D warnings && cargo test -p sci-sims metals`（16 passed）+ `cargo test --workspace` 全绿。
- [ ] **Step 5: 台账** — 写 `task-1-report.md`（无 git，不 commit）。

---

### Task 2: metals 主场景——晶格球、晶胞线框、图例、氧化染色、漂浮分子、相机

**Files:**
- Create: `crates/sci-sims/src/metals/scene.rs`（**`pub mod scene;`** 由 mod.rs 引入——Task 5 的
  sci-app 断言要从仓外引用 `COLOR_FILM` 等常量，必须是 `pub`（Task 2 复审实测：回退成
  `pub(crate)` 外部工程立刻 `E0603 module scene is private`））
- Modify: `crates/sci-sims/src/metals/mod.rs`（`output()` 调 `scene::add_scene` + `initial_view` 覆写）
- Test: 两个文件内测试

**Interfaces:**
- Consumes: T1 全部（`Material/LatticeAtom/AtomKind/MetalRustSim` 字段与常量）。
- Produces（T5 断言用）：
  - `pub(crate) fn add_scene(sim: &MetalRustSim, scene: &mut Scene3D)`
  - `initial_view()` = `Some(CameraPreset { yaw: 0.5, pitch: 0.28, distance: 42.0,
    target: Vec3::new(0.0, 0.0, 7.5) })`
  - 颜色常量（scene.rs，**`pub const`**，Task 5 要从 sci-app 侧引用）：`COLOR_FE = rgb(70,72,80)`、`COLOR_FE_RUST = rgb(178,74,58)`、
    `COLOR_C = rgb(33,37,41)`、`COLOR_CR = rgb(120,170,220)`、`COLOR_NI = rgb(205,210,218)`、
    `COLOR_O = rgb(239,68,68)`、`COLOR_H = rgb(241,245,249)`、
    `COLOR_FILM = rgb(110,190,180)`、`COLOR_LATTICE_LINE = rgba(100,116,139,30)`、
    `COLOR_LABEL = rgb(30,41,59)`、`COLOR_ACID_DROPLET = rgb(190,242,100)` **+ alpha 170**
    （RGB 按钉死值，alpha 170 实现「半透明小滴」）
  - 半径：金属原子 0.55、C 0.28、O₂/H₂O 的 O 0.30、H 0.18、线宽 0.06（晶胞线框）/ 0.35（图例分隔线无）

**场景规则（钉死）：**
- 每个晶格原子一个球：`kind` 配色（Fe 未锈 `COLOR_FE`、锈 `COLOR_FE_RUST`；C/Cr/Ni 各配色；
  不锈钢表面成膜后（`film_progress ≥ PASSIVATION_SECS`）**表面原子**改 `COLOR_FILM`）。
  「表面」判定复用 T1 规则。
- **晶胞线框**：**只画唯一边**（相邻胞共享的边只画一次——逐胞画 12 条会让内部格线叠 4 层、
  有效 alpha 100/255 vs 外框 30/255，内部明显更实）。唯一边数：**铁/碳素钢 348 条、不锈钢 235 条**
  （胞数由 T1 钉死的尺寸算出：铁 5×5×3=75 胞、不锈钢 4×4×3=48 胞；本计划原表写「180/144」
  是漏乘 ny，已更正为「每胞 12 条 × 胞数」再按唯一边去重）。颜色 `COLOR_LATTICE_LINE`（alpha 30，很淡），
  宽 0.06——线框坐标即晶胞角点。
- **图例**：Fe/C/Cr/Ni/O/H 六个小球，x = −28.0、z 行 24.0/21.8/19.6/17.4/15.2/13.0、半径 0.40；
  标签 x = −24.0、size 13.0、`COLOR_LABEL`，text：「Fe 铁」「C 碳」「Cr 铬」「Ni 镍」「O 氧」「H 氢」。
- **漂浮分子**：6 个 O₂（两红球距 0.6）+ 4 个 H₂O（一红两白）；出生 z ∈ [9.0, 13.0]、x/y ∈ 块上方
  ±6；以 1.5 u/s 匀速向最近表面点漂移，进入表面 0.4 内淡出重生于顶部（相位来自
  `sim.time` 的确定性函数，无 rng）；不锈钢成膜后：漂到膜上方 0.6 处停住并轻微盘旋（不消失）。
- 酸窗口内：从块顶上方落 3 颗 `COLOR_ACID_DROPLET` 半透明小滴（`z` 随 `(time·3.0 + i)` 循环）。
- `add_scene` 不修改模型状态（纯读 `sim`）。

- [ ] **Step 1: 写场景测试**（scene.rs / mod.rs）：

| 测试 | 断言要点 |
|---|---|
| `lattice_spheres_pinned_counts_and_colors` | 铁：Fe 色球 219；钢：Fe 219 + C 12；不锈钢：Cr 36 + Ni 17 + Fe 231 |
| `oxidized_atoms_turn_rust_color` | steel 锈 20 原子后恰 20 个 `COLOR_FE_RUST` 球，且都是表面原子 |
| `passivation_film_colors_surface_when_done` | 不锈钢 6 s 后表面球全为 `COLOR_FILM`，内部仍 `COLOR_FE/CR/NI` |
| `cell_wireframes_faint_and_complete` | **唯一边**：铁/钢 348 条、不锈钢 235 条；颜色 alpha 30；每个晶胞的 12 条边都被唯一边集合覆盖 |
| `legend_six_atoms_and_labels_separated` | 6 球 x==−28.0、6 标签 x==−24.0、间距 4.0、文案逐字 |
| `drift_molecules_exist_and_move` | 6 个双红球 + 4 个三球水分子；0.5 s 内位置变化 > 1e-3 |
| `drift_stops_at_film_on_stainless` | 成膜后分子 z ≥ 膜面 + 0.5 不再下降 |
| `acid_droplets_appear_in_window` | 倒酸后恰 3 个 `COLOR_ACID_DROPLET` 多边形/球，窗口结束消失 |
| `camera_preset_is_pinned` | `initial_view()` = yaw 0.5 / pitch 0.28 / distance 42 / target (0,0,7.5) |

- [ ] **Step 2: RED**（无球）→ **Step 3: 实现** `add_scene` + `initial_view` → **Step 4: GREEN**。
- [ ] **Step 5: 验证** — fmt/clippy/test 全绿（metals 28 测 = T1 的 16 + T2 的 12）。
- [ ] **Step 6: 台账** — `task-2-report.md`。

---

### Task 3: metals 特写小窗——三个循环（生锈 / 钝化 / 除锈）

**Files:**
- Create: `crates/sci-sims/src/metals/inset.rs`
- Modify: `crates/sci-sims/src/metals/mod.rs`（`output()` 的 `inset: Some(...)` 按 T3 规则选择）
- Test: inset.rs 内测试

**Interfaces:**
- Consumes: T1 状态（`material/acid_left/film_progress`）+ T2 颜色常量。
- Produces: `pub(crate) fn build_inset_scene(sim: &MetalRustSim, t_inset: f64) -> Scene3D`；
  循环时序常量 `INSET_CYCLE_SECS = 2.4`、`INSET_LOOP_SECS = 7.2`。

**特写规则（钉死）：**
- 循环选择：`acid_left > 0`（铁/碳素钢）→ **除锈循环**；`material == Stainless` → **钝化循环**；
  否则 → **生锈循环**。循环相位 `p = (t_inset mod 2.4) / 2.4`。
- 生锈循环：1 个 Fe 原子（灰黑）+ 1 个 O₂（双红）+ 1 个 H₂O 从右侧漂近 → 接触后 Fe 变
  `COLOR_FE_RUST`；标题「生锈特写：铁 + 氧气 + 水 → 铁锈」。
- 钝化循环：2 个 Cr + 3 个 O 组成 `Cr₂O₃` 小团贴到表面 → 随后 1 个 O₂ 从右侧撞上被弹开；
  标题「钝化特写：铬 + 氧气 → Cr₂O₃ 保护膜」。
- 除锈循环：`Fe₂O₃` 小团（2 锈色 Fe + 3 红 O）+ 3 个白 H⁺（半径 0.18）从右侧进入 → 接触后
  O 变成 3 个水分子散开、2 个 Fe 恢复金属色向左退场；标题「除锈特写：H⁺ 溶解铁锈」。
- 透明锚点与包围盒手法沿用 molecules.rs（锚点半径 0.01、alpha 0）；各循环包围盒稳定（相位不变）。

- [ ] **Step 1: 写测试**：`inset_cycle_selection_follows_state`（三态选择 + 相同态确定性）、
  `rusting_cycle_shows_iron_oxidizing`（p=0.9 时 Fe 球为锈色）、
  `passivation_cycle_shows_film_and_bounce`（p=0.9 时 Cr₂O₃ 成团、O₂ 远离）、
  `acid_cycle_shows_h_plus_dissolving_rust`（p=0.9 时 3 个水分子 + Fe 恢复金属色）、
  `inset_bounds_are_stable_across_phases`（各循环 8 个相位包围盒不变）、
  `inset_titles_are_pinned`（三标题逐字）。
- [ ] **Step 2: RED** → **Step 3: 实现** → **Step 4: GREEN**。
- [ ] **Step 5: 验证** — fmt/clippy/test 全绿。
- [ ] **Step 6: 台账** — `task-3-report.md`。

---

### Task 4: catalog + home.rs 登记

**Files:**
- Modify: `crates/sci-sims/src/lib.rs`（`catalog()` 在 `reaction::descriptor(),` 之后插
  `metals::descriptor(),`）
- Modify: `crates/sci-sims/src/metals/mod.rs`（`pub fn descriptor() -> SimDescriptor` + catalog 测试）
- Modify: `crates/sci-app/src/home.rs`（`subjects_present_are_ordered_and_grouped_by_branch`
  化学分支断言 2 → 3 组；顺序 chemistry 内 reaction 后 metals）

**Interfaces:**
- Produces: `metals::descriptor()` = `SimDescriptor { metadata: METADATA,
  factory: || Box::new(MetalRustSim::new()) }`；catalog 顺序 … `mixtures` → `reaction`(co2_balloon)
  → `metals`(metal_rust) → 物理…

- [ ] **Step 1: 写测试**：`catalog_exposes_metal_rust_after_reaction`（id/subject Chemistry/
  branch 材料 (Materials)/factory 出 MetalRustSim；前一项 id == co2_balloon）；
  home.rs 化学组 2→3 且含 metal_rust 卡片、顺序 reaction 之后。
- [ ] **Step 2: RED** → **Step 3: 实现** → **Step 4: GREEN** + `cargo test -p sci-app` 全绿。
- [ ] **Step 5: 台账** — `task-4-report.md`。

---

### Task 5: sci-app headless 渲染测试

**Files:**
- Modify: `crates/sci-app/src/simulation.rs`（文件末尾 tests 内追加，仿
  `co2_balloon_screen_renders_headlessly_through_full_reaction`；不得改动既有测试）

**Interfaces:**
- Consumes: catalog `metal_rust`（T4）、动作 id（T1）、`initial_view`（T2）、特写（T3）、
  `show(ui, &mut session, 1.0/60.0)`。

- [ ] **Step 1: 写 4 个测试**：

| 测试 | 断言要点 |
|---|---|
| `metal_rust_screen_renders_headlessly_through_rusting` | 碳素钢跑 20 s：帧输出无 panic；**场景球数 >= 261**（实测：铁 249 / 碳素钢 261 / 不锈钢 314，
   含 24 漂浮分子球 + 6 图例球；inset 是独立的 `SimOutput.inset` 不计入；原写的「> 400」不可能成立，已更正）；
   锈色球 > 100；读数「锈蚀百分比」非 0 % |
| `metal_rust_camera_preset_applies_headlessly` | `session.view.camera` == yaw 0.5 / pitch 0.28 / distance 42 / target (0,0,7.5) |
| `metal_rust_acid_derust_renders_headlessly` | 锈到 ~40% 后 `pour_acid` ×1，跑 3 s：锈色球数比倒酸前少；读数「已倒酸」=「1 份」 |
| `metal_rust_stainless_passivates_headlessly` | 不锈钢 6 s：读数「表面状态」=「钝化膜完好」；`COLOR_FILM` 球 > 50；特写标题含「钝化特写」 |

- [ ] **Step 2: RED/实现（如需修正场景暴露的问题，只许改 metals/，不许改既有 sci-app 测试）**
  → **Step 3: GREEN**。
- [ ] **Step 4: 验证** — `cargo test -p sci-app`（4 新 + 既有全绿）+ workspace 全绿。
- [ ] **Step 5: 台账** — `task-5-report.md`。

---

### Task 6: README 六处 + 目录重编号

**Files:**
- Modify: `README.md`

**步骤（执行时按实际文本核对；本计划假设声学计划已落地——sound_waves 已是第 17 个模拟）：**

1. 开头「内置十七个模拟」→「内置十八个模拟」；目录在气球（co2_balloon，化学最后一条）之后插入
   第 17 条（化学组末尾），原物理组各条序号 +1（sound_waves 17→18）：
   ```markdown
   17. **化学 · 金属与生锈**——铁单质 / 碳素钢 / 不锈钢三个按钮切换晶体结构（体心立方 BCC /
       面心立方 FCC，淡色晶胞线框 + 右上角单晶胞特写）；金属自动生锈（1 秒 ≈ 1 天）：表面原子
       一个个变红棕色（Fe₂O₃），碳素钢最快、纯铁慢、不锈钢几秒长出淡蓝绿 Cr₂O₃ 钝化膜后几乎不锈；
       「倒一些酸」用柠檬酸溶解红锈（8 s 酸窗口：回落 → 暂停 → 再爬升），锈蚀百分比曲线全程记录；
       六原子图例（Fe/C/Cr/Ni/O/H）；无音频设备无关。
   ```
2. 运行说明：在声学小节之后插入 `**第十八个模拟「金属与生锈」**` 小节：默认视角（yaw 0.5）、
   三个材料按钮（亮起 = 当前材料）、`倒一些酸`；五种读数；生锈速度对比；酸窗口三段节奏；
   不锈钢钝化膜；教学简化（Fe₂O₃ 无结晶水、电子转移不画）。
3. 架构代码块：sci-sims 在 `reaction` 行后加 `metals（金属与生锈：BCC/FCC 晶格生成、表面氧化
   确定性顺序、铬钝化膜封顶、柠檬酸酸窗口、锈蚀曲线采样）`。
4. 科学依据：新增「### 金属与生锈（晶体结构与钝化）」小节：BCC/FCC 定义、间隙碳与渗碳体（教学
   简化）、Cr₂O₃ 钝化膜原理、Fe₂O₃ + 6H⁺ → 2Fe³⁺ + 3H₂O、柠檬酸对钝化膜惰性。
5. 测试覆盖清单：追加 metal_rust 条目（晶格计数/守恒、氧化顺序、钝化封顶、酸窗口、特写循环、
   headless 渲染、目录分组）。
6. 测试总数：改为 `cargo test --workspace` 实测值。

- [ ] **Step 1: 逐处修改** → **Step 2: 验证** — `cargo test --workspace` 全绿且计数与 README 一致。
- [ ] **Step 3: 台账** — `task-6-report.md`。

---

## Self-Review 记录

1. **Spec 覆盖**：三材料晶格（T1 生成规则/T2 场景）、晶胞线框 + 单晶胞特写（T2 线框 + T3 循环）、
   自动生锈三速率（T1）、钝化封顶（T1/T2/T5）、O₂/H₂O 视觉因果（T2）、酸窗口三段节奏（T1）、
   无锈/不锈钢倒酸提示（T1）、active_actions（T1/T4）、读数/曲线（T1）、特写三循环（T3）、
   catalog/home（T4）、headless（T5）、README 六处 + 重编号（T6）——全覆盖。
2. **类型一致性**：`Material::action_id/label/crystal_label`、`MetalRustSim` 字段名、
   `add_scene/build_inset_scene` 签名在 T1→T5 间引用一致。
3. **Review Focus**：5 条分别由 T1（1/2/5）、T2（3）、T5（1/4）的表内测试钉住。
4. **比例**：计划 ≈ spec 的 2 倍，钉死值为主、无函数体转录。
