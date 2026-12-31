//! DNA base pairing: A always joins T, C always joins G.
//!
//! A looping slow-motion demonstration of semi-conservative replication: the
//! double helix unzips into two original strands (the upper template and the
//! lower template), a wrong base tries the first slot and bounces off
//! ("合不上！"), then free bases fly in pairs — one to the upper template and
//! one to the lower template — A–T held by 2 hydrogen bonds, C–G held by 3 —
//! until both new strands are complete and each daughter ladder coils back
//! into a double helix. Each round ends with a freshly generated sequence so
//! the rule (not the letters) is what repeats. A side inset keeps the pairing
//! rule on screen, and the chart counts A/T/C/G so children can verify that
//! A = T and C = G in every finished molecule (Chargaff's rule).

use std::collections::VecDeque;

use sci_core::{
    ActionSpec, CameraPreset, Chart, InsetScene, Label, Line, ParamSet, ParamSpec, Readout, Rgba,
    Scene3D, Series, SimError, SimMetadata, SimOutput, SimRng, Simulation, Sphere, Subject, Vec3,
};

use super::replication::build_replication_inset;

pub(crate) const METADATA: SimMetadata = SimMetadata {
    id: "base_pairing",
    title: "DNA 碱基配对 (DNA Base Pairing)",
    subject: Subject::Biology,
    branch: "遗传与DNA (Genetics & DNA)",
    tags: &["DNA", "碱基配对 (base pairing)", "复制 (replication)"],
    summary: "看 DNA 复制 (replication) 时的配对：双螺旋 (double helix) 解开，原来上下两条链都当模板 (template strand)——错误的碱基 (base) 合不上被弹开，A 一定连 T、C 一定连 G，游离碱基分别配到两条模板链上，一条变两条。",
    hint: "动画自动循环：双螺旋 (double helix) 解开摊成梯子，露出上下两条原来的链 -> 一个错误的碱基 (base) 先来试、合不上被弹开 -> 正确的游离碱基 (free base) 一对对飞过来，分别配到两条原来的链上（A–T 有 2 条氢键 hydrogen bond，C–G 有 3 条）-> 两条新链配完后各自盘回双螺旋（一条变两条），再换一段新 DNA 重新演示。可用「碱基对数」滑块改变长度（12–48 对）；点「换一段 DNA」马上换序列，「重看一遍」再看一次。点「播放复制过程」可以在小窗里看完整的 DNA 半保留复制故事（双螺旋解开 -> 碱基逐个配对 -> 一条变两条 -> 染色体），再点一次停止。",
    note: "小知识：DNA 双螺旋 (double helix) 的两条链靠碱基 (base) 间的氢键 (hydrogen bond) 连在一起，配对规则 (pairing rule) 永远不变——A（腺嘌呤 adenine）一定和 T（胸腺嘧啶 thymine）配对，之间有 2 条氢键；C（胞嘧啶 cytosine）一定和 G（鸟嘌呤 guanine）配对，之间有 3 条氢键。所以只要知道一条链的顺序，就能写出另一条链；这也是 DNA 能精确复制 (replication) 的原因。数一数任何一段完整的双链 DNA：A 的个数一定等于 T，C 的个数一定等于 G（查加夫规则 Chargaff's rule）。复制时原来双螺旋的两条链分开、各自当模板 (template strand) 配出一条新链，所以两个新双螺旋各保留一条原来的链（半保留复制 semi-conservative replication）——细胞分裂 (cell division) 前正是这样复制 DNA 的。教学简化：只画骨架 (backbone) 和 4 种碱基字母，没有画出磷酸 (phosphate)/脱氧核糖 (deoxyribose) 细节、反向平行 (antiparallel) 方向和聚合酶 (polymerase)；配对速度做了大幅加速（真实复制每秒约 50–1000 个碱基），游离碱基 (free base) 与氢键形成过程做了示意。",
    canvas_hint: "Shift/右键拖拽旋转视角 · 滚轮缩放 · 双击复位",
};

const ACTION_NEW_SEQUENCE: &str = "new_sequence";
const ACTION_REPLAY: &str = "replay";
const ACTION_PLAY_REPLICATION: &str = "play_replication";

const ACTIONS: [ActionSpec; 3] = [
    ActionSpec {
        id: ACTION_NEW_SEQUENCE,
        label: "换一段 DNA",
        description: "重新随机生成一段新的碱基 (base) 序列，从头开始演示",
    },
    ActionSpec {
        id: ACTION_REPLAY,
        label: "重看一遍",
        description: "用同一段序列，从双螺旋 (double helix) 开始重新演示",
    },
    ActionSpec {
        id: ACTION_PLAY_REPLICATION,
        label: "播放复制过程 (replication)",
        description: "播放 DNA 复制（半保留复制）的过程：双螺旋解开 -> 碱基逐个配对 -> 一条变两条 -> 染色体；再点一次停止",
    },
];

const ACTIONS_PLAYING_REPLICATION: [ActionSpec; 3] = [
    ActionSpec {
        id: ACTION_NEW_SEQUENCE,
        label: "换一段 DNA",
        description: "重新随机生成一段新的碱基 (base) 序列，从头开始演示",
    },
    ActionSpec {
        id: ACTION_REPLAY,
        label: "重看一遍",
        description: "用同一段序列，从双螺旋 (double helix) 开始重新演示",
    },
    ActionSpec {
        id: ACTION_PLAY_REPLICATION,
        label: "停止复制 (stop)",
        description: "正在播放 DNA 复制（半保留复制）：再点一次停止，恢复配对规则小窗",
    },
];

const PARAM_PAIRS: &str = "pairs";
const MIN_PAIRS: usize = 12;
const MAX_PAIRS: usize = 48;
const DEFAULT_PAIRS: usize = 12;

// ---- 演示循环各阶段时长（秒） ----
/// 阶段 1：完整的双螺旋慢速旋转。
const T_HELIX: f64 = 2.4;
/// 阶段 2：解开摊平成梯子（前半），旧链滑走淡出（后半）。
const T_UNZIP: f64 = 2.6;
/// 阶段 3：一个错误的碱基来试第一个位置，合不上被弹开。
const T_WRONG: f64 = 2.4;
/// 阶段 4：每个碱基的配对窗口（飞行 + 停靠）。
const T_SLOT: f64 = 0.85;
/// 阶段 4 中碱基飞向自己位置的时间。
const FLY_SECONDS: f64 = 0.55;
/// 阶段 5：配完的梯子盘回双螺旋。
const T_COIL: f64 = 3.2;

/// 平坦梯子状态：上/下两条骨架行、碱基球位置、游离碱基等待行。
pub(crate) const SPACING: f32 = 3.6;
/// 两条骨架链之间的距离（2 倍宽）：上链 +5.4、下链 -5.4。
pub(crate) const ROW_Z: f32 = 5.4;
/// 碱基球留在中间、离骨架链更远（球面到骨架球面留出约 2.5 的空隙）。
pub(crate) const BASE_INNER_Z: f32 = 1.32;
pub(crate) const BASE_RADIUS: f32 = 0.95;
pub(crate) const BACKBONE_RADIUS: f32 = 0.42;
/// 双螺旋状态：螺旋半径与每个碱基转过的角度（5 对碱基转一圈，看得清）。
/// 螺旋半径 2 倍宽（5.2），碱基球仍在中心附近（1.35），离骨架更远。
pub(crate) const HELIX_RADIUS: f32 = 5.2;
pub(crate) const HELIX_BASE_RADIUS: f32 = 1.35;
pub(crate) const TWIST: f32 = std::f32::consts::TAU / 5.0;
const SPIN_RATE: f32 = 0.45;
/// 原来下面那条链滑到第二条子代双链模板行的距离。
pub(crate) const OLD_SLIDE: f32 = 3.4;
/// 两条子代双链中心之间的距离：上面的子代（老链(1) + 新链(1)）中心在 z=0，
/// 下面的子代（老链(2) + 新链(2)）中心在 z = -DAUGHTER_SPACING。
/// 这样老链(2)的模板行（-ROW_Z - OLD_SLIDE）正好是滑下去后的位置。
const DAUGHTER_SPACING: f32 = 2.0 * ROW_Z + OLD_SLIDE;
/// 游离碱基池的两行：上面一行等着配到上面的模板（新链(1)），下面一行配到下面的模板（新链(2)）。
const POOL_Z_TOP: f32 = -24.2;
const POOL_Z_BOTTOM: f32 = -26.4;

