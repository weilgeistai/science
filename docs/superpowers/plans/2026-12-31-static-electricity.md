# 摩擦生电（Static Electricity）Implementation Plan

**Spec:** `docs/superpowers/specs/2026-12-31-static-electricity-design.md`（用户 2026-12-31 要求新增）。
**台账:** `.superpowers/sdd/2026-12-31-static-electricity/progress.md`（gitignore）；每任务写 `task-N-report.md`。
**基线**：catalog 21 个模拟、workspace 518 测试（app43/core17/sims400/viz58）；本计划新增第 **22** 个模拟 `static_electricity`。

## Global Constraints

- 新模块 `crates/sci-sims/src/electrostatics/`（`mod.rs` + `scene.rs` + `inset.rs`）；改 `lib.rs`、`sci-app/src/home.rs`、`sci-app/src/simulation.rs`（只加测试）、`README.md`。
- 零新依赖；`unsafe_code` forbid；非测试代码无 unwrap/expect/panic（lib.rs 有 deny）；clippy `-D warnings`。
- 坐标：xz 平面，x 右、z 上；相机初始 yaw 0、pitch 0.30。1 世界单位 = 1。
- 验证三件套每 Task 全绿：`cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`。
- `Label.text` 是 `&'static str`（动态数字只进 readout / chart）。
- 既有测试只允许 `home.rs` 物理分组断言按新结构改写；其余既有测试不改。

## 协调者裁定（2026-12-31）

1. **模块**：`electrostatics/mod.rs`（`pub struct StaticElectricitySim`、`pub(crate) const METADATA`、`pub fn descriptor()`）、`mod scene; mod inset;`。`lib.rs` 加 `pub mod electrostatics;`（字母序 earth 之后 fire 之前）；catalog 在 `circuits::transformer_descriptor(),` 之后插 `electrostatics::descriptor(),`（T3 才做）。
2. **常量/状态**（spec 钉死）：`ELECTRONS_PER_RUB=4`、`MAX_RUBS=3`、`RUB_SECS=0.8`、`PAPER_LIFT_SECS=0.6`、`PAPER_FALL_SECS=0.4`、`INSET_CYCLE_SECS=4.8`、`HISTORY_SAMPLE_DT=0.1`、`HISTORY_MAX_POINTS=600`；`enum Pair { GlassSilk, RubberFur }`（默认 GlassSilk）；`rubs: u8`、`rub_timer: f64`、`test_paper: bool`、`paper_lift: f32`、`time: f64`、`sample_timer: f64`、`history: VecDeque<[f64;2]>`、`hint_timer: f64`、`hint_text: &'static str`；`params: ParamSet::new(Vec::new()).unwrap_or_default()`（0 个参数，仿 metals）。
3. **派生量**：`charge_units() = rubs as u32 * ELECTRONS_PER_RUB`；`rod_positive() = matches!(pair, Pair::GlassSilk)`；`rod_sign/cloth_sign` 为 ±1 整数；`electron_donor_is_rod() = false`?（GlassSilk：电子从「棒(玻璃)→织物(丝绸)」；RubberFur：电子从「织物(毛皮)→棒(橡胶)」→ `electron_flow_rod_to_cloth() = matches!(pair, Pair::GlassSilk)`）。
4. **step(dt)**：非有限/≤0 忽略，clamp 0.05；hint_timer 递减；time += dt；`if rub_timer > 0 { rub_timer = (rub_timer - dt).max(0.0); }`；`paper_lift` 向目标移动：`let target = if test_paper && charge_units() > 0 { 1.0 } else { 0.0 };` 若 `paper_lift < target` 则 `+= dt / PAPER_LIFT_SECS` 并 clamp 1；若 `paper_lift > target` 则 `-= dt / PAPER_FALL_SECS` 并 clamp 0；每 0.1 s 采样 `[time, charge_units() as f64]` 上限 600 点（初始 history 含 `[0.0,0.0]`）。
5. **trigger_action**：`rub`：若 `rubs < MAX_RUBS` → `rubs += 1; rub_timer = RUB_SECS;` 并在 history push 当前点（可选）；否则 `hint_text="已经摩擦 3 次了 (3 rubs max)"; hint_timer=1.5`。`swap_pair`：pair 切换；rubs=0; rub_timer=0; paper_lift=0; hint 清除；history 重置为 `[[0.0,0.0]]`（新组合新曲线）。`test_paper`：`test_paper = !test_paper`。未知 Err。阶段/读数 hint：若 hint_timer>0 且 hint_text 非空，读数 1 以外不加；可忽略 hint 或在「摩擦次数」读数临时显示 hint（裁定：摩擦次数读数在 hint 期间显示 hint_text，否则显示 `{} / 3 次`，仿 balloon 阶段读数）。
6. **读数/图表/初始视角**：严格按 spec（5 条 label/值格式、chart title/axis/series/color/y_range、initial_view）。
7. **场景几何**（spec 已钉语义；建议值）：桌面线 z=0 x∈[-14,14]；棒中心 (-2,8) 长 10 半高 0.45；织物静止中心 (1.6,7.2) 2.6×1.3，rub_timer>0 时 `x = -2 + 3.4*sin(2π*(1-rub_timer/RUB_SECS)*2.0)`；电子 4 个蓝球 radius 0.28 带 "−" 标签沿弧线从给体到受体，`u_i = ((1 - rub_timer/RUB_SECS)*1.2 - i*0.08).clamp(0,1)`；电荷符号 `charge_units/2` 个圆片 radius 0.32 带 "+"/"−" 标签，正红负蓝，棒上排 z=9.0、织物上排 z≈7.8；纸屑 6 片浅色四边形初始 x∈[6.2,9.2] z≈0.35（由 rng 生成确定布局），paper_lift 时 lerp 到棒右端吸附点 x∈[1.2,2.8] z≈7.2；标签全部静态字符串；所有顶点有限。
8. **特写小窗**：`inset::build_inset(time: f64) -> InsetScene` 按 spec（title/caption/4.8s 循环/透明锚点 x±3.2 z±2.2/同种相斥向外箭头 vs 异种相吸向内箭头/圆片带 + − 标签）；`output()` 恒 `inset: Some(...)`。

