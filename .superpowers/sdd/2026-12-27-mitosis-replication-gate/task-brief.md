# 有丝分裂主窗口：等 DNA 复制特写演完才拉开染色单体（2026-12-27）

## 意图

用户反馈：「有丝分裂的主窗口，要等子窗口里面 dna 复制完，才有丝拉开」。

现状（`crates/sci-sims/src/biology/mitosis.rs`）：每轮周期固定 `CYCLE_SECONDS = 6.4` s，主画面
p = cycle_time / 6.4 走 间期(<0.35) → 前期(<0.50) → 中期(<0.62) → 后期(<0.80) → 末期；
后期一开始姐妹染色单体就被纺锤丝拉开。子窗口（DNA 复制故事 `INSET_STORY_SECONDS = 10.0` s、
只在 p<0.35 可见）按「可见时间」累积、跨轮循环，一轮 6.4 s 里只看得到 2.24 s 故事，
故事远没演完主画面就已经分裂了。

## 设计

每轮细胞分裂拆成两个连续阶段：

1. **复制期（10.0 s = `INSET_STORY_SECONDS`）**：子窗口显示并**每轮从头完整演一遍** DNA 复制故事
   （q = 阶段内时间 / 10.0，0→1，不循环、不跨轮累积）。主画面相位 p 同步从 0 走到 0.50
   （p = 0.5·q）：前 7 s 是间期、后 3 s 是前期（染色体螺旋化、纺锤体出现）。
2. **分裂期（3.2 s = `DIVISION_SECONDS`）**：子窗口隐藏（`None`）；主画面 p 从 0.50 线性走到 1.00
   （中期 0.50–0.62、后期 0.62–0.80、末期/胞质分裂 0.80–1.00）。

因此：故事恰好在 p=0.50（中期开始）演完；后期（拉开的起点 p≥0.62）只会在故事演完之后约 0.77 s
才发生；每轮都如此，8 轮后完成（总时长 8 × 13.2 = 105.6 s，速度控件 / 倍速条照旧可用）。

## 改动点（`mitosis.rs` 单文件）

- 新增 `DIVISION_SECONDS = 3.2`、`ROUND_SECONDS = INSET_STORY_SECONDS + DIVISION_SECONDS`；
  `phase_progress()` 分段：`cycle_time < INSET_STORY_SECONDS` → `0.5 * cycle_time / 10`，
  否则 `0.5 + 0.5 * (cycle_time − 10) / 3.2`；轮次推进改按 `ROUND_SECONDS`。
- 子窗口可见条件改为复制期（`cycle_time < INSET_STORY_SECONDS`，等价 p<0.5；
  `REPL_VISIBLE_UNTIL` 0.35→0.5 或由 `phase < 0.5` 判定）；q = `cycle_time / INSET_STORY_SECONDS`
  （去掉 `rem_euclid` 循环与 `inset_visible_time` 字段或改为每轮重置的复制期时钟）。
- 阶段阈值 / 文案（0.35/0.50/0.62/0.80 与五段文字）、特写五相位边界、`REPL_PAIRS=6`、模板 `ATGCAC`、
  标题、像素/标签测试全部不变。
- 测试更新（不删弱）：`mitosis_pace_is_slowed_down`、相位边界测试按新映射改期望时间；
  `story_clock_advances_only_while_the_inset_is_visible` 改为「每轮复制期从头演一遍、分裂期不出现、
  下一轮重新从 q=0 开始、故事完成时 p==0.5、后期开始时 q 已走完」；新增
  `anaphase_starts_only_after_replication_story_completes`：对每轮断言 p≥0.62 时 cycle_time ≥ 10.0
  且（若仍在同轮）故事已完整跑过；并检查确定性 / 108 s 稳定测试按新时长仍绿。
- README 有丝分裂段顺带同步（6.4 s→13.2 s 每轮、子窗口每轮演完复制才进入分裂）。

## 非目标

- 不改特写内部五相位动画、取景、标签、字号。
- 不改其他模拟；不改图表（细胞数阶梯曲线仍按时间采样）。

## 取舍

- 8 轮总时长从 51.2 s 变成 105.6 s；用户之前已嫌快要求慢一倍，此改动更慢但因果顺序正确，
  且倍速条可随时加速。
