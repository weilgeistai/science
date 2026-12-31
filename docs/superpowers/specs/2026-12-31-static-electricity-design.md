# 摩擦生电（static_electricity）设计文档

日期：2026-12-31
状态：待实施（用户 2026-12-31 要求「模拟摩擦生电」）
规模：项目级（新增一个模拟 `static_electricity`，新模块 `crates/sci-sims/src/electrostatics/`；catalog/home.rs/headless/README）

## 意图

用经典的两组摩擦起电实验演示**电子转移 → 物体带电 → 带电体吸引轻小物体 + 同种电荷相斥、异种电荷相吸**：
- 组合 A「丝绸 + 玻璃棒」：摩擦时**玻璃棒失去电子** → 玻璃棒带**正电**，丝绸得到电子 → 丝绸带**负电**；
- 组合 B「毛皮 + 橡胶棒」：摩擦时**毛皮失去电子** → 毛皮带**正电**，橡胶棒得到电子 → 橡胶棒带**负电**；
- 每摩擦一次转移 4 个单位电子（最多 3 次 = 12 单位）；摩擦时可见蓝色电子（e⁻）从失去电子的物体飞向得到电子的物体；
- 点「靠近纸屑」把带电的棒靠近桌上的纸屑：带电体吸引轻小物体（纸屑跳向棒）；不带电时纸屑不动；
- 特写小窗循环演示「同种电荷相斥 / 异种电荷相吸」。
归入 **物理 · 电学 (Electricity)**（与电路三张卡同分支）。

## 目标

### 动作（3 个按钮）

1. `rub`「摩擦 (rub)」：一次摩擦（0.8 s 动画）：若 `rubs < MAX_RUBS=3` → `rubs += 1`（电荷量立即 = `rubs*4`），显示电子飞行动画；已满 3 次时给 hint「已经摩擦 3 次了 (3 rubs max)」。
2. `swap_pair`「换一组材料 (switch materials)」：在 `Pair::GlassSilk`（默认）与 `Pair::RubberFur` 间切换；切换后 `rubs=0`、电荷清零、纸屑回落、`rub_timer=0`。
3. `test_paper`「靠近纸屑 (test paper scraps)」：toggle 是否把棒靠近纸屑（再点一次移开）；带电（`charge_units>0`）时纸屑在 0.6 s 内被吸向棒，不带电时纸屑不动；移开后纸屑在 0.4 s 内落回桌面。

### 物理/状态模型（钉死）

- `Pair::GlassSilk`：`rod_sign = +1`（玻璃棒正电），`cloth_sign = -1`（丝绸负电），电子转移方向 **glass → silk**；
  `Pair::RubberFur`：`rod_sign = -1`（橡胶棒负电），`cloth_sign = +1`（毛皮正电），电子转移方向 **fur → rubber**。
- `ELECTRONS_PER_RUB = 4`，`MAX_RUBS = 3`，`RUB_SECS = 0.8`，`PAPER_LIFT_SECS = 0.6`，`PAPER_FALL_SECS = 0.4`。
- `charge_units = rubs * 4`（u32），`rod_sign/cloth_sign` 据 pair 固定；`test_paper: bool`；`paper_lift: f32` 0..1（step 中向目标 1（test_paper && charge>0）或 0 移动）。
- 图表：title `"棒的电荷量随时间变化"`；x_label `"时间 (s)"`；y_label `"电荷单位 (e)"`；series 1 条
  `name "棒的电荷量 (charge)"` color `rgb(239,68,68)`，points = history `[time, charge_units as f64]`；
  每次电荷变化与每 0.1 s 采样 push（上限 600 点）；初始 `[[0.0, 0.0]]`；`y_range: Some((0.0, 14.0))`；无参考线。
- 读数（5 条，label 钉死）：
  1. `"摩擦次数 (rubs)"` → `format!("{} / 3 次", rubs)`
  2. `"棒的电荷 (rod charge)"` → 0：`"不带电 (neutral)"`；否则正：`format!("正电 +{} 个单位 (positive)", units)`；负：`format!("负电 −{} 个单位 (negative)", units)`
  3. `"织物的电荷 (cloth charge)"` → 同上但符号相反（正/负电、相同单位数）
  4. `"纸屑 (paper scraps)"` → `test_paper` 且 `charge_units>0` 且 `paper_lift>0.5`：`"被吸引 (attracted)"`；`test_paper` 且未带电：`"不动 (still)"`；其余（未点测试）：`"还没测试 (not tested)"`
  5. `"电子转移 (electron transfer)"` → GlassSilk：`"玻璃棒 → 丝绸 (glass → silk)"`；RubberFur：`"毛皮 → 橡胶棒 (fur → rubber)"`
- 动作 label/description：
  - rub：label `"摩擦 (rub)"`，description `"用丝绸摩擦玻璃棒 / 用毛皮摩擦橡胶棒：电子从一个物体转移到另一个，摩擦越多带电越多（最多 3 次）"`
  - swap_pair：label `"换一组材料 (switch materials)"`，description `"在「丝绸 + 玻璃棒」与「毛皮 + 橡胶棒」之间切换（电荷清零）"`
  - test_paper：label `"靠近纸屑 (test paper scraps)"`，description `"把带电的棒靠近纸屑：带电体吸引轻小物体，不带电时纸屑不动；再点一次移开"`
