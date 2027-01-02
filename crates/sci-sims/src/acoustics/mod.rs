//! Acoustics: 琴键与声波 (piano keys and sound waves).
//!
//! A realistic three-octave piano keyboard (C3–B5, 36 keys: 21 white + 15
//! playable black keys) lies flat on the z = 0 plane and extends along +y.
//! Pressing a key with the primary pointer on the 3D canvas holds its pure
//! tone (sinking and lighting the key); dragging to another key switches the
//! tone, and releasing stops it with a spring rebound. The bottom chart always
//! draws the slow-motion traveling waveform (including while a key is held);
//! when two or more tones sound, the summed waveform is drawn as a white
//! dashed line over the colored component lines. 「播放歌曲」 performs the
//! melody + low-octave chord accompaniment of 《We Wish You a Merry Christmas》
//! from a pinned score table while the keys in their real octaves light up.

use std::f64::consts::{PI, TAU};

use crate::SimDescriptor;
use sci_core::{
    ActionSpec, CameraPreset, Chart, Label, Line, ParamSet, PointerPhase, Polygon, Readout, Rgba,
    Scene3D, Series, Shadow, SimError, SimMetadata, SimOutput, Simulation, SoundState, Subject,
    Tone, Vec3,
};

pub(crate) const METADATA: SimMetadata = SimMetadata {
    id: "sound_waves",
    title: "琴键与声波 (Piano & Sound Waves)",
    subject: Subject::Physics,
    branch: "声学 (Acoustics)",
    tags: &["声波 (sound wave)", "频率 (frequency)", "和弦 (chord)"],
    summary: "一架 3 个八度（C3–B5）的钢琴键盘，21 个白键 + 15 个黑键直接画在主画面上：按住白键或黑键就发出对应音高的纯音，松开即停，底部示波器同步画出它的声波波形 (waveform)。按住拖到别的键可以换音；黑键（C# D# F# G# A#）按真实钢琴的 2-3 分组排列在白键之间。点「播放歌曲」听《We Wish You a Merry Christmas》的旋律（G4–F5）和低八度和弦伴奏（C3–B3），琴键会按真实八度亮起来；几个音同时响就是和弦 (chord)，看看几条正弦波怎样叠加。",
    hint: "直接在主画面上点按琴键（按住响、松开停）：3 个八度 C3–B5 共 36 个键，白键 21 个、黑键 15 个，每个键发出一个固定音高 (pitch) 的纯音 (pure tone)；按住琴键不松，拖到相邻的键可以滑过去换音。底部示波器始终用固定 10 ms 窗口画慢放的行波：窗口一样宽，音越高波长越短、周期数越多（C3 约 1.3 个周期、C4 约 2.6、C5 约 5.2、B5 约 9.9），按住不同的键一眼就能看出波长/频率的差别；几个音同时响（比如播放歌曲的和弦伴奏 + 旋律）时，叠加的总波形用白色虚线画在几条彩色分量曲线上！按「播放歌曲」听《We Wish You a Merry Christmas》的旋律 + 低八度和弦伴奏，键盘上的琴键会按真实八度跟着亮；再点一次「停止播放」停止。",
    note: "小知识：声音是物体振动产生的波。音高 (pitch) 由频率 (frequency) 决定——C4 约 261.6 Hz、A4 = 440 Hz（每高一个八度频率翻倍）；空气中声速约 340 m/s，波长 λ = 340 ÷ f：频率越高，波长越短（所以高音的音符在音阶里「挤得越近」）。真实钢琴有 88 个键，这里做了 3 个八度 C3–B5（MIDI 48–83）：白键唱 C D E F G A B，黑键是升高的半音 C# D# F# G# A#，按 2-3 分组夹在相邻白键之间（E–F、B–C 之间没有黑键）。几个音同时响时，波形就是它们的正弦波相加（叠加原理）——这就是和弦 (chord) 的波形看起来更复杂的原因：图上把叠加的总波形画成白色虚线，几条分量画成彩色实线；和弦读数按所有正在响的音的音级（同音名跨八度算一个）恰好组成 C / Dm / Em / F / G / Am 三和弦时给出名称，其余显示「未识别」。歌曲《We Wish You a Merry Christmas》的旋律在 G4–F5，和弦伴奏在低八度的 C3–B3：播放时用真实音高，3 个八度的键盘按实际八度点亮对应的琴键。教学简化：真实钢琴的每个音还带有许多泛音 (overtones)，听起来更饱满；这里一律用纯正弦 (pure sine) 示意。图上的波都放慢了才看得清：示波器用固定 10 ms 窗口（所有键共用同一时间尺度），空间频率用真实音高，所以按住不同键时波长/疏密明显不同（音越高周期越多）；按住琴键时也仍是行波；画面上连音的起止（包络）也放慢了，方便看清楚。",
    canvas_hint: "左键按琴键（按住响 · 松开停） · Shift/右键拖拽旋转视角 · 滚轮缩放 · 双击复位",
};

/// Catalog entry for the piano & sound waves simulation.
pub fn descriptor() -> SimDescriptor {
    SimDescriptor {
        metadata: METADATA,
        factory: || Box::new(PianoWaveSim::new()),
    }
}

const ACTION_PLAY_SONG: &str = "play_song";
const LABEL_PLAY: &str = "播放歌曲";
const LABEL_STOP: &str = "停止播放";
const PLAY_DESCRIPTION: &str =
    "按谱子播放《We Wish You a Merry Christmas》：主旋律 + 低八度和弦伴奏（再点一次停止）";
pub(crate) const BEAT_SECONDS: f64 = 0.6;
const SONG_BEATS: f64 = 25.0;
const SONG_SECONDS: f64 = SONG_BEATS * BEAT_SECONDS; // 15.0
const NOTE_GAP: f64 = 0.06;
const MIN_GATE: f64 = 0.1;
const ATTACK_SECS: f64 = 0.015;
const RELEASE_SECS: f64 = 0.025;
/// 显示包络的慢放倍数：起音 15 ms -> 画面上约 300 ms、释放 25 ms -> 约 500 ms
/// （音频侧不受影响，真实发声时间不变）。
const ENVELOPE_SLOWMO: f64 = 20.0;
const KEY_GAIN: f64 = 0.30;
const MELODY_GAIN: f64 = 0.30;
const CHORD_GAIN: f64 = 0.15;
/// 示波器窗口长度（秒）：所有键共用同一固定时间尺度，音越高波长越短、周期越多
/// （C3 ≈ 1.31 个周期、C4 ≈ 2.62、C5 ≈ 5.23、B5 ≈ 9.88）。
const WAVE_WINDOW_SECONDS: f64 = 0.010;
/// 慢速行波的相位速率（Hz）：相位每秒推进 0.25 圈，波峰每 4 秒走过一个波长。
const SLOW_PHASE_HZ: f64 = 0.25;
const WAVE_POINTS: usize = 181;
const COLOR_TOTAL: Rgba = Rgba::rgb(56, 189, 248);
/// 多个音同时响时叠加总波形的颜色（白色虚线）。
const COLOR_SUM: Rgba = Rgba::rgb(255, 255, 255);
const COLOR_COMPONENTS: [Rgba; 4] = [
    Rgba::rgb(251, 191, 36),
    Rgba::rgb(167, 243, 208),
    Rgba::rgb(244, 114, 182),
    Rgba::rgb(196, 181, 253),
];
const COLOR_SILENCE: Rgba = Rgba::rgb(148, 163, 184);

// ---- 36 键（3 个八度 C3–B5）键盘模型 ----

/// 最低音 C3 的 MIDI 号。
const FIRST_MIDI: u8 = 48;
/// 最高音 B5 的 MIDI 号。
const LAST_MIDI: u8 = 83;
/// 总键数：MIDI 48..=83（键下标 = midi − FIRST_MIDI）。
const KEY_COUNT: usize = 36;
const WHITE_COUNT: usize = 21;
/// 白键宽、相邻白键缝、白键长（纵深，沿 +y）、白键顶面高。
const WHITE_W: f32 = 5.6;
const WHITE_GAP: f32 = 0.15;
const WHITE_STEP: f32 = WHITE_W + WHITE_GAP; // 5.75
const WHITE_LEN: f32 = 30.0;
const WHITE_TOP: f32 = 1.2;
/// 黑键宽、长（靠后一侧：y 从 12 到 30）、顶面高（比白键高 1.4）。
const BLACK_W: f32 = 3.4;
const BLACK_LEN: f32 = 18.0;
const BLACK_Y0: f32 = WHITE_LEN - BLACK_LEN; // 12.0
const BLACK_TOP: f32 = 2.6;
/// 黑键中心相对白键缝的偏移（真实钢琴：C#/F# 略靠左、D#/A# 略靠右、G# 居中）。
const BLACK_SHIFT: f32 = 0.35;
const KEYBOARD_WIDTH: f32 = WHITE_COUNT as f32 * WHITE_STEP - WHITE_GAP; // 120.6
const X_LEFT: f32 = -KEYBOARD_WIDTH / 2.0; // -60.3
/// 手动按下的键顶面下沉量（白键 1.2 -> 0.75，黑键 2.6 -> 2.15）。
const PRESS_DIP: f32 = 0.45;
const SPRING_SECS: f64 = 0.18;
/// 描边细线宽度（世界单位；渲染时至少约 0.5 px）。
const KEY_EDGE_WIDTH: f32 = 0.10;
/// 描边线沿键面外法线抬一点点，避免与共面多边形在画家算法里打平被盖住。
const EDGE_LIFT_Z: f32 = 0.05;
const EDGE_LIFT_Y: f32 = 0.05;
/// 默认视角到目标的距离：pitch 0.85 下把 120.6 宽的键盘完整放进 800×600（约跨 50% 宽）。
const INITIAL_DISTANCE: f32 = 230.0;
/// 标签位置：白键字母在键前端 y≈2、C 键八度标号 y≈3，略高于键面。
const KEY_LABEL_Y: f32 = 2.0;
const C_LABEL_Y: f32 = 3.0;
const LABEL_LIFT: f32 = 0.6;

const COLOR_KEY_WHITE: Rgba = Rgba::rgb(250, 248, 240);
const COLOR_KEY_BLACK: Rgba = Rgba::rgb(30, 30, 34);
const COLOR_KEY_ACTIVE: Rgba = Rgba::rgb(59, 130, 246);
const COLOR_KEY_EDGE: Rgba = Rgba::rgb(30, 41, 59);
const COLOR_KEY_TEXT_DARK: Rgba = Rgba::rgb(30, 41, 59);
const COLOR_KEY_TEXT_LIT: Rgba = Rgba::rgb(255, 255, 255);

/// 白键音名字母（每八度 7 个）。
const KEY_LETTERS: [&str; 7] = ["C", "D", "E", "F", "G", "A", "B"];

/// 36 个键的名字：C3 C#3 D3 … B5（下标 = midi − 48）。
pub(crate) const KEY_NAMES: [&str; KEY_COUNT] = [
    "C3", "C#3", "D3", "D#3", "E3", "F3", "F#3", "G3", "G#3", "A3", "A#3", "B3", "C4", "C#4", "D4",
    "D#4", "E4", "F4", "F#4", "G4", "G#4", "A4", "A#4", "B4", "C5", "C#5", "D5", "D#5", "E5", "F5",
    "F#5", "G5", "G#5", "A5", "A#5", "B5",
];

/// 一个键的轴对齐包围盒（静止姿态，世界坐标；用于射线拾取）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct KeyBox {
    pub(crate) key: usize,
    pub(crate) x0: f32,
    pub(crate) x1: f32,
    pub(crate) y0: f32,
    pub(crate) y1: f32,
    pub(crate) z0: f32,
    pub(crate) z1: f32,
}

fn key_midi(key: usize) -> u8 {
    FIRST_MIDI + key as u8
}

fn key_pitch_class(key: usize) -> u8 {
    key_midi(key) % 12
}

/// 键是否黑键：音级为 1/3/6/8/10（C# D# F# G# A#）。
fn is_black_key(key: usize) -> bool {
    matches!(key_pitch_class(key), 1 | 3 | 6 | 8 | 10)
}

/// 白键从左到右的序号（0..21）。
fn white_ordinal(key: usize) -> usize {
    (0..key).filter(|&k| !is_black_key(k)).count()
}

/// 黑键中心相对白键缝的横向偏移：C#/F# 靠左、D#/A# 靠右、G# 居中。
fn black_shift(pc: u8) -> f32 {
    match pc {
        1 | 6 => -BLACK_SHIFT,
        3 | 10 => BLACK_SHIFT,
        _ => 0.0,
    }
}

fn layout_box(key: usize) -> KeyBox {
    if is_black_key(key) {
        // 黑键跨在下方白键（midi − 1）与上方白键（midi + 1）的缝上。
        let lower_white = white_ordinal(key - 1);
        let boundary = X_LEFT + (lower_white + 1) as f32 * WHITE_STEP - WHITE_GAP / 2.0;
        let center = boundary + black_shift(key_pitch_class(key));
        KeyBox {
            key,
            x0: center - BLACK_W / 2.0,
            x1: center + BLACK_W / 2.0,
            y0: BLACK_Y0,
            y1: WHITE_LEN,
            z0: 0.0,
            z1: BLACK_TOP,
        }
    } else {
        let w = white_ordinal(key);
        let x0 = X_LEFT + w as f32 * WHITE_STEP;
        KeyBox {
            key,
            x0,
            x1: x0 + WHITE_W,
            y0: 0.0,
            y1: WHITE_LEN,
            z0: 0.0,
            z1: WHITE_TOP,
        }
    }
}

/// 36 个键的包围盒（键下标顺序 = 半音顺序 C3..B5）。
fn key_boxes() -> [KeyBox; KEY_COUNT] {
    std::array::from_fn(layout_box)
}

/// 射线与 AABB 相交的最近正 `t`（slab 法）；不相交返回 None。
fn ray_aabb(origin: Vec3, dir: Vec3, b: &KeyBox) -> Option<f32> {
    let mut tmin = f32::NEG_INFINITY;
    let mut tmax = f32::INFINITY;
    for (o, d, lo, hi) in [
        (origin.x, dir.x, b.x0, b.x1),
        (origin.y, dir.y, b.y0, b.y1),
        (origin.z, dir.z, b.z0, b.z1),
    ] {
        if d.abs() < 1e-8 {
            if o < lo || o > hi {
                return None;
            }
        } else {
            let inv = 1.0 / d;
            let mut t0 = (lo - o) * inv;
            let mut t1 = (hi - o) * inv;
            if t0 > t1 {
                std::mem::swap(&mut t0, &mut t1);
            }
            tmin = tmin.max(t0);
            tmax = tmax.min(t1);
            if tmin > tmax {
                return None;
            }
        }
    }
    if tmax < 0.0 {
        return None;
    }
    Some(if tmin >= 0.0 { tmin } else { tmax })
}

/// 射线拾取：返回最近命中的键；黑键与白键重叠处（黑键顶面更高、更近）命中黑键。
fn pick_key(origin: Vec3, dir: Vec3) -> Option<usize> {
    if !origin.is_finite() || !dir.is_finite() || dir.length_squared() < 1e-12 {
        return None;
    }
    let boxes = key_boxes();
    let mut best: Option<(f32, usize)> = None;
    for b in &boxes {
        let Some(t) = ray_aabb(origin, dir, b) else {
            continue;
        };
        if t <= 0.0 {
            continue;
        }
        let better = match best {
            None => true,
            Some((bt, bkey)) => {
                t < bt - 1e-6
                    || ((t - bt).abs() <= 1e-6 && is_black_key(b.key) && !is_black_key(bkey))
            }
        };
        if better {
            best = Some((t, b.key));
        }
    }
    best.map(|(_, key)| key)
}

/// 一条谱面音的角色：手动琴键 / 旋律 / 和弦伴奏。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ToneRole {
    Key,
    Melody,
    Chord,
}

/// 谱面里的一个音符事件（旋律表用）。
#[derive(Debug, Clone, Copy)]
pub(crate) struct SongEvent {
    pub(crate) midi: u8,
    pub(crate) start_beats: f64,
    pub(crate) dur_beats: f64,
    pub(crate) role: ToneRole,
}

/// 一个和弦的定义（何时开始、持续几拍、由哪三个音组成）。
#[derive(Debug, Clone, Copy)]
pub(crate) struct ChordDef {
    pub(crate) name: &'static str,
    pub(crate) label: &'static str,
    pub(crate) midis: [u8; 3],
    pub(crate) start_beats: f64,
    pub(crate) dur_beats: f64,
}

/// 日志里的一条音：何时发声、何时停（None = 还在响）。
#[derive(Debug, Clone, Copy)]
struct ToneRecord {
    frequency: f64,
    gain: f64,
    name: &'static str,
    /// 键下标 0..36（= midi − FIRST_MIDI）。
    key: usize,
    /// MIDI 音号（和弦按音级 mod 12 识别）。
    midi: u8,
    role: ToneRole,
    start: f64,
    stop: Option<f64>,
}

