//! Acoustics: 乐音与非乐音 (musical tone vs noise).
//!
//! Eight selectable examples — four musical tones (tuning fork, violin, flute,
//! voice) and four non-musical sounds (white noise, thunder, chalk on a
//! blackboard, glass breaking) — show why a regular periodic vibration gives a
//! definite pitch and a discrete harmonic spectrum, while an irregular
//! vibration has no pitch and a broadband spectrum.
//!
//! The model (examples, actions, readouts, cached signals) lives here; the 3D
//! oscilloscope + spectrum scene is in `scene.rs`, the tone-vs-noise comparison
//! inset in `inset.rs` and the deterministic waveform/spectrum synthesis in
//! `signal.rs`.

mod inset;
mod scene;
pub(crate) mod signal;

use crate::SimDescriptor;
use sci_core::{
    ActionSpec, CameraPreset, Chart, Histogram, HistogramBin, Noise, NoiseKind, ParamSet, Readout,
    Rgba, Scene3D, Series, SimError, SimMetadata, SimOutput, Simulation, SoundState, Subject, Tone,
    Vec3,
};

use signal::{SPECTRUM_BIN_HZ, SPECTRUM_MAX_HZ, WINDOW_MS, WINDOW_SECONDS};

/// Total gain budget shared by the harmonics of a musical example. It stays
/// well below 1 so the audio engine's master soft clip remains gentle.
const TONE_GAIN_BUDGET: f64 = 0.40;
/// Audio gain of the white-noise example.
const NOISE_GAIN_WHITE: f32 = 0.20;
/// Audio gain of the thunder (low-pass rumble) example.
const NOISE_GAIN_THUNDER: f32 = 0.28;
/// Audio gain of the chalk (high-pass hiss) example.
const NOISE_GAIN_CHALK: f32 = 0.18;
/// Audio gain of the glass-breaking (sparse impulses) example.
const NOISE_GAIN_GLASS: f32 = 0.30;

/// Builds harmonic [`Tone`]s from a `(harmonic_number, amplitude)` recipe.
///
/// The recipe is normalized so the gains sum to [`TONE_GAIN_BUDGET`], keeping
/// the timbre of the display waveform while leaving headroom for the mixer.
fn harmonic_tones(f0: f64, partials: &[(u32, f64)]) -> Vec<Tone> {
    let total: f64 = partials.iter().map(|&(_, amp)| amp).sum();
    partials
        .iter()
        .map(|&(harmonic, amp)| Tone {
            frequency: f0 * f64::from(harmonic),
            gain: (TONE_GAIN_BUDGET * amp / total) as f32,
        })
        .collect()
}

/// Sound state carrying only the harmonic tones of a musical example.
fn harmonic_sound(f0: f64, partials: &[(u32, f64)]) -> SoundState {
    SoundState {
        tones: harmonic_tones(f0, partials),
        noise: Vec::new(),
    }
}

/// Sound state carrying only one shaped noise channel for a noise example.
fn noise_sound(kind: NoiseKind, gain: f32) -> SoundState {
    SoundState {
        tones: Vec::new(),
        noise: vec![Noise { kind, gain }],
    }
}

/// Color of musical-tone geometry (cool cyan/blue).
pub(crate) const COLOR_TONE: Rgba = Rgba::rgb(56, 189, 248);
/// Lighter tone color for 3D bar tops.
pub(crate) const COLOR_TONE_LIGHT: Rgba = Rgba::rgb(125, 211, 252);
/// Darker tone color for 3D bar sides.
pub(crate) const COLOR_TONE_DARK: Rgba = Rgba::rgb(2, 132, 199);
/// Color of noise geometry (hot orange/red).
pub(crate) const COLOR_NOISE: Rgba = Rgba::rgb(249, 115, 22);
/// Lighter noise color for 3D bar tops.
pub(crate) const COLOR_NOISE_LIGHT: Rgba = Rgba::rgb(253, 186, 116);
/// Darker noise color for 3D bar sides.
pub(crate) const COLOR_NOISE_DARK: Rgba = Rgba::rgb(194, 65, 12);

/// Number of waveform points in the 2D oscilloscope chart (10 ms window).
pub(crate) const CHART_POINTS: usize = 201;

