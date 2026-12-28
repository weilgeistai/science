# Task 2 修复波 1/1 — 复审 findings（独立复核，未信任 fix-report）

Plan: `docs/superpowers/plans/2026-12-26-metal-rust.md` Task 2。
复审对象：`crates/sci-sims/src/metals/scene.rs`、`crates/sci-sims/src/metals/mod.rs`（盘上代码）、
`docs/superpowers/plans/2026-12-26-metal-rust.md`（plan 文本）。
复审日期：2026-12-27。只读复审（除本文件外未改动仓库任何文件；变异验证在 `/tmp` 的仓库副本上做）。

## 结论

**Accept fix round（5 条修复全部独立确认落盘且非空洞；Task 2 范围内无回归）**

- 5/5 修复在盘上均生效；每条都做了**变异验证**（在 `/tmp` 的仓库副本上还原旧实现，对应断言确实变红）。
- 新增发现：**0 HIGH / 0 MEDIUM / 2 LOW（均为 plan 文本陈旧，文档级）/ 3 INFO**。
- plan 文本的线框表与 Task 5 断言**已在复审期间（11:20）由协调者更正并与实现对齐**；
  但 plan 里另有两处 `pub(crate)` 描述仍与实现相反（LOW-6）。

---

## 一、5 条修复逐条独立确认

### FIX-1（MEDIUM-1）颜色常量跨 crate 可见 —— ✅ 确认

- `crates/sci-sims/src/metals/scene.rs:18-38`：11 个颜色常量全部已是 `pub const`
  （`COLOR_FE` / `COLOR_FE_RUST` / `COLOR_C` / `COLOR_CR` / `COLOR_NI` / `COLOR_O` / `COLOR_H` /
  `COLOR_FILM` / `COLOR_LATTICE_LINE` / `COLOR_LABEL` / `COLOR_ACID_DROPLET`）。
- `crates/sci-sims/src/metals/mod.rs:21`：`pub mod scene;`（原 `pub(crate) mod scene;`）。
  `crates/sci-sims/src/lib.rs:23`：`pub mod metals;` → 路径 `sci_sims::metals::scene::…` 完整可达。
- **外部 crate 编译验证（不只读代码）**：在 `/tmp` 建了一个独立 cargo 工程，按 path 依赖 `sci-sims`，
  写 `use sci_sims::metals::scene::{COLOR_FILM, COLOR_ACID_DROPLET, COLOR_LATTICE_LINE};`
  → **编译通过并运行成功**，打印 `FILM=Rgba{110,190,180,255}`、`DROPLET=Rgba{190,242,100,170}`、
  `LATTICE=Rgba{100,116,139,30}`。Task 5 的 `sci_sims::metals::scene::COLOR_FILM` 断言**可以编译**。
- **变异验证**（副本上还原）：
  - `pub mod scene;` → `pub(crate) mod scene;` ⇒ 外部工程编译失败 `error[E0603]: module `scene` is private`。
  - 常量 `pub const` → `pub(crate) const` ⇒ 外部工程编译失败 `error[E0603]: constant `COLOR_FILM` is private`。
  - 两半都是承重的，修复确有必要且已生效。

### FIX-2（MEDIUM-2）水的白氢可见 —— ✅ 确认

- `scene.rs:89-91`：`WATER_H_X = 0.30`、`WATER_H_Z = 0.16`（原 0.15 / 0.13）。
- **独立实测**（外部程序按测试的 O₂ 配对逻辑求每个白氢到其水分子 O 的球心距）：
  **8/8 个白氢 d = 0.3400 u**（修复前 0.198）⇒ 露出部分 = d + RADIUS_H − RADIUS_O
  = 0.34 + 0.18 − 0.30 = **0.22 u ≈ 2.8 px**（修复前 0.078 u ≈ 1.0 px），**可见余量 ×3.2**。
  「一红两白」现在读得出来。
- **变异验证**：还原为 0.15/0.13 ⇒ `water_hydrogens_are_visible_around_oxygen` **FAILED**
  （`scene.rs:899` 断言球心距 ≈ 0.34）。非空洞。
- 关于 fix brief 里「O–H 键线端点随之更新」：**本仓库根本没有 O–H 键线**
  （`grep -rn "bond" crates/sci-sims/src/metals/` → 0 命中；主场景唯一的 `Line` 元素是晶胞线框）。
  原复审的偏离 #3 已裁定「漂浮分子只画球、不画键线」为接受，故此项**无处可改**，属 brief 的措辞冗余。
  白氢球位置是水分子唯一的除球半径以外的表达。
