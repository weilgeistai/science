# Task 3 — 独立复审 findings（metals 特写小窗三循环 + 漂浮分子重生瞬移修复）

Plan: `docs/superpowers/plans/2026-12-26-metal-rust.md` Task 3（:255-287）。
复审对象：`crates/sci-sims/src/metals/inset.rs`（新）、`crates/sci-sims/src/metals/mod.rs`（接线）、
`crates/sci-sims/src/metals/scene.rs`（仅重生淡出 + 1 测试）、`task-3-report.md`。
复审日期：2026-12-27。只读复审（除本文件外未改动仓库任何文件；算术/几何核验用 `/tmp` 的独立 Python 脚本，
按盘上常量复刻公式，不依赖实现代码）。

## 结论

- **Spec 符合度：✅**（钉死常量 / 签名 / 循环选择 / 标题逐字节 / 锚点包围盒 / 三循环关键相位 /
  6 个钉死测试 / 重生淡出到 0 / t=0 满尺寸 / 自走时钟——全部与 plan 及任务 brief 一致）
- **质量：Approved**（0 HIGH / 0 MEDIUM / 1 LOW（既有 `film_drift` 到位于膜后半径回弹，非本任务引入，
  被本次淡出到 0 略微放大，不阻塞）/ 2 NIT / 3 INFO）
- **偏离裁定：8 条全部采纳（Accepted）**，无一条需要返工。
- **实测**：`cargo fmt --all -- --check` 退出 0；`cargo clippy --workspace --all-targets -- -D warnings`
  退出 0（0 warning）；`cargo test -p sci-sims metals` **35 passed / 0 failed**（259 filtered）；
  `cargo test --workspace` **388 passed / 0 failed**（sci-app 35、sci-core 17、sci-sims 294、sci-viz 42；
  doc-tests 0）。与报告数字逐项一致。

---

## 一、钉死项逐条核验

### 1.1 常量 / 签名 / 接线 — ✅
- `inset.rs:26` `pub(crate) const INSET_CYCLE_SECS: f64 = 2.4;`、`:28` `INSET_LOOP_SECS = 7.2` ✓。
- `inset.rs:271` `pub(crate) fn build_inset_scene(sim: &MetalRustSim, t_inset: f64) -> Scene3D`
  签名与 plan 逐字一致 ✓；纯函数（`sim` 只喂 `select_loop`；t 显式入参）✓。
- `mod.rs:21` `mod inset;`；`mod.rs:563-567` `inset: Some(InsetScene { title, caption,
  scene: inset::build_inset_scene(self, self.time) })` ✓。

### 1.2 循环选择 — ✅
- `inset.rs:108-116`：`material != Stainless && acid_left > 0.0 → Derusting`；
  `material == Stainless → Passivation`；否则 `Rusting`。与 plan :268 及 brief 的规则一致
  （不锈钢倒酸不开酸窗口，`mod.rs:587-590`，测试 `inset.rs:403-410` 断言 `acid_left == 0.0`
  且仍为钝化循环）✓。
- 酸窗口结束（`acid_left` 被 `.max(0.0)` 归 0，`mod.rs:474`）→ 条件为假 → 自动回到 Rusting，
  与「相同状态 `acid_left == 0` → Rusting」是同一谓词（铁/钢无酸路径已被测试覆盖）✓。

### 1.3 标题逐字节 — ✅
用 Python 直接从 plan :271/:273/:275 的「」内抽串，与 `inset.rs:31-33` 常量、以及测试里所有
标题字面量做字节比较：**3/3 完全一致**（含全角冒号 `：`、半角空格、`→` U+2192、`₂` U+2082 / `₃` U+2083、
`⁺` U+207A）；测试字面量全部是独立字面量而非引用常量（改常量会红）✓。
- 生锈：`生锈特写：铁 + 氧气 + 水 → 铁锈`
- 钝化：`钝化特写：铬 + 氧气 → Cr₂O₃ 保护膜`
- 除锈：`除锈特写：H⁺ 溶解铁锈`

