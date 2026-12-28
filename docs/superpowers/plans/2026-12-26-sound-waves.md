# 琴键与声波（声学） Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 新增第 17 个模拟「琴键与声波 (Piano & Sound Waves)」：七个开关琴键 C D E F G A B 发出纯正弦音并画示波器波形，多键同按成和弦（波形叠加），「播放歌曲」按谱弹《We Wish You a Merry Christmas》主旋律 + 和弦伴奏并同步点亮键盘；同时给平台加一个通用声音输出层（rodio 合成，无设备静默降级）。

**Architecture:** `sci-core` 新增 `Tone`/`SoundState` 与 `Simulation::sound()` / `Simulation::active_actions()` 两个带默认实现的方法；`sci-viz` 的 `ActionBar` 支持按 id 显示激活态；`sci-app` 新增 `audio.rs`（`SynthCore` 纯逻辑 + rodio `AudioEngine`，由 `ScienceApp` 持有，headless 测试不触发）；`sci-sims/src/acoustics/mod.rs` 实现模型、歌曲时间表、波形/读数/键盘场景与单元测试；登记进 `catalog()`、更新 `home.rs` 分组测试、`simulation.rs` 无头整屏测试、README。

**Tech Stack:** Rust (edition 2024)、sci-core 契约、egui 既有绘图原语、新增 `rodio 0.23`（仅 `playback` feature，带 cpal，用于 sci-app 的连续正弦合成）。

**Spec:** `docs/superpowers/specs/2026-12-26-sound-waves-design.md`

## Global Constraints

- `science/` 不是 git 仓库：不做 commit；每个任务验证
  `cargo fmt --all -- --check && cargo clippy -p <crate> --all-targets -- -D warnings && cargo test -p <crate> <filter>`，
  Task 6/7/8 用全量 `cargo test --workspace`。台账写在 `.superpowers/sdd/2026-12-26-sound-waves/progress.md`
  （Task 1 创建），task-done 记「文件 + 测试命令 + 结果」；台账目录不删。
- workspace lints：`unsafe_code = "forbid"`、`clippy::all = deny`、库/非测试代码禁 `unwrap/expect/panic/todo/unimplemented`。
- 除 `sci-app` 新增 `rodio = { version = "0.23", default-features = false, features = ["playback"] }` 外不新增依赖
  （首次编译需联网拉取 rodio/cpal 依赖）。
- 确定性：同 seed 同步进同结果；`step` 先 `if !dt.is_finite() || dt <= 0.0 { return; }` **再** `let dt = dt.min(0.05);`。
- 面向孩子的文字「中文术语 (English term)」，不用半角双引号；代码标识符/doc comment 英文。
- `AudioEngine` 只由 `ScienceApp`（`app.rs`）持有和初始化；`simulation::show` 与 `SimSession` 不得碰音频。
- 既有模拟的 `actions()`/`output()` 零行为改动；`ActionSpec` 结构不改。

## Review Focus

1. **无音频设备 / 引擎初始化失败**（CI、无声卡机器）→ 模拟照常显示与推进、不 panic、不报错；引擎返回 `None` 即静默 →
   Task 3 `AudioEngine::start` 返回 `Option` + `SynthCore` 无设备单测；Task 7 无头整屏测试不初始化音频。
2. **歌曲播放中叠加手动键（跟着弹）** 最坏 0.30×3 + 0.75 = 1.65 超过图表 ±1.0 → 波形值有限且 ≤ Σ增益、不产生 NaN/panic
   （图表裁剪由 `ChartView` 负责）→ Task 4 `manual_key_can_overlay_song_and_peaks_stay_finite`。
3. **歌曲中途停止 / 播完 / 重置** 时仍在释放段的音 → `sound()` 只返回未停止的音（淡出尾巴只在波形窗口里）、按钮文案恢复
   「播放歌曲」、`active_actions` 清空 → Task 4 `stopping_song_midway_returns_to_idle`、`song_plays_through_and_stops_after_15_seconds`、
   `reset_clears_everything`。
4. **快速连点与重复动作**（按下-松开-按下、重复「全部松开」/空闲时点「播放歌曲」停在空闲态）→ 不产生重复或悬挂的 ToneRecord、
   状态与读数一致 → Task 4 `pressing_a_key_toggles_held_tone`、`release_all_releases_keys_but_keeps_song`。
5. **非有限/极端 dt 与长时间运行**（歌曲播完后继续跑很久）→ 非有限 dt 整步忽略（time 不前进）；tone_log 有界；
   波形始终有限 → Task 4 `non_finite_or_zero_dt_is_ignored`、`long_run_after_song_stays_stable`。

---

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

### Task 4: acoustics 模块——模型、歌曲时间表、动作、声音、波形与读数（无 3D 键盘）

**Files:**
- Create: `crates/sci-sims/src/acoustics/mod.rs`
- Modify: `crates/sci-sims/src/lib.rs`（`pub mod acoustics;`，按字母序放最前、`biology` 之前）
- Modify: `crates/sci-app/src/simulation.rs`（`ActionBar::show` 调用改为传激活 id：侧栏闭包前取 `let active_ids = runner.sim().active_actions();`，调用 `ActionBar::show(ui, &actions, &active_ids)`；Task 2 临时传的 `&[]` 换掉）