---

### Task 1: electrostatics 核心模型 + 状态机/动作/读数/图表

**Files:** Create `crates/sci-sims/src/electrostatics/mod.rs`；Modify `crates/sci-sims/src/lib.rs`（`pub mod electrostatics;`，**暂不进 catalog**）。

- METADATA：id `"static_electricity"`，title `"摩擦生电 (Static Electricity)"`，subject Physics，branch `"电学 (Electricity)"`，tags `["摩擦起电 (triboelectric charging)", "电荷 (electric charge)", "静电 (static electricity)"]`；summary/hint/note/canvas_hint 按 spec 写全（电子转移、正负电、同斥异吸、带电体吸引轻小物体、两组材料电子得失方向、教学简化：电荷量用「单位」示意、不计算库仑力/电场、材料理想化）。
- 状态/动作/step/读数/图表/初始视角/`descriptor()` 按裁定 2–6；`output()` 本任务 scene 空、inset None；reset(seed)：time=0、pair=GlassSilk、rubs=0、rub_timer=0、test_paper=false、paper_lift=0、hint 清除、history=[[0,0]]、sample_timer=0（参数为空集不变）。
- **测试（mod.rs 内至少 7 条）**：
  1. `rubbing_glass_with_silk_makes_glass_positive_and_silk_negative`：初始 5 读数精确（摩擦次数 "0 / 3 次"、棒 "不带电 (neutral)"、织物 "不带电 (neutral)"、纸屑 "还没测试 (not tested)"、电子转移 "玻璃棒 → 丝绸 (glass → silk)"）；trigger rub → rubs 1、charge 4，棒读数 "正电 +4 个单位 (positive)"、织物 "负电 −4 个单位 (negative)"；第 2、3 次 → 8/12；第 4 次 rubs 仍 3 且摩擦次数读数在 hint 期显示 "已经摩擦 3 次了 (3 rubs max)"。
  2. `switching_materials_reverses_charge_signs_and_clears_charge`：rub 2 次后 swap_pair → RubberFur、rubs 0、读数不带电、history 重置单点 [0,0]；再 rub 1 次 → 棒 "负电 −4 个单位 (negative)"、织物 "正电 +4 个单位 (positive)"、电子转移 "毛皮 → 橡胶棒 (fur → rubber)"。
  3. `paper_scraps_only_move_when_charged_and_testing`：默认不带电：trigger test_paper 后 step 1 s → paper_lift == 0、纸屑读数 "不动 (still)"；rub 一次后 step 1 s → paper_lift == 1（步长 0.01 足够）、读数 "被吸引 (attracted)"；再 trigger test_paper（移开）step 1 s → paper_lift == 0、读数 "还没测试 (not tested)"。
  4. `rubbing_animation_timer_runs_down_and_retriggers`：trigger rub → step 0.4 s → rub_timer ≈ 0.4；step 0.5 s → 0；再次 rub 可重新启动；rubs 上限 3。
  5. `chart_records_charge_steps_over_time`：初始 chart series 1 条、y_range (0,14)；rub 两次并 step 若干 → history points 至少 2 点、y 值出现 4.0/8.0 非降；series points 与 history 一致；颜色 rgb(239,68,68)、title/axis 精确。
  6. `actions_unknown_and_non_finite_dt`：3 个动作 id/label 精确；未知动作 Err；NAN/0/负 dt 忽略；重复切换 test_paper 状态正确。
  7. `reset_clears_everything`：跑一段后 reset(3)：全部状态归零、pair GlassSilk、读数初始值、图表单点。
