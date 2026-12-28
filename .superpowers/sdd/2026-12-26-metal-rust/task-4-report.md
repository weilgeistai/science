# Task 4 report — catalog + home.rs 登记

Plan: `docs/superpowers/plans/2026-12-26-metal-rust.md` Task 4 · 无 git（人工台账）

## Changes

- **Modify** `crates/sci-sims/src/lib.rs`：`catalog()` 在 `reaction::descriptor(),` 之后插入
  `metals::descriptor(),`（仅此一行，未移动任何其他条目）。
- **Modify** `crates/sci-sims/src/metals/mod.rs`：在 `#[cfg(test)] mod tests` 末尾新增钉死测试
  `catalog_exposes_metal_rust_after_reaction`：
  - `metal_rust` 在 catalog 中，`subject == Subject::Chemistry`，`branch == "材料 (Materials)"`，
    前一项 `id == "co2_balloon"`；
  - `(catalog[index].factory)()` 产出 `sim.metadata() == catalog[index].metadata`
    （与 reaction/fire/acoustics 既有 catalog 测试同款断言，符合平台先例）。
- **Modify** `crates/sci-app/src/home.rs`：`subjects_present_are_ordered_and_grouped_by_branch`
  化学分支断言 2 → 3 组：`chemistry[2].0 == "材料 (Materials)"`、
  `chemistry[2].1[0].1.metadata.id == "metal_rust"`（排在 化学反应 组之后）。
- 未改动其他文件（`descriptor()` 与 METADATA 为 Task 1 已有，未改动）。

## TDD evidence

- **RED**（仅加测试、未插 catalog 前）：
  - `cargo test -p sci-sims metals::tests::catalog_exposes_metal_rust_after_reaction`
    → FAILED：`panicked ... metal_rust in catalog`（sci-sims 294 filtered + 1 failed）。
  - `cargo test -p sci-app home::tests::subjects_present_are_ordered_and_grouped_by_branch`
    → FAILED：`assertion left == right failed: left: 2, right: 3`。
- **GREEN**（插入 `metals::descriptor(),` 后）：
  - `cargo test -p sci-sims metals` → **36 passed; 0 failed**（35 既有 + 1 新增；259 filtered）。
  - `cargo test -p sci-sims metals::tests::catalog_exposes_metal_rust_after_reaction` → 1 passed。
  - `cargo test -p sci-app home` → **3 passed; 0 failed**（含 `home_screen_renders_for_all_and_filtered_views`）。
- **收尾三件套**（实测）：
  - `cargo fmt --all -- --check` → OK（exit 0，无输出）。
  - `cargo clippy --workspace --all-targets -- -D warnings` → 干净（exit 0）。
  - `cargo test --workspace` → 全绿：sci-app 35 / sci-core 17 / sci-sims **295** / sci-viz 42 /
    其余 0（共 389 passed, 0 failed）。

## Deviations

无。plan 要求的 3 处改动与钉死断言均按原文实现；catalog 测试沿用平台既有 Precedent
（metadata 相等 + 位置/学科/分支断言）。
