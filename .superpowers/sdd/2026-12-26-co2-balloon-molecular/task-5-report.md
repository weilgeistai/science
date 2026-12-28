# Task 5 report — Na⁺ 留在溶液里漂 + 图例球/文字分开 + 特写小窗里的 Na⁺

日期：2026-12-26。实现者：Task 5 subagent。brief 全按 pinned 值实现，无数值偏离。

## Files changed

### 1. `crates/sci-sims/src/reaction/mod.rs`（现 1915 行，含测试）

改动：

- `use molecules::{...}` 增引 `COLOR_SODIUM`、`RADIUS_NA`（molecules 里本就 `pub(crate)`）。
- 新状态 `struct SodiumIon { pos: Vec3, phase: f32 }` + 字段 `na_ions: Vec<SodiumIon>`
  （`new()` 初始化、`reset` 清空）。
- `react_once`：在 `random_slot()`（flight slot/phase 4 个 draw）之后补一次
  `phase = rng.unit_f32()*TAU`，`na_ions.push(SodiumIon { pos: start_pos, phase })`，
  `start_pos` 即该小苏打当时的 `molecule_pos`（含抖动）。注意：rng 流多了一个 draw，
  后续 flight slot 的具体值与旧版不同（无测试按值断言 slot）。
- 渲染 `add_scene`：每个离子一颗球 `center = pos + (0.25·sin(t·0.8+φ),
  0.25·sin(t·0.7+1.3φ), 0.2·cos(t·0.9+0.7φ))`、`radius = RADIUS_NA (0.26)`、
  `color = COLOR_SODIUM`，无键线；新增私有 `fn sodium_ion_position(ion, time)`。
- METADATA note 改写：「简化的部分」段改为「小苏打反应后 Na⁺ 留在溶液里漂（每次反应
  留下一颗紫色 Na⁺ 离子小球）；柠檬酸失去 3 个酸性 H 后变成柠檬酸根留在溶液里；生成的水
  不画分子。」；其余口径不变（brief 三句按原文写入，括号补注属 spec 允许的文案润色）。
- 测试：
  - 新 `sodium_ions_stay_in_solution`（按 brief 全部断言：前 132 → 1 次反应后 na_ions==1
    且 Na 色球 132 守恒 → Done 时 132 个 Na⁺、Na 色球 132、每个离子
    (x²+y²)½ ≤ 7.5、0.25 ≤ z ≤ 2.9 → 再跑 0.5 s 至少一个离子位移 > 1e-3 且仍在瓶内）。
  - `five_scoops_is_limited_by_acid`：Done 时 Na 色球 == 330、`na_ions.len() == 198`。
  - `reset_clears_everything` += `na_ions.is_empty()`。
  - 测试模块 `use molecules::{...}` 去掉 `COLOR_SODIUM`（改由 `use super::*` 提供，
    避免重复导入）。
  - `molecular_counts_match_stoichiometry` 等反应前 Na==132 的断言核对后原样保留。

### 2. `crates/sci-sims/src/reaction/molecules.rs`（626 → 731 行）

- `push_legend`：球心 x = −27.0 → **−28.0**；标签锚点 x = −26.2 → **−24.0**
  （z 行 24.0/21.8/19.6/17.4、半径 0.40、size 13.0、y=0 不变）。
- `push_deforming_bicarbonate`：Na 不再随 fade 缩小——从 `(0.86, −0.20)` 线性滑到
  `(1.05, −0.55)`（新 const `NA_ION`），半径保持满值 `RADIUS_NA*scale`；与 O_right 的
  虚线离子键只在 `q ≤ 0` 时画（q>0 不画）；H_left、O_left 及其两条键仍按 (1−q) 缩小淡出；
  doc comment 同步改写。
- `build_inset_scene`：
  - 透明锚点改 `(±3.2, 0, ±1.5)`（半径 0.01、alpha 0）→ 包围盒 x ∈ [−3.21, 3.21]、
    z ∈ [−1.51, 1.51]。
  - 新 const `NA_ION: Local = (1.05, -0.55)`；`p ∈ [0.65, 0.90)`（CO₂ 升起段）与
    `p ≥ 0.90`（循环末段）都以 `push_atom(soda_anchor, NA_ION, RADIUS_NA, COLOR_SODIUM,
    INSET_SCALE)` 画满半径 Na⁺；`p < 0.65` 的两个阶段不变（Na 仍在完整 NaHCO₃ 里）。
