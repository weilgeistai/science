# Task 3 Report: sci-app 指针接线、声学无头测试更新与画布点击测试

**Status:** DONE

## Files changed

- `crates/sci-app/src/simulation.rs`（唯一改动的源文件）
- `.superpowers/sdd/2026-12-27-acoustics-real-piano/task-3-report.md`（本报告）

未触碰 `sci-sims`（含 `acoustics`）、`sci-viz`、`sci-core`、`flow`、geometry、README、`progress.md`。

## 改动

### 1. 指针事件接线（`show`）

新增私有辅助函数 `deliver_scene_pointer(view: &Scene3DView, runner: &mut SimRunner, pointer: Option<CanvasPointer>)`，在主画布 `view.show` 返回后调用（无面板分支与带侧面板分支的主视图都调用）：

- `Some(p)` → `view.camera.ray(p.pos, p.rect)` 返回 `Some((origin, dir))` 时调用 `runner.sim_mut().scene_pointer(p.phase, origin, dir)`。
- `ray` 返回 `None`（指针在画布 rect 外）：
  - `PointerPhase::Release`：回退射线 `origin = view.camera.target - forward * view.camera.distance`、`dir = forward`（`forward` 来自 `view.camera.axes()` 的第三项），仍调用 `scene_pointer(Release, origin, forward)`，保证拖出画布松手不会卡音。
  - `Press` / `Drag`：跳过，避免回退射线打到键盘中央误触其它键。
- 原有 `input.drag`、orbit/zoom/reset、inset、面板逻辑与 borrow 结构完全保留。
- 顶部导入新增 `sci_core::PointerPhase`、`sci_core::SimRunner`、`sci_viz::scene_view::CanvasPointer`；测试模块里重复的 `use sci_core::SimRunner` 因 `use super::*` 已可见而移除。

### 2. 测试用画布 rect 记录（仅 `#[cfg(test)]`）

- `#[cfg(test)] thread_local! static LAST_CANVAS_RECT: Cell<Option<egui::Rect>>`。
- 在 `show` 的无面板主画布分支、`view.show` 返回后记录 `canvas_rect`（即传给 `Scene3DView::show` 的主画布 rect，与 `Scene3DView` 内部 `allocate_exact_size` 得到的 rect 一致；`inset_rect` 也用同一 `canvas_rect`）。
- 生产构建不编译该记录；改动仅在 `simulation.rs`。

### 3. 更新 `sound_waves_screen_renders_headlessly_through_song`

保留原有全部结构断言（首帧渲染、时长/进度、t > 0 起播无幽灵音、自动停止、读数、图表系列数有界、科目、播完静音），按 Task 2 新模型适配：

- 默认相机断言改为 `yaw = 0`、`pitch ≈ 0.85`、`distance ≈ 230`、`target ≈ (0, 15, 0)`。
- 不再触发已删除的 `key_c/key_e/key_g`；先断言 `actions().len() == 1`、`actions()[0].id == "play_song"`、标签「播放歌曲」，再 `trigger_action("play_song")`（brief 允许），并断言播放中标签变「停止播放」。
- 0.5 s（歌曲 C 和弦段）：和弦读数含「C 大三和弦」；「正在响的音」= `C3 · E3 · G3 · G4(旋律)`；`active_actions() == ["play_song"]`（替代旧 `active_actions` 含 `key_c` 的高亮断言）。
- 1.0 s：播放进度含 `"/ 15.0 s"`；`sound().tones.len() == 4`；「正在响的音」名字 = `["C3", "E3", "G3", "C5(旋律)"]`（真实八度）；图表系列数 `5..=10`。
- 之后保留原 960 次 advance（16 s）→「未播放」→ 再渲染一帧 → 科目 Physics、`sound().tones` 为空。

### 4. 新增钉死测试 `sound_waves_canvas_click_presses_and_releases_a_key`

通过 `ctx.run_ui` + `RawInput { screen_rect: 1000×700, events }` 驱动真实的 `simulation::show`：

1. 探测帧后取 `LAST_CANVAS_RECT` 得到真实主画布 rect（断言宽 > 200、高 > 150）。
2. 由 Task 2 几何常量计算 C4 键顶中心世界点并投影：
   - C4 为键下标 12、白键序号 7：`x0 = -60.3 + 7×5.75 = -20.05`，`x1 = -14.45`，中心 `x = -17.25`；`y = 15`（0..30 正中，且 x=-17.25 在 C♯4 盒体 `[-16.425, -13.025]` 之外，不会先撞黑键）；静止顶面 `z = 1.2`。
   - `session.view.camera.project(Vec3::new(-17.25, 15.0, 1.2), canvas_rect)` → `pos`，断言 `canvas_rect.contains(pos)`。
3. 先发 `Event::PointerMoved(pos)` 帧，再发 `Event::PointerButton { pos, Primary, pressed: true }` 帧；断言：
   - 读数「正在响的音」== `"C4"`（含 C4），「频率」含 `"262"`；
   - 图表标题 == `"驻波 (Standing Wave)"`（按住高亮/驻波切换）；
   - `sound()` 恰 1 个音，频率 `≈ 261.63 Hz`（`< 0.01`），增益 `0.3`。
4. 发 `pressed: false` 帧 + 一帧空事件；断言读数「正在响的音」== `"—"`、`sound()` 无音、图表恢复 `"声波波形 (Waveform)"`。
5. 黑键 C♯4（键下标 13）：`x = -60.3 + 8×5.75 − 0.075 − 0.35 = -14.725`，`y = 21`（12..30 正中），`z = 2.6`；同样投影、移动、按下 → 读数 `"C♯4"`、频率 `≈ 277.18 Hz`；松开后静音。
6. 拖出画布回归（落实复审提醒，加在同一钉死测试内）：按住 C4 后把指针移到 `canvas_rect.min.x - 40`（画布外）：
   - 拖出帧后仍只有 1 个音且频率 `≈ 261.63 Hz`（`Drag` 被跳过，未用回退射线误切到中央 F4）；
   - 在画布外松开 → `sound()` 静音、读数 `"—"`（`Release` 用回退射线送达，没有卡音）。