**Interfaces:**
- Consumes: `sci_core::{ActionSpec, Chart, Readout, Rgba, Scene3D, Series, SimError, SimMetadata, SimOutput, ParamSet, Simulation, SoundState, Tone}`；`crate::SimDescriptor`；Task 2 的 `ActionBar::show(ui, actions, active)`
- Produces（Task 5/6/7 依赖）：
  - `pub(crate) const METADATA: SimMetadata`（文案钉死见下）
  - `pub struct PianoWaveSim` + `pub fn new() -> Self` + `impl Default`
  - `pub fn descriptor() -> SimDescriptor`
  - `pub(crate) const BEAT_SECONDS: f64 = 0.6;`、`pub(crate) struct SongEvent { midi: u8, start_beats: f64, dur_beats: f64, role: ToneRole }`、`MELODY_EVENTS: [SongEvent; 30]`、`CHORD_DEFS: [ChordDef; 10]`（Task 5 的测试用）
  - 字段（Task 5 场景按这些画）：`time: f64`、`key_on: [Option<f64>; 7]`、`song: Option<f64>`、`tone_log: Vec<ToneRecord>`、`actions: Vec<ActionSpec>`、`params: ParamSet`
  - Task 5 预留：`fn lit_keys(&self) -> [bool; 7]`、`fn add_scene(&self, scene: &mut Scene3D)`（Task 4 里 `output()` 让 scene 为空 `Scene3D::default()`，不声明场景常量）

**METADATA（钉死）：**

```rust
pub(crate) const METADATA: SimMetadata = SimMetadata {
    id: "sound_waves",
    title: "琴键与声波 (Piano & Sound Waves)",
    subject: Subject::Physics,
    branch: "声学 (Acoustics)",
    tags: &["声波 (sound wave)", "频率 (frequency)", "和弦 (chord)"],
    summary: "按一按 C D E F G A B 七个琴键：每个键发出一个固定音高 (pitch) 的纯音 (pure tone)，底部示波器同步画出它的声波波形 (waveform)。同时按下几个键就是和弦 (chord)，看看几条正弦波怎样叠加；再点「播放歌曲」，一边听《We Wish You a Merry Christmas》的旋律和和弦伴奏，一边看波形流动。",
    hint: "点侧栏的琴键按钮 C (do) … B (si)：点一下按下（按钮和琴键一起亮起来，同时发声），再点一下松开。同时按下三个键（比如 C、E、G）就会叠成和弦 (chord)，底部的波形是几个正弦波相加后的总波形！按「播放歌曲」听《We Wish You a Merry Christmas》的主旋律 + 和弦伴奏，键盘上的琴键会跟着亮；「全部松开」松开手动按下的键。",
    note: "小知识：声音是物体振动产生的波。音高 (pitch) 由频率 (frequency) 决定——C4 约 261.6 Hz、A4 = 440 Hz（每高一个八度频率翻倍）；空气中声速约 340 m/s，波长 λ = 340 ÷ f：频率越高，波长越短（所以高音的音符在音阶里「挤得越近」）。几个音同时响时，波形就是它们的正弦波相加（叠加原理）——这就是和弦 (chord) 的波形看起来更复杂的原因。歌曲《We Wish You a Merry Christmas》的旋律用到了高八度的 C5–F5，比这排 C4–B4 的琴键高：播放时用真实音高，琴键上同名的键会亮。教学简化：真实钢琴的每个音还带有许多泛音 (overtones)，听起来更饱满；这里一律用纯正弦 (pure sine) 示意。",
    canvas_hint: "Shift/右键拖拽旋转视角 · 滚轮缩放 · 双击复位",
};
```

**常量（钉死）：**

```rust
const ACTION_KEY_IDS: [&str; 7] = ["key_c", "key_d", "key_e", "key_f", "key_g", "key_a", "key_b"];
const ACTION_PLAY_SONG: &str = "play_song";
const ACTION_RELEASE_ALL: &str = "release_all";
const LABEL_PLAY: &str = "播放歌曲";
const LABEL_STOP: &str = "停止播放";
const KEY_NAMES: [&str; 7] = ["C4", "D4", "E4", "F4", "G4", "A4", "B4"];
const KEY_LABELS: [&str; 7] = ["C (do)", "D (re)", "E (mi)", "F (fa)", "G (sol)", "A (la)", "B (si)"];
const KEY_MIDIS: [u8; 7] = [60, 62, 64, 65, 67, 69, 71];
const KEY_DESCRIPTIONS: [&str; 7] = [
    "按下 / 松开 C4（261.6 Hz）", "按下 / 松开 D4（293.7 Hz）", "按下 / 松开 E4（329.6 Hz）",
    "按下 / 松开 F4（349.2 Hz）", "按下 / 松开 G4（392.0 Hz）", "按下 / 松开 A4（440.0 Hz）",
    "按下 / 松开 B4（493.9 Hz）",
];
const PLAY_DESCRIPTION: &str = "按谱子播放《We Wish You a Merry Christmas》：主旋律 + 和弦伴奏（再点一次停止）";
const RELEASE_DESCRIPTION: &str = "松开所有手动按下的琴键（正在播放的歌曲不停）";
const BEAT_SECONDS: f64 = 0.6;
const SONG_BEATS: f64 = 25.0;
const SONG_SECONDS: f64 = SONG_BEATS * BEAT_SECONDS; // 15.0
const NOTE_GAP: f64 = 0.06;
const MIN_GATE: f64 = 0.1;
const ATTACK_SECS: f64 = 0.015;
const RELEASE_SECS: f64 = 0.025;
const KEY_GAIN: f64 = 0.30;
const MELODY_GAIN: f64 = 0.30;
const CHORD_GAIN: f64 = 0.15;
const WAVE_WINDOW: f64 = 0.030;
const WAVE_POINTS: usize = 181;
const COLOR_TOTAL: Rgba = Rgba::rgb(56, 189, 248);
const COLOR_COMPONENTS: [Rgba; 4] = [
    Rgba::rgb(251, 191, 36), Rgba::rgb(167, 243, 208),
    Rgba::rgb(244, 114, 182), Rgba::rgb(196, 181, 253),
];
const COLOR_SILENCE: Rgba = Rgba::rgb(148, 163, 184);
```

