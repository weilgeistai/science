# SDD ledger — plan: docs/superpowers/plans/2026-12-26-friction-fire.md

Note: science/ is NOT a git repo — SDD scripts unavailable; no commits/BASE. Ruling: manual ledger + manual task-done (test command + result) in place of scripts; final review via fresh subagent still applies.

Pre-flight shared-interface rows:
- Task1→Task2: produces fields (temp_c/ember/lit/char_amount/blow_timer/rub_speed/time/dust_offsets) + consts (COLOR_EMBER/COLOR_SMOKE_RGB/COLOR_FLAME_OUTER/COLOR_FLAME_GLOW, EMBER_COUNT) — Task2 tests consume them. Match: plan pins both sides. OK
- Task1→Task3: produces fire::descriptor()/METADATA — Task3 registers in catalog(). Match. OK
- Task1+3→Task4: readout labels 阶段/火种/生火成功 + drag signature — Task4 asserts strings. Match. OK

Task 1: Ruling: 两处计划测试值与常数矛盾 — (a) rub_to_ember 使温度平衡在 ~790°C（远超 300），60 s 冷却后 |T-20|≈28 > 5 容差：静置改 120 s；(b) 从 rub_to_ember 状态温度 <300 时火种必已到期（18.3 s > 20 s 临界），ember_survives 测试改为"刚过 300 即停搓 + 静置 2 s"再吹气 — 规格意图（火种存续与温度解耦、停手降温）不变 — 若错：冷却/火种寿命的调参感觉与测试脱节，需回看常数。

Queued (user mid-turn request): 摩擦生火完成后，新增模拟「瓶中小苏打+柠檬酸产气 → 瓶口气球鼓起来」（用户口述"苏打水"，按经典实验理解为小苏打 NaHCO3 + 柠檬酸 citric acid → CO2）。完成后走 brainstorming→design→plan 流程。

Task 1: Ruling: ember_smolders_out 测试值缺陷 — rub_to_ember 过热(790°C)时温度 23.3 s 内 ≥300，火种到期后会立即重生，22 s 断言必失败；改为"刚过 EMBER_TEMP_C 即停搓"后静置 22 s（模型行为正确：接触点≥300 时火种自然存在/重生） — 若错：火种重生规则本身有误，需重新审视 spawn 条件。

Task 1: Ruling: COLOR_EMBER/COLOR_FLAME_OUTER/COLOR_FLAME_GLOW/COLOR_SMOKE_RGB 四个颜色常量移到 Task 2 实现 add_scene 时再声明 — Task 1 提前声明触发 dead_code deny，场景代码与常量应同进退 — 若错：Task 2 测试引用不到常量，届时一并声明即可（无行为影响）。

Task 1: complete (no git; files: crates/sci-sims/src/fire/mod.rs new, crates/sci-sims/src/lib.rs +pub mod fire; tests: cargo test -p sci-sims fire → 13 passed; cargo fmt --check OK; cargo clippy -p sci-sims --all-targets -D warnings OK)

Task 2: complete (files: crates/sci-sims/src/fire/mod.rs — add_scene + layout/color consts + reset 预生成 dust_offsets/tinder_offsets + tinder_offsets 字段; tests: cargo test -p sci-sims fire → 18 passed; fmt --check OK; clippy -D warnings OK)

Task 3: complete (files: sci-sims/src/lib.rs catalog 登记 fire::descriptor() + fire/mod.rs catalog 测试 + sci-app/src/home.rs 热学组断言 1→2; tests: cargo test --workspace → 全绿 sci-app 20 / sci-core 13 / sci-sims 161 / sci-viz 22; fmt --check OK; clippy workspace -D warnings OK)

