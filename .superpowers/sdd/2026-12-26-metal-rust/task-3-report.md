# Task 3 报告 — metals 特写小窗三循环 + 漂浮分子重生瞬移修复

**状态：** DONE（RED → GREEN，fmt / clippy / 全 workspace 测试全绿）

## 改动文件（仅 3 个）

1. **Create `crates/sci-sims/src/metals/inset.rs`**
   - 钉死常量：`INSET_CYCLE_SECS = 2.4`、`INSET_LOOP_SECS = 7.2`。
   - 钉死标题（逐字）：`INSET_TITLE_RUSTING = "生锈特写：铁 + 氧气 + 水 → 铁锈"`、
     `INSET_TITLE_PASSIVATION = "钝化特写：铬 + 氧气 → Cr₂O₃ 保护膜"`、
     `INSET_TITLE_DERUSTING = "除锈特写：H⁺ 溶解铁锈"`；每个循环另配一行非钉死 caption。
   - `pub(crate) fn build_inset_scene(sim: &MetalRustSim, t_inset: f64) -> Scene3D`：
     - 相位 `lo = t_inset.rem_euclid(INSET_LOOP_SECS)`，`p = (lo % INSET_CYCLE_SECS) / INSET_CYCLE_SECS`
       （非有限 `t_inset` 归 0）；循环选择 `acid_left > 0 && material != Stainless` → 除锈，
       `material == Stainless` → 钝化，否则 → 生锈（不锈钢倒酸无窗口 → 仍钝化）。
     - **生锈循环**：Fe（`COLOR_FE`，(-2.1, 0, -0.45)）+ O₂（双红球距 0.6）+ H₂O（一红两白，
       H 偏移 ±0.30/+0.16，与主场景一致）从右侧漂来；`p >= 0.55` 接触后 Fe 变 `COLOR_FE_RUST`。
     - **钝化循环**：基底 Fe + 2 Cr + 3 O 在 `p ∈ [0, 0.40]` 从右侧合成紧凑 Cr₂O₃ 小团贴到表面
       （团心 1.8 内、每个 O 距某 Cr < 1.0）；O₂ 在 `p = 0.62` 撞上小团后向右上弹开
       （p=0.9 时距小团 > 2.0、x > 2.0、z > 0.5，两个 O 仍距 0.6）。
     - **除锈循环**：Fe₂O₃ 小团（2 个 `COLOR_FE_RUST` 的 Fe + 3 个 `COLOR_O`）在左侧；3 个白 H⁺
       （半径 `RADIUS_H = 0.18`）从右侧飞向 3 个 O 的 +x 侧 H 槽位；`p >= 0.45` 接触后 O 变
       3 个 H₂O（一红两白）散开（两两 O 距 > 1.5），H⁺ 落点直接成为 +x 侧白 H（位置连续），
       另一侧白 H 在 `p ∈ [0.45, 0.55]` 半径由 0 长满；2 个 Fe 变 `COLOR_FE` 并向左退场
       （x −2.15 → −3.20）。
     - **稳定包围盒**：4 个透明锚点球 `(±4.0, 0, ±2.0)`、半径 0.01、alpha 0（沿用
       `reaction/molecules.rs` 手法）；三循环所有相位视觉球体都在框内 → 包围盒恒为
       `x ∈ [-4.01, 4.01], z ∈ [-2.01, 2.01]`。
   - `pub(crate) fn inset_title(sim)` / `inset_caption(sim)` 供 `mod.rs` 填 `InsetScene`。
   - 6 个钉死测试：`inset_cycle_selection_follows_state`、`rusting_cycle_shows_iron_oxidizing`、
     `passivation_cycle_shows_film_and_bounce`、`acid_cycle_shows_h_plus_dissolving_rust`、
     `inset_bounds_are_stable_across_phases`、`inset_titles_are_pinned`。

2. **Modify `crates/sci-sims/src/metals/mod.rs`**
   - `mod inset;`、`InsetScene` 引入。
   - `output()` 的 `inset` 由 `None` 改为
     `Some(InsetScene { title: inset::inset_title(self), caption: inset::inset_caption(self),
     scene: inset::build_inset_scene(self, self.time) })`。
   - 自走时钟：`t_inset = self.time`（每次 `step` 前进；纯读取，`output()` 仍确定性）；
     `inset_titles_are_pinned` 断言同一模拟跑 2 s 后画面改变（不是钉死的一帧）。

3. **Modify `crates/sci-sims/src/metals/scene.rs`（仅 INFO-B 重生瞬移修复 + 1 个测试）**
   - `generic_drift` 的半径缩放改为 `scale = min(fade_in, fade_out)`：
     - 淡出段 `t_in ∈ [fly, fly+FADE_SECS]` 从 1 降到 **0**（原只降到 0.3）；
     - 重生后周期 `cycle >= 1` 在 `t_in ∈ [0, FADE_SECS]` 从 **0** 淡入到 1（位置仍按
       `DRIFT_SPEED = 1.5 u/s` 从出生点匀速下漂，位置公式未变）；
     - 首周期 `cycle == 0` 在 t = 0 直接满尺寸（保持 `drift_molecules_exist_and_move` /
       `water_hydrogens_are_visible_around_oxygen` 的 t=0 断言不变）。
     - 重生边界两侧缩放都恰为 0 → 期间 1.045–2.445 u 的瞬移完全不可见。
   - 新测试 `drift_respawn_fades_to_zero_on_both_sides`：对 10 个分子 × 3 个周期，在精确重生
     时刻 `t_end` 两侧（`t_end ± 1e-6`）断言半径缩放 < 1e-4、瞬移距离 > 0.5 u、顶部淡入中途
     ≈ 0.5、淡入结束 = 1.0、t=0 初始 = 1.0。
   - 既有测试未改任何期望值（`drift_speed_is_pinned_at_1_5_units_per_second`、
     `no_jump_when_passivation_film_forms` 等 28 个原测试保持全绿）。

