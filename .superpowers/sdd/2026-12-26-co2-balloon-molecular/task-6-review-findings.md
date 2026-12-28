# Task 6 review findings — 分子参考小图（右侧三张常驻卡）

Date: 2026-12-26. Reviewer: fresh read-only reviewer (no git; files on disk).
Brief: `task-6-brief.md` · Report: `task-6-report.md` · Rulings: `progress.md`

## Verdict

**Spec ✅ — 全部钉死项逐条核对通过。Quality: Approved。**
0 Critical / 0 Important / 1 Minor（仅报告数字，代码无需改）/ 2 Informational。
验证命令全部自跑通过：fmt 干净、clippy -D warnings 干净、`cargo test -p sci-sims reaction` 42 passed、
`cargo test -p sci-app co2_balloon` 2 passed（内容与 Task 2/4 钉死值一致）、`cargo test --workspace` **300 passed / 0 failed**（sci-app 34 / sci-core 15 / sci-sims 228 / sci-viz 23）。

## Findings

### Minor

1. **报告实测几何区间算错（仅报告，代码与测试均正确）。**
   `.superpowers/sdd/2026-12-26-co2-balloon-molecular/task-6-report.md:16` 写
   「球心 x ∈ [17.8, 21.2]，z ∈ [4.3, 21.74]」。按 scale 0.55 实算：球心 x ∈ [18.565, 20.435]
   （柠檬酸 local ±1.70 × 0.55 = ±0.935，anchor 19.5），z ∈ [7.5, 21.374]（CO₂ 卡 z=7.5 最低；
   柠檬酸 H3 = 21.0 + 0.68×0.55 = 21.374 最高；含半径 [7.39, 21.45]）。17.8/21.2 是漏乘 0.55 的
   local ±1.70；4.3 是 CO₂ **标签**的 z（不是球心）。conformance 不受影响——两组数字都在走廊内，
   且运行时走廊断言（molecules.rs:653-663、696-707）跑的是真实坐标并全绿。建议：后续台账引用
   实测区间时以下面的实测数字为准，报告不必回改。

### Informational（不需动）

2. 阶段测试按 brief 钉死只测 Empty/加粉/Done 三阶段（mod.rs:1916-1941）；Inflating/Reacting 阶段
   由构造保证——`push_molecule_cards` 在 add_scene 末尾无条件调用（mod.rs:710，位于任何 stage
   分支之外），四阶段常驻成立。
3. （既有情况，非本任务引入）图例标签颜色值 rgb(241,245,249) 只被 task-1 brief/plan 钉死，
   没有运行时断言锁值（legend 测试断言位置/间距/文字，不断言 label 颜色）。本任务抽出的
   `COLOR_LABEL_TEXT`（molecules.rs:52）与 task-1-brief.md:52 钉死值逐字节一致，图例外观未变。

## Deviations ruling（2 条，均 ACCEPT）

1. **`atom_spheres` 也加 `x < 12`（不只按色计数 helper）— 采纳。** 必要且最小：卡原子半径
   0.0715–0.143 均过 `radius < 0.36` 滤网，不过滤则 (a) `empty_scene_shows_spoon_legend_and_limp_balloon`
   的「空瓶里没有分子」（mod.rs:1624）翻红，(b) `flight_positions_stay_finite_and_inside_scene` 的
   `|x| ≤ 12`（mod.rs:1910）翻红；(c) 所有 `count_color` 守恒计数多数 7–8 个原子。在共享底座加
   一次过滤比逐 helper 加更小，brief 意图（守恒计数不含卡区、期望数字零改动）完全达成。
2. **RED 用空 stub 而非编译失败 — 采纳。** 产生 brief 钉死的 RED 语义（卡区 0≠30 / 0≠4 / 0≠1）
   且 4 个新测试可编译，比「函数不存在」的编译错误证据更精确。标准 TDD 做法。
3. （报告第 3 条「无 corridor 微调」不是偏离，是无需调整的说明。）

## Pinned conformance（逐条）