- 三件套全绿（基线 518 + 新增）。

---

### Task 2: 主场景（桌面/棒/织物/电子动画/电荷符号/纸屑吸引）+ 特写小窗

**Files:** Create `crates/sci-sims/src/electrostatics/scene.rs`、`electrostatics/inset.rs`；Modify `electrostatics/mod.rs`（`mod scene; mod inset;` + output 接入）。

- `scene.rs`：`pub(crate) fn add_scene(sim: &StaticElectricitySim, scene: &mut Scene3D)` 按 spec/裁定 7：桌面线、棒（颜色随 pair：玻璃棒 rgba(186,230,253,200)、橡胶棒 rgb(55,65,81)；标签随 pair）、织物（丝稠 rgb(244,194,194)/毛皮 rgb(146,64,14)；静止/振荡位置；标签随 pair）、电子动画（rub_timer>0 时 4 个蓝球 + "−" 标签沿给体→受体弧线）、电荷符号圆片（`charge_units/2` 个 red + / blue −，棒上/织物上排布，数量随 rubs 递增、符号随 pair 翻转）、纸屑 6 片（reset 用 rng 生成的静止位置存字段或由确定性公式生成；paper_lift 移动）、纸屑标签。所有顶点有限。
- `inset.rs`：`pub(crate) fn build_inset(time: f64) -> InsetScene` 按裁定 8；透明锚点；同斥/异吸两相各画两个圆片（+ / − 标签）、两条箭头（向外/向内）、相位标签（"同种电荷相斥 (like charges repel)" / "异种电荷相吸 (opposite charges attract)"）；title/caption 精确；输出确定、bounds 稳定。
- `mod.rs`：`output()` 填充 scene 并 `inset: Some(inset::build_inset(self.time))`；关于纸屑静止位置的 rng：`reset(seed)` 用 self.rng 生成 `paper_rest: Vec<Vec3>`（6 个）保证 `same_seed` 确定性；本任务若需加字段一并加好。
- **测试（scene.rs/inset.rs 内至少 5 条）**：
  1. `scene_shows_rod_cloth_and_material_labels`：初始 GlassSilk：标签「玻璃棒 (glass rod)」「丝绸 (silk)」「纸屑 (paper scraps)」；swap_pair 后标签变「橡胶棒 (rubber rod)」「毛皮 (fur)」；棒/织物多边形颜色随之变化；位置符合中心约定（棒 z≈8、织物静止 z≈7.2、纸屑 z≈0.35 附近）。
  2. `electrons_fly_during_rub_and_disappear_after`：rub 后同帧（rub_timer>0）：存在蓝色电子球（半径≈0.28，颜色 rgb(59,130,246)）且数量 4；step 超过 RUB_SECS 后消失；GlassSilk 与 RubberFur 方向相反（电子在动画期间的起点/平均位置分别靠近棒/织物一侧——可按 u_i 设计断言 x 或位置差异，或至少断言两种 pair 的电子位置序列不同）。
  3. `charge_signs_accumulate_with_rubs_and_flip_with_material`：1/2/3 次摩擦后红色 + 圆片数量 2/4/6（或按 charge_units/2 精确）且蓝色 − 数量相等；GlassSilk 时 + 在棒上、− 在织物上；RubberFur 时相反（位置 z 或归属断言）；charge 0 时无符号圆片。
  4. `paper_scraps_fly_to_the_rod_only_when_charged`：不带电 test_paper → 纸屑位置不变；rub + test_paper + step 1s → 至少部分纸屑顶点/中心向棒（z 显著升高，接近吸附点 z≈7.2）；移开后回落到桌面。
  5. `inset_cycles_repel_and_attract_deterministically`：inset title/caption 精确；p<0.5（如 t=0.3）含标签「同种电荷相斥」、两片同色红 + 圆片且箭头向外；p≥0.5（t=3.0）含标签「异种电荷相吸」、一红一蓝且箭头向内；`build_inset(t) == build_inset(t+4.8)`；锚点 4 个、各相位顶点有限。
  6. （可选）`all_scene_primitives_are_finite_across_states`：多状态（各 pair × rubs 0..3 × test_paper × rub_timer 相位）所有图元有限。
