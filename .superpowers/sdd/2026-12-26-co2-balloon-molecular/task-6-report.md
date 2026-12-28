# Task 6 report — 反应物与产物分子结构小图（右侧三张常驻参考卡）

Date: 2026-12-26. Brief: `task-6-brief.md`（全钉死：anchor/scale/corridor/标签文案/4 个测试）。
TDD: 先写 4 个新测试跑 RED（卡区空），再实现到 GREEN。无 git，本报告为台账。

## Changes per file

### crates/sci-sims/src/reaction/molecules.rs
- 常量块（INSET_SCALE 之后）：`COLOR_LABEL_TEXT = rgb(241,245,249)`（图例/卡标签同色，
  从 push_legend 的内联值抽成）、`COLOR_ACIDIC_H = rgb(251,191,36)`、`CARD_SCALE = 0.55`、
  三张卡 anchor `(19.5,0,21.0) / (19.5,0,13.5) / (19.5,0,7.5)`、`CARD_LABEL_GAP = 3.2`、
  `CARD_CAPTION_Z = 16.4`、字号 `9.0 / 8.0`、钉死文案
  「柠檬酸 C₆H₈O₇」「小苏打 NaHCO₃」「二氧化碳 CO₂」「金色 = 3 个酸性 H⁺」。
- `push_molecule_cards(scene)`：柠檬酸卡（3 个酸性 H 金色）+ 小苏打卡 + CO₂ 卡 + 3 个名称
  标签（at = anchor.z − 3.2，size 9.0）+ 1 条金色说明（(19.5,0,16.4)，size 8.0）。
  全部几何实测落 corridor：球心 x ∈ [17.8, 21.2] ⊂ [12,26]，z ∈ [4.3, 21.74] ⊂ [0.5,24.4]
  （标签锚点 z 4.3 / 10.3 / 16.4 / 17.8 亦在廊内）。
- 最小侵入金色酸性 H：`push_citric_acid_hiding` 增加 `acidic_color: Rgba` 参数；
  `push_citric_acid` 与 5 个 inset 调用点传 `COLOR_HYDROGEN`（既有调用者外观零变化），
  仅卡路径传 `COLOR_ACIDIC_H`。
- `push_legend` 改用 `COLOR_LABEL_TEXT`（值与原内联相同，图例外观不变，图例测试仍绿）。
- 新测试 2 个：`molecule_cards_have_pinned_atoms_and_colors`、`molecule_card_labels_present`
  （断言用字面量 30 / 3 / 0.55·RADIUS_H / 走廊 12–26 与 0.5–24.4 / 逐字文案 / 9.0 与 8.0，
  不依赖实现常量）。

### crates/sci-sims/src/reaction/mod.rs
- import 加 `push_molecule_cards`；`add_scene` 末尾（`push_legend` 之后）常驻调用——
  Empty / PowderAdded / Reacting / Done 全阶段都画。
- 卡区过滤（唯一对既有测试的改动，不改任何期望数字）：
  - `atom_spheres` 加 `s.center.x < 12.0`（它同时是 `count_color` 的底座，覆盖全部守恒计数）；
  - `balloon_co2_atoms` 加 `s.center.x < 12.0`（卡上的 C/O 半径 0.121/0.11 < 0.16，不过滤会被
    误收进气球内 CO₂ 断言）。
  两者缺一不可：卡原子 x≈19.5 会让 `flight_positions_stay_finite_and_inside_scene` 的
  `|x| ≤ 12` 断言、`empty_scene_shows_spoon_legend_and_limp_balloon` 的「空瓶无原子」、
  Na 132 / 330 守恒计数全部翻红。加过滤后全部原数字保持绿。
- 新测试 2 个：`molecule_cards_present_in_every_stage`（Empty / 加粉后 / Done 卡区均 30 球）、
  `card_atoms_excluded_from_conservation_counts`（卡区确有 1 个小苏打卡 Na；过滤后
  默认 132、5 勺结束 330 与既有断言同数字）；辅助 `card_spheres`（x ≥ 12）。

### README.md
- 第十六个模拟段新增一条：右侧三张常驻分子参考小图（柠檬酸 21 原子、3 个酸性 H 金色
  「金色 = 3 个酸性 H⁺」、其余 H 白；小苏打 6 原子；CO₂ 3 原子直线形；带化学式名称标签；
  静态对照、不参与反应计数）。
- 覆盖清单「气球反应（分子版）」补：三卡 30 原子落走廊、金色 = 3 个酸性 H⁺、文案逐字、
  每阶段常驻、卡区排除在守恒计数之外（132 / 330 不变）。
- 测试计数 272 → 300（实测，见下）。

## RED / GREEN evidence

- RED（stub `push_molecule_cards` 为空体、`add_scene` 未调用时跑 `cargo test -p sci-sims reaction`）：
  `FAILED. 38 passed; 4 failed`
  - `molecule_cards_have_pinned_atoms_and_colors`: 0 ≠ 30（卡区无球）
  - `molecule_cards_present_in_every_stage`: 0 ≠ 30（空瓶阶段）
  - `card_atoms_excluded_from_conservation_counts`: 卡区 Na 0 ≠ 1
  - `molecule_card_labels_present`: labels 0 ≠ 4
  既有 38 个全绿（卡未实现所以旧数字不受影响）。
- GREEN（实现后）：`cargo test -p sci-sims reaction` → `42 passed; 0 failed`（38 + 4，
  既有测试期望数字一个没改）。

## Verification（全部自跑）

```
cargo fmt --all -- --check                                  → 干净（fmt --all 修过 2 处换行）
cargo clippy --workspace --all-targets -- -D warnings       → 干净
cargo test -p sci-sims reaction                             → 42 passed
cargo test -p sci-app co2_balloon                           → 2 passed（sci-app 零改动，
  corridor 未动 z 包围盒：卡球最高 z 21.68 < 气球顶 26.6）
cargo test --workspace                                      → 300 passed, 0 failed
  （sci-app 34 / sci-core 15 / sci-sims 228 / sci-viz 23）
```

## Measured counts & 并发说明

- 我的贡献：sci-sims reaction 38 → 42（+4）。
- 计数两次实测：第一次 workspace 296（34/15/224/23）；期间并发 sound-waves 任务在
  `crates/sci-sims/src/acoustics/mod.rs`（20:08）落了 4 个声学测试，第二次实测 settled 总数
  **300**（34/15/228/23，全绿）。README 按台账惯例写实测总数 300（272 → 300；其中本任务
  +4，声学并发 +24 累计）。若 sound-waves 后续也改计数，以其实测为准。

## Deviations

1. `atom_spheres`（不只按色计数的 helper）也加了 `x < 12`：它是多个非计数断言的底座
   （空瓶无原子、`|x| ≤ 12` 有界），不做则既有测试必翻红；brief 的意图（守恒计数不含卡区、
   期望数字不变）由此达成，且比逐个 helper 加过滤更小改动。
2. RED 用空 stub 而非编译失败：brief 要求 RED = 「卡区无球/无标签」，stub 让 4 个测试可编译
   并以 0≠30 / 0≠4 / 0≠1 失败，证据更明确；GREEN 时填实现。
3. 无 corridor 微调：钉死的 anchor/scale 一次落廊，sci-app 两个 co2 headless 测试未动仍绿。

## 未动文件

sci-app、sci-core、sci-viz、lib.rs、progress.md、`.superpowers/` 其它文件——均未修改。