pub(crate) const METADATA: SimMetadata = SimMetadata {
    id: "tone_vs_noise",
    title: "乐音与非乐音 (Musical Tone vs Noise)",
    subject: Subject::Physics,
    branch: "声学 (Acoustics)",
    tags: &[
        "乐音 (musical tone)",
        "非乐音 (noise)",
        "声波 (sound wave)",
        "音高 (pitch)",
    ],
    summary: "为什么音叉、小提琴、长笛和人声听起来是「乐音」，而白噪声、雷声、粉笔刮黑板和玻璃破碎是「非乐音」？在 8 个例子里切换：主画面用 3D 示波器画出 10 ms 内的波形（x 方向是时间、z 方向是振幅），后方 16 根 3D 柱是 0–4000 Hz 的频谱；下方同时给出一维波形曲线和频谱柱状图；右上角小窗把「有规律的周期波」和「无规律的随机波」上下对照。画面下方和读数区直接写出「区分三步」：1) 看波形是否周期性重复；2) 看有没有确定音高；3) 看频谱是几根分立的谐波柱还是一大片连续铺开。",
    hint: "点按钮在 8 个例子里切换：乐音 4 个（音叉、小提琴、长笛、人声），非乐音 4 个（白噪声、雷声、粉笔刮黑板、玻璃破碎）。主画面下方写着区分三步：1) 看波形是否周期重复；2) 看有没有确定音高；3) 看频谱是分立谐波柱还是连续宽带——三条都满足就是乐音，都不满足就是非乐音。默认是音叉（440 Hz 纯音）：主画面波形平滑、周期性重复，频谱只有 1 根柱；换到小提琴 / 长笛 / 人声看谐波多少和波形形状的变化；换到非乐音看波形杂乱、不会重复，频谱柱铺满很多频段。主画面波形会缓慢滚动，下方示波器与频谱图同步更新，右上角小窗始终上下对比乐音与非乐音并提示区分三步。拖动可旋转 3D 视角。",
    note: "小知识：声音来自物体的振动。乐音 (musical tone) 的振动有规律、是周期性的 (periodic)：波形每隔一个固定周期就原样重复，所以听起来有确定的音高 (definite pitch)——每秒重复的次数就是频率 (frequency)，例如音叉 440 Hz 表示每秒振动 440 次。乐音的频谱 (spectrum) 是分立的：能量集中在基频 (fundamental frequency) 和它的整数倍谐波 (harmonics，2f、3f、4f…) 上——音叉几乎只有 440 Hz 的基频，听起来最纯净；小提琴 440 Hz 含有丰富的整数倍谐波，波形更尖锐、音色 (timbre) 更饱满；长笛 440 Hz 的高次谐波很弱，波形光滑、接近正弦；人声「啊」的基频约 220 Hz，谐波按共振峰 (formant) 的规律强弱起伏，但仍然是周期性的。非乐音 (noise) 的振动不规则、无周期 (aperiodic，没有固定的周期)：波形杂乱无章、不会重复，所以没有确定的音高 (no definite pitch)，频谱也不是分立的谱线，而是连续散布在很宽的频率范围上 (broadband / continuous spectrum)。白噪声 (white noise) 像沙沙声，能量在各频率上大致均匀；雷声 (thunder) 是低频为主的隆隆声（低通滤波的随机振动）；粉笔刮黑板 (chalk on blackboard) 是高频刺耳的不规则振动（高通滤波的随机振动）；玻璃破碎 (glass breaking) 是几次稀疏、随机出现的冲击衰减脉冲。区分方法（三步）：1) 看波形 (waveform)：波形周期性重复（每隔固定时间原样重复）= 乐音；波形杂乱无章、不重复 = 非乐音；2) 听音高 (pitch)：有确定音高（如 440 Hz）= 乐音；没有确定音高 = 非乐音；3) 看频谱 (spectrum)：能量集中在基频和整数倍谐波上、是分立的谱线/谱柱 = 乐音；能量连续散布在很宽的频率范围上（宽带）= 非乐音。三条都指向同一结论：振动有规律 → 乐音；振动无规律 → 非乐音。教学简化：所有波形和频谱都是程序合成的示意信号，不是真实乐器或真实事件的录音——乐音用基频加整数倍谐波的正弦叠加合成，非乐音用固定随机种子 (fixed-seed pseudo-random) 生成的样本再经低通 / 高通滤波或随机冲击合成（每次打开结果都一样，不是现场录音）；时间轴大幅放慢（示波器窗口固定 10 ms，慢速滚动播放）；频谱只画 0–4000 Hz 的 16 个频段（每段 250 Hz）的相对强度；这是声学教学模型，不是真实的物理发声模型，也不涉及响度、音色心理声学或真实乐器的共鸣结构。",
    canvas_hint: "Shift/右键拖拽旋转视角 · 滚轮缩放 · 双击复位",
};

/// Catalog entry for the tone-vs-noise simulation.
pub fn descriptor() -> SimDescriptor {
    SimDescriptor {
        metadata: METADATA,
        factory: || Box::new(ToneVsNoiseSim::new()),
    }
}

/// Whether an example is a musical tone or noise.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    /// 乐音: regular periodic vibration with a definite pitch.
    Tone,
    /// 非乐音: irregular aperiodic vibration with no definite pitch.
    Noise,
}

impl Kind {
    /// Classification readout and big scene label.
    pub(crate) const fn label(self) -> &'static str {
        match self {
            Kind::Tone => "乐音 (musical tone)",
            Kind::Noise => "非乐音 (noise)",
        }
    }

    /// Short property line under the classification label.
    pub(crate) const fn property(self) -> &'static str {
        match self {
            Kind::Tone => "有规则振动 · 有确定音高",
            Kind::Noise => "不规则振动 · 没有确定音高",
        }
    }

    /// Waveform readout value.
    pub(crate) const fn waveform(self) -> &'static str {
        match self {
            Kind::Tone => "有规则、周期性重复",
            Kind::Noise => "不规则、杂乱无章",
        }
    }

    /// Readout value for the "判断依据 (rule)" row: the three criteria applied
    /// to the selected kind.
    pub(crate) const fn rule(self) -> &'static str {
        match self {
            Kind::Tone => "波形周期重复 + 有确定音高 + 频谱是分立谐波 → 乐音",
            Kind::Noise => "波形杂乱不重复 + 无确定音高 + 频谱是连续宽带 → 非乐音",
        }
    }

    /// Primary geometry / chart / histogram color.
    pub(crate) const fn color(self) -> Rgba {
        match self {
            Kind::Tone => COLOR_TONE,
            Kind::Noise => COLOR_NOISE,
        }
    }

    /// Lighter shade for 3D bar tops.
    pub(crate) const fn light_color(self) -> Rgba {
        match self {
            Kind::Tone => COLOR_TONE_LIGHT,
            Kind::Noise => COLOR_NOISE_LIGHT,
        }
    }

    /// Darker shade for 3D bar sides.
    pub(crate) const fn dark_color(self) -> Rgba {
        match self {
            Kind::Tone => COLOR_TONE_DARK,
            Kind::Noise => COLOR_NOISE_DARK,
        }
    }
}

/// Metadata for one selectable sound example.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ExampleInfo {
    /// Stable action id.
    pub id: &'static str,
    /// Button label and readout name.
    pub name: &'static str,
    /// "当前例子" label used in the inset.
    pub inset_label: &'static str,
    /// Musical tone or noise.
    pub kind: Kind,
    /// Pitch readout value.
    pub pitch: &'static str,
    /// Button tooltip / one-line description.
    pub description: &'static str,
}

/// The eight selectable examples, in action order (4 tones, then 4 noises).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Example {
    #[default]
    TuningFork,
    Violin,
    Flute,
    Voice,
    WhiteNoise,
    Thunder,
    Chalk,
    Glass,
}

impl Example {
    /// Number of examples.
    pub(crate) const COUNT: usize = 8;
    /// All examples in action / info table order.
    pub(crate) const ALL: [Example; Self::COUNT] = [
        Example::TuningFork,
        Example::Violin,
        Example::Flute,
        Example::Voice,
        Example::WhiteNoise,
        Example::Thunder,
        Example::Chalk,
        Example::Glass,
    ];

    /// Index into the example / signal tables.
    pub(crate) const fn index(self) -> usize {
        match self {
            Example::TuningFork => 0,
            Example::Violin => 1,
            Example::Flute => 2,
            Example::Voice => 3,
            Example::WhiteNoise => 4,
            Example::Thunder => 5,
            Example::Chalk => 6,
            Example::Glass => 7,
        }
    }

