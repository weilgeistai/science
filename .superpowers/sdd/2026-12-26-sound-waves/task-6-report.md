# Task 6 report — catalog 登记 + home.rs 物理分组测试

## Changes

1. `crates/sci-sims/src/acoustics/mod.rs`
   - `use crate::SimDescriptor;`（flow 同款引入）。
   - METADATA 之后新增：
     ```rust
     /// Catalog entry for the piano & sound waves simulation.
     pub fn descriptor() -> SimDescriptor {
         SimDescriptor {
             metadata: METADATA,
             factory: || Box::new(PianoWaveSim::new()),
         }
     }
     ```
   - tests 模块末尾新增钉死的 `catalog_exposes_sound_waves_after_flow`（subject=Physics、branch=声学 (Acoustics)、`catalog[index-1].id == "wind_tunnel"`、factory 产出实例的 metadata 与 catalog 条目一致）。
   - 模块文档末句由「`descriptor()` 和 catalog 登记属于 Task 6」改为「由 Task 6 完成」——本任务使原句失实，属本次修改的直接后果（surgical）。
2. `crates/sci-sims/src/lib.rs` — `catalog()` 在 `flow::descriptor(),` 之后插入 `acoustics::descriptor(),`（space 之前）。
3. `crates/sci-app/src/home.rs` — `subjects_present_are_ordered_and_grouped_by_branch`：注释改「热学, 电学, 流体 and 声学」；`physics.len()` 3→4；追加 `physics[3]` = 「声学 (Acoustics)」/ 1 项 / `sound_waves`（紧跟 wind_tunnel 组之后）。

未动 reaction/*、README（Task 8）及其它任何文件。

## TDD evidence

RED（先写钉死测试与断言）：
- `cargo test -p sci-sims acoustics` → `catalog_exposes_sound_waves_after_flow` panicked at `crates/sci-sims/src/acoustics/mod.rs:1412: "sound_waves in catalog"`（尚未登记）。
- `cargo test -p sci-app home` → `subjects_present_are_ordered_and_grouped_by_branch` failed at `crates/sci-app/src/home.rs:265: assertion left == right failed, left: 3, right: 4`。

GREEN（实现 descriptor() + lib.rs 插入后）：
- `cargo test -p sci-sims acoustics` → 25 passed（24 + 1 catalog 测试）。
- `cargo test -p sci-app home` → 3 passed。

## Verification（实测）

- `cargo fmt --all -- --check` → 通过（退出码 0）。
- `cargo clippy --workspace --all-targets -- -D warnings` → 通过，0 warning。
- `cargo test -p sci-sims acoustics` → 25 passed。
- `cargo test -p sci-app home` → 3 passed。
- `cargo test --workspace` → 全绿：sci-app 34 + sci-core 15 + sci-sims 229 + sci-viz 23 = **301 passed, 0 failed**。

计数说明：brief 预估 269 是分子化任务落地前的旧数（brief 已注明「以实际输出为准」）；Task 5 实测 workspace 300、sci-sims 228，本任务 +1（catalog 测试）后为 301 / 229。Task 8 README 请填 301。

## Deviations

1. 钉死测试的 `let index = ...` 一行在 rustfmt 下超宽，按 fmt 展开为多行（与 fire 的 catalog 测试同款排版）；断言逻辑与 brief 钉死内容逐字一致。
2. 新增 `use crate::SimDescriptor;`（brief 未列，flow 先例同款；否则无法编译）。
3. 模块文档末句更新（见上）。

## Concurrency

与 molecular Task 6 reviewer 并发期间未遇到 transient compile-state 冲突，未重试；全程未触碰 reaction/* 与 README。