pub(crate) const COLOR_BACKBONE: Rgba = Rgba::rgb(100, 116, 139);
pub(crate) const COLOR_HBOND: Rgba = Rgba::rgb(241, 245, 249);
pub(crate) const COLOR_LETTER: Rgba = Rgba::rgb(15, 23, 42);
const COLOR_NAME: Rgba = Rgba::with_alpha(148, 163, 184, 235);
const COLOR_WARN: Rgba = Rgba::rgb(239, 68, 68);
const COLOR_PAIR_TEXT: Rgba = Rgba::rgb(250, 100, 40);
const HISTORY_SAMPLE_DT: f64 = 0.1;
const HISTORY_MAX_POINTS: usize = 600;

fn ease(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn ease32(x: f32) -> f32 {
    ease(x as f64) as f32
}

fn lerp(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    a + (b - a) * t
}

fn scaled_alpha(color: Rgba, k: f32) -> Rgba {
    Rgba::with_alpha(
        color.r,
        color.g,
        color.b,
        (color.a as f32 * k.clamp(0.0, 1.0)) as u8,
    )
}

/// One of the four DNA bases.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Base {
    A,
    T,
    C,
    G,
}

impl Base {
    /// The only partner this base can pair with: A↔T, C↔G.
    fn complement(self) -> Self {
        match self {
            Base::A => Base::T,
            Base::T => Base::A,
            Base::C => Base::G,
            Base::G => Base::C,
        }
    }

    fn letter(self) -> &'static str {
        match self {
            Base::A => "A",
            Base::T => "T",
            Base::C => "C",
            Base::G => "G",
        }
    }

    fn color(self) -> Rgba {
        match self {
            Base::A => Rgba::rgb(248, 113, 113),
            Base::T => Rgba::rgb(250, 204, 21),
            Base::C => Rgba::rgb(96, 165, 250),
            Base::G => Rgba::rgb(74, 222, 128),
        }
    }

    /// Number of hydrogen bonds holding the pair together: A–T has 2, C–G has 3.
    fn hydrogen_bonds(self) -> usize {
        match self {
            Base::A | Base::T => 2,
            Base::C | Base::G => 3,
        }
    }

    /// A base that does NOT fit this slot (used for the failed attempt).
    fn wrong_partner(self) -> Self {
        match self {
            Base::A => Base::C,
            Base::T => Base::G,
            Base::C => Base::A,
            Base::G => Base::T,
        }
    }

    fn pair_text(self, partner: Self) -> &'static str {
        match (self, partner) {
            (Base::A, Base::T) => "A–T",
            (Base::T, Base::A) => "T–A",
            (Base::C, Base::G) => "C–G",
            (Base::G, Base::C) => "G–C",
            _ => "?–?",
        }
    }

    fn index(self) -> usize {
        match self {
            Base::A => 0,
            Base::T => 1,
            Base::C => 2,
            Base::G => 3,
        }
    }

    fn from_unit(u: f64) -> Self {
        if u < 0.25 {
            Base::A
        } else if u < 0.5 {
            Base::T
        } else if u < 0.75 {
            Base::C
        } else {
            Base::G
        }
    }
}

/// 碱基字母 -> 颜色（其它模拟复用同一套配色）。
pub(crate) fn base_color(letter: &str) -> Rgba {
    match letter {
        "A" => Base::A.color(),
        "T" => Base::T.color(),
        "C" => Base::C.color(),
        "G" => Base::G.color(),
        _ => Base::A.color(),
    }
}

/// 碱基字母 -> 氢键数量（A–T 2 条、C–G 3 条）。
pub(crate) fn bond_count(letter: &str) -> usize {
    match letter {
        "A" | "T" => Base::A.hydrogen_bonds(),
        "C" | "G" => Base::C.hydrogen_bonds(),
        _ => Base::A.hydrogen_bonds(),
    }
}

/// 碱基字母 -> 互补碱基（A↔T、C↔G）。
pub(crate) fn complement_letter(letter: &str) -> &'static str {
    match letter {
        "A" => Base::A.complement().letter(),
        "T" => Base::T.complement().letter(),
        "C" => Base::C.complement().letter(),
        "G" => Base::G.complement().letter(),
        _ => Base::A.complement().letter(),
    }
}

/// 碱基球（可带字母）——其它模拟画碱基时复用。
pub(crate) fn push_base(
    scene: &mut Scene3D,
    pos: Vec3,
    letter: &'static str,
    color: Rgba,
    with_letter: bool,
    letter_size: f32,
) {
    scene.spheres.push(Sphere {
        center: pos,
        radius: BASE_RADIUS,
        color,
    });
    if with_letter {
        scene.labels.push(Label {
            at: pos,
            text: letter,
            color: COLOR_LETTER,
            size: letter_size,
        });
    }
}

/// 碱基对之间的氢键虚线——其它模拟画配对时复用。
pub(crate) fn draw_hydrogen_bonds(scene: &mut Scene3D, a: Vec3, b: Vec3, bonds: usize, alpha: f32) {
    if alpha <= 0.02 {
        return;
    }
    let dir = (b - a).normalized_or(Vec3::new(0.0, 0.0, -1.0));
    let perp = dir
        .cross(Vec3::new(1.0, 0.0, 0.0))
        .normalized_or(Vec3::new(1.0, 0.0, 0.0));
    let color = scaled_alpha(COLOR_HBOND, alpha);
    let from = a + dir * (BASE_RADIUS * 0.82);
    let to = b - dir * (BASE_RADIUS * 0.82);
    let offsets = [0.16, -0.16, 0.0];
    for &off in &offsets[..bonds.min(3)] {
        let shift = perp * off;
        scene.lines.push(Line {
            from: from + shift,
            to: to + shift,
            color,
            width: 0.14,
            dashed: true,
        });
    }
}

/// DNA base pairing simulation.
pub struct BasePairSim {
    params: ParamSet,
    rng: SimRng,
    time: f64,
    cycle_time: f64,
    replication_playing: bool,
    replication_time: f64,
    spin: f32,
    pairs: usize,
    template: Vec<Base>,
    sample_timer: f64,
    history_a: VecDeque<[f64; 2]>,
    history_t: VecDeque<[f64; 2]>,
    history_c: VecDeque<[f64; 2]>,
    history_g: VecDeque<[f64; 2]>,
}

impl Default for BasePairSim {
    fn default() -> Self {
        Self::new()
    }
}

impl BasePairSim {
    /// Creates the simulation at the start of the helix stage.
    pub fn new() -> Self {
        let mut sim = Self {
            params: ParamSet::new(vec![ParamSpec {
                id: PARAM_PAIRS,
                label: "碱基对数 (base pairs)",
                description: "这段 DNA 有多少对碱基 (base pairs)（12–48 对）",
                min: MIN_PAIRS as f64,
                max: MAX_PAIRS as f64,
                default: DEFAULT_PAIRS as f64,
                step: 1.0,
                unit: "对",
            }])
            .unwrap_or_default(),
            rng: SimRng::from_seed(0),
            time: 0.0,
            cycle_time: 0.0,
            replication_playing: false,
            replication_time: 0.0,
            spin: 0.0,
            pairs: DEFAULT_PAIRS,
            template: Vec::new(),
            sample_timer: 0.0,
            history_a: VecDeque::new(),
            history_t: VecDeque::new(),
            history_c: VecDeque::new(),
            history_g: VecDeque::new(),
        };
        sim.reset(0);
        sim
    }

    // ---- 阶段划分 ----

    /// End time of stages 1..4 within the current cycle; stage 5 ends at `cycle_len`.
    fn stage_bounds(&self) -> [f64; 4] {
        let b1 = T_HELIX;
        let b2 = b1 + T_UNZIP;
        let b3 = b2 + T_WRONG;
        let b4 = b3 + self.pairs as f64 * T_SLOT;
        [b1, b2, b3, b4]
    }