**类型（钉死）：**

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ToneRole { Key, Melody, Chord }

#[derive(Debug, Clone, Copy)]
pub(crate) struct SongEvent { pub(crate) midi: u8, pub(crate) start_beats: f64, pub(crate) dur_beats: f64, pub(crate) role: ToneRole }

#[derive(Debug, Clone, Copy)]
pub(crate) struct ChordDef {
    pub(crate) name: &'static str,       // "C" / "Dm" / "Em" / "F" / "G" / "Am"
    pub(crate) label: &'static str,      // 见下表
    pub(crate) midis: [u8; 3],
    pub(crate) start_beats: f64,
    pub(crate) dur_beats: f64,
}

#[derive(Debug, Clone, Copy)]
struct ToneRecord {
    frequency: f64, gain: f64, name: &'static str,
    key: usize,             // 0..7：画布键盘上要点亮的键（按音高字母映射）
    role: ToneRole, start: f64, stop: Option<f64>,
}
```

辅助函数：`fn note_frequency(midi: u8) -> f64 { 440.0 * 2.0_f64.powf((f64::from(midi) - 69.0) / 12.0) }`；
`fn note_name(midi: u8) -> &'static str`（60 C4, 62 D4, 64 E4, 65 F4, 67 G4, 69 A4, 71 B4, 72 C5, 74 D5, 76 E5, 77 F5, 其它 "?"）；
`fn key_index_for_midi(midi: u8) -> usize { match midi % 12 { 0 => 0, 2 => 1, 4 => 2, 5 => 3, 7 => 4, 9 => 5, _ => 6 } }`；
`fn gate_len(dur_beats: f64) -> f64 { (dur_beats * BEAT_SECONDS - NOTE_GAP).max(MIN_GATE) }`。

**旋律表 `MELODY_EVENTS: [SongEvent; 30]`（顺序、值钉死；role 全为 `ToneRole::Melody`）**——按 `(midi, start_beats, dur_beats)`：

```
(67,0,1)
(72,1,1) (72,2,0.5) (74,2.5,0.5) (72,3,0.5) (71,3.5,0.5)
(69,4,1) (69,5,1) (69,6,1)
(74,7,1) (74,8,0.5) (76,8.5,0.5) (74,9,0.5) (72,9.5,0.5)
(71,10,1) (67,11,1) (67,12,1)
(76,13,1) (76,14,0.5) (77,14.5,0.5) (76,15,0.5) (74,15.5,0.5)
(72,16,1) (69,17,1) (67,18,0.5) (67,18.5,0.5)
(69,19,1) (74,20,1) (71,21,1)
(72,22,3)
```

**和弦表 `CHORD_DEFS: [ChordDef; 10]`（钉死）：**

| label | midis | start | dur |
|---|---|---|---|
| "C 大三和弦 (C major)" | [60,64,67] | 0 | 1 |
| "C 大三和弦 (C major)" | [60,64,67] | 1 | 3 |
| "F 大三和弦 (F major)" | [60,65,69] | 4 | 3 |
| "D 小三和弦 (D minor)" | [62,65,69] | 7 | 3 |
| "G 大三和弦 (G major)" | [62,67,71] | 10 | 3 |
| "E 小三和弦 (E minor)" | [64,67,71] | 13 | 3 |
| "A 小三和弦 (A minor)" | [60,64,69] | 16 | 3 |
| "D 小三和弦 (D minor)" | [62,65,69] | 19 | 2 |
| "G 大三和弦 (G major)" | [62,67,71] | 21 | 1 |
| "C 大三和弦 (C major)" | [60,64,67] | 22 | 3 |

（`name` 列依次为 C, C, F, Dm, G, Em, Am, Dm, G, C。）手动三和弦识别用键下标集合（恰好 3 个键按下）：`[0,2,4]`→C major label、`[1,3,5]`→D minor、`[2,4,6]`→E minor、`[0,3,5]`→F major、`[1,4,6]`→G major、`[0,2,5]`→A minor，与上表 label 同字面量；否则 `None`。

**方法（钉死）：**
- `PianoWaveSim::new()`：`params = ParamSet::new(Vec::new()).unwrap_or_default()`；`actions` = 7 个琴键按钮（id `ACTION_KEY_IDS[i]`、label `KEY_LABELS[i]`、description `KEY_DESCRIPTIONS[i]`）+ `ActionSpec { id: ACTION_PLAY_SONG, label: LABEL_PLAY, description: PLAY_DESCRIPTION }`（下标 7）+ `ActionSpec { id: ACTION_RELEASE_ALL, label: "全部松开", description: RELEASE_DESCRIPTION }`（下标 8）。
- `trigger_action(id)`：
  - 琴键：找 `ACTION_KEY_IDS` 下标 `i`；若 `key_on[i].take()` 为 `Some(_)` → 把所有 `role == Key && key == i && stop.is_none()` 的记录 `stop = Some(time)`；否则 `key_on[i] = Some(time)` 并 push `ToneRecord { frequency: note_frequency(KEY_MIDIS[i]), gain: KEY_GAIN, name: KEY_NAMES[i], key: i, role: Key, start: time, stop: None }`。返回 `Ok(())`。
  - `play_song`：若 `song.is_some()` → `stop_song(time)`（所有 `role != Key` 且 `stop.is_none()` 的记录 `stop = Some(time)`；`song = None`；`actions[7].label = LABEL_PLAY`）；否则 `release_keys(time)`、`song = Some(0.0)`、`actions[7].label = LABEL_STOP`。返回 `Ok(())`。
  - `release_all`：`release_keys(time)`（每个 `key_on[i].take()` 为 Some 的键，停掉其未停的 Key 记录于 `time`）。返回 `Ok(())`。
  - 其它：`Err(SimError::UnknownAction(id.to_owned()))`。
