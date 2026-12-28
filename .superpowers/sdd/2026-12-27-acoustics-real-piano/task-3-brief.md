# ### Task 3: sci-app 接线 + 无头点击测试

## Global Constraints（本任务同样适用）

- 验证三件套每任务收尾全绿：`cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`。
- 既有声学行为不回退：歌曲时间表 15 s / 自动停止 / `song_origin` 去重 / 重置 / 确定性 / 示波器慢放行波 + 驻波 + 包络慢放 / 音频无设备静默；既有 42 个 acoustics 测试按新键模型改写期望但不得删弱。
- 键盘：MIDI 48（C3）–83（B5）共 36 键 = 21 白键 + 15 黑键；八度 3 个；黑键可弹；频率用既有 `note_frequency(midi)`（A4=440）。
- 交互：主画布主键（左键，无 Shift）按下命中琴键 → 发声并下沉高亮；按住移动到别的键 → 旧键松开、新键按下；松开 → 停声回弹；一次最多一个手动键。侧栏动作只剩 `play_song`（动态标签 播放歌曲/停止播放），无 `key_*`、无 `release_all`、无 `auto`。
- 和弦读数：由全部正在响的音（手动 + 歌曲）的音级集合（mod 12 去重）识别六个三和弦 C(0,4,7) / Dm(2,5,9) / Em(4,7,11) / F(5,9,0) / G(7,11,2) / Am(9,0,4)；集合恰好相等才显示名字，其余「未识别」/「—」。
- 指针契约对其它模拟默认空实现，不改变原有拖拽/旋转/缩放行为。

---

### Task 3: sci-app 接线 + 无头点击测试

**Files:** Modify `crates/sci-app/src/simulation.rs`

- 在 `Scene3DView::show` 返回后，若 `input.pointer` 为 Some(p)：`if let Some((origin, dir)) = session.view.camera.ray(p.pos, p.rect) { session.runner.sim_mut().scene_pointer(p.phase, origin, dir); }`（注意 borrow 与 session 结构；不干扰 drag/orbit/zoom 既有路径；Inset/其他模拟不受影响）。
- 更新 `sound_waves_screen_renders_headlessly_through_song`：不再有点击侧栏 key 按钮（用 play_song 动作/或直接 `trigger_action("play_song")`），断言新读数/高亮行为，保留 song 时间/进度/自动停止断言。
- 新增 `sound_waves_canvas_click_presses_and_releases_a_key`：构造 headless egui 会话进入 sound_waves；用默认 view 相机 `ray` 的逆运算把某白键中心（如 C4 键顶中心）投影到屏幕坐标，发送 PointerMoved + PointerButton press 事件到该坐标（同 home 点击测试的 egui 事件方式），断言此时 `sim.output()` 的「正在响的音」含 C4 且 `sound()` 有 ~261.6 Hz；发送 release 事件后断言无声/读数清空。事件坐标基于 `Scene3DView` 实际画布 rect（若测试拿不到，可在 show 后由 `session.view.camera` 对 `scene` 里的 C4 键 Polygon 中心投影，用整窗布局估算或暴露 helper；优先用 `egui::Context::run_ui` 中与 app 相同的 `show` 调用）。

---

## 复审提醒（必须落实）

`SceneInput.pointer` 的 Drag/Release 位置可能在画布 rect 之外，`Camera3D::ray` 对 rect 外 pos 返回 None；**绝不能因此丢弃 Release/Drag**（否则按住的琴键会一直响）。规则：若 `camera.ray(pos, rect)` 为 None，用回退射线 `origin = camera.target − forward * camera.distance`、`dir = forward`（`forward` 取 `camera.axes().2`，注意 axes 返回 `(right, up, forward)`），仍调用 `sim.scene_pointer(phase, origin, dir)`；Release 永远要被传递。Drag 每帧都会发，模拟端需幂等。

## Task 2 落地后的补充约束

- 声学模拟只在主键射线命中琴键时按下；`Release` 不看射线一律松开当前手动键；`Drag` 每帧都发、幂等。
- ray 为 None（位置在画布 rect 外）：`Release` 用回退射线 `(origin = target − forward·distance, dir = forward)` 传；`Drag` 直接跳过（不传），避免回退射线误打中键盘中央换音。
- 声学已删 `key_c`…`key_b` 与 `release_all` 动作，只有 `play_song`；`sound_waves_screen_renders_headlessly_through_song` 需据此改写（保留时长/进度/自动停止/读数的原有断言）。
