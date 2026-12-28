# 任务报告 — 有丝分裂间期 DNA 复制特写小窗（mitosis replication inset）

日期：2026-12-27　执行者：实现 agent　工作区：`science/`（非 git 仓库，无提交）

## 1. 改了什么

| 文件 | 改动 |
| --- | --- |
| `crates/sci-sims/src/biology/mitosis.rs` | 新增间期特写小窗（几何常量 + 相位函数 + `emit_replication_inset`），在 `output()` 里按 `phase_progress() < 0.18` 接线；新增 3 个测试 |
| `crates/sci-sims/src/biology/basepair.rs` | **只做 helper 抽取**：把碱基球/氢键绘制与碱基配色抽成 `pub(crate)` 函数，常量改为 `pub(crate)`；basepair 自身外观与既有测试零变化 |
| `README.md` | 有丝分裂运行说明补「间期特写小窗：半保留复制（解旋→配对→两条）」段落、「小知识」段补一条、覆盖清单补一条、实测计数 337 → 341 |
| `.superpowers/sdd/2026-12-26-mitosis-replication/task-report.md` | 本报告 |

未动：主画面逻辑（`emit_cell_layers` / `emit_chromosomes`）、其它模拟、sci-app、progress.md。

### 小窗结构（钉死项全部落地）

- 只在**间期**（`phase_progress() < 0.18`）出现，其它阶段 `inset = None`；`q = p / 0.18`。
- 标题钉死「DNA 半保留复制 (semi-conservative replication)」，说明钉死「老链做模板，A 配 T、C 配 G，一条变两条」。
- 五个相位（q 分界 0.2 / 0.4 / 0.8 / 0.9）：
  1. `q∈[0,0.2)` 双螺旋静置自转（HELIX_RADIUS 5.2、TWIST TAU/5、12 对、骨架球 r 0.42、碱基球带字母）；
  2. `q∈[0.2,0.4)` 解开摊平成上下两条骨架行（碱基球居中，氢键在这一段断完 → 0 条氢键线）；
  3. `q∈[0.4,0.8)` 游离碱基从下方等待行按序飞回自己的槽位，就位后氢键逐条长出来；
  4. `q∈[0.8,0.9)` 两条新链分开（OLD_SLIDE 3.4 语义：老链各自带着一条新链往两边走）；
  5. `q∈[0.9,1.0)` 盘回并缩短成 X 形染色体剪影（四臂在中心交叉，尖端落在四个对角），衔接主画面前期形变。
- 固定序列 `ATGCATGCATGC`（12 位，6 个 A–T 对 + 6 个 C–G 对）；氢键数照抄 basepair：A–T 2 条、C–G 3 条。
- 取景用 4 个透明锚点球（molecules.rs 同款做法），各阶段构图不跳。

## 2. 复用决策：抽取 basepair 的 helper（不是本地重写）

理由：简报优先要求抽 `pub(crate)` helper；本任务里能真正共享的正是「视觉语法」本身，
抽出来比复制一份常量更不容易走样。具体做法：

- 新增 `pub(crate) fn base_color(letter) -> Rgba`、`bond_count(letter) -> usize`、`complement_letter(letter) -> &'static str`
  —— 内部仍走 `Base::A.color()` 等原有实现，只有一份真值。
- 把 `BasePairSim::push_base` / `BasePairSim::draw_hydrogen_bonds` 提升为模块级 `pub(crate) fn`
  （`push_base` 的参数由 `Base` 改为 `&'static str` 字母，basepair 调用点改为 `base.letter()`）。
- 常量 `SPACING / ROW_Z / BASE_INNER_Z / BASE_RADIUS / BACKBONE_RADIUS / HELIX_RADIUS / HELIX_BASE_RADIUS / TWIST / OLD_SLIDE /
  COLOR_BACKBONE / COLOR_HBOND / COLOR_LETTER` 改为 `pub(crate)`。

零视觉变化：`Base::color/hydrogen_bonds/complement` 的实现没动，绘制参数一个没改，
basepair 的 13 个既有测试全部原样通过（未改任何断言）。mitosis 侧只 import 这些 helper 与常量。

## 3. TDD：RED / GREEN 证据

**RED**（把 `output()` 里的 inset 临时改成恒为 `None`，`cargo test -p sci-sims biology::mitosis`）：