- `step(dt)`：守卫（Global Constraints）→ `dt = dt.min(0.05)`；`time += dt`；若 `song = Some(elapsed)`：`elapsed += dt`，若 `elapsed >= SONG_SECONDS` → `stop_song(time)`，否则 `sync_song(elapsed)`；最后 `prune_log()`。
  - `sync_song(elapsed)`：`origin = time - elapsed`；对每个旋律事件与每个和弦定义的每个 midi 生成一个谱面事件（和弦每音一个 `role: Chord` 记录，gain `CHORD_GAIN`；旋律 gain `MELODY_GAIN`）：`gate_start = origin + start_beats * BEAT_SECONDS`，`gate_end = gate_start + gate_len(dur_beats)`；
    - 若 `time >= gate_start && time < gate_end`：若 `tone_log` 中没有 `(role, start == gate_start, frequency == note_frequency(midi))` 的记录 → push 新记录 `{ start: gate_start, stop: None, name: note_name(midi), key: key_index_for_midi(midi), gain, ... }`；
    - 若 `time >= gate_end`：把匹配的、`stop.is_none()` 的记录 `stop = Some(gate_end)`。
  - `prune_log()`：`tone_log.retain(|r| r.stop.is_none_or(|s| s + RELEASE_SECS + WAVE_WINDOW >= time))`。
- `reset(&mut self, _seed: u64)`：`time = 0.0`、`key_on = [None; 7]`、`song = None`、`tone_log.clear()`、`actions[7].label = LABEL_PLAY`。
- `sound()`：总是 `Some(SoundState { tones })`，`tones` = `tone_log` 中 `stop.is_none() && start <= time` 的记录的 `Tone { frequency, gain: gain as f32 }`。
- `active_actions()`：按下的键（`key_on[i].is_some()` → `ACTION_KEY_IDS[i]`，顺序 C→B）；`song.is_some()` 时再 push `ACTION_PLAY_SONG`。
- `output()`：`scene = Scene3D::default()`（Task 5 填充）；`chart = Some(Chart { title: "声波波形 (Waveform)", x_label: "时间 (ms)", y_label: "振幅", series: wave_series(), reference_lines: vec![], y_range: Some((-1.0, 1.0)) })`；readouts 见下；返回 `SimOutput { scene, inset: None, chart: Some(chart), histogram: None, panels: Vec::new(), readouts }`。
- `impl Simulation for PianoWaveSim`：`metadata()` 返回 `METADATA`；`param_set()` 返回 `&self.params`、`param_set_mut()` 返回 `&mut self.params`；`actions()` 返回 `&self.actions`；`reset` / `step` / `output` / `trigger_action` / `sound` / `active_actions` 如上；`initial_view` 留到 Task 5（Task 4 不覆写，用默认 `None`）。
- `active_tones()`：`tone_log` 中 `stop.is_none() && start <= time` 的记录，按 `frequency.total_cmp` 升序。
- **读数（5 个，标签钉死）**：
  1. `"正在响的音"`：无 → `"—"`；否则按升序以 `" · "` 连接：旋律 `format!("{name}(旋律)")`，其余 `name`。
  2. `"频率"`：无 → `"—"`；否则每个 `format!("{:.0} Hz", r.frequency)` 以 `" / "` 连接。
  3. `"波长 (λ = 340 m/s ÷ f)"`：无 → `"—"`；否则每个 `format!("{:.2} m", 340.0 / r.frequency)` 以 `" / "` 连接。
  4. `"和弦"`：`song.is_some()` → 当前小节 `CHORD_DEFS` 中 `start_beats*BEAT_SECONDS <= elapsed < (start_beats+dur_beats)*BEAT_SECONDS` 的 `label`；否则手动三键识别结果的 label；否则 `"—"`。
  5. `"播放歌曲"`：`Some(e)` → `format!("We Wish You a Merry Christmas · {:.1} / {:.1} s", e, SONG_SECONDS)`；`None` → `"未播放"`。
- **波形 `wave_series() -> Vec<Series>`**：窗口 `t0 = time - WAVE_WINDOW`，第 `i` 点（`0..WAVE_POINTS`）对应 `t = t0 + i * WAVE_WINDOW/(WAVE_POINTS-1)`、x 坐标（毫秒）= `i as f64 * WAVE_WINDOW * 1000.0 / (WAVE_POINTS - 1) as f64`。参与记录 = `tone_log` 中 `start <= time && stop.is_none_or(|s| s + RELEASE_SECS >= t0)`。
  - 单音包络：`t < start` → 0；`age = t - start`；攻击 `age < ATTACK_SECS` → `0.5 * (1.0 - (PI * age / ATTACK_SECS).cos())` 否则 1；释放（若有 `stop`）`left = stop + RELEASE_SECS - t`：`left <= 0` → 0，`left < RELEASE_SECS` → `0.5 * (1.0 - (PI * left / RELEASE_SECS).cos())` 否则 1；值 = `gain * att.min(rel) * (TAU * frequency * age).sin()`。
  - 无记录：1 条 `Series { name: "静音 (silence)", color: COLOR_SILENCE, points: [(x_ms, 0.0); 181] }`。
  - 恰 1 条记录：1 条 `Series { name: format!("{} ({:.1} Hz)", r.name, r.frequency), color: COLOR_TOTAL, points: 值 }`。
  - ≥2 条：第 1 条 `"总波形 (sum)"`（`COLOR_TOTAL`，每点 = 各记录值之和）；随后每条记录一条分量序列，名字：`Melody → format!("{} (旋律)", name)`、`Chord → format!("{} (和弦)", name)`、`Key → name`，颜色 `COLOR_COMPONENTS[idx % 4]`。

