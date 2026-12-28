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