```
test biology::mitosis::tests::replication_inset_pairs_bases_progressively ... FAILED
test biology::mitosis::tests::inset_present_only_during_interphase ... FAILED
test biology::mitosis::tests::replication_inset_is_deterministic ... FAILED
test result: FAILED. 5 passed; 3 failed; 0 ignored; ...
  panics: 'inset' / 'interphase inset' / 'inset'
```
（既有 5 个 mitosis 测试仍然通过 → 失败确实来自新功能，不是回归。）

**GREEN**（恢复接线后）：

```
cargo test -p sci-sims biology → test result: ok. 38 passed; 0 failed
cargo test --workspace        → TOTAL: 341  FAILED: 0
cargo fmt --all -- --check    → FMT OK
cargo clippy --workspace --all-targets -- -D warnings → Finished（0 warning）
```

3 个新测试：
- `inset_present_only_during_interphase`：p=0.05 → `inset.is_some()` 且标题/说明逐字相等、场景有球有线；p=0.5、p=0.9 → `None`。
- `replication_inset_pairs_bases_progressively`：q=0.3 → 0 条氢键虚线；q=0.7 → 44 条（0 < 44 < 60）；q=0.8 → 60 条（= 2×(2×6+3×6)）；
  q=0.999 → X 剪影：≥4 条线段穿过中心 2.5 半径内，且 4 个尖端球落在 (x,z) 四个对角。
- `replication_inset_is_deterministic`：同相位两次构建 `output()` 完全相等（`SimOutput: PartialEq`）。

另外做了一次几何自查（临时 dump 各相位球/线统计 + ASCII 投影，已删除该临时代码）：
螺旋 24 骨架 + 24 碱基 + 30 氢键；摊平 0 氢键；配对中 14 → 44 → 60 条氢键递增；
X 末端 4 条臂在原点交叉、4 个尖端在 (±9, 0, ±9)。

## 4. 与简报的偏差（都记在这里）

1. **满配氢键数是 60 而不是 30**：小窗按「一条变两条」画出**两个**子分子（每个 12 对），
   所以满配氢键 = 2 × 30 = 60 条。简报里「30 条 = 2×6+3×6」对应的是**一条** 12 对链的氢键总数
   （本实现的固定序列正好 6 个 A–T 对 + 6 个 C–G 对 → 30 条/子分子）。测试同时断言了
   `full == 60` 与 `full/2 == 30`，两种读法都成立。
2. **摊平段没有氢键线**：简报第 2 段描述里写了「氢键线」，但同一份简报把测试钉死为
   「q=0.3 时氢键线数为 0」。按钉死的测试实现：解旋段把原来的氢键一根根断开（q=0.3 时已断完），
   氢键在第 3 段随新碱基就位重新长出来。
3. **X 剪影在 q=0.999 验证而不是 q=1.0**：小窗只在 `p < 0.18` 时存在，q=1.0 不可达；
   q=0.999 时形变系数 ease(0.99)≈0.9997，X 已完全成形。
4. **「老链左右各带一条新链」的实现方式**：画面里两个子分子（各 = 一条老链 + 一条新链）在第 4 段
   沿相反方向分开（OLD_SLIDE 3.4），第 5 段分别缩成 X 的两条交叉杆（每条杆 = 一条老链带着一条新链）。
5. **等待行只显示接下来 3 个游离碱基**（小半透明、无字母），不是把 24 个碱基全画在池子里
   —— 小窗口太窄，全画会糊成一团；飞行中的那个碱基仍带字母。

## 5. 实测计数

- `cargo test --workspace`：35 + 15 + 268 + 23 = **341** 通过，0 失败（sci-sims 268 = 原 265 + 本任务 3）。
- README 覆盖清单计数已更新为 341（与实测一致）。
- 注意：另有两名 agent 并行在改 `acoustics/`、`metals/`，他们也在写 README 的同一行计数；
  我写入时实测为 341，最后一次全量测试仍为 341。

## 6. 遗留 / 建议

- 主画面间期仍是「粗粒度的 replicated 形态」，特写小窗只做特写，没有回头改主画面（按简报「不做」项）。
- 小窗里没有画碱基对的「错误碱基被弹开」桥段（那是 basepair 模拟的教学点，简报明确不做）。
