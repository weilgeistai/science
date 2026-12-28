# SDD ledger — 立体展开图展开按钮化（2026-12-27，单任务）

No git (manual ledger); spec/brief: `docs/superpowers/specs/2026-12-27-shape-net-unfold-button-design.md`。
用户需求：「shape_nets的展开，不要用 scroll bar，就给我一个按钮，按一下它就展开了」。
设计裁定：删 unfold 滑块参数 + 删自动循环/自动演示按钮；唯一按钮 `unfold_toggle`（展开/折叠，1.5 s ease 动画，默认折叠）；切换立体回折叠；读数「展开状态」；METADATA 文案同步；删死代码；3 新测钉死。

门槛：等「shape_nets 辅助线细化」代理完成（同改 geometry/mod.rs）后再派实现。

Task: 待派。

Task: dispatched (geometry/mod.rs: 删 unfold 滑块参数/自动循环/自动演示按钮 → 唯一 `unfold_toggle` 按钮 1.5s ease 展开/折叠, 默认折叠, 切换立体回折叠, 读数「展开状态」, METADATA 同步, 删死代码; 3 钉死测; 同步 sci-app simulation.rs 里该表示的预期)。
Task: implemented (DONE_WITH_CONCERNS; geometry/mod.rs: 删 unfold 滑块 ParamSpec (ParamSet 空) + 删 auto 循环/自动演示死代码 (PARAM_UNFOLD/ACTION_AUTO/CYCLE_LEN/auto_unfold/cycle_time/auto/last_synced); 新 `unfold_toggle` 动作 (第 8 个, label「展开 / 折叠 (unfold / fold)」); unfold + unfold_target, 1.5 s 线性动画钳制; 切换/重置回折叠; 读数「展开状态 (state)」四态; METADATA summary/hint 更新; EDGE_WIDTH 未动; 3 钉死测 + 既有测/ sci-app nets headless 更新 (RED 9 失败 → GREEN); geometry 23, sci-app 39, fmt/clippy 干净。Concerns: workspace 暂因并发声学 T1 改 sci-viz scene_view.rs 编译中途失败(非本任务); step 去掉 dt.min(0.05) 钳制(动画仍钳到目标, 影响可忽略)) — review 待 T1 落地后派。
Task: workspace 验证解除阻塞（声学 T1 落地后全仓编译绿）；review dispatched。
Task: complete (复审 Spec ✅ / Quality Approved, 0 阻塞; findings: task-review-findings.md; 快照对比确认仅 unfold 按钮改动 + 前序 EDGE_WIDTH; 无死代码残留; 3 钉死测非空转; 1.5 s 精确到达 (30×0.05 与 180×1/120 都恰好 1.0); dt 钳制删除接受 (SimRunner 固定 1/120, 大 dt 仍有限钳到端点); geometry 23 / sci-app nets 1 / sci-app 39 全绿)。Low: README 仍写旧滑块/自动演示待统一 README 收尾; 动画测在 1.55 s 断端点 (实现正好 1.5 s); NetSim.time 既有死字段; sci-app 测可选加 cone 读数断言。**任务完成**。
