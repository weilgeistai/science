//! Atomic structure: compare Rutherford's planetary hydrogen atom with the
//! quantum-mechanical electron cloud in one 3D scene.
//!
//! Left: Rutherford model — a nucleus with an electron orbiting on a tilted 3D
//! circle; a button toggles the classical-electromagnetism prediction where the
//! electron radiates energy and spirals into the nucleus.
//! Right: quantum model — the electron has no orbit, only a probability cloud
//! |ψ|²; buttons switch between the 1s (spherical), 2s (two shells with a radial
//! node) and 2p (dumbbell) orbitals.
//!
//! The model (actions, readouts, cached cloud samples) lives here; the 3D scene
//! is in `scene.rs`, cloud sampling/drawing in `cloud.rs` and the inset
//! close-up in `inset.rs`.

mod cloud;
mod inset;
mod scene;

use std::collections::VecDeque;

use sci_core::{
    ActionSpec, CameraPreset, ParamSet, ParamSpec, Readout, Scene3D, SimError, SimMetadata,
    SimOutput, SimRng, Simulation, Subject, Vec3,
};

use crate::SimDescriptor;

/// Collapse animation duration in seconds (shared with the scene).
pub(crate) const COLLAPSE_SECS: f64 = 2.4;

pub(crate) const METADATA: SimMetadata = SimMetadata {
    id: "hydrogen_atom",
    title: "原子结构：氢原子 (Atomic Structure: Hydrogen Atom)",
    subject: Subject::Physics,
    branch: "原子物理 (Atomic Physics)",
    tags: &[
        "原子结构 (atomic structure)",
        "卢瑟福模型 (Rutherford model)",
        "电子云 (electron cloud)",
        "量子力学 (quantum mechanics)",
    ],
    summary: "比较氢原子的两种模型：左边是卢瑟福的行星模型——电子在确定的圆形轨道上绕原子核转（3D 倾斜轨道）；右边是量子力学的电子云模型——电子没有确定轨道，只有概率分布 |ψ|²。可以切换 1s、2s、2p 电子云，点「动态电子：按概率随机出现」后静态概率云隐藏，只看到一个小电子按 |ψ|² 概率闪现（出现快慢可用滑块调节，拉到最快时连续闪现叠成类似电子云），还能点按钮看经典电磁理论预言的「电子坍缩」。",
    hint: "拖动旋转 3D 视角，对比左边卢瑟福模型和右边量子力学模型；点「1s / 2s / 2p 轨道」切换右边电子云的形状（球形 / 两层 / 哑铃形）；点「动态电子：按概率随机出现」后静态电子云隐藏，一个小电子亮点按 |ψ|² 概率随机出现在不同位置，用「电子出现快慢」滑块调节闪现快慢——慢速时平滑淡入淡出，拉到最快时连续闪现的残影会叠加成类似电子云的分布；点「经典预言：电子坍缩」看卢瑟福模型的电子为什么不稳定，再点一次恢复轨道。右上角小窗放大显示当前电子云。",
    note: "小知识：氢原子是最简单的原子，原子核里只有 1 个质子，核外只有 1 个电子。卢瑟福行星模型 (Rutherford model) 根据 α 粒子散射实验提出：原子中心有一个很小、很重的原子核，带负电的电子像行星绕太阳一样在确定的圆形轨道上绕核运动。但按经典电磁理论，电子绕核做圆周运动有加速度，会不断向外辐射电磁波、失去能量，轨道越来越小，很快螺旋坠入原子核——这就是卢瑟福模型的困难（经典电磁预言的不稳定）。量子力学 (quantum mechanics) 用波函数 ψ 描述电子：电子没有确定轨道，也不能同时确定位置和速度，只有电子云 (electron cloud)：越亮的地方电子出现的概率密度 |ψ|² 越大。1s 轨道（基态，能量最低）电子云呈球形，电子最常出现在靠近原子核处；2s 是激发态，电子云分内层和外层，中间有一个概率为零的径向节面；2p 是激发态，电子云呈双叶哑铃形，两叶沿 z 轴分布。能量量子化：氢原子的能量只能取分立的能级 (quantized energy levels)，电子在定态上不辐射能量，所以原子稳定。点「动态电子：按概率随机出现」时，静态概率云隐藏，会按 |ψ|² 概率随机抽位置让一个小电子亮点平滑浮现再淡出——这是在模拟「测量时电子在哪里出现」，不是电子在轨道上运动；「电子出现快慢」滑块 0.4–120 次/秒（默认 0.8 次/秒，约 1.25 秒换一次位置）：慢速时一次只亮一个点并平滑淡入淡出，速度越快留下的渐隐残影越多，拉到最快时几百个闪过的位置叠加起来，看起来就像电子云。教学简化：电子云是用波函数概率密度抽样出的 560 个发光点做 3D 示意（不是电子轨迹！也不代表单个电子同时出现在所有点上）；动态电子只是在抽样点中按概率随机挑位置作示意；每种轨道都重新缩放到相近的画面半径；原子核尺寸画大了（真实原子核半径约为原子的十万分之一，即 ~10^-15 m 对比 ~10^-10 m）；电子轨道运动的角速度、坍缩动画的时间都被大幅放慢；只展示单电子氢原子的 1s/2s/2p 轨道，不涉及电子自旋、精细结构、多电子原子或薛定谔方程实时求解。",
    canvas_hint: "Shift/右键拖拽旋转视角 · 滚轮缩放 · 双击复位",
};

/// Catalog entry for the hydrogen atom simulation.
pub fn descriptor() -> SimDescriptor {
    SimDescriptor {
        metadata: METADATA,
        factory: || Box::new(HydrogenAtomSim::new()),
    }
}

const ACTION_COLLAPSE: &str = "collapse";
const ACTION_ORBITAL_1S: &str = "orbital_1s";
const ACTION_ORBITAL_2S: &str = "orbital_2s";
const ACTION_ORBITAL_2P: &str = "orbital_2p";
const ACTION_SAMPLE: &str = "sample_electron";