/// 《We Wish You a Merry Christmas》主旋律（G 调起句，G4–F5）。
const MELODY_EVENTS: [SongEvent; 30] = [
    SongEvent {
        midi: 67,
        start_beats: 0.0,
        dur_beats: 1.0,
        role: ToneRole::Melody,
    },
    SongEvent {
        midi: 72,
        start_beats: 1.0,
        dur_beats: 1.0,
        role: ToneRole::Melody,
    },
    SongEvent {
        midi: 72,
        start_beats: 2.0,
        dur_beats: 0.5,
        role: ToneRole::Melody,
    },
    SongEvent {
        midi: 74,
        start_beats: 2.5,
        dur_beats: 0.5,
        role: ToneRole::Melody,
    },
    SongEvent {
        midi: 72,
        start_beats: 3.0,
        dur_beats: 0.5,
        role: ToneRole::Melody,
    },
    SongEvent {
        midi: 71,
        start_beats: 3.5,
        dur_beats: 0.5,
        role: ToneRole::Melody,
    },
    SongEvent {
        midi: 69,
        start_beats: 4.0,
        dur_beats: 1.0,
        role: ToneRole::Melody,
    },
    SongEvent {
        midi: 69,
        start_beats: 5.0,
        dur_beats: 1.0,
        role: ToneRole::Melody,
    },
    SongEvent {
        midi: 69,
        start_beats: 6.0,
        dur_beats: 1.0,
        role: ToneRole::Melody,
    },
    SongEvent {
        midi: 74,
        start_beats: 7.0,
        dur_beats: 1.0,
        role: ToneRole::Melody,
    },
    SongEvent {
        midi: 74,
        start_beats: 8.0,
        dur_beats: 0.5,
        role: ToneRole::Melody,
    },
    SongEvent {
        midi: 76,
        start_beats: 8.5,
        dur_beats: 0.5,
        role: ToneRole::Melody,
    },
    SongEvent {
        midi: 74,
        start_beats: 9.0,
        dur_beats: 0.5,
        role: ToneRole::Melody,
    },
    SongEvent {
        midi: 72,
        start_beats: 9.5,
        dur_beats: 0.5,
        role: ToneRole::Melody,
    },
    SongEvent {
        midi: 71,
        start_beats: 10.0,
        dur_beats: 1.0,
        role: ToneRole::Melody,
    },
    SongEvent {
        midi: 67,
        start_beats: 11.0,
        dur_beats: 1.0,
        role: ToneRole::Melody,
    },
    SongEvent {
        midi: 67,
        start_beats: 12.0,
        dur_beats: 1.0,
        role: ToneRole::Melody,
    },
    SongEvent {
        midi: 76,
        start_beats: 13.0,
        dur_beats: 1.0,
        role: ToneRole::Melody,
    },
    SongEvent {
        midi: 76,
        start_beats: 14.0,
        dur_beats: 0.5,
        role: ToneRole::Melody,
    },
    SongEvent {
        midi: 77,
        start_beats: 14.5,
        dur_beats: 0.5,
        role: ToneRole::Melody,
    },
    SongEvent {
        midi: 76,
        start_beats: 15.0,
        dur_beats: 0.5,
        role: ToneRole::Melody,
    },
    SongEvent {
        midi: 74,
        start_beats: 15.5,
        dur_beats: 0.5,
        role: ToneRole::Melody,
    },
    SongEvent {
        midi: 72,
        start_beats: 16.0,
        dur_beats: 1.0,
        role: ToneRole::Melody,
    },
    SongEvent {
        midi: 69,
        start_beats: 17.0,
        dur_beats: 1.0,
        role: ToneRole::Melody,
    },
    SongEvent {
        midi: 67,
        start_beats: 18.0,
        dur_beats: 0.5,
        role: ToneRole::Melody,
    },
    SongEvent {
        midi: 67,
        start_beats: 18.5,
        dur_beats: 0.5,
        role: ToneRole::Melody,
    },
    SongEvent {
        midi: 69,
        start_beats: 19.0,
        dur_beats: 1.0,
        role: ToneRole::Melody,
    },
    SongEvent {
        midi: 74,
        start_beats: 20.0,
        dur_beats: 1.0,
        role: ToneRole::Melody,
    },
    SongEvent {
        midi: 71,
        start_beats: 21.0,
        dur_beats: 1.0,
        role: ToneRole::Melody,
    },
    SongEvent {
        midi: 72,
        start_beats: 22.0,
        dur_beats: 3.0,
        role: ToneRole::Melody,
    },
];

/// 和弦伴奏表：与旋律小节对齐，逐小节铺满整首歌。
const CHORD_DEFS: [ChordDef; 10] = [
    ChordDef {
        name: "C",
        label: "C 大三和弦 (C major)",
        midis: [48, 52, 55],
        start_beats: 0.0,
        dur_beats: 1.0,
    },
    ChordDef {
        name: "C",
        label: "C 大三和弦 (C major)",
        midis: [48, 52, 55],
        start_beats: 1.0,
        dur_beats: 3.0,
    },
    ChordDef {
        name: "F",
        label: "F 大三和弦 (F major)",
        midis: [48, 53, 57],
        start_beats: 4.0,
        dur_beats: 3.0,
    },
    ChordDef {
        name: "Dm",
        label: "D 小三和弦 (D minor)",
        midis: [50, 53, 57],
        start_beats: 7.0,
        dur_beats: 3.0,
    },
    ChordDef {
        name: "G",
        label: "G 大三和弦 (G major)",
        midis: [50, 55, 59],
        start_beats: 10.0,
        dur_beats: 3.0,
    },
    ChordDef {
        name: "Em",
        label: "E 小三和弦 (E minor)",
        midis: [52, 55, 59],
        start_beats: 13.0,
        dur_beats: 3.0,
    },
    ChordDef {
        name: "Am",
        label: "A 小三和弦 (A minor)",
        midis: [48, 52, 57],
        start_beats: 16.0,
        dur_beats: 3.0,
    },
    ChordDef {
        name: "Dm",
        label: "D 小三和弦 (D minor)",
        midis: [50, 53, 57],
        start_beats: 19.0,
        dur_beats: 2.0,
    },
    ChordDef {
        name: "G",
        label: "G 大三和弦 (G major)",
        midis: [50, 55, 59],
        start_beats: 21.0,
        dur_beats: 1.0,
    },
    ChordDef {
        name: "C",
        label: "C 大三和弦 (C major)",
        midis: [48, 52, 55],
        start_beats: 22.0,
        dur_beats: 3.0,
    },
];

/// 十二平均律：midi 69 = A4 = 440 Hz，每半音 × 2^(1/12)。
fn note_frequency(midi: u8) -> f64 {
    440.0 * 2.0_f64.powf((f64::from(midi) - 69.0) / 12.0)
}

/// midi 音号 -> 键名（覆盖 C3–B5；范围外 "?"）。
fn note_name(midi: u8) -> &'static str {
    if (FIRST_MIDI..=LAST_MIDI).contains(&midi) {
        KEY_NAMES[(midi - FIRST_MIDI) as usize]
    } else {
        "?"
    }
}

/// MIDI 音号 -> 键下标（0..36）。歌曲音高全部在 C3–B5 内。
fn key_index_for_midi(midi: u8) -> usize {
    (midi - FIRST_MIDI) as usize
}

/// 一拍的时值减去一点点音缝（让相邻音听得出分开），但有最短闸门。
fn gate_len(dur_beats: f64) -> f64 {
    (dur_beats * BEAT_SECONDS - NOTE_GAP).max(MIN_GATE)
}

/// 单条音在时刻 `t` 的**显示**包络因子（起音 × 释放 × 增益）。
///
/// 起音/释放段按 [`ENVELOPE_SLOWMO`] 拉长（等价于把时间按 `time / 20` 求值：
/// 起音 15 ms -> 画面上 300 ms，释放 25 ms -> 500 ms），音的开始/停止时刻仍按真实时间；
/// 音频侧只看 [`Simulation::sound`]，不受影响。
fn tone_envelope(record: &ToneRecord, t: f64) -> f64 {
    if t < record.start {
        return 0.0;
    }
    let age = (t - record.start) / ENVELOPE_SLOWMO;
    let attack = if age < ATTACK_SECS {
        0.5 * (1.0 - (PI * age / ATTACK_SECS).cos())
    } else {
        1.0
    };
    let release = match record.stop {
        Some(stop) => {
            let left = (stop + RELEASE_SECS * ENVELOPE_SLOWMO - t) / ENVELOPE_SLOWMO;
            if left <= 0.0 {
                0.0
            } else if left < RELEASE_SECS {
                0.5 * (1.0 - (PI * left / RELEASE_SECS).cos())
            } else {
                1.0
            }
        }
        None => 1.0,
    };
    record.gain * attack.min(release)
}

/// 慢速行波在窗口位置 `x_ms`（毫秒）处的取值，采样时刻是真实时间 `time`：
///
/// ```text
/// value(x) = gain · env(time) · sin(TAU · f · (x_ms / 1000) − TAU · SLOW_PHASE_HZ · time)
/// ```
///
/// - **空间频率用真实频率 f** -> 波长在屏幕上 正比于 1/f，音高差异依然看得见；
/// - **相位随时间单调推进** -> 波峰单向缓慢横移（每 4 秒走过一个波长）；
/// - **幅度取显示包络**（起音/释放按 [`ENVELOPE_SLOWMO`] 放慢）-> 起音与释放在图上看得见。
fn traveling_value(record: &ToneRecord, x_ms: f64, time: f64) -> f64 {
    let phase = TAU * SLOW_PHASE_HZ * time;
    tone_envelope(record, time) * (TAU * record.frequency * (x_ms / 1000.0) - phase).sin()
}

/// 波形窗口里的 181 个采样点（x 为毫秒，采样时刻固定）。
fn series_points(window: f64, sample: impl Fn(f64) -> f64) -> Vec<[f64; 2]> {
    (0..WAVE_POINTS)
        .map(|i| {
            let x = i as f64 * window * 1000.0 / (WAVE_POINTS - 1) as f64;
            [x, sample(x)]
        })
        .collect()
}

/// 松开琴键后的回弹曲线 u(r)，r 为松开后经过的时间占 [`SPRING_SECS`] 的比例（ in  [0,1]）：
/// u(0) = 0（键顶仍在按下位置）、u(0.5) = 1.2（轻微过冲）、u(1) = 1（停在静止高度）；
/// 峰值 ≈1.2008 @ r ≈ 0.516。u 在 [0,1] 上连续，从 0 连续上升（无跳变）。
fn spring_u(r: f64) -> f64 {
    1.0 - (1.0 - r).powi(2) + 0.9 * (1.0 - r) * (PI * r).sin()
}

/// 六个三和弦按音级集合（mod 12 去重）的标签；不是恰好三和弦返回 None。
fn chord_label_for_tones(tones: &[ToneRecord]) -> Option<&'static str> {
    let mut present = [false; 12];
    for t in tones {
        present[(t.midi % 12) as usize] = true;
    }
    let mut classes = Vec::with_capacity(12);
    for (pc, &on) in present.iter().enumerate() {
        if on {
            classes.push(pc as u8);
        }
    }
    let name = match classes.as_slice() {
        [0, 4, 7] => "C",
        [2, 5, 9] => "Dm",
        [4, 7, 11] => "Em",
        [0, 5, 9] => "F",
        [2, 7, 11] => "G",
        [0, 4, 9] => "Am",
        _ => return None,
    };
    CHORD_DEFS.iter().find(|c| c.name == name).map(|c| c.label)
}

fn push_quad(scene: &mut Scene3D, corners: [Vec3; 4], color: Rgba) {
    scene.polygons.push(Polygon {
        corners: corners.to_vec(),
        color,
    });
}

/// 朝向 −y 的正面四边形（y = y_face，z 从 0 到 z1）。
fn push_front(scene: &mut Scene3D, x0: f32, x1: f32, y_face: f32, z0: f32, z1: f32, color: Rgba) {
    push_quad(
        scene,
        [
            Vec3::new(x0, y_face, z0),
            Vec3::new(x1, y_face, z0),
            Vec3::new(x1, y_face, z1),
            Vec3::new(x0, y_face, z1),
        ],
        color,
    );
}

/// 朝向 −x 的左侧面（x = x_face，y 从 y0 到 y1）。
fn push_left(scene: &mut Scene3D, x_face: f32, y0: f32, y1: f32, z0: f32, z1: f32, color: Rgba) {
    push_quad(
        scene,
        [
            Vec3::new(x_face, y0, z0),
            Vec3::new(x_face, y0, z1),
            Vec3::new(x_face, y1, z1),
            Vec3::new(x_face, y1, z0),
        ],
        color,
    );
}

/// 朝向 +x 的右侧面（x = x_face，y 从 y0 到 y1）。
fn push_right(scene: &mut Scene3D, x_face: f32, y0: f32, y1: f32, z0: f32, z1: f32, color: Rgba) {
    push_quad(
        scene,
        [
            Vec3::new(x_face, y0, z0),
            Vec3::new(x_face, y1, z0),
            Vec3::new(x_face, y1, z1),
            Vec3::new(x_face, y0, z1),
        ],
        color,
    );
}

fn push_edge(scene: &mut Scene3D, from: Vec3, to: Vec3) {
    scene.lines.push(Line {
        from,
        to,
        color: COLOR_KEY_EDGE,
        width: KEY_EDGE_WIDTH,
        dashed: false,
    });
}

/// 琴键与声波模拟。
pub struct PianoWaveSim {
    time: f64,
    /// 手动按住的那一个键（一次最多一个）。
    held_key: Option<usize>,
    /// 每个键松开的时刻（弹簧回弹动画）。
    key_released_at: [Option<f64>; KEY_COUNT],
    song: Option<f64>,
    /// 歌曲起播时刻（固定不变）：闸门时间由它推出，不随 `time − elapsed` 的
    /// 浮点漂移而变，去重/收尾才能用精确相等比较。
    song_origin: f64,
    tone_log: Vec<ToneRecord>,
    actions: Vec<ActionSpec>,
    params: ParamSet,
}

impl Default for PianoWaveSim {
    fn default() -> Self {
        Self::new()
    }
}

impl PianoWaveSim {
    pub fn new() -> Self {
        let actions = vec![ActionSpec {
            id: ACTION_PLAY_SONG,
            label: LABEL_PLAY,
            description: PLAY_DESCRIPTION,
        }];
        Self {
            time: 0.0,
            held_key: None,
            key_released_at: [None; KEY_COUNT],
            song: None,
            song_origin: 0.0,
            tone_log: Vec::new(),
            actions,
            params: ParamSet::new(Vec::new()).unwrap_or_default(),
        }
    }

    /// 正在响的音（未松开且已起音），按频率升序。
    fn active_tones(&self) -> Vec<ToneRecord> {
        let mut tones: Vec<ToneRecord> = self
            .tone_log
            .iter()
            .filter(|r| r.stop.is_none() && r.start <= self.time)
            .copied()
            .collect();
        tones.sort_by(|a, b| a.frequency.total_cmp(&b.frequency));
        tones
    }

    /// 画布键盘上要点亮的键（3D 键盘场景按它上色）。
    fn lit_keys(&self) -> [bool; KEY_COUNT] {
        let mut lit = [false; KEY_COUNT];
        for record in self.active_tones() {
            lit[record.key] = true;
        }
        lit
    }

    /// 手动按下 `key`：先松开旧的手动键（一次最多一个），再记录新音。
    fn press_manual_key(&mut self, key: usize, at: f64) {
        if key >= KEY_COUNT || self.held_key == Some(key) {
            return;
        }
        self.release_manual_key(at);
        self.key_released_at[key] = None;
        self.held_key = Some(key);
        let midi = key_midi(key);
        self.tone_log.push(ToneRecord {
            frequency: note_frequency(midi),
            gain: KEY_GAIN,
            name: KEY_NAMES[key],
            key,
            midi,
            role: ToneRole::Key,
            start: at,
            stop: None,
        });
    }

    /// 松开手动按下的键：停掉它未收尾的 Key 记录，并记下松开时刻（回弹动画）。
    fn release_manual_key(&mut self, at: f64) {
        if let Some(key) = self.held_key.take() {
            self.key_released_at[key] = Some(at);
            for record in &mut self.tone_log {
                if record.role == ToneRole::Key && record.key == key && record.stop.is_none() {
                    record.stop = Some(at);
                }
            }
        }
    }

    /// 键当前的键顶 z：手动按住时下沉 [`PRESS_DIP`]；松开瞬间仍在按下位置，
    /// 随后 [`SPRING_SECS`]（0.18 s）内按 [`spring_u`] 连续弹回并轻微过冲
    /// （峰值 = 静止高度 + 0.2 × PRESS_DIP @ r ≈ 0.52），最终停在静止高度；
    /// 歌曲点亮的键不下沉。
    fn key_top_z(&self, key: usize) -> f32 {
        let rest = if is_black_key(key) {
            BLACK_TOP
        } else {
            WHITE_TOP
        };
        if self.held_key == Some(key) {
            return rest - PRESS_DIP;
        }
        match self.key_released_at[key] {
            Some(at) => {
                let r = (self.time - at) / SPRING_SECS;
                if r >= 1.0 {
                    rest
                } else {
                    rest - PRESS_DIP + PRESS_DIP * spring_u(r) as f32
                }
            }
            None => rest,
        }
    }

