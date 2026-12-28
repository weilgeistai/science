# Task 1 report — reaction 模块分子化重写 (`molecules.rs` + `mod.rs`)

Plan: `docs/superpowers/plans/2026-12-26-co2-balloon-molecular.md`
Spec: `docs/superpowers/specs/2026-12-26-co2-balloon-molecular-design.md`
Brief: `.superpowers/sdd/2026-12-26-co2-balloon-molecular/task-1-brief.md`

## Status

**DONE_WITH_CONCERNS** — 任务本身完成且全部测试通过；concerns 全部是「简报口径的解释」与「并发 agent 的文件需要跟进」，见文末。

## 实现内容

### `crates/sci-sims/src/reaction/molecules.rs`（新建）

- 球棍模型的分子几何与绘制：`push_sodium_bicarbonate`（NaHCO₃，6 原子 / 6 条线，Na–O 离子键为虚线）、
  `push_co2`（直线 O=C=O，3 原子 / 4 条线）、`push_citric_acid`（C₆H₈O₇，21 原子 / 23 条线，3 个酸性 H 槽位
  0 左 / 1 右 / 2 下按 `protons_left` 规则显隐）、`acid_hydrogen_position`（槽位世界坐标）、
  `push_legend`（画布左侧 4 个半径 0.40 的原子球 + 4 个「C 碳 / O 氧 / H 氢 / Na 钠」标签）、
  `build_inset_scene`（右上角分子特写小窗）。
- 钉死的常量全部照抄：CPK 配色（灰 C 107,114,128 / 红 O 239,68,68 / 白 H 241,245,249 / 紫 Na 168,85,247）、
  键线石板灰 148,163,184、半径 0.22/0.20/0.13/0.26、键宽 0.07、双键间距 0.06、小窗标题与两条 caption、
  `INSET_LOOP_SECS = 7.2`、`INSET_CYCLE_SECS = 2.4`。
- 双键画法：沿键方向单位向量取垂直偏移 ±`DOUBLE_BOND_GAP` 画两条平行 `Line`。
- 小窗循环：4 个透明锚点球（±3.0 × −1.2/1.4，radius 0.01，alpha 0）固定取景；
  `p<0.15` 静止展示两个分子 → `0.15≤p<0.40` 白 H 从酸性槽位滑向小苏打的 O → `0.40≤p<0.65`
  小苏打变形（C 不动，O_top/O_right 插值滑向 CO₂ 位置，H_left/O_left/Na 与相连键线宽乘 `1−q`，
  `q<0.5` 画原键、`q≥0.5` 画 CO₂ 双键）→ `0.65≤p<0.90` CO₂ 升起缩小（scale = 1.35·(1−s)）→
  `0.90≤p<1.0` 只剩柠檬酸。
- 内部辅助 `push_deforming_bicarbonate`（小窗变形阶段）与 `push_citric_acid_hiding`（只隐藏指定槽位）。

### `crates/sci-sims/src/reaction/mod.rs`（重写）

- 保留：`METADATA` 的 id/title/subject/branch/tags、`PARAM_SODA` 滑块（1–5 勺，默认 2）、两个动作与顺序守卫、
  `HINT_NEED_SODA`/`HINT_HAS_SODA`/`HINT_ACID_POURED`、`descriptor()`、catalog 测试。
  summary/hint/note 改写为分子版口径（note 覆盖：原子颜色图例、NaHCO₃ 与 C₆H₈O₇ 结构、真实 3:1 计量
  3 NaHCO₃ + 1 C₆H₈O₇ → 3 CO₂、1 勺 = 66 个分子 / 柠檬酸固定 66 个 / 最多 198 个 CO₂、水不画分子、
  Na⁺ 与柠檬酸根省略、小窗是循环特写示意、气球随 CO₂ 到达而鼓）。