/// Slider id for how often the dynamic electron appears at a new sampled point.
pub(crate) const PARAM_APPEAR_RATE: &str = "appear_rate";
/// Slowest allowed appearance rate (appearances per second).
pub(crate) const APPEAR_RATE_MIN: f64 = 0.4;
/// Fastest allowed appearance rate: at the top speed the rapid appearances
/// leave afterimages that blend into an electron-cloud-like swarm.
pub(crate) const APPEAR_RATE_MAX: f64 = 120.0;
/// Longest lifetime (seconds) of a fading afterimage at the fastest rate.
pub(crate) const GHOST_MAX_AGE: f64 = 3.0;
/// Hard cap on retained afterimage dots.
pub(crate) const GHOST_MAX_COUNT: usize = 480;
/// Peak opacity of an afterimage relative to the current sampled electron.
pub(crate) const GHOST_INTENSITY: f32 = 0.55;
/// Default appearance rate in appearances per second (1.25 s per point).
pub(crate) const APPEAR_RATE_DEFAULT: f64 = 0.8;
/// Slider step for the appearance rate.
pub(crate) const APPEAR_RATE_STEP: f64 = 0.1;

const ACTION_COLLAPSE_OPEN: ActionSpec = ActionSpec {
    id: ACTION_COLLAPSE,
    label: "经典预言：电子坍缩 (classical collapse)",
    description: "打开经典电磁预言演示：卢瑟福的电子会辐射能量、螺旋坠入原子核（再点恢复稳定轨道）",
};

const ACTION_COLLAPSE_RESTORE: ActionSpec = ActionSpec {
    id: ACTION_COLLAPSE,
    label: "恢复稳定轨道 (restore orbit)",
    description: "关闭经典坍缩演示，恢复卢瑟福电子的稳定圆形轨道",
};

const ACTION_SAMPLE_BUTTON: ActionSpec = ActionSpec {
    id: ACTION_SAMPLE,
    label: "动态电子：按概率随机出现 (dynamic electron)",
    description: "打开后静态概率云隐藏，一个小电子亮点按电子云的概率 |ψ|² 随机出现在不同位置（不是轨道运动）；出现快慢用「电子出现快慢」滑块调节，拉到最快时闪现残影叠加成类似电子云",
};

const ACTIONS_OPEN: [ActionSpec; 5] = [
    ACTION_COLLAPSE_OPEN,
    ActionSpec {
        id: ACTION_ORBITAL_1S,
        label: "1s 轨道（球形电子云）(1s orbital)",
        description: "电子云呈球形，电子最常出现在靠近原子核处（基态）",
    },
    ActionSpec {
        id: ACTION_ORBITAL_2S,
        label: "2s 轨道（两层电子云）(2s orbital)",
        description: "电子云分内层小云团和外层球形云，中间有径向节面（激发态）",
    },
    ActionSpec {
        id: ACTION_ORBITAL_2P,
        label: "2p 轨道（哑铃形电子云）(2p orbital)",
        description: "电子云呈沿竖直轴的哑铃形双叶（激发态）",
    },
    ACTION_SAMPLE_BUTTON,
];

const ACTIONS_RESTORE: [ActionSpec; 5] = [
    ACTION_COLLAPSE_RESTORE,
    ACTIONS_OPEN[1],
    ACTIONS_OPEN[2],
    ACTIONS_OPEN[3],
    ACTIONS_OPEN[4],
];

/// The quantum orbital shown on the right-hand side.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Orbital {
    /// 1s ground state: spherical cloud concentrated near the nucleus.
    #[default]
    OneS,
    /// 2s excited state: inner core + radial node + outer shell.
    TwoS,
    /// 2p excited state: two-lobe dumbbell along z.
    TwoP,
}

impl Orbital {
    /// Index into `HydrogenAtomSim::clouds` (and `active_actions` id).
    pub(crate) const fn index(self) -> usize {
        match self {
            Orbital::OneS => 0,
            Orbital::TwoS => 1,
            Orbital::TwoP => 2,
        }
    }

    /// Action id for the orbital button.
    pub(crate) const fn action_id(self) -> &'static str {
        match self {
            Orbital::OneS => ACTION_ORBITAL_1S,
            Orbital::TwoS => ACTION_ORBITAL_2S,
            Orbital::TwoP => ACTION_ORBITAL_2P,
        }
    }

    fn from_action_id(id: &str) -> Option<Self> {
        if id == ACTION_ORBITAL_1S {
            Some(Orbital::OneS)
        } else if id == ACTION_ORBITAL_2S {
            Some(Orbital::TwoS)
        } else if id == ACTION_ORBITAL_2P {
            Some(Orbital::TwoP)
        } else {
            None
        }
    }

    /// Short orbital label used in the main scene and inset.
    pub(crate) const fn short_label(self) -> &'static str {
        match self {
            Orbital::OneS => "1s 基态 (ground state)",
            Orbital::TwoS => "2s 激发态 (excited state)",
            Orbital::TwoP => "2p 哑铃形 (p orbital)",
        }
    }

    /// Readout value for the "quantum orbital" row.
    pub(crate) const fn readout_value(self) -> &'static str {
        match self {
            Orbital::OneS => "1s 基态 (1s ground state)",
            Orbital::TwoS => "2s 激发态 (2s excited state)",
            Orbital::TwoP => "2p 轨道 (2p orbital)",
        }
    }
}

fn smoothstep(x: f32) -> f32 {
    let t = if x.is_finite() {
        x.clamp(0.0, 1.0)
    } else {
        0.0
    };
    t * t * (3.0 - 2.0 * t)
}

/// One previous dynamic-electron appearance kept as a fading afterimage.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct SampleGhost {
    /// Local sampled cloud point.
    pub(crate) point: Vec3,
    /// Sampling clock value (seconds since sampling started) when it appeared.
    pub(crate) born_at: f64,
}

const RUTHERFORD_NORMAL: &str = "电子在确定的圆形轨道上绕核运动（像行星）";
const RUTHERFORD_COLLAPSING: &str = "经典电磁预言：电子加速辐射能量，螺旋坠向原子核…";
const RUTHERFORD_COLLAPSED: &str =
    "电子坠入原子核——卢瑟福模型解释不了原子稳定！（经典电磁预言崩塌）";
const QUANTUM_READOUT: &str = "电子没有确定轨道，只有电子云（概率分布）";
const ENERGY_READOUT: &str =
    "经典电磁：会连续辐射失去能量；量子力学：能量只能取分立的能级 (quantized energy levels)";
const SIZE_READOUT: &str = "电子云 ~10^-10 m (0.1 nm)；原子核 ~10^-15 m（约 1/100000）";