### 1.4 透明锚点与包围盒 — ✅
- `inset.rs:42-45, 155-161`：4 个锚点 `(±4.0, 0, ±2.0)`、`radius 0.01`、`Rgba::with_alpha(0,0,0,0)`，
  手法与 `reaction/molecules.rs:449-456` 及 `biology/mitosis.rs:789-795` 一致 ✓。
- 锚点参与 `sci-viz::camera::scene_bounds`（`crates/sci-viz/src/camera.rs:61-95` 只过滤非有限值 /
  负半径，不过滤 alpha 0）⇒ 小窗取景确由锚点钉住；`InsetView::sync_bounds`
  （`crates/sci-viz/src/inset.rs:83-95`）在包围球中心/半径变化 ≤1e-3 时不重取景 ✓。
- **全相位几何扫描**（自写脚本，p 从 0 到 1 步长 5e-5，三循环各 20001 个相位）：
  - 生锈：x∈[−2.650, 3.600]、z∈[−1.350, 0.650]
  - 钝化：x∈[−3.300, 3.900]、z∈[−1.450, 1.450]
  - 除锈：x∈[−3.750, 3.430]、z∈[−1.550, 1.390]
  全部严格落在锚点包围盒 x∈[−4.01, 4.01]、z∈[−2.01, 2.01] 内（y 恒 0；三循环每相位均有 r=0.55
  的 Fe/Cr 球，故 sci-viz 的 y 范围恒 ±0.55，包围球中心 (0,0,0)、半径由锚点角点主导
  ≈4.482，不随相位变）✓。测试 `inset_bounds_are_stable_across_phases` 的精确断言
  ±4.01 / ±2.01 也证明锚点确实承载了包围盒（否则视觉球极值 < 4.01，精确断言会红）✓。

### 1.5 三循环关键相位 — ✅（独立算术复核）
- **生锈**：`RUST_CONTACT_P = 0.55`，`p >= 0.55` 时 Fe 颜色切 `COLOR_FE_RUST`（`inset.rs:201-204`）✓；
  1 Fe + O₂（两红球心距 0.6）+ H₂O（一红两白，H 偏移 ±(0.30, 0, 0.16)）✓；p=0.55 时 O₂ 左球心
  距 Fe 球心 0.885 u（半径和 0.85 u，几乎相切）✓。
- **钝化**：`PASS_FORM_P = 0.40`，`form = p/0.40` 经 clamp，p≥0.40 时 2 Cr + 3 O 恰在成团位
  ✓（团心 (−1.14, 0)，离团心最远原子 0.954 u < 1.8；每个 O 距至少一个 Cr：O_A–Cr_A=0.798、
  O_B–Cr_B=0.798、O_C–Cr_A/Cr_B=0.845 u，均 < 1.0）✓。`PASS_HIT_P = 0.62`：0.62 时 O₂ 中点
  (−0.15, 0.20)，左 O 球心 (−0.45, 0.20) 距钝化 O_B (−0.55, 0.75) 0.56 u < 0.60 u（相切阈值）
  ⇒ 确为撞上 ✓。p=0.9：O₂ 中点 (2.355, 0.900)（向右 +x、向上 +z），距小团最近 2.909 u > 2.0 ✓
  （测试断言 > 2.0、x>2.0、z>0.5、两 O 仍距 0.6）。
- **除锈**：2 个锈色 Fe（`COLOR_FE_RUST`）+ 3 个红 O + 3 个白 H⁺（半径 `RADIUS_H = 0.18`）✓。
  `ACID_CONTACT_P = 0.45`：p<0.45 时 H⁺ 飞向 `water_h(O, +1)` 槽位；p=0.45 两侧位置差
  ≤4.4e-16 u（f64；f32 同值）⇒ +x 侧 H 与来向 H⁺ **连续** ✓。第二颗 H 半径
  `RADIUS_H * clamp((p-0.45)/0.10)`，0.45→0 长到 0.55→满 ✓。Fe 在 p≥0.45 变
  `COLOR_FE` 并从 x=−2.15 退到 −3.20 ✓。p=0.9：3 个水分子 O 位 (−0.30,−1.25)/(−0.30,1.05)/(1.30,−0.05)，
  两两距离 2.300 / 2.000 / 1.942 u（均 > 1.5）✓。
