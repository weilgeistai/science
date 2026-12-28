# Task 2 复审 — metals 主场景（scene.rs）

Plan: `docs/superpowers/plans/2026-12-26-metal-rust.md` Task 2。
复审对象：`crates/sci-sims/src/metals/scene.rs`（新增）、`crates/sci-sims/src/metals/mod.rs`（接线）。
复审日期：2026-12-27。只读复审（除本文件外未改动任何文件）。

## 结论

**PASS（带 2 条 MEDIUM / 3 条 LOW / 5 条 INFO）**

- 钉死常量的逐字符合度：**颜色 11 个全部逐字一致（酸滴 alpha 见偏离 #2）；半径 0.55 / 0.28 / 0.30 / 0.18、线宽 0.06 全部一致；图例 x=−28.0 / −24.0（间距恰 4.0）、z 行 24.0/21.8/19.6/17.4/15.2/13.0、半径 0.40、字号 13.0、文案「Fe 铁」「C 碳」「Cr 铬」「Ni 镍」「O 氧」「H 氢」逐字一致。**
- 偏离 #1（线框 900/900/576 而非 180/144）**裁定：实现正确，plan 表算错**（独立算术见下）。
- 偏离 #2（酸滴 alpha 170）**裁定：接受**，plan 自身自相矛盾（规则要求「半透明」，常量却钉成 `rgb(...)`）；但 plan 应补记 alpha。
- 偏离 #3（漂浮分子不画键线）**裁定：接受**，plan 只钉球数与间距。
- 偏离 #4（成膜瞬间小跳变）**裁定：接受但降级为 LOW**，实测跳变 0.40–1.57 u，原因已定位。
- 偏离 #5（未钉死小参数）**裁定：大体接受，但「水 H 偏移」一项不可接受 → MEDIUM-2**（两个白氢几乎完全埋在氧球里，「一红两白」在画面上读不出来）。
- **T5 预警成立**：plan 的「场景球数 > 400」在碳素钢上不可能成立，实测主场景 **261**（见「Task 5 更正后的断言」）。
- **新增 T5 预警（MEDIUM-1）**：scene.rs 的颜色常量是 `pub(crate)`，sci-app 侧的 Task 5 **编译期就拿不到 `COLOR_FILM` / `COLOR_ACID_DROPLET`**；平台先例（`mixtures`）用的是 `pub const`。

---

## 一、按严重度列出的发现

### MEDIUM-1 — Task 5 无法引用 metals 的颜色常量（跨 crate 可见性）

- 位置：`crates/sci-sims/src/metals/scene.rs:16-38`（全部 11 个 `pub(crate) const COLOR_*`）、
  `crates/sci-sims/src/metals/mod.rs:21`（`pub(crate) mod scene;`）。
- 事实：`pub(crate)` 的可见性止于 sci-sims crate；plan 的 Task 5 在 `crates/sci-app/src/simulation.rs`，
  断言写的是「`COLOR_FILM` 球 > 50」「3 个 `COLOR_ACID_DROPLET`」。Task 5 落地时 `sci_sims::metals::scene::COLOR_FILM`
  **不可见**，测试会编译失败。
- 平台先例：`crates/sci-sims/src/mixtures/mod.rs:54-80` 用的是 `pub const COLOR_WATER_O` 等，
  `lib.rs:25` 是 `pub mod mixtures;` —— 跨 crate 引用颜色的既有做法就是 `pub`。
- 建议（下一任务顺手改，不必回改 Task 2）：把 scene.rs 的颜色常量改成 `pub`（或从 `metals` 上重新导出），
  与 mixtures 对齐；Task 5 侧则一律用常量、不写字面 RGB。
- 附带风险：现在 T2 的 9 个测试用 `COLOR_*` 常量自比（例如 `acid_droplets_appear_in_window` 过滤
  `s.color == COLOR_ACID_DROPLET`），所以**任何 alpha 偏差在测试里都不可见**——这正是本次必须人工比对
  plan 常量的原因。

### MEDIUM-2 — H₂O 的两个白氢几乎完全埋在氧球内，「一红两白」读不出来