- 收尾三件套全绿。

---

### Task 3: catalog + home.rs + sci-app headless + README 收尾

**Files:** Modify `lib.rs`（catalog 在 `circuits::transformer_descriptor(),` 后插 `electrostatics::descriptor(),`）；`sci-app/src/home.rs`；`sci-app/src/simulation.rs`；`README.md`。

- **home.rs**：物理分组测试：电学分支 4 张卡 → `physics[1].1` ids 变为 `["circuits", "series_parallel", "transformer", "static_electricity"]`（按实际核）；其余（热学 2、"" 合并组 [wind_tunnel, sound_waves]、光学 [periscope, prism]）不动。
- **simulation.rs**：追加 `static_electricity_screen_renders_headlessly_through_rubbing_and_paper`：新 session 断言 initial_view（yaw 0、pitch 0.30、distance 40.0、target z 6.0）；渲染一帧（未摩擦）；trigger rub 后立即渲染一帧（电子动画可见）；advance 1 s；trigger test_paper、advance 1 s 渲染一帧；断言读数棒电荷含 "positive"、纸屑含 "attracted"；trigger swap_pair 后读数含 "neutral"；既有测试不改。
- **README**：「内置二十一个模拟」→「内置二十二个模拟」；开篇列表新增第 22 条（物理 · 摩擦生电）；新增运行小节「第二十二个模拟「摩擦生电」」：3 个按钮、两组材料与电子转移方向、每摩擦一次 4 单位最多 3 次、电荷符号、纸屑吸引、5 条读数、电荷量曲线、电荷相互作用小窗、教学要点；架构树 `sci-sims/src/` 加 `electrostatics`；科学依据新增「摩擦生电」节（摩擦起电/电子转移、失去电子带正电/得到电子带负电、带电体吸引轻小物体、同种电荷相斥异种电荷相吸、生活例子：塑料梳子梳头发、气球吸墙、冬天脱毛衣静电；教学简化：电荷量用单位示意、不计算库仑力/电场、材料理想化、忽略空气放电）；覆盖清单补新测试；测试计数改实测。
- 三件套全绿并记录计数。

---

## 收尾

协调者终审（内联或 subagent）：核对 spec 成败标准、README 数字、catalog/home 分组；提交并推送。