- 阈值处均无位置突跳（`lerp_xz` clamp；钝化 0.40/0.62、生锈 0.55、除锈 0.45 两侧位置连续，
  除生锈变色瞬间外均连续；循环回卷 p→1→0 是循环本身的重启，符合「循环」定义）。

### 1.6 6 个钉死测试 — ✅
名字与 plan :278-283 完全一致，均在 `inset.rs` `#[cfg(test)]` 内：
`inset_cycle_selection_follows_state`、`rusting_cycle_shows_iron_oxidizing`、
`passivation_cycle_shows_film_and_bounce`、`acid_cycle_shows_h_plus_dissolving_rust`、
`inset_bounds_are_stable_across_phases`（8 相位 × 3 循环）、`inset_titles_are_pinned`。
`cargo test -p sci-sims metals` 张榜 35 条，6 条 inset + 新重生测试逐一列出为 ok。

---

## 二、测试完整性（变异推演）

| 假设变异 | 会变红的断言 | 结论 |
|---|---|---|
| 不锈钢误显生锈循环 | `inset_cycle_selection_follows_state` 标题断言 + `count(COLOR_CR, RADIUS_ATOM)==2`（生锈循环 0 个 Cr） | 红 ✅ |
| 铁/钢误显钝化循环 | 同上：标题 + `count(COLOR_CR)==0`（钝化 2 个 Cr） | 红 ✅ |
| 倒酸后不切除锈 | 标题 + `count(COLOR_FE_RUST)==2`（生锈 p=0.1 为 0、钝化 0） + `count(COLOR_H)==3`（生锈 2 个 H） | 红 ✅ |
| 标题改一字 | `inset_cycle_selection_follows_state` + `inset_titles_are_pinned` 的双重逐字断言（均为独立字面量） | 红 ✅ |
| 包围盒不稳/去掉锚点 | 8 相位逐项比 + 精确 ±4.01/±2.01（无锚点时视觉极值最大 3.90 < 4.01 → 精确断言红） | 红 ✅ |
| 生锈 Fe 永不变锈 | `rusting_cycle_shows_iron_oxidizing` p=0.9 `fe.color == COLOR_FE_RUST` 且 `count(COLOR_FE)==0` | 红 ✅ |
| O₂ 不弹开 | 钝化 p=0.9：`o.x > 1.0` 过滤为 0 个（停在撞点 x<0）+ 距小团 > 2.0 | 红 ✅ |
| Fe₂O₃ 不溶解 | 除锈 p=0.9：`count(COLOR_FE_RUST)==0`、`count(COLOR_FE)==2`、`waters==3`、`count(COLOR_H)==6`、两两 > 1.5、Fe.x < −2.5 七重 | 红 ✅ |
| `output()` 不接 inset | `inset_titles_are_pinned` 的 `.expect("... inset")` | 红 ✅ |
| 时钟不走（传常数 0） | `inset_titles_are_pinned`：`inset.scene == build_inset_scene(&derust, derust.time)` + 2 s 后 `assert_ne!` | 红 ✅ |
| 重生前不淡到 0 | `drift_respawn_fades_to_zero_on_both_sides` `before < 1e-4`（RED 证据 0.3000014 与旧实现 30% 下限吻合） | 红 ✅ |
| 重生后不从 0 淡入 | 同测 `after < 1e-4` + 半程 ≈0.5 + 结束 1.0 | 红 ✅ |

**INFO-1（测试粒度，非缺陷）：** 三个循环的相位阈值是「两侧夹逼」而非精确点断言：
生锈只测 p=0.1（未锈）/ p=0.9（已锈），未单独断言 p=0.54 不锈、p=0.55 锈；钝化成团只测
p=0.1（Cr.x>1）/ p=0.9（成团），O₂ 撞击只测 p=0.9 弹开；除锈只测 p=0.1 / p=0.9。实现里
`RUST_CONTACT_P=0.55`、`PASS_FORM_P=0.40`、`PASS_HIT_P=0.62`、`ACID_CONTACT_P=0.45` 与 plan 的
钉死相位逐值一致（已逐行核对），仅「阈值被改 ±0.05 时测试未必红」。如需更严可补阈值两侧点断言，
当前不构成返工理由。