- 位置：`crates/sci-sims/src/metals/scene.rs:89-90`（`WATER_H_X = 0.15`、`WATER_H_Z = 0.13`）、
  `crates/sci-sims/src/metals/scene.rs:311-317`（H 球位置 `pos + (±0.15, 0, 0.13)`）。
- 算术：O 半径 0.30、H 半径 0.18，H 球心到 O 球心距离 = √(0.15² + 0.13²) = **0.198**。
  要「相切」需要 0.30 + 0.18 = 0.48；0.198 远小于 0.48 ⇒ H 球**整颗陷在 O 球轮廓内**，
  仅 0.198 + 0.18 − 0.30 = **0.078 u** 露在氧球轮廓之外。
  折算到屏幕：pixels_per_world ≈ focal/depth ≈ 572/45 ≈ 12.7 px/u（900×474、fov_y 45°），
  氧球半径 0.30 → 3.8 px，白氢露出的部分 ≈ **1.0 px**。也就是画面上看到的是「一颗红球 + 1 像素白点」。
- 对照 O₂：`O2_SPACING = 0.6`，两球心距 0.6 = 0.30 + 0.30，**恰好相切**，两颗红球可分辨 —— O₂ 没问题。
- 计划要求「4 个 H₂O（一红两白）」是钉死的**可见性**要求；未钉死的只是 H 的偏移量。
  建议把偏移改成让白氢明确凸出，例如 `WATER_H_X = 0.30`、`WATER_H_Z = 0.16`
  （球心距 √(0.09+0.0256) ≈ 0.34，H 露出 0.34+0.18−0.30 = 0.22 u ≈ 2.8 px），
  或按「H 球心距 O ≈ 0.40–0.45」取值。
- 说明：这不是「偏离 #5 全盘接受」能盖过去的——白氢在画面上不可见就等于没画 H₂O。

### LOW-1 — 逐胞画 12 条边导致内部格线叠 2–4 层，内部比外框明显更实

- 位置：`crates/sci-sims/src/metals/scene.rs:174-204`（`push_cell_wireframes`，每胞独立画 12 条）。
- 事实（独立统计，a=2.2、5×5×3 与 a=2.6、4×4×3）：铁/钢 900 条里**只有 348 条是几何唯一边**，
  叠放层数分布 {1 层: 52 条, 2 层: 168 条, 4 层: 128 条}；不锈钢 576 条里唯一边 235 条，{44/116/75}。
- 后果：alpha 30 的线叠 2 层 ≈ 有效 56/255，叠 4 层 ≈ 有效 **100/255**，而只有外框那 52 条保持 30/255。
  即「很淡的晶胞线框」在内部网格上变成 ~3 倍不透明度，视觉上内外不匀（Review Focus 3 关心「不喧宾夺主」）。
- 定性：**plan 自身规定「每个晶胞 12 条边」，实现是照做的**，不是偏离；只是 plan 的这条规则自带此副作用。
  若要匀一，建议二选一：(a) 只画唯一边（铁/钢 348 条、不锈钢 235 条，测试改为断言唯一边数）；
  (b) 保留逐胞 12 条但把 `COLOR_LATTICE_LINE` 的 alpha 降到 ~12–15。
  我倾向前者（视觉上就是「一个块上的晶格」而不是「一堆重叠的格子」）。此条需要主会话裁定后再改，因为会动
  plan 钉死的计数口径。

### LOW-2 — 不锈钢成膜瞬间漂浮分子一跳（实测 0.40–1.57 u），且「飞向膜面」这段动画根本没播

- 位置：`crates/sci-sims/src/metals/scene.rs:246-291`（`drift_molecule` / `hover_molecule`）。
- 事实：`hover_molecule` 用 `now = sim.time` 与 `arrive = d0 / 1.5` 比较，而 `d0` 是**从 t=0 起算**的距离。
  实测各 slot 的 `arrive` 最大 2.54 s < 3.0 s（成膜时刻），所以成膜后所有分子**一律已在 `arrive` 之后**，
  `now < arrive` 分支永不进入 ⇒ 分子在成膜那一帧直接跳到盘旋位，飞向膜面的过程完全不播。
- 实测跳变（t=2.95 → t=3.00，10 个 slot）：0.403 / 1.078 / 1.524 / 0.403 / 1.273 / 1.097 / 0.403 / 1.572 / 1.293 / 0.403 u
  ≈ 5–20 px，单帧、仅不锈钢材料、仅 3.0 s 一次。