Queued (user mid-turn request #2): 气球模拟之后再做一个声学模拟：CDEFGAB 七个单音 + 琴键按下显示波形；和弦（例子取自 We Wish You a Merry Christmas）显示波形；加"播放歌曲"按钮边播边显示波形。

Task 4: complete (files: crates/sci-app/src/simulation.rs +fire_drill_screen_renders_headlessly_through_full_sequence; tests: cargo test -p sci-app fire_drill → 1 passed; cargo test --workspace → 21+13+161+22 = 217 passed 全绿; fmt OK; clippy OK) — README 测试计数应改为 217

Task 5: complete (README.md 六处：十四→十五个模拟、目录第 15 条、运行说明「第十五个模拟」小节、架构 fire 行、科学依据「### 摩擦生火（钻木取火）」小节、开发与验证 197→217 + 覆盖清单追加; tests: cargo test --workspace 全绿 217; fmt OK; clippy OK)

Final review: fresh fable subagent (review-package.md) — verdict Yes, ready to merge; 0 Critical / 0 Important / 4 Minor; independently re-ran fmt/clippy/test (217 pass) and verified rulings 1-2 analytically.

Final: minor (deferred): step() 的 dt 有限检查在 dt.min(0.05) 之后，NaN dt 会被当 0.05s 推进而非忽略（SimRunner 不可达；water 的写法是先检查后钳制）。
Final: minor (deferred): 模块 doc 还写着 "scene rendering is added on top in Task 2"，Task 2 已落地，注释过时。
Final: minor (deferred): 测试名 output_has_chart_and_readouts_before_scene_exists 过时（场景已完整）。
Final: minor (deferred): COLOR_FLAME_OUTER pub(crate) 但模块外无引用（计划钉死的可见性，clippy 无告警）。

Final: Ruling: 温度无上限（极端拖动可到数千 °C，曲线在 600 量程顶格） — 计划钉死模型、极端测试只承诺有限性；孩子正常操作最高 ~800-3000 °C 也属"很烫"的正确直觉 — 若错：曲线长时间贴顶可读性差，后续可加 600°C 上限钳制。
Final: Ruling: 点燃后 lit 不可逆（继续吹/搓不再改变状态，重置才能重来） — 与平台各模拟"重置开新局"一致；灭火机制 spec 未要求 — 若错：孩子想看"火灭了"只能重置。
Final: Ruling: 接触点 ≥300°C 期间火种到期会带满寿命重生 — 物理合理（还烫就还有火种），测试已按此校准 — 若错：无（行为已测）。
Final: Ruling: 历史超 600 点弹最旧点（x 轴起点跳变） — 与 delta/water 等同款模式 — 若错：无。
Final: Ruling: README「第十五个模拟」小节插在「第十个模拟」之前 — 沿用 README 既有小节排序习惯（按完成时间倒序，编号本身乱序是既有现象） — 若错：无。
Final: Ruling: headless 测试渲染一帧（计划注释原文"两帧"与其代码不一致，按代码对齐） — 若错：无。
Final: Ruling: pending_rub_px 在 dt≤0 早退时无限累积 — SimRunner 恒传 FIXED_DT>0，不可达 — 若错：无。
Final: Ruling: science/ 无 git → 不删 .superpowers/sdd/2026-12-26-friction-fire/ 台账目录（无 git 历史可回溯，台账是唯一执行记录）；无分支可合并/发 PR，finishing-a-development-branch 流程不适用。

Final: fixed minor1 dt 守卫顺序 — non_finite_or_zero_dt_is_ignored RED(NaN dt 推进 0.05)→GREEN(守卫挪到 clamp 前，对齐 water), suite 218/218。
Final: fixed minor2 过时模块 doc — 删除 "scene rendering is added on top in Task 2" 句（无行为，套件 218/218）。
Final: fixed minor3 测试名 — output_has_chart_and_readouts_before_scene_exists → output_has_chart_and_readouts（无行为，套件 218/218）。
Final: fixed minor4 COLOR_FLAME_OUTER 可见性 — pub(crate) → 模块私有（无行为，套件 218/218）。README 测试计数 217→218。