- 模型：分子级状态机 `Stage{Empty,PowderAdded,Reacting,Done}`、`Bicarbonate`/`CitricAcid`/`Co2Flight`/
  `ReactionLink`；`add_soda` 生成 `scoops×66` 个 NaHCO₃ 分子、`pour_acid` 生成 66 个柠檬酸分子
  （各 3 个酸性 H⁺）、`react_once` 按轮次 `k` 取 `a = k % 66`、`slot = k / 66`，消耗离该柠檬酸最近的完好
  小苏打（同距取小下标），生成 CO₂ 飞行 + 淡黄虚线连线 + 柠檬酸 1.15 倍闪烁。
- 场景：宽瓶轮廓线、倒酸后的液体多边形、勺子（仅 Empty）、全部分子、飞行中的 CO₂（出生光晕）、
  16 边形气球（`radius = 1.4 + 3.4·delivered/198`，中心 `NECK_TOP_Z + radius`）、静态标签、
  始终可见的原子颜色图例。
- 读数 5 个（阶段 / 气球大小 / 已生成 `n / 198 个` / 剩余 `n 个 NaHCO₃` / 剩余 `n / 198 个 H⁺`）、
  曲线「CO₂ 生成 (%)」与「气球大小 (%)」（y 0–105，参考线 100「气球满 (full)」）、
  `inset = Some(InsetScene{...})`、`initial_view()` = yaw 0 / pitch 0.30 / distance 40 / target z 13.5。

## RED / GREEN 证据

```
$ cargo test -p sci-sims reaction
   Compiling sci-sims v0.1.0
running 33 tests
... reaction::molecules::tests::* (7) 全部 ok
... reaction::tests::* (26) 全部 ok
test result: ok. 33 passed; 0 failed; 0 ignored; 0 measured; 162 filtered out
```

RED 阶段（本任务实际经历的失败，全部为编译/断言失败，修好后 GREEN）：

1. 编译错误：`mismatched closing delimiter`（`molecule_pos` 的 `Vec3::new(` 误写成 `}`）。
2. 编译错误：`cannot subtract Vec3 from &Vec3`（测试里的 `d - axis * t`）、`expected f32, found f64`
   （出生光晕的 scale 是 f64）。
3. 断言失败（唯一一次运行时失败）：
   `done_state_is_stable_over_time` —— `left: [89.799…, 100.0, 100.0] right: [29.758…, 100.0, 100.0]`。
   原因：Done 之后历史仍按 0.25 s 继续采样，最后一个采样点的**时间**会前进；断言改为比较最后采样点的
   两个百分比与读数值不变（语义仍是「读数与最后一次历史不变」）。
4. `cargo clippy -p sci-sims --all-targets -- -D warnings`：`filter_next`（测试辅助函数
   `flying_hydrogen`）→ 改用 `.find(..)`。

最终验证命令与输出：

```
$ cargo fmt --all -- --check        # 见 concerns：本任务两个文件 rustfmt --check 干净；
                                    # 全仓检查只因并发 agent 的 crates/sci-app/src/audio.rs 不合格
$ cargo clippy -p sci-sims --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.41s   # 无任何警告
$ cargo test -p sci-sims reaction
    test result: ok. 33 passed; 0 failed; 0 ignored; 0 measured; 162 filtered out
```

## 文件改动

- 新建 `crates/sci-sims/src/reaction/molecules.rs`（约 640 行，含 7 个测试）
- 重写 `crates/sci-sims/src/reaction/mod.rs`（约 1300 行，含 26 个测试）
- 新建 `.superpowers/sdd/2026-12-26-co2-balloon-molecular/task-1-report.md`（本文件）

未触碰：`README.md`、`crates/sci-app/**`、`crates/sci-core/**`、`crates/sci-viz/**`、
`crates/sci-sims/src/lib.rs`、台账 `progress.md`（无 git，未 commit）。

## 测试计数

- `molecules.rs`：7 个测试
- `reaction/mod.rs`：26 个测试（含保留的 `catalog_exposes_co2_balloon_next_to_mixtures`）
- 合计 **33**，`cargo test -p sci-sims reaction` 全绿，clippy 无警告。

## 自查

