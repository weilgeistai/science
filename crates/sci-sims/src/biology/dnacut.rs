//! DNA cutting game: swap the colour gene of a morning glory.
//!
//! Inspired by the DNA-cutting exhibit at the Hong Kong Science Museum. A
//! yellow morning glory's DNA shows the golden "yellow gene" segment. Then a
//! DNA ruler slides along a white morning glory's 30-base-pair DNA strip and
//! tests four 6-base-pair candidate windows — the first three are wrong (the
//! flower stays white), the fourth one is the colour gene. The player cuts
//! that white segment out, inserts the yellow gene from the reference strand,
//! and the morning glory blooms from white to yellow.

use std::collections::VecDeque;

use sci_core::{
    ActionSpec, CameraPreset, Chart, Label, Line, ParamSet, Polygon, Readout, Rgba, Scene3D,
    Series, SimError, SimMetadata, SimOutput, SimRng, Simulation, Sphere, Subject, Vec3,
};

pub(crate) const METADATA: SimMetadata = SimMetadata {
    id: "dna_cut",
    title: "剪 DNA：牵牛花变色 (DNA Cut)",
    subject: Subject::Biology,
    branch: "遗传与DNA (Genetics & DNA)",
    tags: &[
        "DNA",
        "基因 (gene)",
        "剪切与替换 (cut & paste)",
        "牵牛花 (morning glory)",
    ],
    summary: "像科技馆的剪 DNA 游戏：先看黄色牵牛花的 DNA，再用 DNA 尺子在白色牵牛花的 30 对碱基里试 4 次找到控制颜色的基因段，把它剪下来、换上黄色基因——白色牵牛花就变黄了！",
    hint: "动画自动循环：(1) 顶部是黄色牵牛花的参考 DNA，金色高亮的一段就是让它变黄的「黄色基因 (yellow gene)」；(2) 下方白色牵牛花的 DNA 上有 30 对碱基，DNA 尺子（带刻度）依次测量 4 个候选位置，前 3 次都不是这一段，第 4 次才找到控制颜色的基因；(3) 剪刀剪下白色基因段，把黄色基因段换进去；(4) 黄色基因表达 (gene expression)，白色牵牛花从白色变成黄色。也可点「重玩一遍」或「直接看替换」。",
    note: "小知识：花的颜色由花青素 (anthocyanin) 等色素决定，色素需要酶来合成，酶由基因 (gene) DNA 上的碱基序列编码。不同花色的牵牛花 DNA 序列略有不同——模拟里黄色牵牛花的「黄色基因」段能让花合成黄色色素；把白色牵牛花 DNA 里控制颜色的那一段剪下来、换上黄色基因，花就变成黄色（这就是基因工程/转基因「剪切—粘贴」的思想）。真实的基因工程要用限制性内切酶 (restriction enzyme) 在特定位点剪开 DNA、再用连接酶 (ligase) 把新片段接上，比游戏里的「尺子量一量、剪刀剪一剪」复杂得多，也不只是一个 6 碱基的小段；这里把 DNA 长度、基因段和颜色变化都做了教学简化，方便小朋友理解「基因决定性状」和「找到 DNA 上的基因、替换它、性状就改变」的过程。",
    canvas_hint: "Shift/右键拖拽旋转视角 · 滚轮缩放 · 双击复位",
};

const ACTION_REPLAY: &str = "replay";
const ACTION_SKIP: &str = "skip_to_replace";

const ACTIONS: [ActionSpec; 2] = [
    ActionSpec {
        id: ACTION_REPLAY,
        label: "重玩一遍",
        description: "从参考 DNA 重新开始，再试 4 次找到颜色基因",
    },
    ActionSpec {
        id: ACTION_SKIP,
        label: "直接看替换",
        description: "跳过 4 次尝试，直接看剪下白色基因、换上黄色基因、牵牛花变黄",
    },
];

// ---- DNA 布局 ----
const WHITE_LEN: usize = 30;
const GENE_LEN: usize = 6;
/// 控制颜色的基因段在白色牵牛花 DNA 中的位置（第 16–21 位碱基）。
const TARGET_START: usize = 15;
/// DNA 尺子 4 次尝试的起点：前 3 次不是这一段，第 4 次找到。
const ATTEMPT_STARTS: [usize; 4] = [2, 9, 22, 15];
const SPACING: f32 = 1.2;
const LADDER_X0: f32 = -14.5;
const LADDER_TOP: f32 = -3.3;
const LADDER_BOT: f32 = -5.7;
const LADDER_BASE_TOP: f32 = -4.0;
const LADDER_BASE_BOT: f32 = -5.0;
const LADDER_CENTER_X: f32 = 3.0;
const BASE_RADIUS: f32 = 0.34;
const BACKBONE_BEAD_RADIUS: f32 = 0.14;

const REF_SPACING: f32 = 1.7;
const REF_X0: f32 = -1.25;
const REF_TOP: f32 = 12.2;
const REF_BOT: f32 = 10.6;
const REF_BASE_TOP: f32 = 11.75;
const REF_BASE_BOT: f32 = 11.05;
const REF_CENTER_X: f32 = 3.0;
const REF_CENTER_Z: f32 = 11.4;

const FLOWER_CENTER_X: f32 = -24.5;
const FLOWER_CENTER_Z: f32 = 1.2;
const FLOWER_RADIUS: f32 = 4.6;

const RULER_TOP: f32 = 0.0;
const RULER_BOT: f32 = -1.0;
const RULER_LABEL_Z: f32 = 1.55;
const BANNER_Z: f32 = 4.3;
const REF_LABEL_Z: f32 = 14.7;
const WHITE_LABEL_Z: f32 = -7.6;

// ---- 演示时间线（秒） ----
const T_REF: f64 = 3.0;
const T_WRONG: f64 = 2.0;
const T_FOUND: f64 = 2.8;
const T_REPLACE: f64 = 4.8;
const T_HOLD: f64 = 2.4;
/// 每次尝试里尺子滑到候选位置的时间。
const T_SLIDE: f64 = 0.7;
/// 每次尝试里「检测中」结束、出结果的时间。
const T_PROBE_END: f64 = 1.1;
/// 替换阶段：剪刀剪开、白色基因段掉落、黄色基因段飞入、花变色。
const T_CUT_END: f64 = 0.8;
const T_FALL_END: f64 = 1.5;
const T_LAND: f64 = 2.6;
const T_COLOR_START: f64 = 2.2;
const T_COLOR_END: f64 = 4.6;

const HISTORY_SAMPLE_DT: f64 = 0.1;
const HISTORY_MAX_POINTS: usize = 600;

