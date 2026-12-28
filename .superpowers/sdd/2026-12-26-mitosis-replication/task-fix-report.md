# 修复报告 — 有丝分裂间期 DNA 复制特写小窗（fix round 1）

日期：2026-12-27　执行者：实现 agent　范围：`crates/sci-sims/src/biology/mitosis.rs`
（唯一改动的代码文件；未动 `basepair.rs`、README、台账；工作区非 git 仓库，无提交）

依据：`.superpowers/sdd/2026-12-26-mitosis-replication/task-review-findings.md`（评审 findings）
＋ 协调者对 F1/F2/F3/F4/F7 的裁定。F5、F6 及「已接受不改」清单全部原样保留。

---

## 0. 总体结论

| 项 | 结果 |
| --- | --- |
| F1 两条子分子画在同一个坐标 | 已修（双螺旋段只画原来那一条双链；X 形段两条链横向错开） |
| F2 氢键连错对象 / 键长 0 | 已修（氢键只连同一个双链内的两条链；双螺旋段键长 1.14，摊平段 0 条） |
| F3 五段故事 0.576 s 演完 | 已修（独立时钟 `INSET_STORY_SECONDS = 5.0`；可见窗口放宽到 p < 0.35） |
| F4 确定性测试近乎空测 | 已修（两个独立实例走同样步数，比较完整 `output()` 含 inset） |
| F7 阶段标签压住等待行 | 已修（z 从 −26.8 移到 −29.0，与等待行间距 1.8 Å → 4.0 Å） |
| 验证 | `cargo fmt --all -- --check` ✅；`cargo clippy -p sci-sims --all-targets -- -D warnings` ✅ 0 warning；`cargo test -p sci-sims biology` ✅ 43/43；`cargo test --workspace` ✅ 365/365 |

⚠️ `cargo clippy --workspace --all-targets -- -D warnings` 目前仍失败，但**全部 16 个错误都在
`crates/sci-viz/src/lighting.rs`**（并行 sci-viz agent 在途的新模块，`dead_code` 报错），
与本任务无关；等待 60 s 重试过一次仍然如此。本 crate 单独 clippy 全绿。

---

## 1. 术语与模型（本次修复的基准）

四条链的语义在代码里写进了注释，评审报告的「老链 T / 老链 O」与下标一一对应：

- 链 0 = 老链 T（模板链，字母 = `ATGCATGCATGC`）
- 链 1 = 新链 N1（链 0 的互补链）
- 链 2 = 老链 O（链 0 的互补链）
- 链 3 = 新链 N2（链 2 的互补链）

于是：

- **复制前那条双螺旋 = 老链 0 + 老链 2**（A↔T 互补，12 对、30 条氢键）；
- **复制后两个子分子（daughter duplex）= (老链 0, 新链 N1) 与 (老链 O, 新链 N2)**，即 F1 裁定里的
  「duplex 1 = original strand 1 + its new partner、duplex 2 = original strand 2 + its new partner」，
  也正好是 F2 裁定里的「strand pair (0,1) 与 (2,3)」；
- 半保留：每个子分子保留一条老链 ✓。

---

## 2. F1 [high] 两条子分子画在同一个坐标

### 旧行为

`repl_helix(i, top, spin)` 只吃一个 `top` 布尔量，`repl_point` 用 `s % 2 == 0` 决定它，
于是链 0 与链 2（同为偶数链）拿到**完全相同**的螺旋角位置；`repl_x_target(d, i)` 更是完全不看链号，
链 0/1 落在同一条对角线、链 2/3 落在另一条。

评审实测（旧实现）：双螺旋段 24 个碱基球只落在 **12 个位置**上，12 个位置各被两个不同字母精确覆盖；
X 形段 48 个碱基球只落在 **36 个位置**上，12 处叠字。

### 新行为

1. `repl_helix(i, strand, spin)` 改成吃**链号**：老链 0 取角位置 0、老链 2 取角位置 +π
   （两条老链分居螺旋的两个相对位置）。
2. `repl_point` 的双螺旋分支只对**老链**（偶数链 0、2）生效；新链 1、3 在双螺旋段**根本不存在**
   （配对阶段才出现），因此双螺旋段画面上只有原来那一条双链。
3. `repl_x_target(d, s, i)` 加上链号：同一个子分子的两条链沿臂的**垂向**各错开
   `REPL_X_STRAND_OFFSET = 0.9 Å`（老链在 +侧、新链在 −侧，顺序不翻转，避免过渡时两条链穿过彼此），
   于是每条姐妹染色单体读起来是一条双链，而不是一根重合的线。
