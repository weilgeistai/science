# Task 3 报告：sci-app 音频引擎（rodio + `SynthCore`）

**状态：DONE**

## 实现内容

### 1. `crates/sci-app/src/audio.rs`（新建）

**纯逻辑层 `SynthCore`**（不碰任何设备，可无头单测）：

- 常量按 brief 钉死：`ATTACK_SECS = 0.015`、`RELEASE_SECS = 0.025`、`MASTER_GAIN = 0.6`、`MAX_TONES = 32`。
- `Oscillator { frequency: f64, gain: f32, target: f32, phase: f64 }`。
- `set_targets(&mut self, tones: &[Tone])`：
  - 清洗：`frequency.is_finite() && frequency > 0.0 && gain.is_finite() && gain > 0.0`，gain 钳到 `0.0..=1.0`，最多取前 `MAX_TONES` 个。
  - 按频率（`frequency == tone.frequency`）为每个请求的 tone 认领一个振荡器，保留跨帧相位；未认领的振荡器 `target = 0.0`（淡出）；新频率以 `gain = 0.0, phase = 0.0` 插入。
  - 同频率的多个 tone 各占一个振荡器（因此同相叠加，符合 brief 的「tanh(0.6*0.6)」预期）。
- `next_sample(&mut self) -> f32`：按采样向 `target` 线性逼近（上升速率 `1/(ATTACK_SECS*sr)`，下降速率 `1/(RELEASE_SECS*sr)`，`target <= gain` 时用下降速率）；移除 `target == 0.0 && gain <= 1e-6` 的振荡器；相位 `phase += TAU * f / sample_rate`，超过 `TAU` 时 `-= TAU`；输出 `((Σ gain * phase.sin() as f32) * MASTER_GAIN).tanh()`。
- `is_silent(&self) -> bool`：振荡器表为空。

**设备层 `AudioEngine`**：

- `start() -> Option<AudioEngine>`：`rodio::DeviceSinkBuilder::open_default_sink().ok()?` → `MixerDeviceSink`，`sink.log_on_drop(false)`，`sample_rate = sink.config().sample_rate()`（`NonZero<u32>`），`Arc<Mutex<SynthCore>>` 以 `f64::from(sample_rate.get())` 构造，`sink.mixer().add(SynthSource { core, sample_rate })`。设备不可用时返回 `None`（静默降级，不影响 app 运行）。
- `SynthSource` 实现 `Iterator<Item = f32>`（`next()` 锁 core 调 `next_sample()`；锁毒化时返回 `Some(0.0)` 而非终止流）与 `rodio::Source`：`current_span_len() -> None`、`channels() -> NonZero::<u16>::MIN`（即 `ChannelCount::MIN`）、`sample_rate() -> sample_rate`、`total_duration() -> None`。`Send + 'static` 自动满足（`Arc<Mutex<SynthCore>>`）。
- 结构 `{ _sink: MixerDeviceSink, core: Arc<Mutex<SynthCore>> }`，Drop 自动停。
- `set_tones(&self, tones: &[Tone])` / `silence(&self)`（`silence()` 即 `set_tones(&[])`）。

### 2. `crates/sci-app/src/app.rs`

- `ScienceApp` 新增字段 `audio: Option<AudioEngine>`，`new()` 里为 `None`。
- `ui()` 解构加上 `audio`。
- `Screen::Simulation(session)` 分支在 `simulation::show` 之后：`if let Some(state) = session.runner.sim().sound()` → `audio` 为 `None` 时 `AudioEngine::start()` → `engine.set_tones(&state.tones)`；否则（`sound()` 返回 `None`）`engine.silence()`。
- 切屏（`if let Some(next) = transition`）时先 `engine.silence()` 再 `*screen = next`。
- `use crate::audio::AudioEngine;`。

### 3. `crates/sci-app/src/main.rs`

- 新增 `mod audio;`。

### 4. `crates/sci-app/Cargo.toml`

- 新增唯一依赖：`rodio = { version = "0.23", default-features = false, features = ["playback"] }`。

## TDD 证据

### RED

先只写 5 个 pinned 测试（`SynthCore` 未实现），执行：

```
$ cargo test -p sci-app audio
error[E0432]: unresolved import `crate::audio::AudioEngine`
error[E0433]: cannot find type `SynthCore` in this scope
error[E0433]: cannot find type `SynthCore` in this scope
error[E0433]: cannot find type `SynthCore` in this scope
error[E0433]: cannot find type `SynthCore` in this scope
error[E0433]: cannot find type `SynthCore` in this scope
error: could not compile `sci-app` (bin "sci-app" test) due to 6 previous errors; 5 warnings emitted
```

（RED 运行期间并发 agent 正在改 `crates/sci-sims/src/reaction/mod.rs`，中间有一次因对方文件处于半编辑状态而报的语法错误，等对方完成重跑即为上面的预期 RED。）

### GREEN