- [ ] **Step 1: 写模块骨架 + 全部单测**（`#[cfg(test)] mod tests`，用下面钉死的测试；辅助 `fn press(sim: &mut PianoWaveSim, ids: &[&str])`、`fn readout(sim: &PianoWaveSim, part: &str) -> String`（找不到读出则 `expect`）、`fn wave(sim: &PianoWaveSim) -> &Series`（`output().chart` 太临时 → 先取 `let out = sim.output();`））：

```rust
#[test]
fn key_frequencies_follow_equal_temperament() {
    assert_eq!(note_frequency(69), 440.0);
    assert!((note_frequency(60) - 261.63).abs() < 0.05);
    assert!((note_frequency(77) - 698.46).abs() < 0.05);
}

#[test]
fn pressing_a_key_toggles_held_tone() {
    let mut sim = PianoWaveSim::new();
    sim.step(0.01);
    sim.trigger_action("key_c").unwrap();
    let s = sim.sound().unwrap();
    assert_eq!(s.tones.len(), 1);
    assert!((s.tones[0].frequency - note_frequency(60)).abs() < 1e-9);
    assert!((s.tones[0].gain - 0.3).abs() < 1e-6);
    assert_eq!(sim.active_actions(), vec!["key_c"]);
    sim.trigger_action("key_c").unwrap();
    assert!(sim.sound().unwrap().tones.is_empty());
    assert!(sim.active_actions().is_empty());
}

#[test]
fn chord_readout_recognizes_common_triads() {
    let cases: [(&[&str], &str); 6] = [
        (&["key_c", "key_e", "key_g"], "C 大三和弦 (C major)"),
        (&["key_d", "key_f", "key_a"], "D 小三和弦 (D minor)"),
        (&["key_e", "key_g", "key_b"], "E 小三和弦 (E minor)"),
        (&["key_f", "key_a", "key_c"], "F 大三和弦 (F major)"),
        (&["key_g", "key_b", "key_d"], "G 大三和弦 (G major)"),
        (&["key_a", "key_c", "key_e"], "A 小三和弦 (A minor)"),
    ];
    for (keys, expected) in cases {
        let mut sim = PianoWaveSim::new();
        press(&mut sim, keys);
        assert_eq!(readout(&sim, "和弦"), expected);
    }
    let mut sim = PianoWaveSim::new();
    press(&mut sim, &["key_c", "key_d", "key_e"]);
    assert_eq!(readout(&sim, "和弦"), "—");
    let mut two = PianoWaveSim::new();
    press(&mut two, &["key_c", "key_e"]);
    assert_eq!(readout(&two, "和弦"), "—");
    let mut four = PianoWaveSim::new();
    press(&mut four, &["key_c", "key_e", "key_g", "key_b"]);
    assert_eq!(readout(&four, "和弦"), "—");
}

#[test]
fn frequency_and_wavelength_readouts() {
    let mut sim = PianoWaveSim::new();
    press(&mut sim, &["key_c", "key_a"]);
    assert_eq!(readout(&sim, "正在响的音"), "C4 · A4");
    assert_eq!(readout(&sim, "频率"), "262 / 440 Hz");
    assert_eq!(readout(&sim, "波长"), "1.30 / 0.77 m");
}

#[test]
fn silence_readouts_and_chart_placeholder() {
    let sim = PianoWaveSim::new();
    assert_eq!(readout(&sim, "正在响的音"), "—");
    assert_eq!(readout(&sim, "频率"), "—");
    assert_eq!(readout(&sim, "波长"), "—");
    assert_eq!(readout(&sim, "和弦"), "—");
    assert_eq!(readout(&sim, "播放歌曲"), "未播放");
    let out = sim.output();
    let chart = out.chart.expect("chart");
    assert_eq!(chart.y_range, Some((-1.0, 1.0)));
    assert_eq!(chart.series.len(), 1);
    assert_eq!(chart.series[0].name, "静音 (silence)");
    assert_eq!(chart.series[0].points.len(), 181);
    assert!(chart.series[0].points.iter().all(|p| p[1] == 0.0));
    assert!((chart.series[0].points[180][0] - 30.0).abs() < 1e-9);
}

#[test]
fn single_tone_waveform_matches_frequency_and_gain() {
    let mut sim = PianoWaveSim::new();
    sim.trigger_action("key_g").unwrap(); // G4 = 392 Hz
    for _ in 0..12 { sim.step(0.05); } // 0.6 s，早已过起音段
    let out = sim.output();
    let chart = out.chart.expect("chart");
    assert_eq!(chart.series.len(), 1);
    assert!(chart.series[0].name.starts_with("G4"), "{}", chart.series[0].name);
    let ys: Vec<f64> = chart.series[0].points.iter().map(|p| p[1]).collect();
    assert!(ys.iter().all(|y| y.is_finite() && y.abs() <= 0.30 + 1e-9));
    assert!(ys.iter().any(|y| y.abs() > 0.25));
    let crossings = ys.windows(2).filter(|w| (w[0] >= 0.0) != (w[1] >= 0.0)).count();
    assert!((22..=26).contains(&crossings), "392 Hz × 30 ms ≈ 11.8 周期，过零 {crossings}");
}

#[test]
fn chord_waveform_is_sum_of_components() {
    let mut sim = PianoWaveSim::new();
    press(&mut sim, &["key_c", "key_e", "key_g"]);
    for _ in 0..12 { sim.step(0.05); }
    let out = sim.output();
    let chart = out.chart.expect("chart");
    assert_eq!(chart.series.len(), 4);
    assert_eq!(chart.series[0].name, "总波形 (sum)");
    for i in 0..181 {
        let total = chart.series[0].points[i][1];
        let sum: f64 = chart.series[1..].iter().map(|s| s.points[i][1]).sum();
        assert!((total - sum).abs() < 1e-9);
        assert!(total.is_finite() && total.abs() <= 0.9 + 1e-9);
    }
    let names: Vec<&str> = chart.series[1..].iter().map(|s| s.name.as_str()).collect();
    assert!(names.contains(&"C4") && names.contains(&"E4") && names.contains(&"G4"), "{names:?}");
}

#[test]
fn playing_song_starts_with_pickup_and_chord() {
    let mut sim = PianoWaveSim::new();
    sim.trigger_action("play_song").unwrap();
    sim.step(0.01);
    assert_eq!(sim.sound().unwrap().tones.len(), 4); // G4 旋律 + C4 E4 G4
    assert!(readout(&sim, "正在响的音").contains("G4(旋律)"));
    assert_eq!(readout(&sim, "和弦"), "C 大三和弦 (C major)");
    assert_eq!(sim.active_actions(), vec!["play_song"]);
    assert_eq!(sim.actions()[7].label, "停止播放");
}

#[test]
fn song_plays_through_and_stops_after_15_seconds() {
    let mut sim = PianoWaveSim::new();
    sim.trigger_action("play_song").unwrap();
    for _ in 0..50 { sim.step(0.05); } // 2.5 s：第 2 小节 F 和弦 + 旋律 A4
    assert_eq!(readout(&sim, "和弦"), "F 大三和弦 (F major)");
    assert!(sim.sound().unwrap().tones.iter().any(|t| (t.frequency - note_frequency(69)).abs() < 1e-9));
    for _ in 0..300 { sim.step(0.05); } // 17.5 s，歌曲早已播完
    assert!(sim.song.is_none());
    assert_eq!(readout(&sim, "播放歌曲"), "未播放");
    assert!(sim.sound().unwrap().tones.is_empty());
    assert!(sim.active_actions().is_empty());
    assert_eq!(sim.actions()[7].label, "播放歌曲");
}

#[test]
fn starting_song_releases_manual_keys() {
    let mut sim = PianoWaveSim::new();
    press(&mut sim, &["key_c"]);
    sim.trigger_action("play_song").unwrap();
    sim.step(0.01);
    assert_eq!(sim.active_actions(), vec!["play_song"]);
    assert_eq!(sim.sound().unwrap().tones.len(), 4);
}

#[test]
fn stopping_song_midway_returns_to_idle() {
    let mut sim = PianoWaveSim::new();
    sim.trigger_action("play_song").unwrap();
    sim.step(0.1);
    sim.trigger_action("play_song").unwrap();
    assert_eq!(readout(&sim, "播放歌曲"), "未播放");
    assert_eq!(sim.actions()[7].label, "播放歌曲");
    assert!(sim.sound().unwrap().tones.is_empty());
    assert!(sim.active_actions().is_empty());
}

#[test]
fn release_all_releases_keys_but_keeps_song() {
    let mut sim = PianoWaveSim::new();
    press(&mut sim, &["key_c"]);
    sim.trigger_action("play_song").unwrap();
    sim.step(0.01);
    press(&mut sim, &["key_c"]);
    assert_eq!(sim.sound().unwrap().tones.len(), 5);
    sim.trigger_action("release_all").unwrap();
    assert_eq!(sim.sound().unwrap().tones.len(), 4);
    assert_eq!(sim.active_actions(), vec!["play_song"]);
    // 空闲时重复「全部松开」无副作用
    sim.trigger_action("play_song").unwrap();
    sim.trigger_action("release_all").unwrap();
    sim.trigger_action("release_all").unwrap();
    assert!(sim.song.is_none());
}

#[test]
fn manual_key_can_overlay_song_and_peaks_stay_finite() {
    let mut sim = PianoWaveSim::new();
    sim.trigger_action("play_song").unwrap();
    sim.step(0.1);
    press(&mut sim, &["key_c", "key_e", "key_g"]);
    sim.step(0.05);
    assert_eq!(sim.sound().unwrap().tones.len(), 7);
    let out = sim.output();
    let chart = out.chart.expect("chart");
    assert_eq!(chart.series.len(), 8); // 总波形 + 7 个分量
    for p in &chart.series[0].points {
        assert!(p[1].is_finite() && p[1].abs() <= 1.65 + 1e-9, "峰值 {}", p[1]);
    }
}

#[test]
fn song_melody_uses_high_octave_and_letter_key() {
    let mut sim = PianoWaveSim::new();
    sim.trigger_action("play_song").unwrap();
    for _ in 0..14 { sim.step(0.05); } // 0.7 s：小节 1 的 C5 旋律 + C 和弦
    let s = sim.sound().unwrap();
    assert!(s.tones.iter().any(|t| (t.frequency - note_frequency(72)).abs() < 1e-9));
    assert!(readout(&sim, "正在响的音").contains("C5(旋律)"));
    let lit = sim.lit_keys();
    assert_eq!(lit, [true, false, true, false, true, false, false]);
}

#[test]
fn unknown_action_is_rejected() {
    let mut sim = PianoWaveSim::new();
    assert!(matches!(sim.trigger_action("nope"), Err(SimError::UnknownAction(_))));
}

#[test]
fn non_finite_or_zero_dt_is_ignored() {
    let mut sim = PianoWaveSim::new();
    press(&mut sim, &["key_c"]);
    for bad in [f64::NAN, f64::INFINITY, 0.0, -0.5] { sim.step(bad); }
    assert_eq!(sim.time, 0.0);
    assert_eq!(sim.sound().unwrap().tones.len(), 1);
    sim.step(1e9);
    assert!((sim.time - 0.05).abs() < 1e-12);
}

#[test]
fn reset_clears_everything() {
    let mut sim = PianoWaveSim::new();
    press(&mut sim, &["key_c", "key_e"]);
    sim.trigger_action("play_song").unwrap();
    sim.step(0.1);
    sim.reset(7);
    assert_eq!(sim.time, 0.0);
    assert!(sim.active_actions().is_empty());
    assert!(sim.sound().unwrap().tones.is_empty());
    assert_eq!(sim.actions()[7].label, "播放歌曲");
    assert_eq!(readout(&sim, "播放歌曲"), "未播放");
    assert_eq!(sim.output().chart.unwrap().series[0].name, "静音 (silence)");
}

#[test]
fn long_run_after_song_stays_stable() {
    let mut sim = PianoWaveSim::new();
    sim.trigger_action("play_song").unwrap();
    for _ in 0..320 { sim.step(0.05); }
    assert!(sim.song.is_none());
    for _ in 0..600 { sim.step(0.05); }
    assert!(sim.sound().unwrap().tones.is_empty());
    assert!(sim.tone_log.len() <= 80, "日志有界，实际 {}", sim.tone_log.len());
    let out = sim.output();
    assert!(out.chart.unwrap().series[0].points.iter().all(|p| p[1].is_finite()));
}

#[test]
fn deterministic_same_steps_same_output() {
    let mut run = |sim: &mut PianoWaveSim| {
        press(sim, &["key_c", "key_e", "key_g"]);
        for _ in 0..24 { sim.step(1.0 / 60.0); }
        sim.trigger_action("play_song").unwrap();
        for _ in 0..40 { sim.step(1.0 / 60.0); }
    };
    let mut a = PianoWaveSim::new();
    run(&mut a);
    let mut b = PianoWaveSim::new();
    run(&mut b);
    assert_eq!(a.output(), b.output());
    assert_eq!(a.sound(), b.sound());
}

#[test]
fn song_schedule_table_is_consistent() {
    assert_eq!(MELODY_EVENTS.len(), 30);
    assert_eq!(CHORD_DEFS.len(), 10);
    assert_eq!(CHORD_DEFS[0].start_beats, 0.0);
    for pair in CHORD_DEFS.windows(2) {
        assert!((pair[0].start_beats + pair[0].dur_beats - pair[1].start_beats).abs() < 1e-9);
    }
    let last = CHORD_DEFS[9];
    assert!((last.start_beats + last.dur_beats - SONG_BEATS).abs() < 1e-9);
    let mut prev = 0.0;
    for e in &MELODY_EVENTS {
        assert!((e.start_beats - prev).abs() < 1e-9, "旋律应连续无空拍: {}", e.start_beats);
        prev = e.start_beats + e.dur_beats;
        assert!([67, 69, 71, 72, 74, 76, 77].contains(&e.midi));
    }
    assert!((prev - SONG_BEATS).abs() < 1e-9);
    for c in &CHORD_DEFS {
        for m in c.midis { assert!((60..=71).contains(&m)); }
    }
}
```

