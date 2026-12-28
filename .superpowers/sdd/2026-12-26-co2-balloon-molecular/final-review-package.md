# Final review package — co2_balloon 分子化计划（T1–T7 全部完成）

No git: review files on disk. Spec: `docs/superpowers/specs/2026-12-26-co2-balloon-molecular-design.md`
Plan: `docs/superpowers/plans/2026-12-26-co2-balloon-molecular.md`
Ledger: `.superpowers/sdd/2026-12-26-co2-balloon-molecular/progress.md`（逐任务裁定与 deferred 项全在）

## Files in scope
- `crates/sci-sims/src/reaction/mod.rs`（模型+场景+读数+曲线+测试）
- `crates/sci-sims/src/reaction/molecules.rs`（分子几何/图例/特写/卡片/水/反应式+测试）
- `crates/sci-app/src/simulation.rs` 两个 co2_balloon headless 测试（其余文件不属于本计划）
- `README.md` co2_balloon 相关段落

## 各任务一句话
T1 分子模型+特写小窗 · T2 headless 测试+ActionBar · T3 catalog/首页+README(修 5 处) ·
T4 3D 瓶/液体/球气球+CO₂ 留球漂浮 · T5 Na⁺ 留溶液漂+图例间距+特写 Na⁺ ·
T6 右侧三张分子结构小卡(金色酸性 H) · T7 水分子留瓶+反应式上墙。
**每个任务均由全新复审员复核通过（0 Critical / 0 Important 记录在案）。**

## 积压的 deferred 项（终审须判断是否有实际重要性，非重新裁决）
- T1: push_citric_acid 每调用分配 Vec(66 次/帧)；每帧重建 ~3400 球+3500 线（性能预算内）；特写隐藏 H 用私有 helper
- T2: balloon "67" 宽松子串断言；full_inflation 未显式断言 100%
- T4: 漂移冻结断言口径弱（被 T5 的同类断言更严）；到达瞬间 ~7px 跳变；最坏比值 1.12（实测 0.84）；气球 alpha 200 遮挡远侧半数 CO₂（可选 alpha~120，涉及用户观感）
- T5: ≤7.5 径向裕量理论最坏 7.53；漂移后复查用 8.5 松界；README 架构表 reaction 行未提 Na⁺ 漂浮
- T7: 水 H 理论最坏 ~7.61 vs 界 7.5（measure-zero）；水的 H 来源措辞（小苏打的 H 是第二个 H）；sci-app 画布测试只扫气球标签

## 终审要看的整体性（单任务复审看不到的）
1. 五个特性叠加后的场景完整性：分子/Na⁺/水/卡片/图例/反应式/3D 瓶/球气球同屏是否自洽（计数互不污染、坐标不冲突、深浅遮挡）；
2. README 整体口径：六处+追加改动后的最终文本是否与代码完全一致、计数 306 是否与实测一致；
3. spec 覆盖度：设计文档每一条目标是否有对应实现与测试；
4. 独立重跑 `cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`（预期全绿 306；reaction 文件当前无人在改）。

## 规则
Read-only（除 findings 文件）；不派 subagent；不跑 GUI；并发提示：声学 T7 复审员同时在跑（只读），cargo 锁竞争正常。
Output: `final-review-findings.md`（verdict: ready / not ready；findings 按严重度；deferred 项的最终判断逐条给）。