    /// 画 3D 键盘：水平钢琴，底面 z = 0，琴键沿 +y 纵深；白键 21 个（顶面
    /// z = [`WHITE_TOP`]，手动按住时下沉），黑键 15 个（靠后、窄、高，顶面
    /// z = [`BLACK_TOP`]）按 2-3 分组夹在白键之间。正在响的键（手动或歌曲）
    /// 填 [`COLOR_KEY_ACTIVE`]；描边细线 [`COLOR_KEY_EDGE`]。
    fn add_scene(&self, scene: &mut Scene3D) {
        // Soft contact shadow under the piano keyboard lying on the z = 0 plane.
        scene.shadows.push(Shadow {
            center: Vec3::new(0.0, WHITE_LEN * 0.5, 0.0),
            radius_x: KEYBOARD_WIDTH * 0.5 + 1.2,
            radius_y: WHITE_LEN * 0.5 + 1.2,
            alpha: 70,
        });
        let lit = self.lit_keys();
        let boxes = key_boxes();
        for key in 0..KEY_COUNT {
            let b = boxes[key];
            let black = is_black_key(key);
            let top_z = self.key_top_z(key);
            let fill = if lit[key] {
                COLOR_KEY_ACTIVE
            } else if black {
                COLOR_KEY_BLACK
            } else {
                COLOR_KEY_WHITE
            };
            let lift_z = top_z + EDGE_LIFT_Z;
            if black {
                // 黑键：顶面 + 正面 + 两侧；顶面比白键高，画家算法下自然压在白键上。
                push_quad(
                    scene,
                    [
                        Vec3::new(b.x0, b.y0, top_z),
                        Vec3::new(b.x1, b.y0, top_z),
                        Vec3::new(b.x1, b.y1, top_z),
                        Vec3::new(b.x0, b.y1, top_z),
                    ],
                    fill,
                );
                push_front(scene, b.x0, b.x1, b.y0, 0.0, top_z, fill);
                push_left(scene, b.x0, b.y0, b.y1, 0.0, top_z, fill);
                push_right(scene, b.x1, b.y0, b.y1, 0.0, top_z, fill);
                // 描边（顶面四条边 + 正面竖边，略微抬向相机避免被同面盖住）
                push_edge(
                    scene,
                    Vec3::new(b.x0, b.y0, lift_z),
                    Vec3::new(b.x1, b.y0, lift_z),
                );
                push_edge(
                    scene,
                    Vec3::new(b.x0, b.y1, lift_z),
                    Vec3::new(b.x1, b.y1, lift_z),
                );
                push_edge(
                    scene,
                    Vec3::new(b.x0, b.y0, lift_z),
                    Vec3::new(b.x0, b.y1, lift_z),
                );
                push_edge(
                    scene,
                    Vec3::new(b.x1, b.y0, lift_z),
                    Vec3::new(b.x1, b.y1, lift_z),
                );
                push_edge(
                    scene,
                    Vec3::new(b.x0, b.y0 - EDGE_LIFT_Y, 0.0),
                    Vec3::new(b.x0, b.y0 - EDGE_LIFT_Y, top_z),
                );
                push_edge(
                    scene,
                    Vec3::new(b.x1, b.y0 - EDGE_LIFT_Y, 0.0),
                    Vec3::new(b.x1, b.y0 - EDGE_LIFT_Y, top_z),
                );
            } else {
                // 白键：顶面分前后两段（靠后段平均深度比黑键远，黑键才能压上来）、
                // 正面、两侧（也分前后两段）。
                let mid = BLACK_Y0;
                push_quad(
                    scene,
                    [
                        Vec3::new(b.x0, 0.0, top_z),
                        Vec3::new(b.x1, 0.0, top_z),
                        Vec3::new(b.x1, mid, top_z),
                        Vec3::new(b.x0, mid, top_z),
                    ],
                    fill,
                );
                push_quad(
                    scene,
                    [
                        Vec3::new(b.x0, mid, top_z),
                        Vec3::new(b.x1, mid, top_z),
                        Vec3::new(b.x1, b.y1, top_z),
                        Vec3::new(b.x0, b.y1, top_z),
                    ],
                    fill,
                );
                push_front(scene, b.x0, b.x1, 0.0, 0.0, top_z, fill);
                push_left(scene, b.x0, 0.0, mid, 0.0, top_z, fill);
                push_left(scene, b.x0, mid, b.y1, 0.0, top_z, fill);
                push_right(scene, b.x1, 0.0, mid, 0.0, top_z, fill);
                push_right(scene, b.x1, mid, b.y1, 0.0, top_z, fill);
                // 描边（正面顶边/底边/竖边 + 顶面左右边在 y=12 处断开 + 后边）
                push_edge(
                    scene,
                    Vec3::new(b.x0, 0.0, lift_z),
                    Vec3::new(b.x1, 0.0, lift_z),
                );
                push_edge(
                    scene,
                    Vec3::new(b.x0, -EDGE_LIFT_Y, 0.0),
                    Vec3::new(b.x1, -EDGE_LIFT_Y, 0.0),
                );
                push_edge(
                    scene,
                    Vec3::new(b.x0, -EDGE_LIFT_Y, 0.0),
                    Vec3::new(b.x0, -EDGE_LIFT_Y, top_z),
                );
                push_edge(
                    scene,
                    Vec3::new(b.x1, -EDGE_LIFT_Y, 0.0),
                    Vec3::new(b.x1, -EDGE_LIFT_Y, top_z),
                );
                push_edge(
                    scene,
                    Vec3::new(b.x0, 0.0, lift_z),
                    Vec3::new(b.x0, mid, lift_z),
                );
                push_edge(
                    scene,
                    Vec3::new(b.x0, mid, lift_z),
                    Vec3::new(b.x0, b.y1, lift_z),
                );
                push_edge(
                    scene,
                    Vec3::new(b.x1, 0.0, lift_z),
                    Vec3::new(b.x1, mid, lift_z),
                );
                push_edge(
                    scene,
                    Vec3::new(b.x1, mid, lift_z),
                    Vec3::new(b.x1, b.y1, lift_z),
                );
                push_edge(
                    scene,
                    Vec3::new(b.x0, b.y1, lift_z),
                    Vec3::new(b.x1, b.y1, lift_z),
                );
                // 标签：C 键标 C3/C4/C5（size 11），其余白键标音名字母（size 8）
                let pc = key_pitch_class(key);
                let (text, size, y) = if pc == 0 {
                    (KEY_NAMES[key], 11.0, C_LABEL_Y)
                } else {
                    (KEY_LETTERS[white_ordinal(key) % 7], 8.0, KEY_LABEL_Y)
                };
                scene.labels.push(Label {
                    at: Vec3::new((b.x0 + b.x1) / 2.0, y, top_z + LABEL_LIFT),
                    text,
                    color: if lit[key] {
                        COLOR_KEY_TEXT_LIT
                    } else {
                        COLOR_KEY_TEXT_DARK
                    },
                    size,
                });
            }
        }
    }

    /// 停止歌曲：所有非 Key 记录立刻进入释放段。
    fn stop_song(&mut self, at: f64) {
        for record in &mut self.tone_log {
            if record.role != ToneRole::Key && record.stop.is_none() {
                record.stop = Some(at);
            }
        }
        self.song = None;
        self.song_origin = 0.0;
        self.actions[0].label = LABEL_PLAY;
    }

    /// 按谱面同步歌曲：闸门开着就补记录，闸门关了就收尾。
    fn sync_song(&mut self) {
        let origin = self.song_origin;
        let mut events: Vec<(u8, ToneRole, f64, f64)> = Vec::with_capacity(60);
        for e in &MELODY_EVENTS {
            events.push((e.midi, e.role, e.start_beats, e.dur_beats));
        }
        for chord in &CHORD_DEFS {
            for midi in chord.midis {
                events.push((midi, ToneRole::Chord, chord.start_beats, chord.dur_beats));
            }
        }
        for (midi, role, start_beats, dur_beats) in events {
            let frequency = note_frequency(midi);
            let gate_start = origin + start_beats * BEAT_SECONDS;
            let gate_end = gate_start + gate_len(dur_beats);
            let gain = if role == ToneRole::Melody {
                MELODY_GAIN
            } else {
                CHORD_GAIN
            };
            if self.time >= gate_start && self.time < gate_end {
                let exists = self.tone_log.iter().any(|r| {
                    r.role == role
                        && r.start == gate_start
                        && r.frequency == frequency
                        && r.stop.is_none()
                });
                if !exists {
                    self.tone_log.push(ToneRecord {
                        frequency,
                        gain,
                        name: note_name(midi),
                        key: key_index_for_midi(midi),
                        midi,
                        role,
                        start: gate_start,
                        stop: None,
                    });
                }
            }
            if self.time >= gate_end {
                for record in &mut self.tone_log {
                    if record.role == role
                        && record.start == gate_start
                        && record.frequency == frequency
                        && record.stop.is_none()
                    {
                        record.stop = Some(gate_end);
                    }
                }
            }
        }
    }

    /// 清掉早已释放完的旧记录，让日志有界（释放尾在画面上拉长 `ENVELOPE_SLOWMO` 倍）。
    fn prune_log(&mut self) {
        self.tone_log.retain(|r| {
            r.stop.is_none_or(|s| {
                s + RELEASE_SECS * ENVELOPE_SLOWMO + WAVE_WINDOW_SECONDS >= self.time
            })
        });
    }

    /// 读数「和弦」：由全部正在响的音（手动 + 歌曲）的音级集合识别六个三和弦；
    /// 没有声音显示「—」，其余不恰好是三和弦显示「未识别」。
    fn chord_readout(&self) -> String {
        let active = self.active_tones();
        if active.is_empty() {
            return "—".to_owned();
        }
        chord_label_for_tones(&active)
            .unwrap_or("未识别")
            .to_owned()
    }

    /// 正在响的音（包络 > 0：起音中、持续中、刚松开还在释放段的）。
    fn sounding_tones(&self) -> Vec<&ToneRecord> {
        self.tone_log
            .iter()
            .filter(|r| tone_envelope(r, self.time) > 0.0)
            .collect()
    }

    /// 当前示波器窗口：(长度, 起点)，单位秒（测试用）。
    ///
    /// 窗口是**相位空间**里的一段固定切片，不是时间上的一段：起点恒为 0，
    /// 长度恒为 [`WAVE_WINDOW_SECONDS`]（所有键共用同一时间尺度，音越高波长越短、
    /// 周期越多）。波形「走」得慢靠的是相位推进（[`SLOW_PHASE_HZ`]），不是窗口
    /// 平移——所以窗口不会跳、也不会掉头。
    #[cfg(test)]
    fn wave_window_span(&self) -> (f64, f64) {
        (WAVE_WINDOW_SECONDS, 0.0)
    }

    /// 示波器波形：总波形 + 每条正在响的音一条分量序列。
    ///
    /// 不论是否有手动键按住，图表都画慢放的行波（空间频率是真实 f、窗口固定
    /// 10 ms，所以不同音高的波长/周期数明显不同）。≥2 个音同时响时，总波形是
    /// **白色虚线**，各分量保持彩色实线；单音是蓝色实线；静音是灰色平线。
    fn wave_series(&self) -> Vec<Series> {
        let participants = self.sounding_tones();
        let window = WAVE_WINDOW_SECONDS;
        if participants.is_empty() {
            return vec![Series {
                name: "静音 (silence)".to_owned(),
                color: COLOR_SILENCE,
                points: series_points(window, |_| 0.0),
                dashed: false,
            }];
        }
        if participants.len() == 1 {
            let record = participants[0];
            return vec![Series {
                name: format!("{} ({:.1} Hz)", record.name, record.frequency),
                color: COLOR_TOTAL,
                points: series_points(window, |x| traveling_value(record, x, self.time)),
                dashed: false,
            }];
        }
        let mut series = Vec::with_capacity(participants.len() + 1);
        series.push(Series {
            name: "总波形 (sum)".to_owned(),
            color: COLOR_SUM,
            points: series_points(window, |x| {
                participants
                    .iter()
                    .map(|r| traveling_value(r, x, self.time))
                    .sum()
            }),
            dashed: true,
        });
        for (idx, record) in participants.iter().enumerate() {
            let name = match record.role {
                ToneRole::Melody => format!("{} (旋律)", record.name),
                ToneRole::Chord => format!("{} (和弦)", record.name),
                ToneRole::Key => record.name.to_owned(),
            };
            series.push(Series {
                name,
                color: COLOR_COMPONENTS[idx % 4],
                points: series_points(window, |x| traveling_value(record, x, self.time)),
                dashed: false,
            });
        }
        series
    }
}

