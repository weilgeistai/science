# SDD ledger — 修改任务: 复制特写共享化 + basepair 加「播放复制过程」按钮（单任务工作区）

No git: manual ledger; brief: task-brief.md; 实现后派全新复审员; workspace kept.

用户需求（2026-12-27）：「DNA Base Pairing 里面加一个按钮，按了之后可以模拟 dna 复制过程
（即有丝分裂里面的小窗口）」。

设计裁定（协调者）：
- **抽共享模块** `crates/sci-sims/src/biology/replication.rs`（几何 + 故事时钟 + 序列工具），
  mitosis.rs 与 basepair.rs 都用它 → 不复制 ~200 行，且两边不会漂移；
- 按钮为 **toggle**（播放/停止），播放期间**主场景继续**自己的碱基配对动画（可对照：
  特写=完整「一条变两条」故事，主场景=单个碱基怎么配对）；
- 特写序列 = basepair 当前序列的前 6 对 →「这一段 DNA 正在复制」；
- 故事时钟沿用有丝分裂 fix round 2 的语义：**只在可见时累积**（隐藏时冻结）；
- 共享模块常量必须与 mitosis 现值一致（10 s/圈、6 对、ATGCATATGCATGC 的前 6 对），
  mitosis 的既有测试期望**逐字不改**。

门槛：必须等有丝分裂 fix round 2 落地并复审通过后再开工（mitosis.rs 同文件不得并发写）。

Task: 待派（等有丝分裂 fix round 2 收尾）。