- INFO：两个白氢共用同一个 z 偏移（都是 +0.16），即 H–O–H 张角 ≈ 124°（真实水 104.5°）且 O 在 H–H
  连线下方。**这是修复前就有的排布**（本轮只改了幅值），画面上读作「一红两白两两上方」是清楚的，不算回归。

### FIX-3（LOW-1）晶胞线框只画唯一边 —— ✅ 确认

- `scene.rs:176-210` `push_cell_wireframes` 改为在角点网格（`0..=nx × 0..=ny × 0..=nz`）上只画
  `+x / +y / +z` 三向边 ⇒ 每条几何唯一边恰好画一次。
- **独立算术**（不依赖实现，只用 T1 钉死的胞数 5×5×3 与 4×4×3）：
  唯一边数 = `nx(ny+1)(nz+1) + (nx+1)ny(nz+1) + (nx+1)(ny+1)nz`
  = 120+120+108 = **348**（铁/钢）、80+80+75 = **235**（不锈钢）。
  **盘上实测** `scene.lines.len()`：铁 **348**、碳素钢 **348**、不锈钢 **235** ✓ 与算术一致。
- **「每胞 12 条边齐全」独立复核**：脚本重算 75 胞（48 胞）的全部 12 条边共 900（576）条边槽位，
  **missing = 0** ⇒ 唯一边集合确实覆盖每个晶胞的 12 条边。
  测试同时断言了这一点（`scene.rs:617-630`）**以及**「无重复边」（`scene.rs:611-616`），两条都在。
- 视觉副作用已消除：每条线 alpha 都是 30/255，不再出现内部格线叠 4 层的有效 100/255。
- **变异验证**：还原为逐胞 12 条 ⇒ `cell_wireframes_faint_and_complete` **FAILED**
  （`scene.rs:608` "Iron 唯一边数"）。非空洞。

### FIX-4（LOW-4）成膜瞬间的分子跳变 —— ✅ 确认

- `scene.rs:298-327` `film_drift` 基准已改为 `let t_rel = sim.time - PASSIVATION_SECS;`；
  `t_rel < 0.0` 的成膜前分支**可达**（t < 3.0 s），走 `generic_drift(sim, slot, sim.time)` 正常下漂；
  成膜后从**成膜瞬间的位置** `at_film` 出发，以 1.5 u/s 飘到膜面上方 `FILM_HOVER = 0.6` 处悬停。
  ⇒ 位置在成膜那一帧**连续**（`t_rel = 0` 时 `f = 0` ⇒ `pos = at_film`）。
- **独立实测**（外部程序逐分子跟踪 t = 2.95 → 3.05，10 个分子）：
  净位移 **0.1500 u × 9 个**，**0.0682 u × 1 个**（该分子成膜前正在淡出、本就静止）；
  最大 0.150 u = 恰好名义速度 1.5 u/s × 0.1 s ⇒ **跳变已消除**
  （修复前实测 0.403–1.572 u，约 5–20 px）。
- **变异验证（忠实重建修复前实现：成膜前 generic_drift、成膜后绝对 `sim.time` + 从 t=0 算
  `arrive = d0/1.5`）**：
  - `no_jump_when_passivation_film_forms` **FAILED**：「成膜瞬间分子跳了 **1.2412626 u**」；
  - `drift_speed_is_pinned_at_1_5_units_per_second` 同时 **FAILED**（0/16 保持 1.5 u/s）。
  ⇒ 两个新测试对 LOW-4 都非空洞。
  - 附注（供后续参考）：若只把基准换成 `sim.time` 而保留成膜前分支，两张测试**都不会红**
    （两张快照都落在成膜后分支）—— 说明 `no_jump` 单测的杀伤力依赖整体旧结构，
    而 `drift_speed` 的第 (2) 段更强。两张现在都是绿的。

### FIX-5（LOW-3）漂移速度钉在 ≈1.5 u/s —— ✅ 确认

- `scene.rs:820-857` `drift_speed_is_pinned_at_1_5_units_per_second`：
  容差 `0.15 * DRIFT_SPEED` = **±0.225（15%）**，与 brief 一致。
- 第 (1) 段（铁，0.2 s → 0.4 s，既不悬停也不淡出的纯匀速段）：
  **独立实测 16/16 个红球速度恰为 1.500 u/s** ✓（该段铁的分子到表面至少要 1.2 s，采样窗口安全）。
- 第 (2) 段（不锈钢，跨成膜时刻 2.95 s → 3.05 s）：**独立实测 9/16 落在 1.5 ± 0.225**
  （测试门槛 `conforming*2 >= len` ⇒ 需 ≥ 8，实际 9，**通过但余量不大**）。