- 初始视角：`CameraPreset { yaw: 0.0, pitch: 0.30, distance: 40.0, target: Vec3::new(0.0, 0.0, 6.0) }`。

### 主场景（xz 平面，1 单位=1）

- 桌面线 z=0，x∈[-14,14]。
- 棒（水平）：中心 (-2, 8)，长 10（x∈[-7,3]）、半高 0.45；颜色/材质随 pair：玻璃棒半透明浅蓝 `rgba(186,230,253,200)`，橡胶棒深灰 `rgb(55,65,81)`；标签 `"玻璃棒 (glass rod)"` 或 `"橡胶棒 (rubber rod)"` 在棒上方；
- 织物（丝绸/毛皮）：矩形/圆角多边形 2.6×1.3，静止时搭在棒右端附近（中心 x=1.6, z=7.2）；摩擦动画期间（`rub_timer>0`）沿棒左右滑动：`x = -2 + 3.4 * sin(2π * (1 - rub_timer/RUB_SECS) * 2.0)`；丝绸色 `rgb(244,194,194)`，毛皮色 `rgb(146,64,14)`；标签 `"丝绸 (silk)"` 或 `"毛皮 (fur)"`。
- 电子动画（`rub_timer>0`）：4 个蓝色小球（`rgb(59,130,246)` 半径 0.28，带白色标签 `"−"`）沿弧线从电子给体飞向受体（GlassSilk：棒→织物；RubberFur：织物→棒），按 `u_i = ((1 - rub_timer/RUB_SECS) * 1.2 - i*0.08).clamp(0,1)` 错开；`rub_timer<=0` 不画。
- 电荷符号：`charge_units / 2` 个（1→2 个、2→4 个、3→6 个）小圆片（半径 0.32，白字标签 `"+"` 或 `"−"`）：正电红色 `rgb(239,68,68)` 沿棒上方 z=9.0 排开；负电蓝色 `rgb(59,130,246)` 在织物上（或反之按符号放置）排开；0 个单位不画。
- 纸屑：6 片浅色纸屑（四边形小多边形，色 `rgb(250,245,225)` 带浅棕描边，初始位于桌面 x∈[6.2,9.2], z≈0.35 散开）；`paper_lift` > 0 时向棒右端附近的吸附位置（x∈[1.2,2.8], z≈7.2 附近）平滑移动 `pos = lerp(rest, stuck, paper_lift)`；标签 `"纸屑 (paper scraps)"` 在纸屑堆旁。
- 标签全部 `&'static str`，所有顶点有限。

### 特写小窗（电荷的相互作用）

- title `"电荷的相互作用 (how charges interact)"`；caption `"同种电荷相斥，异种电荷相吸；摩擦后两个物体带等量异种电荷"`。
- 透明锚点 x±3.2 z±2.2；循环 `INSET_CYCLE_SECS = 4.8`：`p<0.5` 同种电荷（两个红色 + 小圆片）被向外推开（间距随时间从近到远或振荡，两条向外箭头），标签 `"同种电荷相斥 (like charges repel)"`；`p≥0.5` 异种电荷（左红 + 右蓝 −）相互靠近（两条向内箭头），标签 `"异种电荷相吸 (opposite charges attract)"`。圆片上标 `"+"`/`"−"` 标签。纯 time 函数，可确定性测试。

## 非目标

- 不计算库仑力数值/电场线；不模拟真实摩擦起电微观材料功函数；不做闪电/放电；不做验电器；不新增依赖；不改 sci-core 或其他模拟。

## 约束（平台隐藏耦合点）

1. `crates/sci-sims/src/lib.rs`：`pub mod electrostatics;`（字母序 earth 之后 fire 之前）；
   catalog 在 `circuits::transformer_descriptor(),` 之后插 `electrostatics::descriptor(),`（电学组第 4 张卡）。
2. `crates/sci-app/src/home.rs` 物理分组测试：电学分支现在 4 张卡（circuits, series_parallel, transformer, static_electricity）→ `physics[1]` ids 更新为 `["circuits","series_parallel","transformer","static_electricity"]`；其余组不变。
3. `sci-app/src/simulation.rs` 追加 `static_electricity_screen_renders_headlessly_*`。
4. README：总数二十一→二十二、列表 +1、新运行小节、架构树、科学依据（摩擦起电/电子转移/电荷相互作用/吸引轻小物体）、覆盖清单、测试计数实测。
5. 全程验证三件套全绿。

## 成败标准

- 点「摩擦」：可见电子从给体飞向受体；玻璃+丝绸时玻璃棒正电、丝绸负电；橡胶+毛皮时橡胶棒负电、毛皮正电；最多 3 次；
- 不带电时点「靠近纸屑」纸屑不动；带电后纸屑被吸向棒；
- 换材料后电荷清零、符号反转；小窗循环演示同斥异吸；全部测试绿。