- 可改进（可选）：成膜时刻恒为 `t = PASSIVATION_SECS = 3.0`（`film_progress` 与 `time` 同速累加到 3.0），
  所以 `hover_molecule` 可以用 `t_post = sim.time - PASSIVATION_SECS` 作为膜后时钟，让过渡成为可见的滑行。
  这不违反「纯状态函数」。
- 裁定：可接受（一次、单帧、幅度小），但报告里「小跳变」的说法偏轻，实际最大 1.57 u。

### LOW-3 — 漂移速度 1.5 u/s 没有被任何测试钉住

- 位置：`crates/sci-sims/src/metals/scene.rs:76`（`DRIFT_SPEED`）、测试 `scene.rs:597-655`。
- 事实：`drift_molecules_exist_and_move` 只断言「0.5 s 内位置变化 > 1e-3」，把速度改成 0.05 u/s 也能过。
  plan 的测试表原文就是「0.5 s 内位置变化 > 1e-3」，所以这是**照 plan 实现**，但 plan 的速度钉死
  （「以 1.5 u/s 匀速」）目前无测试保护。
- 建议：在 `drift_molecules_exist_and_move` 里补一条「位移量 ≈ 1.5 × 0.5 = 0.75 u（容差 20%）」的断言。
  （速度本身我已独立核算正确：`pos = spawn + dir * (1.5 t / d0)` ⇒ 速率恰为 1.5 u/s。）

### INFO-1 — `COLOR_ACID_DROPLET` alpha 170 与 plan 的字面钉死不一致（但 plan 自相矛盾）

plan Interfaces 钉 `COLOR_ACID_DROPLET = rgb(190,242,100)`（= alpha 255，不透明），场景规则又要「半透明小滴」。
两者不可兼得。实现取 RGB 钉死值 + alpha 170（≈67% 不透明）。渲染器 `sci-viz/src/theme.rs:31`
用 `Color32::from_rgba_unmultiplied` 尊重 alpha，`sci-viz/src/scene.rs:164-181` 的 `draw_sphere`
也直接用带 alpha 的颜色填充 ⇒ 半透明确实生效。**接受**，但 plan 应补记 alpha=170；
另注意 plan 自己在 `COLOR_LATTICE_LINE` 上就用了 `rgba(...,30)` 写法，酸滴写成 `rgb(...)` 疑为笔误。

### INFO-2 — 漂浮分子的「重生周期」是 O(经过时间) 的循环，随会话时长线性增长

- 位置：`crates/sci-sims/src/metals/scene.rs:250-261`。
- 事实：每个分子、每次 `output()` 都要从 cycle 0 开始循环累加 `fly + FADE_SECS` 直到追上 `sim.time`。
  单周期约 2.2–4.2 s ⇒ t=351 s 时约 100 次迭代 × 10 分子 = 1000 次；t=3600 s 时约 1 万次/帧。
  代价是几次浮点运算，量级仍可忽略，但无上界、随时间线性。
- 建议（可选）：改成闭式求解或对 cycle 计数做二分/近似；或直接缓存上次 cycle（但那会破坏纯函数约束）。
  不阻塞。

### INFO-3 — `mod.rs:784` 的注释与模型实际值不符（Task 1 遗留，非 Task 2 引入）

`// 171 表面原子 ÷ 12 原子/s ≈ 14.25 s 锈满` —— 实测（并与 Task 1 报告一致）碳素钢 `surface_len = 112`，
112/12 ≈ 9.3 s 锈满。断言本身（18 s 内到 100%）不受影响。属 Task 1 遗留，Task 2 未新增此行；
按「不顺手改无关代码」的约定，仅在此记录。

### INFO-4 — 图例首行离画布上沿只约 12 px（钉死相机下的观感，需 Task 5 目视复核）

按钉死相机（yaw 0.5 / pitch 0.28 / distance 42 / target (0,0,7.5)）在 900×474 视口下投影：
图例首行球（z=24.0）落在 (170.7, 14.6)、标签（z=24.0）落在 (201.5, 12.4)，
末行（z=13.0）在 (186.6, 140.6)。即最上一行距上沿约 12 px，字号 13 的文字**没被裁掉但很挤**。
对照 co2_balloon 同样 z=24 的图例行在其自身相机下落在 y≈81。
相机与图例 z 行都是 plan 钉死的，实现无自由度；仅提示 Task 5 headless 目视时留意。

