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
