# SDD ledger — 修复：渲染升级 T3 凸多边形描边 miter 尖刺（2026-12-27）

用户反馈：「很多几何图形都有刺，无论是简单的还是复杂的，圆锥体也有，F1赛车都有，导致很难看」。

根因（协调者探针确认，/tmp/wt_render + epaint 0.38.1 tessellator.rs:419-480）：
- sci-viz/src/scene.rs `polygon_shape` 对凸多边形用 `Shape::convex_polygon(points, fill, Stroke::new(0.6, fill))`（渲染升级 T3 为平滑接缝加入自色描边）。
- epaint 对 Path 填充/描边用 miter 法线：`add_line_loop` 里 `normal / length_sq`，length_sq = cos²(转折角/2)；当投影多边形有针状锐角（内角 ≈ 0，3D 面片侧视/薄三角很常见）时 length_sq→0，AA 羽化顶点飞到数千像素外 → 长刺。
- 实测 cone 的 side triangle poly#0（屏幕三点 (362,293),(427,275),(431,274) 近似针状）tessellate 出 (-758.2, 594.2) 顶点；去掉 Stroke 仍有 (-104.8,418.3)（fill 羽化同样用 miter）；改网格三角形填充 max 40.6px 正常。F1 有 345 个面（大量薄三角/放样）同样中招。
- 只影响 Path（凸多边形）；凹多边形走 ear_clip → Mesh 无描边不受影响。简单立体里带三角形的（圆锥/四面体/八面体/四棱锥）和所有新车辆都会出现。

修复方向（sci-viz/src/scene.rs only）：`polygon_shape` 预去重相邻重复点；判定「安全凸多边形」（is_convex 且每个转折角 |turn| ≤ 120°，即相邻单位边点积 ≥ -0.5 且 miter 因子有界）才用 Path；针状/不安全凸多边形（以及 ear_clip 回退）改用自建三角扇 Mesh 填充（无 AA、无描边，但绝不爆刺）。加回归测试：对针状三角形 polygon_shape 经 egui Context tessellate 后所有顶点在投影 bbox 合理范围内（旧代码必红）。

Task: dispatched。
Task: implemented (sci-viz/src/scene.rs: polygon_shape 去重相邻/闭合重复点 (eps 1e-3px) 返回 Option<Shape> (<3 点→None); 仅凸多边形且每角单位边点积 ≥ −0.5 (转角 ≤120°, epaint length_sq=(1+dot)/2 ≥0.25, miter 因子 ≤2) 走 AA Path 描边; 其余（针状凸多边形/ear_clip 空回退）走三角扇 Mesh 无描边; 凹形仍 ear_clip Mesh; draw_polygon 跳过 None; 3 新测 (旧码 RED 顶点 [-1233.2,733.6] 逃出 bbox), 2 既有测按 Option 更新; sci-viz 52 全绿, workspace 422 (app 39/core 17/sims 314/viz 52), fmt/clippy 干净)。观察: 内角 <60° 的凸多边形失去 AA/描边（视觉可接受折衷）; draw_shadows 仍直接 convex_polygon(Stroke::NONE) 理论风险未改(出范围)。— review dispatched。
Task: review — **Spec ✅ / Quality Approved** (0 阻塞; findings: task-review-findings.md)。独立 6000 随机凸包探针: 旧 4767/6000 出尖刺(最大 12.88M px), 新 0/6000, 最大逃逸 2.395px; 准则数学核实 (dot≥−0.5 → length_sq≥0.25 → miter ≤2×, 外偏 ≤2.4pt@ppp1, ≤3 物理px); 旧锥三角 RED 顶点 [-1233.2,733.6] 精确复现; 扇形网格面积/覆盖 2000 凸包 0 错; 无其他调用者。**Medium 潜在发现**: draw_shadows 仍直接 Shape::convex_polygon(Stroke::NONE) (scene.rs:874-878) — 相机贴近地平面 pitch<0 时地面椭圆可爆 93,631px/+NaN; 目前 0 个模拟声明 shadows 故暂无用户可见影响, 建议后续统一走 polygon_shape。Nit: 文档 feather 系数措辞、scene.rs:1439 遗留 eprintln "ok"、ear_clip 空回退不可达。— 跟进小修 resumed implementer (draw_shadows 走安全路径 + 删 eprintln + 文档)。**主体修复通过**。
Task: follow-up complete (scene.rs only: draw_shadows 16 边形改走 polygon_shape(&points, rgba(0,0,0,alpha)) None 跳过; 删遗留 eprintln; MIN_MITER_CORNER_DOT 文档订正 (miter magnitude sec, feather offset 0.5·feather·sec); 新测 near_ground_plane_shadow_does_not_spike_after_tessellation (pitch −15.5/−15.6/−15.0°: 旧 raw convex_polygon 顶点 [19444.8,500.9] 逃出 bbox RED → GREEN); fmt/clippy 干净, sci-viz 56, workspace 全绿 (app 39/core 17/sims 316/viz 56=428))。coordinator 接受，项目完成。