（`sim.lit_keys()` 在 Task 4 里先实现为 `fn lit_keys(&self) -> [bool; 7]`：`active_tones()` 中每条记录 `key` 置 true；Task 5 复用它画场景。）

- [ ] **Step 2: 跑测试确认先失败（或直接实现后验证绿）**

Run: `cargo test -p sci-sims acoustics`
Expected: 初次 FAIL（未实现）；实现后 19 passed、0 failed。

- [ ] **Step 3: 验证**

Run:
```bash
cargo fmt --all -- --check && cargo clippy -p sci-sims -p sci-app --all-targets -- -D warnings && cargo test -p sci-sims acoustics && cargo test -p sci-app
```
Expected: acoustics 19 passed；sci-app 22 passed 且用 `active_actions()` 编译通过；clippy 干净（注意 `is_none_or` 可用；测试里避免 `assert_eq!(f64, f64)` 触发 float_cmp，钉死的测试数值比较均带 `abs() < eps` 或与常量比较）。台账记录。

---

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

### Task 6: catalog 登记 + home.rs 物理分组测试

**Files:**
- Modify: `crates/sci-sims/src/lib.rs`（`catalog()` 在 `flow::descriptor(),` 之后插 `acoustics::descriptor(),`）
- Modify: `crates/sci-sims/src/acoustics/mod.rs`（加 `descriptor()` 与 catalog 测试）
- Modify: `crates/sci-app/src/home.rs`（`subjects_present_are_ordered_and_grouped_by_branch` 物理断言 3→4 组）

