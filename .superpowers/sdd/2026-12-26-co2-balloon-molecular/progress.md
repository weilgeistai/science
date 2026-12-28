# SDD ledger — plan: docs/superpowers/plans/2026-12-26-co2-balloon-molecular.md

No git: manual ledger; task-done = files + test command + result; final review via fresh subagent; workspace kept.
Spec: docs/superpowers/specs/2026-12-26-co2-balloon-molecular-design.md
Pre-flight: plan self-review passed (interfaces T1→T2→T3 pinned; no conflicts with concurrent sound-waves plan after file-disjointing).

Task 1: complete (files: crates/sci-sims/src/reaction/molecules.rs new (626 lines: geometry + push helpers + legend + inset close-up scene, 7 tests), crates/sci-sims/src/reaction/mod.rs rewritten (molecular model/scene/inset/readouts/chart/camera 40/13.5, 26 tests); review clean — spec ✅, quality Approved, 0 Critical / 0 Important; tests: cargo test -p sci-sims reaction → 33 passed, clippy -D warnings clean, rustfmt clean on both files; full fmt failed only on concurrent sci-app/src/audio.rs — now known to be stale-check; cargo test -p sci-app co2 red until Task 2)
Task 1: Ruling: inset 特写隐藏单个酸性 H 用私有 push_citric_acid_hiding（公共 push_citric_acid 仍按 i >= 3 − protons_left 前缀规则）；brief 内部规则在 inset 中无法表达「只隐藏 slot 1」；行为与 spec 意图（转移期间该 H 消失）一致 — 若错：inset 视觉细节，无模型影响。
Task 1: minor (deferred): push_citric_acid 每次调用分配 Vec<usize>（主场景 66 次/帧）→ 可改 [usize;3]。
Task 1: minor (deferred): acid_hydrogen_position slot>=3 静默返回 anchor（不可达）。
Task 1: minor (deferred): 每帧重建 ~3400 球 + ~3500 线（在性能预算内，water 同款）。
Task 1: minor (deferred): done_state_is_stable_over_time 只比较百分比与读数（Done 后采样使时间继续推进，brief 措辞弱化）。
Task 1: minor (deferred): nearest_bicarbonate_to_acid_is_consumed_first 在 t=0.08 s（反应时刻）计算最近下标。
Task 1: minor (deferred): report 行数估计 640/1300 vs 实际 625/1454（ cosmetic）。

Task 2: complete (files: crates/sci-app/src/simulation.rs — only co2_balloon_screen_renders_headlessly_through_full_reaction (camera distance 40 / target z 13.5, 20 s, balloon 67, 已生成 132 / 198 个, inset title) and co2_balloon_label_stays_inside_the_canvas_at_full_inflation (20 s, thresholds unchanged); review clean — spec ✅, quality Approved, 0 Critical / 0 Important; tests: cargo test -p sci-app co2_balloon → 2 passed; cargo test -p sci-app → 28 passed; fmt/clippy clean)
Task 2: minor (deferred): balloon.value.contains("67") 宽松子串（brief 口径）。
Task 2: minor (deferred): full_inflation 测试未显式断言真的到 100%（20 s 内确实到）。
Task 2: minor (deferred): 留白计算只扫 polygons/lines（标签另由投影断言覆盖）。

Task 3: review round 1 — spec ❌ (1 Critical README: 目录第16条写「瓶底漂着 66 个小苏打」与默认 2 勺=132 矛盾; 1 Important: 科学依据小节缺「原子颜色」; 2 Minor: H⁺ 方向措辞不一致、覆盖清单 4 勺 66 非断言). Ruling: 采纳全部 4 条，等 Task 4（并行改 README 的 3D 描述）完成后再让原实现者修 README（避免同文件并发写） — 若错：README 文字小修，无代码风险。

