# SDD ledger — 声学：删驻波始终行波 + 和弦总波形白色虚线（2026-12-27）

用户需求：「和弦的时候用白色dashline画出叠加的波，然后单一键长按的时候不要画驻波，还是得画行波，现在不知道为什么，我单独按不同的键图上看不出波长和频率的差别，都是一样的驻波」。
设计：docs/superpowers/specs/2026-12-27-acoustics-traveling-wave-chord-dash-design.md。
门槛：等当前声学终审（只读 acoustics/mod.rs 等）结束再派实现，避免并发改文件干扰复审。

Task: 待派。

Task: dispatched (删驻波始终行波 + 和弦总波形白色虚线 + Series.dashed 平台字段 + 31 处构造点补 false + chart.rs 虚线绘制 + README 声学段重写含终审 F-1 周期数订正 + 测试改写)。
Task: implemented (DONE_WITH_CONCERNS; sci-core output.rs Series.dashed: bool; sci-viz chart.rs dash_polyline 7px/5px 弧长连续相位 + 2 测; 13 sci-sims 文件 + histogram.rs 机械补 dashed:false (flow/geometry 未动); acoustics/mod.rs 删 standing_wave_chart/VISUAL_DIVISOR, 始终 Waveform 行波图, ≥2 音总波形 COLOR_SUM 白 rgb(255,255,255) 虚线 + 彩色分量实线, METADATA/模块文档更新, 5 个驻波测改写为行波对应 + 新 catalog solid 测; sci-app 点击测按住断言改行波图; README 声学段重写含终审 F-1 5 处周期数订正为 2.5–7.9 + F-2/F-3 措辞, 计数 437→440。acoustics 48, chart 6, sci-app sound_waves 2, workspace 440 全绿, clippy 干净, 我方文件 fmt 干净(全仓 fmt 暂因并发 T5 flow/bodies.rs 在途失败)。Concern: C5 窗口被 8ms 下限钳制 (8.000ms/4.19 周期, C4 9.556ms/2.5 周期), 真实波长 (半周期间距) 比仍精确 2.0, C3/C4 窗口比 ≈2; spec 里「C5 4.78ms/2.5 周期」为协调者笔误, 测试按真实钳制数值断言) — review dispatched。
Task: review — **Spec ✅ / Quality Approved** (0 Critical/High/Medium; findings: task-review-findings.md; 独立验证 dashed 28 处全齐/虚线几何/和弦白虚线/始终行波/README F-1 全修/440 全绿)。**但 O-1 用户可见**: 自适应窗口 2.5/f 让未钳制的 16 个低键 C3–D♯4 曲线逐像素相同（都恰好 2.5 周期），密度差只来自 >E4 的 8ms 下限钳制 — 用户原始抱怨「不同键看不出波长和频率差别」在低音区仍未解决。
Ruling: 改为**固定示波器窗口 10 ms**（所有键共用 x 轴时间尺度）：C3≈1.31 周期、C4≈2.62、C5≈5.23、B5≈9.88 周期，波长/疏密直接可见；删自适应 clamp(2.5/f,8–30ms) 逻辑与常量；同步 METADATA/README（去掉 2.5–7.9 说法）与测试（L-1 文档、L-2 跨接虚线断言、L-3 先 step 再查 36 键 可选一并修）。— resumed implementer。
Task: fix round O-1 complete (acoustics/mod.rs: 删自适应窗口 → 固定 WAVE_WINDOW_SECONDS=0.010 全体键共用; 删 WAVE_WINDOW_MAX/MIN/WAVE_CYCLES/wave_window f_min 逻辑; C3 1.308 / C4 2.616 / C5 5.233 / B5 9.877 周期; 181 点/0.25Hz 慢相位/包络慢放不变; 测试: held_key... 断固定 10ms、C4 2.62 vs C5 5.23 比 ≈2、全 36 键 step 0.35s 后半周期误差 <5% 严格随音高递减、相邻半音比 ≈2^(1/12); single_tone G4 3.92 周期/过零 7–9、oscilloscope_window_shows_few_cycles C4 5/A4 9 交叉同 10ms; wave_phase 改精确 2×2 最小二乘; chart L-2 跨接虚线 7px/5px 弧长断言; METADATA/README 去掉 2.5–7.9/8–30ms 改固定 10ms; 计数 440; acoustics 48/chart 6/sci-app sound_waves 2/workspace 440 全绿, fmt/clippy 干净) — fix re-review dispatched。
Task: fix round O-1 re-review — **Accept fix round** (findings: task-fix-review-findings.md; 独立数学 36 键半周期最大相对误差 1.34e-5、严格递减、相邻半音比误差 1.66e-5; 自适应窗口残留 grep 清零; 白虚线 sum/彩色分量/y ±1/慢相位 0.25/envelope 20×/181 点不变; L-1/L-2/L-3 全修; acoustics 48/chart 6/sound_waves 2, fmt/clippy 干净)。Low 文档 nit: README:1278「C4 过零 5 次」→ coordinator 改为「5–6 次（实测 6）」。**任务完成**；声学项目 README F-1 亦随之修复（最终 README 待风洞/终审后统一复测计数）。