**Interfaces:**
- Consumes: `PianoWaveSim::new()`、`METADATA`（Task 4）、`SimDescriptor`
- Produces: `acoustics::descriptor() -> SimDescriptor { metadata: METADATA, factory: || Box::new(PianoWaveSim::new()) }`；catalog 顺序：… `flow::descriptor()`（wind_tunnel）→ `acoustics::descriptor()`（sound_waves）→ `space::descriptor()` …

- [ ] **Step 1: 登记与测试**

`acoustics/mod.rs`：
```rust
pub fn descriptor() -> SimDescriptor {
    SimDescriptor { metadata: METADATA, factory: || Box::new(PianoWaveSim::new()) }
}

#[test]
fn catalog_exposes_sound_waves_after_flow() {
    let catalog = crate::catalog();
    let index = catalog.iter().position(|d| d.metadata.id == "sound_waves").expect("sound_waves in catalog");
    assert_eq!(catalog[index].metadata.subject, Subject::Physics);
    assert_eq!(catalog[index].metadata.branch, "声学 (Acoustics)");
    assert_eq!(catalog[index - 1].metadata.id, "wind_tunnel");
    let sim = (catalog[index].factory)();
    assert_eq!(sim.metadata(), catalog[index].metadata);
}
```
`home.rs` 测试里（注释改为 `热学, 电学, 流体 and 声学`）：
```rust
assert_eq!(physics.len(), 4);
assert_eq!(physics[3].0, "声学 (Acoustics)");
assert_eq!(physics[3].1.len(), 1);
assert_eq!(physics[3].1[0].1.metadata.id, "sound_waves");
```

