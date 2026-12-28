### Task 2: sci-viz `ActionBar` 激活态

**Files:**
- Modify: `crates/sci-viz/src/panel.rs`（`ActionBar::show` 签名与激活配色；测试调用点）
- Modify: `crates/sci-app/src/simulation.rs:118` 附近（唯一调用点，先传 `&[]`）

**Interfaces:**
- Consumes: `ActionSpec`（不变）
- Produces（Task 7 依赖）：`ActionBar::show(ui: &mut Ui, actions: &[ActionSpec], active: &[&str]) -> Option<&'static str>` —— id 在 `active` 里的按钮用激活填充色 `egui::Color32::from_rgb(217, 119, 6)`（琥珀色），其余保持 `rgb(37, 99, 235)`；点击语义不变。

- [ ] **Step 1: 改签名 + 配色，更新调用点**

`panel.rs`：
```rust
pub fn show(ui: &mut Ui, actions: &[ActionSpec], active: &[&str]) -> Option<&'static str> {
    let mut clicked = None;
    ui.horizontal_wrapped(|ui| {
        for action in actions {
            let fill = if active.contains(&action.id) {
                egui::Color32::from_rgb(217, 119, 6)
            } else {
                egui::Color32::from_rgb(37, 99, 235)
            };
            let button = egui::Button::new(RichText::new(action.label).size(17.0).strong().color(TITLE_COLOR))
                .min_size(egui::vec2(128.0, 38.0))
                .fill(fill)
                .stroke(egui::Stroke::new(1.2, ACCENT));
            if ui.add(button).on_hover_text(action.description).clicked() {
                clicked = Some(action.id);
            }
        }
    });
    clicked
}
```
`simulation.rs` 的调用改为 `ActionBar::show(ui, &actions, &[])`；`panel.rs` 既有测试 `param_panel_and_readouts_render` 的两处调用补 `, &[]`。

- [ ] **Step 2: 加新测试**（`panel.rs` tests 内）

```rust
#[test]
fn action_bar_renders_active_buttons_headlessly() {
    render(|ui| {
        let actions = [
            ActionSpec { id: "key_c", label: "C (do)", description: "按下 / 松开 C4（261.6 Hz）" },
            ActionSpec { id: "play_song", label: "播放歌曲", description: "播歌" },
        ];
        assert_eq!(ActionBar::show(ui, &actions, &[]), None);
        assert_eq!(ActionBar::show(ui, &actions, &["key_c"]), None);
        assert_eq!(ActionBar::show(ui, &actions, &["key_c", "play_song"]), None);
    });
}
```

- [ ] **Step 3: 验证**

Run:
```bash
cargo fmt --all -- --check && cargo clippy -p sci-viz -p sci-app --all-targets -- -D warnings && cargo test -p sci-viz && cargo test -p sci-app
```
Expected: sci-viz 23 passed（22 原有 + 1 新增）；sci-app 22 passed 编译通过。台账记录。

---