    /// Static metadata for this example.
    pub(crate) fn info(self) -> &'static ExampleInfo {
        &EXAMPLE_INFOS[self.index()]
    }

    /// Action id for this example.
    pub(crate) const fn action_id(self) -> &'static str {
        EXAMPLE_INFOS[self.index()].id
    }

    fn from_action_id(id: &str) -> Option<Self> {
        Example::ALL.into_iter().find(|e| e.action_id() == id)
    }

    /// Audio recipe for this example: harmonic tones for musical examples and
    /// one shaped noise channel for non-musical ones.
    pub(crate) fn sound_state(self) -> SoundState {
        match self {
            Example::TuningFork => {
                harmonic_sound(signal::TUNING_FORK_HZ, signal::TUNING_FORK_HARMONICS)
            }
            Example::Violin => harmonic_sound(signal::VIOLIN_HZ, signal::VIOLIN_HARMONICS),
            Example::Flute => harmonic_sound(signal::FLUTE_HZ, signal::FLUTE_HARMONICS),
            Example::Voice => harmonic_sound(signal::VOICE_HZ, signal::VOICE_HARMONICS),
            Example::WhiteNoise => noise_sound(NoiseKind::White, NOISE_GAIN_WHITE),
            Example::Thunder => noise_sound(NoiseKind::LowPass, NOISE_GAIN_THUNDER),
            Example::Chalk => noise_sound(NoiseKind::HighPass, NOISE_GAIN_CHALK),
            Example::Glass => noise_sound(NoiseKind::SparseImpulses, NOISE_GAIN_GLASS),
        }
    }
}

static EXAMPLE_INFOS: [ExampleInfo; Example::COUNT] = [
    ExampleInfo {
        id: "tuning_fork",
        name: "音叉 (tuning fork)",
        inset_label: "当前例子：音叉 (tuning fork)",
        kind: Kind::Tone,
        pitch: "440 Hz（有确定音高）",
        description: "最纯净的乐音：440 Hz 的单一频率正弦波，振动有规律、周期性重复，频谱只有一根基频柱",
    },
    ExampleInfo {
        id: "violin",
        name: "小提琴 (violin)",
        inset_label: "当前例子：小提琴 (violin)",
        kind: Kind::Tone,
        pitch: "440 Hz（有确定音高）",
        description: "440 Hz 基频 + 丰富的整数倍谐波，波形有规律地重复但更尖锐、音色饱满",
    },
    ExampleInfo {
        id: "flute",
        name: "长笛 (flute)",
        inset_label: "当前例子：长笛 (flute)",
        kind: Kind::Tone,
        pitch: "440 Hz（有确定音高）",
        description: "440 Hz 基频 + 很弱的高次谐波，波形光滑、接近正弦，仍是周期性乐音",
    },
    ExampleInfo {
        id: "voice",
        name: "人声「啊」 (voice)",
        inset_label: "当前例子：人声「啊」 (voice)",
        kind: Kind::Tone,
        pitch: "220 Hz（有确定音高）",
        description: "人声「啊」约 220 Hz 基频 + 按共振峰强弱分布的整数倍谐波，仍是周期性的乐音",
    },
    ExampleInfo {
        id: "white_noise",
        name: "白噪声/沙沙声 (white noise)",
        inset_label: "当前例子：白噪声/沙沙声 (white noise)",
        kind: Kind::Noise,
        pitch: "没有确定音高 (no definite pitch)",
        description: "沙沙声：各频率能量大致均匀的宽带随机振动，波形杂乱、永远不会重复",
    },
    ExampleInfo {
        id: "thunder",
        name: "雷声 (thunder)",
        inset_label: "当前例子：雷声 (thunder)",
        kind: Kind::Noise,
        pitch: "没有确定音高 (no definite pitch)",
        description: "雷声：以低频隆隆声为主的低通随机振动，没有周期、没有确定音高",
    },
    ExampleInfo {
        id: "chalk",
        name: "粉笔刮黑板 (chalk on blackboard)",
        inset_label: "当前例子：粉笔刮黑板 (chalk on blackboard)",
        kind: Kind::Noise,
        pitch: "没有确定音高 (no definite pitch)",
        description: "粉笔刮黑板：高频刺耳的不规则振动（高通随机噪声），波形尖锐杂乱、没有音高",
    },
    ExampleInfo {
        id: "glass",
        name: "玻璃破碎 (glass breaking)",
        inset_label: "当前例子：玻璃破碎 (glass breaking)",
        kind: Kind::Noise,
        pitch: "没有确定音高 (no definite pitch)",
        description: "玻璃破碎：稀疏、随机出现的冲击衰减脉冲，波形是一串不规则的尖峰，没有音高",
    },
];

const ACTIONS: [ActionSpec; Example::COUNT] = [
    ActionSpec {
        id: "tuning_fork",
        label: "音叉 (tuning fork)",
        description: "最纯净的乐音：440 Hz 的单一频率正弦波，振动有规律、周期性重复，频谱只有一根基频柱",
    },
    ActionSpec {
        id: "violin",
        label: "小提琴 (violin)",
        description: "440 Hz 基频 + 丰富的整数倍谐波，波形有规律地重复但更尖锐、音色饱满",
    },
    ActionSpec {
        id: "flute",
        label: "长笛 (flute)",
        description: "440 Hz 基频 + 很弱的高次谐波，波形光滑、接近正弦，仍是周期性乐音",
    },
    ActionSpec {
        id: "voice",
        label: "人声「啊」 (voice)",
        description: "人声「啊」约 220 Hz 基频 + 按共振峰强弱分布的整数倍谐波，仍是周期性的乐音",
    },
    ActionSpec {
        id: "white_noise",
        label: "白噪声/沙沙声 (white noise)",
        description: "沙沙声：各频率能量大致均匀的宽带随机振动，波形杂乱、永远不会重复",
    },
    ActionSpec {
        id: "thunder",
        label: "雷声 (thunder)",
        description: "雷声：以低频隆隆声为主的低通随机振动，没有周期、没有确定音高",
    },
    ActionSpec {
        id: "chalk",
        label: "粉笔刮黑板 (chalk on blackboard)",
        description: "粉笔刮黑板：高频刺耳的不规则振动（高通随机噪声），波形尖锐杂乱、没有音高",
    },
    ActionSpec {
        id: "glass",
        label: "玻璃破碎 (glass breaking)",
        description: "玻璃破碎：稀疏、随机出现的冲击衰减脉冲，波形是一串不规则的尖峰，没有音高",
    },
];

/// Pinned three-step method shown in the readouts and hinted in scene/inset.
pub(crate) const HOW_TO_TELL: &str =
    "1) 看波形是否周期性重复 2) 看有没有确定音高 3) 看频谱：分立谐波柱还是连续宽带";