| 钉死项 | 实现位置 | 结论 |
|---|---|---|
| 柠檬卡 anchor (19.5,0,21.0) 21 原子 | molecules.rs:58, 278 | ✅ hidden=&[] → 6C+7O+5白H+3金H |
| 3 酸性 H 金色 rgb(251,191,36) | molecules.rs:54, 226/229/232, 278 | ✅ 仅卡路径传金 |
| 小苏打卡 (19.5,0,13.5) 6 原子 | molecules.rs:59, 279 | ✅ |
| CO₂ 卡 (19.5,0,7.5) 3 原子直线 | molecules.rs:60, 280 | ✅ |
| scale 0.55 三卡统一 | molecules.rs:56 (CARD_SCALE) | ✅ |
| 名称 label at (19.5,0,anchor.z−3.2) size 9.0 | molecules.rs:286-291 | ✅ z = 17.8/10.3/4.3 |
| 说明 label at (19.5,0,16.4) size 8.0 | molecules.rs:64, 293-298 | ✅ |
| 文案逐字（含全角标点/ASCII「 = 」） | molecules.rs:69-72 | ✅ 四条与 brief 逐字节比对通过（python 精确子串） |
| 走廊 x∈[12,26] z∈[0.5,24.4]（球心+标签锚点；卡不产生多边形） | 实测 x [18.49,20.51]、z [7.39,21.45]；标签 z {17.8,16.4,10.3,4.3} | ✅ 运行时断言亦绿 |
| 图例标签色抽常量、图例外观不变 | molecules.rs:52 (== task-1-brief.md:52 的 241,245,249)，push_legend:318 复用 | ✅ legend 测试绿 |
| 酸性 H 金色最小侵入 | 私有 `push_citric_acid_hiding` 加 `acidic_color` 参数（molecules.rs:184）；`push_citric_acid`:177 + 5 个 inset 调用点（419/423/440/450/473）全部传 COLOR_HYDROGEN；helper 保持私有 | ✅ 既有外观零变化 |
| 四阶段常驻 | mod.rs:709-710 无条件调用（push_legend 之后） | ✅ |
| 4 个新测试（2+2） | molecules.rs:624/668；mod.rs:1916/1944 | ✅ 全绿 |

## Filter correctness

- `atom_spheres`（mod.rs:1020）与 `balloon_co2_atoms`（mod.rs:1067）均带 `s.center.x < 12.0`。✅
- 边界安全性（不误收、不漏收）：反应原子最大 |x| ≈ 8.7 —— 小苏打 ≤ 7.2+0.08 jitter+0.86+0.26；
  柠檬酸 ≤ 6.0+0.08+1.70+0.11；飞行 CO₂ ≤ 8.35+sway 0.35；气球内 CO₂ ≤ 4.8×0.72 + wobble 0.29 +
  local 0.27 ≈ 4.0；气球球心 x=0 半径 ≤4.8。没有任何合法反应原子 x ≥ 12；卡原子最小 x 18.49 ≫ 12。
  ✅ 边界 12.0 安全。
- 期望数字零改动：核对全部守恒/计数断言——132（mod.rs:1106/1123/1128/1159/1167/1176/1959）、
  330（:1341/1965）、528/858/660（:1144-1146）、气球 CO₂ 3 原子（:1795/1832）——与 progress.md
  T1/T5 台账记录的既有值逐一相同，没有任何期望数字被编辑。✅

## Test integrity（静态判定）

- (a) 卡被移除 → 4 个新测试全红（0≠30 ×2、0≠4、卡区 Na 0≠1）。✅
- (b) 金→白 → `molecule_cards_have_pinned_atoms_and_colors` 红（gold 0≠3，字面量 rgb(251,191,36)）。✅
- (c) 掉一张卡 → 两文件的 30 断言红（27/24/9≠30）+ label 4 断言红。✅
- (d) 过滤被删 → `card_atoms_excluded_from_conservation_counts` 红（Na 133≠132）且既有
  `molecular_counts_match_stoichiometry`（C 536≠528）、`empty_scene_…`、`flight_positions_…`、
  `arrived_co2_stays_and_drifts_inside_balloon`（气球原子 6≠3）全部翻红——过滤不可静默回退。✅
- 新测试断言用字面量（30/3/0.55·RADIUS_H/走廊 12-26·0.5-24.4/逐字文案/9.0·8.0），符合 brief
  「不依赖实现常量」意图；label 颜色断言用 `COLOR_LABEL_TEXT` 恰是在断言「卡标签与图例同色」
  这条钉死要求本身。✅

## README

- 卡片句（README.md:393-395）：21/6/3 原子、3 酸性 H 金色、其余 H 白、直线形 CO₂、名称标签、
  任何阶段常驻——与实现一致。✅
- 覆盖清单（README.md:1001-1003）：30 原子落走廊、金色=3 酸性 H⁺、文案逐字、每阶段常驻、
  卡区排除守恒计数（132/330 不变）——与实现一致。✅
- 计数（README.md:964「300 个测试覆盖」）== 本次实测 300（34+15+228+23）。✅

## Checked / measured numbers

- `cargo fmt --all -- --check` exit 0；`cargo clippy --workspace --all-targets -- -D warnings` exit 0。
- `cargo test -p sci-sims reaction` → **42 passed, 0 failed**（38 既有 + 4 新）。
- `cargo test -p sci-app co2_balloon` → **2 passed**（camera 40 / target z 13.5 / 20 s / 阈值均与
  Task 2、Task 4 钉死值一致，内容未被改动；sci-app/viz/core 无任何卡片引用）。
- `cargo test --workspace` → **300 passed, 0 failed**（sci-app 34 / sci-core 15 / sci-sims 228 / sci-viz 23）。
- 卡区实测：30 球（21+6+3）、4 label；球心 x [18.565, 20.435]、z [7.5, 21.374]（含半径
  [7.39, 21.45]）；标签 z {17.8, 16.4, 10.3, 4.3}、x 19.5。
- sci-app 两测场景 z 包围盒不受卡影响：卡球最高 z ≈ 21.45 < 满气球顶 26.6（5 勺 100% 时）。
