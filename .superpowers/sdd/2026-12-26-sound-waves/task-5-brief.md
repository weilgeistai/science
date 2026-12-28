### Task 5: acoustics 键盘场景与初始视角

**Files:**
- Modify: `crates/sci-sims/src/acoustics/mod.rs`（场景常量、`add_scene`、`initial_view`、4 个测试）

**Interfaces:**
- Consumes: `lit_keys()`、`ToneRecord.key`、`ToneRole`（Task 4）
- Produces: `output().scene` 的 7 个键盘多边形 + 28 条描边线 + 7 个字母标签；`initial_view()` = yaw 0 / pitch 0 / distance 72.0 / target (0,0,12)。

**场景常量（钉死）**：
```rust
const KEY_WIDTH: f32 = 9.0;
const KEY_GAP: f32 = 0.8;
const KEY_HEIGHT: f32 = 24.0;
const KEY_LETTERS: [&str; 7] = ["C", "D", "E", "F", "G", "A", "B"];
const COLOR_KEY_WHITE: Rgba = Rgba::rgb(250, 248, 240);
const COLOR_KEY_ACTIVE: Rgba = Rgba::rgb(59, 130, 246);
const COLOR_KEY_EDGE: Rgba = Rgba::rgb(30, 41, 59);
const COLOR_KEY_TEXT_DARK: Rgba = Rgba::rgb(30, 41, 59);
const COLOR_KEY_TEXT_LIT: Rgba = Rgba::rgb(255, 255, 255);
```
布局：总宽 `7 * KEY_WIDTH + 6 * KEY_GAP = 67.8`，`x_left = -33.9`；键 `i` 的 `x0 = x_left + i as f32 * (KEY_WIDTH + KEY_GAP)`、`x1 = x0 + KEY_WIDTH`，正面在 `y = 0` 平面、`z` 从 `0.0` 到 `KEY_HEIGHT`。
- 每个键一个 `Polygon`（角点顺序：`(x0,0,0) → (x1,0,0) → (x1,0,KEY_HEIGHT) → (x0,0,KEY_HEIGHT)`），颜色 `lit_keys()[i]` ? `COLOR_KEY_ACTIVE` : `COLOR_KEY_WHITE`。
- 描边 `Line`：每键 4 条（底、右、顶、左），颜色 `COLOR_KEY_EDGE`，`width: 0.35`，`dashed: false`。
- 标签 `Label`：`at: Vec3::new((x0 + x1) / 2.0, 0.1, 6.0)`、`text: KEY_LETTERS[i]`、颜色 `lit_keys()[i]` ? `COLOR_KEY_TEXT_LIT` : `COLOR_KEY_TEXT_DARK`、`size: 26.0`。
- `initial_view()`：`Some(CameraPreset { yaw: 0.0, pitch: 0.0, distance: 72.0, target: Vec3::new(0.0, 0.0, 12.0) })`。

- [ ] **Step 1: 写 4 个场景测试**（`acoustics/mod.rs` tests 内）

```rust
#[test]
fn keyboard_scene_draws_seven_keys_with_labels() {
    let sim = PianoWaveSim::new();
    let out = sim.output();
    assert_eq!(out.scene.polygons.len(), 7);
    assert_eq!(out.scene.lines.len(), 28);
    assert_eq!(out.scene.labels.len(), 7);
    let letters: Vec<&str> = out.scene.labels.iter().map(|l| l.text).collect();
    assert_eq!(letters, vec!["C", "D", "E", "F", "G", "A", "B"]);
    for p in &out.scene.polygons {
        assert_eq!(p.color, COLOR_KEY_WHITE);
        assert_eq!(p.corners.len(), 4);
        assert!(p.corners.iter().all(|c| c.is_finite()));
    }
    for l in &out.scene.labels {
        assert_eq!(l.color, COLOR_KEY_TEXT_DARK);
        assert!(l.at.is_finite());
    }
    // 从左到右排开：最左键 x < 最右键 x
    assert!(out.scene.labels[0].at.x < out.scene.labels[6].at.x);
}

#[test]
fn pressed_key_lights_only_that_key() {
    let mut sim = PianoWaveSim::new();
    sim.trigger_action("key_c").unwrap();
    let out = sim.output();
    let lit: Vec<usize> = out.scene.polygons.iter().enumerate()
        .filter(|(_, p)| p.color == COLOR_KEY_ACTIVE).map(|(i, _)| i).collect();
    assert_eq!(lit, vec![0]);
    assert_eq!(out.scene.labels[0].color, COLOR_KEY_TEXT_LIT);
    assert_eq!(out.scene.labels[1].color, COLOR_KEY_TEXT_DARK);
    sim.trigger_action("key_c").unwrap();
    assert!(sim.output().scene.polygons.iter().all(|p| p.color == COLOR_KEY_WHITE));
}

#[test]
fn song_lights_melody_letter_key_and_chord_keys() {
    let mut sim = PianoWaveSim::new();
    sim.trigger_action("play_song").unwrap();
    for _ in 0..14 { sim.step(0.05); } // 0.7 s：旋律 C5（亮 C 键）+ C 和弦 C4 E4 G4
    let out = sim.output();
    let lit: Vec<usize> = out.scene.polygons.iter().enumerate()
        .filter(|(_, p)| p.color == COLOR_KEY_ACTIVE).map(|(i, _)| i).collect();
    assert_eq!(lit, vec![0, 2, 4]);
}

#[test]
fn initial_view_is_front_on_keyboard() {
    let sim = PianoWaveSim::new();
    assert_eq!(sim.initial_view(), Some(CameraPreset {
        yaw: 0.0, pitch: 0.0, distance: 72.0, target: Vec3::new(0.0, 0.0, 12.0),
    }));
}
```

- [ ] **Step 2: 实现 `add_scene` + `initial_view`，`output()` 调用 `add_scene(&mut scene)`**

- [ ] **Step 3: 验证**

Run:
```bash
cargo fmt --all -- --check && cargo clippy -p sci-sims --all-targets -- -D warnings && cargo test -p sci-sims acoustics
```
Expected: 23 passed（19 + 4）。台账记录。

---