4. 配对阶段两个子分子本来就在不同行（链 0/1 在 z = +5.4 / −5.4，链 2/3 在 z = −11.0 / −21.8），
   本次未改动，并用测试钉死。

### 实测数字（修复后，用场景里的碱基球/字母坐标统计）

| q | 碱基球数 | 不同坐标数 | 字母数 | 不同字母位置数 | 碱基球最近间距 |
| --- | --- | --- | --- | --- | --- |
| 0.05（双螺旋） | 24 | **24** | 24 | **24** | 2.700 |
| 0.10（双螺旋） | 24 | **24** | 24 | **24** | 2.700 |
| 0.30（摊平） | 24 | 24 | 24 | 24 | 3.686 |
| 0.50（配对中） | 30 | 30 | 30 | 30 | 2.640 |
| 0.70（配对中） | 42 | 42 | 42 | 42 | 2.640 |
| 0.80（配满） | 48 | 48 | 48 | 48 | 2.640 |
| 0.95（分开） | 48 | 48 | 48 | 48 | 1.276 |
| 0.999（X 形） | 48 | **48** | 48 | **48** | 1.731 |

（旧实现对应值：双螺旋 24 → 12 个位置、X 形 48 → 36 个位置。）

链间距离实测：两个子分子的老链间距 q=0.4 → 16.40、q=0.7 → 16.40、q=0.85 → 20.09（分开阶段
各向外漂移 `OLD_SLIDE`）；X 形阶段 q=0.999 → 3.26（交叉但不重合）、同一条染色单体里两条链 1.90。

---

## 3. F2 [medium] 氢键连错对象、键长退化

### 旧行为

`q < 0.4` 时氢键画在 `REPL_STRAND_T` 与 `REPL_STRAND_O` 之间——而这两条链在展平后相距 16.4 Å：

- `q ≤ 0.2`（双螺旋段）：因为两条老链坐标完全相同（F1 的根因），端点重合 → 键长 **0.00**，
  退化线埋在半径 0.95 的碱基球里；
- `q ∈ (0.2, 0.4)`：键长被拉长到最多 **7.2 Å**（评审实测 q=0.25 → 2.56 Å），横穿小窗。

### 新行为

- 双螺旋段（`q < 0.2`）：氢键连**原来那条双链自己的两条老链**（链 0 ↔ 链 2）。
  由于 F1 修好后两条老链分居螺旋相对角位置，键端点间距 = `2 × HELIX_BASE_RADIUS` = **2.70 Å**，
  画出的虚线长度 = 2.70 − 2 × 0.779 = **1.142 Å**（正常碱基对距离，不再是 0）。
  解开前的最后 0.05 进度里氢键淡出（alpha → 0），对应「氢键一根根断开」。
- 摊平段（`0.2 ≤ q < 0.4`）：**没有氢键**（钉死测试优先）。
- 配对段（`q ≥ 0.4`）：氢键连**同一个子分子内**的老链 ↔ 新链（(0,1) 与 (2,3)），
  键端点间距 = `2 × BASE_INNER_Z` = **2.64 Å**，虚线长度 **1.082 Å**；满配仍是 **60 条**
  （两个子分子 × 30 条）。

### 实测数字

| q | 氢键条数 | 虚线长度 | 说明 |
| --- | --- | --- | --- |
| 0.05 / 0.10 | 30 | 1.142 | 双螺旋段：同一个双链内部 |
| 0.25 | **0** | — | 摊平段（旧实现为 30 条、长度 2.56） |
| 0.30 | **0** | — | 摊平段（钉死测试） |
| 0.50 | 14 | 1.082 | 配对中 |
| 0.70 | 44 | 1.082 | 配对中 |
| 0.80 / 0.85 / 0.90 | 60 | 1.082 | 满配 |
| 0.95 | 60 | 0.521 | X 形收拢 + 淡出 |

新增断言「配对段每条氢键的两端 z 必须落在同一条带上（上子分子 z > −10 或下子分子 z < −10）」
——旧实现会在这里失败（跨子分子连线）。

---

## 4. F3 [medium·节奏] 五段故事只演 0.576 s

### 旧行为

`q = p / 0.18`，间期只占周期的 18%（`CYCLE_SECONDS = 3.2`）→ 整轮 **0.576 s**，
X 形段 ≈ 0.058 s（60 fps 下约 3.5 帧）。小窗还只活到 `p = 0.18`，而主画面的「间期」标签到
`p = 0.35` 才结束。

### 新行为