/// The hydrogen atom structure simulation.
pub struct HydrogenAtomSim {
    params: ParamSet,
    pub(crate) time: f64,
    pub(crate) orbital: Orbital,
    pub(crate) collapse_active: bool,
    pub(crate) collapse_time: f64,
    pub(crate) clouds: [Vec<Vec3>; 3],
    pub(crate) sample_electron: bool,
    pub(crate) sample_time: f64,
    pub(crate) sample_index: usize,
    /// Monotonic clock (seconds) while dynamic sampling is on.
    pub(crate) sample_clock: f64,
    /// Sampling-clock time when the current sampled point appeared.
    pub(crate) sample_born_at: f64,
    /// Previous appearances kept as fading afterimages (used at high speeds).
    pub(crate) sample_ghosts: VecDeque<SampleGhost>,
    rng: SimRng,
}

impl Default for HydrogenAtomSim {
    fn default() -> Self {
        Self::new()
    }
}

impl HydrogenAtomSim {
    /// Create the simulation with the 1s orbital selected and cached clouds.
    pub fn new() -> Self {
        let params = ParamSet::new(vec![ParamSpec {
            id: PARAM_APPEAR_RATE,
            label: "电子出现快慢 (appear speed)",
            description: "动态电子每隔多久按概率随机换一个出现位置：数值越大换得越快；默认 0.8 次/秒（约 1.25 秒一次），最慢 0.4 次/秒，最快 120 次/秒——速度很快时连续的闪现会留下残影、叠加成类似电子云的分布",
            min: APPEAR_RATE_MIN,
            max: APPEAR_RATE_MAX,
            default: APPEAR_RATE_DEFAULT,
            step: APPEAR_RATE_STEP,
            unit: "次/秒",
        }])
        .unwrap_or_default();
        Self {
            params,
            time: 0.0,
            orbital: Orbital::OneS,
            collapse_active: false,
            collapse_time: 0.0,
            clouds: [
                cloud::sample_cloud(Orbital::OneS),
                cloud::sample_cloud(Orbital::TwoS),
                cloud::sample_cloud(Orbital::TwoP),
            ],
            sample_electron: false,
            sample_time: 0.0,
            sample_index: 0,
            sample_clock: 0.0,
            sample_born_at: 0.0,
            sample_ghosts: VecDeque::new(),
            rng: SimRng::from_seed(0),
        }
    }

    /// Current appearance rate in appearances per second (clamped, finite).
    pub(crate) fn appear_rate(&self) -> f64 {
        self.params
            .get(PARAM_APPEAR_RATE)
            .filter(|value| value.is_finite())
            .map(|value| value.clamp(APPEAR_RATE_MIN, APPEAR_RATE_MAX))
            .unwrap_or(APPEAR_RATE_DEFAULT)
    }

    /// Seconds between two sampled electron positions.
    pub(crate) fn sample_period(&self) -> f64 {
        1.0 / self.appear_rate()
    }

    fn pick_sample_point(&mut self) {
        let len = self.clouds[self.orbital.index()].len();
        if len == 0 {
            self.sample_index = 0;
            return;
        }
        let pick = (self.rng.unit() * len as f64).floor() as usize;
        self.sample_index = pick.min(len - 1);
    }

    /// Phase 0..=1 within the current appearance cycle (0 when sampling is off).
    pub(crate) fn sample_phase(&self) -> f64 {
        if !self.sample_electron {
            return 0.0;
        }
        let period = self.sample_period();
        if !period.is_finite() || period <= 0.0 {
            return 0.0;
        }
        let t = if self.sample_time.is_finite() {
            self.sample_time.max(0.0)
        } else {
            0.0
        };
        (t % period) / period
    }

    /// Smooth visibility envelope 0..=1 for the dynamic electron: gentle fade-in,
    /// hold, then gentle fade-out (no hard flashing).
    pub(crate) fn sample_envelope(&self) -> f32 {
        if !self.sample_electron {
            return 0.0;
        }
        let phase = self.sample_phase() as f32;
        if !phase.is_finite() {
            return 0.0;
        }
        const FADE_IN: f32 = 0.18;
        const HOLD_END: f32 = 0.68;
        if phase < FADE_IN {
            smoothstep(phase / FADE_IN)
        } else if phase < HOLD_END {
            1.0
        } else {
            smoothstep(((1.0 - phase) / (1.0 - HOLD_END)).clamp(0.0, 1.0))
        }
    }

    /// Local sampled cloud point for the dynamic electron (None when off).
    pub(crate) fn sampled_cloud_point(&self) -> Option<Vec3> {
        if !self.sample_electron {
            return None;
        }
        self.cloud_points().get(self.sample_index).copied()
    }

    /// `(local point, envelope)` when the dynamic electron is visible.
    pub(crate) fn sampled_electron_visual(&self) -> Option<(Vec3, f32)> {
        let point = self.sampled_cloud_point()?;
        let envelope = self.sample_envelope();
        if !point.is_finite() || envelope <= 0.005 {
            return None;
        }
        Some((point, envelope))
    }

    /// Lifetime (seconds) of an afterimage dot for the current appearance
    /// rate. Slow rates show only the blinking electron (one appearance per
    /// period); faster rates let recent appearances linger so the rapid
    /// flashes accumulate into a cloud-like swarm.
    pub(crate) fn ghost_lifetime(&self) -> f64 {
        let rate = self.appear_rate();
        let period = 1.0 / rate;
        period.max(rate / APPEAR_RATE_MAX * GHOST_MAX_AGE)
    }

