# SDD ledger — plan: docs/superpowers/specs/2026-12-27-mitosis-replication-gate-design.md（单任务）

No git (manual ledger, no commits); brief: task-brief.md; 实现后派全新复审员; workspace kept.

用户需求（2026-12-27）：「有丝分裂的主窗口，要等子窗口里面 dna 复制完，才有丝拉开」。
用户已确认设计（「确认」）：每轮 = 复制期 10.0 s（子窗口每轮从头完整演一遍故事 q=0→1，主画面 p=0.5·q 走间期→前期）
+ 分裂期 3.2 s（p 0.5→1.0：中期→后期→末期）；故事在 p=0.5（中期开始）恰好演完，后期（p≥0.62）只在故事演完后发生；
每轮 13.2 s，8 轮 105.6 s；特写动画/取景/标签/字号不动；README 有丝分裂段同步。

门槛：等有丝分裂 fix round 4 复审结束、mitosis.rs 空闲后再派实现（同文件不得并发写）。

Task: 待派。

Task: dispatched (mitosis.rs 周期改两段式复制期 10 s + 分裂期 3.2 s, 子窗口每轮从头演一遍故事, 后期门控; 测试更新 + 新测 anaphase_starts_only_after_replication_story_completes; README 有丝分裂段同步)。
Task: implemented (mitosis.rs: 每轮 = 复制期 10.0 s (inset Some, q=cycle_time/10, p=0.5·q, 故事在 p=0.5 完成) + 分裂期 3.2 s (inset None, p=0.5+0.5·(t−10)/3.2); ROUND_SECONDS 13.2, 8 轮 105.6 s; 删 CYCLE_SECONDS/REPL_VISIBLE_UNTIL/inset_visible_time, 加 in_replication_stage() (8 轮完成后 false); 新测 anaphase_starts_only_after_replication_story_completes (旧码 RED: p 0.0078125 vs 0.5q 0.0025); inset_present_only_during_interphase 改名 inset_present_only_during_replication_stage; README 有丝分裂段同步, 计数未动(实测 415, README 405 待全局校准)。fmt/clippy 干净, biology 48, workspace 415 全绿) — review dispatched。
Task: review — **Spec ✅ / Quality Approved** (findings: task-review-findings.md; 独立时序重算 p=0.35→7.0s, p=0.50→10.0s, p=0.62→10.768s, p=0.80→11.92s, p=1.0→13.2s; 8 轮 105.6s; 步进模拟 264 步首跨轮; 新测对照旧备份必红; 18 个 mitosis 测无删除无弱化; 死常量清零; biology 48 全绿)。Nit 非阻塞: 代码遗留「间期特写小窗/循环」旧注释数处; 完成后 inset==None 无显式断言; README「4× 约 26 秒」精确 26.4s; story_runs_on_its_own_clock 尾断言依赖 f32 舍入。**任务完成 (Accepted)**。