    fn cycle_len(&self) -> f64 {
        self.stage_bounds()[3] + T_COIL
    }

    /// 0 = fully coiled double helix, 1 = fully open flat ladder.
    fn flatness(&self) -> f64 {
        let [b1, b2, _, b4] = self.stage_bounds();
        let t = self.cycle_time;
        if t < b1 {
            0.0
        } else if t < b2 {
            ease((t - b1) / (T_UNZIP * 0.5))
        } else if t < b4 {
            1.0
        } else {
            1.0 - ease((t - b4) / 2.0)
        }
    }

    /// 原来两条链之间氢键的淡出进度（解链后半段从 1 淡到 0）。
    ///
    /// 注意：原来下面那条链本身不再淡出——它滑到第二条子代双链的模板行继续当模板。
    fn old_chain_alpha(&self) -> f32 {
        let [b1, b2, ..] = self.stage_bounds();
        let t = self.cycle_time;
        if t >= b2 {
            return 0.0;
        }
        let fade_start = b1 + T_UNZIP * 0.5;
        if t < fade_start {
            1.0
        } else {
            (1.0 - (t - fade_start) / (T_UNZIP * 0.5)).clamp(0.0, 1.0) as f32
        }
    }

    /// Downward offset of the old partner strand while it slides away.
    fn old_chain_slide(&self) -> f64 {
        let [b1, b2, ..] = self.stage_bounds();
        let fade_start = b1 + T_UNZIP * 0.5;
        let t = self.cycle_time;
        if t < fade_start || t >= b2 {
            return 0.0;
        }
        ease((t - fade_start) / (T_UNZIP * 0.5)) * OLD_SLIDE as f64
    }

    /// 原来下面那条链的位置：先随原来的双螺旋解开摊平，解链后半段滑到
    /// 第二条子代双链的模板行（z = -ROW_Z - OLD_SLIDE），配对完成后和它
    /// 自己的新链（新链(2)）一起盘回双螺旋。
    fn second_old_strand_geometry(&self, i: usize) -> (Vec3, Vec3) {
        let [_, b2, ..] = self.stage_bounds();
        if self.cycle_time < b2 {
            let (bb, base) = self.strand_geometry(i, false);
            let shift = Vec3::new(0.0, 0.0, -self.old_chain_slide() as f32);
            (bb + shift, base + shift)
        } else {
            self.daughter_strand_geometry(1, i, true)
        }
    }

    /// How many slots of the new strand have already received their base.
    fn new_seated(&self) -> usize {
        let [.., b3, b4] = self.stage_bounds();
        let t = self.cycle_time;
        if t < b3 {
            return 0;
        }
        if t >= b4 {
            return self.pairs;
        }
        let t4 = t - b3;
        if t4 < FLY_SECONDS {
            0
        } else {
            (((t4 - FLY_SECONDS) / T_SLOT).floor() as usize + 1).min(self.pairs)
        }
    }

    /// The free bases currently flying toward their slot: `(slot index, 新链(1)位置, 新链(2)位置)`.
    ///
    /// 每个位置同时飞来一对游离碱基：一个配到上面的模板链（新链(1)），
    /// 一个配到下面的模板链（新链(2)）。
    fn flying_bases(&self) -> Option<(usize, Vec3, Vec3)> {
        let [.., b3, b4] = self.stage_bounds();
        let t = self.cycle_time;
        if t < b3 || t >= b4 {
            return None;
        }
        let seated = self.new_seated();
        if seated >= self.pairs {
            return None;
        }
        let tau = (t - b3) - seated as f64 * T_SLOT;
        if tau < 0.0 || tau >= FLY_SECONDS {
            return None;
        }
        let k = ease(tau / FLY_SECONDS) as f32;
        let target_top = self.daughter_strand_geometry(0, seated, false).1;
        let target_bottom = self.daughter_strand_geometry(1, seated, false).1;
        let start_top = self.pool_position(0, seated);
        let start_bottom = self.pool_position(1, seated);
        Some((
            seated,
            lerp(start_top, target_top, k),
            lerp(start_bottom, target_bottom, k),
        ))
    }

    /// Opacity of the free-base pool (fades in at the end of stage 2, stays on).
    fn pool_alpha(&self) -> f32 {
        let b2 = self.stage_bounds()[1];
        let fade_start = b2 - 0.4;
        if self.cycle_time < fade_start {
            0.0
        } else {
            ((self.cycle_time - fade_start) / 0.4).clamp(0.0, 1.0) as f32
        }
    }

    /// Fade-in speed of the hydrogen bonds right after slot `k` snaps.
    fn pair_dash_alpha(&self, k: usize) -> f32 {
        let [.., b3, b4] = self.stage_bounds();
        if self.cycle_time >= b4 {
            return 1.0;
        }
        let since = (self.cycle_time - b3) - (k as f64 * T_SLOT + FLY_SECONDS);
        (since / 0.2).clamp(0.0, 1.0) as f32
    }

    // ---- 几何 ----

    fn slot_x(&self, i: usize) -> f32 {
        (i as f32 - (self.pairs as f32 - 1.0) * 0.5) * SPACING
    }

    /// `(backbone sphere, base sphere)` of one strand at slot `i`, blended
    /// between the coiled double helix and the flat open ladder.
    fn daughter_strand_geometry(&self, daughter: usize, i: usize, top: bool) -> (Vec3, Vec3) {
        let x = self.slot_x(i);
        let offset = if top { 0.0 } else { std::f32::consts::PI };
        let phase = i as f32 * TWIST + self.spin + offset;
        let sign_z: f32 = if top { 1.0 } else { -1.0 };
        let w = self.flatness() as f32;
        let center_z = -(daughter as f32) * DAUGHTER_SPACING;
        let backbone = lerp(
            Vec3::new(
                x,
                HELIX_RADIUS * phase.sin(),
                center_z + HELIX_RADIUS * phase.cos(),
            ),
            Vec3::new(x, 0.0, center_z + sign_z * ROW_Z),
            w,
        );
        let base = lerp(
            Vec3::new(
                x,
                HELIX_BASE_RADIUS * phase.sin(),
                center_z + HELIX_BASE_RADIUS * phase.cos(),
            ),
            Vec3::new(x, 0.0, center_z + sign_z * BASE_INNER_Z),
            w,
        );
        (backbone, base)
    }

    /// 上面那条子代双链（老链(1) + 新链(1)）的链位置，几何中心在 z=0。
    fn strand_geometry(&self, i: usize, top: bool) -> (Vec3, Vec3) {
        self.daughter_strand_geometry(0, i, top)
    }

    /// Idle bobbing position of the free base waiting for slot `i`.
    /// `stream = 0` 等着配到上面的模板链，`stream = 1` 等着配到下面的模板链。
    fn pool_position(&self, stream: usize, i: usize) -> Vec3 {
        let t = self.time as f32;
        let x = self.slot_x(i) + 0.22 * (t * 1.7 + i as f32 * 1.3 + stream as f32 * 0.6).sin();
        let base_z = if stream == 0 {
            POOL_Z_TOP
        } else {
            POOL_Z_BOTTOM
        };
        let z = base_z + 0.16 * (t * 2.3 + i as f32 * 0.9 + stream as f32 * 0.5).sin();
        Vec3::new(x, 0.0, z)
    }

    // ---- 状态与统计 ----

    fn roll_sequence(&mut self) {
        self.template = (0..self.pairs)
            .map(|_| Base::from_unit(self.rng.unit()))
            .collect();
    }

    /// Counts of A/T/C/G in everything currently visible: the two original
    /// strands (template + its complement) plus the seated part of both new strands.
    fn visible_counts(&self) -> [usize; 4] {
        let mut counts = [0usize; 4];
        for base in &self.template {
            // 原来的上面那条链 + 原来的下面那条链（永远是互补的一对）。
            counts[base.index()] += 1;
            counts[base.complement().index()] += 1;
        }
        for base in self.template.iter().take(self.new_seated()) {
            // 新链(1)（配到上面的模板）= 互补；新链(2)（配到下面的模板）= 模板本身。
            counts[base.complement().index()] += 1;
            counts[base.index()] += 1;
        }
        counts
    }