---

## 三、重生淡出修复（`scene.rs`）

- `scene.rs:281-287`：`fade_in`（`cycle==0` 恒 1.0；否则 `clamp(t_in/0.5)`）与
  `fade_out = 1 - clamp((t_in - fly)/0.5)` 取 **`min`** ⇒ 半径缩放到表面时线性降到 0、
  下一周期在顶部从 0 线性淡入；位置公式（:288-296）**未动**，仍 `DRIFT_SPEED = 1.5` 匀速。
- **边界算术**（独立脚本 + 测试）：对 10 个槽位 × 3 个周期，精确重生时刻
  `t_end = Σ(fly + 0.5)` 两侧 `±1e-6`：`t_end - 1e-6` → scale = 2e-6；`t_end + 1e-6` → 2e-6；
  位置瞬移距离 1.0–4.5 u（测试断言 > 0.5）；`t_end + 0.25` → 0.5；`t_end + 0.5` → 1.0；
  `t = 0` → 1.0。铁/钢 `fly` 范围 1.2–6.2 s（飞满 + 0.5 淡出），不锈钢 `fly` 0.4–2.7 s，
  且所有槽位 `fly > FADE_SECS`（最短 0.567 s），淡入段与淡出段不重叠、`min()` 不会出现平台。
- **不可见性**：`crates/sci-viz/src/scene.rs:109` 对 `radius <= 0.0` 直接跳过绘制；
  淡出极限 0 的球即使留在 `Scene3D` 里也不画出 ✓。
- **既有断言**：`drift_molecules_exist_and_move`（t=0 红/白球 `radius == RADIUS_O / RADIUS_H`）
  仍绿；`drift_speed_is_pinned_at_1_5_units_per_second`（铁 0.2→0.4 s，实测 10/10 槽位 1.500 u/s，
  该段均为 cycle 0 满尺寸、`fly ≥ 1.2` 不涉淡出）仍绿；`no_jump_when_passivation_film_forms`
  （2.95→3.05 s）仍绿——逐槽位复算：最大位置差 0.150 u < 0.35（slot 9 在 3.007 s 本应重生，
  但 3.0 s 起 `film_drift` 从 `at_film = generic_drift(3.0)` 接续（t_in=3.0 仍在 cycle 0 未重生），
  位置 2.95→3.05 仅 0.075 u；`test` 的 `before.len()==after.len()` 因零半径红球仍在场而恒成立）✓。
- 新测试 `drift_respawn_fades_to_zero_on_both_sides`（`scene.rs:936-973`）逐槽逐周期覆盖上述断言，
  在旧实现下必红（报告 RED 值 0.3000014 = 旧 30% 下限 + ε，吻合）✓。

---

## 四、`inset` 时钟

- `mod.rs:463` `step()` 每帧 `self.time += dt`（dt clamp ≤0.05）；`mod.rs:402` `rebuild()`
  在材料切换/重置时把 `time` 归 0；`pour_acid` 不动 `time`。
- `mod.rs:566` `inset::build_inset_scene(self, self.time)` ⇒ 小窗相位随模拟时间连续推进：
  0 s（p=0）与 2.0 s（p=0.833）三循环画面均不同（生锈 O₂/H₂O 已漂到 Fe、钝化成团且 O₂ 弹开、
  除锈已成 3 个水分子），测试 `inset_titles_are_pinned` 断言 `assert_ne!`（derust 0 s vs 2 s）✓；
  确定性（`output()` 不改状态）由同态两实例走同样步数 `output()` 相等断言 ✓。
- 材料切换后选择正确（切换→`rebuild`→`material` 更新，`select_loop` 即时生效，`inset.rs:382-410`
  三态 + 不锈钢倒酸测试）✓；倒酸后 `acid_left = 8.0 > 0` → 立即切除锈（标题/场景断言）✓；
  8 s 后回落到生锈（纯谓词，同无酸状态已测）✓。
- 小窗选择不依赖 `film_progress`（不锈钢全程钝化），与 plan 规则一致 ✓。

---

## 五、范围