## 画布 rect / 点击坐标的获取方式

- 画布 rect 不对外暴露，也不便从窗口布局估算（顶栏高度依赖文本），因此在 `simulation.rs` 内用 `#[cfg(test)] thread_local! LAST_CANVAS_RECT` 在 `show` 中记录实际 `canvas_rect`；测试探测一帧后读取。
- 点击坐标用默认相机（`yaw 0 / pitch 0.85 / distance 230 / target (0,15,0)`）的 `Camera3D::project` 把任务简报/ Task 2 报告给出的 C4（及 C♯4）键顶中心世界点投到同一 `canvas_rect`，再以该 `Pos2` 作为 egui 指针事件坐标。

## RED → GREEN 证据

1. **改动前基线**（对 Task 2 新声学运行现有测试）：
   ```
   cargo test -p sci-app sound_waves
   running 1 test
   test simulation::tests::sound_waves_screen_renders_headlessly_through_song ... FAILED
   panicked at crates/sci-app/src/simulation.rs:1056:9:
   assertion failed: session.view.camera.pitch.abs() < 1e-6
   test result: FAILED. 0 passed; 1 failed; 0 ignored
   ```
2. **测试更新 + rect 记录完成、接线尚未实现**（先写测试）：
   ```
   cargo test -p sci-app sound_waves
   running 2 tests
   test simulation::tests::sound_waves_canvas_click_presses_and_releases_a_key ... FAILED
   test simulation::tests::sound_waves_screen_renders_headlessly_through_song ... ok
   panicked at crates/sci-app/src/simulation.rs:1267:9:
   assertion `left == right` failed: 画布上按下 C4 琴键后「正在响的音」应含 C4
     left: "—"
    right: "C4"
   test result: FAILED. 1 passed; 1 failed
   ```
   点击测试非空转：未接线时点击不会发声。
3. **接线 + 拖出画布回归补齐后**：
   ```
   cargo test -p sci-app sound_waves
   running 2 tests
   test simulation::tests::sound_waves_screen_renders_headlessly_through_song ... ok
   test simulation::tests::sound_waves_canvas_click_presses_and_releases_a_key ... ok
   test result: ok. 2 passed; 0 failed; 0 ignored; 38 filtered out
   ```

## 测试计数

- `sci-app`：40 passed, 0 failed（原 39 个 + 新增 1 个钉死测试）。
- `sci-core`：17 passed；`sci-sims`：325 passed；`sci-viz`：56 passed；doc-tests 0。
- 工作区 `--no-fail-fast` 合计 438 passed, 0 failed。

## 验证输出

- `cargo fmt -p sci-app -- --check` → 通过（`SCI_APP_FMT_OK`）。
- `cargo fmt --all -- --check` → **未全绿**：仅 `crates/sci-sims/src/flow/bodies.rs` 有多处格式 diff（并发 flow T5 改动，非本任务文件，未去格式化）。
- `cargo clippy -p sci-app --all-targets -- -D warnings` → 通过（`Finished dev profile`，无 warning）。
- `cargo clippy --workspace --all-targets -- -D warnings` → **未全绿**：`crates/sci-sims/src/flow/bodies.rs:1420` 的 `expect("nacelle exhaust cap")` 触发 `clippy::expect_used`（并发 flow T5 文件，未改）。
- `cargo test -p sci-app sound_waves` → 2 passed, 0 failed。
- `cargo test -p sci-app` → 40 passed, 0 failed（1.16 s）。
- `cargo test --workspace`：首次运行时并发 flow 代码尚未稳定，sci-sims 有 3 个 flow 测试失败（`airliner_uses_airfoil_wings_and_nacelles`、`van_has_glass_wheels_and_loft_body`、`body_outline_lines_are_thin`）；随后并发 agent 修复后重跑 `cargo test --workspace --no-fail-fast` → 全部通过：
  ```
  sci-app:  40 passed; 0 failed
  sci-core: 17 passed; 0 failed
  sci-sims: 325 passed; 0 failed
  sci-viz:  56 passed; 0 failed
  ```

## 偏差与决定

1. **release 后读数立即清空**：声学 `output()` 的「正在响的音」用 `active_tones()`（`stop.is_none()`），松开即清空；释放尾只体现在波形与 `sounding_tones()`。因此测试在 release 帧后即可断言 `"—"` 与 `sound()` 空（按 brief 仍多加了一帧空事件）。
2. **额外覆盖拖出画布**：在钉死测试内追加「按住 C4 → 拖到画布外（x = canvas_rect.min.x − 40）→ 松开」段落，同时锁定「Drag 跳过、Release 用回退射线送达」的复审要求；这是 brief 之外的小幅增强，未新增测试函数。
3. **画布 rect 用测试专用 thread_local 记录**：brief 允许在拿不到 rect 时记录或暴露小型 `#[cfg(test)]` helper；只改 `simulation.rs`，生产构建无影响。
4. **坐标硬编码依据 Task 2 几何常量**（C4：白键序号 7、中心 (-17.25, 15)、顶面 1.2；C♯4：(-14.725, 21)、顶面 2.6），未读取 `sci-sims::acoustics` 的私有常量，保持 sci-app 对模拟内部零依赖。
5. 本工作区不是 git 仓库：无 commit；未改 `progress.md`。
