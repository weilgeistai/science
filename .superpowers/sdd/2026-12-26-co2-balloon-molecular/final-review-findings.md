# Final review findings — co2_balloon 分子化计划（T1–T7）

终审人：全新独立 reviewer（2026-12-26）。范围：final-review-package.md 所列文件 + 全场景整体性 + 独立复跑。

## Verdict: **ready**

0 Critical / 0 Important。2 条信息性观察（均不阻塞）。积压 deferred 项全部裁定为 fine-as-is，唯一例外气球 alpha 归 user-optional。

## 独立验证（本机复跑实测）

| 命令 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | 通过（无输出） |
| `cargo clippy --workspace --all-targets -- -D warnings` | 通过（exit 0） |
| `cargo test --workspace` | **306 passed**（sci-app 35 / sci-core 15 / sci-sims 233 / sci-viz 23），0 failed |
| `cargo test -p sci-app co2_balloon` | 2 passed；camera distance 40 / target z 13.5 两处 pin 断言在测试内（simulation.rs:874-883）且通过 |
| `cargo test -p sci-sims reaction` | 46 passed |

README:972 写「306 个测试」= 实测 306，一致。

## Findings

### Critical
无。

### Important
无。

### Minor
无（仅信息性，见下）。

### Informational（不阻塞）
1. **飞行末段 CO₂ 被半透明气球球面遮暗**（mod.rs:633-669）：飞行 CO₂（u>0.45 后目标已在气球内部）与气球同用 sci-viz 深度排序渲染，前侧球面 alpha 200 会让飞近的 CO₂ 在到达前偏暗、到达瞬间（转为 balloon_co2 绘制）变清晰。与 T4 deferred「气球 alpha 200」同一族观感问题，属用户可选调整（见 deferred 裁定 #9），非缺陷。
2. **台账顺序倒置**（progress.md:39-42）：Task 7 的「review round 1 — Approved」（:39）与「complete」（:40）记录在「implemented … review 待跑」（:42）之前，:42 是追加时序错位的陈旧行（其「review 待跑」已被 :39 推翻）。纯记录问题，代码与测试无影响。

## 整体性核查（单任务复审看不到的部分）

1. **同屏坐标无冲突**：
   - 左列：图例球 x=−28（r 0.40）、图例文字 x=−24（z 24.0/21.8/19.6/17.4，间距 2.2）；反应式两行 x=−24、z 10.6/9.4（molecules.rs:327-351）——在图例下方，z 间隔 6.8，无重叠；距瓶身 |x|≤8.5 远。
   - 右走廊：卡片锚 x=19.5、z 21.0/13.5/7.5，原子实测 x∈[18.56,20.44]、z∈[4.3,21.71] 全在走廊 x[12,26]×z[0.5,24.4] 内（molecules.rs:705-715 断言通过）；卡片标签 z 17.8/10.3/4.3 与各自原子、金色说明（z 16.4）均不重合。
   - 瓶/气球居中 |x|≤8.5；气球最大 x=4.8、顶 z 26.6+标签 27.6，与卡片（x≥18.56）不同列；飞行 CO₂ 最大 |x|≈8.7（sway 0.35 含内），`flight_positions_stay_finite_and_inside_scene` 断言 |x|≤12 通过——左中右三列互不侵入。
2. **原子计数互不污染**（逐过滤核验）：`atom_spheres`（mod.rs:1056-1062，radius<0.36 且 x<12）恰好排除图例球（r 0.40）、勺碗粉球（r 0.5）、气球大球、卡区全部原子（x≥12）；`balloon_co2_atoms`（radius<0.16 + C/O 色 + x<12）排除飞行 CO₂ 出生光晕（最大 r 0.297）、水 O（0.20）、卡区 C（0.121 但 x≥12）；`card_spheres`（x≥12）不含图例/气球。守恒计数由 `water_counts_one_per_reaction` 在 198 次反应后逐次断言 H/O 总数严格闭合（mod.rs:1358-1390）——跨特性叠加后计数自洽有最强测试兜底。
3. **遮挡（painter's/深度排序）可接受**：液体侧壁 alpha 36 极淡、液面盘 z 10.5 在柠檬酸最高位（9.2+抖动）之上不遮分子；气球 alpha 200 的远侧遮挡已列为 user-optional；气球内的 CO₂ 在气球之后绘制/深度排序，可见。
4. **两处 H/O 来源语义一致**：模型注释（mod.rs:477-479）、README 科学小节（:952-953「水的原子严格来自小苏打剩下的第 3 个 O 与柠檬酸转过来的酸性 H」）、METADATA note（mod.rs:43）三处口径一致；墙上反应式（柠檬酸 + 3 小苏打 → 柠檬酸钠 + 3 水 + 3 二氧化碳 ↑）与科学小节分子式 C₆H₈O₇ + 3 NaHCO₃ → Na₃C₆H₅O₇ + 3 H₂O + 3 CO₂↑ 化学一致，↑ 只标 CO₂。

