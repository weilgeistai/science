# Task 5 report — sci-app headless 渲染测试

Plan: `docs/superpowers/plans/2026-12-26-metal-rust.md` Task 5 · 无 git（人工台账）

## Changes

- **Modify** `crates/sci-app/src/simulation.rs`（仅测试模块，既有测试零改动）：
  - 测试模块头部新增一行 `use sci_sims::metals::scene::{COLOR_FE_RUST, COLOR_FILM};`
    （Task 2 fix 已把颜色常量与 `pub mod scene` 暴露给 sci-app）。
  - 在 `#[cfg(test)] mod tests` 末尾追加 4 个 headless 测试（仿 `co2_balloon` / `sound_waves`
    先例：`SimSession::new(descriptor)` → `ctx.run_ui(..., |ui| show(ui, &mut session, 1/60))`
    → `runner.advance(1/60)` → `runner.sim().output()`）：
    1. `metal_rust_screen_renders_headlessly_through_rusting` — 切碳素钢
       (`trigger_action("metal_carbon_steel")`)，跑 20 s（t=0/5/10/15/20 s 各渲染一帧，
       `show` 返回 `!back` 且不 panic）；断言 `scene.spheres.len() >= 261`、
       `COLOR_FE_RUST` 球 `> 100`、读数「锈蚀百分比」`!= "0 %"`。
    2. `metal_rust_camera_preset_applies_headlessly` — 渲染一帧后断言
       `session.view.camera` 等于钉死预设：yaw 0.5 / pitch 0.28 / distance 42.0 /
       target (0, 0, 7.5)（各分量容差 1e-6）。
    3. `metal_rust_acid_derust_renders_headlessly` — 碳素钢 `advance(1/60)` ×224
       + 一帧 `show`（3.75 s，约 40 % 锈）→ 记倒酸前锈色球数（断言 `> 40`）→
       `trigger_action("pour_acid")` → `advance(1/60)` ×180 + 一帧 `show`（3 s）→
       断言倒酸后锈色球数更少；读数「已倒酸」== 「1 份」。
    4. `metal_rust_stainless_passivates_headlessly` — 切不锈钢
       (`trigger_action("metal_stainless")`)，跑 6 s + 一帧 `show`：读数「表面状态」
       == 「钝化膜完好」；`COLOR_FILM` 球 `> 50`；`output.inset.title` 含「钝化特写」。
- 未改动模型、`home.rs`、README、台账；未改动任何既有测试。

## TDD evidence

本任务是已交付行为的集成测试（Task 1–4 已实现），**首跑即 GREEN（first pass，无 RED 阶段）**：

- `cargo test -p sci-app metal_rust` → **4 passed; 0 failed**（35 filtered out，2.46 s）。
- `cargo test -p sci-app` → **39 passed; 0 failed**（35 既有 + 4 新增，3.55 s）。

## 断言用到的实测/核算值

- 碳素钢主场景球数（20 s 后）：**261** = 231 晶格（219 Fe + 12 C）+ 6 图例 + 24 漂浮分子
  （`>= 261` 下界，零余量，与 plan/Task 2 复审实测一致）。
- 碳素钢 20 s 锈色球：**112**（`12 原子/s × 20 s = 240`，封顶 `surface_len = 112`）→ `> 100` ✓。
- 倒酸前锈量：`advance(1/60)` 每次走 2 个 1/120 固定步；224 次 + `show` 一帧 = 450 步
  = 3.75 s → `rusted = 45.00000000000037` ⇒ **45 个锈色球**（45/112 = 40.18 % → 「40 %」）→
  `> 40` ✓。
- 倒酸 3 s（+`show` 一帧 1/60 s）：溶解 `20 原子/s × 3.0167 s ≈ 60.3 > 45` ⇒
  锈色球 **45 → 0**（少于倒酸前）✓；酸窗口剩约 4.98 s（仍开着），「已倒酸」= 「1 份」✓。
- 不锈钢 6 s 成膜后：`COLOR_FILM` 球 **162**（`surface_len = 162`）→ `> 50` ✓；
  特写标题 `钝化特写：铬 + 氧气 → Cr₂O₃ 保护膜` 含「钝化特写」✓。

## Verification（收尾三件套 + workspace）

- `cargo fmt --all -- --check` → OK（exit 0）。
- `cargo clippy --workspace --all-targets -- -D warnings` → 干净（exit 0）。
- `cargo test -p sci-app` → **39 passed; 0 failed**。
- `cargo test --workspace` → 全绿：sci-app **39** / sci-core 17 / sci-sims 295 / sci-viz 45 /
  doc-tests 0（共 **396 passed, 0 failed**；sci-sims 295 跑约 100 s）。

## Deviations

无。4 个测试名、断言要点、文件范围均按 plan 与派单实现；唯一非追加行是测试模块头部的一条
`use`（仅测试代码，不触碰既有测试）。