Task 4: implemented (report DONE: 3D 玻璃瓶 112 玻璃线 / 3D 液体 13 多边形 / 气球改 3D Sphere r=1.4+3.4·frac / balloon_co2 槽位漂浮; sci-app 仅 label 测试包围盒扫描加 spheres; README 3D 描述 + 计数 261→265); review package 已打好，复审待跑。
Task 4: review dispatched (fresh read-only reviewer, findings → task-4-review-findings.md)。
Task 4: complete (files: reaction/mod.rs 3D 瓶 112 玻璃线 / 3D 液体 13 多边形 / 气球 3D Sphere r=1.4+3.4·frac / balloon_co2 槽位漂浮 + 4 新测试; sci-app 仅 label 测试包围盒扫描加 spheres; README 3D 句 + 计数 261→265; review clean — spec ✅, quality Approved, 0 Critical / 0 Important; 4 Minor: 漂移冻结断言口径(brief 钉死)、到达瞬间 ~7px 跳变(两公式各自钉死固有)、最坏比值实为 1.12 非 1.02(实测 0.84 无需改)、气球 alpha 200 遮挡远侧半数 CO₂(sci-viz scene.rs:139 painter's algorithm; 可选后续 alpha~120 由用户定); tests: fmt/clippy 干净, workspace 267 passed; Task 3 四条 README 问题在 T4 新文本仍存在(README.md:83/918-937/924/989-990), 归 README 修复波)
Baseline (2026-12-26 复审前实测): workspace 全绿 267 passed (sci-app 30 / sci-core 15 / sci-sims 199 / sci-viz 23)；README 写 265 — 差 2 来自并发 sound-waves T2 修复后加的 sci-app 测试，README 计数偏差归入 Task 3 的 README 修复波一起改。

Task 3: fix round 1/1 complete (README.md 5 处: 目录 66→132 (SODA_DEFAULT 2×66, :83); 科学依据补原子颜色 C灰/O红/H白/Na紫 (:927-928); H⁺ 方向统一为「柠檬酸把酸性 H⁺ 转给 NaHCO₃」(:924-925); 覆盖清单删无断言的 4 勺数字、改「5 勺剩 132」(:991-992); 测试计数 265→267 (:954); tests: cargo test --workspace 267 passed; 报告 task-3-fix-report.md) — 不另做限定复审：计划收尾有全新 subagent 终审，会通读 README。
Task 5: dispatched (最后一任务: na_ions 留溶液漂浮 + 图例球/文字分开 + 特写小窗 Na⁺ + METADATA note 改写 + README; brief 全钉死)
Task 5: implemented (mod.rs 1915 行: SodiumIon/na_ions + react_once 追加一次 rng 抽相位(下游 flight slot 值随之变化,无按值断言) + 漂移公式渲染 + METADATA note 改写 + sodium_ions_stay_in_solution/five_scoops 330/reset 清空; molecules.rs 731 行: 图例 −28/−24 间距 4.0 + 特写 Na 全半径滑到 (1.05,−0.55) 不淡出 + 锚点 ±3.2 包围盒 ±3.21/±1.51 + 阶段球数 27/27/26/24/21/27; README Na⁺ 句 + 计数 267→272; RED 两轮证据; tests: fmt/clippy 干净, workspace 272 (sci-app 34/sci-core 15/sci-sims 200/sci-viz 23), co2 headless 2 测未动; 注: ≤7.5 界钉死值理论最坏 7.53 未触及; METADATA note 加一处括号说明在文案弹性内) — review 待跑(补记: 本行时序错位, T7 实际已复审通过并 complete, 见上方)
Task 5: review round 1 — spec ✅, quality Approved, 0 Critical / 0 Important / 2 Minor(信息性: 7.5 径向裕量、漂移后复查用 8.5 松界; 不需动)。pinned 值全核对通过; 漂移冻结断言确认比 T4 严格(Done 期纯时间依赖, 冻结=位移 0); 5 类回归场景非空转确认; 两条实现者顾虑均采纳; 实测 272 与 README 一致; 观察(非发现): README 架构表 reaction 行(:530-533)未提 Na⁺ 漂浮(brief 未要求, 后续任务顺手补)。findings: task-5-review-findings.md。
Task 5: complete — T1–T5 全部复审干净。
Task 6 (追加, 用户 2026-12-26): 画面右侧三张静态分子结构小图(柠檬酸 C₆H₈O₇ 标 3 酸性 H / 小苏打 NaHCO₃ / 二氧化碳 CO₂, 复用 molecules.rs 三个 push helper 缩小比例, 全程常驻, 标签带化学式; 不标原子名不画动画) — 小设计用户已批准(「好」, 2026-12-26), brief: task-6-brief.md(锚点/金色酸性 H rgb(251,191,36)/corridor x[12,26] z[0.5,24.4]/4 个新测试全钉死)。
Task 6: dispatched。并发提示已发给声学 T4 复审员(reaction 半编辑态失败不算其头上)。
Task 6: implemented (molecules.rs: 卡片常量/锚点/CARD_SCALE 0.55/COLOR_ACIDIC_H/钉死文案 + push_molecule_cards + push_citric_acid_hiding 加 acidic_color 参数(既有 5 调用点传白,外观不变) + 图例标签色抽 COLOR_LABEL_TEXT(同值) + 2 测; mod.rs: add_scene 四阶段常驻 push_molecule_cards + atom_spheres/balloon_co2_atoms 加 x<12 卡区过滤 + 2 测, 期望数字零改动; README: 小图句 + 覆盖清单 + 计数 272→300; RED 空 stub 4 测红; tests: fmt/clippy 干净, reaction 42, workspace 300 (sci-app 34/core 15/sims 228/viz 23), sci-app 未动 corridor 成立; 偏离 2: x<12 过滤也上了 atom_spheres(它是界内断言底座)、RED 用空 stub) — review 待跑
Task 7 (水分子+反应式, 用户 2026-12-26 批准「可以」): brief 已写 task-7-brief.md(push_water 104.5°/WaterMolecule 漂移/反应式两行标签 x−24 z10.6·9.4/METADATA note 再改/H+3 O+1 每反应守恒断言); **闸门: T6 复审通过后才派**(同文件, 避免复审读半态)。
Task 6: review round 1 — spec ✅, quality Approved, 0 Critical / 0 Important; 1 Minor(报告里卡片范围算术笔误, 报告级不改码) + 2 Info; 锚点/金色/文案逐字(含 ASCII 空格)/corridor 实测/图例色同值/既有调用点白 H 全核对; 过滤边界安全(反应原子 |x|≤8.7); 零期望数字改动经台账对账; 突变式静态审查 4 类回归全被测试抓住; 2 偏离均采纳; 实测 workspace 300 与 README 一致。findings: task-6-review-findings.md。
Task 6: complete (molecules.rs 卡片 + mod.rs 常驻 + README)。
Task 7: review round 1 — Approved, spec ✅, quality Approved, 0 Critical / 0 Important / 0 actionable Minor; 2 偏离均采纳(三角精确值复核: rounded 值违反 brief 自身容差; 守恒差值独立重推导: 每反应 H 净 0 / O 净 0, 198 次后 H 858 / O 1452 与初值闭合, 替换断言严格更强); 信息性 3 条(水 H 理论最坏 ~7.61 vs 界 7.5、水的 H 来源措辞、sci-app 画布测试只扫气球标签)。findings: task-7-review-findings.md; 实测 workspace 306 与 README 一致。
Task 7: complete (molecules.rs + mod.rs + README)——**分子计划 T1–T7 全部完成且逐任务复审干净**。
Final: review package 已写 (final-review-package.md); 全新 fable 终审 dispatched。
Task 7: implemented (molecules.rs: push_water(红O+两白H 2 键) + 反应式常量/push_equation 两行标签(x−24, z10.6/9.4, size8, ↑只在二氧化碳) + 2 测; mod.rs: WaterMolecule/water(rng 相位最后抽)+漂移渲染+reset 清空+push_equation 接入 add_scene+METADATA note 改写+2 测+reset 断言; README: 水句/完整反应式/覆盖清单/计数 300→306; RED 4 测→GREEN 46; 既有期望数字零改动(计数测试都在首次反应前); 偏离 2: (1) H 偏移用三角精确值 ±0.12651/0.09795——brief 的四舍五入值 0.127/0.098 自身不满足其钉死容差(键长 0.16042≠0.16@1e-6, 角 104.69°≠104.5°@1e-3) (2) brief「每反应 +3H/+1O」与「守恒严格」自相矛盾——改为「每反应恰 1 个水分子 + 198 次反应后场景 H/O 总数 == 状态推导期望」更强断言; tests: fmt/clippy 干净, reaction 46, workspace 306 (sci-app 35/core 15/sims 233/viz 23)) — review 待跑