- [ ] **Step 2: 全量验证**

Run:
```bash
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace
```
Expected: 全绿；新增计数 = 237 + sci-core 2 + sci-viz 1 + sci-app(audio 5) + sci-sims(23 + 1) = 269（以实际输出为准，记入台账和 Task 8）。

---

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

### Task 8: README 更新与全量收尾

**Files:**
- Modify: `README.md`（7 处）

**步骤（全部命中后逐项核对）**：

1. 开头「内置十六个模拟」→「内置十七个模拟」；目录第 16 条之后加第 17 条：
   ```markdown
   17. **物理 · 琴键与声波**——七个白键 C D E F G A B 的钢琴键盘（C4–B4，A4 = 440 Hz）：点侧栏琴键按钮或画布键，
       点一下按下（按钮、琴键一起亮，扬声器响纯正弦音）、再点一下松开；同时按下三个键就是和弦 (chord)（C、Dm、Em、
       F、G、Am 读数自动识别），底部示波器画最近 30 ms 的波形——单音是干净的正弦，和弦是几条正弦叠加后的总波形
       （并显示每个分量）；「播放歌曲」按谱边弹《We Wish You a Merry Christmas》主旋律 + 和弦伴奏（C 调 3/4 拍
       8 小节 15 秒，键盘同步点亮），播完自动停；没有音频设备时静默降级只显示波形。
   ```
2. 运行说明：在 `**第十个模拟「一鲸落，万物生」**` 之前插入 `**第十七个模拟「琴键与声波」**` 小节，写清：
   默认正面视角的 7 白键键盘；侧栏按钮 `C (do)`…`B (si)` 开关（亮起=按下），`播放歌曲/停止播放`、`全部松开`；
   同时按键成和弦（六个三和弦识别）；示波器横轴 0–30 ms、纵轴固定 ±1.0（跟着弹叠加时峰顶会被裁剪）；
   5 个读数（正在响的音、频率、波长 λ=340/f、和弦、播放歌曲进度）；「播放歌曲」15 s 自动结束，旋律高八度
   C5–F5 用真实音高、同名琴键点亮；「重置」清空；声音经扬声器输出、无设备静默。≥2 个音时总波形「总波形 (sum)」
   为亮色、分量淡色。
3. 架构代码块：sci-core 行补 `SoundState/Tone 声音输出、sound()/active_actions() 激活态钩子`；sci-viz 行
   `ActionBar` 后补「（支持按 id 高亮的激活态）」；sci-sims 在 `reaction` 行后加：
   ```
   │               acoustics（琴键与声波：七个开关琴键 C4–B4、十二平均律频率、和弦识别与叠加波形、
   │                 示波器最近 30 ms 波形、纯正弦合成包络、《We Wish You a Merry Christmas》旋律 + 和弦时间表、
   │                 键盘高亮场景、rodio 音频目标 List<Tone> 输出）
   ```
   sci-app 行补：`app.rs` 持有 `audio.rs`（rodio 连续正弦合成：SynthCore 振荡器表、15/25 ms 淡入淡出、tanh 软限幅、无设备静默降级）。
4. `### 新增一个模拟` 第 1 步末尾补一句：需要声音时覆写 `sound()`（返回当前在响的 `Tone` 列表）与
   `active_actions()`（返回亮着的开关按钮 id），音频由 `sci-app` 统一输出。
5. `## 科学依据与简化` 里在 co2 小节之后加 `### 琴键与声波（声学）`，要点：声音是振动产生的波；音高由频率决定
   （C4≈261.6 Hz、A4=440 Hz 十二平均律 f = 440·2^((midi−69)/12)，八度翻倍）；空气中声速约 340 m/s，
   λ = 340 ÷ f（频率越高波长越短）；几个音同时响＝正弦波相加（叠加原理），和弦波形更复杂；《We Wish You a
   Merry Christmas》C 调 3/4 拍、8 小节 25 拍、100 BPM=15 s，旋律 G4–F5 用到 CDEFGAB 七个音、和弦 C F Dm G Em Am；
   教学简化：纯正弦无泛音；音频合成用连续相位振荡器 + 淡入淡出防爆音，与画面波形同包络形状但不要求采样级同步。
6. `## 开发与验证`：`- 237 个测试覆盖：` → 实际总数（Task 6 记录的 workspace 总数）；覆盖清单末尾（「气球反应…无头整屏渲染」之后）追加：
   `琴键与声波：七键开关与高声/和弦识别（六个三和弦）、歌曲 15 s 时间表与自动停止、中途停止、
   跟着弹叠加峰值有限、波形 = 分量之和、单音频率过零、键盘高亮与正面视角预设、非有限 dt 防护、
   重置、确定性、长时间稳定、SynthCore 淡入淡出/静音/非法音忽略、ActionBar 激活态、
   主菜单物理分支分组（热学, 电学, 流体, 声学）、无头整屏渲染`。
7. 末尾「依赖仅 `eframe / egui / rand / thiserror`」→「依赖仅 `eframe / egui / rand / thiserror / rodio`（`rodio 0.23`
   仅 `playback` 特性，用于琴键与声波的音频合成；没有输出设备时静默降级）」。

- [ ] **Step 1: 逐条更新 README**
- [ ] **Step 2: 最终验证**

Run:
```bash
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace
```
Expected: 全绿，测试数与 README 第 6 条一致。台账记录 Task 8 完成；```
.superpowers/sdd/2026-12-26-sound-waves/``` 目录保留。