### INFO-5 — `drift_molecule` 的「最近表面点」只取顶面

`nearest_surface`（`scene.rs:128-131`）把 (x,y) 夹到块的半宽、z 取块顶面。对「出生在块上方」的分子而言，
这确实是到长方体表面的最近点（点在顶面之上时，最近表面点必在顶面或顶棱上），所以规则层面成立；
只是分子总是降落到**顶面**，不会落到侧面。plan 只说「最近表面点」，未要求侧向。记录备查。

---

## 二、逐条偏离裁定

### 偏离 #1 — 线框条数 900/900/576（实现） vs 180/144（plan 表）

**裁定：实现正确，plan 表算错；接受偏离，但 plan 表应更正为 900/576。**

独立算术（只用 Task 1 已钉死的胞数，不看实现）：

1. Task 1 钉死：`IRON_CELLS = [5, 5, 3]`、`STEEL_CELLS = [5, 5, 3]`、`STAINLESS_CELLS = [4, 4, 3]`。
   ⇒ 铁/钢胞数 = 5×5×3 = **75**；不锈钢胞数 = 4×4×3 = **48**。
2. 交叉验证（用原子数反推胞数，与 T1 钉死的 219/231/284 自洽）：
   BCC 角点网格 (5+1)(5+1)(3+1) = 144 + 体心 5·5·3 = 75 ⇒ **219 Fe** ✓（与 T1 钉死的 219 一致）。
   FCC 角点 5·5·4 = 100 + z 面 4·4·4 = 64 + y 面 4·5·3 = 60 + x 面 5·4·3 = 60 ⇒ **284** ✓。
   ⇒ 75 胞 / 48 胞是唯一与 219/284 自洽的胞数。
3. plan 表自己的「每胞 12 条边」× 正确胞数 = 75×12 = **900**、48×12 = **576**。
4. plan 表的「15 胞 / 12 胞」= 5×3 与 4×3 —— 恰好是 `nx × nz`，**漏乘了 `ny`**（5 与 4）。
   180 = 15×12、144 = 12×12 说明作者按「胞数×12」推的，而胞数本身少了一维。
5. 旁证：180 / 144 也**不等于**去重后的唯一边数（真实唯一边 348 / 235，见 LOW-1），
   所以 plan 的 180/144 既不是「逐胞×12」也不是「唯一边」，只是纯粹的漏乘。

⇒ 实现（900/900/576，测试同时断言 `lines == nx*ny*nz*12`）**严格符合 plan 的规则条款**，
且与 Task 1 的钉死胞数一致。**plan Task 2 场景规则与测试表中的「180 条 / 144 条」应改写为 900 / 576。**

### 偏离 #2 — `COLOR_ACID_DROPLET = with_alpha(190, 242, 100, 170)`

**裁定：接受。** 见 INFO-1：plan 自身「半透明」规则与 `rgb(...)` 钉死冲突，RGB 三通道保持钉死值、
alpha 补 170 是唯一能同时满足两者的做法，且渲染链确实尊重 alpha。plan 补记 alpha 即可。

### 偏离 #3 — 漂浮分子只画球、不画键线

**裁定：接受。** plan 场景规则只钉「6 个 O₂（两红球距 0.6）+ 4 个 H₂O（一红两白）」的球数与间距，
未要求键线；且场景里唯一的线元素是晶胞线框。实测 O₂ 两红球心距恰 0.60 ✓、
水分子一红两白 ✓（白氢可见性问题见 MEDIUM-2，与键线无关）。

### 偏离 #4 — 成膜瞬间的漂浮分子位置跳变

**裁定：接受（降为 LOW-2）。** 纯状态函数约束下的必然取舍；实测跳变 0.40–1.57 u、单帧、仅不锈钢 3.0 s 一次，
且已定位到 `hover_molecule` 用绝对 `sim.time` 导致「飞向膜面」分支不可达（可低成本改善，见 LOW-2）。