- 新文件仅 `crates/sci-sims/src/metals/inset.rs`；`mod.rs` 仅 `mod inset;` + `InsetScene` 接入
  （`mod.rs:17,21,563-567`）；`scene.rs` 仅 `generic_drift` 的 scale 行（:281-287 及 :259-265 注释）
  + 新测试（:936-973）。
- 未做 Task 4：`crates/sci-sims/src/lib.rs:23` 只有 `pub mod metals;`，catalog 未加 `metals::descriptor()`；
  `crates/sci-app/src/home.rs` 无 `metal_rust`/`metals`。
  （`mod.rs:37-42` 的 `descriptor()` 是 Task 1 就已落盘的既有代码——见 `progress.md:18` 的 Task 1 复审记录
  「descriptor() 提前实现」，非 Task 3 引入。）
- 未做 Task 6：`README.md` 无「金属与生锈 / metal_rust / 十八」命中（该文件 15:18 的改动来自并发中的
  声学/渲染任务，与本任务无关）。
- 未改 sci-app / ledger（`progress.md` 为协调者台账）；无新依赖；测试计数：`mod.rs` 17 + `scene.rs` 12
  （11 旧 + 1 新）+ `inset.rs` 6 = **35**，与「28 旧 + 6 + 1」吻合 ✓。

---

## 六、发现（按严重度）

### LOW-1 — `film_drift` 到达膜面盘旋位时半径回弹（不锈钢，t≈3.04–3.13 s；既有、被本次淡出到 0 放大）
`crates/sci-sims/src/metals/scene.rs:317-334`
- `if t_rel < travel` 分支的半径 = `film_scale + (1-film_scale) * (t_rel/FADE_SECS)`；但
  `else`（到达盘旋位）分支直接返回 `(center + offset, 1.0)`，**绕过 grow**。若成膜瞬间
  `film_scale < 1` 且 `travel < FADE_SECS`（0.133 s），到达那一帧半径从 `arrival` 跳回 1.0。
- 独立复算（不锈钢 10 槽位，t=3.0 成膜）：槽 0/3/6/9 处于淡出段，`film_scale` 0.356/0.242/0.128/0.015，
  到达时缩放 0.527/0.444/0.361/0.277 → 弹回 1.0（半径回弹比例 0.47/0.56/0.64/0.72）；槽 1/4 处于
  淡入段（0.670/0.904，travel 0.212/0.039），到达时 0.810/0.911 → 弹回 1.0（0.19/0.09）。
  旧实现（淡出只到 0.3）同类回弹为 0.33/0.39/0.45/0.51，槽 1/4 为 0 ⇒ **本次把淡出下限从 0.3 改到 0
  后回弹略增并新增槽 1/4**。旧实现该跳变的根因在 `film_drift` 的 `else` 分支（Task 2 修复引入的
  「飞向膜面」段，不在本任务 brief 的验收项内）。
- 影响：不锈钢成膜后约 3.04–3.13 s 每颗分子有一次 0.09–0.72×半径的缩放跳变（氧球半径最大跳
  0.30×0.723 ≈ 0.22 u）；**位置连续、1.5 u/s 不受影响**，`no_jump_when_passivation_film_forms`
  只比位置故仍绿；不违反 Task 3 任何钉死项，无需阻塞本任务。
- 建议（后续小修，一行）：`else` 分支返回
  `(center + offset, film_scale + (1.0 - film_scale) * (t_rel / FADE_SECS).clamp(0.0, 1.0))`
  即把 grow 延伸到盘旋分支。

### NIT-1 — `mod.rs:13` 模块注释陈旧
「The inset close-up is Task 3.」——现已实现于 `inset.rs`，建议改为 `The inset close-up lives in inset.rs.`
（纯注释，不影响行为）。

### NIT-2 — `inset.rs:48,50-51` 本地复制的 O₂ 间距 / 水 H 偏移与 `scene.rs:87-91` 重复
值一致（0.6 / 0.30 / 0.16），因「scene.rs 只许改重生淡出」而本地重定义，可接受；日后若改主场景
偏移不会自动同步（可接受风险，已记录）。