## README 终态逐条核对

- 目录第 16 条（:83-98）：132（=2 勺默认）✓、3:1 ✓、Na⁺/柠檬酸根/水留瓶 ✓、反应式两行逐字与 `EQUATION_LINE_1/2` 一致 ✓、1/2/3/4-5 勺百分比与代码一致 ✓、图例「球与文字错开」✓。
- 运行说明（:367-407）：6 原子/21 原子、0.08 s、2.5 s、半径 1.4→4.8、守卫提示、金色酸性 H、特写小窗 Na⁺ 满半径不淡出、三张常驻小图「不参与瓶里的反应计数」——全部与代码相符。
- 科学依据（:932-957）：完整分子式 ✓、原子颜色 ✓、水原子来历与键长 0.16/角 104.5°（=WATER_H_OFFSET 及其测试）✓、限制试剂 ✓。
- 架构表 reaction 行（:539-542）：与 T6/T7 后的实现相比未提 Na⁺ 漂浮/水分子/卡片——即 T5 deferred 项，见下裁定 #12（fine as-is）。
- 陈旧措辞：全文 grep 无「水不画分子」「不画水」「66 个小苏打（目录处）」残留；唯一「省略」命中（:744）属细胞分裂模拟，无关。测试计数 306=实测。

## Spec 覆盖表（目标逐条）

| Spec 目标 | 实现 | 测试 | 判定 |
|---|---|---|---|
| NaHCO₃ 6 原子结构（C 居中、=O 上、H 左上、Na 右虚线） | molecules.rs:131-152 | sodium_bicarbonate_has_six_atoms_and_six_bond_lines | ✅ |
| C₆H₈O₇ 21 原子、3 酸性 H 左/右/下轮换 | molecules.rs:173-263 | citric_acid_has_21_atoms_and_loses_acidic_hydrogens + mod.rs citric_acid_loses_hydrogen_one_slot_per_round | ✅ |
| CO₂ 直线 O=C=O 双键 | molecules.rs:155-167 | co2_is_linear_three_atoms_with_two_double_bonds | ✅ |
| 数量 66/勺、66 柠檬酸、198 上限、1/2/3/5 勺档位 | mod.rs:52-58 + add_soda/pour_acid | one/two/three/five_scoops_* 四档全断言 | ✅ |
| 节拍 0.08 s、飞行 2.5 s、出生光晕 | mod.rs:60-64、react_once、flight_position | reaction_timing_and_flight（含光晕半径上界） | ✅ |
| 反应画面：原地变 CO₂、酸性 H 消失、最近小苏打先反应 | mod.rs:432-493 | nearest_bicarbonate_to_acid_is_consumed_first 等 | ✅ |
| 曲线两条+滞后、参考线 100、y 0–105 | mod.rs:915-937 | chart_series_are_two_different_quantities、five_scoop_chart_stays_inside_the_plot_range | ✅ |
| 读数 5 个 | mod.rs:943-964 | output_has_chart_and_readouts_and_inset + 各档读数断言 | ✅ |
| 图例 4 球+文字、球 x=−28/文字 x=−24 间距 4.0、常驻 | molecules.rs:354-374 | legend_has_four_colored_atoms_and_labels、empty_scene_shows_spoon_legend_and_limp_balloon | ✅ |
| 特写小窗： Soda 阶段/倒酸后 7.2 s 循环 3 槽位轮换、Na⁺ 不淡出 | molecules.rs:384-544 | inset_* 三组测试（27/26/24/21 原子、slot 轮换、包围盒稳定） | ✅ |
| 视觉因果：淡黄虚线 0.25 s + 柠檬酸 ×1.15 | mod.rs:485-490、645-653 | reaction_link_and_acid_flash | ✅ |
| 守卫/滑块冻结/重置/确定性/dt 防护/历史有界 | mod.rs:864-912、990-1023 | action_order…、changing_scoop…、reset_clears_everything、same_seed…、non_finite…、history_stays_bounded | ✅ |
| 3D 瓶（3 环 32 段+8 竖+8 肩）+3D 液柱+3D 球气球（用户追加） | mod.rs:497-590、657-661 | bottle_is_three_dimensional（112 线）、liquid_is_three_dimensional（13 面）、balloon_grows_only_on_arrival、done_scene_keeps_liquid_and_balloon | ✅ |
| 到达 CO₂ 留气球漂浮（用户追加） | mod.rs:200-207、317-330、662-669 | arrived_co2_stays_and_drifts_inside_balloon、five_scoops_all_fly_into_balloon_and_stay_in_it | ✅ |
| Na⁺ 留溶液漂（用户追加） | mod.rs:169-175、470-476 | sodium_ions_stay_in_solution、five_scoops 330 | ✅ |
| 右侧三张分子小卡+金色酸性 H（用户追加） | molecules.rs:54-73、301-323 + mod.rs x<12 过滤 | molecule_cards_* 4 测 + card_atoms_excluded_from_conservation_counts + molecule_cards_present_in_every_stage | ✅ |
| 水分子留瓶 + 反应式上墙（用户追加，取代「水不画分子」） | molecules.rs:269-351 + mod.rs WaterMolecule | push_water_draws_o_two_h_and_pinned_angle、equation_labels_are_pinned、water_molecules_stay_in_solution、water_counts_one_per_reaction、reset 断言 water.is_empty | ✅ |
| METADATA note 分子版口径（Na⁺/水/小窗说明） | mod.rs:43 | 无直接断言（文案），人工核对三处口径一致 | ✅ |
| README 全部改写 | 见上节 | — | ✅ |
| sci-app 无头整屏测试新口径（67%、132/198、Done） | simulation.rs:863-1040 | 2 测通过，camera pin 完好 | ✅ |