/// The tone-vs-noise acoustics simulation.
pub struct ToneVsNoiseSim {
    params: ParamSet,
    pub(crate) time: f64,
    example: Example,
    signals: signal::SignalBank,
}

impl Default for ToneVsNoiseSim {
    fn default() -> Self {
        Self::new()
    }
}

impl ToneVsNoiseSim {
    /// Create the simulation with the tuning fork selected and signals cached.
    pub fn new() -> Self {
        Self {
            params: ParamSet::new(Vec::new()).unwrap_or_default(),
            time: 0.0,
            example: Example::TuningFork,
            signals: signal::SignalBank::new(),
        }
    }

    /// Currently selected example.
    pub(crate) fn example(&self) -> Example {
        self.example
    }

    /// Cached signal tables for all examples.
    pub(crate) fn signals(&self) -> &signal::SignalBank {
        &self.signals
    }

    /// Display scroll offset in seconds (0.25 windows per second; sanitized).
    pub(crate) fn scroll_seconds(&self) -> f64 {
        let time = if self.time.is_finite() {
            self.time
        } else {
            0.0
        };
        time * signal::SCROLL_HZ * WINDOW_SECONDS
    }

    /// Display waveform at a position `offset_seconds` inside the 10 ms
    /// window, including the slow scroll animation.
    pub(crate) fn display_sample(&self, offset_seconds: f64) -> f64 {
        self.signals
            .sample(self.example, offset_seconds + self.scroll_seconds())
    }

    fn build_chart(&self) -> Chart {
        let info = self.example.info();
        let points: Vec<[f64; 2]> = (0..CHART_POINTS)
            .map(|i| {
                let x_ms = WINDOW_MS * i as f64 / (CHART_POINTS - 1) as f64;
                let y = self.display_sample(x_ms / 1000.0);
                [x_ms, y]
            })
            .collect();
        Chart {
            title: "波形示波器 (waveform)".to_owned(),
            x_label: "时间 (ms · 慢放)".to_owned(),
            y_label: "振幅".to_owned(),
            series: vec![Series {
                name: info.name.to_owned(),
                color: info.kind.color(),
                points,
                dashed: false,
            }],
            reference_lines: Vec::new(),
            y_range: Some((-1.1, 1.1)),
        }
    }

    fn build_histogram(&self) -> Histogram {
        let info = self.example.info();
        let spectrum = self.signals.spectrum(self.example);
        let bins = spectrum
            .iter()
            .enumerate()
            .map(|(b, &value)| HistogramBin {
                lo: b as f64 * SPECTRUM_BIN_HZ,
                hi: (b + 1) as f64 * SPECTRUM_BIN_HZ,
                value,
            })
            .collect();
        Histogram {
            title: "频谱 (spectrum)".to_owned(),
            x_label: "频率 (Hz)".to_owned(),
            y_label: "相对强度".to_owned(),
            color: info.kind.color(),
            bins,
            curves: Vec::new(),
            x_range: Some((0.0, SPECTRUM_MAX_HZ)),
            y_range: Some((0.0, 1.05)),
        }
    }
}

impl Simulation for ToneVsNoiseSim {
    fn metadata(&self) -> SimMetadata {
        METADATA
    }

    fn param_set(&self) -> &ParamSet {
        &self.params
    }

    fn param_set_mut(&mut self) -> &mut ParamSet {
        &mut self.params
    }

    fn reset(&mut self, _seed: u64) {
        self.time = 0.0;
        self.example = Example::TuningFork;
    }