    fn push_sample(&mut self) {
        let counts = self.visible_counts();
        for (history, value) in [
            (&mut self.history_a, counts[0]),
            (&mut self.history_t, counts[1]),
            (&mut self.history_c, counts[2]),
            (&mut self.history_g, counts[3]),
        ] {
            history.push_back([self.time, value as f64]);
            while history.len() > HISTORY_MAX_POINTS {
                history.pop_front();
            }
        }
    }

    fn record_history(&mut self, dt: f64) {
        self.sample_timer += dt;
        while self.sample_timer >= HISTORY_SAMPLE_DT {
            self.sample_timer -= HISTORY_SAMPLE_DT;
            self.push_sample();
        }
    }

    fn clear_histories(&mut self) {
        self.history_a.clear();
        self.history_t.clear();
        self.history_c.clear();
        self.history_g.clear();
        self.push_sample();
    }

    fn sync_pairs(&mut self) {
        let want = self
            .params
            .get(PARAM_PAIRS)
            .map(f64::round)
            .unwrap_or(DEFAULT_PAIRS as f64);
        let want = (want as usize).clamp(MIN_PAIRS, MAX_PAIRS);
        if want != self.pairs {
            self.pairs = want;
            self.roll_sequence();
            self.cycle_time = 0.0;
            self.clear_histories();
        }
    }

    // ---- 绘制 ----

    /// 碱基字母的字号：对数越多字号越小，挤得下 48 对。
    fn letter_size(&self) -> f32 {
        (14.0 * 16.0 / self.pairs as f32).clamp(7.0, 14.0)
    }

    fn push_backbone_link(scene: &mut Scene3D, prev: Vec3, next: Vec3, color: Rgba) {
        scene.lines.push(Line {
            from: prev,
            to: next,
            color,
            width: 0.3,
            dashed: false,
        });
    }

    /// 画一条链：骨架球、相邻骨架连杆、骨架->碱基的短杆、带字母的碱基球。
    fn push_strand(
        scene: &mut Scene3D,
        pts: &[(Vec3, Vec3)],
        count: usize,
        ls: f32,
        base_at: impl Fn(usize) -> Base,
    ) {
        for i in 0..count {
            let (bb, base) = pts[i];
            if i > 0 {
                Self::push_backbone_link(scene, pts[i - 1].0, bb, COLOR_BACKBONE);
            }
            scene.spheres.push(Sphere {
                center: bb,
                radius: BACKBONE_RADIUS,
                color: COLOR_BACKBONE,
            });
            scene.lines.push(Line {
                from: bb,
                to: base,
                color: COLOR_BACKBONE,
                width: 0.22,
                dashed: false,
            });
            let b = base_at(i);
            push_base(scene, base, b.letter(), b.color(), true, ls);
        }
    }

    fn emit_dna(&self, scene: &mut Scene3D) {
        let n = self.pairs;
        let old_alpha = self.old_chain_alpha();
        let seated = self.new_seated();
        let pool_alpha = self.pool_alpha();
        let ls = self.letter_size();

        let mut top: Vec<(Vec3, Vec3)> = Vec::with_capacity(n);
        let mut second: Vec<(Vec3, Vec3)> = Vec::with_capacity(n);
        let mut new_top: Vec<(Vec3, Vec3)> = Vec::with_capacity(n);
        let mut new_bottom: Vec<(Vec3, Vec3)> = Vec::with_capacity(n);
        for i in 0..n {
            // 原来上面那条链（永远是上面子代双链的模板）。
            top.push(self.strand_geometry(i, true));
            // 原来下面那条链（滑下去做下面子代双链的模板）。
            second.push(self.second_old_strand_geometry(i));
            // 新链(1)：配到上面的模板链；新链(2)：配到下面的模板链。
            new_top.push(self.daughter_strand_geometry(0, i, false));
            new_bottom.push(self.daughter_strand_geometry(1, i, false));
        }

        // 1) 原来上面的链：完整可见（未解开时是双螺旋的上链）。
        Self::push_strand(scene, &top, n, ls, |i| self.template[i]);
        // 2) 原来下面的链：不再淡出，滑到下面子代双链的模板行继续当模板。
        Self::push_strand(scene, &second, n, ls, |i| self.template[i].complement());

        // 3) 氢键虚线：未解开时连原来的两条链（解链后半段淡出），
        //    配上之后每条模板链和自己那条新链之间各画一份。
        if old_alpha > 0.02 {
            for i in 0..n {
                draw_hydrogen_bonds(
                    scene,
                    top[i].1,
                    second[i].1,
                    self.template[i].hydrogen_bonds(),
                    old_alpha,
                );
            }
        } else if seated > 0 {
            for i in 0..seated {
                let alpha = self.pair_dash_alpha(i);
                let bonds = self.template[i].hydrogen_bonds();
                draw_hydrogen_bonds(scene, top[i].1, new_top[i].1, bonds, alpha);
                draw_hydrogen_bonds(scene, second[i].1, new_bottom[i].1, bonds, alpha);
            }
        }

        // 4) 两条新链：已经配上的碱基（两条同时逐位生长）。
        let flying = self.flying_bases();
        let seated_only = flying.map_or(seated, |(i, _, _)| i);
        Self::push_strand(scene, &new_top, seated_only, ls, |i| {
            self.template[i].complement()
        });
        Self::push_strand(scene, &new_bottom, seated_only, ls, |i| self.template[i]);

        // 5) 正在飞向自己位置的一对游离碱基。
        if let Some((_, pos_top, pos_bottom)) = flying {
            let slot = seated_only;
            let partner = self.template[slot].complement();
            push_base(scene, pos_top, partner.letter(), partner.color(), true, ls);
            let own = self.template[slot];
            push_base(scene, pos_bottom, own.letter(), own.color(), true, ls);
        }

        // 6) 游离碱基原料池（底部两行：上面一行配到上面的模板，下面一行配到下面的模板）。
        if pool_alpha > 0.02 {
            for stream in 0..2 {
                for i in seated_only..n {
                    let pos = self.pool_position(stream, i);
                    let base = if stream == 0 {
                        self.template[i].complement()
                    } else {
                        self.template[i]
                    };
                    push_base(
                        scene,
                        pos,
                        base.letter(),
                        scaled_alpha(base.color(), pool_alpha),
                        pool_alpha > 0.55,
                        ls,
                    );
                }
            }
        }

        // 7) 错误碱基的尝试（阶段 3）：飞向上面那条模板链的 0 号位 -> 抖动弹开 -> 飞回去。
        let bounds = self.stage_bounds();
        let (b2, b3) = (bounds[1], bounds[2]);
        if self.cycle_time >= b2 && self.cycle_time < b3 {
            let t3 = self.cycle_time - b2;
            let first = self.template[0];
            let wrong = first.wrong_partner();
            let start = Vec3::new(self.slot_x(0) + 2.4, 0.0, POOL_Z_TOP);
            let target = new_top[0].1;
            let pos = if t3 < 1.0 {
                lerp(start, target, ease32(t3 as f32))
            } else if t3 < 1.7 {
                target + Vec3::new(0.28 * (t3 as f32 * 35.0).sin(), 0.0, 0.0)
            } else {
                lerp(target, start, ease32((t3 - 1.7) as f32 / 0.7))
            };
            push_base(scene, pos, wrong.letter(), wrong.color(), true, ls);
            if t3 > 1.0 && t3 < 2.1 {
                scene.labels.push(Label {
                    at: target + Vec3::new(0.0, 0.0, 2.0),
                    text: "合不上！",
                    color: COLOR_WARN,
                    size: 14.0,
                });
            }
        }

        // 8) 刚配上的一对，旁边标出规则（如 "A–T"）。
        if self.cycle_time >= b3 && seated > 0 {
            let k = seated - 1;
            let since = (self.cycle_time - b3) - (k as f64 * T_SLOT + FLY_SECONDS);
            if (0.0..=(T_SLOT - FLY_SECONDS)).contains(&since) {
                let pos = Vec3::new(self.slot_x(k) + 2.1, 0.0, 0.0);
                scene.labels.push(Label {
                    at: pos,
                    text: self.template[k].pair_text(self.template[k].complement()),
                    color: COLOR_PAIR_TEXT,
                    size: 15.0,
                });
            }
        }

        // 9) 名称标签。
        if self.flatness() > 0.55 {
            scene.labels.push(Label {
                at: Vec3::new(0.0, 0.0, ROW_Z + 2.3),
                text: "模板链(1) (old strand)（原来上面那条）",
                color: COLOR_NAME,
                size: 11.0,
            });
            scene.labels.push(Label {
                at: Vec3::new(0.0, 0.0, -ROW_Z - 1.7),
                text: "模板链(2) (old strand)（原来下面那条）",
                color: COLOR_NAME,
                size: 11.0,
            });
            scene.labels.push(Label {
                at: Vec3::new(0.0, 0.0, -DAUGHTER_SPACING - ROW_Z - 2.4),
                text: "新链 (new strand)（每条模板链各配一条）",
                color: COLOR_NAME,
                size: 11.0,
            });
        }
        if pool_alpha > 0.6 && seated_only < n {
            scene.labels.push(Label {
                at: Vec3::new(0.0, 0.0, POOL_Z_BOTTOM - 1.8),
                text: "游离的碱基 (free base)（细胞里的原料）",
                color: COLOR_NAME,
                size: 11.0,
            });
        }
    }

