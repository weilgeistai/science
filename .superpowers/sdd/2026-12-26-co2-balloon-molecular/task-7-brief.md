### Task 7: 反应式上墙 + 生成的水分子留在瓶里（用户 2026-12-26 批准；**必须等 Task 6 落地后开工**）

**Files:**
- Modify: `crates/sci-sims/src/reaction/molecules.rs`（`push_water` + 反应式两行标签 + 2 个新测试）
- Modify: `crates/sci-sims/src/reaction/mod.rs`（`WaterMolecule` 状态/生成/渲染 + METADATA note 再改 +
  3 个新测试 + 既有 H/O 计数口径更新）
- Modify: `README.md`（水分子句 + 完整反应式 + 覆盖清单 + 计数实测）
- 不动：sci-app、sci-viz、`.superpowers/` 台账；特写小窗循环本身不变

**背景：** 原设计「水不画分子」由用户 2026-12-26 推翻——水必须显示。化学口径不变：
1 次 react_once = 1 个 NaHCO₃ + 1 个酸性 H⁺ → 1 个 CO₂（飞瓶进气球）+ 1 个 H₂O（**留瓶**）+ Na⁺/柠檬酸根。
水的原子来历：小苏打剩下的第 3 个 O + 柠檬酸转过来的酸性 H——守恒严格成立。

**常量/几何（钉死）：**
- `push_water(scene, anchor, scale)`：O 在 anchor（`COLOR_OXYGEN`，半径 `RADIUS_O`）；两个 H
  （`COLOR_HYDROGEN`，半径 `RADIUS_H`）偏移钉死 `H = anchor + scale·(±0.127, 0.098, 0)`
  （O–H 键长 0.16、H–O–H ≈ 104.5°）；两条 O–H 键线宽 `BOND_WIDTH`；无 H–H 键。
- `struct WaterMolecule { pos: Vec3, phase: f32 }` + `water: Vec<WaterMolecule>`。
- `react_once`：在 `na_ions.push` **之后**追加一次 `phase = rng.unit_f32()*TAU` 抽取并
  `water.push(WaterMolecule { pos: p, phase })`（`p` 同 Na⁺ 的小苏打位置；下游 flight slot 值
  随 rng 流再变一次——无按值断言，同 Task 5 先例）。
- 渲染漂移（`t = time as f32`）：`pos + Vec3::new(0.2·sin(t·0.9+φ), 0.18·sin(t·0.8+1.1φ),
  0.15·cos(t·1.0+0.9φ))`，无键线以外的额外元素；界内断言同 Na⁺：`(x²+y²)½ ≤ 7.5`、
  `0.25 ≤ z ≤ 2.9`；`reset` 清空。
- 反应式标签（常驻，颜色用图例标签色常量）：
  - 「反应式：柠檬酸 + 3 小苏打 →」`at (−24.0, 0, 10.6)`、size 8.0；
  - 「柠檬酸钠 + 3 水 + 3 二氧化碳 ↑」`at (−24.0, 0, 9.4)`、size 8.0（水不带 ↑——留瓶）。
- METADATA note：「生成的水不画分子」改为「生成的水分子（红 O 白 H 的小 V 形）留在瓶底溶液里漂」；
  其余口径不动。

**测试（钉死）：**
- `molecules.rs`：
  - `push_water_draws_o_two_h_and_pinned_angle`：3 球 2 线；|H−O| == 0.16·scale（1e-6）；两 H 点积
    得角 104.5°（容差 1e-3）；颜色红/白。
  - `equation_labels_are_pinned`：恰 2 个新 label，text 逐字、x == −24.0、z == 10.6/9.4、size 8.0。
- `mod.rs`：
  - `water_molecules_stay_in_solution`：默认 2 勺反应 1 次 → `water.len()==1` 且 3 个原子球在界内；
    跑到 Done → `water.len()==132` 且 `== na_ions.len()`；0.5 s 内至少一个水分子位移 > 1e-3 且仍在界内。
  - `water_counts_one_per_reaction`：任意相邻两次反应之间，场景 H 色球总数恰好 +3、O 色球总数恰好
    +1（直接数球）；5 勺 Done → `water.len()==198`。
  - `reset_clears_everything` 追加 `water.is_empty()`。
  - 既有断言 H/O 总数的测试按新口径核对更新（期望值变化逐条记录在报告里）。
- README：目录第 16 条与运行说明补「反应式上墙、生成的水分子留在瓶底漂」；科学依据小节写出
  完整反应式 `C₆H₈O₇ + 3 NaHCO₃ → Na₃C₆H₅O₇ + 3 H₂O + 3 CO₂↑` 并把「水不画分子」句改掉；
  覆盖清单 + 实测计数。

**Step 1（TDD）**：先写 5 个新测试看 RED → 实现到 GREEN。
**Step 2（验证）**：`cargo fmt --all -- --check && cargo clippy --workspace --all-targets
-- -D warnings && cargo test -p sci-sims reaction && cargo test -p sci-app co2_balloon &&
cargo test --workspace` 全绿；README 计数 = 实测。