    /// Fading afterimages of previous appearances `(local point, envelope)`.
    pub(crate) fn sample_afterimages(&self) -> impl Iterator<Item = (Vec3, f32)> + '_ {
        let lifetime = self.ghost_lifetime();
        let clock = if self.sample_clock.is_finite() {
            self.sample_clock.max(0.0)
        } else {
            0.0
        };
        self.sample_ghosts.iter().filter_map(move |ghost| {
            if !self.sample_electron || !ghost.point.is_finite() {
                return None;
            }
            let age = clock - ghost.born_at;
            if !age.is_finite() || age < 0.0 || age >= lifetime || lifetime <= 0.0 {
                return None;
            }
            let x = (age / lifetime) as f32;
            let env = if x < 0.06 {
                smoothstep(x / 0.06)
            } else if x < 0.45 {
                1.0
            } else {
                smoothstep(((1.0 - x) / 0.55).clamp(0.0, 1.0))
            };
            let alpha = env * GHOST_INTENSITY;
            if alpha <= 0.005 {
                None
            } else {
                Some((ghost.point, alpha))
            }
        })
    }

    /// Drops afterimages that have faded out or exceed the hard cap.
    fn trim_ghosts(&mut self) {
        let lifetime = self.ghost_lifetime();
        let clock = if self.sample_clock.is_finite() {
            self.sample_clock.max(0.0)
        } else {
            0.0
        };
        while let Some(front) = self.sample_ghosts.front() {
            let age = clock - front.born_at;
            if !age.is_finite() || age < 0.0 || age >= lifetime {
                self.sample_ghosts.pop_front();
            } else {
                break;
            }
        }
        while self.sample_ghosts.len() > GHOST_MAX_COUNT {
            self.sample_ghosts.pop_front();
        }
    }

    /// Current cloud points for the selected orbital.
    pub(crate) fn cloud_points(&self) -> &[Vec3] {
        &self.clouds[self.orbital.index()]
    }

    /// Collapse progress in 0..=1 (0 when the classical collapse demo is off).
    pub(crate) fn collapse_progress(&self) -> f32 {
        if !self.collapse_active {
            return 0.0;
        }
        if !self.collapse_time.is_finite() {
            return 0.0;
        }
        (self.collapse_time / COLLAPSE_SECS).clamp(0.0, 1.0) as f32
    }

    fn rutherford_readout(&self) -> &'static str {
        if !self.collapse_active {
            RUTHERFORD_NORMAL
        } else if self.collapse_progress() >= 1.0 {
            RUTHERFORD_COLLAPSED
        } else {
            RUTHERFORD_COLLAPSING
        }
    }
}

impl Simulation for HydrogenAtomSim {
    fn metadata(&self) -> SimMetadata {
        METADATA
    }

    fn param_set(&self) -> &ParamSet {
        &self.params
    }

    fn param_set_mut(&mut self) -> &mut ParamSet {
        &mut self.params
    }

    fn reset(&mut self, seed: u64) {
        self.time = 0.0;
        self.orbital = Orbital::OneS;
        self.collapse_active = false;
        self.collapse_time = 0.0;
        self.sample_electron = false;
        self.sample_time = 0.0;
        self.sample_index = 0;
        self.sample_clock = 0.0;
        self.sample_born_at = 0.0;
        self.sample_ghosts.clear();
        self.rng = SimRng::from_seed(seed);
        let _ = self.params.set(PARAM_APPEAR_RATE, APPEAR_RATE_DEFAULT);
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
        if self.collapse_active {
            self.collapse_time += dt;
            if !self.collapse_time.is_finite() {
                self.collapse_time = 0.0;
            }
            self.collapse_time = self.collapse_time.min(COLLAPSE_SECS);
        }
        if self.sample_electron {
            self.sample_time += dt;
            self.sample_clock += dt;
            if !self.sample_time.is_finite() {
                self.sample_time = 0.0;
            }
            if !self.sample_clock.is_finite() {
                self.sample_clock = 0.0;
            }
            let period = self.sample_period();
            if self.sample_time >= period {
                let mut guard = 0;
                while self.sample_time >= period && guard < 64 {
                    self.sample_time -= period;
                    // The previous appearance stays behind as a faint afterimage.
                    if self.sample_electron
                        && let Some(point) = self.sampled_cloud_point()
                    {
                        self.sample_ghosts.push_back(SampleGhost {
                            point,
                            born_at: self.sample_born_at,
                        });
                    }
                    self.pick_sample_point();
                    self.sample_born_at = self.sample_clock - self.sample_time;
                    guard += 1;
                }
                if self.sample_time >= period {
                    self.sample_time %= period;
                    self.sample_born_at = self.sample_clock - self.sample_time;
                }
            }
            self.trim_ghosts();
        }
    }

    fn output(&self) -> SimOutput {
        let readouts = vec![
            Readout {
                label: "卢瑟福模型 (Rutherford)".to_owned(),
                value: self.rutherford_readout().to_owned(),
            },
            Readout {
                label: "量子力学模型 (quantum)".to_owned(),
                value: QUANTUM_READOUT.to_owned(),
            },
            Readout {
                label: "量子轨道 (orbital)".to_owned(),
                value: self.orbital.readout_value().to_owned(),
            },
            Readout {
                label: "能量观点 (energy)".to_owned(),
                value: ENERGY_READOUT.to_owned(),
            },
            Readout {
                label: "尺度 (size)".to_owned(),
                value: SIZE_READOUT.to_owned(),
            },
            Readout {
                label: "动态采样 (sampling)".to_owned(),
                value: if self.sample_electron {
                    format!(
                        "开启：电子按 |ψ|² 概率随机出现，每 {:.2} s 换一个位置（{:.1} 次/秒，平滑淡入淡出）",
                        self.sample_period(),
                        self.appear_rate()
                    )
                } else {
                    "关闭：点「动态电子：按概率随机出现」按钮，看电子按 |ψ|² 随机出现".to_owned()
                },
            },
        ];
        let mut scene = Scene3D::default();
        scene::add_atom_scene(self, &mut scene);
        SimOutput {
            scene,
            inset: Some(inset::build_inset(self)),
            chart: None,
            histogram: None,
            panels: Vec::new(),
            readouts,
        }
    }

    fn actions(&self) -> &[ActionSpec] {
        if self.collapse_active {
            &ACTIONS_RESTORE
        } else {
            &ACTIONS_OPEN
        }
    }

    fn trigger_action(&mut self, id: &str) -> Result<(), SimError> {
        if id == ACTION_COLLAPSE {
            if self.collapse_active {
                self.collapse_active = false;
                self.collapse_time = 0.0;
            } else {
                self.collapse_active = true;
                self.collapse_time = 0.0;
            }
            return Ok(());
        }
        if let Some(orbital) = Orbital::from_action_id(id) {
            self.orbital = orbital;
            if self.sample_electron {
                self.sample_time = 0.0;
                self.sample_born_at = self.sample_clock;
                self.sample_ghosts.clear();
                self.pick_sample_point();
            }
            return Ok(());
        }
        if id == ACTION_SAMPLE {
            self.sample_electron = !self.sample_electron;
            self.sample_time = 0.0;
            self.sample_clock = 0.0;
            self.sample_born_at = 0.0;
            self.sample_ghosts.clear();
            if self.sample_electron {
                self.pick_sample_point();
            }
            return Ok(());
        }
        Err(SimError::UnknownAction(id.to_owned()))
    }