    /// 小窗：配对规则永远在屏幕角落里演示——A–T、C–G 反复“咔哒”合上、分开。
    fn emit_inset(&self) -> InsetScene {
        let mut scene = Scene3D::default();
        let pulse = ease32((1.0 - (self.time as f32 * 1.3).cos()) * 0.5);
        let sep = 4.4 - 2.5 * pulse;
        let dash_alpha = ((3.4 - sep) / 1.2).clamp(0.0, 1.0);
        for (x, top, bonds) in [(-2.7, Base::A, 2usize), (2.7, Base::C, 3usize)] {
            let top_c = Vec3::new(x, 0.0, sep * 0.5 + 0.55);
            let bot_c = Vec3::new(x, 0.0, -(sep * 0.5 + 0.55));
            let bottom = top.complement();
            push_base(&mut scene, top_c, top.letter(), top.color(), true, 14.0);
            push_base(
                &mut scene,
                bot_c,
                bottom.letter(),
                bottom.color(),
                true,
                14.0,
            );
            draw_hydrogen_bonds(&mut scene, top_c, bot_c, bonds, dash_alpha);
            scene.labels.push(Label {
                at: Vec3::new(x + 1.9, 0.0, 0.0),
                text: if bonds == 2 {
                    "2 条氢键 (hydrogen bond)"
                } else {
                    "3 条氢键 (hydrogen bond)"
                },
                color: COLOR_NAME,
                size: 10.0,
            });
        }
        InsetScene {
            title: "配对规则 (pairing rule)".to_owned(),
            caption: "A 一定连 T · C 一定连 G".to_owned(),
            scene,
        }
    }

    fn emit_chart(&self) -> Chart {
        let series = [
            ("A", Base::A.color(), &self.history_a),
            ("T", Base::T.color(), &self.history_t),
            ("C", Base::C.color(), &self.history_c),
            ("G", Base::G.color(), &self.history_g),
        ];
        Chart {
            title: "碱基数量：配对完成后 A=T、C=G (base counts)".to_owned(),
            x_label: "时间 (s)".to_owned(),
            y_label: "个数".to_owned(),
            series: series
                .into_iter()
                .map(|(name, color, history)| Series {
                    name: name.to_owned(),
                    color,
                    points: history.iter().map(|p| [p[0], p[1]]).collect(),
                    dashed: false,
                })
                .collect(),
            reference_lines: Vec::new(),
            y_range: None,
        }
    }

    fn stage_label(&self) -> String {
        let [b1, b2, b3, b4] = self.stage_bounds();
        let t = self.cycle_time;
        if t < b1 {
            "双螺旋 (double helix)：两条链靠 A–T、C–G 手拉手连在一起".to_owned()
        } else if t < b2 {
            "解链 (unzipping)：双螺旋 (double helix) 打开，露出里面的碱基 (base)".to_owned()
        } else if t < b3 {
            let first = self.template[0];
            let wrong = first.wrong_partner();
            format!(
                "先试了试 {}：和 {} 合不上，被弹开了",
                wrong.letter(),
                first.letter()
            )
        } else if t < b4 {
            format!("正在配对：{} / {} 对", self.new_seated(), self.pairs)
        } else {
            "复制完成：盘旋成新的双螺旋 (double helix)".to_owned()
        }
    }

    fn emit_readouts(&self) -> Vec<Readout> {
        let template_str = self
            .template
            .iter()
            .map(|b| b.letter())
            .collect::<Vec<_>>()
            .join(" ");
        let seated = self.new_seated();
        let new_str = if seated == 0 {
            "—（还没有碱基 base 配上）".to_owned()
        } else {
            self.template
                .iter()
                .take(seated)
                .map(|b| b.complement().letter())
                .collect::<Vec<_>>()
                .join(" ")
        };
        let counts = self.visible_counts();
        let [ca, ct, cc, cg] = counts;
        let count_str = if seated == self.pairs && self.old_chain_alpha() <= 0.02 {
            format!("A:{ca} T:{ct} C:{cc} G:{cg}（正好 A=T、C=G！）")
        } else {
            format!("A:{ca} T:{ct} C:{cc} G:{cg}")
        };
        vec![
            Readout {
                label: "配对规则 (pairing rule)".to_owned(),
                value: "A ↔ T · C ↔ G（永远不变）".to_owned(),
            },
            Readout {
                label: "当前阶段 (current stage)".to_owned(),
                value: self.stage_label(),
            },
            Readout {
                label: "模板链 (template strand)".to_owned(),
                value: template_str,
            },
            Readout {
                label: "新链 (new strand)".to_owned(),
                value: new_str,
            },
            Readout {
                label: "碱基计数 (base counts)".to_owned(),
                value: count_str,
            },
        ]
    }
}

impl Simulation for BasePairSim {
    fn metadata(&self) -> SimMetadata {
        METADATA
    }

    fn initial_view(&self) -> Option<CameraPreset> {
        // 对数越多梯子越长：镜头按梯子半宽自动拉远，默认对数仍保持原距离。
        let half_width = (self.pairs as f32 - 1.0) * SPACING * 0.5 + 1.5;
        Some(CameraPreset {
            yaw: 0.0,
            pitch: 0.05,
            distance: (half_width * 2.0).max(56.0),
            // 两条子代双链上下排开（上面 0、下面 -DAUGHTER_SPACING）、底部还有游离碱基池，
            // 镜头中心下移到整组内容的中间。
            target: Vec3::new(0.0, 0.0, -10.2),
        })
    }

    fn param_set(&self) -> &ParamSet {
        &self.params
    }

    fn param_set_mut(&mut self) -> &mut ParamSet {
        &mut self.params
    }

    fn reset(&mut self, seed: u64) {
        self.rng = SimRng::from_seed(seed);
        self.time = 0.0;
        self.cycle_time = 0.0;
        self.replication_playing = false;
        self.replication_time = 0.0;
        self.spin = 0.0;
        self.sample_timer = 0.0;
        let want = self
            .params
            .get(PARAM_PAIRS)
            .map(f64::round)
            .unwrap_or(DEFAULT_PAIRS as f64) as usize;
        self.pairs = want.clamp(MIN_PAIRS, MAX_PAIRS);
        self.roll_sequence();
        self.clear_histories();
    }