- **独立时钟**：`q = ((time - inset_start) / INSET_STORY_SECONDS).rem_euclid(1.0)`，
  `INSET_STORY_SECONDS = 5.0`；`inset_start` 是新增字段（`MitosisSim::inset_start`，复位时归 0），
  故事走完 5 s 自动从头再来。
- **可见窗口**：`phase_progress() < 0.35`（间期 **和** 前期）都有小窗；`p ≥ 0.35` 起 `inset = None`。
- 五个阶段的分界 0.2 / 0.4 / 0.8 / 0.9、标题「DNA 半保留复制 (semi-conservative replication)」
  与说明「老链做模板，A 配 T、C 配 G，一条变两条」逐字节未改。

### 实测（阶段标签随墙钟时间推进）

| t (s) | q | 阶段标签 |
| --- | --- | --- |
| 0.5 | 0.10 | 双螺旋 (double helix) |
| 1.5 | 0.30 | 解旋 (unzipping) |
| 3.0 | 0.60 | 配对中 (pairing) |
| 4.2 | 0.84 | 一条变两条 (one becomes two) |
| 4.8 | 0.96 | X 形染色体 (chromosome) |
| 5.0 | 0.00 | 回到「双螺旋」（循环闭合，场景与 t=0 逐字段相等） |

可见性实测：`p = 0.05 / 0.30` → `inset.is_some()`；`p = 0.36 / 0.5 / 0.9` → `inset.is_none()`。

> 说明：故事走自己的时钟，所以每一轮细胞周期里露出的那一段是故事的不同片段
> （周期 3.2 s、故事 5 s，两者不同步）。这是裁定里「自己的时钟 + 模 1 循环」的直接结果，
> 也是唯一能让 X 形段真的被看到的选择（若每轮重置 q，可见窗口只有 1.12 s / 5 s = 22%，
> X 形永远看不到）。

---

## 5. F4 [low] 确定性测试近乎空测

### 旧行为

`replication_inset_is_deterministic` 比较的是「两次用同样方式构造出的同状态 sim」，
甚至有 `assert_eq!(sim.output(), sim.output())`（同一个对象比较两次调用，必然相等）。

### 新行为

测试重写为：建**两个独立的 `MitosisSim` 实例**，各自 `step(0.05) × 20`（1.0 s，仍在 p < 0.35
的可见窗口内），断言：

- `out_a == out_b`（完整 `SimOutput` 相等）；
- `out_a.inset == out_b.inset`（特写小窗相等）；
- 两边 `inset.scene.spheres.len()` 相等；
- 并先断言 `out_a.inset.is_some()`，确保这次比较真的覆盖了小窗。

---

## 6. F7 [nit] 阶段标签压住等待行

- 旧：标签 z = `REPL_ANCHOR_Z_MIN + 1.2` = **−26.8**，等待行 z = **−25** → 相距 **1.8 Å**
  （按小窗投影约 2.8 px，标签字号 11 px，必然压住）。
- 新：`REPL_PHASE_LABEL_Z = **−29.0**` → 与等待行相距 **4.0 Å**（约 6.4 px），
  标签字身（约 ±2 Å）下沿与等待球上沿（−24.33）之间仍留约 1.3 Å 空隙，不再重叠；
  标签仍落在取景范围之内（锚点球 z ∈ [−28, 7] 决定取景，标签只比锚点下沿低 1 Å，
  投影位置约在画面中心下方 0.29 × 视口高，仍在视口内）。

---

## 7. TDD：RED / GREEN 证据

先把新断言写好，再实现。实现完成后，我把实现部分临时**回退成修复前的行为**
（可见窗口 0.18、`q = phase/0.18`、两条老链同角位置、`repl_x_target` 不看链号、
旧氢键分支、标签 z = −26.8），只保留新测试，跑一次：

```
test biology::mitosis::tests::inset_present_only_during_interphase ................ FAILED
test biology::mitosis::tests::replication_inset_is_deterministic ................... FAILED
test biology::mitosis::tests::replication_inset_pairs_bases_progressively .......... FAILED
test biology::mitosis::tests::replication_inset_phase_label_clears_the_waiting_row  FAILED
test biology::mitosis::tests::replication_inset_hydrogen_bonds_stay_inside_one_duplex FAILED
test biology::mitosis::tests::replication_inset_story_runs_on_its_own_clock ........ FAILED
test biology::mitosis::tests::replication_inset_helix_draws_one_duplex_with_two_separate_strands FAILED
test biology::mitosis::tests::replication_inset_daughters_never_coincide ........... FAILED
test result: FAILED. 35 passed; 8 failed
```