const COLOR_BACKBONE: Rgba = Rgba::rgb(100, 116, 139);
const COLOR_RULER: Rgba = Rgba::rgb(56, 189, 248);
const COLOR_RULER_TEXT: Rgba = Rgba::rgb(186, 230, 253);
const COLOR_WRONG: Rgba = Rgba::rgb(248, 113, 113);
const COLOR_GOLD: Rgba = Rgba::rgb(250, 204, 21);
const COLOR_YELLOW_GENE: Rgba = Rgba::rgb(253, 224, 71);
const COLOR_STEM: Rgba = Rgba::rgb(34, 197, 94);
const COLOR_LABEL: Rgba = Rgba::rgb(241, 245, 249);
const COLOR_NAME: Rgba = Rgba::with_alpha(148, 163, 184, 235);
const COLOR_LETTER: Rgba = Rgba::rgb(15, 23, 42);
const COLOR_WHITE_PETAL: Rgba = Rgba::rgb(248, 250, 252);
const COLOR_WHITE_OUTLINE: Rgba = Rgba::rgb(148, 163, 184);
const COLOR_YELLOW_PETAL: Rgba = Rgba::rgb(250, 204, 21);
const COLOR_YELLOW_OUTLINE: Rgba = Rgba::rgb(202, 138, 4);
const COLOR_SCISSORS: Rgba = Rgba::rgb(226, 232, 240);

const BANNER_REF: &str = "先看黄色牵牛花的 DNA：金色这段让它变黄";
const BANNER_MOVING: [&str; 4] = [
    "第 1 次尝试：DNA 尺子移动中…",
    "第 2 次尝试：DNA 尺子移动中…",
    "第 3 次尝试：DNA 尺子移动中…",
    "第 4 次尝试：DNA 尺子移动中…",
];
const BANNER_PROBING: [&str; 4] = [
    "第 1 次尝试：正在检测这一段…",
    "第 2 次尝试：正在检测这一段…",
    "第 3 次尝试：正在检测这一段…",
    "第 4 次尝试：正在检测这一段…",
];
const BANNER_WRONG: [&str; 3] = [
    "第 1 次：不是这一段（花还是白色）",
    "第 2 次：也不是这一段（花还是白色）",
    "第 3 次：还不是这一段（花还是白色）",
];
const BANNER_FOUND: &str = "第 4 次：找到了！这就是控制颜色的基因";
const BANNER_CUT: &str = "剪下这段白色基因 (cut)";
const BANNER_INSERT: &str = "换上黄色牵牛花的基因 (insert yellow gene)";
const BANNER_EXPRESSED: &str = "黄色基因表达：牵牛花变黄了！";
const BANNER_SUCCESS: &str = "成功！白色牵牛花 -> 黄色牵牛花";
const RULER_NUMBERS: [&str; 6] = ["5", "10", "15", "20", "25", "30"];

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn lerp_color(a: Rgba, b: Rgba, t: f32) -> Rgba {
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Rgba::rgb(mix(a.r, b.r), mix(a.g, b.g), mix(a.b, b.b))
}

fn with_alpha(color: Rgba, alpha: f32) -> Rgba {
    Rgba::with_alpha(
        color.r,
        color.g,
        color.b,
        (alpha.clamp(0.0, 1.0) * 255.0) as u8,
    )
}