- **完整性**：简报里钉死的常量、接口签名、行为、读数文案、曲线、相机、`initial_view` 全部落地；
  `molecules.rs` 的公开接口与简报一致（`pub(crate)` 常量与 6 个函数签名逐字对齐）。
  唯一新增的内部函数是 `push_citric_acid_hiding` / `push_deforming_bicarbonate`（模块私有）。
- **正确性**：`scale` 只放大原子半径与键线宽，不放大原子位置——这是简报几何一节明写的
  （「原子半径按元素乘 scale，键线宽 BOND_WIDTH * scale」），也是小窗边界测试
  （`[−3.01, 3.01] × [−1.21, 1.41]`）成立的前提：若位置也乘 1.35，柠檬酸底部 H6b 会掉到 z ≈ −1.52，
  超出锚点给出的包围盒。
- **YAGNI**：没有加参数化、配置项或额外抽象；`push_citric_acid_hiding` 复用同一套坐标常量。
- **确定性**：同 seed 同动作 → `output()` 与 `history` 全等（测试 `same_seed_same_result`）。
- **数值防护**：`step` 先校验 `!dt.is_finite() || dt <= 0.0` 再钳 `dt.min(0.05)`；非测试代码无
  unwrap/expect/panic/todo/unimplemented；`protons_left` 用 `saturating_sub` 防下溢。
- **子任务接口**：`molecules` 为 `pub(crate) mod`，Task 2/3 可直接用。

## Concerns（需要 controller / 并发 agent 处理）

1. **`cargo fmt --all -- --check` 仍失败，但与本任务无关**：唯一差异来自并发 agent 正在写的
   `crates/sci-app/src/audio.rs`（sound-waves 计划 Task 3）。本任务的两个文件用
   `rustfmt --edition 2024 --check` 单独检查为干净。请该 agent 自行 `cargo fmt`。
2. **`crates/sci-app/src/simulation.rs` 的无头整屏测试仍是旧口径，本任务无权修改**：
   `co2_balloon_screen_renders_headlessly_through_full_reaction` 断言相机 target z == 13.0（旧值）
   与气球「75 %」（旧的 1:1 计量），现已失败（实测 target z = 13.5）。按设计文档应改成新口径：
   target z 13.5、默认 2 勺气球「67 %」、读数「132 / 198 个」。
   同文件的 `co2_balloon_label_stays_inside_the_canvas_at_full_inflation` 仍通过。
3. **简报口径的解释（未改钉死值，仅在实现/断言方式上说明）**：
   - 小窗「酸隐藏 slot 号酸性 H」需要只隐藏一个槽位，而钉死的 `protons_left` 规则（`i ≥ 3 − protons_left`）
     隐藏的是一段前缀（主画面里正确：先集体去掉左 H，再集体去右 H，再集体去下 H）。
     因此 `push_citric_acid` 保留钉死规则供主画面使用，小窗改用模块私有的
     `push_citric_acid_hiding(… &[slot] …)` 只隐藏当前槽位（原子数与简报一致：酸少 1 个 H）。
   - 简报里 `t = 2.4 + 0.12`（slot 1，p = 0.05）的「酸上缺失的 H 位置不同」无法在该时刻观察——钉死的
     `p < 0.15` 分支明确画「酸 3 个酸性 H 全在」。因此槽位轮换改在三个周期的**转移阶段**
     （t = 0.6 / 3.0 / 5.4）断言：出发槽位上不再有白球，且有一个白球落在「槽位 → 小苏打 O」的连线上。
   - `nearest_bicarbonate_to_acid_is_consumed_first`：最近分子的判定依赖带时间相位的抖动，
     测试按**反应发生时刻 t = 0.08 s** 计算最近下标（而不是反应前的 t = 0），否则两者可能因 0.08 的
     抖动幅度而不同。
   - `done_state_is_stable_over_time`：Done 之后历史仍按 0.25 s 继续采样（时间轴前进），
     断言改为「最后采样点的两个百分比不变 + 读数不变」。
4. **工作量提示**：主画面满配（5 勺）约 2200 个原子球 + 2300 条键线/帧，与「水的三态」同量级，
   符合设计文档的性能预算。