### 偏离 #5 — 未钉死的小参数（酸滴半径 0.35 / 下落行程 4.0 与起点 +4.3 / 横向间距 2.5 /
水 H 偏移 (±0.15, 0, 0.13) / 盘旋半径 0.35 与角速度 1.2 rad/s / 淡出到 30 % 半径）

**裁定：大体接受，唯「水 H 偏移」一项不接受（→ MEDIUM-2）。**

- 酸滴半径 0.35、起点块顶 +4.3、行程 4.0（z ∈ [顶+0.3, 顶+4.3]，z 随 `(time·3.0 + i)` 循环、
  周期 4/3 s，与 plan「z 随 (time·3.0 + i) 循环」吻合）、横向间距 2.5（落在块顶投影内）：
  合理。
- 盘旋半径 0.35 / 角速度 1.2 rad/s（切向速度 0.42 u/s）：「轻微盘旋」成立，合理。
- 「淡出到 30 % 半径」是**缩小半径**而非降低 alpha；plan 只写「淡出」，代理手法可接受，
  但代价是分子在 30 % 半径处重新以 100 % 半径出现在新出生点，有一个尺寸突变（视觉上比位置跳变更轻）。
- **水 H 偏移 (±0.15, 0, 0.13) 不可接受**：见 MEDIUM-2（白氢几乎完全埋在氧球内，画面上不可见）。

---

## 三、Task 5 更正后的断言（含实测数字）

实测主场景球数（`output().scene.spheres`，含晶格 + 漂浮分子 + 图例）：

| 材料 | 晶格球 | 漂浮分子球 | 图例球 | **主场景合计** |
|---|---|---|---|---|
| 铁单质 | 219 | 24（6 O₂×2 + 4 H₂O×3） | 6 | **249** |
| 碳素钢 | 231（219 Fe + 12 C） | 24 | 6 | **261** |
| 不锈钢 | 284 | 24 | 6 | **314** |

⇒ plan Task 5 首测「**场景球数 > 400**」在碳素钢上**不成立**（最大 261，Task 3 的 inset 是独立的
`SimOutput.inset`，不并入主场景，加上也远小于 400）。

**建议 Task 5 改用的断言：**

- 碳素钢主场景球数：**`assert!(output.scene.spheres.len() >= 261)`**（实测恰为 261；
  若想留余量用 `> 250` 亦可，但不要写 `== 261`——图例/漂浮分子数将来若微调会假失败）。
- 其余三条 plan 断言**经核算成立，无需改**：
  - 「锈色球 > 100」：碳素钢 20 s 时 `rusted = min(12×20, surface_len=112) = 112` ⇒ **112 颗锈色球 > 100** ✓
    （余量只有 12，若将来改氧化速率需重算）。
  - 「`COLOR_FILM` 球 > 50」：不锈钢 6 s 时表面原子 **162** 颗全为膜色 ✓。
  - 「读数『锈蚀百分比』非 0 %」：20 s 时 rust_fraction = 112/112 = 100 % ✓。

**另外，Task 5 落地前必须先解决 MEDIUM-1**：`COLOR_FILM` / `COLOR_ACID_DROPLET` 等 `pub(crate)` 常量
在 sci-app 侧不可见。请把 metals 的颜色常量改成 `pub`（与 `mixtures` 的 `pub const COLOR_*` 对齐），
Task 5 断言一律用常量、不写字面 RGB。

---

## 四、逐项核对（我实际检查了什么）

**钉死常量逐字比对（plan Task 2 Interfaces + 场景规则 → `scene.rs`）**

- 颜色 11 个：COLOR_FE rgb(70,72,80) ✓、COLOR_FE_RUST rgb(178,74,58) ✓、COLOR_C rgb(33,37,41) ✓、
  COLOR_CR rgb(120,170,220) ✓、COLOR_NI rgb(205,210,218) ✓、COLOR_O rgb(239,68,68) ✓、
  COLOR_H rgb(241,245,249) ✓、COLOR_FILM rgb(110,190,180) ✓、COLOR_LATTICE_LINE rgba(100,116,139,30) ✓、
  COLOR_LABEL rgb(30,41,59) ✓、COLOR_ACID_DROPLET RGB 钉死但 alpha=170（INFO-1）。
