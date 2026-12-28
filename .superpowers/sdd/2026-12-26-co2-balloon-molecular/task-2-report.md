# Task 2 报告：sci-app 两个 co2 无头测试改到新口径

**状态：DONE**

## 改了什么

只改 `crates/sci-app/src/simulation.rs` 里两个函数（未动该文件其它任何行，未动其它文件）：

### 1. `co2_balloon_screen_renders_headlessly_through_full_reaction`
- 相机断言：保留 `yaw ≈ 0`、`pitch ≈ 0.30`；把原来的 `target.z ≈ 13.0` 换成新口径
  - 新增 `camera.distance ≈ 40.0`（±1e-3）
  - `camera.target.z ≈ 13.5`（±1e-3）
- 推进步数 `1500 × 1/60 s (25 s)` → `1200 × 1/60 s (20 s)`。
- 读数断言：
  - 阶段含「反应结束」（保留）。
  - 气球读数 `"75"` → `"67"`（默认 2 勺 = 132 CO₂ / 198 → 67 %）。
  - 新增「已生成」读数断言 `"132 / 198 个"`。
  - 新增 `output.inset.as_ref().map(|i| i.title.as_str()) == Some("分子特写 (molecular close-up)")`。
- 空瓶一帧 + 结束态一帧的无头渲染、`subject == Chemistry` 均保留。

### 2. `co2_balloon_label_stays_inside_the_canvas_at_full_inflation`
- 推进步数同样 `1500` → `1200`（20 s）。
- 其余断言（气球标签 y > 8、8 < x < width-8；上下留白 > 8 % 画布高；上下留白差 < 20 % 画布高）**全部原样保留、阈值未放宽**，新相机（distance 40 / target z 13.5 / pitch 0.30）下直接通过。

## 验证命令与输出

```
$ cargo test -p sci-app co2_balloon
running 2 tests
test simulation::tests::co2_balloon_label_stays_inside_the_canvas_at_full_inflation ... ok
test simulation::tests::co2_balloon_screen_renders_headlessly_through_full_reaction ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 26 filtered out; finished in 0.01s

$ cargo fmt --all -- --check
（无输出，退出码 0）

$ cargo clippy -p sci-app --all-targets -- -D warnings
    Checking sci-app v0.1.0 (/Users/weltgeist.ai/dev/yzak_adventure/science/crates/sci-app)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.28s
（无 warning，退出码 0）

$ cargo test -p sci-app
test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.71s
```

全绿，无编译错误、无 warning。并发进行的声学任务（`audio.rs` / `app.rs` / `Cargo.toml` / `main.rs`）在本任务验证时已能正常编译，未产生冲突。

## 涉及文件

- 改动：`/Users/weltgeist.ai/dev/yzak_adventure/science/crates/sci-app/src/simulation.rs`
- 本报告：`/Users/weltgeist.ai/dev/yzak_adventure/science/.superpowers/sdd/2026-12-26-co2-balloon-molecular/task-2-report.md`

## 关注点

- 无。没有放宽任何阈值，没有改相机预设，没有新增依赖，没有碰台账 `.superpowers/` 下的其它文件。
- 备注：`crates/sci-sims/src/reaction/mod.rs` 与 `molecules.rs`（Task 1 产物）未被本任务修改。
