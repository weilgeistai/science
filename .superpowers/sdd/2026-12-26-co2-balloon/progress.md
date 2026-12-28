# SDD ledger — plan: docs/superpowers/plans/2026-12-26-co2-balloon.md

No git (same as friction-fire plan): manual ledger, no commits, task-done = test command + result; final review via fresh fable subagent; workspace kept at the end.

Pre-flight shared-interface rows:
- Task1→Task2: Stage/fields (stage/soda_remaining/soda_initial/acid_remaining/co2/hint_timer/powder_offsets/time/rng) + consts (COLOR_POWDER/COLOR_LIQUID/COLOR_BUBBLE_RGB/POWDER_GRAINS/MAX_SCOOPS/BALLOON_CAP_CO2/ACID_AMOUNT) — pinned both sides. OK
- Task1→Task3: reaction::descriptor()/METADATA. OK
- Task1+3→Task4: action ids add_soda/pour_acid + readout 阶段/反应结束/气球 strings + initial_view pitch 0.30. OK

Task 1: Ruling: 三处计划/文案缺陷 — (a) METADATA note 里的半角引号 防"炸" 截断字符串字面量 → 改「炸」；(b) METADATA note 计划原文夹英文 "whichever 更少的那份说了算" → 改「哪份先用完就听哪份的」；(c) 计划测试代码两处 sim.output().readouts.iter() 链式借用临时值 → 先绑 let out；(d) POUR_ACID 分支内层 match 臂类型不统一 → 显式 Ok(()) — 若错：文案/结构问题会再被终审挑出。

Task 1: Ruling: 6 个场景常量 (MAX_SCOOPS/POWDER_GRAINS/COLOR_POWDER/COLOR_LIQUID/COLOR_BUBBLE_RGB/COLOR_SPOON) 移到 Task 2 — Task 1 声明触发 dead_code deny（同摩擦生火先例） — 若错：Task 2 测试引用不到，届时声明即可。

Task 1: complete (files: crates/sci-sims/src/reaction/mod.rs new (模型+动作+图表+读数+12 单测), crates/sci-sims/src/lib.rs +pub mod reaction; tests: cargo test -p sci-sims reaction → 12 passed; fmt OK; clippy OK)

Task 2: Ruling: 计划测试 powder_scene_shows_grains_and_hides_spoon 的断言与自身名称/绘制规则矛盾（"勺子还在" vs 仅 Empty 画勺）→ 断言改为 PowderAdded 后无 COLOR_SPOON 球 — 若错：勺子应保留，届时改回断言即可。

Task 2: complete (files: crates/sci-sims/src/reaction/mod.rs — add_scene + generate_powder + 布局/颜色常量 + output/add_soda 接线; tests: cargo test -p sci-sims reaction → 17 passed; fmt OK; clippy OK)

Task 2 追记: clippy manual_clamp — min().max() 改 clamp(1e-3, ACID_AMOUNT)（输入来自已校验滑块、界恒有序，语义不变）。

Task 3: complete (files: sci-sims/src/lib.rs catalog +reaction::descriptor() after mixtures + reaction/mod.rs catalog 测试 + home.rs 化学分支 2 组断言; tests: cargo test --workspace 全绿; fmt OK; clippy OK)

Task 4: complete (files: crates/sci-app/src/simulation.rs +co2_balloon_screen_renders_headlessly_through_full_reaction; tests: cargo test -p sci-app co2_balloon → 1 passed; cargo test --workspace → 21+13+180+22 = 236 passed 全绿; fmt OK; clippy OK) — README 测试计数应改为 236

Task 5: complete (README.md 六处：十五→十六个模拟、目录第 16 条、运行说明「第十六个模拟」小节、架构 reaction 行、科学依据「### 小苏打 + 柠檬酸吹气球（酸碱反应与限制试剂）」小节、开发与验证 218→237 + 覆盖清单追加; tests: cargo test --workspace 全绿 237; fmt OK; clippy OK)

Final review: fresh fable subagent (review-package.md) — verdict No (not ready); 1 Critical / 2 Important / 3 Minor; independently re-ran fmt/clippy/test (237 pass) and verified focus items 1-5 + rulings 1-4,6 accepted, ruling 5 disputed (vacuous spoon assertion).

Final: critical C1: balloon polygon built in XY plane → renders as flat horizontal lens (height barely changes with inflation); connector line points into bottle body.
Final: important I1: CO₂ series identical to balloon series below cap and clipped out of y_range 0–105 at ≥3 scoops.
Final: important I2: spoon-hides test asserts COLOR_SPOON on spheres but spoon is polygon+line (vacuous).
Final: minor (deferred→fix wave): M1 README 1-scoop ≈35% (actual 37%); M2 balloon label clipped at top at 5 scoops, framing bottom-heavy; M3 reaction pub(crate) consts used only inside module.

Final: Ruling: 终审 finding 全部进单次修复波（C1/I1/I2/M1/M2/M3 一起修），修完做一次限定范围复审 — 都是局部小修，分开波次成本更高 — 若错：复审再挑出残留问题按 breaker 裁决。

Final: fix round 1/1 DONE_WITH_CONCERNS (C1 XZ-plane balloon + connector dropped; I1 CO₂ series now co2/ACID_AMOUNT*100 labelled 柠檬酸用掉 %; I2 spoon assertions on polygon+line positive/negative; M1 README 37% / 10–13 s; M2 target z 13.0 + label gap 1.0 + projection tests; M3 plain const; +5 tests → 244 then 245 with concurrent sci-viz test; fmt/clippy/workspace tests green)
Final: scoped re-review — C1/I1/I2/M1/M2/M3 all ADDRESSED; no new Critical/Important; 4 minor (empty-state bottom-heavy cosmetic; README count stale 244 vs actual 245; 5-scoop curves nearly coincide 98.75 vs 100; spoon bowl polygon still XY horizontal — pre-existing, out of scope). Verdict Accept fix wave.
Final: Ruling: 气球模拟随后被用户升级为分子层面改造（新 spec docs/superpowers/specs/2026-12-26-co2-balloon-molecular-design.md），本修复波的场景/曲线/测试将被新计划取代/改写；修复波结果先入账保留（其中 XZ 气球平面、真实/生成 vs 到达两条不同曲线、镜头取景、图例等设计继续沿用）— 若错：旧版宏观 sim 保持修复后状态可用。
