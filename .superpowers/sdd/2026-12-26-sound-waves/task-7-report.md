# Task 7 report — sci-app 无头整屏测试 (sound_waves)

## Changes
- `crates/sci-app/src/simulation.rs`（唯一改动文件）：tests 模块末尾追加
  `sound_waves_screen_renders_headlessly_through_song`，按 brief 钉死代码逐字实现。
  纯追加：co2_balloon 两条既有测试及其上方所有内容一字未动。
- 无其他文件改动；未触碰 sci-core / sci-sims / acoustics；`grep audio simulation.rs` 仍为空
  （音频引擎只在 app.rs 的 `ScienceApp`，`simulation::show` 无头路径不碰设备）。

## Test shape（brief 钉死，逐字）
1. catalog 查 `sound_waves` → `SimSession::new` → 相机断言 yaw≈0 / pitch≈0 / distance 72。
2. 第一帧 `ctx.run_ui` 整屏渲染，`show` 返回 false。
3. `trigger_action("key_c"/"key_e"/"key_g")` + 30 帧 → 读数「和弦」含 "C 大三和弦"；
   `active_actions().contains(&"key_c")`。
4. `trigger_action("play_song")` + 60 帧 → 读数「播放歌曲」含 "/ 15.0 s"；再渲染一帧。
5. 960 帧（16 s > 15 s 歌长）→ 读数回到 "未播放"；再渲染一帧。
6. `metadata().subject == Subject::Physics`。

## RED/GREEN evidence
- 无 RED：本任务是已交付行为（Task 4 模型/歌曲、Task 5 相机预设、Task 6 catalog 登记）的
  无头集成测试，首次运行即通过——brief/主提示已预期此路径（Task 5/6 交付了全部所需接口；
  禁止改 acoustics/sci-core，故无合法 RED 来源）。测试非空转：断言钉死了 Task 4/5 的具体
  值（72 距离、"C 大三和弦 (C major)"、"/ 15.0 s"、"未播放"），这些字符串断言与 Task 4
  自身单测中的钉死值一致。
- GREEN: `cargo test -p sci-app sound_waves` → 1 passed。

## Verification（全部本机实跑）
- `cargo fmt --all -- --check` → OK（brief 代码按 rustfmt 展开多行，断言逐字一致——与
  Task 6 已采纳的同名偏离：CJK 字宽导致行超宽）。
- `cargo clippy --workspace --all-targets -- -D warnings` → 0 warning。
- `cargo test -p sci-app` → **35 passed**（34 既有 + 1 新增），0 failed。
- `cargo test --workspace` → sci-app 35 / sci-core 15 / sci-sims 229 / sci-viz 23，
  共 **302 passed**，0 failed（sci-sims 数字未受并发分子任务影响，本轮实测）。

## Deviations
1. rustfmt 展开：`trigger_action(id).expect(...)`、两处 `assert!(progress.value...)` 与
   末尾 `assert_eq!` 由 rustfmt 折成多行（fmt --check 强制）；字符串断言逐字与 brief 一致。
   （与 Task 6 同类偏离，先例已裁定可采纳。）
2. brief 钉死测试未断言 target z = 12（progress.md T5→T7 行有该 pin，但钉死测试文本没有）。
   按指示「逐字实现 brief」处理，未擅自加断言——该 pin 已由 Task 5 的 initial_view 单测覆盖。

## Notes
- 并发分子 Task 7：本轮 workspace 跑时 sci-sims 稳定在 229、全绿，未观察到半态失败，无需重试。
- 歌曲完成逻辑复核（只读）：`PianoWaveSim::step` 中 elapsed ≥ `SONG_SECONDS`(15.0) 时
  `stop_song` → `song = None` → 读数 "未播放"；runner 120 Hz 固定步长，960 次 advance(1/60)
  = 1920 步 = 16 s ≥ 15 s，断言成立。
