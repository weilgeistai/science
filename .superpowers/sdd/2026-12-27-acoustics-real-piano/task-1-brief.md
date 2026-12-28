# ### Task 1: 平台画布指针射线契约（sci-core + sci-viz）

## Global Constraints（本任务同样适用）

- 验证三件套每任务收尾全绿：`cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`。
- 既有声学行为不回退：歌曲时间表 15 s / 自动停止 / `song_origin` 去重 / 重置 / 确定性 / 示波器慢放行波 + 驻波 + 包络慢放 / 音频无设备静默；既有 42 个 acoustics 测试按新键模型改写期望但不得删弱。
- 键盘：MIDI 48（C3）–83（B5）共 36 键 = 21 白键 + 15 黑键；八度 3 个；黑键可弹；频率用既有 `note_frequency(midi)`（A4=440）。
- 交互：主画布主键（左键，无 Shift）按下命中琴键 → 发声并下沉高亮；按住移动到别的键 → 旧键松开、新键按下；松开 → 停声回弹；一次最多一个手动键。侧栏动作只剩 `play_song`（动态标签 播放歌曲/停止播放），无 `key_*`、无 `release_all`、无 `auto`。
- 和弦读数：由全部正在响的音（手动 + 歌曲）的音级集合（mod 12 去重）识别六个三和弦 C(0,4,7) / Dm(2,5,9) / Em(4,7,11) / F(5,9,0) / G(7,11,2) / Am(9,0,4)；集合恰好相等才显示名字，其余「未识别」/「—」。
- 指针契约对其它模拟默认空实现，不改变原有拖拽/旋转/缩放行为。

---

### Task 1: 平台画布指针射线契约（sci-core + sci-viz）

**Files:**
- Modify: `crates/sci-core/src/sim.rs`（`PointerPhase` + `Simulation::scene_pointer`）、`crates/sci-core/src/lib.rs`（re-export `PointerPhase`）
- Modify: `crates/sci-viz/src/camera.rs`（`Camera3D::ray`）、`crates/sci-viz/src/scene_view.rs`（`CanvasPointer` + `SceneInput.pointer` + `show()` 采集）

**Interfaces:**
```rust
// sci-core
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PointerPhase { Press, Drag, Release }
impl Simulation {
    fn scene_pointer(&mut self, _phase: PointerPhase, _ray_origin: Vec3, _ray_dir: Vec3) {}
}
// sci-viz camera
impl Camera3D { pub fn ray(&self, pos: Pos2, rect: Rect) -> Option<(Vec3, Vec3)>; }
// sci-viz scene_view
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CanvasPointer { pub phase: PointerPhase, pub pos: Pos2, pub rect: Rect }
pub struct SceneInput { /* 既有字段 */ pub pointer: Option<CanvasPointer> }
```
- `ray`：`pos` 在 `rect` 内（含边缘）且相机有效/rect 有限非零 → `origin = eye`、`dir = normalize(forward*focal + right*(pos.x−center.x) − up*(pos.y−center.y))`（与 `project` 反演：`x_cam = (pos.x−cx)*depth/focal`）。否则 `None`。
- `show()`：主键（Primary，非 Shift）`pressed` → `Press`、按住且 `dragged_by(Primary)`/primary_down → `Drag`（位置用 `interact_pointer_pos()` 或 `pointer.latest_pos()`）、`released` → `Release`（带松开位置）；右键/中键/Shift 拖拽仍是 orbit，不产生 pointer。使用 egui `ui.input(|i| i.pointer.primary_pressed()/primary_released()/primary_down())` 与 `response.interact_pointer_pos()`/`hover_pos()`；所有既有 SceneInput 字段语义不变。

**测试（钉死）：**
- `camera_ray_is_inverse_of_project`：对默认相机与几个 yaw/pitch，在 800×600 视口取若干屏幕点：ray 命中正前方距 eye 一定深度的点再 project 回来与原屏幕点误差 < 1e-3 px；ray 方向为单位向量、origin == eye（取 basis）。（若直接构造点：取 `ray` 后 `origin + dir*t` 投影回同一点。）
- `camera_ray_rejects_degenerate_input`：rect 零宽/非有限、相机非法 → None。
- `scene_input_reports_primary_pointer_phases`（同模块或 scene_view 测试）：用 egui `Context::run_ui` + 指针事件（PointerMoved + PointerButton pressed/released）驱动 `Scene3DView::show`，断言 Press/Drag/Release 的 phase 与位置出现、Shift/右键拖拽不产生 pointer、orbit/zoom 字段行为不变。

---