### INFO
- **INFO-1**：测试阈值夹逼而非精确边界（见第二节表下说明）；实现数值与 plan 钉死一致。
- **INFO-2**：`inset.rs:137-144` `inset_phase` 先在 `INSET_LOOP_SECS=7.2` 取模再对 `2.4` 取模；
  因 f64 中 7.2 与 3×2.4 差 1 ulp，两者仅在回卷点有 ≤1 ulp 的相位差（p≈1−2e-16 vs 0），不可见；
  测试已钉 `t=7.2` 与 `t=0` 全等。
- **INFO-3**：生锈循环里 Fe 固定在左侧做「表面原子」、只有 O₂ 与 H₂O 从右侧漂入——这是对 plan :270
  「1 个 Fe 原子（灰黑）+ 1 个 O₂（双红）+ 1 个 H₂O 从右侧漂近」的自然读法（Fe 若也漂入就没有「表面」
  可反应），测试按 O₂/H₂O 的 x>1.0 钉住，接受。

---

## 七、偏离裁定（报告 8 条）

| # | 偏离 | 裁定 | 理由 |
|---|---|---|---|
| 1 | 淡出用「半径→0」而非颜色 alpha | **采纳** | `Sphere` 无逐球 alpha 动画；`sci-viz/src/scene.rs:109` 跳过 radius≤0 ⇒ 真正不可见；保持既有测试按精确 `COLOR_O/COLOR_H` 过滤不破 |
| 2 | 首周期 t=0 满尺寸 | **采纳** | brief 明确要求「initial state at t=0 stays full-size」；保住 `drift_molecules_exist_and_move` / `water_hydrogens_are_visible_around_oxygen` 的 t=0 断言；重生周期才从 0 淡入 |
| 3 | `INSET_LOOP_SECS` 作外层模数 | **采纳** | 7.2 = 3×2.4 等价；两个钉死常量都被真实使用；测试钉 7.2 周期；见 INFO-2 |
| 4 | 标题/说明经 `InsetScene` 由 `inset_title/inset_caption` 填入 | **采纳** | 钉死签名 `build_inset_scene → Scene3D` 不放标题；Task 5 `inset.title.contains("钝化特写")` 可命中；caption 未钉死，三句自拟合理 |
| 5 | 除锈 3 H⁺ → 3 H₂O 共 6 个白 H | **采纳** | 与 brief「one H continuous with the incoming H⁺, the second grows 0→full over p 0.45–0.55」逐字一致；化学计量是示意。+x 侧连续性实测 ≤4.4e-16 |
| 6 | 非钉死相位/坐标为局部常量 | **采纳** | 未钉死的参数本就可自选；关键相位结果（p=0.1 / p=0.9）有测试钉住 |
| 7 | inset 本地副本 O₂ 间距 / 水 H 偏移 | **采纳（见 NIT-2）** | 值一致；受「scene.rs 只许改淡出」约束 |
| 8 | 未动 descriptor/catalog/README/sci-app/ledger | **采纳** | 已在盘上核验（第五节） |

---

## 八、实测命令与数字（2026-12-27，复审机实测）

```
cargo fmt --all -- --check                              → exit 0
cargo clippy --workspace --all-targets -- -D warnings   → exit 0（0 warning / 0 error）
cargo test -p sci-sims metals                           → 35 passed; 0 failed; 259 filtered out
cargo test --workspace                                  → 388 passed; 0 failed; exit 0
    sci-app 35 | sci-core 17 | sci-sims 294（159.67 s，含 long_random_shaking…） | sci-viz 42
    doc-tests 0
```
metals 测试构成实测：`metals::mod` 17 + `metals::scene` 12（11 旧 + `drift_respawn_fades_to_zero_on_both_sides`）
+ `metals::inset` 6 = 35；`drift_speed_is_pinned_at_1_5_units_per_second`、
`no_jump_when_passivation_film_forms`、`drift_molecules_exist_and_move`、
`water_hydrogens_are_visible_around_oxygen` 均 ok。

**最终：Spec ✅ / Quality Approved（LOW-1 为既有 `film_drift` 到位于膜后的半径回弹，建议后续一行小修，不阻塞）。**