（`replication_inset_pairs_bases_progressively` 是钉死测试，也一起变红——因为它现在按新时钟定位 q，
在旧的 `q = phase/0.18` 下根本到不了 q=0.3/0.7/0.8/0.999。）
失败点分别是：碱基球重合、氢键长度 0、摊平段仍有 30 条氢键、故事标签不随时间变、
前期（p=0.30）没有小窗、标签与等待行只差 1.8 Å。

恢复实现后：

```
cargo test -p sci-sims biology   →  test result: ok. 43 passed; 0 failed
cargo test --workspace            →  35 + 17 + 281 + 32 = 365 passed; 0 failed
cargo fmt --all -- --check        →  clean
cargo clippy -p sci-sims --all-targets -- -D warnings →  Finished, 0 warning
```

新增/改写的测试（7 个）：

1. `replication_inset_helix_draws_one_duplex_with_two_separate_strands`（F1）
2. `replication_inset_daughters_never_coincide`（F1）
3. `replication_inset_hydrogen_bonds_stay_inside_one_duplex`（F2）
4. `replication_inset_story_runs_on_its_own_clock`（F3）
5. `replication_inset_phase_label_clears_the_waiting_row`（F7）
6. `replication_inset_is_deterministic`（F4，重写）
7. `inset_present_only_during_interphase`（F3，扩大到前期；钉死断言原样保留）

---

## 8. 偏差与「已接受不改」清单核对

- **未改**：标题 / 说明逐字节未改；`REPL_TEMPLATE = ATGCATGCATGC` 未改；4 个透明锚点球未改；
  `REPL_PAIRS = 12`、五个阶段分界 0.2/0.4/0.8/0.9 未改；满配 60 条氢键未改；
  摊平段 0 条氢键（钉死测试优先）未改；X 形仍用 `Line` 段画；X 形仍在 q = 0.999 验证；
  `basepair.rs` 一行未动（helper 与它自己的 13 个测试原样全绿）；README 未动（计数由协调者统一校准）。
- **超出评审原文、但由协调者裁定要求的改动**：`REPL_PHASE_LIMIT`（0.18）改名为
  `REPL_VISIBLE_UNTIL`（0.35），并新增 `INSET_STORY_SECONDS`、`REPL_X_STRAND_OFFSET`、
  `REPL_PHASE_LABEL_Z` 三个常量、`MitosisSim::inset_start` 一个字段。
- **测试辅助函数的改动**：`sim_at_inset_q` 改为按新时钟定位（`sim.time = q × 5 s`，
  `cycle_time = 0` 保证落在可见窗口内），因为 q 不再由相位决定。
- **`replication_inset_pairs_bases_progressively`（钉死测试）**：断言本身一字未改，
  只是它依赖的 `sim_at_inset_q` 换成了新时钟。

## 9. 遗留观察（本次未修，超出裁定范围，供后续决定）

1. **解旋瞬间的短暂重合**：老链从螺旋角位置线性插值到摊平行时，位于「下半圈」的 6 个槽位
   （相位 cos < 0）会让同一槽位的两个碱基球在某一瞬间穿过彼此（实测 q=0.25 时最近间距降到 1.52 Å，
   个别槽位在 e≈0.12–0.14 处会精确重合，约 1 帧）。这是「直线插值到两条平行行」的几何必然；
   彻底避免需要改成两段式（先径向撑开再落到行位）或极坐标插值，属于新的动画设计，已超出本次裁定。
   相比修复前「整个双螺旋段 12 对碱基永久重合」已大幅改善。
2. **飞行中的碱基会穿过下方的子分子**：配对时游离碱基从等待行（z = −25）飞向槽位，
   去子分子 1 的目标要横穿子分子 2（z ∈ [−21.8, −11]）。旧实现同样如此，本次未动。
3. **小窗本身很小**（约 180–230 px 宽），12 对碱基的字母间距约 5–7 px、字号 9 px，
   即使不重合也偏挤（评审未列为 finding）。要真正读得清可能需要缩小字号或放大取景，
   涉及取景锚点与整体布局，未在本次裁定内。

## 10. 改动清单（文件级）

- `crates/sci-sims/src/biology/mitosis.rs`：几何（F1）、氢键（F2）、时钟与可见窗口（F3）、
  标签位置（F7）、`MitosisSim::inset_start` 字段、7 个测试。
- `.superpowers/sdd/2026-12-26-mitosis-replication/task-fix-report.md`：本报告。