    fn step(&mut self, dt: f64) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        let dt = dt.min(0.05);
        self.sync_pairs();
        self.time += dt;
        if !self.time.is_finite() {
            self.time = 0.0;
        }
        if self.replication_playing {
            self.replication_time += dt;
        }
        if self.flatness() < 0.95 {
            self.spin += (dt as f32) * SPIN_RATE;
            if self.spin >= std::f32::consts::TAU {
                self.spin -= std::f32::consts::TAU;
            }
        }
        self.cycle_time += dt;
        while self.cycle_time + 1e-9 >= self.cycle_len() {
            self.cycle_time = (self.cycle_time - self.cycle_len()).max(0.0);
            // 一个循环结束：换一段新的 DNA，规则不变。
            self.roll_sequence();
        }
        self.record_history(dt);
    }

    fn output(&self) -> SimOutput {
        let mut scene = Scene3D::default();
        self.emit_dna(&mut scene);
        let inset = if self.replication_playing {
            let sequence: String = self.template.iter().map(|b| b.letter()).collect();
            build_replication_inset(self.replication_time, &sequence)
        } else {
            self.emit_inset()
        };
        SimOutput {
            scene,
            inset: Some(inset),
            chart: Some(self.emit_chart()),
            histogram: None,
            panels: Vec::new(),
            readouts: self.emit_readouts(),
        }
    }

    fn actions(&self) -> &[ActionSpec] {
        if self.replication_playing {
            &ACTIONS_PLAYING_REPLICATION
        } else {
            &ACTIONS
        }
    }

    fn trigger_action(&mut self, id: &str) -> Result<(), SimError> {
        match id {
            ACTION_NEW_SEQUENCE => {
                self.roll_sequence();
                self.cycle_time = 0.0;
                Ok(())
            }
            ACTION_REPLAY => {
                self.cycle_time = 0.0;
                Ok(())
            }
            ACTION_PLAY_REPLICATION => {
                self.replication_playing = !self.replication_playing;
                if !self.replication_playing {
                    self.replication_time = 0.0;
                }
                Ok(())
            }
            _ => Err(SimError::UnknownAction(id.to_owned())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL_BASES: [Base; 4] = [Base::A, Base::T, Base::C, Base::G];

    fn make_sim(seed: u64) -> BasePairSim {
        let mut sim = BasePairSim::new();
        sim.reset(seed);
        sim
    }

    fn run(sim: &mut BasePairSim, seconds: f64) {
        let steps = (seconds / 0.05).ceil() as usize;
        for _ in 0..steps {
            sim.step(0.05);
        }
    }

    fn readout<'a>(output: &'a SimOutput, label: &str) -> &'a str {
        output
            .readouts
            .iter()
            .find(|r| r.label == label)
            .map(|r| r.value.as_str())
            .unwrap_or("<missing>")
    }

    #[test]
    fn pairing_rule_is_fixed_for_every_base() {
        assert_eq!(Base::A.complement(), Base::T);
        assert_eq!(Base::T.complement(), Base::A);
        assert_eq!(Base::C.complement(), Base::G);
        assert_eq!(Base::G.complement(), Base::C);
        for base in ALL_BASES {
            assert_eq!(base.complement().complement(), base);
            // 氢键数量：A–T 2 条、C–G 3 条，且两条链上的数量一致。
            assert_eq!(base.hydrogen_bonds(), base.complement().hydrogen_bonds());
            if matches!(base, Base::A | Base::T) {
                assert_eq!(base.hydrogen_bonds(), 2);
            } else {
                assert_eq!(base.hydrogen_bonds(), 3);
            }
            // 错配演示用的碱基一定不是正确的搭档。
            assert_ne!(base.wrong_partner(), base.complement());
            assert!(base.pair_text(base.complement()).contains(base.letter()));
        }
        assert_eq!(Base::A.pair_text(Base::T), "A–T");
        assert_eq!(Base::C.pair_text(Base::G), "C–G");
    }

    #[test]
    fn metadata_declares_biology_dna_sim() {
        let sim = make_sim(1);
        let meta = sim.metadata();
        assert_eq!(meta.id, "base_pairing");
        assert_eq!(meta.subject, Subject::Biology);
        assert_eq!(meta.branch, "遗传与DNA (Genetics & DNA)");
        assert_eq!(sim.actions().len(), 3);
        let specs = sim.param_set().specs();
        assert_eq!(specs.len(), 1);
        assert_eq!(specs[0].min, 12.0);
        assert_eq!(specs[0].max, 48.0);
        assert_eq!(specs[0].default, 12.0);
    }

    #[test]
    fn initial_state_has_full_helix_and_rule_readouts() {
        let sim = make_sim(42);
        assert_eq!(sim.template.len(), DEFAULT_PAIRS);
        let output = sim.output();
        assert_eq!(
            readout(&output, "配对规则 (pairing rule)"),
            "A ↔ T · C ↔ G（永远不变）"
        );
        assert!(readout(&output, "当前阶段 (current stage)").contains("双螺旋"));
        assert_eq!(
            readout(&output, "新链 (new strand)"),
            "—（还没有碱基 base 配上）"
        );
        assert_eq!(output.readouts.len(), 5);
        // 双螺旋阶段：两条链都在，A=T、C=G。
        let counts = sim.visible_counts();
        assert_eq!(counts[0], counts[1]);
        assert_eq!(counts[2], counts[3]);
        let chart = output.chart.as_ref().expect("chart");
        assert_eq!(chart.series.len(), 4);
        let inset = output.inset.as_ref().expect("inset");
        assert!(inset.caption.contains("A 一定连 T"));
        assert!(!output.scene.spheres.is_empty());
        assert!(!output.scene.lines.is_empty());
    }

    #[test]
    fn new_strand_is_exact_complement_after_pairing() {
        let mut sim = make_sim(7);
        let [.., b4] = sim.stage_bounds();
        let target = b4 - sim.time + 0.1;
        run(&mut sim, target);
        assert_eq!(sim.new_seated(), sim.pairs);
        // 读数里的新链正好是模板链的互补链。
        let output = sim.output();
        let expected_str = sim
            .template
            .iter()
            .map(|b| b.complement().letter())
            .collect::<Vec<_>>()
            .join(" ");
        assert_eq!(readout(&output, "新链 (new strand)"), expected_str);
        assert!(readout(&output, "当前阶段 (current stage)").contains("复制完成"));
        assert!(readout(&output, "碱基计数 (base counts)").contains("A=T、C=G"));
        let counts = sim.visible_counts();
        assert_eq!(counts[0], counts[1]);
        assert_eq!(counts[2], counts[3]);
    }

    #[test]
    fn wrong_base_bounces_off_during_trial_stage() {
        let mut sim = make_sim(3);
        let [_, b2, b3, _] = sim.stage_bounds();
        // 阶段 3 中段：错误碱基在第一个位置上抖动、被标“合不上！”。
        let to_trial = b3 - sim.time - 0.7;
        run(&mut sim, to_trial);
        assert!(sim.cycle_time > b2 && sim.cycle_time < b3);
        let output = sim.output();
        assert!(readout(&output, "当前阶段 (current stage)").contains("合不上"));
        assert!(output.scene.labels.iter().any(|l| l.text == "合不上！"));
        // 阶段 4 开始后没有“合不上”标签；第一个碱基飞行 0.55 s 后停靠。
        let into_stage4 = b3 - sim.cycle_time + 0.7;
        run(&mut sim, into_stage4);
        assert!(sim.new_seated() >= 1);
        assert!(
            !sim.output()
                .scene
                .labels
                .iter()
                .any(|l| l.text == "合不上！")
        );
    }

    #[test]
    fn pairing_progress_and_rule_labels_during_stage4() {
        let mut sim = make_sim(11);
        let [.., b3, _] = sim.stage_bounds();
        // 让前 3 个碱基配好（第 3 对刚停靠时）。
        let to_third_pair = (b3 - sim.time) + 2.0 * T_SLOT + FLY_SECONDS + 0.02;
        run(&mut sim, to_third_pair);
        assert_eq!(sim.new_seated(), 3);
        let output = sim.output();
        assert!(
            readout(&output, "当前阶段 (current stage)")
                .contains(&format!("3 / {} 对", DEFAULT_PAIRS))
        );
        let expected_text = sim.template[2].pair_text(sim.template[2].complement());
        assert!(output.scene.labels.iter().any(|l| l.text == expected_text));
    }

    #[test]
    fn cycles_regenerate_sequence_and_stay_bounded() {
        let mut sim = make_sim(5);
        let total = sim.cycle_len() * 3.0 + 1.0;
        run(&mut sim, total);
        assert!(sim.time.is_finite());
        assert!(sim.cycle_time < sim.cycle_len());
        assert_eq!(sim.template.len(), sim.pairs);
        // 每条链总是合法字母，新链永远互补。
        for base in &sim.template {
            assert!(ALL_BASES.contains(base));
        }
        let output = sim.output();
        assert!(
            output
                .scene
                .spheres
                .iter()
                .all(|s| s.center.is_finite() && s.radius.is_finite())
        );
        assert!(
            output
                .scene
                .lines
                .iter()
                .all(|l| l.from.is_finite() && l.to.is_finite())
        );
        // 历史曲线有上限，不会无限增长。
        assert!(sim.history_a.len() <= HISTORY_MAX_POINTS);
    }

    #[test]
    fn deterministic_given_same_seed_and_reset_restores_start() {
        let mut a = make_sim(1234);
        let mut b = make_sim(1234);
        run(&mut a, 17.5);
        run(&mut b, 17.5);
        assert_eq!(a.output(), b.output());
        a.reset(1234);
        let fresh = make_sim(1234);
        assert_eq!(a.output(), fresh.output());
        assert_eq!(a.template, fresh.template);
        assert_eq!(a.cycle_time, 0.0);
        // 非有限 dt 被忽略。
        let before = a.time;
        a.step(f64::NAN);
        a.step(f64::INFINITY);
        a.step(-1.0);
        a.step(0.0);
        assert_eq!(a.time, before);
    }

    #[test]
    fn pair_count_parameter_changes_template_length() {
        let mut sim = make_sim(9);
        sim.params.set(PARAM_PAIRS, 48.0).expect("set 48");
        sim.step(0.01);
        assert_eq!(sim.pairs, 48);
        assert_eq!(sim.template.len(), 48);
        // 参数变化后演示从头开始（本步只推进了 0.01 s）。
        assert!(sim.cycle_time <= 0.01);
        sim.params.set(PARAM_PAIRS, 12.0).expect("set 12");
        sim.step(0.01);
        assert_eq!(sim.template.len(), 12);
        // 非法值被 ParamSet 拒绝。
        assert!(sim.params.set(PARAM_PAIRS, f64::NAN).is_err());
        // 超出 12–48 范围的值被 ParamSet 钳制到上限 48。
        assert_eq!(sim.params.set(PARAM_PAIRS, 60.0).expect("clamp"), 48.0);
        sim.step(0.01);
        assert_eq!(sim.template.len(), 48);
    }

    #[test]
    fn strands_are_twice_as_far_apart_and_bases_clear_the_backbone() {
        let mut sim = make_sim(4);
        // 解链完成、摊平成梯子：两条骨架行在 ±ROW_Z（原来的 2 倍远），
        // 碱基球仍靠近中线，和骨架球之间留出明显空隙。
        let [b1, ..] = sim.stage_bounds();
        run(&mut sim, b1 + T_UNZIP * 0.6);
        assert!(sim.flatness() > 0.99);
        let (top_bb, top_base) = sim.strand_geometry(0, true);
        let (bottom_bb, bottom_base) = sim.strand_geometry(0, false);
        assert!((top_bb.z - ROW_Z).abs() < 1e-4);
        assert!((bottom_bb.z + ROW_Z).abs() < 1e-4);
        let backbone_gap = top_bb.z - top_base.z;
        assert!(
            backbone_gap - BASE_RADIUS - BACKBONE_RADIUS > 2.0,
            "base ball should sit far from the backbone: gap={backbone_gap}"
        );
        // 碱基球之间仍有空间画氢键虚线。
        assert!(top_base.z - bottom_base.z > 2.0 * BASE_RADIUS);
        // 双螺旋状态：螺旋半径 2 倍宽，碱基球到骨架的距离也远大于球半径和。
        assert!((HELIX_RADIUS - 2.0 * 2.6).abs() < 1e-4);
        let radial_gap = HELIX_RADIUS - HELIX_BASE_RADIUS;
        assert!(radial_gap - BASE_RADIUS - BACKBONE_RADIUS > 2.0);
    }

    #[test]
    fn camera_pulls_back_to_fit_long_dna() {
        let mut sim = make_sim(8);
        let near = sim.initial_view().expect("view").distance;
        sim.params.set(PARAM_PAIRS, 48.0).expect("set 48");
        sim.step(0.01);
        let far = sim.initial_view().expect("view").distance;
        assert!(
            far > near * 2.5,
            "48 pairs needs a much wider view: {near} -> {far}"
        );
        let half_width = (48.0 - 1.0) * SPACING * 0.5 + 1.5;
        assert!(far >= half_width * 2.0 - 1e-3);
    }

    #[test]
    fn actions_replay_and_new_sequence() {
        let mut sim = make_sim(2);
        run(&mut sim, 3.0);
        assert!(sim.cycle_time > 0.0);
        let same = sim.template.clone();
        sim.trigger_action(ACTION_REPLAY).expect("replay");
        assert_eq!(sim.cycle_time, 0.0);
        assert_eq!(sim.template, same);
        sim.trigger_action(ACTION_NEW_SEQUENCE).expect("new seq");
        assert_eq!(sim.cycle_time, 0.0);
        assert_eq!(sim.template.len(), sim.pairs);
        assert!(matches!(
            sim.trigger_action("mutate"),
            Err(SimError::UnknownAction(_))
        ));
    }

    #[test]
    fn hydrogen_bonds_appear_for_seated_pairs() {
        let mut sim = make_sim(21);
        let [.., b3, _] = sim.stage_bounds();
        let into_stage4 = b3 - sim.time + 2.0;
        run(&mut sim, into_stage4);
        // 每条原来的链各配出一条新链：每个已配上的位置有两份氢键虚线（两条新链各一份）。
        let output = sim.output();
        let dashes = output.scene.lines.iter().filter(|l| l.dashed).count();
        let seated = sim.new_seated();
        let expected: usize = sim
            .template
            .iter()
            .take(seated)
            .map(|b| b.hydrogen_bonds())
            .sum::<usize>()
            * 2;
        assert_eq!(dashes, expected);
    }

    /// 用户反馈：配对阶段应展示原来上下两条链，游离碱基分别去和每条原来的链配对
    ///（半保留复制：两条原来的链都当模板，各自配出一条新链）。
    #[test]
    fn pairing_shows_both_original_strands_and_free_bases_pair_with_each() {
        let mut sim = make_sim(17);
        let [_, b2, b3, b4] = sim.stage_bounds();
        let n = sim.pairs;
        let radius_is = |s: &Sphere, r: f32| (s.radius - r).abs() < 1e-4;
        let row_count = |out: &SimOutput, z: f32, r: f32| -> usize {
            out.scene
                .spheres
                .iter()
                .filter(|s| (s.center.z - z).abs() < 1e-2 && radius_is(s, r))
                .count()
        };
        let second_template_row = -ROW_Z - OLD_SLIDE; // 原来下面那条链滑到的模板行
        let second_base_row = -DAUGHTER_SPACING + BASE_INNER_Z;

        // 试错阶段（还没开始配对）：两条原来的链都在——上面模板行和滑下去的下面模板行，
        // 下面那条链的碱基完整不透明（不再淡出消失）。
        let to_trial = b2 - sim.time + 0.3;
        run(&mut sim, to_trial);
        assert!(sim.cycle_time > b2 && sim.cycle_time < b3);
        let out = sim.output();
        assert_eq!(row_count(&out, ROW_Z, BACKBONE_RADIUS), n);
        assert_eq!(row_count(&out, second_template_row, BACKBONE_RADIUS), n);
        assert_eq!(row_count(&out, second_base_row, BASE_RADIUS), n);
        let second_bases: Vec<&Sphere> = out
            .scene
            .spheres
            .iter()
            .filter(|s| (s.center.z - second_base_row).abs() < 1e-2 && radius_is(s, BASE_RADIUS))
            .collect();
        assert!(
            second_bases.iter().all(|s| s.color.a == 255),
            "原来下面那条链应完整不透明"
        );

        // 配对完成（盘回双螺旋之前的平坦状态下）：两条原来的链 + 两条新链，
        // 共四条链 / 四行骨架、四行碱基。
        let to_done = b4 - 0.1 - sim.cycle_time;
        run(&mut sim, to_done);
        assert_eq!(sim.new_seated(), n);
        assert!(sim.cycle_time >= b4 - 0.1 && sim.cycle_time < b4);
        let out = sim.output();
        let top_template_row = ROW_Z;
        let new1_backbone_row = -ROW_Z;
        let new2_backbone_row = -DAUGHTER_SPACING - ROW_Z;
        for z in [
            top_template_row,
            second_template_row,
            new1_backbone_row,
            new2_backbone_row,
        ] {
            assert_eq!(
                row_count(&out, z, BACKBONE_RADIUS),
                n,
                "每条链的骨架行应完整: z={z}"
            );
        }
        let new1_base_row = -BASE_INNER_Z;
        let new2_base_row = -DAUGHTER_SPACING - BASE_INNER_Z;
        for z in [BASE_INNER_Z, second_base_row, new1_base_row, new2_base_row] {
            assert_eq!(
                row_count(&out, z, BASE_RADIUS),
                n,
                "每条链的碱基行应完整: z={z}"
            );
        }
        // 新链(1) = 上面模板的互补；新链(2) = 下面模板的互补 = 原模板本身。
        let row_colors = |z: f32| -> Vec<Rgba> {
            let mut row: Vec<&Sphere> = out
                .scene
                .spheres
                .iter()
                .filter(|s| (s.center.z - z).abs() < 1e-2 && radius_is(s, BASE_RADIUS))
                .collect();
            row.sort_by(|a, b| a.center.x.total_cmp(&b.center.x));
            row.iter().map(|s| s.color).collect()
        };
        let new1_colors: Vec<Rgba> = sim
            .template
            .iter()
            .map(|b| b.complement().color())
            .collect();
        let new2_colors: Vec<Rgba> = sim.template.iter().map(|b| b.color()).collect();
        assert_eq!(
            row_colors(new1_base_row),
            new1_colors,
            "新链(1) 应是上面模板的互补"
        );
        assert_eq!(
            row_colors(new2_base_row),
            new2_colors,
            "新链(2) 应是下面模板的互补（= 原模板）"
        );
    }

    #[test]
    fn play_replication_toggles_the_inset_on_and_off() {
        let mut sim = make_sim(13);
        let idle = sim.output();
        let idle_inset = idle.inset.as_ref().expect("常驻小窗");
        assert_eq!(idle_inset.title, "配对规则 (pairing rule)");
        let actions = sim.actions();
        assert_eq!(actions.len(), 3);
        let play = actions
            .iter()
            .find(|a| a.id == "play_replication")
            .expect("播放复制过程按钮");
        assert_eq!(play.label, "播放复制过程 (replication)");
        assert!(play.description.contains("再点一次停止"));

        sim.trigger_action("play_replication").expect("start");
        assert!(sim.replication_playing);
        assert_eq!(sim.replication_time, 0.0);
        let running = sim.output();
        let inset = running.inset.as_ref().expect("复制特写");
        assert_eq!(
            inset.title,
            "DNA 半保留复制 (semi-conservative replication)"
        );
        assert_eq!(inset.caption, "老链做模板，A 配 T、C 配 G，一条变两条");
        let stop = sim
            .actions()
            .iter()
            .find(|a| a.id == "play_replication")
            .expect("停止复制按钮");
        assert_eq!(stop.label, "停止复制 (stop)");
        assert!(stop.description.contains("再点一次停止"));

        run(&mut sim, 1.5);
        assert!(sim.replication_time > 1.0);
        sim.trigger_action("play_replication").expect("stop");
        assert!(!sim.replication_playing);
        assert_eq!(sim.replication_time, 0.0);
        let stopped = sim.output();
        let restored = stopped.inset.as_ref().expect("配对规则小窗恢复");
        assert_eq!(restored.title, "配对规则 (pairing rule)");
        assert_eq!(restored.caption, "A 一定连 T · C 一定连 G");
        let again = sim
            .actions()
            .iter()
            .find(|a| a.id == "play_replication")
            .expect("按钮切回播放");
        assert_eq!(again.label, "播放复制过程 (replication)");

        // 再点一次从 q=0 重新开始。
        sim.trigger_action("play_replication").expect("restart");
        assert_eq!(sim.replication_time, 0.0);
        let sequence: String = sim.template.iter().map(|b| b.letter()).collect();
        assert_eq!(
            sim.output().inset,
            Some(crate::biology::replication::build_replication_inset(
                0.0, &sequence
            ))
        );
    }

    #[test]
    fn replication_inset_uses_the_current_dna_sequence() {
        use crate::biology::replication::{REPL_STRAND_O, REPL_STRAND_T, repl_point};

        let mut sim = make_sim(17);
        let letters = "ATCGGAACGTCA";
        sim.template = letters
            .chars()
            .map(|ch| match ch {
                'A' => Base::A,
                'T' => Base::T,
                'C' => Base::C,
                _ => Base::G,
            })
            .collect();
        assert_eq!(sim.template.len(), sim.pairs);
        sim.trigger_action("play_replication").expect("start");
        let output = sim.output();
        let inset = output.inset.as_ref().expect("复制特写");
        let expected = crate::biology::replication::replication_sequence(letters);
        assert_eq!(expected, "ATCGGA");

        // q=0 双螺旋：老链 T 是模板，老链 O 是互补链，各 6 个字母。
        let base_labels: Vec<&Label> = inset
            .scene
            .labels
            .iter()
            .filter(|l| l.text.chars().count() == 1)
            .collect();
        assert_eq!(base_labels.len(), 12);
        for (i, ch) in expected.chars().enumerate() {
            let (_, t_pos) = repl_point(REPL_STRAND_T, i, 0.0);
            let (_, o_pos) = repl_point(REPL_STRAND_O, i, 0.0);
            let t_label = base_labels
                .iter()
                .find(|l| (l.at - t_pos).length() < 1e-4)
                .unwrap_or_else(|| panic!("槽位 {i} 缺少老链 T 字母"));
            let o_label = base_labels
                .iter()
                .find(|l| (l.at - o_pos).length() < 1e-4)
                .unwrap_or_else(|| panic!("槽位 {i} 缺少老链 O 字母"));
            let ch_str = ch.to_string();
            assert_eq!(t_label.text, ch_str.as_str());
            assert_eq!(o_label.text, complement_letter(ch_str.as_str()));
        }
        // 整段特写的字母计数 = 模板 6 个字母 + 其互补 6 个字母。
        let mut counts = std::collections::HashMap::new();
        for label in &base_labels {
            *counts.entry(label.text).or_insert(0usize) += 1;
        }
        let count = |c: char| expected.chars().filter(|&x| x == c).count();
        assert_eq!(
            counts.get("A").copied().unwrap_or(0),
            count('A') + count('T')
        );
        assert_eq!(
            counts.get("T").copied().unwrap_or(0),
            count('T') + count('A')
        );
        assert_eq!(
            counts.get("C").copied().unwrap_or(0),
            count('C') + count('G')
        );
        assert_eq!(
            counts.get("G").copied().unwrap_or(0),
            count('G') + count('C')
        );
    }

    #[test]
    fn basepair_main_animation_still_runs_while_replication_plays() {
        let mut sim = make_sim(23);
        let before = sim.output();
        let before_scene = before.scene.clone();
        let before_stage = readout(&before, "当前阶段 (current stage)").to_owned();
        sim.trigger_action("play_replication").expect("start");
        run(&mut sim, 4.0);
        let after = sim.output();
        let after_stage = readout(&after, "当前阶段 (current stage)").to_owned();
        assert!(sim.replication_playing);
        assert!(
            (sim.replication_time - 4.0).abs() < 1e-6,
            "replication_time={}",
            sim.replication_time
        );
        assert!(
            (sim.cycle_time - 4.0).abs() < 1e-6,
            "cycle_time={}",
            sim.cycle_time
        );
        assert!(
            after_stage.contains("解链"),
            "主场景应该走到解链阶段：{after_stage}"
        );
        assert_ne!(after_stage, before_stage);
        assert_ne!(after.scene, before_scene);
        let inset = after.inset.as_ref().expect("复制特写");
        assert_eq!(
            inset.title,
            "DNA 半保留复制 (semi-conservative replication)"
        );
    }
}
