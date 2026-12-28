### Task 7: sci-app 无头整屏测试

**Files:**
- Modify: `crates/sci-app/src/simulation.rs`（文件末尾 tests 内追加，仿 `co2_balloon_screen_renders_headlessly_through_full_reaction`）

**Interfaces:**
- Consumes: catalog 中 `sound_waves`、动作 id（Task 4/6）、`initial_view()`（Task 5）；`show(ui, &mut session, 1.0/60.0)`（函数内只调 `Simulation` 方法，**不**初始化音频——音频引擎在 `ScienceApp`）

- [ ] **Step 1: 写测试**

```rust
#[test]
fn sound_waves_screen_renders_headlessly_through_song() {
    let ctx = egui::Context::default();
    let catalog = sci_sims::catalog();
    let descriptor = catalog
        .iter()
        .find(|d| d.metadata.id == "sound_waves")
        .expect("sound_waves in catalog");
    let mut session = SimSession::new(descriptor);
    assert!(session.view.camera.yaw.abs() < 1e-6);
    assert!(session.view.camera.pitch.abs() < 1e-6);
    assert!((session.view.camera.distance - 72.0).abs() < 1e-3);
    let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
        let back = show(ui, &mut session, 1.0 / 60.0);
        assert!(!back);
    });
    frame_output.textures_delta.clear();
    for id in ["key_c", "key_e", "key_g"] {
        session.runner.sim_mut().trigger_action(id).expect("key action");
    }
    for _ in 0..30 {
        session.runner.advance(1.0 / 60.0);
    }
    let output = session.runner.sim().output();
    assert!(
        output
            .readouts
            .iter()
            .any(|r| r.label.contains("和弦") && r.value.contains("C 大三和弦")),
        "按 C E G 应显示 C 大三和弦，读数 {:?}",
        output.readouts
    );
    assert!(session.runner.sim().active_actions().contains(&"key_c"));
    session
        .runner
        .sim_mut()
        .trigger_action("play_song")
        .expect("play_song action");
    for _ in 0..60 {
        session.runner.advance(1.0 / 60.0);
    }
    let output = session.runner.sim().output();
    let progress = output
        .readouts
        .iter()
        .find(|r| r.label.contains("播放歌曲"))
        .expect("song readout");
    assert!(progress.value.contains("/ 15.0 s"), "播放进度 {}", progress.value);
    let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
        let back = show(ui, &mut session, 1.0 / 60.0);
        assert!(!back);
    });
    frame_output.textures_delta.clear();
    for _ in 0..960 {
        session.runner.advance(1.0 / 60.0);
    }
    let output = session.runner.sim().output();
    let progress = output
        .readouts
        .iter()
        .find(|r| r.label.contains("播放歌曲"))
        .expect("song readout");
    assert!(progress.value.contains("未播放"), "歌曲应已播完：{}", progress.value);
    let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
        let back = show(ui, &mut session, 1.0 / 60.0);
        assert!(!back);
    });
    frame_output.textures_delta.clear();
    assert_eq!(session.runner.sim().metadata().subject, sci_core::Subject::Physics);
}
```

- [ ] **Step 2: 验证**

Run:
```bash
cargo fmt --all -- --check && cargo clippy -p sci-app --all-targets -- -D warnings && cargo test -p sci-app sound_waves
```
Expected: 1 passed。台账记录。

---