```
$ cargo fmt --all -- --check        # 通过，无输出
$ cargo clippy -p sci-app --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.25s   # 无警告

$ cargo test -p sci-app audio
running 5 tests
test audio::tests::synth_ignores_invalid_tones ... ok
test audio::tests::synth_starts_silent ... ok
test audio::tests::synth_fades_out_to_silence ... ok
test audio::tests::synth_fades_in_to_requested_gain_and_stays_bounded ... ok
test audio::tests::synth_sums_two_tones_without_overflow ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 23 filtered out; finished in 0.00s

$ cargo test -p sci-app
test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.71s
```

原有 23 个测试全部仍然通过（现为 28 = 23 原有 + 5 新增）。

### 额外设备验证（临时，已移除）

临时加了一个 `AudioEngine::start()` 的测试在本机确认默认输出设备可打开：

```
test audio::device_check::device_opens ... ok
engine: true
```

验证后已删除该临时测试（brief 要求无头测试不得初始化音频引擎）。

## 文件改动

- `crates/sci-app/src/audio.rs`（新建，325 行）
- `crates/sci-app/src/app.rs`（新增 `audio` 字段 + 接线）
- `crates/sci-app/src/main.rs`（新增 `mod audio;`）
- `crates/sci-app/Cargo.toml`（新增 rodio 依赖）

未触碰 `sci-core`、`sci-viz`、`crates/sci-app/src/simulation.rs`、`.superpowers/` 台账。

## 自检

- **无头隔离**：`AudioEngine` 只存在于 `ScienceApp`（app.rs），`simulation::show` / `SimSession` 签名与内容完全未改；`grep audio crates/sci-app/src/simulation.rs` 无命中。5 个单测只用 `SynthCore::new(48_000.0)`，从不碰设备。
- **lint**：workspace `unsafe_code = "forbid"`、`clippy::all = deny`；`cargo clippy -p sci-app --all-targets -- -D warnings` 干净通过。`main.rs` 的 `cfg_attr(not(test), deny(clippy::unwrap_used, ...))` 覆盖本 crate，非测试代码里无 unwrap/expect/panic/todo/unimplemented（已 grep 确认）。
- **rodio API 对齐**：核对本地 registry 源码 `rodio-0.23.0/src/stream.rs`（`open_default_sink() -> Result<MixerDeviceSink, DeviceSinkError>`、`log_on_drop(&mut self, bool)`、`config() -> &DeviceSinkConfig`、`config().sample_rate() -> SampleRate`）、`src/mixer.rs`（`Mixer::add<T: Source + Send + 'static>`）、`src/source/mod.rs`（`Source` 必需方法：`current_span_len` / `channels` / `sample_rate` / `total_duration`）、`src/common.rs`（`SampleRate = NonZero<u32>`、`ChannelCount = NonZero<u16>`）。brief 中的描述与实际 API 完全一致，无需偏离。
- **cargo 特性**：`default-features = false, features = ["playback"]` 时 `rodio::stream` / `DeviceSinkBuilder` / `MixerDeviceSink` / `Source` 均可用（`playback` 开启 `dep:cpal`）；`dither` 等无关特性未开，编译体积更小。
- **`is_silent` 的 dead_code**：`SynthCore::is_silent` 目前只有测试在用，非测试构建会报 `dead_code` 警告（`-D warnings` 会失败）。已加 `#[cfg_attr(not(test), allow(dead_code))]` 并注明后续声学模拟会用它。

## 关注点 / 备注

1. **`set_targets` 的同频率语义**：brief 原文写「对每个振荡器按频率匹配设 `target = tone.gain`」，若严格按「一个频率对应一个振荡器」实现，pinned 测试 `synth_sums_two_tones_without_overflow`（两个 440 Hz tone 期望峰值 0.345 = tanh(0.6*0.6)）将无法通过。因此实现为「每个 tone 认领一个振荡器，按频率优先复用已有振荡器以保留相位」——同频率多 tone 时会创建多个同频振荡器并同相叠加，符合该 pinned 测试的预期数值。此处是按测试反推的实现选择，与 brief 字面描述略有出入，特此记录。
2. **切屏静音**：`transition` 分支统一 `engine.silence()`，因此离开模拟时声音会淡出而非硬切（`RELEASE_SECS = 25 ms` 淡出）。
3. **并发 agent 影响**：验证期间 `crates/sci-sims/src/reaction/mod.rs` 与 `crates/sci-app/src/simulation.rs` 被另一 agent 并发修改（CO2 气球分子化），中途出现过一次 `co2_balloon_screen_renders_headlessly_through_full_reaction` 失败（相机 target 13.0 vs 13.5），那是对方未完成编辑导致，与本任务无关；对方完成后 `cargo test -p sci-app` 28/28 全绿。
4. **依赖下载**：首次构建需联网拉 rodio 0.23 / cpal 0.18 及其传递依赖（已完成，`Cargo.lock` 已更新）。
5. **未做的部分**：本任务只交付引擎与接线；真正的声学模拟（琴键、波形、歌曲）在 Task 4–8 实现，届时 `Simulation::sound()` 会返回 `Some(SoundState)`，`AudioEngine` 会自动被拉起。