impl Simulation for PianoWaveSim {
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
        self.held_key = None;
        self.key_released_at = [None; KEY_COUNT];
        self.song = None;
        self.song_origin = 0.0;
        self.tone_log.clear();
        self.actions[0].label = LABEL_PLAY;
    }

    fn step(&mut self, dt: f64) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        let dt = dt.min(0.05);
        self.time += dt;
        if let Some(elapsed) = self.song {
            let elapsed = elapsed + dt;
            if elapsed >= SONG_SECONDS {
                self.stop_song(self.time);
            } else {
                self.song = Some(elapsed);
                self.sync_song();
            }
        }
        self.prune_log();
    }

    fn output(&self) -> SimOutput {
        let mut scene = Scene3D::default();
        self.add_scene(&mut scene);
        let chart = Chart {
            title: "声波波形 (Waveform)".to_owned(),
            x_label: "时间 (ms · 慢放)".to_owned(),
            y_label: "振幅".to_owned(),
            series: self.wave_series(),
            reference_lines: Vec::new(),
            y_range: Some((-1.0, 1.0)),
        };
        let active = self.active_tones();
        let sounding = if active.is_empty() {
            "—".to_owned()
        } else {
            active
                .iter()
                .map(|r| {
                    if r.role == ToneRole::Melody {
                        format!("{}(旋律)", r.name)
                    } else {
                        r.name.to_owned()
                    }
                })
                .collect::<Vec<_>>()
                .join(" · ")
        };
        let frequencies = if active.is_empty() {
            "—".to_owned()
        } else {
            let parts = active
                .iter()
                .map(|r| format!("{:.0}", r.frequency))
                .collect::<Vec<_>>()
                .join(" / ");
            format!("{parts} Hz")
        };
        let wavelengths = if active.is_empty() {
            "—".to_owned()
        } else {
            let parts = active
                .iter()
                .map(|r| format!("{:.2}", 340.0 / r.frequency))
                .collect::<Vec<_>>()
                .join(" / ");
            format!("{parts} m")
        };
        let playback = match self.song {
            Some(elapsed) => {
                format!("We Wish You a Merry Christmas · {elapsed:.1} / {SONG_SECONDS:.1} s")
            }
            None => "未播放".to_owned(),
        };
        let readouts = vec![
            Readout {
                label: "正在响的音".to_owned(),
                value: sounding,
            },
            Readout {
                label: "频率".to_owned(),
                value: frequencies,
            },
            Readout {
                label: "波长 (λ = 340 m/s ÷ f)".to_owned(),
                value: wavelengths,
            },
            Readout {
                label: "和弦".to_owned(),
                value: self.chord_readout(),
            },
            Readout {
                label: "播放歌曲".to_owned(),
                value: playback,
            },
        ];
        SimOutput {
            scene,
            inset: None,
            chart: Some(chart),
            histogram: None,
            panels: Vec::new(),
            readouts,
        }
    }

    fn actions(&self) -> &[ActionSpec] {
        &self.actions
    }

    fn trigger_action(&mut self, id: &str) -> Result<(), SimError> {
        if id == ACTION_PLAY_SONG {
            if self.song.is_some() {
                self.stop_song(self.time);
            } else {
                self.release_manual_key(self.time);
                self.song = Some(0.0);
                self.song_origin = self.time;
                self.actions[0].label = LABEL_STOP;
            }
            return Ok(());
        }
        Err(SimError::UnknownAction(id.to_owned()))
    }

    /// 主画布主键指针：按下命中琴键 -> 按下该键；按住拖到别的键 -> 旧键松开、
    /// 新键按下（离开键盘 -> 松开）；松开 -> 松开手动键。
    fn scene_pointer(&mut self, phase: PointerPhase, ray_origin: Vec3, ray_dir: Vec3) {
        let hit = pick_key(ray_origin, ray_dir);
        match phase {
            PointerPhase::Press => {
                if let Some(key) = hit {
                    self.press_manual_key(key, self.time);
                }
            }
            PointerPhase::Drag => match hit {
                Some(key) => {
                    if self.held_key != Some(key) {
                        self.press_manual_key(key, self.time);
                    }
                }
                None => self.release_manual_key(self.time),
            },
            PointerPhase::Release => self.release_manual_key(self.time),
        }
    }

    fn sound(&self) -> Option<SoundState> {
        let tones = self
            .tone_log
            .iter()
            .filter(|r| r.stop.is_none() && r.start <= self.time)
            .map(|r| Tone {
                frequency: r.frequency,
                gain: r.gain as f32,
            })
            .collect();
        Some(SoundState {
            tones,
            noise: Vec::new(),
        })
    }

    fn active_actions(&self) -> Vec<&'static str> {
        if self.song.is_some() {
            vec![ACTION_PLAY_SONG]
        } else {
            Vec::new()
        }
    }

    /// 从键盘前上方俯视：yaw 0，pitch ≈ 0.85，看向键盘中心 (0, 15, 0)，
    /// 距离按 120.6 宽自动留白（230 -> 800×600 视口里约占一半宽）。
    fn initial_view(&self) -> Option<CameraPreset> {
        Some(CameraPreset {
            yaw: 0.0,
            pitch: 0.85,
            distance: INITIAL_DISTANCE,
            target: Vec3::new(0.0, 15.0, 0.0),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sci_core::PointerPhase;

    // ---- helpers ----

    /// 垂直向下的射线，瞄准键盒顶面中心。
    fn key_top_ray(key: usize) -> (Vec3, Vec3) {
        let b = key_boxes()[key];
        (
            Vec3::new((b.x0 + b.x1) / 2.0, (b.y0 + b.y1) / 2.0, 100.0),
            Vec3::new(0.0, 0.0, -1.0),
        )
    }

    fn pointer_press(sim: &mut PianoWaveSim, key: usize) {
        let (origin, dir) = key_top_ray(key);
        sim.scene_pointer(PointerPhase::Press, origin, dir);
    }

    fn pointer_release(sim: &mut PianoWaveSim) {
        sim.scene_pointer(
            PointerPhase::Release,
            Vec3::new(0.0, 0.0, 100.0),
            Vec3::new(0.0, 0.0, -1.0),
        );
    }

    fn readout(sim: &PianoWaveSim, part: &str) -> String {
        let out = sim.output();
        out.readouts
            .iter()
            .find(|r| r.label.contains(part))
            .map(|r| r.value.clone())
            .expect("readout found")
    }

    /// 直接往日志里放若干正在响的音（测试读数/波形/和弦用）。
    fn inject_tones(sim: &mut PianoWaveSim, midis: &[u8]) {
        for &midi in midis {
            let key = key_index_for_midi(midi);
            sim.tone_log.push(ToneRecord {
                frequency: note_frequency(midi),
                gain: KEY_GAIN,
                name: note_name(midi),
                key,
                midi,
                role: ToneRole::Key,
                start: 0.0,
                stop: None,
            });
        }
    }

    fn key_polygon_count(key: usize) -> usize {
        if is_black_key(key) { 4 } else { 7 }
    }

    /// 从场景多边形按「键顺序、每键连续一组」还原哪些键正在高亮。
    fn scene_lit_keys(sim: &PianoWaveSim) -> Vec<usize> {
        let scene = sim.output().scene;
        let mut idx = 0;
        let mut lit = Vec::new();
        for key in 0..KEY_COUNT {
            let n = key_polygon_count(key);
            let group = &scene.polygons[idx..idx + n];
            let base = if is_black_key(key) {
                COLOR_KEY_BLACK
            } else {
                COLOR_KEY_WHITE
            };
            assert!(
                group
                    .iter()
                    .all(|p| p.color == base || p.color == COLOR_KEY_ACTIVE),
                "键 {key} 颜色既不是本色也不是高亮"
            );
            assert!(
                group.iter().all(|p| p.color == group[0].color),
                "键 {key} 各面颜色应一致"
            );
            if group[0].color == COLOR_KEY_ACTIVE {
                lit.push(key);
            }
            idx += n;
        }
        assert_eq!(idx, scene.polygons.len(), "多边形应按键顺序连续分组");
        lit
    }

    /// 某键在场景里的最高 z（顶面高度，含按压/回弹动画）。
    fn scene_top_z(sim: &PianoWaveSim, key: usize) -> f32 {
        let scene = &sim.output().scene;
        let offset: usize = (0..key).map(key_polygon_count).sum();
        let n = key_polygon_count(key);
        scene.polygons[offset..offset + n]
            .iter()
            .flat_map(|p| p.corners.iter())
            .map(|c| c.z)
            .fold(f32::NEG_INFINITY, f32::max)
    }

    /// 与 sci-viz `Camera3D::from_preset` + `project` 相同的透视投影（测试专用，
    /// sci-sims 不依赖 sci-viz）。
    fn project_with_preset(
        preset: CameraPreset,
        point: Vec3,
        width: f32,
        height: f32,
    ) -> Option<(f32, f32)> {
        let fov_y = 45.0_f32.to_radians();
        let (sin_yaw, cos_yaw) = preset.yaw.sin_cos();
        let (sin_pitch, cos_pitch) = preset.pitch.sin_cos();
        let back = Vec3::new(cos_pitch * sin_yaw, -cos_pitch * cos_yaw, sin_pitch);
        let eye = preset.target + back * preset.distance;
        let forward = -back;
        let right = forward
            .cross(Vec3::new(0.0, 0.0, 1.0))
            .normalized_or(Vec3::new(1.0, 0.0, 0.0));
        let up = right.cross(forward).normalized_or(Vec3::new(0.0, 0.0, 1.0));
        let rel = point - eye;
        let depth = rel.dot(forward);
        if depth <= 0.05 {
            return None;
        }
        let focal = (height * 0.5) / (fov_y * 0.5).tan();
        Some((
            width * 0.5 + focal * rel.dot(right) / depth,
            height * 0.5 - focal * rel.dot(up) / depth,
        ))
    }

    fn assert_planar_convex(p: &Polygon) {
        assert!(p.corners.len() >= 3);
        assert!(p.corners.iter().all(|c| c.is_finite()));
        let mut acc = Vec3::ZERO;
        for i in 0..p.corners.len() {
            acc = acc + p.corners[i].cross(p.corners[(i + 1) % p.corners.len()]);
        }
        let len = acc.length();
        assert!(len > 1e-6, "退化多边形: {:?}", p.corners);
        let normal = acc * (1.0 / len);
        let p0 = p.corners[0];
        for c in &p.corners {
            let d = (*c - p0).dot(normal).abs();
            assert!(d < 1e-3, "非平面多边形 dist={d}: {:?}", p.corners);
        }
        for i in 0..p.corners.len() {
            let a = p.corners[i];
            let b = p.corners[(i + 1) % p.corners.len()];
            let c = p.corners[(i + 2) % p.corners.len()];
            let turn = (b - a).cross(c - b).dot(normal);
            assert!(turn >= -1e-4, "非凸多边形 turn={turn}: {:?}", p.corners);
        }
    }

    /// 一串采样值里的过零次数（0 算作非负）。
    fn crossing_count(ys: &[f64]) -> usize {
        ys.windows(2)
            .filter(|w| (w[0] >= 0.0) != (w[1] >= 0.0))
            .count()
    }

    /// 示波器波形在窗口里的相位（弧度）：按真实频率做最小二乘拟合
    /// y = a·sin(k·x) + b·cos(k·x) = A·sin(k·x + p)，返回相位 p（模 2π）。
    /// 固定 10 ms 窗口不保证整数个周期，所以必须解 2×2 正规方程而不是直接投影。
    fn wave_phase(points: &[[f64; 2]], freq: f64) -> f64 {
        let (mut ss, mut cc, mut sc, mut sy, mut cy) = (0.0, 0.0, 0.0, 0.0, 0.0);
        for p in points {
            let k = TAU * freq * (p[0] / 1000.0);
            let (s, c) = (k.sin(), k.cos());
            ss += s * s;
            cc += c * c;
            sc += s * c;
            sy += s * p[1];
            cy += c * p[1];
        }
        let det = ss * cc - sc * sc;
        let a = (sy * cc - cy * sc) / det;
        let b = (cy * ss - sy * sc) / det;
        b.atan2(a)
    }

    /// 示波器波形的幅度（窗口内 |y| 的最大值）。
    fn wave_amplitude(series: &[Series]) -> f64 {
        series[0]
            .points
            .iter()
            .fold(0.0_f64, |m, p| m.max(p[1].abs()))
    }

    // ---- 既有测试（按 36 键新模型更新） ----

    #[test]
    fn key_frequencies_follow_equal_temperament() {
        assert_eq!(note_frequency(69), 440.0);
        assert!((note_frequency(60) - 261.63).abs() < 0.05);
        assert!((note_frequency(77) - 698.46).abs() < 0.05);
    }

    #[test]
    fn pressing_a_key_presses_and_releases_held_tone() {
        let mut sim = PianoWaveSim::new();
        sim.step(0.01);
        let c4 = key_index_for_midi(60);
        pointer_press(&mut sim, c4);
        let s = sim.sound().unwrap();
        assert_eq!(s.tones.len(), 1);
        assert!((s.tones[0].frequency - note_frequency(60)).abs() < 1e-9);
        assert!((s.tones[0].gain - 0.3).abs() < 1e-6);
        assert_eq!(sim.held_key, Some(c4));
        assert!(sim.active_actions().is_empty());
        pointer_release(&mut sim);
        assert!(sim.sound().unwrap().tones.is_empty());
        assert_eq!(sim.held_key, None);
        assert!(sim.active_actions().is_empty());
    }

    #[test]
    fn chord_readout_recognizes_common_triads() {
        // 歌曲播到对应和弦段（旋律音恰好是和弦音时）由音级集合识别出六个三和弦。
        let cases = [
            (0.3_f64, "C 大三和弦 (C major)"),
            (2.5, "F 大三和弦 (F major)"),
            (4.3, "D 小三和弦 (D minor)"),
            (6.1, "G 大三和弦 (G major)"),
            (7.9, "E 小三和弦 (E minor)"),
            (9.7, "A 小三和弦 (A minor)"),
        ];
        for (t, expected) in cases {
            let mut sim = PianoWaveSim::new();
            sim.trigger_action("play_song").unwrap();
            let steps = (t / 0.01).round() as usize;
            for _ in 0..steps {
                sim.step(0.01);
            }
            assert_eq!(readout(&sim, "和弦"), expected, "t={t}");
        }
        // 旋律非和弦音叠上去 -> 未识别（C 和弦 + B4 = C E G B）
        let mut clash = PianoWaveSim::new();
        clash.trigger_action("play_song").unwrap();
        for _ in 0..215 {
            clash.step(0.01);
        }
        assert_eq!(readout(&clash, "和弦"), "未识别");
        let mut cde = PianoWaveSim::new();
        inject_tones(&mut cde, &[60, 62, 64]);
        assert_eq!(readout(&cde, "和弦"), "未识别");
        let mut two = PianoWaveSim::new();
        inject_tones(&mut two, &[60, 64]);
        assert_eq!(readout(&two, "和弦"), "未识别");
        let mut four = PianoWaveSim::new();
        inject_tones(&mut four, &[60, 64, 67, 71]);
        assert_eq!(readout(&four, "和弦"), "未识别");
    }

    #[test]
    fn frequency_and_wavelength_readouts() {
        let mut sim = PianoWaveSim::new();
        inject_tones(&mut sim, &[60, 69]);
        assert_eq!(readout(&sim, "正在响的音"), "C4 · A4");
        assert_eq!(readout(&sim, "频率"), "262 / 440 Hz");
        assert_eq!(readout(&sim, "波长"), "1.30 / 0.77 m");
        // 主画面按住一个键时也按同样格式显示
        let mut held = PianoWaveSim::new();
        pointer_press(&mut held, key_index_for_midi(60));
        assert_eq!(readout(&held, "正在响的音"), "C4");
        assert_eq!(readout(&held, "频率"), "262 Hz");
        assert_eq!(readout(&held, "波长"), "1.30 m");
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
        assert_eq!(chart.series[0].color, COLOR_SILENCE);
        assert!(!chart.series[0].dashed, "静音平线应是实线");
        assert_eq!(chart.series[0].points.len(), 181);
        assert!(chart.series[0].points.iter().all(|p| p[1] == 0.0));
        assert!((chart.series[0].points[180][0] - WAVE_WINDOW_SECONDS * 1000.0).abs() < 1e-9);
    }

    #[test]
    fn single_tone_waveform_matches_frequency_and_gain() {
        let mut sim = PianoWaveSim::new();
        let g4 = key_index_for_midi(67);
        pointer_press(&mut sim, g4); // G4 = 392 Hz
        for _ in 0..12 {
            sim.step(0.05);
        } // 0.6 s，早已过起音段
        // 按住期间图表始终是行波示波器（T8 起不再切驻波）
        let out = sim.output();
        let chart = out.chart.expect("chart");
        assert_eq!(chart.title, "声波波形 (Waveform)");
        assert_eq!(chart.series.len(), 1);
        assert_eq!(chart.series[0].color, COLOR_TOTAL);
        assert!(!chart.series[0].dashed, "单音应是蓝色实线");
        assert!(
            chart.series[0].name.starts_with("G4"),
            "{}",
            chart.series[0].name
        );
        let ys: Vec<f64> = chart.series[0].points.iter().map(|p| p[1]).collect();
        assert!(ys.iter().all(|y| y.is_finite() && y.abs() <= 0.30 + 1e-9));
        assert!(ys.iter().any(|y| y.abs() > 0.25));
        let crossings = crossing_count(&ys);
        // 固定 10 ms 窗口：392 Hz × 10 ms = 3.92 个周期 -> 过零 7–9 次
        assert!(
            (7..=9).contains(&crossings),
            "392 Hz × 10 ms = 3.92 周期，过零 {crossings}"
        );
        assert!(
            (chart.series[0].points[180][0] - 10.0).abs() < 1e-9,
            "固定 10 ms 窗口"
        );
    }

    #[test]
    fn chord_waveform_is_sum_of_components() {
        let mut sim = PianoWaveSim::new();
        inject_tones(&mut sim, &[60, 64, 67]);
        for _ in 0..12 {
            sim.step(0.05);
        }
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
        assert!(
            names.contains(&"C4") && names.contains(&"E4") && names.contains(&"G4"),
            "{names:?}"
        );
    }

    #[test]
    fn playing_song_starts_with_pickup_and_chord() {
        let mut sim = PianoWaveSim::new();
        sim.trigger_action("play_song").unwrap();
        sim.step(0.01);
        assert_eq!(sim.sound().unwrap().tones.len(), 4); // G4 旋律 + C3 E3 G3
        assert!(readout(&sim, "正在响的音").contains("G4(旋律)"));
        assert_eq!(readout(&sim, "正在响的音"), "C3 · E3 · G3 · G4(旋律)");
        assert_eq!(readout(&sim, "和弦"), "C 大三和弦 (C major)");
        assert_eq!(sim.active_actions(), vec!["play_song"]);
        assert_eq!(sim.actions()[0].label, "停止播放");
    }

    #[test]
    fn song_plays_through_and_stops_after_15_seconds() {
        let mut sim = PianoWaveSim::new();
        sim.trigger_action("play_song").unwrap();
        for _ in 0..50 {
            sim.step(0.05);
        } // 2.5 s：第 2 小节 F 和弦 + 旋律 A4
        assert_eq!(readout(&sim, "和弦"), "F 大三和弦 (F major)");
        assert!(
            sim.sound()
                .unwrap()
                .tones
                .iter()
                .any(|t| (t.frequency - note_frequency(69)).abs() < 1e-9)
        );
        for _ in 0..300 {
            sim.step(0.05);
        } // 17.5 s，歌曲早已播完
        assert!(sim.song.is_none());
        assert_eq!(readout(&sim, "播放歌曲"), "未播放");
        assert!(sim.sound().unwrap().tones.is_empty());
        assert!(sim.active_actions().is_empty());
        assert_eq!(sim.actions()[0].label, "播放歌曲");
    }

    #[test]
    fn starting_song_releases_manual_keys() {
        let mut sim = PianoWaveSim::new();
        pointer_press(&mut sim, key_index_for_midi(60));
        sim.trigger_action("play_song").unwrap();
        sim.step(0.01);
        assert_eq!(sim.held_key, None);
        assert_eq!(sim.active_actions(), vec!["play_song"]);
        assert_eq!(sim.sound().unwrap().tones.len(), 4);
    }

    #[test]
    fn stopping_song_midway_returns_to_idle() {
        let mut sim = PianoWaveSim::new();
        sim.step(0.2);
        sim.trigger_action("play_song").unwrap();
        sim.step(0.1);
        sim.trigger_action("play_song").unwrap();
        assert_eq!(sim.song_origin, 0.0, "停止后应清空歌曲起点");
        assert_eq!(readout(&sim, "播放歌曲"), "未播放");
        assert_eq!(sim.actions()[0].label, "播放歌曲");
        assert!(sim.sound().unwrap().tones.is_empty());
        assert!(sim.active_actions().is_empty());
    }

    #[test]
    fn pointer_release_releases_keys_but_keeps_song() {
        let mut sim = PianoWaveSim::new();
        let c4 = key_index_for_midi(60);
        pointer_press(&mut sim, c4);
        sim.trigger_action("play_song").unwrap();
        sim.step(0.01);
        assert_eq!(sim.sound().unwrap().tones.len(), 4);
        pointer_press(&mut sim, c4);
        assert_eq!(sim.sound().unwrap().tones.len(), 5);
        pointer_release(&mut sim);
        assert_eq!(sim.sound().unwrap().tones.len(), 4);
        assert_eq!(sim.active_actions(), vec!["play_song"]);
        assert!(sim.song.is_some());
        // 停止歌曲后重复 Release 无副作用
        sim.trigger_action("play_song").unwrap();
        assert!(sim.song.is_none());
        pointer_release(&mut sim);
        pointer_release(&mut sim);
        assert!(sim.song.is_none());
        assert!(sim.sound().unwrap().tones.is_empty());
    }

    #[test]
    fn manual_key_can_overlay_song_and_peaks_stay_finite() {
        let mut sim = PianoWaveSim::new();
        sim.trigger_action("play_song").unwrap();
        sim.step(0.1);
        let g4 = key_index_for_midi(67);
        pointer_press(&mut sim, g4);
        // 按住 0.35 s：超过显示起音慢放后的 0.3 s，手动键的显示包络长满；
        // 此时手动 G4 与旋律 G4 同相叠加，峰值明显高于歌曲单独（≈0.58）。
        for _ in 0..7 {
            sim.step(0.05);
        }
        assert_eq!(sim.sound().unwrap().tones.len(), 5, "歌曲 4 音 + 手动 1 音");
        // 松开手动键看行波叠加（释放尾仍满幅）；≥2 音时总波形为白色虚线
        pointer_release(&mut sim);
        assert_eq!(sim.sound().unwrap().tones.len(), 4, "手动键松开后歌曲继续");
        let out = sim.output();
        let chart = out.chart.expect("chart");
        assert_eq!(chart.series.len(), 6); // 总波形 + 5 个分量（歌曲 4 + 手动键释放尾）
        assert_eq!(chart.series[0].name, "总波形 (sum)");
        assert_eq!(chart.series[0].color, Rgba::rgb(255, 255, 255));
        assert!(chart.series[0].dashed, "和弦总波形应为白色虚线");
        assert!(chart.series[1..].iter().all(|s| !s.dashed));
        for i in 0..181 {
            let total = chart.series[0].points[i][1];
            let sum: f64 = chart.series[1..].iter().map(|s| s.points[i][1]).sum();
            assert!((total - sum).abs() < 1e-9);
        }
        let peak = chart.series[0]
            .points
            .iter()
            .fold(0.0_f64, |m, p| m.max(p[1].abs()));
        assert!(
            peak > 0.8,
            "手动键叠加后峰值应明显增大（歌曲单独约 0.58），实际 {peak}"
        );
        let bound = MELODY_GAIN + 3.0 * CHORD_GAIN + KEY_GAIN; // 1.05
        assert!(
            peak <= bound + 1e-9,
            "峰值 {peak} 应不超过各分量幅值之和 {bound}"
        );
        assert!(chart.series[0].points.iter().all(|p| p[1].is_finite()));
    }

    #[test]
    fn song_melody_uses_high_octave_keys() {
        let mut sim = PianoWaveSim::new();
        sim.trigger_action("play_song").unwrap();
        for _ in 0..14 {
            sim.step(0.05);
        } // 0.7 s：小节 1 的 C5 旋律 + C 和弦（低八度 C3 E3 G3）
        let s = sim.sound().unwrap();
        assert!(
            s.tones
                .iter()
                .any(|t| (t.frequency - note_frequency(72)).abs() < 1e-9)
        );
        assert!(readout(&sim, "正在响的音").contains("C5(旋律)"));
        let mut expected = [false; KEY_COUNT];
        for midi in [48, 52, 55, 72] {
            expected[key_index_for_midi(midi)] = true;
        }
        assert_eq!(sim.lit_keys(), expected);
        assert_eq!(
            scene_lit_keys(&sim),
            vec![
                key_index_for_midi(48),
                key_index_for_midi(52),
                key_index_for_midi(55),
                key_index_for_midi(72),
            ]
        );
    }

    #[test]
    fn unknown_action_is_rejected() {
        let mut sim = PianoWaveSim::new();
        for id in ["nope", "key_c", "key_e", "release_all", "auto"] {
            assert!(
                matches!(sim.trigger_action(id), Err(SimError::UnknownAction(_))),
                "动作 {id} 应被拒绝"
            );
        }
        assert_eq!(sim.actions().len(), 1);
        assert_eq!(sim.actions()[0].id, "play_song");
    }

    #[test]
    fn non_finite_or_zero_dt_is_ignored() {
        let mut sim = PianoWaveSim::new();
        pointer_press(&mut sim, key_index_for_midi(60));
        for bad in [f64::NAN, f64::INFINITY, 0.0, -0.5] {
            sim.step(bad);
        }
        assert_eq!(sim.time, 0.0);
        assert_eq!(sim.sound().unwrap().tones.len(), 1);
        sim.step(1e9);
        assert!((sim.time - 0.05).abs() < 1e-12);
    }

    #[test]
    fn reset_clears_everything() {
        let mut sim = PianoWaveSim::new();
        pointer_press(&mut sim, key_index_for_midi(60));
        sim.step(0.2);
        sim.trigger_action("play_song").unwrap();
        sim.step(0.1);
        sim.reset(7);
        assert_eq!(sim.time, 0.0);
        assert_eq!(sim.song_origin, 0.0, "重置应清空歌曲起点");
        assert_eq!(sim.held_key, None, "重置应松开手动键");
        assert!(sim.key_released_at.iter().all(|t| t.is_none()));
        assert!(sim.lit_keys().iter().all(|&on| !on));
        assert!(sim.active_actions().is_empty());
        assert!(sim.sound().unwrap().tones.is_empty());
        assert_eq!(sim.actions()[0].label, "播放歌曲");
        assert_eq!(readout(&sim, "播放歌曲"), "未播放");
        assert_eq!(sim.output().chart.unwrap().series[0].name, "静音 (silence)");
    }

    #[test]
    fn long_run_after_song_stays_stable() {
        let mut sim = PianoWaveSim::new();
        sim.trigger_action("play_song").unwrap();
        for _ in 0..320 {
            sim.step(0.05);
        }
        assert!(sim.song.is_none());
        for _ in 0..600 {
            sim.step(0.05);
        }
        assert!(sim.sound().unwrap().tones.is_empty());
        assert!(
            sim.tone_log.len() <= 80,
            "日志有界，实际 {}",
            sim.tone_log.len()
        );
        let out = sim.output();
        assert!(
            out.chart.unwrap().series[0]
                .points
                .iter()
                .all(|p| p[1].is_finite())
        );
    }

    #[test]
    fn deterministic_same_steps_same_output() {
        let run = |sim: &mut PianoWaveSim| {
            pointer_press(sim, key_index_for_midi(60));
            for _ in 0..24 {
                sim.step(1.0 / 60.0);
            }
            sim.trigger_action("play_song").unwrap();
            for _ in 0..40 {
                sim.step(1.0 / 60.0);
            }
        };
        let mut a = PianoWaveSim::new();
        run(&mut a);
        let mut b = PianoWaveSim::new();
        run(&mut b);
        assert_eq!(a.output(), b.output());
        assert_eq!(a.sound(), b.sound());
        // 这是在 t ≈ 0.4 s 起播的（t > 0）：除两次运行一致外，状态本身也必须干净。
        let sound = a.sound().unwrap();
        assert_eq!(sound.tones.len(), 4, "t > 0 起播后应只有 4 个正在响的音");
        let names = readout(&a, "正在响的音");
        assert_eq!(names, "C3 · E3 · G3 · C5(旋律)");
        let mut parts: Vec<&str> = names.split(" · ").collect();
        let listed = parts.len();
        parts.sort_unstable();
        parts.dedup();
        assert_eq!(
            parts.len(),
            listed,
            "「正在响的音」不应有重复名字（ghost 音）：{names}"
        );
        let chart = a.output().chart.expect("chart");
        // 4 个正在响的音 + 起播前手动键与开头小节音的释放尾（最多 3 + 4 个）+ 总波形。
        assert!(
            chart.series.len() <= 12,
            "图表系列数应有界（无幽灵音），实际 {}：{:?}",
            chart.series.len(),
            chart
                .series
                .iter()
                .map(|s| s.name.as_str())
                .collect::<Vec<_>>()
        );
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
            assert!(
                (e.start_beats - prev).abs() < 1e-9,
                "旋律应连续无空拍: {}",
                e.start_beats
            );
            prev = e.start_beats + e.dur_beats;
            assert!([67, 69, 71, 72, 74, 76, 77].contains(&e.midi));
            assert!((FIRST_MIDI..=LAST_MIDI).contains(&e.midi));
        }
        assert!((prev - SONG_BEATS).abs() < 1e-9);
        let triad_pcs: [(&str, [u8; 3]); 6] = [
            ("C", [0, 4, 7]),
            ("Dm", [2, 5, 9]),
            ("Em", [4, 7, 11]),
            ("F", [0, 5, 9]),
            ("G", [2, 7, 11]),
            ("Am", [0, 4, 9]),
        ];
        for c in &CHORD_DEFS {
            for m in c.midis {
                assert!((48..=59).contains(&m), "和弦伴奏应在低八度 C3–B3：{m}");
            }
            let mut pcs: Vec<u8> = c.midis.iter().map(|m| m % 12).collect();
            pcs.sort_unstable();
            pcs.dedup();
            let (_, expected) = triad_pcs
                .iter()
                .find(|(name, _)| *name == c.name)
                .expect("已知和弦");
            assert_eq!(pcs, expected.to_vec(), "{} 音级不符", c.name);
        }
    }

    #[test]
    fn keyboard_scene_draws_36_keys_with_labels() {
        let sim = PianoWaveSim::new();
        let out = sim.output();
        assert_eq!(out.scene.polygons.len(), 21 * 7 + 15 * 4);
        assert_eq!(out.scene.lines.len(), 21 * 9 + 15 * 6);
        assert_eq!(out.scene.labels.len(), 21);
        let labels = &out.scene.labels;
        let texts: Vec<&str> = labels.iter().map(|l| l.text).collect();
        for needle in ["C3", "C4", "C5"] {
            assert!(texts.contains(&needle), "缺标签 {needle}");
        }
        for letter in ["D", "E", "F", "G", "A", "B"] {
            assert_eq!(
                texts.iter().filter(|&&t| t == letter).count(),
                3,
                "{letter} 应在 3 个八度各出现一次"
            );
        }
        assert_eq!(
            texts
                .iter()
                .filter(|&&t| t == "C3" || t == "C4" || t == "C5")
                .count(),
            3
        );
        // 颜色：白键面 21×7、黑键面 15×4，初始全是非高亮
        let white = out
            .scene
            .polygons
            .iter()
            .filter(|p| p.color == COLOR_KEY_WHITE)
            .count();
        let black = out
            .scene
            .polygons
            .iter()
            .filter(|p| p.color == COLOR_KEY_BLACK)
            .count();
        assert_eq!(white, 21 * 7);
        assert_eq!(black, 15 * 4);
        assert!(
            out.scene
                .polygons
                .iter()
                .all(|p| p.corners.len() == 4 && p.corners.iter().all(|c| c.is_finite()))
        );
        for l in labels {
            assert_eq!(l.color, COLOR_KEY_TEXT_DARK);
            assert!(l.at.is_finite());
            let expected_size = if l.text == "C3" || l.text == "C4" || l.text == "C5" {
                11.0
            } else {
                8.0
            };
            assert_eq!(l.size, expected_size, "{}", l.text);
        }
        for line in &out.scene.lines {
            assert_eq!(line.color, COLOR_KEY_EDGE);
            assert!(
                (0.08..=0.12).contains(&line.width),
                "描边线宽 {} 应在 0.08–0.12",
                line.width
            );
            assert!(!line.dashed);
        }
        let pos = |text: &str| labels.iter().find(|l| l.text == text).unwrap().at.x;
        assert!(pos("C3") < pos("C4") && pos("C4") < pos("C5"));
        assert!(
            labels.windows(2).all(|w| w[0].at.x < w[1].at.x),
            "白键标签应随白键从左到右递增"
        );
    }

    #[test]
    fn pressed_key_lights_only_that_key() {
        let mut sim = PianoWaveSim::new();
        let c4 = key_index_for_midi(60);
        pointer_press(&mut sim, c4);
        assert_eq!(scene_lit_keys(&sim), vec![c4]);
        let out = sim.output();
        let start: usize = (0..c4).map(key_polygon_count).sum();
        let n = key_polygon_count(c4);
        assert_eq!(n, 7);
        for (i, p) in out.scene.polygons.iter().enumerate() {
            if (start..start + n).contains(&i) {
                assert_eq!(p.color, COLOR_KEY_ACTIVE);
            } else {
                assert!(p.color == COLOR_KEY_WHITE || p.color == COLOR_KEY_BLACK);
            }
        }
        let label = |text: &str| {
            out.scene
                .labels
                .iter()
                .find(|l| l.text == text)
                .expect("label")
        };
        assert_eq!(label("C4").color, COLOR_KEY_TEXT_LIT);
        assert_eq!(label("C3").color, COLOR_KEY_TEXT_DARK);
        assert_eq!(label("C5").color, COLOR_KEY_TEXT_DARK);
        pointer_release(&mut sim);
        let out = sim.output();
        assert!(
            out.scene
                .labels
                .iter()
                .all(|l| l.color == COLOR_KEY_TEXT_DARK)
        );
        assert!(scene_lit_keys(&sim).is_empty());
        assert!(
            out.scene
                .polygons
                .iter()
                .all(|p| p.color == COLOR_KEY_WHITE || p.color == COLOR_KEY_BLACK)
        );
        // 黑键按下：整个黑键（4 个面）变高亮，其他键不变
        let cs4 = key_index_for_midi(61);
        pointer_press(&mut sim, cs4);
        assert_eq!(scene_lit_keys(&sim), vec![cs4]);
        let out = sim.output();
        let start: usize = (0..cs4).map(key_polygon_count).sum();
        let n = key_polygon_count(cs4);
        assert_eq!(n, 4);
        for (i, p) in out.scene.polygons.iter().enumerate() {
            if (start..start + n).contains(&i) {
                assert_eq!(p.color, COLOR_KEY_ACTIVE);
            } else {
                assert!(p.color == COLOR_KEY_WHITE || p.color == COLOR_KEY_BLACK);
            }
        }
    }

    #[test]
    fn song_lights_melody_and_chord_keys_in_real_octaves() {
        let mut sim = PianoWaveSim::new();
        sim.trigger_action("play_song").unwrap();
        for _ in 0..14 {
            sim.step(0.05);
        } // 0.7 s：旋律 C5（高八度键 24）+ C 和弦低八度 C3 E3 G3（键 0,4,7）
        let c3 = key_index_for_midi(48);
        let e3 = key_index_for_midi(52);
        let g3 = key_index_for_midi(55);
        let c5 = key_index_for_midi(72);
        let mut expected = [false; KEY_COUNT];
        for key in [c3, e3, g3, c5] {
            expected[key] = true;
        }
        assert_eq!(sim.lit_keys(), expected);
        assert_eq!(scene_lit_keys(&sim), vec![c3, e3, g3, c5]);
        let out = sim.output();
        let label = |text: &str| out.scene.labels.iter().find(|l| l.text == text).unwrap();
        assert_eq!(label("C3").color, COLOR_KEY_TEXT_LIT);
        assert_eq!(label("C4").color, COLOR_KEY_TEXT_DARK);
        assert_eq!(label("C5").color, COLOR_KEY_TEXT_LIT);
    }

    #[test]
    fn initial_view_is_top_down_front_on_keyboard() {
        let sim = PianoWaveSim::new();
        assert_eq!(
            sim.initial_view(),
            Some(CameraPreset {
                yaw: 0.0,
                pitch: 0.85,
                distance: 230.0,
                target: Vec3::new(0.0, 15.0, 0.0),
            })
        );
    }

    #[test]
    fn catalog_exposes_sound_waves_after_flow() {
        let catalog = crate::catalog();
        let index = catalog
            .iter()
            .position(|d| d.metadata.id == "sound_waves")
            .expect("sound_waves in catalog");
        assert_eq!(catalog[index].metadata.subject, Subject::Physics);
        assert_eq!(catalog[index].metadata.branch, "声学 (Acoustics)");
        assert_eq!(catalog[index - 1].metadata.id, "wind_tunnel");
        let sim = (catalog[index].factory)();
        assert_eq!(sim.metadata(), catalog[index].metadata);
    }

    /// 相邻过零点的平均间距（ms）：行波的半周期，正比于 1/f（驻波看不出这个）。
    fn half_period_ms(points: &[[f64; 2]]) -> f64 {
        let xs: Vec<f64> = points
            .windows(2)
            .filter_map(|w| {
                let (y0, y1) = (w[0][1], w[1][1]);
                ((y0 >= 0.0) != (y1 >= 0.0))
                    .then(|| w[0][0] + (w[1][0] - w[0][0]) * (y0.abs() / (y0.abs() + y1.abs())))
            })
            .collect();
        assert!(xs.len() >= 2, "窗口里应有至少两个过零点：{xs:?}");
        (xs[xs.len() - 1] - xs[0]) / (xs.len() - 1) as f64
    }

    #[test]
    fn held_key_shows_traveling_wave_not_standing_wave() {
        let mut sim = PianoWaveSim::new();
        pointer_press(&mut sim, key_index_for_midi(60));
        for _ in 0..7 {
            sim.step(0.05);
        } // 0.35 s：起音段已走完，满幅
        let chart = sim.output().chart.expect("chart");
        assert_eq!(chart.title, "声波波形 (Waveform)");
        assert_eq!(chart.x_label, "时间 (ms · 慢放)");
        assert_eq!(chart.y_label, "振幅");
        assert_eq!(chart.y_range, Some((-1.0, 1.0)));
        assert!(chart.reference_lines.is_empty());
        assert_eq!(chart.series.len(), 1, "按住单个键仍只有一条频率序列");
        assert_eq!(chart.series[0].name, "C4 (261.6 Hz)");
        assert_eq!(chart.series[0].color, COLOR_TOTAL);
        assert!(!chart.series[0].dashed, "单音是蓝色实线");
        let c4_points = &chart.series[0].points;
        assert_eq!(c4_points.len(), WAVE_POINTS);
        assert_eq!(c4_points[0][0], 0.0);
        let window_ms = WAVE_WINDOW_SECONDS * 1000.0;
        assert!((c4_points[180][0] - window_ms).abs() < 1e-9);
        // 行波不是驻波：两端不是常驻波节（驻波 y(0)=y(窗口)=0 恒成立）
        let mut end_node_always = true;
        for _ in 0..20 {
            sim.step(0.05);
            let pts = &sim.output().chart.unwrap().series[0].points;
            if pts[0][1].abs() > 0.05 || pts[180][1].abs() > 0.05 {
                end_node_always = false;
                break;
            }
        }
        assert!(
            !end_node_always,
            "行波两端不应始终是波节（那正是驻波的特征）"
        );

        // 固定 10 ms 窗口（所有键同一时间尺度）：C5 周期数是 C4 的 2 倍、波长为一半。
        let mut high = PianoWaveSim::new();
        pointer_press(&mut high, key_index_for_midi(72));
        for _ in 0..7 {
            high.step(0.05);
        }
        let hchart = high.output().chart.expect("chart");
        assert_eq!(hchart.title, "声波波形 (Waveform)");
        assert_eq!(hchart.x_label, "时间 (ms · 慢放)");
        assert_eq!(hchart.series.len(), 1);
        assert_eq!(hchart.series[0].name, "C5 (523.3 Hz)");
        assert!(!hchart.series[0].dashed);
        let c5_points = &hchart.series[0].points;
        assert_eq!(c5_points.len(), WAVE_POINTS);
        assert!(
            (c5_points[180][0] - c4_points[180][0]).abs() < 1e-9,
            "所有键共用同一 10 ms 窗口"
        );
        let c4_half = half_period_ms(c4_points);
        let c5_half = half_period_ms(c5_points);
        let wavelength_ratio = c4_half / c5_half;
        assert!(
            (wavelength_ratio - 2.0).abs() < 0.05,
            "C5 波长应是 C4 的一半（半周期比 {wavelength_ratio}，C4 {c4_half} ms，C5 {c5_half} ms）"
        );
        let c4_cycles = window_ms / (2.0 * c4_half);
        let c5_cycles = window_ms / (2.0 * c5_half);
        assert!((c4_cycles - 2.62).abs() < 0.05, "C4 周期数 {c4_cycles}");
        assert!((c5_cycles - 5.23).abs() < 0.08, "C5 周期数 {c5_cycles}");
        let cycle_ratio = c5_cycles / c4_cycles;
        assert!(
            (cycle_ratio - 2.0).abs() < 0.05,
            "C4/C5 周期数比应约 2：{cycle_ratio}"
        );
        assert_ne!(
            c4_points[90][1], c5_points[90][1],
            "按住不同键画出的曲线应不同"
        );
        // C3：同一 10 ms 窗口里约 1.31 个周期（不再是和 C4 一样密的 2.5 个周期）
        let mut low = PianoWaveSim::new();
        pointer_press(&mut low, key_index_for_midi(48));
        for _ in 0..7 {
            low.step(0.05);
        }
        let lchart = low.output().chart.expect("chart");
        let c3_points = &lchart.series[0].points;
        assert!((c3_points[180][0] - window_ms).abs() < 1e-9);
        let c3_half = half_period_ms(c3_points);
        let c3_cycles = window_ms / (2.0 * c3_half);
        assert!((c3_cycles - 1.31).abs() < 0.05, "C3 周期数 {c3_cycles}");
        assert!(c3_cycles < c4_cycles * 0.6);
        // 按住所有 36 个键（白/黑、低/高八度）：都是 Waveform 单条实线，同一 10 ms 窗口，
        // 半周期（波长）各不相同且与 1/(2f) 相符 -> 没有两个键画出相同的波长/疏密。
        let mut measured = Vec::with_capacity(KEY_COUNT);
        for (key, name) in KEY_NAMES.iter().enumerate() {
            let mut one = PianoWaveSim::new();
            pointer_press(&mut one, key);
            for _ in 0..7 {
                one.step(0.05);
            }
            let c = one.output().chart.expect("chart");
            assert_eq!(c.title, "声波波形 (Waveform)", "键 {key} 不应切到驻波图");
            assert_eq!(c.x_label, "时间 (ms · 慢放)");
            assert!(!c.title.contains("驻波") && !c.title.contains("Standing"));
            assert_eq!(c.series.len(), 1);
            assert!(!c.series[0].dashed);
            assert!(
                c.series[0].name.starts_with(*name),
                "键 {key}: {}",
                c.series[0].name
            );
            let pts = &c.series[0].points;
            assert_eq!(pts.len(), WAVE_POINTS);
            assert!((pts[180][0] - window_ms).abs() < 1e-9);
            assert!(
                pts.iter().any(|p| p[1].abs() > 0.2),
                "键 {key} 应有满幅行波（不是静音）"
            );
            let half = half_period_ms(pts);
            let expected = 1000.0 / (2.0 * note_frequency(key_midi(key)));
            assert!(
                (half - expected).abs() / expected < 0.05,
                "键 {key} 半周期 {half} ms 应约 {expected} ms"
            );
            measured.push(half);
        }
        for pair in measured.windows(2) {
            assert!(
                pair[0] > pair[1],
                "相邻键半周期应随音高严格递减（不同键波长不同）：{measured:?}"
            );
        }
        let semitone = 2.0_f64.powf(1.0 / 12.0);
        for pair in measured.windows(2) {
            let ratio = pair[0] / pair[1];
            assert!(
                (ratio - semitone).abs() < 0.02,
                "相邻半音半周期比 {ratio} 应约 {semitone}"
            );
        }
    }

    #[test]
    fn chord_sum_is_white_dashed_over_colored_components() {
        let mut sim = PianoWaveSim::new();
        inject_tones(&mut sim, &[60, 64, 67]);
        for _ in 0..12 {
            sim.step(0.05);
        } // 0.6 s，起音走完
        let chart = sim.output().chart.expect("chart");
        assert_eq!(chart.title, "声波波形 (Waveform)");
        assert_eq!(chart.x_label, "时间 (ms · 慢放)");
        assert_eq!(chart.series.len(), 4); // 总波形 + 3 分量
        assert_eq!(chart.series[0].name, "总波形 (sum)");
        assert_eq!(chart.series[0].color, Rgba::rgb(255, 255, 255));
        assert!(chart.series[0].dashed, "和弦总波形应为白色虚线");
        let names: Vec<&str> = chart.series[1..].iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names, vec!["C4", "E4", "G4"]);
        let white = Rgba::rgb(255, 255, 255);
        for (idx, component) in chart.series[1..].iter().enumerate() {
            assert!(!component.dashed, "分量应是实线：{}", component.name);
            assert_ne!(component.color, white, "分量不应是白色：{}", component.name);
            assert_eq!(component.color, COLOR_COMPONENTS[idx]);
        }
        for k in 0..WAVE_POINTS {
            let total = chart.series[0].points[k][1];
            let sum: f64 = chart.series[1..].iter().map(|s| s.points[k][1]).sum();
            assert!((total - sum).abs() < 1e-9, "点 {k}: 总波形应等于分量之和");
            assert!(total.is_finite());
        }
        // 两个音同样：总波形白色虚线，分量彩色实线
        let mut two = PianoWaveSim::new();
        inject_tones(&mut two, &[60, 67]);
        for _ in 0..12 {
            two.step(0.05);
        }
        let tchart = two.output().chart.expect("chart");
        assert_eq!(tchart.series.len(), 3);
        assert_eq!(tchart.series[0].name, "总波形 (sum)");
        assert_eq!(tchart.series[0].color, white);
        assert!(tchart.series[0].dashed);
        assert!(
            tchart.series[1..]
                .iter()
                .all(|s| !s.dashed && s.color != white)
        );
        // 单个音：蓝色实线；静音：灰色实线
        let mut single = PianoWaveSim::new();
        pointer_press(&mut single, key_index_for_midi(60));
        for _ in 0..7 {
            single.step(0.05);
        }
        let schart = single.output().chart.expect("chart");
        assert_eq!(schart.series.len(), 1);
        assert_eq!(schart.series[0].color, COLOR_TOTAL);
        assert!(!schart.series[0].dashed);
        let silence = PianoWaveSim::new().output().chart.expect("chart");
        assert_eq!(silence.series.len(), 1);
        assert_eq!(silence.series[0].color, COLOR_SILENCE);
        assert!(!silence.series[0].dashed);
    }

    #[test]
    fn other_simulations_keep_solid_series() {
        // 平台 Series.dashed 只给声学和弦总波形用；其余模拟的图表/直方图曲线仍全是实线。
        let mut seen = 0usize;
        for descriptor in crate::catalog() {
            if descriptor.metadata.id == "sound_waves" {
                continue;
            }
            let mut sim = (descriptor.factory)();
            for _ in 0..20 {
                sim.step(0.05);
            }
            let out = sim.output();
            let series = out
                .chart
                .iter()
                .flat_map(|c| c.series.iter())
                .chain(out.histogram.iter().flat_map(|h| h.curves.iter()));
            for s in series {
                seen += 1;
                assert!(
                    !s.dashed,
                    "{} 的系列「{}」应仍是实线",
                    descriptor.metadata.id, s.name
                );
            }
        }
        assert!(seen > 0, "至少应检查到一些图表系列");
    }

    #[test]
    fn oscilloscope_x_label_says_slowed() {
        let sim = PianoWaveSim::new();
        assert_eq!(
            sim.output().chart.unwrap().x_label,
            "时间 (ms · 慢放)",
            "空闲示波器的横轴标签"
        );
        let mut sim = PianoWaveSim::new();
        pointer_press(&mut sim, key_index_for_midi(60));
        assert_eq!(
            sim.output().chart.unwrap().x_label,
            "时间 (ms · 慢放)",
            "按住琴键时仍是行波示波器"
        );
        sim.step(0.05);
        assert_eq!(
            sim.output().chart.unwrap().x_label,
            "时间 (ms · 慢放)",
            "按住期间仍是行波示波器"
        );
        pointer_release(&mut sim);
        assert_eq!(
            sim.output().chart.unwrap().x_label,
            "时间 (ms · 慢放)",
            "松开后示波器的横轴标签"
        );
    }

    #[test]
    fn released_key_keeps_oscilloscope() {
        let mut sim = PianoWaveSim::new();
        pointer_press(&mut sim, key_index_for_midi(60));
        for _ in 0..7 {
            sim.step(0.05);
        } // 起音走完，满幅
        let chart = sim.output().chart.expect("chart");
        assert_eq!(chart.title, "声波波形 (Waveform)");
        assert_eq!(chart.x_label, "时间 (ms · 慢放)");
        assert_eq!(chart.series.len(), 1);
        assert!(chart.series[0].name.starts_with("C4"));
        pointer_release(&mut sim);
        let chart = sim.output().chart.expect("chart");
        assert_eq!(chart.title, "声波波形 (Waveform)", "松开后仍是示波器");
        assert_eq!(chart.x_label, "时间 (ms · 慢放)");
        assert!(
            chart.series[0].name.starts_with("C4"),
            "释放尾仍在同一张图里渐隐"
        );
        for _ in 0..12 {
            sim.step(0.05);
        } // 显示释放尾 0.5 s 走完
        let chart = sim.output().chart.expect("chart");
        assert_eq!(chart.title, "声波波形 (Waveform)");
        assert_eq!(chart.series[0].name, "静音 (silence)");
        pointer_press(&mut sim, key_index_for_midi(62));
        for _ in 0..7 {
            sim.step(0.05);
        } // 起音走完，满幅
        let chart = sim.output().chart.expect("chart");
        assert_eq!(chart.title, "声波波形 (Waveform)");
        assert_eq!(chart.x_label, "时间 (ms · 慢放)");
        assert!(chart.series[0].name.starts_with("D4"));
    }

    #[test]
    fn key_dips_and_springs_back() {
        let mut sim = PianoWaveSim::new();
        let c4 = key_index_for_midi(60);
        let pressed_top = WHITE_TOP - PRESS_DIP;
        pointer_press(&mut sim, c4);
        assert_eq!(scene_top_z(&sim, c4), pressed_top);
        pointer_release(&mut sim); // 松开
        assert_eq!(
            scene_top_z(&sim, c4),
            pressed_top,
            "松开瞬间键顶应仍在 {pressed_top}"
        );
        // 回弹：0.18 s 内键顶连续上升、从未低于按下位置，r ≈ 0.5（0.09 s）过冲到 1.29
        let expected_overshoot = WHITE_TOP + 0.2 * PRESS_DIP;
        for i in 0..18 {
            sim.step(0.01);
            let z = scene_top_z(&sim, c4);
            assert!(z >= pressed_top, "第 {i} 步键顶 {z} 不应低于 {pressed_top}");
            if i == 8 {
                assert!(
                    (z - expected_overshoot).abs() < 0.01,
                    "r=0.5 处应过冲到 {expected_overshoot}，实际 {z}"
                );
            }
        }
        sim.step(0.05);
        sim.step(0.05); // 累计 ≥ SPRING_SECS -> 静止
        assert_eq!(scene_top_z(&sim, c4), WHITE_TOP);
        // 黑键同理：下沉、回弹、过冲、静止
        let cs4 = key_index_for_midi(61);
        let black_pressed = BLACK_TOP - PRESS_DIP;
        pointer_press(&mut sim, cs4);
        assert_eq!(scene_top_z(&sim, cs4), black_pressed);
        pointer_release(&mut sim);
        assert_eq!(scene_top_z(&sim, cs4), black_pressed);
        let black_overshoot = BLACK_TOP + 0.2 * PRESS_DIP;
        for i in 0..18 {
            sim.step(0.01);
            let z = scene_top_z(&sim, cs4);
            assert!(
                z >= black_pressed,
                "黑键第 {i} 步键顶 {z} 不应低于 {black_pressed}"
            );
            if i == 8 {
                assert!(
                    (z - black_overshoot).abs() < 0.01,
                    "黑键 r=0.5 处应过冲到 {black_overshoot}，实际 {z}"
                );
            }
        }
        sim.step(0.05);
        sim.step(0.05);
        assert_eq!(scene_top_z(&sim, cs4), BLACK_TOP);
        pointer_press(&mut sim, c4); // 再按住
        sim.reset(1); // 重置清空回弹状态
        assert_eq!(scene_top_z(&sim, c4), WHITE_TOP);
    }

    #[test]
    fn reset_clears_spring_state() {
        let mut sim = PianoWaveSim::new();
        let c4 = key_index_for_midi(60);
        pointer_press(&mut sim, c4);
        sim.step(0.05);
        pointer_release(&mut sim); // 松开，进入回弹
        assert!(
            sim.key_released_at.iter().any(|t| t.is_some()),
            "松开后应记录回弹时间戳"
        );
        assert_eq!(sim.held_key, None);
        sim.reset(1);
        assert!(
            sim.key_released_at.iter().all(|t| t.is_none()),
            "重置必须清空回弹时间戳"
        );
        assert_eq!(
            scene_top_z(&sim, c4),
            WHITE_TOP,
            "重置后键顶应为 {WHITE_TOP}"
        );
    }

    #[test]
    fn song_lit_keys_do_not_dip() {
        let mut sim = PianoWaveSim::new();
        sim.trigger_action("play_song").unwrap();
        for _ in 0..14 {
            sim.step(0.05);
        } // 0.7 s：旋律 C5 + C 和弦低八度 C3 E3 G3
        let lit = scene_lit_keys(&sim);
        assert!(!lit.is_empty(), "歌曲应点亮若干琴键");
        assert_eq!(
            lit,
            vec![
                key_index_for_midi(48),
                key_index_for_midi(52),
                key_index_for_midi(55),
                key_index_for_midi(72),
            ]
        );
        for key in 0..KEY_COUNT {
            let rest = if is_black_key(key) {
                BLACK_TOP
            } else {
                WHITE_TOP
            };
            assert_eq!(scene_top_z(&sim, key), rest, "键 {key} 顶面不应下沉");
        }
    }

    #[test]
    fn spring_only_runs_after_release() {
        let mut sim = PianoWaveSim::new();
        let c4 = key_index_for_midi(60);
        pointer_press(&mut sim, c4);
        for i in 0..10 {
            sim.step(0.05);
            assert_eq!(
                scene_top_z(&sim, c4),
                WHITE_TOP - PRESS_DIP,
                "按住期间第 {i} 步不应回弹"
            );
        }
    }

    // ---- T9：波形可视化放慢（始终是行波，不再切驻波） ----

    #[test]
    fn held_traveling_wave_oscillates_visibly_slowly() {
        let mut sim = PianoWaveSim::new();
        pointer_press(&mut sim, key_index_for_midi(60));
        for _ in 0..7 {
            sim.step(0.05);
        } // 0.35 s，起音走完
        let sample = |sim: &PianoWaveSim| sim.output().chart.unwrap().series[0].points[0][1];
        let a = sample(&sim);
        sim.step(0.05);
        let b = sample(&sim);
        let delta = (a - b).abs();
        assert!(delta > 1e-4, "行波应随时间变化，实际只变了 {delta}");
        assert!(
            delta < 0.05,
            "相位应缓慢推进（0.25 圈/秒），0.05 s 内不应是高频抖动：{delta}"
        );
        // 4 秒 = 一个慢相位周期：固定位置只过零约 2 次（真实频率会几百次）
        let mut ys = vec![sample(&sim)];
        for _ in 0..80 {
            sim.step(0.05);
            ys.push(sample(&sim));
        }
        let crossings = crossing_count(&ys);
        assert!(
            (1..=3).contains(&crossings),
            "4 秒（一个慢相位周期）固定点过零应约 1–3 次，实际 {crossings}"
        );
        // 行波两端不是驻波波节：波在前进，端点高度会随时间变
        let mut end_ever_nonzero = false;
        for _ in 0..40 {
            sim.step(0.05);
            let pts = &sim.output().chart.unwrap().series[0].points;
            if pts[0][1].abs() > 0.05 || pts[180][1].abs() > 0.05 {
                end_ever_nonzero = true;
                break;
            }
        }
        assert!(end_ever_nonzero, "行波两端不应恒为波节（两端固定才是驻波）");
    }

    #[test]
    fn held_wave_wavelength_scales_with_pitch() {
        // 按住时行波的空间频率是真实 f：半周期（相邻过零间距）正比于 1/f。
        let half_period = |midi: u8| -> f64 {
            let mut sim = PianoWaveSim::new();
            pointer_press(&mut sim, key_index_for_midi(midi));
            for _ in 0..7 {
                sim.step(0.05);
            }
            let chart = sim.output().chart.unwrap();
            assert_eq!(chart.title, "声波波形 (Waveform)");
            half_period_ms(&chart.series[0].points)
        };
        let c4 = half_period(60);
        let a4 = half_period(69);
        let c5 = half_period(72);
        let expected_c4 = 1000.0 / (2.0 * note_frequency(60));
        assert!(
            (c4 - expected_c4).abs() / expected_c4 < 0.02,
            "C4 半周期 {c4} ms 应约 {expected_c4} ms"
        );
        let a_ratio = c4 / a4;
        let expected_a = 440.0 / 261.63;
        assert!(
            (a_ratio - expected_a).abs() / expected_a < 0.03,
            "C4/A4 半周期比 {a_ratio} 应约 {expected_a}"
        );
        let c_ratio = c4 / c5;
        assert!(
            (c_ratio - 2.0).abs() < 0.05,
            "C4/C5 半周期比 {c_ratio} 应约 2（高八度波长减半）"
        );
    }

    #[test]
    fn oscilloscope_window_shows_few_cycles() {
        // 按住时示波器就是行波；窗口固定 10 ms（所有键同一时间尺度）
        let mut sim = PianoWaveSim::new();
        pointer_press(&mut sim, key_index_for_midi(60));
        for _ in 0..4 {
            sim.step(0.05);
        }
        let chart = sim.output().chart.expect("chart");
        assert_eq!(chart.title, "声波波形 (Waveform)");
        assert_eq!(chart.series.len(), 1);
        let points = &chart.series[0].points;
        let span_ms = points[180][0] - points[0][0];
        let expected_ms = WAVE_WINDOW_SECONDS * 1000.0;
        assert!(
            (span_ms - expected_ms).abs() < 1e-9,
            "x 跨度应恒为固定窗口 {expected_ms} ms，实际 {span_ms} ms"
        );
        let crossings = crossing_count(&points.iter().map(|p| p[1]).collect::<Vec<_>>());
        // C4 261.6 Hz × 10 ms ≈ 2.62 个周期 -> 5（或 6）次过零
        assert!(
            (4..=6).contains(&crossings),
            "C4 × 10 ms ≈ 2.62 周期，过零 {crossings}"
        );
        // A4 的周期更短 -> 同样的固定窗口里周期更多（440 Hz × 10 ms = 4.4 个周期 -> 8–9 次过零）
        let mut a = PianoWaveSim::new();
        pointer_press(&mut a, key_index_for_midi(69));
        for _ in 0..4 {
            a.step(0.05);
        }
        let achart = a.output().chart.expect("chart");
        assert!(
            (achart.series[0].points[180][0] - expected_ms).abs() < 1e-9,
            "A4 也共用同一 10 ms 窗口"
        );
        let ays: Vec<f64> = achart.series[0].points.iter().map(|p| p[1]).collect();
        let a_crossings = crossing_count(&ays);
        assert!(
            (8..=10).contains(&a_crossings),
            "A4 × 10 ms = 4.4 周期，过零 {a_crossings}"
        );
        assert!(
            a_crossings > crossings,
            "A4 的过零数应更多（C4 {crossings}，A4 {a_crossings}）"
        );
    }

    #[test]
    fn oscilloscope_phase_travels_one_way() {
        let freq = note_frequency(60);
        let k = TAU * freq;
        // 采样间隔 0.25 s（每 5 步 × 0.05 s）与更宽的 0.75 s 都必须通过：
        // 波峰位置由解缠后的相位解析计算，不再受 atan2 缠绕影响。
        for interval in [0.25_f64, 0.75] {
            let steps = (interval / 0.05).round() as usize;
            let mut sim = PianoWaveSim::new();
            pointer_press(&mut sim, key_index_for_midi(60));
            let mut phases = Vec::new();
            for _ in 0..4 {
                for _ in 0..steps {
                    sim.step(0.05);
                }
                let series = sim.wave_series();
                assert_eq!(series.len(), 1, "单个音应只有一条系列");
                phases.push(wave_phase(&series[0].points, freq));
            }
            // 相邻两次采样的相位差 + 解缠后的连续测得相位 P（P = −φ mod 2π）
            let mut unwrapped = vec![phases[0]];
            let mut diffs = Vec::with_capacity(phases.len() - 1);
            for w in phases.windows(2) {
                let mut d = w[1] - w[0];
                while d > PI {
                    d -= TAU;
                }
                while d < -PI {
                    d += TAU;
                }
                diffs.push(d);
                let last = unwrapped[unwrapped.len() - 1];
                unwrapped.push(last + d);
            }
            for d in &diffs {
                assert!(d.abs() > 1e-6, "相位不应原地不动：{diffs:?}");
                assert!(d.abs() < PI, "相位差应小于半圈（不折返）：{diffs:?}");
                // 速率钉死：每秒推进 0.25 圈（TAU·0.25 rad/s）；
                // 0.25 s 采样应推进 TAU·0.25·0.25 ≈ 0.3927 rad（±0.05）。
                // 期望值不能用 SLOW_PHASE_HZ 推导，否则改成 0.4/0.5 仍绿。
                let expected = TAU * 0.25 * interval;
                assert!(
                    (d.abs() - expected).abs() < 0.05,
                    "采样间隔 {interval} s 应推进 {expected:.4} rad，实际 {d:.4}（diffs={diffs:?}）"
                );
            }
            assert!(
                diffs.windows(2).all(|w| w[0].signum() == w[1].signum()),
                "相位差应同号（波峰不掉头）：{diffs:?}"
            );
            // 波峰单调右移：解析式 x = (φ + π/2)/k，其中连续相位 φ = −P。
            let crests: Vec<f64> = unwrapped.iter().map(|&p| (-p + PI / 2.0) / k).collect();
            assert!(
                crests.windows(2).all(|w| w[1] > w[0]),
                "波峰应单调右移（采样间隔 {interval} s）：{crests:?}"
            );
        }
    }

    #[test]
    fn oscilloscope_window_is_stationary() {
        let mut sim = PianoWaveSim::new();
        for _ in 0..6 {
            sim.step(0.05);
        } // 先跑 0.3 s
        pointer_press(&mut sim, key_index_for_midi(60));
        sim.step(0.05); // 起音段走完，音正在响
        let (window, start) = sim.wave_window_span();
        assert_eq!(start, 0.0, "窗口起点应恒为 0（相位空间切片），实际 {start}");
        assert!(
            (window - WAVE_WINDOW_SECONDS).abs() < 1e-12,
            "窗口长度应恒为固定 {WAVE_WINDOW_SECONDS} s，实际 {window}"
        );
        // 窗口既不随时间移动，也不再锚在起音处
        for _ in 0..20 {
            sim.step(0.05);
        }
        let (later_window, later_start) = sim.wave_window_span();
        assert_eq!(later_start, 0.0, "窗口起点应始终为 0");
        assert!(
            (later_window - window).abs() < 1e-12,
            "窗口长度不该随时间变：{later_window} vs {window}"
        );
        // 窗口不是「最近 W 秒」的时间切片：现在早已远超过一个窗口
        assert!(
            sim.time > window,
            "当前时间 {} 应远大于窗口长度 {window}",
            sim.time
        );
    }

    #[test]
    fn oscilloscope_shows_attack_envelope() {
        let mut sim = PianoWaveSim::new();
        pointer_press(&mut sim, key_index_for_midi(60));
        // 画面上的起音被 ENVELOPE_SLOWMO = 20 放慢：15 ms -> 300 ms。
        // 每 15 ms 采一格，共 20 格走完慢放起音。
        let mut amps = Vec::new();
        for _ in 0..20 {
            sim.step(0.015);
            amps.push(wave_amplitude(&sim.wave_series()));
        }
        // 起音段内幅度从 ~0 单调长起来（这条钉住「包络看不见」的缺陷）
        for w in amps.windows(2) {
            assert!(w[1] > w[0], "起音幅度应递增：{amps:?}");
        }
        // 真实 15 ms 时慢放起音只走完 1/20 -> 幅度仍接近 0（旧行为这里已是满幅）
        assert!(
            amps[0] < 0.05,
            "慢放起音：真实 15 ms 时幅度仍应接近 0：{}",
            amps[0]
        );
        // 慢放起音的中点（150 ms）约半幅，300 ms 后接近满幅
        assert!(
            (amps[9] - 0.5 * KEY_GAIN).abs() < 0.02,
            "150 ms 应约半幅 {}：{}",
            0.5 * KEY_GAIN,
            amps[9]
        );
        assert!(
            amps[19] > 0.95 * KEY_GAIN,
            "300 ms 应接近满幅 {KEY_GAIN}：{}",
            amps[19]
        );
        // 松开：释放段同样放慢 20 倍（25 ms -> 500 ms）；音频侧立刻停。
        pointer_release(&mut sim); // 松开（t = 300 ms）
        assert!(
            sim.sound().unwrap().tones.is_empty(),
            "音频侧应立刻停止发声（不受显示慢放影响）"
        );
        sim.step(0.025); // 真实 25 ms 后（旧行为已衰减到 0）
        let still = wave_amplitude(&sim.wave_series());
        assert!(
            still > 0.9 * KEY_GAIN,
            "慢放释放：真实 25 ms 后幅度仍应接近满幅 {KEY_GAIN}：{still}"
        );
        let mut decay = vec![still];
        for _ in 0..9 {
            sim.step(0.05);
            decay.push(wave_amplitude(&sim.wave_series()));
        }
        for w in decay.windows(2) {
            assert!(w[1] < w[0], "释放段幅度应衰减：{decay:?}");
        }
        sim.step(0.03); // 松开后 505 ms ≥ 25 ms × 20 -> 完全衰减
        assert_eq!(
            wave_amplitude(&sim.wave_series()),
            0.0,
            "慢放释放 500 ms 后幅度应归零"
        );
    }

    #[test]
    fn oscilloscope_window_is_not_anchored_at_note_start() {
        let mut sim = PianoWaveSim::new();
        for _ in 0..6 {
            sim.step(0.05);
        } // 先跑 0.3 s，再起音
        let start = sim.time;
        pointer_press(&mut sim, key_index_for_midi(60));
        sim.step(0.05); // 起音段走完，音正在响
        let (_, window_start) = sim.wave_window_span();
        assert_eq!(
            window_start, 0.0,
            "窗口起点不再锚在起音处（音符起于 {start}）"
        );
        // 读图（按住时就是行波示波器）：画的是这个音的波，不是一段起音之前的零
        let chart = sim.output().chart.expect("chart");
        assert!(
            chart.series[0].name.starts_with("C4"),
            "{}",
            chart.series[0].name
        );
        assert!(
            chart.series[0].points.iter().any(|p| p[1].abs() > 1e-6),
            "窗口里应看得见这个音的波形"
        );
        // 输出图表的 x 轴确实从 0 ms 起、跨度等于窗口长度（不锚在起音时刻）。
        let points = &chart.series[0].points;
        assert_eq!(points[0][0], 0.0, "x 轴应从 0 ms 起（相位空间切片）");
        let (window, _) = sim.wave_window_span();
        assert!(
            (points[180][0] - window * 1000.0).abs() < 1e-9,
            "x 轴跨度应等于窗口 {} ms，实际 {}",
            window * 1000.0,
            points[180][0]
        );
    }

    /// 停止后在同一时刻立刻重新起播：上一次已停止的旧记录不能挡住新歌的同名同刻音
    /// （去重只看未收尾的记录；收尾只关未收尾记录）。
    #[test]
    fn restarted_song_does_not_reuse_stopped_records() {
        let mut sim = PianoWaveSim::new();
        sim.trigger_action("play_song").unwrap();
        // 直接跳到第 13 拍：Em 和弦的 E3/G3/B3 闸门恰在 7.8 s 打开（start == origin + 13 × 0.6）。
        let beat13 = 13.0 * BEAT_SECONDS;
        sim.time = beat13;
        sim.song = Some(beat13);
        sim.sync_song();
        assert_eq!(sim.sound().unwrap().tones.len(), 4); // Em 三音 + 旋律 E5
        sim.trigger_action("play_song").unwrap(); // 在同一时刻停止
        sim.trigger_action("play_song").unwrap(); // 又在同一时刻重新起播（新 origin = 7.8）
        sim.step(0.01);
        // 新歌开头：G4 旋律 + C 大三和弦低八度 C3 E3 G3；旧的 Em 记录（已 stop）留在日志里但不该复用。
        assert_eq!(
            sim.sound().unwrap().tones.len(),
            4,
            "重新起播后应有 4 个音：{}",
            readout(&sim, "正在响的音")
        );
        assert_eq!(readout(&sim, "正在响的音"), "C3 · E3 · G3 · G4(旋律)");
        assert_eq!(readout(&sim, "和弦"), "C 大三和弦 (C major)");
    }

    /// 回归（C1）：歌曲在 t > 0 起播（正常用户流程，先跑过若干帧再点「播放歌曲」）
    /// 必须与 t = 0 起播完全一致——闸门时间由固定起点推出，不会因 `time − elapsed`
    /// 的 ULP 漂移而产生重复或永不收尾的幽灵音。
    #[test]
    fn song_started_after_t0_stays_clean() {
        // (曲内时刻 s, 此刻「正在响的音」, 图表系列数)
        let checkpoints = [
            (0.5_f64, "C3 · E3 · G3 · G4(旋律)", 5_usize),
            (2.0, "C3 · E3 · G3 · C5(旋律)", 6),
            (5.0, "D3 · F3 · A3 · D5(旋律)", 6),
            (10.0, "C3 · E3 · A3 · C5(旋律)", 9),
        ];
        let dt = 1.0 / 120.0;
        let mut failures = Vec::new();
        for start_steps in [0_usize, 1, 30, 60] {
            let mut sim = PianoWaveSim::new();
            for _ in 0..start_steps {
                sim.step(dt);
            }
            sim.trigger_action("play_song").unwrap();
            let mut stepped = 0_usize;
            for &(t_song, expected_names, expected_series) in &checkpoints {
                let target = (t_song * 120.0).round() as usize;
                while stepped < target {
                    sim.step(dt);
                    stepped += 1;
                }
                let tones = sim.sound().unwrap().tones.len();
                let open = sim.tone_log.iter().filter(|r| r.stop.is_none()).count();
                let series = sim.output().chart.expect("chart").series.len();
                let names = readout(&sim, "正在响的音");
                let mut parts: Vec<&str> = names.split(" · ").collect();
                let listed = parts.len();
                parts.sort_unstable();
                parts.dedup();
                let unique = parts.len() == listed;
                if tones != 4
                    || open != 4
                    || series != expected_series
                    || names != expected_names
                    || !unique
                {
                    failures.push(format!(
                        "start_steps={start_steps} t_song={t_song}: tones={tones} open={open} series={series} names={names:?} unique={unique}"
                    ));
                }
            }
        }
        assert!(
            failures.is_empty(),
            "歌曲在 t > 0 起播后状态应干净：\n{}",
            failures.join("\n")
        );
    }

    // ---- 新模型钉死测试 ----

    #[test]
    fn keyboard_has_three_octaves_white_and_black() {
        assert_eq!(FIRST_MIDI, 48);
        assert_eq!(LAST_MIDI, 83);
        assert_eq!(KEY_COUNT, 36);
        let boxes = key_boxes();
        assert_eq!(boxes.len(), KEY_COUNT);
        let whites: Vec<usize> = (0..KEY_COUNT).filter(|&k| !is_black_key(k)).collect();
        let blacks: Vec<usize> = (0..KEY_COUNT).filter(|&k| is_black_key(k)).collect();
        assert_eq!(whites.len(), 21);
        assert_eq!(blacks.len(), 15);
        // 键 -> MIDI 与音级分类：白键 C D E F G A B，黑键 C# D# F# G# A#
        for (key, name) in KEY_NAMES.iter().enumerate() {
            let midi = key_midi(key);
            assert_eq!(midi, FIRST_MIDI + key as u8);
            assert_eq!(key_index_for_midi(midi), key);
            let pc = midi % 12;
            assert_eq!(is_black_key(key), matches!(pc, 1 | 3 | 6 | 8 | 10));
            if is_black_key(key) {
                assert!(name.contains('#'), "{name}");
            } else {
                assert!(!name.contains('#'), "{name}");
                assert!(matches!(pc, 0 | 2 | 4 | 5 | 7 | 9 | 11));
            }
        }
        // 十二平均律频率
        assert!((note_frequency(48) - 130.81).abs() < 0.01);
        assert!((note_frequency(83) - 987.77).abs() < 0.01);
        assert_eq!(note_frequency(69), 440.0);
        // 名称 C3..B5 / C#3..A#5
        assert_eq!(KEY_NAMES[0], "C3");
        assert_eq!(KEY_NAMES[12], "C4");
        assert_eq!(KEY_NAMES[24], "C5");
        assert_eq!(KEY_NAMES[35], "B5");
        assert_eq!(KEY_NAMES[1], "C#3");
        assert_eq!(KEY_NAMES[3], "D#3");
        assert_eq!(KEY_NAMES[6], "F#3");
        assert_eq!(KEY_NAMES[8], "G#3");
        assert_eq!(KEY_NAMES[10], "A#3");
        assert_eq!(KEY_NAMES[13], "C#4");
        assert_eq!(KEY_NAMES[15], "D#4");
        assert_eq!(KEY_NAMES[18], "F#4");
        assert_eq!(KEY_NAMES[20], "G#4");
        assert_eq!(KEY_NAMES[22], "A#4");
        assert_eq!(KEY_NAMES[25], "C#5");
        assert_eq!(KEY_NAMES[34], "A#5");
        assert_eq!(note_name(61), "C#4");
        assert_eq!(note_name(60), "C4");
        // 键盘几何常量
        assert!((KEYBOARD_WIDTH - 120.6).abs() < 1e-4);
        assert!((X_LEFT + 60.3).abs() < 1e-4);
        assert_eq!(WHITE_W, 5.6);
        assert_eq!(WHITE_GAP, 0.15);
        assert_eq!(WHITE_LEN, 30.0);
        assert_eq!(WHITE_TOP, 1.2);
        assert_eq!(BLACK_W, 3.4);
        assert_eq!(BLACK_LEN, 18.0);
        assert_eq!(BLACK_Y0, 12.0);
        assert_eq!(BLACK_TOP, 2.6);
        // 白键：21 个从左到右、等宽、间隙 0.15
        let mut prev_x1: Option<f32> = None;
        for &key in &whites {
            let b = boxes[key];
            assert!((b.x1 - b.x0 - WHITE_W).abs() < 1e-4);
            assert_eq!(b.y0, 0.0);
            assert_eq!(b.y1, WHITE_LEN);
            assert_eq!(b.z0, 0.0);
            assert_eq!(b.z1, WHITE_TOP);
            if let Some(px1) = prev_x1 {
                assert!((b.x0 - px1 - WHITE_GAP).abs() < 1e-4, "白键间隙应为 0.15");
            }
            prev_x1 = Some(b.x1);
        }
        assert!((boxes[whites[0]].x0 - X_LEFT).abs() < 1e-4);
        assert!((boxes[whites[20]].x1 - (X_LEFT + KEYBOARD_WIDTH)).abs() < 1e-4);
        // 黑键：更短、更高、更窄，跨在相邻白键的缝上
        for &key in &blacks {
            let b = boxes[key];
            assert!((b.x1 - b.x0 - BLACK_W).abs() < 1e-4);
            assert_eq!(b.y0, BLACK_Y0);
            assert_eq!(b.y1, WHITE_LEN);
            assert_eq!(b.z0, 0.0);
            assert_eq!(b.z1, BLACK_TOP);
            assert!(b.z1 > WHITE_TOP);
            assert!(b.y0 > 0.0);
        }
        // 2-3 分组：每八度 5 个黑键位于白键对 {0,1},{1,2},{3,4},{4,5},{5,6} 交界，
        // 没有 E–F（2–3）与 B–C（6–0）处的黑键。
        let white_spans: Vec<(f32, f32)> =
            whites.iter().map(|&k| (boxes[k].x0, boxes[k].x1)).collect();
        for octave in 0..3 {
            let base_white = octave * 7;
            let base_key = octave * 12;
            let mut observed: Vec<(usize, usize)> = Vec::new();
            for pc_idx in 0..12 {
                let key = base_key + pc_idx;
                if !is_black_key(key) {
                    continue;
                }
                let b = boxes[key];
                let cx = (b.x0 + b.x1) / 2.0;
                let (w, dist) = (0..20)
                    .map(|w| {
                        let boundary = (white_spans[w].1 + white_spans[w + 1].0) / 2.0;
                        (w, (cx - boundary).abs())
                    })
                    .min_by(|a, b| a.1.total_cmp(&b.1))
                    .expect("white boundary");
                assert!(
                    dist <= BLACK_SHIFT + 1e-4,
                    "黑键中心应贴近白键交界：dist={dist}"
                );
                // 黑键同时压在相邻两个白键上（真实钢琴黑键跨在缝上）
                assert!(b.x0 < white_spans[w].1 && b.x1 > white_spans[w + 1].0);
                observed.push((w - base_white, w + 1 - base_white));
            }
            observed.sort_unstable();
            assert_eq!(
                observed,
                vec![(0, 1), (1, 2), (3, 4), (4, 5), (5, 6)],
                "第 {octave} 个八度黑键应为 2-3 分组"
            );
            assert!(!observed.iter().any(|&p| p == (2, 3) || p == (6, 0)));
        }
    }

    #[test]
    fn pointer_ray_presses_and_releases_keys() {
        let mut sim = PianoWaveSim::new();
        let c4 = key_index_for_midi(60);
        let e4 = key_index_for_midi(64);
        let cs4 = key_index_for_midi(61);
        let a4 = key_index_for_midi(69);
        let down = Vec3::new(0.0, 0.0, -1.0);
        // 按下白键 C4
        let (origin, dir) = key_top_ray(c4);
        sim.scene_pointer(PointerPhase::Press, origin, dir);
        let tones = sim.sound().unwrap().tones;
        assert_eq!(tones.len(), 1);
        assert!(
            (tones[0].frequency - 261.63).abs() < 0.01,
            "{}",
            tones[0].frequency
        );
        assert!((tones[0].gain - 0.3).abs() < 1e-6);
        assert_eq!(sim.held_key, Some(c4));
        assert_eq!(readout(&sim, "正在响的音"), "C4");
        assert_eq!(scene_lit_keys(&sim), vec![c4]);
        assert_eq!(sim.lit_keys().iter().filter(|&&on| on).count(), 1);
        // 松开 -> 无声、读数清空、回弹开始
        pointer_release(&mut sim);
        assert!(sim.sound().unwrap().tones.is_empty());
        assert_eq!(readout(&sim, "正在响的音"), "—");
        assert!(scene_lit_keys(&sim).is_empty());
        assert_eq!(sim.held_key, None);
        assert!(sim.key_released_at[c4].is_some(), "松开应记录回弹时刻");
        // 命中黑键 C#4：277.18 Hz，名字 C#4
        let (origin, dir) = key_top_ray(cs4);
        sim.scene_pointer(PointerPhase::Press, origin, dir);
        let tones = sim.sound().unwrap().tones;
        assert_eq!(tones.len(), 1);
        assert!(
            (tones[0].frequency - 277.18).abs() < 0.01,
            "{}",
            tones[0].frequency
        );
        assert_eq!(readout(&sim, "正在响的音"), "C#4");
        assert_eq!(scene_lit_keys(&sim), vec![cs4]);
        pointer_release(&mut sim);
        assert!(sim.sound().unwrap().tones.is_empty());
        // 按住 C4 拖到相邻白键 E4：C4 停、E4 响（Drag 每帧重复发也幂等）
        let (origin, dir) = key_top_ray(c4);
        sim.scene_pointer(PointerPhase::Press, origin, dir);
        for _ in 0..3 {
            let (origin, dir) = key_top_ray(e4);
            sim.scene_pointer(PointerPhase::Drag, origin, dir);
        }
        let tones = sim.sound().unwrap().tones;
        assert_eq!(tones.len(), 1);
        assert!((tones[0].frequency - note_frequency(64)).abs() < 1e-9);
        assert_eq!(readout(&sim, "正在响的音"), "E4");
        assert_eq!(sim.held_key, Some(e4));
        assert!(sim.key_released_at[c4].is_some());
        assert_eq!(scene_lit_keys(&sim), vec![e4]);
        let key_records = sim
            .tone_log
            .iter()
            .filter(|r| r.role == ToneRole::Key)
            .count();
        assert_eq!(
            sim.tone_log
                .iter()
                .filter(|r| r.role == ToneRole::Key && r.stop.is_none())
                .count(),
            1,
            "同一时刻只应有一个未收尾的手动键记录"
        );
        let (origin, dir) = key_top_ray(e4);
        sim.scene_pointer(PointerPhase::Drag, origin, dir);
        assert_eq!(
            sim.tone_log
                .iter()
                .filter(|r| r.role == ToneRole::Key)
                .count(),
            key_records,
            "同一键重复 Drag 不应重启音"
        );
        assert_eq!(sim.sound().unwrap().tones.len(), 1);
        // 拖到键盘外 -> 松开
        sim.scene_pointer(PointerPhase::Drag, Vec3::new(200.0, 15.0, 100.0), down);
        assert!(sim.sound().unwrap().tones.is_empty());
        assert_eq!(sim.held_key, None);
        assert!(scene_lit_keys(&sim).is_empty());
        // 按空白处 -> 无声
        sim.scene_pointer(PointerPhase::Press, Vec3::new(200.0, 15.0, 100.0), down);
        assert!(sim.sound().unwrap().tones.is_empty());
        assert_eq!(sim.held_key, None);
        assert_eq!(readout(&sim, "正在响的音"), "—");
        // 未 Release 旧键就直接 Press 另一个键：旧键松开，一次最多一个手动键
        let (o1, d1) = key_top_ray(c4);
        let (o2, d2) = key_top_ray(a4);
        sim.scene_pointer(PointerPhase::Press, o1, d1);
        sim.scene_pointer(PointerPhase::Press, o2, d2);
        let tones = sim.sound().unwrap().tones;
        assert_eq!(tones.len(), 1);
        assert!((tones[0].frequency - 440.0).abs() < 1e-9);
        assert_eq!(sim.held_key, Some(a4));
        assert!(sim.key_released_at[c4].is_some());
        pointer_release(&mut sim);
        assert!(sim.sound().unwrap().tones.is_empty());
        // 非有限 / 零方向射线不 panic、不误触
        sim.scene_pointer(PointerPhase::Press, Vec3::new(f32::NAN, 0.0, 100.0), down);
        sim.scene_pointer(PointerPhase::Press, key_top_ray(c4).0, Vec3::ZERO);
        assert!(sim.sound().unwrap().tones.is_empty());
        assert_eq!(sim.held_key, None);
        // Release 幂等
        pointer_release(&mut sim);
        pointer_release(&mut sim);
        assert!(sim.sound().unwrap().tones.is_empty());
    }

    #[test]
    fn black_key_wins_over_white_overlap() {
        let boxes = key_boxes();
        let cs4 = key_index_for_midi(61);
        let c4 = key_index_for_midi(60);
        let d4 = key_index_for_midi(62);
        let blk = boxes[cs4];
        let white_c = boxes[c4];
        let white_d = boxes[d4];
        // 黑键与相邻白键在 x/y 投影上确实重叠
        assert!(blk.x0 < white_c.x1 && blk.x1 > white_c.x0);
        assert!(blk.x0 < white_d.x1 && blk.x1 > white_d.x0);
        assert!(blk.y0 >= white_c.y0 && blk.y1 <= white_c.y1);
        // 取落在黑键盒体里、同时落在白键盒体里的点：黑键更高，应命中黑键
        let x = (blk.x0 + blk.x1) / 2.0;
        let y = (blk.y0 + blk.y1) / 2.0;
        assert!(
            (x > white_c.x0 && x < white_c.x1) || (x > white_d.x0 && x < white_d.x1),
            "测试点应同时落在白键范围内"
        );
        let origin = Vec3::new(x, y, 100.0);
        let down = Vec3::new(0.0, 0.0, -1.0);
        assert_eq!(pick_key(origin, down), Some(cs4));
        let mut sim = PianoWaveSim::new();
        sim.scene_pointer(PointerPhase::Press, origin, down);
        assert_eq!(sim.held_key, Some(cs4));
        assert_eq!(readout(&sim, "正在响的音"), "C#4");
        assert_eq!(scene_lit_keys(&sim), vec![cs4]);
        pointer_release(&mut sim);
        // 同一 x 但在黑键前端之前（y < BLACK_Y0）命中下方白键
        let front = Vec3::new(x, 5.0, 100.0);
        let expected_white = if x < white_c.x1 { c4 } else { d4 };
        assert_eq!(pick_key(front, down), Some(expected_white));
        // 斜射线（从默认相机方向看向黑键顶面中心）也应命中黑键
        let top_center = Vec3::new(x, y, blk.z1);
        let eye = Vec3::new(0.0, -117.0, 173.0);
        let dir = (top_center - eye).normalized_or(down);
        assert_eq!(pick_key(eye, dir), Some(cs4));
        // 白键中心远离黑键处仍命中白键
        let c_center = (white_c.x0 + white_c.x1) / 2.0;
        assert_eq!(pick_key(Vec3::new(c_center, 5.0, 100.0), down), Some(c4));
    }

    #[test]
    fn keyboard_layout_fits_default_view_and_labels() {
        let sim = PianoWaveSim::new();
        let preset = sim.initial_view().expect("initial view");
        assert_eq!(
            preset,
            CameraPreset {
                yaw: 0.0,
                pitch: 0.85,
                distance: 230.0,
                target: Vec3::new(0.0, 15.0, 0.0),
            }
        );
        let (w, h) = (800.0_f32, 600.0_f32);
        let boxes = key_boxes();
        let mut min_x = f32::INFINITY;
        let mut max_x = f32::NEG_INFINITY;
        let mut min_y = f32::INFINITY;
        let mut max_y = f32::NEG_INFINITY;
        for b in &boxes {
            for x in [b.x0, b.x1] {
                for y in [b.y0, b.y1] {
                    for z in [b.z0, b.z1] {
                        let (sx, sy) = project_with_preset(preset, Vec3::new(x, y, z), w, h)
                            .expect("按键角点应可投影");
                        assert!(sx > 20.0 && sx < w - 20.0, "x={sx} 超出视口留白");
                        assert!(sy > 20.0 && sy < h - 20.0, "y={sy} 超出视口留白");
                        min_x = min_x.min(sx);
                        max_x = max_x.max(sx);
                        min_y = min_y.min(sy);
                        max_y = max_y.max(sy);
                    }
                }
            }
        }
        // 像素/尺寸合理：键盘横跨视口约一半，高度适合扁平键盘，居中
        let pw = max_x - min_x;
        let ph = max_y - min_y;
        assert!((320.0..=560.0).contains(&pw), "键盘屏幕宽 {pw}px 不合理");
        assert!((50.0..=180.0).contains(&ph), "键盘屏幕高 {ph}px 不合理");
        assert!(
            ((min_x + max_x) / 2.0 - w / 2.0).abs() < 15.0,
            "键盘应水平居中"
        );
        // 场景：全部是平面凸多边形，面数/线宽合理
        let out = sim.output();
        let scene = &out.scene;
        assert_eq!(scene.polygons.len(), 21 * 7 + 15 * 4);
        assert_eq!(scene.labels.len(), 21);
        for p in &scene.polygons {
            assert_planar_convex(p);
            assert_eq!(p.corners.len(), 4);
            assert!(
                p.color == COLOR_KEY_WHITE
                    || p.color == COLOR_KEY_BLACK
                    || p.color == COLOR_KEY_ACTIVE
            );
        }
        // 标签 C3/C4/C5 存在，位于各自白键前端、键面略上方
        for &(midi, text) in &[(48u8, "C3"), (60, "C4"), (72, "C5")] {
            let key = key_index_for_midi(midi);
            let label = scene
                .labels
                .iter()
                .find(|l| l.text == text)
                .unwrap_or_else(|| panic!("缺标签 {text}"));
            let b = boxes[key];
            assert!(
                label.at.x > b.x0 && label.at.x < b.x1,
                "{text} 应在本键上方"
            );
            assert!(label.at.y <= 8.0, "{text} 应在键前端：y={}", label.at.y);
            assert!((label.at.z - (WHITE_TOP + LABEL_LIFT)).abs() < 1e-4);
            assert!((label.size - 11.0).abs() < 1e-4);
            let (sx, sy) = project_with_preset(preset, label.at, w, h).expect("标签应可投影");
            assert!(sx > 0.0 && sx < w && sy > 0.0 && sy < h);
        }
        let c3 = project_with_preset(
            preset,
            scene.labels.iter().find(|l| l.text == "C3").unwrap().at,
            w,
            h,
        )
        .unwrap();
        let c5 = project_with_preset(
            preset,
            scene.labels.iter().find(|l| l.text == "C5").unwrap().at,
            w,
            h,
        )
        .unwrap();
        assert!(c3.0 < c5.0, "C3 应在 C5 左边");
        // 描边细线：宽度 0.08–0.12（不是旧的 0.35）
        assert!(!scene.lines.is_empty());
        for l in &scene.lines {
            assert!(
                (0.08..=0.12).contains(&l.width),
                "线宽 {} 不在 0.08–0.12",
                l.width
            );
            assert_eq!(l.color, COLOR_KEY_EDGE);
            assert!(l.from.is_finite() && l.to.is_finite());
        }
        // 标签数量：21 个白键各一个（C 键用 C3/C4/C5，其余用字母）
        let texts: Vec<&str> = scene.labels.iter().map(|l| l.text).collect();
        assert_eq!(texts.len(), 21);
        assert_eq!(
            texts
                .iter()
                .filter(|&&t| t == "C3" || t == "C4" || t == "C5")
                .count(),
            3
        );
    }

    #[test]
    fn chord_readout_matches_six_triads_by_pitch_class() {
        let label = |midis: &[u8]| {
            let mut sim = PianoWaveSim::new();
            inject_tones(&mut sim, midis);
            readout(&sim, "和弦")
        };
        // 六个三和弦，任意八度/转位/重复八度都按音级集合识别
        assert_eq!(label(&[48, 52, 55]), "C 大三和弦 (C major)");
        assert_eq!(label(&[60, 64, 67]), "C 大三和弦 (C major)");
        assert_eq!(label(&[72, 76, 79]), "C 大三和弦 (C major)");
        assert_eq!(label(&[55, 64, 72]), "C 大三和弦 (C major)");
        assert_eq!(label(&[48, 60, 64, 67]), "C 大三和弦 (C major)");
        assert_eq!(label(&[50, 53, 57]), "D 小三和弦 (D minor)");
        assert_eq!(label(&[62, 65, 69]), "D 小三和弦 (D minor)");
        assert_eq!(label(&[52, 55, 59]), "E 小三和弦 (E minor)");
        assert_eq!(label(&[48, 53, 57]), "F 大三和弦 (F major)");
        assert_eq!(label(&[50, 55, 59]), "G 大三和弦 (G major)");
        assert_eq!(label(&[48, 52, 57]), "A 小三和弦 (A minor)");
        assert_eq!(label(&[60, 65, 69]), "F 大三和弦 (F major)");
        assert_eq!(label(&[50, 55, 59]), "G 大三和弦 (G major)");
        assert_eq!(label(&[60, 64, 69]), "A 小三和弦 (A minor)");
        // 不是恰好三和弦 -> 未识别
        assert_eq!(label(&[48, 52, 55, 59]), "未识别"); // C E G B
        assert_eq!(label(&[48, 52, 56]), "未识别"); // C E G#
        assert_eq!(label(&[60]), "未识别"); // 单音
        assert_eq!(label(&[48, 52]), "未识别"); // 两音
        assert_eq!(label(&[60, 62, 64]), "未识别"); // C D E
        // 没有声音 -> —
        let empty = PianoWaveSim::new();
        assert_eq!(readout(&empty, "和弦"), "—");
        // 手动按住单键 -> 未识别；松开 -> —
        let mut manual = PianoWaveSim::new();
        pointer_press(&mut manual, key_index_for_midi(60));
        assert_eq!(readout(&manual, "和弦"), "未识别");
        pointer_release(&mut manual);
        assert_eq!(readout(&manual, "和弦"), "—");
    }

    #[test]
    fn keyboard_lies_on_a_soft_ground_shadow() {
        let sim = PianoWaveSim::new();
        let scene = sim.output().scene;
        assert_eq!(scene.shadows.len(), 1);
        let shadow = scene.shadows[0];
        assert_eq!(shadow.center, Vec3::new(0.0, WHITE_LEN * 0.5, 0.0));
        assert!((shadow.radius_x - (KEYBOARD_WIDTH * 0.5 + 1.2)).abs() < 1e-4);
        assert!((shadow.radius_y - (WHITE_LEN * 0.5 + 1.2)).abs() < 1e-4);
        assert_eq!(shadow.alpha, 70);
    }
}