## RED / GREEN 证据

**RED**（先写 6 个 inset 测试 + 重生淡化测试；inset.rs 仅有空 stub，scene.rs 未修）：
```
cargo test -p sci-sims metals
test result: FAILED. 28 passed; 7 failed
失败：inset_cycle_selection_follows_state / rusting_cycle_shows_iron_oxidizing /
      passivation_cycle_shows_film_and_bounce / acid_cycle_shows_h_plus_dissolving_rust /
      inset_bounds_are_stable_across_phases / inset_titles_are_pinned /
      scene::tests::drift_respawn_fades_to_zero_on_both_sides
      （该测报 "slot 0 cycle 0 重生前仍可见：0.3000014"）
```

**GREEN**：
```
cargo test -p sci-sims metals   → 35 passed / 0 failed（28 既有 + 6 inset + 1 重生淡化）
```

## 收尾验证（实测）

```
cargo fmt --all -- --check                              → 干净（FMT_OK）
cargo clippy --workspace --all-targets -- -D warnings   → 0 warning
cargo test -p sci-sims metals                           → 35 passed / 0 failed
cargo test --workspace                                  → 388 passed / 0 failed（EXIT=0）
   sci-app 35 / sci-core 17 / sci-sims 294 / sci-viz 42
```
（注：全量 workspace 跑时 `mixtures::sim::tests::long_random_shaking_stays_valid_and_bounded`
在并发负载下耗时约 2 分钟才结束，最终 ok；非本次改动文件，mtime 为 12-26 10:14。）

## 偏离与说明

1. **「淡出到 alpha 0」用半径缩放到 0 实现**：`Sphere` 没有逐球 alpha 动画字段（颜色是常量），
   而现有测试按精确颜色 `COLOR_O` / `COLOR_H` 过滤分子球（`drift_molecules_exist_and_move`、
   `water_hydrogens_are_visible_around_oxygen`、`drift_stops_at_film_on_stainless` 等），
   改颜色 alpha 会让这些测试在淡出/淡入相位失配。因此沿用场景既有「半径缩放淡出」手法并
   改到 0（半径 0 = 不绘制，完全不可见），颜色保持 `COLOR_O` / `COLOR_H`。
2. **首周期 t = 0 满尺寸**：重生后周期才从 0 淡入；首周期若也从 0 淡入会破坏现有 t=0
   断言（满半径、精确颜色、出生区）。
3. **`INSET_LOOP_SECS` 的用法**：三循环由状态选择而非时间轮换，但相位仍按 plan 写成
   `p = (t_inset mod 2.4) / 2.4`；实现先在 `INSET_LOOP_SECS = 7.2` 取模再对 `2.4` 取模
   （7.2 = 3 × 2.4，等价且让两个钉死常量都被真实使用；测试断言 `t = 7.2` 与 `t = 0` 画面一致）。
4. **标题/说明经由 `InsetScene` 字段**：`build_inset_scene` 按钉死签名只返回 `Scene3D`，
   标题/说明由 `inset_title(sim)` / `inset_caption(sim)` 在 `mod.rs::output()` 填入
   `InsetScene`（Task 5 的 `inset.title.contains("钝化特写")` 可直接命中）。caption 文案 plan
   未钉死，为自拟的三句说明。
5. **除锈循环的 H 数**：按 plan/任务文案画 3 个 H⁺ 进入、3 个 H₂O（各 2 个 H，共 6 个白球）
   散开——与主场景「一红两白」和任务描述一致（非 6 H⁺ 严格化学计量）。接触瞬间 +x 侧 H
   与飞入 H⁺ 位置连续，另一侧 H 由 0 长满，避免突跳。
6. **未钉死参数自选**：各循环的接触相位（生锈 0.55、成团 0.40、O₂ 撞击 0.62、除锈接触 0.45、
   散开结束 0.85、第二颗 H 生长 0.10）与坐标均为模块内局部常量，已写入注释并用测试钉住
   关键相位结果（p=0.1 / p=0.9）。
7. **inset 半径/间距复用主场景值**：Fe/Cr = `RADIUS_ATOM = 0.55`、O = `RADIUS_O = 0.30`、
   H = `RADIUS_H = 0.18`；O₂ 间距 0.6、水 H 偏移 ±0.30/+0.16 因约束「scene.rs 只许改重生
   淡出」而在 inset.rs 本地重定义（未改 scene.rs 的私有常量可见性）。
8. **未改动**：descriptor/catalog（Task 4）、README（Task 6）、ledger/progress.md、sci-app、
   任何 Task 1/Task 2 既有测试的期望值；无新依赖。
