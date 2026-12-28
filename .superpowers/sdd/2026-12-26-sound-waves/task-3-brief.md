### Task 3: sci-app 音频引擎（rodio + `SynthCore`）

**Files:**
- Modify: `crates/sci-app/Cargo.toml`（`[dependencies]` 加 `rodio = { version = "0.23", default-features = false, features = ["playback"] }`）
- Create: `crates/sci-app/src/audio.rs`
- Modify: `crates/sci-app/src/main.rs`（`mod audio;`）
- Modify: `crates/sci-app/src/app.rs`（`ScienceApp` 加 `audio: Option<AudioEngine>` 字段并接线）

**Interfaces:**
- Consumes: `sci_core::{Tone, SoundState}`；`Simulation::sound()`（Task 1）
- Produces（Task 7/8 验证依赖）：`pub(crate) struct SynthCore`（`new(sample_rate: f64) -> Self`、`set_targets(&mut self, tones: &[Tone])`、`next_sample(&mut self) -> f32`、`is_silent(&self) -> bool`）；`pub(crate) struct AudioEngine`（`start() -> Option<AudioEngine>`、`set_tones(&self, tones: &[Tone])`、`silence(&self)`）。

**常量（钉死）**：`ATTACK_SECS: f64 = 0.015`、`RELEASE_SECS: f64 = 0.025`、`MASTER_GAIN: f32 = 0.6`、`MAX_TONES: usize = 32`。

**`SynthCore` 行为**：
- `Oscillator { frequency: f64, gain: f32, target: f32, phase: f64 }`；`set_targets` 先过滤/清洗：`frequency.is_finite() && frequency > 0.0 && gain.is_finite() && gain > 0.0`，gain 钳到 `0.0..=1.0`，最多取前 `MAX_TONES` 个；对每个振荡器按频率匹配（`frequency == tone.frequency`）设 `target = tone.gain`，未匹配的设 `target = 0.0`；目标里出现且振荡器表里没有的新频率以 `gain = 0.0, phase = 0.0` 插入。
- `next_sample`：每个振荡器按采样向 `target` 线性逼近（上升速率 `1.0 / (ATTACK_SECS * sample_rate)`，下降速率 `1.0 / (RELEASE_SECS * sample_rate)`；`target <= gain` 时用下降速率）；移除 `target == 0.0 && gain <= 1e-6` 的振荡器；相位推进 `phase += TAU * f / sample_rate`，超过 `TAU` 时 `-= TAU`；输出 `((Σ gain * phase.sin() as f32) * MASTER_GAIN).tanh()`。
- `is_silent`：振荡器表为空。
- `AudioEngine::start`：用 rodio 0.23 实际 API——`rodio::DeviceSinkBuilder::open_default_sink().ok()?` 得 `MixerDeviceSink`，`sink.log_on_drop(false)`，`sample_rate = sink.config().sample_rate()`（`NonZero<u32>`）；`Arc<Mutex<SynthCore>>` 以 `f64::from(sample_rate.get())` 构造；`sink.mixer().add(SynthSource { core: Arc::clone(&core), sample_rate })`（`SynthSource` 实现 `Iterator<Item = f32>`（`next()` 锁 core 调 `next_sample()`，锁毒化返回 0.0）与 `rodio::Source`：`current_span_len() -> None`、`channels() -> NonZero::<u16>::MIN`、`sample_rate() -> sample_rate`、`total_duration() -> None`；`SynthSource: Send + 'static`）。引擎结构 `{ _sink: MixerDeviceSink, core: Arc<Mutex<SynthCore>> }`；Drop 自动停。

- [ ] **Step 1: 加依赖、写 `audio.rs` 与纯逻辑单测**

`audio.rs` 的 `#[cfg(test)] mod tests`（不碰设备，用 `SynthCore::new(48_000.0)`）：