    fn step(&mut self, dt: f64) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        let dt = dt.min(0.05);
        self.time += dt;
        if !self.time.is_finite() {
            self.time = 0.0;
        }
    }

    fn output(&self) -> SimOutput {
        let info = self.example.info();
        let kind = info.kind;
        let readouts = vec![
            Readout {
                label: "当前例子 (example)".to_owned(),
                value: info.name.to_owned(),
            },
            Readout {
                label: "类别 (kind)".to_owned(),
                value: kind.label().to_owned(),
            },
            Readout {
                label: "音高 (pitch)".to_owned(),
                value: info.pitch.to_owned(),
            },
            Readout {
                label: "波形特征 (waveform)".to_owned(),
                value: kind.waveform().to_owned(),
            },
            Readout {
                label: "判断依据 (rule)".to_owned(),
                value: kind.rule().to_owned(),
            },
            Readout {
                label: "区分三步 (how to tell)".to_owned(),
                value: HOW_TO_TELL.to_owned(),
            },
        ];
        let mut scene = Scene3D::default();
        scene::add_scene(self, &mut scene);
        SimOutput {
            scene,
            inset: Some(inset::build_inset(self)),
            chart: Some(self.build_chart()),
            histogram: Some(self.build_histogram()),
            panels: Vec::new(),
            readouts,
        }
    }

    fn actions(&self) -> &[ActionSpec] {
        &ACTIONS
    }

    fn trigger_action(&mut self, id: &str) -> Result<(), SimError> {
        if let Some(example) = Example::from_action_id(id) {
            self.example = example;
            return Ok(());
        }
        Err(SimError::UnknownAction(id.to_owned()))
    }

    fn active_actions(&self) -> Vec<&'static str> {
        vec![self.example.action_id()]
    }

    fn initial_view(&self) -> Option<CameraPreset> {
        Some(CameraPreset {
            yaw: 0.35,
            pitch: 0.30,
            distance: 36.0,
            target: Vec3::new(0.0, 1.5, 0.8),
        })
    }

    fn sound(&self) -> Option<SoundState> {
        Some(self.example.sound_state())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sci_core::Simulation;

    const RULE_TONE: &str = "波形周期重复 + 有确定音高 + 频谱是分立谐波 → 乐音";
    const RULE_NOISE: &str = "波形杂乱不重复 + 无确定音高 + 频谱是连续宽带 → 非乐音";
    const HOW_TO_LABEL: &str = "区分三步 (how to tell)";
    const EXAMPLE_LABEL: &str = "当前例子 (example)";
    const KIND_LABEL: &str = "类别 (kind)";
    const PITCH_LABEL: &str = "音高 (pitch)";
    const WAVEFORM_LABEL: &str = "波形特征 (waveform)";
    const RULE_LABEL: &str = "判断依据 (rule)";

    fn make_sim(example: &str) -> ToneVsNoiseSim {
        let mut sim = ToneVsNoiseSim::new();
        sim.reset(11);
        if example != "tuning_fork" {
            sim.trigger_action(example).expect("select example");
        }
        sim
    }

    fn readout<'a>(output: &'a SimOutput, label: &str) -> &'a str {
        output
            .readouts
            .iter()
            .find(|r| r.label == label)
            .map(|r| r.value.as_str())
            .unwrap_or("<missing>")
    }

    fn move_sim(sim: &mut ToneVsNoiseSim, seconds: f64) {
        let mut left = seconds;
        while left > 1e-12 {
            let dt = left.min(0.05);
            sim.step(dt);
            left -= dt;
        }
    }

    #[test]
    fn metadata_descriptor_and_initial_view_match_the_plan() {
        let sim = ToneVsNoiseSim::new();
        let metadata = sim.metadata();
        assert_eq!(metadata, METADATA);
        assert_eq!(metadata.id, "tone_vs_noise");
        assert_eq!(metadata.title, "乐音与非乐音 (Musical Tone vs Noise)");
        assert_eq!(metadata.subject, Subject::Physics);
        assert_eq!(metadata.branch, "声学 (Acoustics)");
        assert_eq!(
            metadata.tags,
            &[
                "乐音 (musical tone)",
                "非乐音 (noise)",
                "声波 (sound wave)",
                "音高 (pitch)",
            ]
        );
        assert!(metadata.summary.contains("乐音"));
        assert!(metadata.summary.contains("非乐音"));
        assert!(metadata.summary.contains("8 个例子"));
        assert!(metadata.hint.contains("音叉"));
        assert!(metadata.hint.contains("小提琴"));
        assert!(metadata.hint.contains("长笛"));
        assert!(metadata.hint.contains("人声"));
        assert!(metadata.hint.contains("白噪声"));
        assert!(metadata.hint.contains("雷声"));
        assert!(metadata.hint.contains("粉笔"));
        assert!(metadata.hint.contains("玻璃"));
        assert!(metadata.hint.contains("旋转"));
        // Teaching note must explain both classes and their spectral character.
        for needle in [
            "乐音",
            "非乐音",
            "有规律",
            "周期性",
            "有确定",
            "音高",
            "波形",
            "周期性重复",
            "频谱",
            "分立",
            "基频",
            "整数倍谐波",
            "不规则",
            "无周期",
            "没有确定",
            "杂乱",
            "连续",
            "散布",
            "教学简化",
            "合成",
            "10 ms",
            "放慢",
            "固定随机种子",
            "不是",
            "录音",
            "物理",
        ] {
            assert!(metadata.note.contains(needle), "note is missing {needle:?}");
        }
        assert!(
            !metadata.note.contains('⁻'),
            "note must not use superscript minus"
        );
        assert!(!metadata.title.contains('⁻'));
        assert!(metadata.canvas_hint.contains("旋转视角"));
        assert!(!metadata.canvas_hint.contains('⁻'));

        let view = sim.initial_view().expect("initial view");
        assert!((view.yaw - 0.35).abs() < 1e-6, "yaw {}", view.yaw);
        assert!((view.pitch - 0.30).abs() < 1e-6, "pitch {}", view.pitch);
        assert!(
            (view.distance - 36.0).abs() < 1e-6,
            "distance {}",
            view.distance
        );
        assert_eq!(view.target, Vec3::new(0.0, 1.5, 0.8));

        let entry = descriptor();
        assert_eq!(entry.metadata, METADATA);
        let fresh = (entry.factory)();
        assert_eq!(fresh.metadata(), METADATA);
        let output = fresh.output();
        assert_eq!(readout(&output, EXAMPLE_LABEL), "音叉 (tuning fork)");
        assert!(output.inset.is_some());
        assert!(output.chart.is_some());
        assert!(output.histogram.is_some());
        assert!(output.panels.is_empty());
    }

    #[test]
    fn actions_cover_eight_examples_in_order_with_pinned_labels() {
        let sim = ToneVsNoiseSim::new();
        let specs = sim.actions();
        assert_eq!(specs.len(), Example::COUNT);
        let ids: Vec<&str> = specs.iter().map(|a| a.id).collect();
        assert_eq!(
            ids,
            vec![
                "tuning_fork",
                "violin",
                "flute",
                "voice",
                "white_noise",
                "thunder",
                "chalk",
                "glass",
            ]
        );
        let labels: Vec<&str> = specs.iter().map(|a| a.label).collect();
        assert_eq!(
            labels,
            vec![
                "音叉 (tuning fork)",
                "小提琴 (violin)",
                "长笛 (flute)",
                "人声「啊」 (voice)",
                "白噪声/沙沙声 (white noise)",
                "雷声 (thunder)",
                "粉笔刮黑板 (chalk on blackboard)",
                "玻璃破碎 (glass breaking)",
            ]
        );
        for (i, spec) in specs.iter().enumerate() {
            let info = Example::ALL[i].info();
            assert_eq!(spec.id, info.id);
            assert_eq!(spec.label, info.name);
            assert_eq!(spec.description, info.description);
            assert!(!spec.description.is_empty());
        }
        // Four tones first, then four noises.
        for spec in &specs[..4] {
            let example = Example::from_action_id(spec.id).expect("example");
            assert_eq!(example.info().kind, Kind::Tone);
        }
        for spec in &specs[4..] {
            let example = Example::from_action_id(spec.id).expect("example");
            assert_eq!(example.info().kind, Kind::Noise);
        }
        // The selected example always emits sound; there are no parameters.
        assert!(sim.sound().is_some());
        assert!(sim.param_set().specs().is_empty());
        assert_eq!(sim.active_actions(), vec!["tuning_fork"]);
    }

    #[test]
    fn kind_copy_is_pinned() {
        assert_eq!(Kind::Tone.label(), "乐音 (musical tone)");
        assert_eq!(Kind::Noise.label(), "非乐音 (noise)");
        assert_eq!(Kind::Tone.property(), "有规则振动 · 有确定音高");
        assert_eq!(Kind::Noise.property(), "不规则振动 · 没有确定音高");
        assert_eq!(Kind::Tone.waveform(), "有规则、周期性重复");
        assert_eq!(Kind::Noise.waveform(), "不规则、杂乱无章");
        assert_eq!(Kind::Tone.color(), COLOR_TONE);
        assert_eq!(Kind::Noise.color(), COLOR_NOISE);
        assert_eq!(Kind::Tone.light_color(), COLOR_TONE_LIGHT);
        assert_eq!(Kind::Noise.dark_color(), COLOR_NOISE_DARK);
        assert_ne!(Kind::Tone.color(), Kind::Noise.color());
    }

    #[test]
    fn default_output_has_pinned_readouts_and_structures() {
        let sim = make_sim("tuning_fork");
        let output = sim.output();
        assert_eq!(output.readouts.len(), 6);
        let pairs: Vec<(&str, &str)> = output
            .readouts
            .iter()
            .map(|r| (r.label.as_str(), r.value.as_str()))
            .collect();
        assert_eq!(
            pairs,
            vec![
                (EXAMPLE_LABEL, "音叉 (tuning fork)"),
                (KIND_LABEL, "乐音 (musical tone)"),
                (PITCH_LABEL, "440 Hz（有确定音高）"),
                (WAVEFORM_LABEL, "有规则、周期性重复"),
                (RULE_LABEL, RULE_TONE),
                (HOW_TO_LABEL, HOW_TO_TELL),
            ]
        );

        let chart = output.chart.clone().expect("chart");
        assert_eq!(chart.title, "波形示波器 (waveform)");
        assert_eq!(chart.x_label, "时间 (ms · 慢放)");
        assert_eq!(chart.y_range, Some((-1.1, 1.1)));
        assert!(chart.reference_lines.is_empty());
        assert_eq!(chart.series.len(), 1);
        assert_eq!(chart.series[0].name, "音叉 (tuning fork)");
        assert_eq!(chart.series[0].color, COLOR_TONE);
        assert!(!chart.series[0].dashed);
        assert_eq!(chart.series[0].points.len(), CHART_POINTS);

        let histogram = output.histogram.clone().expect("histogram");
        assert_eq!(histogram.title, "频谱 (spectrum)");
        assert_eq!(histogram.x_label, "频率 (Hz)");
        assert_eq!(histogram.y_label, "相对强度");
        assert_eq!(histogram.color, COLOR_TONE);
        assert_eq!(histogram.x_range, Some((0.0, 4000.0)));
        assert_eq!(histogram.y_range, Some((0.0, 1.05)));
        assert!(histogram.curves.is_empty());
        assert_eq!(histogram.bins.len(), 16);

        let inset = output.inset.clone().expect("inset");
        assert_eq!(inset.title, "乐音 vs 非乐音 (tone vs noise)");
        assert!(!inset.caption.is_empty());

        // Scene contains the tuning fork title, classification and property.
        let texts: Vec<&str> = output.scene.labels.iter().map(|l| l.text).collect();
        assert!(texts.contains(&"音叉 (tuning fork)"));
        assert!(texts.contains(&"乐音 (musical tone)"));
        assert!(texts.contains(&"有规则振动 · 有确定音高"));
        assert!(output.panels.is_empty());
    }

    #[test]
    fn all_eight_examples_switch_readouts_and_outputs() {
        let mut sim = ToneVsNoiseSim::new();
        let cases = [
            (
                "tuning_fork",
                "音叉 (tuning fork)",
                Kind::Tone,
                "440 Hz（有确定音高）",
                "当前例子：音叉 (tuning fork)",
            ),
            (
                "violin",
                "小提琴 (violin)",
                Kind::Tone,
                "440 Hz（有确定音高）",
                "当前例子：小提琴 (violin)",
            ),
            (
                "flute",
                "长笛 (flute)",
                Kind::Tone,
                "440 Hz（有确定音高）",
                "当前例子：长笛 (flute)",
            ),
            (
                "voice",
                "人声「啊」 (voice)",
                Kind::Tone,
                "220 Hz（有确定音高）",
                "当前例子：人声「啊」 (voice)",
            ),
            (
                "white_noise",
                "白噪声/沙沙声 (white noise)",
                Kind::Noise,
                "没有确定音高 (no definite pitch)",
                "当前例子：白噪声/沙沙声 (white noise)",
            ),
            (
                "thunder",
                "雷声 (thunder)",
                Kind::Noise,
                "没有确定音高 (no definite pitch)",
                "当前例子：雷声 (thunder)",
            ),
            (
                "chalk",
                "粉笔刮黑板 (chalk on blackboard)",
                Kind::Noise,
                "没有确定音高 (no definite pitch)",
                "当前例子：粉笔刮黑板 (chalk on blackboard)",
            ),
            (
                "glass",
                "玻璃破碎 (glass breaking)",
                Kind::Noise,
                "没有确定音高 (no definite pitch)",
                "当前例子：玻璃破碎 (glass breaking)",
            ),
        ];
        let mut previous_output: Option<SimOutput> = None;
        let mut seen_outputs: Vec<SimOutput> = Vec::new();
        for (id, name, kind, pitch, inset_label) in cases {
            sim.trigger_action(id).expect("select example");
            assert_eq!(sim.active_actions(), vec![id]);
            let output = sim.output();
            assert_eq!(readout(&output, EXAMPLE_LABEL), name);
            assert_eq!(readout(&output, KIND_LABEL), kind.label());
            assert_eq!(readout(&output, PITCH_LABEL), pitch);
            assert_eq!(readout(&output, WAVEFORM_LABEL), kind.waveform());
            assert_eq!(
                readout(&output, RULE_LABEL),
                if kind == Kind::Tone {
                    RULE_TONE
                } else {
                    RULE_NOISE
                }
            );
            assert_eq!(readout(&output, HOW_TO_LABEL), HOW_TO_TELL);

            let chart = output.chart.clone().expect("chart");
            assert_eq!(chart.series.len(), 1);
            assert_eq!(chart.series[0].name, name);
            assert_eq!(chart.series[0].color, kind.color());

            let histogram = output.histogram.clone().expect("histogram");
            assert_eq!(histogram.color, kind.color());
            assert_eq!(histogram.bins.len(), 16);
            for (b, bin) in histogram.bins.iter().enumerate() {
                assert!((bin.lo - b as f64 * 250.0).abs() < 1e-9);
                assert!((bin.hi - (b + 1) as f64 * 250.0).abs() < 1e-9);
                assert!(bin.value.is_finite() && (0.0..=1.0).contains(&bin.value));
            }

            let inset = output.inset.clone().expect("inset");
            assert!(
                inset.scene.labels.iter().any(|l| l.text == inset_label),
                "inset missing {inset_label}"
            );

            let texts: Vec<&str> = output.scene.labels.iter().map(|l| l.text).collect();
            assert!(texts.contains(&name), "scene missing {name}");
            assert!(texts.contains(&kind.label()));
            assert!(texts.contains(&kind.property()));

            if let Some(previous) = &previous_output {
                assert_ne!(previous, &output, "switching to {id} must change output");
            }
            assert!(
                !seen_outputs.contains(&output),
                "output for {id} collides with an earlier example"
            );
            seen_outputs.push(output.clone());
            previous_output = Some(output);
        }
        // Clicking the already-selected example is a harmless no-op.
        sim.trigger_action("glass").expect("same example no-op");
        assert_eq!(sim.active_actions(), vec!["glass"]);
        assert_eq!(
            readout(&sim.output(), EXAMPLE_LABEL),
            "玻璃破碎 (glass breaking)"
        );
    }

    #[test]
    fn unknown_action_is_rejected_without_mutating_state() {
        let mut sim = make_sim("violin");
        let before = sim.output();
        for bad in [
            "nope",
            "",
            "TuningFork",
            "TUNING_FORK",
            "piano",
            "white noise",
        ] {
            assert!(
                matches!(
                    sim.trigger_action(bad),
                    Err(SimError::UnknownAction(message)) if message == bad
                ),
                "should reject {bad:?}"
            );
        }
        assert_eq!(sim.active_actions(), vec!["violin"]);
        assert_eq!(sim.output(), before);
    }

    #[test]
    fn chart_waveform_matches_signal_and_animates_over_time() {
        for example in Example::ALL {
            let mut sim = ToneVsNoiseSim::new();
            sim.trigger_action(example.action_id()).expect("select");
            let output = sim.output();
            let chart = output.chart.expect("chart");
            assert_eq!(chart.series.len(), 1);
            let points = &chart.series[0].points;
            assert_eq!(points.len(), CHART_POINTS);
            assert!((points[0][0] - 0.0).abs() < 1e-12);
            assert!((points[CHART_POINTS - 1][0] - 10.0).abs() < 1e-12);
            for (i, point) in points.iter().enumerate() {
                let expected_x = WINDOW_MS * i as f64 / (CHART_POINTS - 1) as f64;
                assert!((point[0] - expected_x).abs() < 1e-9);
                let expected_y = sim.signals().sample(example, expected_x / 1000.0);
                assert!((point[1] - expected_y).abs() < 1e-12);
                assert!(
                    point[1].is_finite() && point[1].abs() <= 0.9,
                    "{example:?} point {point:?}"
                );
            }
            // Scroll animation changes the chart; it is deterministic for equal time.
            let at_zero = chart.clone();
            move_sim(&mut sim, 0.8);
            let later = sim.output().chart.expect("chart");
            assert_ne!(at_zero, later, "{example:?} chart must animate");
            let mut twin = ToneVsNoiseSim::new();
            twin.trigger_action(example.action_id()).expect("select");
            move_sim(&mut twin, 0.8);
            assert_eq!(twin.output().chart.expect("chart"), later);

            // Periodic tones keep their value one pitch period later in the chart.
            if let Some(f0) = signal::fundamental_hz(example) {
                let period = 1.0 / f0;
                let scroll = sim.scroll_seconds();
                let mut checked = 0;
                for point in &later.series[0].points {
                    let t = point[0] / 1000.0;
                    if t + period <= WINDOW_SECONDS + 1e-12 {
                        let expected = sim.signals().sample(example, t + period + scroll);
                        assert!(
                            (point[1] - expected).abs() < 1e-9,
                            "{example:?} periodicity at t={t}"
                        );
                        checked += 1;
                    }
                }
                assert!(checked > 100, "{example:?} few periodic samples: {checked}");
            }
        }
    }

    #[test]
    fn histogram_spreads_noise_and_concentrates_tones() {
        for example in Example::ALL {
            let sim = make_sim(example.action_id());
            let output = sim.output();
            let histogram = output.histogram.expect("histogram");
            assert_eq!(histogram.bins.len(), 16);
            assert!(
                histogram
                    .bins
                    .iter()
                    .all(|bin| { bin.value.is_finite() && (0.0..=1.0).contains(&bin.value) })
            );
            let bins: Vec<f64> = histogram.bins.iter().map(|b| b.value).collect();
            assert_eq!(bins.as_slice(), sim.signals().spectrum(example).as_slice());
            let max = bins.iter().fold(0.0_f64, |m, &v| m.max(v));
            assert!((max - 1.0).abs() < 1e-9, "{example:?} max {max}");

            let significant = bins.iter().filter(|&&v| v >= 0.20).count();
            let total: f64 = bins.iter().sum();
            let mut sorted = bins.clone();
            sorted.sort_by(|a, b| b.total_cmp(a));
            let top5: f64 = sorted.iter().take(5).sum();
            match example.info().kind {
                Kind::Tone => {
                    assert!(significant <= 5, "{example:?} significant {significant}");
                    assert!(
                        top5 / total >= 0.75,
                        "{example:?} top-5 fraction {}",
                        top5 / total
                    );
                }
                Kind::Noise => {
                    assert!(
                        significant >= 8,
                        "{example:?} significant {significant}: {bins:?}"
                    );
                    assert!(top5 / total < 0.85, "{example:?} too concentrated");
                }
            }
        }
    }

    #[test]
    fn reset_step_and_non_finite_time_are_safe() {
        let mut sim = make_sim("thunder");
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 0.0, -0.5] {
            sim.step(bad);
        }
        assert_eq!(sim.time, 0.0);
        sim.step(1e9);
        assert!((sim.time - 0.05).abs() < 1e-12);
        sim.step(0.02);
        assert!((sim.time - 0.07).abs() < 1e-12);
        assert!(sim.scroll_seconds().is_finite());
        assert!(sim.scroll_seconds() > 0.0);

        sim.reset(99);
        assert_eq!(sim.time, 0.0);
        assert_eq!(sim.example, Example::TuningFork);
        assert_eq!(sim.active_actions(), vec!["tuning_fork"]);
        assert_eq!(sim.output(), ToneVsNoiseSim::new().output());

        sim.step(f64::MAX);
        assert!((sim.time - 0.05).abs() < 1e-12);

        // A non-finite internal time must not leak into any output (read as t=0).
        sim.time = 0.0;
        let reference = sim.output();
        sim.time = f64::NAN;
        let nan_output = sim.output();
        assert_eq!(nan_output, reference);
        sim.time = f64::INFINITY;
        assert_eq!(sim.output(), reference);
        sim.time = f64::NEG_INFINITY;
        assert_eq!(sim.output(), reference);
        sim.time = 1e300;
        let huge = sim.output();
        let chart = huge.chart.expect("chart");
        assert!(chart.series[0].points.iter().all(|p| p[1].is_finite()));
        let histogram = huge.histogram.expect("histogram");
        assert!(histogram.bins.iter().all(|b| b.value.is_finite()));
    }

    #[test]
    fn output_is_deterministic_across_instances_and_time() {
        let mut a = ToneVsNoiseSim::new();
        let mut b = ToneVsNoiseSim::new();
        assert_eq!(a.output(), b.output());
        a.trigger_action("chalk").expect("chalk");
        b.trigger_action("chalk").expect("chalk");
        move_sim(&mut a, 1.3);
        move_sim(&mut b, 1.3);
        assert_eq!(a.output(), b.output());
        assert_eq!(a.scroll_seconds(), b.scroll_seconds());
        // NaN dt / negative dt never disturb the clock.
        let t = a.time;
        a.step(f64::NAN);
        a.step(-1.0);
        assert_eq!(a.time, t);
    }

    #[test]
    fn every_example_emits_sound_with_valid_gains() {
        for example in Example::ALL {
            let sim = make_sim(example.action_id());
            let sound = sim.sound().expect("every example makes sound");
            match example.info().kind {
                Kind::Tone => {
                    assert!(!sound.tones.is_empty(), "{example:?} needs tones");
                    assert!(sound.noise.is_empty(), "{example:?} must not emit noise");
                    let total: f32 = sound.tones.iter().map(|t| t.gain).sum();
                    assert!(
                        total > 0.1 && total <= 0.5,
                        "{example:?} total tone gain {total}"
                    );
                }
                Kind::Noise => {
                    assert!(sound.tones.is_empty(), "{example:?} must not emit tones");
                    assert_eq!(sound.noise.len(), 1, "{example:?} needs one noise channel");
                    let gain = sound.noise[0].gain;
                    assert!(
                        (0.15..=0.35).contains(&gain),
                        "{example:?} noise gain {gain}"
                    );
                }
            }
            for tone in &sound.tones {
                assert!(
                    tone.frequency.is_finite() && tone.frequency > 0.0,
                    "{example:?} bad frequency {}",
                    tone.frequency
                );
                assert!(
                    tone.gain.is_finite() && tone.gain > 0.0 && tone.gain <= 1.0,
                    "{example:?} bad tone gain {}",
                    tone.gain
                );
            }
            for noise in &sound.noise {
                assert!(
                    noise.gain.is_finite() && noise.gain > 0.0 && noise.gain <= 1.0,
                    "{example:?} bad noise gain {}",
                    noise.gain
                );
            }
        }
    }

    #[test]
    fn musical_examples_emit_their_harmonic_recipes() {
        let fork = make_sim("tuning_fork").sound().expect("sound");
        assert_eq!(fork.tones.len(), 1, "音叉只有一根 440 Hz 基频");
        assert!((fork.tones[0].frequency - 440.0).abs() < 1e-9);
        assert!(fork.tones[0].gain > 0.2);
        assert!(fork.noise.is_empty());

        let violin = make_sim("violin").sound().expect("sound");
        let flute = make_sim("flute").sound().expect("sound");
        assert!(
            violin.tones.len() > flute.tones.len(),
            "小提琴谐波应多于长笛: {} vs {}",
            violin.tones.len(),
            flute.tones.len()
        );
        for (i, tone) in violin.tones.iter().enumerate() {
            let harmonic = (i + 1) as f64;
            assert!(
                (tone.frequency - 440.0 * harmonic).abs() < 1e-9,
                "violin harmonic {harmonic}: {}",
                tone.frequency
            );
        }
        assert_eq!(flute.tones.len(), 3);
        assert!((flute.tones[0].frequency - 440.0).abs() < 1e-9);
        // The fundamental is the strongest partial in every 440 Hz example.
        for sound in [&fork, &violin, &flute] {
            let max = sound.tones.iter().map(|t| t.gain).fold(0.0_f32, f32::max);
            assert!((sound.tones[0].gain - max).abs() < 1e-6);
            assert!(sound.noise.is_empty());
        }

        let voice = make_sim("voice").sound().expect("sound");
        assert!(
            (voice.tones[0].frequency - 220.0).abs() < 1e-9,
            "人声基频应为 220 Hz，实际 {}",
            voice.tones[0].frequency
        );
        assert!(voice.tones.len() >= 8, "人声应含丰富谐波");
        for (i, tone) in voice.tones.iter().enumerate() {
            let harmonic = (i + 1) as f64;
            assert!((tone.frequency - 220.0 * harmonic).abs() < 1e-9);
        }
        assert!(voice.noise.is_empty());
    }

    #[test]
    fn noise_examples_emit_a_matching_noise_kind() {
        let cases = [
            ("white_noise", NoiseKind::White),
            ("thunder", NoiseKind::LowPass),
            ("chalk", NoiseKind::HighPass),
            ("glass", NoiseKind::SparseImpulses),
        ];
        for (id, kind) in cases {
            let sound = make_sim(id).sound().expect("sound");
            assert!(sound.tones.is_empty(), "{id} must emit no tones");
            assert_eq!(sound.noise.len(), 1, "{id} needs exactly one noise");
            assert_eq!(sound.noise[0].kind, kind, "{id} noise kind");
            assert!(
                (0.15..=0.35).contains(&sound.noise[0].gain),
                "{id} gain {}",
                sound.noise[0].gain
            );
        }
    }

    #[test]
    fn sound_tracks_the_selected_example_and_is_deterministic() {
        let mut sim = ToneVsNoiseSim::new();
        let fork = sim.sound().expect("default sound");
        assert!(!fork.tones.is_empty());
        // Time and seed do not change the pure sound recipe.
        move_sim(&mut sim, 1.7);
        assert_eq!(sim.sound().as_ref(), Some(&fork), "音叉发声与时间无关");
        let mut twin = ToneVsNoiseSim::new();
        twin.reset(4242);
        assert_eq!(twin.sound(), Some(fork.clone()), "相同例子发声相同");

        let mut seen: Vec<SoundState> = Vec::new();
        for example in Example::ALL {
            sim.trigger_action(example.action_id()).expect("select");
            let sound = sim.sound().expect("sound");
            assert!(
                !seen.contains(&sound),
                "{example:?} sound collides with an earlier example"
            );
            seen.push(sound);
        }
        // Switching to a noise example replaces the tones with noise.
        sim.trigger_action("white_noise").expect("white noise");
        let noise = sim.sound().expect("noise sound");
        assert!(noise.tones.is_empty());
        assert_eq!(noise.noise.len(), 1);
        assert_eq!(noise.noise[0].kind, NoiseKind::White);
        sim.trigger_action("tuning_fork").expect("tuning fork");
        assert_eq!(sim.sound(), Some(fork));
    }
}