- 测试：
  - `legend_has_four_colored_atoms_and_labels` 追加：逐行配对（按 z），球心 x == −28.0、
    标签 x == −24.0、`label.x − sphere.x == 4.0`（容差 1e-6）。
  - `inset_cycle_moves_hydrogen_reforms_co2_and_rises`：t=1.0 → 26 球（酸 20 + 变形 6）、
    Na 半径 == RADIUS_NA·INSET_SCALE（1e-6）、Na 位置 == lerp 结果（1e-3）、无虚线键、
    恰 1 个淡出 O 与 1 个淡出 H；t=1.8 → 24（酸 20 + CO₂ 3 + Na⁺ 1，位置 == 锚点 +
    (1.05, 0, −0.55)、满半径）；t=2.3 → 21（酸 20 + Na⁺ 1）；t=0.12/0.6/2.52 → 27 不变。
  - `inset_bounds_are_stable_across_phases`：期望 ±3.21 / ±1.51（循环 8 个时刻 + 加粉预览）。
  - `inset_soda_preview_shows_six_atom_bicarbonate` 不变（6 球 + 4 锚点）。

### 3. `README.md`

- 目录第 16 条：补「Na 变成 Na⁺ 离子留在溶液里漂、柠檬酸根也留在溶液里（生成的水不画成
  分子）」；图例改为「彩色小球与文字错开」。
- 第十六个模拟段落：反应句「（其余原子淡出）」→「（钠不消失——变成紫色的 Na⁺ 离子留在
  溶液里漂，其余原子淡出）」；图例行补「图例小球与文字错开不重合」；小窗描述补「钠不淡出：
  变成留在小窗里的紫色 Na⁺ 离子（满半径）」。
- 科学依据「教学简化」：改为「Na⁺ 留在溶液里漂（每次反应留下一颗紫色 Na⁺ 离子小球，
  钠原子始终守恒）、柠檬酸失去 3 个酸性 H 后变成柠檬酸根留在溶液里、生成的水不画成分子，
  Na⁺ 与柠檬酸根结合成柠檬酸钠的过程也不画」。
- 测试计数 267 → **272**（实测）；覆盖清单分子版条目补「图例球与文字间距 4.0」与
  「Na⁺ 留在溶液里漂（守恒 132/330、漂动不出瓶）」、小窗条目补「变形时 Na⁺ 满半径滑出成
  留在小窗里的 Na⁺ 离子」。
- 架构表 reaction 行未动（无失真声明，按 surgical 原则不改）。

## RED / GREEN evidence

1. **RED #1（编译失败）**：写完新测试后 `cargo test -p sci-sims reaction` →
   `error[E0425]: cannot find function sodium_ion_position`（×2）、
   `error[E0609]: no field na_ions on type reaction::BalloonReactionSim`（×3）等
   11 个编译错误 — 新状态不存在。
2. **RED #2（实现 mod.rs 后、molecules.rs 未动）**：35 passed / 3 FAILED —
   - `legend_has_four_colored_atoms_and_labels`：`图例球心 x = -28.0：-27`
   - `inset_cycle_moves_hydrogen_reforms_co2_and_rises`：`钠离子保持满半径，不再缩小：0.3276`
     （0.26·1.35·(1−q)，旧淡出行为）
   - `inset_bounds_are_stable_across_phases`：`t=0 的 x 下界`（旧锚点 ±3.01/±1.41）
   此时 `sodium_ions_stay_in_solution`、`five_scoops_is_limited_by_acid`（330/198）、
   `reset_clears_everything` 已绿。
3. **GREEN**：实现 molecules.rs 后 `cargo test -p sci-sims reaction` → **38 passed, 0 failed**
   （反应模块 37 → 38，+1 新测试）。

## Verification（全部自跑）

```
cargo fmt --all -- --check      → 干净（实现中跑过一次 fmt，把两处 push_atom 换行）
cargo clippy --workspace --all-targets -- -D warnings → 干净
cargo test --workspace          → 272 passed, 0 failed
  sci-app 34 / sci-core 15 / sci-sims 200 / sci-viz 23
cargo test -p sci-app co2_balloon → 2 passed（两个无头整屏测试未改动、未受影响）
```

README 计数 272 与实测一致。基线 267（progress.md 记录 sci-app 30/sims 199）→ 现在
sci-app 34（并发 sound-waves 任务同期 +4）+ sci-sims 200（本任务 +1）= 272。

## Deviations / notes

- **无数值偏离**：brief 钉死的常量、公式、阶段表、测试断言值全部按原文实现。
- `sodium_ions_stay_in_solution` 的 `≤ 7.5` 断言为确定性通过（seed 布局固定）。理论最坏
  基准半径 7.2 + 抖动 0.08 + 漂移 0.25 = 7.53，仅当基准半径≈满值且两个正弦同时≈+1 时才会
  触界；seed 0 的 132 颗离子实测未触。属 brief 自身给定的裕度，不是实现问题。
- METADATA note 在 brief 三句之外加了「（每次反应留下一颗紫色 Na⁺ 离子小球）」括号补注，
  属 spec「留给实现者的自由度：文案润色（术语与数字口径不变）」范围。
- 本任务期间并发 sound-waves agent 在改 sci-app（audio.rs/app.rs）；本任务未触碰 sci-app，
  全程无并发失败需要重试。
