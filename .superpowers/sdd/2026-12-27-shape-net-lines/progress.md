# SDD ledger — 立体展开图（shape_nets）辅助线细化（2026-12-27）

用户反馈：「相同美观的问题 也要给3d shape net进行改进和修复」。
上下文：用户之前反馈风洞试验件「辅助黑线太粗、圆锥发黑、有尖刺」。
- 尖刺根因在 sci-viz/src/scene.rs 的凸多边形 miter 描边（2026-12-27-polygon-stroke-spikes 修复中），对所有模拟（含 shape_nets）全局生效。
- shape_nets 自身的辅助线：`crates/sci-sims/src/geometry/mod.rs` 里 EDGE_COLOR(30,41,59) 的 Line 宽度 0.16–0.22（画面上约 1.6–2.2px），和风洞同款「粗黑线」观感问题 → 改细到约 0.06–0.07（保持 EDGE_COLOR），面填色/标签/读数/展开动画不改。
- 测试：新增断言 output 场景里所有 EDGE_COLOR 轮廓线 width ≤ 0.1 且 > 0（非空转：旧值 0.16–0.22 会红）；既有测试不改弱。

Task: dispatched。
Task: complete (geometry/mod.rs: EDGE_WIDTH=0.065 统一 12 处 EDGE_COLOR Line (0.22/0.20/0.18/0.16→0.065); 新测 edge_outlines_are_thin 旧宽 RED→GREEN cube/cylinder/cone/sphere 折/展; geometry 22, workspace 423 全绿, fmt/clippy 干净)。coordinator 抽查：改动仅常量替换+测试，接受。
