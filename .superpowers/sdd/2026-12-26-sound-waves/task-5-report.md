# Task 5 report — acoustics 键盘场景与初始视角

Files touched: `crates/sci-sims/src/acoustics/mod.rs` only（+ 本报告）。未动 lib.rs / catalog / sci-app / reaction。

## Changes

1. **场景常量**（brief 钉死值原样）：`KEY_WIDTH 9.0`、`KEY_GAP 0.8`、`KEY_HEIGHT 24.0`、`KEY_LETTERS ["C","D","E","F","G","A","B"]`、`COLOR_KEY_WHITE (250,248,240)`、`COLOR_KEY_ACTIVE (59,130,246)`、`COLOR_KEY_EDGE (30,41,59)`、`COLOR_KEY_TEXT_DARK (30,41,59)`、`COLOR_KEY_TEXT_LIT (255,255,255)`。
2. **`add_scene`**（替换 Task 4 的空实现）：`total_width = 7*9.0 + 6*0.8`、`x_left = -total_width/2`（由常量算出，= −33.9）；每键一个正面 `Polygon`（角点 `(x0,0,0)→(x1,0,0)→(x1,0,KEY_HEIGHT)→(x0,0,KEY_HEIGHT)`，`lit_keys()[i]` ? ACTIVE : WHITE）+ 4 条描边 `Line`（底/右/顶/左，EDGE，width 0.35，实线）+ 1 个 `Label`（`((x0+x1)/2, 0.1, 6.0)`，字母，lit ? TEXT_LIT : TEXT_DARK，size 26.0）。
3. **`initial_view`**：`Some(CameraPreset { yaw: 0.0, pitch: 0.0, distance: 72.0, target: Vec3::new(0,0,12) })`，加在 trait impl 末尾（`active_actions` 之后），带一句中文 doc。
4. **移除 `lit_keys` 的 `#[allow(dead_code)]`**：Task 5 的 `add_scene` 现在消费它，allow 已无必要，干净移除（scoped allow → 零 allow，`grep -c "allow("` = 0）。doc 注释同步改为「3D 键盘场景按它上色」。
5. import 增补：`CameraPreset, Label, Line, Polygon, Vec3`（均在非测试代码中使用，无未用导入）。
6. 模块级 doc 段落更新：Task 4 范围说明里「场景由 Task 5 填充」改为已填充（`descriptor()` 仍归 Task 6）。

## TDD evidence

- **RED**（只加常量 + 4 个钉死测试、未实现时）：`cargo test -p sci-sims acoustics` → `FAILED. 20 passed; 4 failed`，4 个失败正是 `keyboard_scene_draws_seven_keys_with_labels`（polygons 0≠7）、`pressed_key_lights_only_that_key`（lit []≠[0]）、`song_lights_melody_letter_key_and_chord_keys`（lit []≠[0,2,4]）、`initial_view_is_front_on_keyboard`（None≠Some(preset)）。
- **GREEN**：实现后同命令 → `ok. 24 passed; 0 failed`（20 既有 + 4 新）。
- **突变验证**：把上色分支临时反转（lit → WHITE / 未 lit → ACTIVE）→ 3 个琴键测试全红（`keyboard_scene…`、`pressed_key…`、`song_lights…` FAILED，21 passed / 3 failed），`initial_view` 测试不受影响（符合预期）；还原后 24 passed，`grep MUTATION` 无残留。

## Verification（实测）

- `cargo fmt --all -- --check` → exit 0（全仓 0 diff）
- `cargo clippy --workspace --all-targets -- -D warnings` → Finished，0 警告
- `cargo clippy -p sci-sims --all-targets -- -D warnings`（brief 原命令）→ 干净
- `cargo test -p sci-sims acoustics` → **24 passed**（brief 写「23 passed（19+4）」，Task 4 台账已记：brief 写 19 实际列 20 全实现，故 24 为正确值）
- `cargo test --workspace` → sci-core 15 / sci-viz 23 / sci-sims 228 / sci-app 34 = **300 passed, 0 failed**（sci-sims 228 = Task 4 后 220 + 本任务 4 + 并发分子任务新增；无 reaction/* 或 README 失败）

## Deviations

1. 布局常量：`x_left` 不写字面量 −33.9，而是由钉死常量计算（`-total_width/2`）；数学上同为 −33.9，测试不断言精确 x（只断言 labels[0].x < labels[6].x 与 finite），无行为差异。
2. 描边 4 条用 `(from, to)` 元组数组循环压入（底→右→顶→左顺时针），生成 7×4 = 28 条，与 brief 的「每键 4 条（底、右、顶、左）」一致。
3. 其余全部按 brief 钉死实现，无其他偏离。

## Notes

- 并发分子 Task 6 正在改 reaction/* / README：本次全程无构建锁等待超时、无 reaction 失败混入。
- `deterministic_same_steps_same_output` 全 `SimOutput` 相等断言天然覆盖了场景输出（Polygon/Line/Label 均 PartialEq），未加新断言。
