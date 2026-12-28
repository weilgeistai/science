### Task 1: sci-core 声音输出与动作激活态契约

**Files:**
- Create: `crates/sci-core/src/sound.rs`
- Modify: `crates/sci-core/src/sim.rs`（`Simulation` trait 末尾加两个默认方法；`use crate::sound::SoundState;`）
- Modify: `crates/sci-core/src/lib.rs`（`pub mod sound;`；`pub use sound::{SoundState, Tone};`）
- Modify: `.superpowers/sdd/2026-12-26-sound-waves/progress.md`（新建台账）

**Interfaces:**
- Produces（Task 3/4/7 依赖）：
  - `sci_core::Tone { pub frequency: f64, pub gain: f32 }`（`#[derive(Debug, Clone, Copy, PartialEq)]`）
  - `sci_core::SoundState { pub tones: Vec<Tone> }`（`#[derive(Debug, Clone, PartialEq, Default)]`）
  - `Simulation::sound(&self) -> Option<SoundState>`（默认 `None`）
  - `Simulation::active_actions(&self) -> Vec<&'static str>`（默认 `Vec::new()`）

- [ ] **Step 1: 写失败测试**（`crates/sci-core/src/sound.rs` 的 `#[cfg(test)] mod tests`）

```rust
#[test]
fn tone_and_sound_state_are_plain_data() {
    let tone = Tone { frequency: 440.0, gain: 0.3 };
    assert_eq!(tone, Tone { frequency: 440.0, gain: 0.3 });
    let state = SoundState { tones: vec![tone] };
    assert_eq!(state.tones.len(), 1);
    assert!(SoundState::default().tones.is_empty());
}

#[test]
fn default_sound_and_active_actions_are_inert() {
    use crate::output::SimOutput;
    use crate::params::ParamSet;
    use crate::sim::Simulation;
    use crate::subject::Subject;
    struct Dummy(ParamSet);
    impl Simulation for Dummy {
        fn metadata(&self) -> crate::output::SimMetadata { DUMMY_META }
        fn param_set(&self) -> &ParamSet { &self.0 }
        fn param_set_mut(&mut self) -> &mut ParamSet { &mut self.0 }
        fn reset(&mut self, _seed: u64) {}
        fn step(&mut self, _dt: f64) {}
        fn output(&self) -> SimOutput { SimOutput::default() }
    }
    const DUMMY_META: crate::output::SimMetadata = crate::output::SimMetadata {
        id: "dummy", title: "Dummy", subject: Subject::Physics, branch: "测试",
        tags: &[], summary: "", hint: "", note: "", canvas_hint: "",
    };
    let mut sim = Dummy(ParamSet::new(Vec::new()).unwrap_or_default());
    assert_eq!(sim.sound(), None);
    assert!(sim.active_actions().is_empty());
    assert_eq!(sim.param_set_mut().values().len(), 0);
}
```

- [ ] **Step 2: 跑测试确认失败**

Run: `cargo test -p sci-core sound`
Expected: FAIL（`sound` 模块不存在）。

- [ ] **Step 3: 实现**

`crates/sci-core/src/sound.rs`：`Tone`、`SoundState` 如上定义（带 doc comment：频率 Hz；非有限或 <=0 被音频层忽略；增益线性 0..=1）。
`crates/sci-core/src/sim.rs` 的 `Simulation` trait 加：

```rust
fn sound(&self) -> Option<SoundState> { None }
fn active_actions(&self) -> Vec<&'static str> { Vec::new() }
```

（doc comment 说明：`sound()` 默认 `None` = 不发声；`Some(SoundState{tones: vec![]})` = 有声能力但此刻静音；`active_actions()` 返回当前处于「开」状态的切换按钮 id。）
`lib.rs` 加 `pub mod sound;` 和 `pub use sound::{SoundState, Tone};`（`pub mod` 列表按字母序：`sim` 之后、`subject` 之前）。

- [ ] **Step 4: 验证**

Run:
```bash
cargo fmt --all -- --check && cargo clippy -p sci-core --all-targets -- -D warnings && cargo test -p sci-core
```
Expected: 15 passed（13 原有 + 2 新增）；fmt/clippy 干净。台账记录。

---