fn lerp_vec3(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    a + (b - a) * t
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
    fn complement(self) -> Self {
        match self {
            Base::A => Base::T,
            Base::T => Base::A,
            Base::C => Base::G,
            Base::G => Base::C,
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

    fn letter(self) -> &'static str {
        match self {
            Base::A => "A",
            Base::T => "T",
            Base::C => "C",
            Base::G => "G",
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

/// The DNA-cut morning glory simulation.
pub struct DnaCutSim {
    params: ParamSet,
    rng: SimRng,
    time: f64,
    cycle_time: f64,
    /// 白色牵牛花 DNA 的模板链（30 个碱基）。
    white: Vec<Base>,
    /// 黄色牵牛花参考 DNA 的黄色基因（6 个碱基）。
    yellow_gene: Vec<Base>,
    sample_timer: f64,
    history: VecDeque<[f64; 2]>,
}

impl Default for DnaCutSim {
    fn default() -> Self {
        Self::new()
    }
}

fn slot_x(i: usize) -> f32 {
    LADDER_X0 + i as f32 * SPACING
}

fn slot_x_f(i: f32) -> f32 {
    LADDER_X0 + i * SPACING
}

fn ref_slot_x(i: usize) -> f32 {
    REF_X0 + i as f32 * REF_SPACING
}

impl DnaCutSim {
    /// Creates the simulation at the start of the reference DNA stage.
    pub fn new() -> Self {
        let mut sim = Self {
            params: ParamSet::new(Vec::new()).unwrap_or_default(),
            rng: SimRng::from_seed(0),
            time: 0.0,
            cycle_time: 0.0,
            white: Vec::new(),
            yellow_gene: Vec::new(),
            sample_timer: 0.0,
            history: VecDeque::new(),
        };
        sim.reset(0);
        sim
    }

    fn roll_sequences(&mut self) {
        self.white = (0..WHITE_LEN)
            .map(|_| Base::from_unit(self.rng.unit()))
            .collect();
        self.yellow_gene = (0..GENE_LEN)
            .map(|_| Base::from_unit(self.rng.unit()))
            .collect();
    }

    // ---- 时间线 ----

    fn replace_start(&self) -> f64 {
        T_REF + 3.0 * T_WRONG + T_FOUND
    }

    fn cycle_len(&self) -> f64 {
        self.replace_start() + T_REPLACE + T_HOLD
    }

    /// 第 1–4 次尝试阶段里的 (尝试序号 0..=3, 本次尝试内的时间)。
    fn attempt_stage(&self) -> Option<(usize, f64)> {
        let t = self.cycle_time;
        if t < T_REF {
            return None;
        }
        let t0 = t - T_REF;
        let wrong_len = 3.0 * T_WRONG;
        if t0 < wrong_len {
            let k = ((t0 / T_WRONG).floor() as usize).min(2);
            return Some((k, t0 - k as f64 * T_WRONG));
        }
        if t0 < wrong_len + T_FOUND {
            return Some((3, t0 - wrong_len));
        }
        None
    }

    /// 替换阶段（剪下 + 换入 + 变色 + 停留）里经过的时间。
    fn replace_elapsed(&self) -> Option<f64> {
        let r = self.cycle_time - self.replace_start();
        if (0.0..self.cycle_len() - self.replace_start()).contains(&r) {
            Some(r)
        } else {
            None
        }
    }

    /// 黄色基因是否已经换进白色牵牛花 DNA 并表达。
    fn is_replaced(&self) -> bool {
        self.replace_elapsed().is_some_and(|rt| rt >= T_LAND)
    }

    /// 花瓣变黄的程度 0..=1。
    fn yellow_progress(&self) -> f32 {
        let Some(rt) = self.replace_elapsed() else {
            return 0.0;
        };
        if rt < T_COLOR_START {
            0.0
        } else {
            ease(((rt - T_COLOR_START) / (T_COLOR_END - T_COLOR_START)).clamp(0.0, 1.0) as f32)
        }
    }

    /// DNA 尺子当前量着的窗口左边第几号碱基（0 起）。
    fn highlight_start(&self) -> Option<f32> {
        if let Some((k, t_in)) = self.attempt_stage() {
            let from = if k == 0 {
                0.0
            } else {
                ATTEMPT_STARTS[k - 1] as f32
            };
            let to = ATTEMPT_STARTS[k] as f32;
            let slide = ease((t_in / T_SLIDE).clamp(0.0, 1.0) as f32);
            return Some(from + (to - from) * slide);
        }
        if self.replace_elapsed().is_some() {
            return Some(TARGET_START as f32);
        }
        None
    }

    fn attempts_done(&self) -> usize {
        if let Some((k, t_in)) = self.attempt_stage() {
            if t_in >= T_PROBE_END {
                if k == 3 { 4 } else { k + 1 }
            } else {
                k
            }
        } else if self.cycle_time >= self.replace_start() {
            4
        } else {
            0
        }
    }

    fn banner(&self) -> (&'static str, Rgba) {
        if self.cycle_time < T_REF {
            return (BANNER_REF, COLOR_GOLD);
        }
        if let Some((k, t_in)) = self.attempt_stage() {
            if t_in < T_SLIDE {
                return (BANNER_MOVING[k], COLOR_RULER);
            }
            if t_in < T_PROBE_END {
                return (BANNER_PROBING[k], COLOR_RULER);
            }
            if k < 3 {
                return (BANNER_WRONG[k], COLOR_WRONG);
            }
            return (BANNER_FOUND, COLOR_GOLD);
        }
        if let Some(rt) = self.replace_elapsed() {
            if rt < T_FALL_END {
                return (BANNER_CUT, COLOR_RULER);
            }
            if rt < T_LAND {
                return (BANNER_INSERT, COLOR_GOLD);
            }
            if rt < T_REPLACE {
                return (BANNER_EXPRESSED, COLOR_GOLD);
            }
            return (BANNER_SUCCESS, COLOR_GOLD);
        }
        ("", COLOR_LABEL)
    }

    fn record_history(&mut self, dt: f64) {
        self.sample_timer += dt;
        while self.sample_timer >= HISTORY_SAMPLE_DT {
            self.sample_timer -= HISTORY_SAMPLE_DT;
            self.history
                .push_back([self.time, f64::from(self.yellow_progress()) * 100.0]);
            while self.history.len() > HISTORY_MAX_POINTS {
                self.history.pop_front();
            }
        }
    }

    // ---- 绘制 ----

    fn emit_flower(scene: &mut Scene3D, progress: f32, time: f32) {
        let center = Vec3::new(FLOWER_CENTER_X, 0.0, FLOWER_CENTER_Z);
        let petal = lerp_color(COLOR_WHITE_PETAL, COLOR_YELLOW_PETAL, progress);
        let outline = lerp_color(COLOR_WHITE_OUTLINE, COLOR_YELLOW_OUTLINE, progress);
        // 5 片花瓣（每片是一个凸四边形风筝形）。
        let petals = 5usize;
        for k in 0..petals {
            let a = std::f32::consts::FRAC_PI_2 + k as f32 * std::f32::consts::TAU / petals as f32;
            let left = center
                + Vec3::new(
                    (a - 0.48).cos() * FLOWER_RADIUS * 0.78,
                    0.0,
                    (a - 0.48).sin() * FLOWER_RADIUS * 0.78,
                );
            let tip = center + Vec3::new(a.cos() * FLOWER_RADIUS, 0.0, a.sin() * FLOWER_RADIUS);
            let right = center
                + Vec3::new(
                    (a + 0.48).cos() * FLOWER_RADIUS * 0.78,
                    0.0,
                    (a + 0.48).sin() * FLOWER_RADIUS * 0.78,
                );
            let shade = if k % 2 == 0 { 1.0 } else { 0.93 };
            let fill = Rgba::rgb(
                (f32::from(petal.r) * shade) as u8,
                (f32::from(petal.g) * shade) as u8,
                (f32::from(petal.b) * shade) as u8,
            );
            scene.polygons.push(Polygon {
                corners: vec![center, left, tip, right],
                color: fill,
            });
            let edge = with_alpha(outline, 0.9);
            for (a, b) in [(center, left), (left, tip), (tip, right), (right, center)] {
                scene.lines.push(Line {
                    from: a,
                    to: b,
                    color: edge,
                    width: 0.16,
                    dashed: false,
                });
            }
        }
        // 花心（漏斗喉部）：白/奶油色 -> 橙黄色。
        let throat = lerp_color(Rgba::rgb(254, 243, 199), Rgba::rgb(249, 115, 22), progress);
        let mut disc = Vec::with_capacity(12);
        let segments = 12usize;
        for i in 0..segments {
            let a = i as f32 / segments as f32 * std::f32::consts::TAU;
            disc.push(center + Vec3::new(a.cos() * 1.0, 0.0, a.sin() * 1.0));
        }
        scene.polygons.push(Polygon {
            corners: disc,
            color: throat,
        });
        // 花茎与两片叶子。
        let stem_top = Vec3::new(FLOWER_CENTER_X, 0.0, FLOWER_CENTER_Z - 3.3);
        let mut stem = Vec::with_capacity(5);
        for i in 0..=4 {
            let f = i as f32 / 4.0;
            stem.push(Vec3::new(
                FLOWER_CENTER_X + 0.5 * (f * std::f32::consts::PI).sin(),
                0.0,
                stem_top.z - 3.3 * f,
            ));
        }
        for pair in stem.windows(2) {
            scene.lines.push(Line {
                from: pair[0],
                to: pair[1],
                color: COLOR_STEM,
                width: 0.42,
                dashed: false,
            });
        }
        for (index, (dir_x, dir_z)) in [(0.92_f32, -0.4_f32), (-0.92, -0.4)]
            .into_iter()
            .enumerate()
        {
            let base = stem[2 + index];
            let len = 2.2_f32;
            let perp = Vec3::new(-dir_z, 0.0, dir_x) * 0.42;
            let dir = Vec3::new(dir_x, 0.0, dir_z);
            scene.polygons.push(Polygon {
                corners: vec![
                    base,
                    base + dir * (len * 0.5) + perp,
                    base + dir * len,
                    base + dir * (len * 0.5) - perp,
                ],
                color: Rgba::with_alpha(34, 197, 94, 210),
            });
        }
        // 变黄时花瓣周围的小闪光。
        if progress > 0.1 {
            for i in 0..10 {
                let a = i as f32 / 10.0 * std::f32::consts::TAU + time * 0.7;
                let r = FLOWER_RADIUS + 1.3 + 0.35 * (time * 4.0 + i as f32).sin();
                let pos = center + Vec3::new(a.cos() * r, 0.0, a.sin() * r);
                let size = 0.1 + 0.08 * (time * 5.0 + i as f32 * 1.3).sin().abs();
                scene.spheres.push(Sphere {
                    center: pos,
                    radius: size,
                    color: with_alpha(COLOR_YELLOW_GENE, progress),
                });
            }
        }
    }

    fn emit_reference_dna(&self, scene: &mut Scene3D, time: f32) {
        let x_left = ref_slot_x(0) - 0.6;
        let x_right = ref_slot_x(GENE_LEN - 1) + 0.6;
        let pulse = 55.0 + 20.0 * (time * 2.5).sin().abs();
        scene.polygons.push(Polygon {
            corners: vec![
                Vec3::new(x_left, 0.0, REF_BOT - 0.55),
                Vec3::new(x_right, 0.0, REF_BOT - 0.55),
                Vec3::new(x_right, 0.0, REF_TOP + 0.55),
                Vec3::new(x_left, 0.0, REF_TOP + 0.55),
            ],
            color: Rgba::with_alpha(COLOR_GOLD.r, COLOR_GOLD.g, COLOR_GOLD.b, pulse as u8),
        });
        for (a, b) in [
            (
                Vec3::new(x_left, 0.0, REF_BOT - 0.55),
                Vec3::new(x_right, 0.0, REF_BOT - 0.55),
            ),
            (
                Vec3::new(x_right, 0.0, REF_BOT - 0.55),
                Vec3::new(x_right, 0.0, REF_TOP + 0.55),
            ),
            (
                Vec3::new(x_right, 0.0, REF_TOP + 0.55),
                Vec3::new(x_left, 0.0, REF_TOP + 0.55),
            ),
            (
                Vec3::new(x_left, 0.0, REF_TOP + 0.55),
                Vec3::new(x_left, 0.0, REF_BOT - 0.55),
            ),
        ] {
            scene.lines.push(Line {
                from: a,
                to: b,
                color: with_alpha(COLOR_GOLD, 0.9),
                width: 0.16,
                dashed: false,
            });
        }
        // 参考 DNA 的两条骨架。
        for z in [REF_TOP, REF_BOT] {
            scene.lines.push(Line {
                from: Vec3::new(x_left, 0.0, z),
                to: Vec3::new(x_right, 0.0, z),
                color: COLOR_BACKBONE,
                width: 0.2,
                dashed: false,
            });
        }
        for (i, top) in self.yellow_gene.iter().enumerate() {
            let x = ref_slot_x(i);
            for z in [REF_TOP, REF_BOT] {
                scene.spheres.push(Sphere {
                    center: Vec3::new(x, 0.0, z),
                    radius: 0.14,
                    color: COLOR_BACKBONE,
                });
            }
            let top = *top;
            let bottom = top.complement();
            scene.lines.push(Line {
                from: Vec3::new(x, 0.0, REF_BASE_BOT),
                to: Vec3::new(x, 0.0, REF_BASE_TOP),
                color: with_alpha(COLOR_LABEL, 0.55),
                width: 0.09,
                dashed: false,
            });
            for (z, base) in [(REF_BASE_TOP, top), (REF_BASE_BOT, bottom)] {
                let center = Vec3::new(x, 0.0, z);
                scene.spheres.push(Sphere {
                    center,
                    radius: 0.32,
                    color: base.color(),
                });
                scene.labels.push(Label {
                    at: center,
                    text: base.letter(),
                    color: COLOR_LETTER,
                    size: 9.0,
                });
            }
        }
    }

    fn emit_white_dna(&self, scene: &mut Scene3D, time: f32) {
        let x_left = slot_x(0) - 0.45;
        let x_right = slot_x(WHITE_LEN - 1) + 0.45;
        // 两条骨架。
        for z in [LADDER_TOP, LADDER_BOT] {
            scene.lines.push(Line {
                from: Vec3::new(x_left, 0.0, z),
                to: Vec3::new(x_right, 0.0, z),
                color: COLOR_BACKBONE,
                width: 0.24,
                dashed: false,
            });
        }
        for i in 0..WHITE_LEN {
            let x = slot_x(i);
            for z in [LADDER_TOP, LADDER_BOT] {
                scene.spheres.push(Sphere {
                    center: Vec3::new(x, 0.0, z),
                    radius: BACKBONE_BEAD_RADIUS,
                    color: COLOR_BACKBONE,
                });
            }
        }

        let rt = self.replace_elapsed();
        let replaced = self.is_replaced();
        let in_gap = rt.is_some_and(|r| (T_FALL_END..T_LAND).contains(&r));
        let fall = rt
            .filter(|r| (T_CUT_END..T_FALL_END).contains(r))
            .map(|r| ease(((r - T_CUT_END) / (T_FALL_END - T_CUT_END)) as f32) * 3.2);

        for i in 0..WHITE_LEN {
            let x = slot_x(i);
            let in_target = (TARGET_START..TARGET_START + GENE_LEN).contains(&i);
            if in_target && replaced {
                // 换上了黄色基因段：金色碱基对，带黄色高亮。
                let bottom = self.yellow_gene[i - TARGET_START].complement();
                scene.lines.push(Line {
                    from: Vec3::new(x, 0.0, LADDER_BASE_BOT),
                    to: Vec3::new(x, 0.0, LADDER_BASE_TOP),
                    color: with_alpha(COLOR_GOLD, 0.9),
                    width: 0.13,
                    dashed: false,
                });
                for z in [LADDER_BASE_TOP, LADDER_BASE_BOT] {
                    let center = Vec3::new(x, 0.0, z);
                    scene.spheres.push(Sphere {
                        center,
                        radius: BASE_RADIUS,
                        color: if z > -4.5 {
                            COLOR_YELLOW_GENE
                        } else {
                            bottom.color()
                        },
                    });
                }
                continue;
            }
            if in_target && in_gap {
                // 剪掉之后、黄色基因飞进来之前的空位。
                continue;
            }
            if in_target && fall.is_some_and(|f| f > 0.0) {
                // 白色基因段被剪下来，向下掉落并淡出。
                let f = fall.unwrap_or(0.0);
                let alpha = (1.0 - f / 3.2).clamp(0.0, 1.0);
                let top = self.white[i];
                let bottom = top.complement();
                let z_top = LADDER_BASE_TOP - f;
                let z_bot = LADDER_BASE_BOT - f;
                scene.lines.push(Line {
                    from: Vec3::new(x, 0.0, z_bot),
                    to: Vec3::new(x, 0.0, z_top),
                    color: with_alpha(Rgba::rgb(203, 213, 225), 0.5 * alpha),
                    width: 0.13,
                    dashed: false,
                });
                scene.spheres.push(Sphere {
                    center: Vec3::new(x, 0.0, z_top),
                    radius: BASE_RADIUS,
                    color: with_alpha(top.color(), alpha),
                });
                scene.spheres.push(Sphere {
                    center: Vec3::new(x, 0.0, z_bot),
                    radius: BASE_RADIUS,
                    color: with_alpha(bottom.color(), alpha),
                });
                continue;
            }
            // 白色牵牛花原本的碱基对。
            let top = self.white[i];
            let bottom = top.complement();
            scene.lines.push(Line {
                from: Vec3::new(x, 0.0, LADDER_BASE_BOT),
                to: Vec3::new(x, 0.0, LADDER_BASE_TOP),
                color: with_alpha(Rgba::rgb(203, 213, 225), 0.45),
                width: 0.09,
                dashed: false,
            });
            scene.spheres.push(Sphere {
                center: Vec3::new(x, 0.0, LADDER_BASE_TOP),
                radius: BASE_RADIUS,
                color: top.color(),
            });
            scene.spheres.push(Sphere {
                center: Vec3::new(x, 0.0, LADDER_BASE_BOT),
                radius: BASE_RADIUS,
                color: bottom.color(),
            });
        }

        // 高亮当前量着的 6 碱基窗口（或替换后的黄色基因）。
        if let Some(start) = self.highlight_start() {
            let left = slot_x_f(start) - SPACING * 0.48;
            let right = slot_x_f(start + (GENE_LEN - 1) as f32) + SPACING * 0.48;
            let center_x = (left + right) * 0.5;
            let (color, alpha, outline_alpha) = if let Some(rt) = self.replace_elapsed() {
                if rt < T_LAND {
                    (COLOR_GOLD, 0.28, 0.9)
                } else {
                    let pulse = 0.75 + 0.25 * (time * 3.0).sin().abs();
                    (COLOR_GOLD, 0.22, pulse)
                }
            } else if let Some((k, t_in)) = self.attempt_stage() {
                if t_in < T_PROBE_END {
                    (COLOR_RULER, 0.24, 0.9)
                } else if k < 3 {
                    (COLOR_WRONG, 0.26, 0.95)
                } else {
                    (COLOR_GOLD, 0.28, 1.0)
                }
            } else {
                (COLOR_RULER, 0.2, 0.8)
            };
            let z_top = LADDER_TOP + 0.45;
            let z_bot = LADDER_BOT - 0.45;
            scene.polygons.push(Polygon {
                corners: vec![
                    Vec3::new(left, 0.0, z_bot),
                    Vec3::new(right, 0.0, z_bot),
                    Vec3::new(right, 0.0, z_top),
                    Vec3::new(left, 0.0, z_top),
                ],
                color: with_alpha(color, alpha),
            });
            let edge = with_alpha(color, outline_alpha);
            for (a, b) in [
                (
                    Vec3::new(left, -0.02, z_bot),
                    Vec3::new(right, -0.02, z_bot),
                ),
                (
                    Vec3::new(right, -0.02, z_bot),
                    Vec3::new(right, -0.02, z_top),
                ),
                (
                    Vec3::new(right, -0.02, z_top),
                    Vec3::new(left, -0.02, z_top),
                ),
                (Vec3::new(left, -0.02, z_top), Vec3::new(left, -0.02, z_bot)),
            ] {
                scene.lines.push(Line {
                    from: a,
                    to: b,
                    color: edge,
                    width: 0.17,
                    dashed: false,
                });
            }
            // 尝试结果：错 -> 红叉；找到 -> 金色对勾。
            if let Some((k, t_in)) = self.attempt_stage()
                && t_in >= T_PROBE_END
            {
                let y = -0.12;
                let z = (LADDER_BASE_TOP + LADDER_BASE_BOT) * 0.5;
                if k < 3 {
                    for sign in [-1.0_f32, 1.0] {
                        scene.lines.push(Line {
                            from: Vec3::new(center_x - 0.5, y, z - 0.5 * sign),
                            to: Vec3::new(center_x + 0.5, y, z + 0.5 * sign),
                            color: COLOR_WRONG,
                            width: 0.24,
                            dashed: false,
                        });
                    }
                } else {
                    scene.lines.push(Line {
                        from: Vec3::new(center_x - 0.55, y, z),
                        to: Vec3::new(center_x - 0.15, y, z - 0.42),
                        color: COLOR_GOLD,
                        width: 0.28,
                        dashed: false,
                    });
                    scene.lines.push(Line {
                        from: Vec3::new(center_x - 0.15, y, z - 0.42),
                        to: Vec3::new(center_x + 0.6, y, z + 0.5),
                        color: COLOR_GOLD,
                        width: 0.28,
                        dashed: false,
                    });
                }
            }
        }

        // 替换阶段：剪刀 + 飞行中的黄色基因段。
        if let Some(rt) = self.replace_elapsed() {
            if rt < T_FALL_END {
                let cut_x = slot_x_f(TARGET_START as f32 + (GENE_LEN - 1) as f32) + 0.8;
                let open = 0.5 + 0.5 * (time * 9.0).sin();
                emit_scissors(scene, Vec3::new(cut_x, -0.15, -4.5), open);
            }
            if (T_FALL_END..T_LAND).contains(&rt) {
                let progress =
                    ease(((rt - T_FALL_END) / (T_LAND - T_FALL_END)).clamp(0.0, 1.0) as f32);
                let from = Vec3::new(REF_CENTER_X, -0.1, REF_CENTER_Z);
                let to = Vec3::new(
                    slot_x_f(TARGET_START as f32 + (GENE_LEN - 1) as f32 / 2.0),
                    -0.1,
                    (LADDER_BASE_TOP + LADDER_BASE_BOT) * 0.5,
                );
                let pos = lerp_vec3(from, to, progress);
                scene.lines.push(Line {
                    from,
                    to: pos,
                    color: with_alpha(COLOR_GOLD, 0.45),
                    width: 0.1,
                    dashed: true,
                });
                let half = (GENE_LEN - 1) as f32 * 0.5;
                for (j, base) in self.yellow_gene.iter().enumerate() {
                    let x = pos.x + (j as f32 - half) * SPACING;
                    scene.spheres.push(Sphere {
                        center: Vec3::new(x, pos.y, pos.z + 0.45),
                        radius: BASE_RADIUS,
                        color: COLOR_YELLOW_GENE,
                    });
                    scene.spheres.push(Sphere {
                        center: Vec3::new(x, pos.y, pos.z - 0.45),
                        radius: BASE_RADIUS,
                        color: base.complement().color(),
                    });
                }
            }
        }
    }

    fn emit_ruler(&self, scene: &mut Scene3D) {
        let x_left = slot_x(0) - 0.7;
        let x_right = slot_x(WHITE_LEN - 1) + 0.7;
        scene.polygons.push(Polygon {
            corners: vec![
                Vec3::new(x_left, 0.05, RULER_BOT),
                Vec3::new(x_right, 0.05, RULER_BOT),
                Vec3::new(x_right, 0.05, RULER_TOP),
                Vec3::new(x_left, 0.05, RULER_TOP),
            ],
            color: Rgba::with_alpha(100, 116, 139, 110),
        });
        let edge = with_alpha(COLOR_RULER, 0.8);
        for (a, b) in [
            (
                Vec3::new(x_left, 0.0, RULER_BOT),
                Vec3::new(x_right, 0.0, RULER_BOT),
            ),
            (
                Vec3::new(x_right, 0.0, RULER_BOT),
                Vec3::new(x_right, 0.0, RULER_TOP),
            ),
            (
                Vec3::new(x_right, 0.0, RULER_TOP),
                Vec3::new(x_left, 0.0, RULER_TOP),
            ),
            (
                Vec3::new(x_left, 0.0, RULER_TOP),
                Vec3::new(x_left, 0.0, RULER_BOT),
            ),
        ] {
            scene.lines.push(Line {
                from: a,
                to: b,
                color: edge,
                width: 0.14,
                dashed: false,
            });
        }
        // 刻度：每一对碱基一格，每 5 格长刻度带数字。
        for i in 0..WHITE_LEN {
            let x = slot_x(i);
            let long = i % 5 == 0;
            let top = if long {
                RULER_BOT + 0.6
            } else {
                RULER_BOT + 0.28
            };
            scene.lines.push(Line {
                from: Vec3::new(x, 0.0, RULER_BOT),
                to: Vec3::new(x, 0.0, top),
                color: COLOR_RULER_TEXT,
                width: if long { 0.13 } else { 0.09 },
                dashed: false,
            });
        }
        for (n, i) in [4usize, 9, 14, 19, 24, 29].into_iter().enumerate() {
            scene.labels.push(Label {
                at: Vec3::new(slot_x(i), 0.0, RULER_TOP + 0.5),
                text: RULER_NUMBERS[n],
                color: COLOR_RULER_TEXT,
                size: 8.0,
            });
        }
        scene.labels.push(Label {
            at: Vec3::new(LADDER_CENTER_X, 0.0, RULER_LABEL_Z),
            text: "DNA 尺子 (DNA ruler)",
            color: COLOR_RULER,
            size: 11.5,
        });
    }

    fn flower_progress(&self) -> f32 {
        self.yellow_progress()
    }
}

/// 简单的线稿剪刀：两片交叉的刀刃 + 两个圆环手柄。
fn emit_scissors(scene: &mut Scene3D, pos: Vec3, open: f32) {
    let angle = 0.18 + 0.42 * open;
    let blade = 1.15_f32;
    let handle = 0.55_f32;
    let (s, c) = angle.sin_cos();
    let tip_top = pos + Vec3::new(-blade * c, 0.0, blade * s);
    let tip_bot = pos + Vec3::new(-blade * c, 0.0, -blade * s);
    let handle_top = pos + Vec3::new(handle * c, 0.0, -handle * s);
    let handle_bot = pos + Vec3::new(handle * c, 0.0, handle * s);
    for (from, to) in [(tip_top, handle_bot), (tip_bot, handle_top)] {
        scene.lines.push(Line {
            from,
            to,
            color: COLOR_SCISSORS,
            width: 0.16,
            dashed: false,
        });
    }
    for ring_center in [handle_top, handle_bot] {
        let segments = 8usize;
        let radius = 0.24_f32;
        for i in 0..segments {
            let a0 = i as f32 / segments as f32 * std::f32::consts::TAU;
            let a1 = (i + 1) as f32 / segments as f32 * std::f32::consts::TAU;
            scene.lines.push(Line {
                from: ring_center + Vec3::new(a0.cos() * radius, 0.0, a0.sin() * radius),
                to: ring_center + Vec3::new(a1.cos() * radius, 0.0, a1.sin() * radius),
                color: COLOR_SCISSORS,
                width: 0.14,
                dashed: false,
            });
        }
    }
}

impl Simulation for DnaCutSim {
    fn metadata(&self) -> SimMetadata {
        METADATA
    }

    fn initial_view(&self) -> Option<CameraPreset> {
        Some(CameraPreset {
            yaw: 0.0,
            pitch: 0.0,
            distance: 72.0,
            target: Vec3::new(0.0, 0.0, 2.5),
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
        self.sample_timer = 0.0;
        self.roll_sequences();
        self.history.clear();
        self.history.push_back([0.0, 0.0]);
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
        self.cycle_time += dt;
        while self.cycle_time + 1e-9 >= self.cycle_len() {
            self.cycle_time = (self.cycle_time - self.cycle_len()).max(0.0);
            // 一轮结束：换一段新的牵牛花 DNA 再演示。
            self.roll_sequences();
        }
        self.record_history(dt);
    }

    fn output(&self) -> SimOutput {
        let mut scene = Scene3D::default();
        let progress = self.flower_progress();
        let time = self.time as f32;
        Self::emit_flower(&mut scene, progress, time);
        self.emit_reference_dna(&mut scene, time);
        self.emit_white_dna(&mut scene, time);
        self.emit_ruler(&mut scene);

        let (banner, banner_color) = self.banner();
        scene.labels.push(Label {
            at: Vec3::new(LADDER_CENTER_X, 0.0, REF_LABEL_Z),
            text: "黄色牵牛花 DNA：金色这段让它变黄 (yellow gene)",
            color: COLOR_GOLD,
            size: 11.5,
        });
        scene.labels.push(Label {
            at: Vec3::new(FLOWER_CENTER_X, 0.0, FLOWER_CENTER_Z + 6.8),
            text: if progress > 0.5 {
                "黄色牵牛花 (yellow morning glory)"
            } else {
                "白色牵牛花 (white morning glory)"
            },
            color: if progress > 0.5 {
                COLOR_YELLOW_PETAL
            } else {
                COLOR_WHITE_PETAL
            },
            size: 11.5,
        });
        scene.labels.push(Label {
            at: Vec3::new(LADDER_CENTER_X, 0.0, WHITE_LABEL_Z),
            text: "白色牵牛花 DNA：找出控制颜色的基因段 (30 对碱基)",
            color: COLOR_NAME,
            size: 10.5,
        });
        scene.labels.push(Label {
            at: Vec3::new(LADDER_CENTER_X, 0.0, BANNER_Z),
            text: banner,
            color: banner_color,
            size: 13.0,
        });

        let yellow_name = self
            .yellow_gene
            .iter()
            .map(|b| b.letter())
            .collect::<Vec<_>>()
            .join(" ");
        let attempts = self.attempts_done();
        let attempts_str = if attempts == 4 {
            "4 / 4（第 4 次找到）".to_owned()
        } else {
            format!("{attempts} / 4")
        };
        let ruler = match self.highlight_start() {
            Some(start) => {
                let s = start.round() as usize;
                format!("第 {}–{} 位碱基", s + 1, s + GENE_LEN)
            }
            None => "—".to_owned(),
        };
        let flower_color = if progress <= 0.001 {
            "白色 (white)".to_owned()
        } else if progress >= 0.999 {
            "黄色 (yellow)".to_owned()
        } else {
            format!("正在变黄… (turning yellow {:.0}%)", progress * 100.0)
        };
        let readouts = vec![
            Readout {
                label: "当前阶段 (stage)".to_owned(),
                value: banner.to_owned(),
            },
            Readout {
                label: "尝试次数 (attempts)".to_owned(),
                value: attempts_str,
            },
            Readout {
                label: "DNA 尺子 (DNA ruler)".to_owned(),
                value: ruler,
            },
            Readout {
                label: "黄色基因 (yellow gene)".to_owned(),
                value: yellow_name,
            },
            Readout {
                label: "牵牛花颜色 (flower color)".to_owned(),
                value: flower_color,
            },
        ];
        let chart = Chart {
            title: "牵牛花的黄色程度 (yellow pigment)".to_owned(),
            x_label: "时间 (s)".to_owned(),
            y_label: "黄色 (%)".to_owned(),
            series: vec![Series {
                name: "黄色色素 (yellow pigment)".to_owned(),
                color: COLOR_GOLD,
                points: self.history.iter().map(|p| [p[0], p[1]]).collect(),
                dashed: false,
            }],
            reference_lines: Vec::new(),
            y_range: Some((0.0, 110.0)),
        };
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
        &ACTIONS
    }

    fn trigger_action(&mut self, id: &str) -> Result<(), SimError> {
        match id {
            ACTION_REPLAY => {
                self.cycle_time = 0.0;
                Ok(())
            }
            ACTION_SKIP => {
                self.cycle_time = self.replace_start() + 0.001;
                Ok(())
            }
            _ => Err(SimError::UnknownAction(id.to_owned())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_sim(seed: u64) -> DnaCutSim {
        let mut sim = DnaCutSim::new();
        sim.reset(seed);
        sim
    }

    fn run(sim: &mut DnaCutSim, seconds: f64) {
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
    fn metadata_declares_biology_dna_cut_sim() {
        let sim = make_sim(1);
        let meta = sim.metadata();
        assert_eq!(meta.id, "dna_cut");
        assert_eq!(meta.subject, Subject::Biology);
        assert_eq!(meta.branch, "遗传与DNA (Genetics & DNA)");
        assert_eq!(sim.actions().len(), 2);
        assert!(sim.param_set().specs().is_empty());
        let view = sim.initial_view().expect("view");
        assert!(view.yaw.abs() < 1e-6 && view.pitch.abs() < 1e-6);
        assert_eq!(sim.white.len(), WHITE_LEN);
        assert_eq!(sim.yellow_gene.len(), GENE_LEN);
        const { assert!(TARGET_START + GENE_LEN <= WHITE_LEN) };
        assert_eq!(ATTEMPT_STARTS[3], TARGET_START);
        // 前 3 次尝试都不在目标位置上，且 4 个候选互不重叠。
        for (i, &start) in ATTEMPT_STARTS.iter().enumerate() {
            assert!(start + GENE_LEN <= WHITE_LEN);
            if i < 3 {
                assert_ne!(start, TARGET_START);
            }
            for &other in &ATTEMPT_STARTS[..i] {
                assert!(
                    start + GENE_LEN <= other || other + GENE_LEN <= start,
                    "candidate windows overlap: {start} vs {other}"
                );
            }
        }
    }

    #[test]
    fn reference_stage_shows_yellow_gene_and_white_flower() {
        let mut sim = make_sim(12);
        run(&mut sim, 0.5);
        let output = sim.output();
        assert_eq!(readout(&output, "当前阶段 (stage)"), BANNER_REF);
        assert_eq!(readout(&output, "尝试次数 (attempts)"), "0 / 4");
        assert_eq!(readout(&output, "DNA 尺子 (DNA ruler)"), "—");
        assert_eq!(
            readout(&output, "牵牛花颜色 (flower color)"),
            "白色 (white)"
        );
        let gene = readout(&output, "黄色基因 (yellow gene)");
        assert!(gene.len() >= 2 * GENE_LEN - 1, "yellow gene: {gene}");
        assert!(
            output
                .scene
                .labels
                .iter()
                .any(|l| l.text.contains("yellow gene"))
        );
        assert!(
            output
                .scene
                .labels
                .iter()
                .any(|l| l.text == "DNA 尺子 (DNA ruler)")
        );
        assert!(
            output
                .scene
                .labels
                .iter()
                .any(|l| l.text.contains("白色牵牛花"))
        );
        assert!(output.scene.polygons.len() >= 5);
        assert!(!output.scene.spheres.is_empty());
        assert!(!output.scene.lines.is_empty());
        let chart = output.chart.as_ref().expect("chart");
        assert_eq!(chart.series.len(), 1);
        assert_eq!(chart.y_range, Some((0.0, 110.0)));
    }

    #[test]
    fn ruler_tries_four_candidates_wrong_three_times_then_finds() {
        let mut sim = make_sim(7);
        // 第 1 次：滑到第 3–8 位，检测结果是错。
        run(&mut sim, T_REF + T_WRONG * 0.6);
        let out = sim.output();
        assert!(readout(&out, "当前阶段 (stage)").contains("第 1 次"));
        assert_eq!(readout(&out, "尝试次数 (attempts)"), "1 / 4");
        assert_eq!(readout(&out, "DNA 尺子 (DNA ruler)"), "第 3–8 位碱基");
        assert!(readout(&out, "当前阶段 (stage)").contains("不是这一段"));

        // 第 2 次：第 10–15 位，也是错。
        run(&mut sim, T_WRONG);
        let out = sim.output();
        assert!(readout(&out, "当前阶段 (stage)").contains("第 2 次"));
        assert_eq!(readout(&out, "尝试次数 (attempts)"), "2 / 4");
        assert_eq!(readout(&out, "DNA 尺子 (DNA ruler)"), "第 10–15 位碱基");

        // 第 3 次：第 23–28 位，还是错。
        run(&mut sim, T_WRONG);
        let out = sim.output();
        assert!(readout(&out, "当前阶段 (stage)").contains("第 3 次"));
        assert_eq!(readout(&out, "尝试次数 (attempts)"), "3 / 4");
        assert_eq!(readout(&out, "DNA 尺子 (DNA ruler)"), "第 23–28 位碱基");

        // 第 4 次：第 16–21 位，终于找到了！
        run(&mut sim, T_WRONG + T_PROBE_END + 0.1);
        let out = sim.output();
        assert_eq!(readout(&out, "当前阶段 (stage)"), BANNER_FOUND);
        assert_eq!(readout(&out, "尝试次数 (attempts)"), "4 / 4（第 4 次找到）");
        assert_eq!(readout(&out, "DNA 尺子 (DNA ruler)"), "第 16–21 位碱基");
        assert_eq!(sim.highlight_start(), Some(TARGET_START as f32));
        assert_eq!(readout(&out, "牵牛花颜色 (flower color)"), "白色 (white)");
        // 找到时高亮仍然围着第 16–21 位（金色）。
        assert!(out.scene.labels.iter().any(|l| l.text == BANNER_FOUND));
        assert!(out.scene.polygons.len() >= 6);
    }

    #[test]
    fn cutting_inserting_and_gene_expression_turn_the_flower_yellow() {
        let mut sim = make_sim(5);
        let replace_at = sim.replace_start();
        run(&mut sim, replace_at + 0.4);
        let cut = sim.output();
        assert_eq!(readout(&cut, "当前阶段 (stage)"), BANNER_CUT);
        assert_eq!(readout(&cut, "牵牛花颜色 (flower color)"), "白色 (white)");
        assert!(!sim.is_replaced());

        run(&mut sim, 1.4); // rt ≈ 1.8：黄色基因段正在飞进来
        let inserting = sim.output();
        assert_eq!(readout(&inserting, "当前阶段 (stage)"), BANNER_INSERT);
        assert!(!sim.is_replaced());

        run(&mut sim, 1.4); // rt ≈ 3.2：黄色基因已就位，花正在变黄
        let expressing = sim.output();
        assert!(readout(&expressing, "当前阶段 (stage)").contains("变黄"));
        assert!(sim.is_replaced());
        let p = sim.yellow_progress();
        assert!(p > 0.05 && p < 1.0, "turning yellow progress: {p}");
        assert!(
            readout(&expressing, "牵牛花颜色 (flower color)").contains("正在变黄"),
            "{}",
            readout(&expressing, "牵牛花颜色 (flower color)")
        );

        run(&mut sim, T_REPLACE - 3.2 + 0.4);
        let done = sim.output();
        assert_eq!(readout(&done, "当前阶段 (stage)"), BANNER_SUCCESS);
        assert_eq!(readout(&done, "牵牛花颜色 (flower color)"), "黄色 (yellow)");
        assert_eq!(sim.yellow_progress(), 1.0);
        assert!(
            done.scene
                .labels
                .iter()
                .any(|l| l.text.contains("黄色牵牛花 (yellow morning glory)"))
        );
        assert!(
            done.scene
                .spheres
                .iter()
                .filter(|s| s.color == COLOR_YELLOW_GENE)
                .count()
                >= GENE_LEN,
            "golden yellow gene bases should be in the DNA"
        );
        // 曲线最后到 100%。
        let chart = done.chart.as_ref().expect("chart");
        let last = chart.series[0].points.last().copied().expect("last point");
        assert!(
            last[1] > 99.0,
            "yellow pigment chart should reach 100: {last:?}"
        );
    }

    #[test]
    fn skip_and_replay_actions_work() {
        let mut sim = make_sim(3);
        run(&mut sim, 1.0);
        sim.trigger_action(ACTION_SKIP).expect("skip");
        assert!(sim.cycle_time >= sim.replace_start());
        assert_eq!(
            readout(&sim.output(), "尝试次数 (attempts)"),
            "4 / 4（第 4 次找到）"
        );
        run(&mut sim, T_REPLACE + 0.2);
        assert_eq!(
            readout(&sim.output(), "牵牛花颜色 (flower color)"),
            "黄色 (yellow)"
        );
        sim.trigger_action(ACTION_REPLAY).expect("replay");
        assert_eq!(sim.cycle_time, 0.0);
        let start = sim.output();
        assert_eq!(readout(&start, "尝试次数 (attempts)"), "0 / 4");
        assert_eq!(readout(&start, "牵牛花颜色 (flower color)"), "白色 (white)");
        assert!(matches!(
            sim.trigger_action("mutate"),
            Err(SimError::UnknownAction(_))
        ));
    }

    #[test]
    fn cycles_regenerate_dna_and_stay_bounded_and_deterministic() {
        let mut a = make_sim(1234);
        let mut b = make_sim(1234);
        let total = a.cycle_len() * 2.0 + 1.0;
        run(&mut a, total);
        run(&mut b, total);
        assert_eq!(a.output(), b.output());
        assert!(a.time.is_finite());
        assert!(a.cycle_time < a.cycle_len());
        assert_eq!(a.white.len(), WHITE_LEN);
        assert_eq!(a.yellow_gene.len(), GENE_LEN);
        let output = a.output();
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
        assert!(
            output
                .scene
                .polygons
                .iter()
                .all(|p| p.corners.iter().all(|c| c.is_finite()))
        );
        assert!(a.history.len() <= HISTORY_MAX_POINTS);
        assert!(a.output().scene.spheres.len() < 500);
        assert!(a.output().scene.lines.len() < 500);

        a.reset(1234);
        let fresh = make_sim(1234);
        assert_eq!(a.output(), fresh.output());
        let before = a.time;
        a.step(f64::NAN);
        a.step(f64::INFINITY);
        a.step(-1.0);
        a.step(0.0);
        assert_eq!(a.time, before);
    }
}
