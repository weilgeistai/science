### Task 6: 反应物与产物分子结构小图（用户 2026-12-26 追加，小设计已批准）

**Files:**
- Modify: `crates/sci-sims/src/reaction/molecules.rs`（卡片常量 + `push_molecule_cards` + 酸性 H 金色 + 2 个新测试）
- Modify: `crates/sci-sims/src/reaction/mod.rs`（`add_scene` 常驻调用 + 原子计数 helper 加 x<12 过滤 + 2 个新测试）
- Modify: `README.md`（该模拟段落/覆盖清单/测试计数按实测）
- 不动：sci-app、sci-viz、sci-core、`.superpowers/` 台账；既有测试的期望数字一律不改

**视觉（钉死）：**
- 右侧竖排三张**常驻**小图（`add_scene` 所有阶段都画：Empty / PowderAdded / Inflating / Done）：
  - 柠檬酸卡：anchor `(19.5, 0, 21.0)`，scale `CARD_SCALE = 0.55`，21 原子；**3 个酸性 H 用金色**
    `COLOR_ACIDIC_H = Rgba::rgb(251, 191, 36)`，其余 H 保持白。
  - 小苏打卡：anchor `(19.5, 0, 13.5)`，scale 0.55，6 原子。
  - CO₂ 卡：anchor `(19.5, 0, 7.5)`，scale 0.55，3 原子直线形。
- 标签（颜色与 `push_legend` 的标签同色；若该色目前内联，抽成常量复用，图例外观不得变）：
  - 每卡名称 label：`at = (19.5, 0, anchor.z − 3.2)`、`size 9.0`，text 钉死：
    「柠檬酸 C₆H₈O₇」/「小苏打 NaHCO₃」/「二氧化碳 CO₂」。
  - 柠檬酸卡附加说明 label：`at = (19.5, 0, 16.4)`、`size 8.0`，text「金色 = 3 个酸性 H⁺」。
- **corridor（钉死）**：卡片全部几何（球心、多边形角、标签锚点）落在 `x ∈ [12.0, 26.0]` 且
  `z ∈ [0.5, 24.4]`——保证场景 z 包围盒与既有取景裕量不变（sci-app 的两个 co2 headless 测试
  一个字都不改仍须全绿）。若实现后发现需要微调位置，只允许在 corridor 内移动并记录。
- 实现：复用 `push_citric_acid` / `push_sodium_bicarbonate` / `push_co2` 的几何；酸性 H 金色用
  最小侵入方式（内部布局函数加颜色参数或加 card 变体），**既有调用者的外观完全不变**。

**测试（钉死）：**
- `molecules.rs`：
  - `molecule_cards_have_pinned_atoms_and_colors`：卡区（`x ≥ 12`）球数恰 30（21+6+3）；金色球恰 3、
    半径 == 0.55·RADIUS_H；卡片原子坐标有限且在 corridor 内。
  - `molecule_card_labels_present`：卡区 label 恰 4，text 与上面钉死文案逐字一致，size 9.0/8.0。
- `mod.rs`：
  - `molecule_cards_present_in_every_stage`：Empty、加粉后、Done 三个阶段卡区球数均 == 30。
  - `card_atoms_excluded_from_conservation_counts`：把守恒计数 helper 加 `x < 12` 过滤后，
    默认 Na==132 / 五勺 Na==330 的既有断言**不改任何期望数字**仍全绿。
- 既有原子计数 helper（凡按颜色数原子球的）统一加 `x < 12`（卡区）过滤；其它测试不动。

**Step 1（TDD）**：先写上述 4 个新测试跑 RED（卡区无球/无标签），再实现到 GREEN。
**Step 2（验证）**：
```bash
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings \
  && cargo test -p sci-sims reaction && cargo test -p sci-app co2_balloon && cargo test --workspace
```
预期：全绿；sci-app 的 co2 headless 2 测未改动仍绿；README 测试计数 = 实测总数（当前 292，会加 4）。

**并发注意**：一位复审员正在读 acoustics 并跑全仓测试——你编辑 reaction 文件的半编辑态可能让它
或你的 cargo 出现瞬时失败：等 ~60 s 重试一次并记录。