- **变异验证**：`DRIFT_SPEED` 1.5 → 0.05 ⇒ `drift_speed_is_pinned_at_1_5_units_per_second` **FAILED**，
  `drift_stops_at_film_on_stainless` 也 FAILED。非空洞。

---

## 二、plan 文本对账

**对账窗口说明**：plan 文件在我复审期间（mtime 11:20:10）被协调者改过；我最初 11:15 读到的是旧文本，
11:20 之后读到的是新文本。下述结论基于最终盘上文本。

| plan 位置 | 状态 | 内容 |
|---|---|---|
| `…metal-rust.md:219-223` 场景规则 | ✅ **已更正并与实现对齐** | 改为「**只画唯一边**（相邻胞共享的边只画一次——逐胞画 12 条会让内部格线叠 4 层、有效 alpha 100/255 vs 外框 30/255）唯一边数：**铁/碳素钢 348 条、不锈钢 235 条**」，并注明「本计划原表写『180/144』是漏乘 ny，已更正为『每胞 12 条 × 胞数』再按唯一边去重」。**规则文字与实现的计数口径现在一致**（plan 同时写明了去重规则与最终条数，不再与实现冲突）。 |
| `…metal-rust.md:239` 测试表 | ✅ 已更正 | 「**唯一边**：铁/钢 348 条、不锈钢 235 条；颜色 alpha 30；**每个晶胞的 12 条边都被唯一边集合覆盖**」—— 与 `scene.rs:599-656` 的断言逐条对应。 |
| `…metal-rust.md:323-324` Task 5 | ✅ 已更正，且 `>= 261` **是正确的界** | 「**场景球数 >= 261**（实测：铁 249 / 碳素钢 261 / 不锈钢 314，含 24 漂浮分子球 + 6 图例球；inset 是独立的 `SimOutput.inset` 不计入；原写的『> 400』不可能成立，已更正）」。**独立复核**：碳素钢跑 20 s → 主场景 `spheres.len()` = **261**（231 晶格 + 24 漂浮 + 6 图例），`>= 261` 成立但**零余量**（实为等值下界）；同批复核了 Task 5 其余断言：碳素钢 20 s 锈色球 **112**（> 100 ✓）、不锈钢 6 s 膜色球 **162**（> 50 ✓）。注意该界**只对 plan 指定的碳素钢用例成立**——铁是 249，若 Task 5 改成铁则不成立。 |

### LOW-6 — plan 里两处 `pub(crate)` 描述仍与实现相反（文档级，不阻塞）

- `…metal-rust.md:198`：「Create: `crates/sci-sims/src/metals/scene.rs`（**`pub(crate) mod scene;`** 由 mod.rs 引入）」
- `…metal-rust.md:208`：「颜色常量（scene.rs，**`pub(crate)`**）：`COLOR_FE = rgb(70,72,80)` …」

实现已是 `pub mod scene;` + `pub const`。照 plan 抄回去会把 MEDIUM-1 的 bug 重新引入。
建议改成 `pub mod scene;` / `pub const`。
附带：`…metal-rust.md:212` 仍写 `COLOR_ACID_DROPLET = rgb(190,242,100)`，未记 alpha = 170
（原复审 INFO-1 明确要求 plan 补记 alpha，实现用的就是 alpha 170）。

### LOW-7 — plan 的 Task 2 测数陈旧（文档级）

`…metal-rust.md:247`：「Step 5: 验证 — fmt/clippy/test 全绿（**含 T1 的 16 测**）」。
实测 Task 2 相关测共 **28**（16 T1 + 12 T2），fix brief 预期 25（+1）也偏低（实际 +3）。

---

## 三、其余（INFO，不阻塞）

- **INFO-A — MEDIUM-1 在仓库内目前没有任何回归护栏。** 变异验证显示：把可见性改回 `pub(crate)` 后，
  `cargo test -p sci-sims metals` 仍 **28/28 全绿**（可见性对 crate 内测试不可见）。
  唯一的护栏是 Task 5 的 sci-app 侧断言（尚未存在）。Task 5 落地后即自动覆盖；在此之前建议接受此敞口。
- **INFO-B — 漂浮分子「重生瞬移」是既有设计，但幅度比 LOW-4 更大。**
  分子到表面淡出（半径缩到 30%）后，在块顶**新出生点**以满半径重现，实测位移 **1.045–2.445 u**
  （≈ 13–31 px），发生频率约每 2.2–4.2 s 一次（我在前 3 s 里观测到 9 次）。
  该行为由 `generic_drift` 的 cycle 逻辑产生，**本轮修复未触碰**，且 plan 明确写了
  「进入表面 0.4 内淡出重生于顶部」，属 plan 认可的设计。视觉上与 LOW-4 同类但更明显，
  建议后续单开一条（淡出到 alpha 0 而非 30 % 半径，或让重生点与淡出点同 x/y）。