- 半径：金属原子 0.55 ✓、间隙碳 0.28 ✓、O 0.30 ✓、H 0.18 ✓；线宽 0.06 ✓；图例球半径 0.40 ✓；
  图例字号 13.0 ✓。`radius_of` 只对 Carbon 缩到 0.28，Fe/Cr/Ni 都是 0.55 ✓。
- 图例：6 球 x = −28.0 ✓、6 标签 x = −24.0 ✓、**间距恰 4.0**（−24.0 − (−28.0)）✓、
  z 行 24.0/21.8/19.6/17.4/15.2/13.0 ✓、文案「Fe 铁」「C 碳」「Cr 铬」「Ni 镍」「O 氧」「H 氢」逐字 ✓、
  球色按元素取 COLOR_FE/C/CR/NI/O/H ✓、无分隔线（plan「图例分隔线无」）✓。

**规则核对**

- 氧化染色只作用于表面原子：T1 的 `sync_oxidation` 只在 `surface_order`（由 `is_surface` 过滤）上置
  `oxidized`，scene 只读 `atom.oxidized` ⇒ 成立；测试断言 20 颗锈球逐一对应氧化原子位置且全为表面原子 ✓。
- 膜色优先于锈色：`atom_color`（`scene.rs:144-160`）**先**判膜再判锈 ⇒ 成膜后表面不会出现锈色 ✓；
  独立核验：不锈钢成膜期第一个被氧化的表面原子是 Cr（生成序下标 0），若无膜色优先它会显示成锈棕色 ——
  测试确实能抓到这一回归 ✓。
- 线框「很淡」：alpha 30 ✓、width 0.06 ✓、**每胞 12 条互不重复**（独立核算：4 个 (u,v) 角 × 3 方向，
  12 条互异，长度恰为 a，端点落在角点网格上）✓；叠放副作用见 LOW-1。
- 漂移分子：无 rng（`hash01` 黄金比例乘数，确定性）✓、速率恰 1.5 u/s ✓（`pos = spawn + dir·(1.5t/d0)`）✓、
  进入表面 0.4 内淡出并重生 ✓、成膜后悬停膜面 +0.6 且 z 不再下降 ✓。
- 酸滴：`sim.acid_left > 0` 才画 ✓，恰 3 颗 ✓，窗口结束为 0 ✓；不锈钢本就无酸窗口，故无酸滴 ✓。
- `add_scene` 纯读：签名 `pub(crate) fn add_scene(sim: &MetalRustSim, scene: &mut Scene3D)` 与 plan 逐字一致；
  `MetalRustSim` 无 `Cell`/`RefCell` 等内部可变性，类型上无法改模型 ⇒ 纯读成立（**类型保证，非测试保证**）。

**测试完整性（9 个钉死测试 vs plan 表）**

| plan 测试名 | 实现位置 | 存在 |
|---|---|---|
| lattice_spheres_pinned_counts_and_colors | scene.rs:416 | ✓ |
| oxidized_atoms_turn_rust_color | scene.rs:434 | ✓ |
| passivation_film_colors_surface_when_done | scene.rs:461 | ✓ |
| cell_wireframes_faint_and_complete | scene.rs:519 | ✓ |
| legend_six_atoms_and_labels_separated | scene.rs:561 | ✓ |
| drift_molecules_exist_and_move | scene.rs:597 | ✓ |
| drift_stops_at_film_on_stainless | scene.rs:697 | ✓ |
| acid_droplets_appear_in_window | scene.rs:723 | ✓ |
| camera_preset_is_pinned | mod.rs:944 | ✓ |

9 个名字逐字一致 ✓。非空洞性（回归能否被抓住）：

- 氧化染色回归 → 能。`oxidized_atoms_turn_rust_color` 断言恰 20 颗锈色球（半径 0.55）且逐一对应氧化原子
  位置；若改成「所有 Fe 都染锈」会得到 219 ≠ 20 而失败；若完全不染则 0 ≠ 20 失败 ✓。
- 膜色回归 → 能。`passivation_film_colors_surface_when_done` 把画面里全部 0.55 半径球的
  (位置, 颜色) 排序后与独立算出的期望表整体比对，并额外断言膜上锈色球为 0、内部 FE/CR 仍为金属色 ✓。