```rust
#[test]
fn synth_starts_silent() {
    let mut core = SynthCore::new(48_000.0);
    assert!(core.is_silent());
    assert_eq!(core.next_sample(), 0.0);
}

#[test]
fn synth_fades_in_to_requested_gain_and_stays_bounded() {
    let mut core = SynthCore::new(48_000.0);
    core.set_targets(&[Tone { frequency: 440.0, gain: 0.3 }]);
    let first = core.next_sample().abs();
    assert!(first < 0.01, "起音应淡入，首样本很小: {first}");
    let mut peak = 0.0_f32;
    for _ in 0..4_800 {
        let s = core.next_sample();
        assert!(s.is_finite() && (-1.0..=1.0).contains(&s));
        peak = peak.max(s.abs());
    }
    assert!((0.16..=0.19).contains(&peak), "tanh(0.6*0.3)≈0.178，实际 {peak}");
    assert!(!core.is_silent());
}

#[test]
fn synth_fades_out_to_silence() {
    let mut core = SynthCore::new(48_000.0);
    core.set_targets(&[Tone { frequency: 440.0, gain: 0.3 }]);
    for _ in 0..2_400 { let _ = core.next_sample(); }
    core.set_targets(&[]);
    for _ in 0..2_400 { let _ = core.next_sample(); }
    assert!(core.is_silent());
    assert_eq!(core.next_sample(), 0.0);
}

#[test]
fn synth_ignores_invalid_tones() {
    let mut core = SynthCore::new(48_000.0);
    core.set_targets(&[
        Tone { frequency: f64::NAN, gain: 0.3 },
        Tone { frequency: -5.0, gain: 0.3 },
        Tone { frequency: 440.0, gain: f32::NAN },
        Tone { frequency: 440.0, gain: 0.0 },
    ]);
    for _ in 0..480 { let _ = core.next_sample(); }
    assert!(core.is_silent());
}

#[test]
fn synth_sums_two_tones_without_overflow() {
    let mut core = SynthCore::new(48_000.0);
    core.set_targets(&[
        Tone { frequency: 440.0, gain: 0.3 },
        Tone { frequency: 440.0, gain: 0.3 },
    ]);
    let mut peak = 0.0_f32;
    for _ in 0..4_800 {
        let s = core.next_sample();
        assert!(s.is_finite() && (-1.0..=1.0).contains(&s));
        peak = peak.max(s.abs());
    }
    // 同相叠加：tanh(0.6 * 0.6) ≈ 0.345
    assert!((0.30..=0.40).contains(&peak), "实际 {peak}");
}
```

- [ ] **Step 2: 接线到 `ScienceApp`**

`app.rs`：`ScienceApp` 加字段 `audio: Option<AudioEngine>`（`new` 里 `None`）。`ui()` 解构加上 `audio`；`Screen::Simulation(session)` 分支里在 `simulation::show` 之后：

```rust
if let Some(state) = session.runner.sim().sound() {
    if audio.is_none() {
        *audio = AudioEngine::start();
    }
    if let Some(engine) = audio.as_ref() {
        engine.set_tones(&state.tones);
    }
} else if let Some(engine) = audio.as_ref() {
    engine.silence();
}
```

`if let Some(next) = transition { ... }` 里在 `*screen = next;` 之前加 `if let Some(engine) = audio.as_ref() { engine.silence(); }`（切屏一律先静音；下一帧若目标仍是发声模拟会重新 `set_tones`）。`use crate::audio::AudioEngine;`。

- [ ] **Step 3: 验证**

Run:
```bash
cargo fmt --all -- --check && cargo clippy -p sci-app --all-targets -- -D warnings && cargo test -p sci-app audio
```
Expected: `audio::tests` 5 passed；首次编译会联网下载 rodio/cpal。若 rodio 0.23 API 细节与上不符（如 `Source` 必有方法），按 `cargo doc -p rodio --no-deps` 或源码 `~/dev/rust/cargo/registry/src/*/rodio-0.23.0/src/` 对齐后记录到台账。台账记录。

---