- **INFO-C — fix-report 与实测数字不符（文档级）**：`.superpowers/sdd/2026-12-26-metal-rust/task-2-fix-report.md`
  写「metals 25 passed」「workspace 358 passed」。实测为 **28** 与 **365**（见下）。
  实现者被限流中断后新增的 3 个测试（water / no_jump / drift_speed）没有算进去。

---

## 四、范围与回归检查

- **只动了 Task 2 的两个文件**：`crates/sci-sims/src/metals/scene.rs`（mtime 07:48:34）、
  `crates/sci-sims/src/metals/mod.rs`（mtime 07:44:27）。
- **Task 3（inset）未越界**：`crates/sci-sims/src/metals/` 下只有 `mod.rs` 与 `scene.rs`，
  **不存在 `inset.rs`** ✓
- **Task 4（descriptor/catalog）未越界**：`grep -rn "metal_rust" crates/sci-app/src/` → 0 命中；
  `crates/sci-sims/src/lib.rs` 只有 `pub mod metals;` 一行接入 ✓
- **Task 6（README）未越界**：`README.md`（mtime 07:49）全文无「金属/生锈/铁锈」相关段落，
  其改动属并行的 sound-waves T9 线（ledger 已注明两线同文件、需串行）；metals 的 README 工作
  尚未开始 ✓
- **mod.rs 改动面**：`pub mod scene;`（:21）、`scene::add_scene(self, &mut scene)`（:499）、
  `initial_view()`（:602）—— 均为 Task 2 接线，无无关顺手改动。

---

## 五、我实际跑的命令与实测结果

```
cargo fmt --all -- --check                            → 干净（exit 0）
cargo clippy -p sci-sims --all-targets -- -D warnings  → 0 warning（metals 干净）
cargo clippy --workspace --all-targets -- -D warnings  → 1 error，位置 crates/sci-sims/src/acoustics/mod.rs:797
                                                          （`wave_window_span` dead_code）——并发声学 agent 的在改文件，
                                                          不在我的范围；45 s 后重试，失败点从 sci-viz/src/lighting.rs
                                                          移到 acoustics/mod.rs，说明是进行中的改动，非我的回归。
                                                          **没有任何 error 指向 crates/sci-sims/src/metals/**。
cargo test -p sci-sims metals                          → 28 passed / 0 failed（16 T1 + 12 T2）
cargo test --workspace                                 → 365 passed / 0 failed
                                                          （sci-app 35 / sci-core 17 / sci-sims 281 / sci-viz 32）
```
- workspace 首次跑出现过 1 次 sci-sims lib 瞬时失败（并发 agent 正在改文件），随后两次重跑全绿。
- 新增的 3 个 Task 2 测试：`water_hydrogens_are_visible_around_oxygen`、
  `no_jump_when_passivation_film_forms`、`drift_speed_is_pinned_at_1_5_units_per_second`。
- **变异验证（在 `/tmp` 的仓库副本上做，仓库本体零改动）**：5 条修复逐条还原旧实现后，
  对应断言全部变红（水 H → `water_hydrogens…` FAILED；逐胞 12 边 → `cell_wireframes…` FAILED；
  旧 `film_drift` → `no_jump…` + `drift_speed…` 双 FAILED；`DRIFT_SPEED` 0.05 → `drift_speed…` FAILED；
  可见性回退 → 外部 crate 编译失败 E0603）。⇒ **5 条修复均非空洞、均有测试保护**。

---

## 六、给主会话的行动项

1. **plan 文本**：把 `…metal-rust.md:198` 的 `pub(crate) mod scene;` → `pub mod scene;`、
   `:208` 的「`pub(crate)`」→「`pub const`」；`:212` 补 `alpha = 170`；`:247` 的测数 16 → 28。（LOW-6 / LOW-7）
2. **fix-report 数字订正**：metals 25 → **28**、workspace 358 → **365**。（INFO-C）
3. **可选后续**：漂浮分子「重生瞬移」1.0–2.45 u（INFO-B），建议单开一条目处理。
4. Task 5 可以按现文本开工：`>= 261` 对碳素钢成立（且已由我在 20 s 处实测）；
   前提是 MEDIUM-1 已修（已修，外部 crate 编译验证通过）。