    fn active_actions(&self) -> Vec<&'static str> {
        let mut active = vec![self.orbital.action_id()];
        if self.collapse_active {
            active.push(ACTION_COLLAPSE);
        }
        if self.sample_electron {
            active.push(ACTION_SAMPLE);
        }
        active
    }

    fn initial_view(&self) -> Option<CameraPreset> {
        Some(CameraPreset {
            yaw: 0.35,
            pitch: 0.25,
            distance: 36.0,
            target: Vec3::new(0.0, 0.0, 0.0),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::atomic::cloud::{CLOUD_POINTS, sample_cloud};

    fn make_sim() -> HydrogenAtomSim {
        let mut sim = HydrogenAtomSim::new();
        sim.reset(7);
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

    const RUTHERFORD_LABEL: &str = "卢瑟福模型 (Rutherford)";
    const QUANTUM_LABEL: &str = "量子力学模型 (quantum)";
    const ORBITAL_LABEL: &str = "量子轨道 (orbital)";
    const ENERGY_LABEL: &str = "能量观点 (energy)";
    const SIZE_LABEL: &str = "尺度 (size)";
    const SAMPLING_LABEL: &str = "动态采样 (sampling)";
    const SAMPLING_OFF_VALUE: &str =
        "关闭：点「动态电子：按概率随机出现」按钮，看电子按 |ψ|² 随机出现";

    #[test]
    fn default_readouts_actions_and_active_actions_are_pinned() {
        let sim = make_sim();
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
                (RUTHERFORD_LABEL, RUTHERFORD_NORMAL),
                (QUANTUM_LABEL, QUANTUM_READOUT),
                (ORBITAL_LABEL, "1s 基态 (1s ground state)"),
                (ENERGY_LABEL, ENERGY_READOUT),
                (SIZE_LABEL, SIZE_READOUT),
                (SAMPLING_LABEL, SAMPLING_OFF_VALUE),
            ]
        );
        let specs = sim.param_set().specs();
        assert_eq!(specs.len(), 1);
        assert_eq!(specs[0].id, "appear_rate");
        assert_eq!(specs[0].label, "电子出现快慢 (appear speed)");
        assert_eq!(specs[0].min, APPEAR_RATE_MIN);
        assert_eq!(specs[0].max, APPEAR_RATE_MAX);
        assert_eq!(specs[0].default, APPEAR_RATE_DEFAULT);
        assert_eq!(specs[0].step, APPEAR_RATE_STEP);
        assert_eq!(specs[0].unit, "次/秒");
        assert_eq!(sim.param_set().get(PARAM_APPEAR_RATE), Some(0.8));
        assert_eq!(sim.orbital, Orbital::OneS);
        assert!(!sim.collapse_active);
        assert!(!sim.sample_electron);
        assert_eq!(sim.collapse_progress(), 0.0);
        assert_eq!(sim.active_actions(), vec!["orbital_1s"]);
        assert_eq!(sim.actions().len(), 5);
        let ids: Vec<&str> = sim.actions().iter().map(|a| a.id).collect();
        assert_eq!(
            ids,
            vec![
                "collapse",
                "orbital_1s",
                "orbital_2s",
                "orbital_2p",
                "sample_electron"
            ]
        );
        assert_eq!(
            sim.actions()[0].label,
            "经典预言：电子坍缩 (classical collapse)"
        );
        assert_eq!(sim.actions()[1].label, "1s 轨道（球形电子云）(1s orbital)");
        assert_eq!(sim.actions()[2].label, "2s 轨道（两层电子云）(2s orbital)");
        assert_eq!(
            sim.actions()[3].label,
            "2p 轨道（哑铃形电子云）(2p orbital)"
        );
        assert_eq!(
            sim.actions()[4].label,
            "动态电子：按概率随机出现 (dynamic electron)"
        );
        let mut expected_scene = Scene3D::default();
        scene::add_atom_scene(&sim, &mut expected_scene);
        assert_eq!(output.scene, expected_scene);
        assert_eq!(output.inset, Some(inset::build_inset(&sim)));
        assert_eq!(output.chart, None);
        assert_eq!(output.histogram, None);
        assert!(output.panels.is_empty());
    }

    #[test]
    fn orbital_buttons_switch_cloud_and_readouts() {
        let mut sim = make_sim();
        let cases = [
            ("orbital_2s", Orbital::TwoS, "2s 激发态 (2s excited state)"),
            ("orbital_2p", Orbital::TwoP, "2p 轨道 (2p orbital)"),
            ("orbital_1s", Orbital::OneS, "1s 基态 (1s ground state)"),
        ];
        for (id, orbital, value) in cases {
            sim.trigger_action(id).expect("switch orbital");
            assert_eq!(sim.orbital, orbital);
            assert_eq!(sim.active_actions(), vec![id]);
            let output = sim.output();
            assert_eq!(readout(&output, ORBITAL_LABEL), value);
            assert_eq!(sim.cloud_points(), sim.clouds[orbital.index()].as_slice());
        }
        // Clicking the already-selected orbital is a harmless no-op.
        sim.trigger_action("orbital_1s")
            .expect("same orbital no-op");
        assert_eq!(sim.orbital, Orbital::OneS);
        assert_eq!(sim.active_actions(), vec!["orbital_1s"]);
    }

    #[test]
    fn collapse_toggles_three_readout_stages_and_restores() {
        let mut sim = make_sim();
        sim.trigger_action("collapse").expect("open collapse");
        assert!(sim.collapse_active);
        assert_eq!(sim.collapse_time, 0.0);
        assert_eq!(sim.active_actions(), vec!["orbital_1s", "collapse"]);
        assert_eq!(sim.actions()[0].label, "恢复稳定轨道 (restore orbit)");
        assert_eq!(
            readout(&sim.output(), RUTHERFORD_LABEL),
            RUTHERFORD_COLLAPSING
        );

        // Halfway through the collapse animation.
        for _ in 0..24 {
            sim.step(0.05);
        }
        assert!((sim.collapse_progress() - 0.5).abs() < 1e-5);
        assert!((sim.collapse_time - 1.2).abs() < 1e-9);
        assert_eq!(
            readout(&sim.output(), RUTHERFORD_LABEL),
            RUTHERFORD_COLLAPSING
        );

        // Reaching the nucleus completes the collapse and saturates.
        for _ in 0..40 {
            sim.step(0.05);
        }
        assert_eq!(sim.collapse_progress(), 1.0);
        assert_eq!(sim.collapse_time, COLLAPSE_SECS);
        assert_eq!(
            readout(&sim.output(), RUTHERFORD_LABEL),
            RUTHERFORD_COLLAPSED
        );
        // Switching orbitals during collapse keeps the collapse running.
        sim.trigger_action("orbital_2p").expect("switch orbital");
        assert_eq!(sim.active_actions(), vec!["orbital_2p", "collapse"]);
        assert_eq!(sim.collapse_progress(), 1.0);

        // Toggling the collapse off restores the stable orbit.
        sim.trigger_action("collapse").expect("restore orbit");
        assert!(!sim.collapse_active);
        assert_eq!(sim.collapse_time, 0.0);
        assert_eq!(sim.collapse_progress(), 0.0);
        assert_eq!(sim.active_actions(), vec!["orbital_2p"]);
        assert_eq!(
            sim.actions()[0].label,
            "经典预言：电子坍缩 (classical collapse)"
        );
        assert_eq!(readout(&sim.output(), RUTHERFORD_LABEL), RUTHERFORD_NORMAL);
    }

    #[test]
    fn unknown_action_is_rejected_without_mutating_state() {
        let mut sim = make_sim();
        assert!(matches!(
            sim.trigger_action("nope"),
            Err(SimError::UnknownAction(message)) if message == "nope"
        ));
        assert_eq!(sim.orbital, Orbital::OneS);
        assert!(!sim.collapse_active);
        assert_eq!(sim.active_actions(), vec!["orbital_1s"]);
    }

    #[test]
    fn reset_step_and_non_finite_dt_are_safe() {
        let mut sim = make_sim();
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 0.0, -0.5] {
            sim.step(bad);
        }
        assert_eq!(sim.time, 0.0);
        assert_eq!(sim.collapse_time, 0.0);
        sim.step(1e9);
        assert!((sim.time - 0.05).abs() < 1e-12);
        sim.step(0.02);
        assert!((sim.time - 0.07).abs() < 1e-12);

        sim.trigger_action("orbital_2s").expect("select 2s");
        sim.trigger_action("collapse").expect("collapse on");
        sim.trigger_action("sample_electron").expect("sample on");
        sim.param_set_mut()
            .set(PARAM_APPEAR_RATE, 2.0)
            .expect("set speed");
        sim.step(0.05);
        sim.step(0.05);
        assert!(sim.collapse_time > 0.0);
        assert!(sim.sample_electron);

        sim.reset(99);
        assert_eq!(sim.time, 0.0);
        assert_eq!(sim.orbital, Orbital::OneS);
        assert!(!sim.collapse_active);
        assert!(!sim.sample_electron);
        assert_eq!(sim.sample_time, 0.0);
        assert_eq!(
            sim.param_set().get(PARAM_APPEAR_RATE),
            Some(APPEAR_RATE_DEFAULT)
        );
        assert_eq!(sim.collapse_time, 0.0);
        assert_eq!(sim.active_actions(), vec!["orbital_1s"]);
        sim.step(f64::MAX);
        assert!((sim.time - 0.05).abs() < 1e-12);

        // Non-finite collapse_time must not leak into progress or readouts.
        sim.collapse_active = true;
        sim.collapse_time = f64::NAN;
        assert_eq!(sim.collapse_progress(), 0.0);
        assert_eq!(
            readout(&sim.output(), RUTHERFORD_LABEL),
            RUTHERFORD_COLLAPSING
        );
        sim.collapse_time = f64::INFINITY;
        assert_eq!(sim.collapse_progress(), 0.0);
    }

    #[test]
    fn clouds_are_cached_deterministic_and_distinct() {
        let a = HydrogenAtomSim::new();
        let b = HydrogenAtomSim::new();
        assert_eq!(a.clouds, b.clouds);
        assert_eq!(a.clouds[0], sample_cloud(Orbital::OneS));
        assert_eq!(a.clouds[1], sample_cloud(Orbital::TwoS));
        assert_eq!(a.clouds[2], sample_cloud(Orbital::TwoP));
        for cloud in &a.clouds {
            assert_eq!(cloud.len(), CLOUD_POINTS);
            assert!(cloud.iter().all(|p| p.is_finite()));
        }
        assert_ne!(a.clouds[0], a.clouds[1]);
        assert_ne!(a.clouds[0], a.clouds[2]);
        assert_ne!(a.clouds[1], a.clouds[2]);
        // reset keeps the same cached cloud samples.
        let mut c = make_sim();
        c.trigger_action("orbital_2p").expect("2p");
        c.reset(1);
        assert_eq!(c.orbital, Orbital::OneS);
        assert_eq!(c.clouds, a.clouds);
        assert_eq!(c.cloud_points(), a.clouds[0].as_slice());
    }

    #[test]
    fn dynamic_sample_action_toggles_readout_and_active_actions() {
        let mut sim = make_sim();
        sim.trigger_action("sample_electron")
            .expect("turn sampling on");
        assert!(sim.sample_electron);
        assert_eq!(sim.sample_time, 0.0);
        assert_eq!(sim.active_actions(), vec!["orbital_1s", "sample_electron"]);
        let output = sim.output();
        assert_eq!(
            readout(&output, SAMPLING_LABEL),
            "开启：电子按 |ψ|² 概率随机出现，每 1.25 s 换一个位置（0.8 次/秒，平滑淡入淡出）"
        );
        assert!(sim.sampled_cloud_point().is_some());
        assert_eq!(sim.sample_envelope(), 0.0, "phase 0 starts invisible");

        // Toggling off clears the marker and readout.
        sim.trigger_action("sample_electron")
            .expect("turn sampling off");
        assert!(!sim.sample_electron);
        assert_eq!(sim.sample_time, 0.0);
        assert_eq!(sim.sample_envelope(), 0.0);
        assert!(sim.sampled_cloud_point().is_none());
        assert!(sim.sampled_electron_visual().is_none());
        assert_eq!(sim.active_actions(), vec!["orbital_1s"]);
        assert_eq!(readout(&sim.output(), SAMPLING_LABEL), SAMPLING_OFF_VALUE);

        // Sampling and collapse can be on together; order: orbital, collapse, sample.
        let mut both = make_sim();
        both.trigger_action("collapse").expect("collapse");
        both.trigger_action("sample_electron").expect("sample");
        assert_eq!(
            both.active_actions(),
            vec!["orbital_1s", "collapse", "sample_electron"]
        );
    }

    #[test]
    fn appearance_envelope_is_smooth_and_speed_slider_changes_period() {
        let mut sim = make_sim();
        sim.trigger_action("sample_electron").expect("sample on");
        // Default 0.8/s -> 1.25 s period; envelope rises, holds, fades out.
        assert!((sim.sample_period() - 1.25).abs() < 1e-12);
        assert_eq!(sim.sample_envelope(), 0.0);
        let mut previous = sim.sample_envelope();
        let mut peak = 0.0_f32;
        let mut max_step = 0.0_f32;
        for _ in 0..25 {
            sim.step(0.05);
            let env = sim.sample_envelope();
            assert!((0.0..=1.0).contains(&env));
            max_step = max_step.max((env - previous).abs());
            previous = env;
            peak = peak.max(env);
        }
        assert!((peak - 1.0).abs() < 1e-6, "peak {peak}");
        assert!(
            max_step < 0.4,
            "envelope should fade gently, max step {max_step}"
        );
        // Phase in the hold window shows the electron fully.
        sim.sample_time = 0.625;
        assert_eq!(sim.sample_envelope(), 1.0);
        assert!(sim.sampled_electron_visual().is_some());
        // Near the end of the period it fades out smoothly toward 0.
        sim.sample_time = 1.24;
        assert!(sim.sample_envelope() < 0.05);

        // Slider controls the period and clamps to [0.4, 120.0] appearances/s.
        assert_eq!(sim.param_set_mut().set(PARAM_APPEAR_RATE, 2.0), Ok(2.0));
        assert!((sim.sample_period() - 0.5).abs() < 1e-12);
        assert_eq!(
            sim.param_set_mut()
                .set(PARAM_APPEAR_RATE, APPEAR_RATE_MAX + 50.0),
            Ok(APPEAR_RATE_MAX)
        );
        assert!((sim.sample_period() - 1.0 / APPEAR_RATE_MAX).abs() < 1e-12);
        assert_eq!(sim.param_set_mut().set(PARAM_APPEAR_RATE, 0.0), Ok(0.4));
        assert!((sim.sample_period() - 2.5).abs() < 1e-12);
        assert_eq!(
            readout(&sim.output(), SAMPLING_LABEL),
            "开启：电子按 |ψ|² 概率随机出现，每 2.50 s 换一个位置（0.4 次/秒，平滑淡入淡出）"
        );
        assert!(matches!(
            sim.param_set_mut().set(PARAM_APPEAR_RATE, f64::NAN),
            Err(SimError::NonFiniteValue { .. })
        ));
    }

    #[test]
    fn sampled_electron_uses_cloud_points_deterministically() {
        let mut a = make_sim();
        let mut b = make_sim();
        a.trigger_action("sample_electron").expect("a sample");
        b.trigger_action("sample_electron").expect("b sample");
        assert_eq!(a.sample_index, b.sample_index);
        let first_point = a.sampled_cloud_point().expect("point");
        assert!(
            a.cloud_points().contains(&first_point),
            "sampled point must come from the |ψ|² cloud"
        );
        // Fast slider (2/s): advance across several periods and collect positions.
        a.param_set_mut().set(PARAM_APPEAR_RATE, 2.0).expect("fast");
        b.param_set_mut().set(PARAM_APPEAR_RATE, 2.0).expect("fast");
        let mut seen = vec![a.sample_index];
        for _ in 0..60 {
            a.step(0.05);
            b.step(0.05);
            assert_eq!(a.sample_time, b.sample_time);
            assert_eq!(a.sample_index, b.sample_index);
            let point = a.sampled_cloud_point().expect("point");
            assert!(a.cloud_points().contains(&point));
            if !seen.contains(&a.sample_index) {
                seen.push(a.sample_index);
            }
        }
        assert!(seen.len() > 1, "electron should move to new sampled points");
        // Slow slider (0.4/s): 0.5 s is still within the first appearance.
        let mut slow = make_sim();
        slow.trigger_action("sample_electron").expect("slow sample");
        slow.param_set_mut()
            .set(PARAM_APPEAR_RATE, APPEAR_RATE_MIN)
            .expect("slow");
        let start_index = slow.sample_index;
        for _ in 0..10 {
            slow.step(0.05);
        }
        assert_eq!(slow.sample_index, start_index);
        assert!((slow.sample_time - 0.5).abs() < 1e-9);

        // Different reset seeds give different sample sequences.
        let mut c = make_sim();
        let mut d = HydrogenAtomSim::new();
        d.reset(8);
        c.trigger_action("sample_electron").expect("c sample");
        d.trigger_action("sample_electron").expect("d sample");
        c.param_set_mut().set(PARAM_APPEAR_RATE, 2.0).expect("fast");
        d.param_set_mut().set(PARAM_APPEAR_RATE, 2.0).expect("fast");
        let mut differs = false;
        for _ in 0..80 {
            c.step(0.05);
            d.step(0.05);
            if c.sample_index != d.sample_index {
                differs = true;
            }
        }
        assert!(differs, "different seeds should sample different points");
    }

    #[test]
    fn dynamic_sampling_handles_orbital_switch_and_non_finite_inputs() {
        let mut sim = make_sim();
        sim.trigger_action("sample_electron").expect("sample on");
        for _ in 0..20 {
            sim.step(0.05);
        }
        sim.trigger_action("orbital_2p").expect("switch to 2p");
        // Switching orbitals picks a fresh 2p cloud point and restarts the fade.
        assert_eq!(sim.sample_time, 0.0);
        let point = sim.sampled_cloud_point().expect("2p point");
        assert!(sim.clouds[Orbital::TwoP.index()].contains(&point));
        // Non-finite dt and corrupted sample_time cannot poison the envelope.
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 0.0, -1.0] {
            sim.step(bad);
        }
        sim.sample_time = f64::NAN;
        assert_eq!(sim.sample_phase(), 0.0);
        assert_eq!(sim.sample_envelope(), 0.0);
        assert!(sim.sampled_electron_visual().is_none());
        sim.sample_time = f64::INFINITY;
        assert_eq!(sim.sample_phase(), 0.0);
        // A huge finite sample_time wraps cleanly and stays finite.
        sim.sample_time = 1.0e6;
        sim.step(0.05);
        assert!(sim.sample_time.is_finite());
        assert!((0.0..1.0).contains(&sim.sample_phase()));
        let _ = sim.output();
    }

    #[test]
    fn ghost_lifetime_grows_with_appearance_speed() {
        let mut sim = make_sim();
        sim.trigger_action("sample_electron").expect("sample on");
        assert!(
            (sim.ghost_lifetime() - 1.25).abs() < 1e-9,
            "default 0.8/s keeps only the current appearance visible"
        );
        sim.param_set_mut()
            .set(PARAM_APPEAR_RATE, 2.0)
            .expect("2/s");
        assert!((sim.ghost_lifetime() - 0.5).abs() < 1e-9);
        sim.param_set_mut()
            .set(PARAM_APPEAR_RATE, 60.0)
            .expect("60/s");
        assert!((sim.ghost_lifetime() - 1.5).abs() < 1e-9);
        sim.param_set_mut()
            .set(PARAM_APPEAR_RATE, APPEAR_RATE_MAX)
            .expect("max");
        assert!((sim.ghost_lifetime() - GHOST_MAX_AGE).abs() < 1e-9);
    }

    #[test]
    fn fast_sampling_accumulates_afterimages_like_a_cloud() {
        // Slow default rate: previous appearances never accumulate.
        let mut slow = make_sim();
        slow.trigger_action("sample_electron").expect("slow sample");
        for _ in 0..30 {
            slow.step(0.05);
        }
        assert!(
            slow.sample_ghosts.len() <= 1 && slow.sample_afterimages().count() <= 1,
            "slow rate shows at most one fading afterimage"
        );

        // Fastest rate: hundreds of recent cloud points linger as afterimages.
        let mut fast = make_sim();
        fast.trigger_action("sample_electron").expect("fast sample");
        fast.param_set_mut()
            .set(PARAM_APPEAR_RATE, APPEAR_RATE_MAX)
            .expect("max rate");
        for _ in 0..60 {
            fast.step(0.05);
        }
        let afterimages: Vec<(Vec3, f32)> = fast.sample_afterimages().collect();
        assert!(
            afterimages.len() > 200,
            "max rate should leave a cloud-like swarm: {} afterimages",
            afterimages.len()
        );
        assert!(afterimages.len() <= GHOST_MAX_COUNT);
        let cloud = fast.cloud_points();
        for (point, envelope) in &afterimages {
            assert!(
                cloud.contains(point),
                "afterimage must come from the |ψ|² cloud points"
            );
            assert!(
                envelope.is_finite() && *envelope > 0.0 && *envelope <= GHOST_INTENSITY + 1e-6,
                "afterimage envelope out of range: {envelope}"
            );
        }

        // Same seed and speed produce identical afterimages.
        let mut twin = HydrogenAtomSim::new();
        twin.reset(7);
        twin.trigger_action("sample_electron").expect("twin sample");
        twin.param_set_mut()
            .set(PARAM_APPEAR_RATE, APPEAR_RATE_MAX)
            .expect("max rate");
        for _ in 0..60 {
            twin.step(0.05);
        }
        assert_eq!(fast.sample_ghosts, twin.sample_ghosts);

        // Switching orbitals clears the afterimages of the old orbital.
        fast.trigger_action("orbital_2p").expect("switch to 2p");
        assert!(fast.sample_ghosts.is_empty());
        assert_eq!(fast.sample_afterimages().count(), 0);
    }

    #[test]
    fn metadata_and_initial_view_match_the_plan() {
        let sim = make_sim();
        let metadata = sim.metadata();
        assert_eq!(metadata, METADATA);
        assert_eq!(metadata.id, "hydrogen_atom");
        assert_eq!(
            metadata.title,
            "原子结构：氢原子 (Atomic Structure: Hydrogen Atom)"
        );
        assert_eq!(metadata.subject, Subject::Physics);
        assert_eq!(metadata.branch, "原子物理 (Atomic Physics)");
        assert_eq!(
            metadata.tags,
            &[
                "原子结构 (atomic structure)",
                "卢瑟福模型 (Rutherford model)",
                "电子云 (electron cloud)",
                "量子力学 (quantum mechanics)",
            ]
        );
        assert!(metadata.summary.contains("卢瑟福"));
        assert!(metadata.summary.contains("电子云"));
        assert!(metadata.hint.contains("1s / 2s / 2p"));
        assert!(metadata.hint.contains("坍缩"));
        assert!(metadata.note.contains("氢原子"));
        assert!(metadata.note.contains("行星模型"));
        assert!(metadata.note.contains("电子云"));
        assert!(metadata.note.contains("1s"));
        assert!(metadata.note.contains("2s"));
        assert!(metadata.note.contains("2p"));
        assert!(metadata.note.contains("能级"));
        assert!(metadata.note.contains("教学简化"));
        assert!(metadata.note.contains("原子核"));
        assert!(metadata.summary.contains("动态电子"));
        assert!(metadata.hint.contains("电子出现快慢"));
        assert!(metadata.note.contains("动态电子"));
        assert!(metadata.note.contains("0.8 次/秒"));
        assert!(metadata.note.contains("测量"));
        assert!(metadata.canvas_hint.contains("旋转视角"));

        let view = sim.initial_view().expect("initial view");
        assert!((view.yaw - 0.35).abs() < 1e-6, "yaw {}", view.yaw);
        assert!((view.pitch - 0.25).abs() < 1e-6, "pitch {}", view.pitch);
        assert!(
            (view.distance - 36.0).abs() < 1e-6,
            "distance {}",
            view.distance
        );
        assert_eq!(view.target, Vec3::new(0.0, 0.0, 0.0));

        let entry = descriptor();
        assert_eq!(entry.metadata, METADATA);
        let fresh = (entry.factory)();
        assert_eq!(fresh.metadata(), METADATA);
        let output = fresh.output();
        assert_eq!(readout(&output, ORBITAL_LABEL), "1s 基态 (1s ground state)");
        assert!(!output.scene.spheres.is_empty());
        assert!(output.inset.is_some());
        assert_eq!(output.chart, None);
    }
}