覆盖缺口：无。

## Deferred 项逐条最终裁定

| # | 来源 | 项 | 裁定 |
|---|---|---|---|
| 1 | T1 | push_citric_acid 每调用分配 Vec（66 次/帧） | (a) fine as-is——微分配在 water 同款预算内 |
| 2 | T1 | 每帧重建 ~3400 球 + ~3500 线 | (a) fine as-is——与「水的三态」同量级，预算内 |
| 3 | T1 | 特写隐藏单 H 用私有 helper | (a) fine as-is——已裁定，视觉意图一致 |
| 4 | T2 | balloon "67" 宽松子串断言 | (a) fine as-is——brief 口径，67% 为整数值无歧义 |
| 5 | T2 | full_inflation 未显式断言 100% | (a) fine as-is——sci-sims 3/5 勺测试已断言 100%（已封顶），无缺口 |
| 6 | T4 | 漂移冻结断言口径弱 | (a) fine as-is——被 T5 同类 Done 期冻结断言覆盖更严 |
| 7 | T4 | 到达瞬间 ~7px 跳变 | (a) fine as-is——两个钉死公式固有，cosmetic |
| 8 | T4 | 最坏比值 1.12（实测 0.84） | (a) fine as-is——测试阈值本身合理 |
| 9 | T4 | 气球 alpha 200 遮挡远侧 CO₂ | **(c) user-optional**——纯观感（alpha~120），不阻塞 |
| 10 | T5 | ≤7.5 径向裕量理论最坏 7.53 | (a) fine as-is——measure-zero 且测试确定性（seed 固定），不会闪失 |
| 11 | T5 | 漂移后复查用 8.5 松界 | (a) fine as-is——松界目的就是兜漂移，主界 7.5 已另断言 |
| 12 | T5 | README 架构表 reaction 行未提 Na⁺（也未提水/卡片） | (a) fine as-is——架构表是模块一句话摘要，Na⁺/水/卡片在 README 其余四处完整覆盖；如要改属顺手的文档润色，不值得回炉 |
| 13 | T7 | 水 H 理论最坏 ~7.61 vs 界 7.5 | (a) fine as-is——需要基底半径≈7.2 且漂移同时取极值的 measure-zero 组合；测试确定性，实测通过即恒通过 |
| 14 | T7 | 水的 H 来源措辞 | (a) fine as-is——信息性 |
| 15 | T7 | sci-app 画布测试只扫气球标签 | (a) fine as-is——sci-sims 已有全场景界内断言（flight_positions…、water/Na 界内），sci-app 该测试职责就是标签投影 |

无任何 deferred 项达到「should-fix-now」。

## 结论

7 个任务叠加后的场景在坐标、计数过滤、遮挡三方面自洽；spec 目标逐条有实现且有测试（含用户追加的 Na⁺、3D 瓶/球气球、卡片、水+反应式四项）；README 终态与代码一致、306 计数与实测一致；独立复跑 fmt/clippy/306 测试全绿。**ready**。