- 线框条数写错 → 能。断言 `lines.len() == 900/900/576` **且** `== nx·ny·nz·12`，
  任何 180/144 口径都会失败 ✓（且这两个数是硬编码字面量，不是从实现推导的）。
- 图例被挪动 → 能。断言球/标签 x、间距 4.0、每行 z、逐字文案、球色，且 `scene.labels.len() == 6` ✓。
- 漂移被冻住 → 能。`nearest_moved` 要求每个旧位置到新位置集合的**最小**距离 > 1e-3；完全冻结时最小距离为 0 ⇒ 失败 ✓。
- 酸滴在窗口外出现 → 能（窗口结束后断言 `count_color == 0`）✓。
- 速度写错 → **不能**（LOW-3）：只有 > 1e-3 的弱断言。

**范围**

只有 `crates/sci-sims/src/metals/scene.rs`（新建）与 `crates/sci-sims/src/metals/mod.rs`（接线）被改。
无 `metals/inset.rs`（Task 3 未越界）✓、无 catalog 登记（Task 4 未越界）✓、无 README 改动（Task 6 未越界）✓。
mod.rs 的改动范围：`pub(crate) mod scene;`、`output()` 调 `scene::add_scene`、`initial_view()` 覆写、
`BLOCK_BASE_Z` 与 `PASSIVATION_SECS` 改 `pub(crate)`、加 `use CameraPreset`、模块 doc 更新、
新测试 `camera_preset_is_pinned` —— 与 plan Task 2 的「两 consts 放开 + output() 接线 + initial_view」相符 ✓。
（`mod.rs` 里的 `pub fn descriptor()` 是 Task 1 的既有遗留，Task 1 复审已记为 LOW/benign，**不是** Task 2 越界。）

---

## 五、我实际跑的命令与实测结果

```
cargo fmt --all -- --check                → 0 diff（exit 0）
cargo clippy --workspace --all-targets -- -D warnings
                                          → Finished，0 warning
cargo test -p sci-sims metals             → 25 passed; 0 failed（16 个 T1 + 9 个 T2）
cargo test --workspace                    → 337 passed; 0 failed
                                            sci-app 35 / sci-core 15 / sci-sims 264 / sci-viz 23
```
一次跑通，未出现需要「等 60 s 重试」的并发编辑失败（本次 biology/acoustics 未在改动中）。

其他独立核算（脚本，不落仓库）：

- 晶格：铁 219 / 钢 219+12 / 不锈钢 284；胞数 75 / 75 / 48；`surface_len` 112 / 112 / 162
  （与 Task 1 报告一致）。
- 线框：900 / 900 / 576 条，唯一边 348 / 235，叠放层数 {1:52, 2:168, 4:128} 与 {1:44, 2:116, 4:75}；
  alpha 叠放有效值 30 / 56 / 100（÷255）。
- 主场景球数：249 / 261 / 314。
- 漂移：速率恒 1.5 u/s；`arrive` 最大 2.54 s；成膜瞬间跳变 0.403–1.572 u。
- 水分子几何：H 球心距 0.198（切切需 0.48），露出 0.078 u ≈ 1.0 px。
- 相机投影（900×474、fov_y 45°）：图例 6 行落在 x 170–216、y 12–141；块角落在 x 343–546、y 238–378；
  漂浮出生区 x 328–559、y 157–251。

---

## 六、给主会话的行动项

1. **plan Task 2 表的 180/144 应改为 900/576**（偏离 #1 的裁定），plan Task 5 的「场景球数 > 400」
   应改为「**>= 261**」（见第三节）。
2. **Task 5 之前必须把 metals 的颜色常量改为 `pub`**（MEDIUM-1），否则 Task 5 编译不过。
3. **水 H 偏移需改**（MEDIUM-2），否则画面上看不到「一红两白」。
4. 可选改进：线框改画唯一边以免内部叠 4 层（LOW-1，需主会话裁定口径）；`hover_molecule` 改用
   `sim.time - PASSIVATION_SECS` 让成膜过渡可见（LOW-2）；补一条 1.5 u/s 的速度断言（LOW-3）。
5. INFO-3（`mod.rs:784` 的「171 表面原子」注释）属 Task 1 遗留，留给后续任务顺手修。
