//! Water molecule (H₂O) electron structure with dynamic electrons.
//!
//! Ten electrons of one water molecule appear at random positions inside
//! their own probability regions (like the dynamic electron of the hydrogen
//! atom simulation) and fade in and out. The shared speed slider controls how
//! often each electron jumps to a new position (0.4–120 per second); the
//! faster it goes, the longer afterimages stay behind, until the colored
//! dots blend into electron-cloud-like swarms.
//!
//! Colors are user-pinned: H electrons white; O inner-shell (1s²) yellow;
//! O bonding (shared with H) red; the four non-bonding lone-pair electrons
//! blue, green, gray and purple.

mod cloud;
mod scene;

use std::collections::VecDeque;

use sci_core::{
    ActionSpec, CameraPreset, ParamSet, ParamSpec, Readout, Rgba, Scene3D, SimError, SimMetadata,
    SimOutput, SimRng, Simulation, Subject, Vec3,
};

use crate::SimDescriptor;
use cloud::{ELECTRON_CLOUD, electron_colors};

pub(crate) const METADATA: SimMetadata = SimMetadata {
    id: "water_molecule",
    title: "分子结构：水分子 (Water Molecule)",
    subject: Subject::Chemistry,
    branch: "分子结构 (Molecular Structure)",
    tags: &[
        "水分子 (water molecule)",
        "共价键 (covalent bond)",
        "孤对电子 (lone pair)",
        "动态电子 (dynamic electrons)",
    ],
    summary: "水分子 H₂O 的 10 个电子按各自概率区域动态闪现：氢的电子白色（2 个）、氧内层 2 个（一黄一青）、氧成键 2 个红色、氧孤对 4 个蓝/绿/灰/紫；参考氢原子的动态电子模型，电子随机闪现并留下渐隐残影，用「电子出现速度」滑块调节（0.4–120 次/秒，默认 120）；点「演示结合过程」可看 2 个氢原子和 1 个氧原子各自带着动态电子云靠近，结合成 H₂O 后电子云形状从原子云变形成成键区和孤对区（过程中电子云一直动态闪现）。",
    hint: "拖动旋转 3D 视角；10 个电子在各自区域随机闪现，用「电子出现速度」滑块调速（默认最快，残影叠成电子云）；「显示静态电子云」看同色静态云图；「显示原子泡泡」显示 3 个透明泡泡（默认隐藏）；「演示结合过程」看 2H + O 靠近并结合、电子云形状改变；「暂停动画」冻结画面，「重新开始」清空残影。右侧图例标出每种颜色代表哪个电子。",
    note: "小知识：水分子 H₂O 由 1 个氧原子和 2 个氢原子组成，呈 V 形弯曲，H–O–H 键角约 104.5°。氧原子有 8 个电子：内层 2 个（1s²）紧靠氧核（一黄一青，便于区分两个内层电子，不参与成键）；外层 6 个中，2 个分别与两个氢原子的电子配成 2 对共用电子对，形成两条 O–H 共价键（图中氧的成键电子标红色，氢的电子标白色）；剩下 4 个是两对孤对电子（不参与成键），分别用蓝/绿和灰/紫标出，指向氧背对两个氢的一侧（四面体方向）。整个分子共 10 个电子（H 2 + O 8 = 10），电子带负电、原子核带正电，所以分子整体呈电中性。画面参考水的三态里的经典水分子模型（一个大球粘两个小球），点「显示原子泡泡」可显示 1 个透明蓝色大泡泡包住氧原子、2 个透明白色小泡泡包住氢原子（默认隐藏），泡泡是半透明的，可以透过它看到里面的原子核和动态电子。动态电子：每个电子按自己的概率区域随机抽位置，平滑淡入、停留、再淡出；速度越快残影保留越久，最快 120 次/秒时各色残影叠加成类似电子云的分布——这只是示意「电子在原子核外各处出现的概率」，不是电子的运动轨迹。点「显示静态电子云」会把每个电子的整个概率区域画成同色的静态点云图（蓝/绿共用孤对叶 1、灰/紫共用孤对叶 2、两个内层电子（黄/青）共用内层云，各自按点分色），再点一次隐藏；静态图和动态电子颜色完全一致。点「演示结合过程」会先显示独立的 2 个氢原子和 1 个氧原子（各自带动态电子云：氢的白色电子云呈球形；氧内层黄/青色、外层成键红色与孤对蓝/绿/灰/紫电子云围绕氧核），然后两个氢原子沿最终 O–H 方向带着电子云靠近氧原子（约 8 秒），接近时电子云逐渐重叠、重新排列：氢的白色球形云和氧的红色成键云伸长合并成 O–H 键区的共用电子对，孤对电子云向下拉长成两片孤对叶，最终变成稳定的 H₂O 分子；整个过程中 10 个电子一直是动态闪现的（不是静态图）。教学简化：电子区域（内层球、成键椭圆、孤对叶）是示意性的概率区域，不是精确的波函数计算；原子核尺寸画大了；键角 104.5° 取真实水分子的实验值。",
    canvas_hint: "Shift/右键拖拽旋转视角 · 滚轮缩放 · 双击复位",
};

/// Catalog entry for the water molecule simulation.
pub fn descriptor() -> SimDescriptor {
    SimDescriptor {
        metadata: METADATA,
        factory: || Box::new(WaterMoleculeSim::new()),
    }
}

const ACTION_PAUSE: &str = "pause";
const ACTION_RESTART: &str = "restart";
const ACTION_CLOUD: &str = "toggle_cloud";
const ACTION_BUBBLE: &str = "toggle_bubbles";
const ACTION_FORMATION: &str = "formation";

/// Slider id for how often each dynamic electron appears at a new point.
pub(crate) const PARAM_APPEAR_RATE: &str = "appear_rate";
/// Slowest allowed appearance rate (appearances per second).
pub(crate) const APPEAR_RATE_MIN: f64 = 0.4;
/// Fastest allowed appearance rate.
pub(crate) const APPEAR_RATE_MAX: f64 = 120.0;
/// Default appearance rate in appearances per second (user request: 120/s).
pub(crate) const APPEAR_RATE_DEFAULT: f64 = 120.0;
/// Slider step for the appearance rate.
pub(crate) const APPEAR_RATE_STEP: f64 = 0.1;
/// Longest lifetime (seconds) of a fading afterimage at the fastest rate.
pub(crate) const GHOST_MAX_AGE: f64 = 3.0;
/// Hard cap on retained afterimage dots per electron.
pub(crate) const GHOST_MAX_COUNT: usize = 48;
/// Peak opacity of an afterimage relative to the current electron.
pub(crate) const GHOST_INTENSITY: f32 = 0.55;
/// Duration (seconds) of the formation story (2H + O → H₂O).
pub(crate) const FORMATION_SECS: f64 = 8.0;

const ACTION_RESTART_SPEC: ActionSpec = ActionSpec {
    id: ACTION_RESTART,
    label: "重新开始 (restart)",
    description: "清除所有电子的残影并重新开始随机闪现（同时恢复动画）",
};

const ACTION_PAUSE_RUNNING: ActionSpec = ActionSpec {
    id: ACTION_PAUSE,
    label: "暂停动画 (pause)",
    description: "暂停动态电子动画，冻结当前画面",
};

const ACTION_PAUSE_PAUSED: ActionSpec = ActionSpec {
    id: ACTION_PAUSE,
    label: "继续动画 (resume)",
    description: "继续动态电子动画，电子按各自概率区域继续随机闪现",
};

const ACTION_CLOUD_SHOW: ActionSpec = ActionSpec {
    id: ACTION_CLOUD,
    label: "显示静态电子云 (show static cloud)",
    description: "显示每个电子的静态概率云图（颜色与动态电子一致；只是概率分布示意，不是电子轨迹）",
};

const ACTION_CLOUD_HIDE: ActionSpec = ActionSpec {
    id: ACTION_CLOUD,
    label: "隐藏静态电子云 (hide static cloud)",
    description: "隐藏静态概率电子云图，只看动态电子闪现",
};

const ACTION_BUBBLE_SHOW: ActionSpec = ActionSpec {
    id: ACTION_BUBBLE,
    label: "显示原子泡泡 (show bubbles)",
    description: "显示包住氧原子和两个氢原子的 3 个透明泡泡（参考水的三态经典水分子「大球粘两个小球」模型）",
};

const ACTION_BUBBLE_HIDE: ActionSpec = ActionSpec {
    id: ACTION_BUBBLE,
    label: "隐藏原子泡泡 (hide bubbles)",
    description: "隐藏 3 个透明原子泡泡，只看原子核和电子",
};

const ACTION_FORMATION_START: ActionSpec = ActionSpec {
    id: ACTION_FORMATION,
    label: "演示结合过程：2H + O → H₂O (formation process)",
    description: "播放约 8 秒的过程：2 个氢原子（带动态电子云）靠近氧原子（带动态电子云），结合后电子云形状改变成 O–H 键区和孤对区（过程中电子云一直动态闪现）",
};

const ACTION_FORMATION_EXIT: ActionSpec = ActionSpec {
    id: ACTION_FORMATION,
    label: "退出结合演示 (exit formation)",
    description: "退出结合过程演示，回到结合完成的水分子画面",
};

const FORMULA_READOUT: &str = "H₂O（1 个氧 + 2 个氢）";
const ELECTRON_COUNT_READOUT: &str = "10 个：H 2 + O 8";
const DISTRIBUTION_READOUT: &str = "O 内层 2（黄/青）· 成键 2 红 · 孤对 4（蓝/绿/灰/紫）；H 2 白";
const BOND_ANGLE_READOUT: &str = "H–O–H = 104.5°（V 形弯曲分子）";
const PAUSED_READOUT: &str = "已暂停：点「继续动画」恢复";
const FORMATION_LABEL: &str = "结合过程 (formation)";
const FORMATION_IDLE_READOUT: &str =
    "未演示：当前为结合完成的水分子（点「演示结合过程」看 2H + O → H₂O）";
const FORMATION_STAGE_1: &str = "阶段 1/4：独立的 2 个氢原子 + 1 个氧原子，各自带动态电子云";
const FORMATION_STAGE_2: &str = "阶段 2/4：2 个氢原子带着电子云靠近氧原子";
const FORMATION_STAGE_3: &str = "阶段 3/4：电子云重叠并重新排列（形成 O–H 共用电子对）";
const FORMATION_STAGE_4: &str = "阶段 4/4：结合成 H₂O，电子云变成成键区和孤对区";
const FORMATION_COMPLETE: &str =
    "结合完成：2H + O → H₂O（键角 104.5°；点「退出结合演示」或「重新开始」重放）";

/// One previous dynamic-electron appearance kept as a fading afterimage.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct SampleGhost {
    /// World-space point inside the electron's region cloud.
    pub(crate) point: Vec3,
    /// Sampling clock value (seconds since the last reset/restart) when it appeared.
    pub(crate) born_at: f64,
}

/// One dynamic electron: its region cloud, color, phase and afterimages.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct DynamicElectron {
    /// Index into the seven region clouds.
    pub(crate) cloud: usize,
    /// Pinned display color.
    pub(crate) color: Rgba,
    /// Seconds elapsed inside the current appearance cycle.
    pub(crate) sample_time: f64,
    /// Sampling-clock time when the current point appeared.
    pub(crate) born_at: f64,
    /// Index of the current point inside its region cloud.
    pub(crate) point_index: usize,
    /// Recent previous points, oldest first.
    pub(crate) ghosts: VecDeque<SampleGhost>,
}

/// Model state of the water molecule simulation.
pub struct WaterMoleculeSim {
    params: ParamSet,
    clouds: [Vec<Vec3>; 7],
    /// Isolated-atom (start) clouds for the formation story, one per electron.
    start_clouds: [Vec<Vec3>; 10],
    /// The ten electrons (order pinned by `ELECTRON_CLOUD` / `electron_colors`).
    pub(crate) electrons: [DynamicElectron; 10],
    /// Monotonic sampling clock (seconds); frozen while paused.
    pub(crate) sample_clock: f64,
    /// Whether the dynamic electron animation is paused.
    pub(crate) paused: bool,
    /// Whether the static probability electron clouds are shown (button).
    pub(crate) show_static_cloud: bool,
    /// Whether the three translucent atom bubbles are shown (button, off by default).
    pub(crate) show_bubbles: bool,
    /// Whether the 2H + O → H₂O formation story is being shown.
    pub(crate) formation_active: bool,
    /// Elapsed seconds of the formation story (clamped to `FORMATION_SECS`).
    pub(crate) formation_time: f64,
    /// Current action buttons (labels flip with pause / cloud / bubble / formation state).
    action_list: [ActionSpec; 5],
    rng: SimRng,
}

impl Default for WaterMoleculeSim {
    fn default() -> Self {
        Self::new()
    }
}

impl WaterMoleculeSim {
    /// Create the simulation with deterministic region clouds and electrons.
    pub fn new() -> Self {
        let params = ParamSet::new(vec![ParamSpec {
            id: PARAM_APPEAR_RATE,
            label: "电子出现速度 (appear speed)",
            description: "数值越大闪现越快（默认 120 次/秒）；速度越快残影越多，最快时叠成类似电子云。",
            min: APPEAR_RATE_MIN,
            max: APPEAR_RATE_MAX,
            default: APPEAR_RATE_DEFAULT,
            step: APPEAR_RATE_STEP,
            unit: "次/秒",
        }])
        .unwrap_or_default();
        let clouds = cloud::build_region_clouds();
        let start_clouds = cloud::build_start_clouds();
        let colors = electron_colors();
        let electrons = std::array::from_fn(|index| DynamicElectron {
            cloud: ELECTRON_CLOUD[index],
            color: colors[index],
            sample_time: 0.0,
            born_at: 0.0,
            point_index: 0,
            ghosts: VecDeque::new(),
        });
        let mut sim = Self {
            params,
            clouds,
            start_clouds,
            electrons,
            sample_clock: 0.0,
            paused: false,
            show_static_cloud: false,
            show_bubbles: false,
            formation_active: false,
            formation_time: 0.0,
            action_list: [
                ACTION_PAUSE_RUNNING,
                ACTION_RESTART_SPEC,
                ACTION_CLOUD_SHOW,
                ACTION_BUBBLE_SHOW,
                ACTION_FORMATION_START,
            ],
            rng: SimRng::from_seed(0),
        };
        sim.reset(0);
        sim
    }

    /// Current appearance rate in appearances per second (clamped, finite).
    pub(crate) fn appear_rate(&self) -> f64 {
        self.params
            .get(PARAM_APPEAR_RATE)
            .filter(|value| value.is_finite())
            .map(|value| value.clamp(APPEAR_RATE_MIN, APPEAR_RATE_MAX))
            .unwrap_or(APPEAR_RATE_DEFAULT)
    }

    /// Seconds between two appearances of the same electron.
    pub(crate) fn sample_period(&self) -> f64 {
        1.0 / self.appear_rate()
    }

    /// Lifetime (seconds) of an afterimage for the current appearance rate.
    ///
    /// Slow rates keep only the current appearance (lifetime = one period, so
    /// the previous point has already expired when it is pushed). Faster rates
    /// let recent appearances linger, capped so each electron keeps at most
    /// [`GHOST_MAX_COUNT`] smoothly fading dots.
    pub(crate) fn ghost_lifetime(&self) -> f64 {
        ghost_lifetime(self.appear_rate())
    }

    /// The region-cloud points an electron (0..10) samples.
    #[cfg(test)]
    pub(crate) fn electron_cloud_points(&self, electron: usize) -> &[Vec3] {
        let cloud = ELECTRON_CLOUD.get(electron).copied().unwrap_or(0);
        self.clouds.get(cloud).map(Vec::as_slice).unwrap_or(&[])
    }

    /// Linear progress (0..=1) of the formation story; 1 when not active.
    pub(crate) fn formation_progress(&self) -> f32 {
        if !self.formation_active {
            return 1.0;
        }
        if !self.formation_time.is_finite() {
            return 0.0;
        }
        (self.formation_time / FORMATION_SECS).clamp(0.0, 1.0) as f32
    }

    /// Eased 0→1 mix used to move hydrogens and morph electron clouds.
    pub(crate) fn morph(&self) -> f32 {
        cloud::formation_mix(self.formation_progress())
    }

    /// Morphed world position of electron `index`'s current cloud point.
    fn electron_point(&self, index: usize) -> Option<Vec3> {
        let electron = self.electrons.get(index)?;
        let end = *self.clouds.get(electron.cloud)?.get(electron.point_index)?;
        if !end.is_finite() {
            return None;
        }
        let mix = self.morph();
        if mix >= 1.0 {
            return Some(end);
        }
        let Some(&start) = self
            .start_clouds
            .get(index)
            .and_then(|cloud| cloud.get(electron.point_index))
        else {
            return Some(end);
        };
        if !start.is_finite() {
            return Some(end);
        }
        Some(start + (end - start) * mix)
    }

    /// Clears every electron's afterimage queue.
    fn clear_ghosts(&mut self) {
        for electron in &mut self.electrons {
            electron.ghosts.clear();
        }
    }

    /// Static probability-cloud dots `(point, color)` for the toggle button.
    /// Colors match the dynamic electrons exactly. When two electrons share a
    /// region cloud (inner yellow pair, blue/green lobe, gray/purple lobe) the
    /// cloud's points are split deterministically between their colors.
    pub(crate) fn static_cloud_visuals(&self) -> Vec<(Vec3, Rgba)> {
        if !self.show_static_cloud {
            return Vec::new();
        }
        let mut dots = Vec::new();
        for (index, electron) in self.electrons.iter().enumerate() {
            let Some(points) = self.clouds.get(electron.cloud) else {
                continue;
            };
            let sharing = self
                .electrons
                .iter()
                .filter(|other| other.cloud == electron.cloud)
                .count()
                .max(1);
            let slot = self.electrons[..index]
                .iter()
                .filter(|other| other.cloud == electron.cloud)
                .count();
            let mix = self.morph();
            for (point_index, point) in points.iter().enumerate() {
                if sharing > 1 && point_index % sharing != slot {
                    continue;
                }
                if !point.is_finite() {
                    continue;
                }
                let morphed = if mix >= 1.0 {
                    *point
                } else if let Some(&start) = self
                    .start_clouds
                    .get(index)
                    .and_then(|cloud| cloud.get(point_index))
                    && start.is_finite()
                {
                    start + (*point - start) * mix
                } else {
                    *point
                };
                dots.push((morphed, electron.color));
            }
        }
        dots
    }

    /// Current sampled electron positions `(point, envelope, color)`.
    pub(crate) fn sampled_visuals(&self) -> Vec<(Vec3, f32, Rgba)> {
        let period = self.sample_period();
        let mut visuals = Vec::with_capacity(self.electrons.len());
        if !period.is_finite() || period <= 0.0 {
            return visuals;
        }
        for (index, electron) in self.electrons.iter().enumerate() {
            let Some(point) = self.electron_point(index) else {
                continue;
            };
            if !electron.sample_time.is_finite() {
                continue;
            }
            let phase = ((electron.sample_time.max(0.0) % period) / period) as f32;
            let envelope = cycle_envelope(phase);
            if envelope > 0.005 {
                visuals.push((point, envelope, electron.color));
            }
        }
        visuals
    }

    /// Fading afterimages of recent appearances `(point, envelope, color)`.
    pub(crate) fn afterimages(&self) -> Vec<(Vec3, f32, Rgba)> {
        let lifetime = self.ghost_lifetime();
        let clock = safe_clock(self.sample_clock);
        let mut ghosts = Vec::new();
        if !lifetime.is_finite() || lifetime <= 0.0 {
            return ghosts;
        }
        for electron in &self.electrons {
            for ghost in &electron.ghosts {
                if !ghost.point.is_finite() {
                    continue;
                }
                let age = clock - ghost.born_at;
                if !age.is_finite() || age < 0.0 || age >= lifetime {
                    continue;
                }
                let x = (age / lifetime) as f32;
                let alpha = ghost_envelope(x) * GHOST_INTENSITY;
                if alpha > 0.005 {
                    ghosts.push((ghost.point, alpha, electron.color));
                }
            }
        }
        ghosts
    }

    /// Picks a fresh cloud point for electron `index` using `self.rng`.
    fn pick_point(&mut self, index: usize) {
        let Some(electron) = self.electrons.get(index) else {
            return;
        };
        let len = self.clouds.get(electron.cloud).map(Vec::len).unwrap_or(0);
        let pick = if len == 0 {
            0
        } else {
            ((self.rng.unit() * len as f64).floor() as usize).min(len - 1)
        };
        if let Some(electron) = self.electrons.get_mut(index) {
            electron.point_index = pick;
        }
    }

    /// Resets all electron timers to staggered random phases and picks fresh points.
    fn initialize_electrons(&mut self) {
        let period = self.sample_period();
        let clock = safe_clock(self.sample_clock);
        for index in 0..self.electrons.len() {
            let offset = self.rng.range(0.0, period);
            self.pick_point(index);
            if let Some(electron) = self.electrons.get_mut(index) {
                electron.sample_time = offset;
                electron.born_at = clock - offset;
                electron.ghosts.clear();
            }
        }
    }

    /// Drops afterimages that faded out or exceed the per-electron cap.
    fn trim_ghosts(&mut self, index: usize, lifetime: f64) {
        let clock = safe_clock(self.sample_clock);
        let Some(electron) = self.electrons.get_mut(index) else {
            return;
        };
        while let Some(front) = electron.ghosts.front() {
            let age = clock - front.born_at;
            if !age.is_finite() || age < 0.0 || age >= lifetime {
                electron.ghosts.pop_front();
            } else {
                break;
            }
        }
        while electron.ghosts.len() > GHOST_MAX_COUNT {
            electron.ghosts.pop_front();
        }
    }

    /// Clears afterimages, restarts the clock and resumes the animation.
    /// While the formation story is active it also replays from the start.
    fn restart_animation(&mut self) {
        self.paused = false;
        self.sample_clock = 0.0;
        if self.formation_active {
            self.formation_time = 0.0;
        }
        self.initialize_electrons();
        self.rebuild_actions();
    }

    /// Refreshes the action-button labels for the current toggle states.
    fn rebuild_actions(&mut self) {
        self.action_list = [
            if self.paused {
                ACTION_PAUSE_PAUSED
            } else {
                ACTION_PAUSE_RUNNING
            },
            ACTION_RESTART_SPEC,
            if self.show_static_cloud {
                ACTION_CLOUD_HIDE
            } else {
                ACTION_CLOUD_SHOW
            },
            if self.show_bubbles {
                ACTION_BUBBLE_HIDE
            } else {
                ACTION_BUBBLE_SHOW
            },
            if self.formation_active {
                ACTION_FORMATION_EXIT
            } else {
                ACTION_FORMATION_START
            },
        ];
    }

    fn formation_readout(&self) -> &'static str {
        if !self.formation_active {
            return FORMATION_IDLE_READOUT;
        }
        let p = self.formation_progress();
        if p < 0.15 {
            FORMATION_STAGE_1
        } else if p < 0.50 {
            FORMATION_STAGE_2
        } else if p < 0.85 {
            FORMATION_STAGE_3
        } else if p < 1.0 {
            FORMATION_STAGE_4
        } else {
            FORMATION_COMPLETE
        }
    }

    fn sampling_readout(&self) -> String {
        if self.paused {
            PAUSED_READOUT.to_owned()
        } else {
            format!(
                "运行中：每个电子每 {:.2} s 随机闪现一次（{:.1} 次/秒，速度越快残影越多）",
                self.sample_period(),
                self.appear_rate()
            )
        }
    }
}

/// Afterimage lifetime (seconds) for a given appearance rate.
pub(crate) fn ghost_lifetime(rate: f64) -> f64 {
    let rate = if rate.is_finite() {
        rate.clamp(APPEAR_RATE_MIN, APPEAR_RATE_MAX)
    } else {
        APPEAR_RATE_DEFAULT
    };
    let period = 1.0 / rate;
    let by_rate = rate / APPEAR_RATE_MAX * GHOST_MAX_AGE;
    let by_cap = GHOST_MAX_COUNT as f64 / rate;
    period.max(by_rate.min(by_cap))
}

fn safe_clock(clock: f64) -> f64 {
    if clock.is_finite() {
        clock.max(0.0)
    } else {
        0.0
    }
}

fn smoothstep(x: f32) -> f32 {
    let t = x.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Smooth visibility envelope 0..=1 within one appearance cycle (fade in 18%,
/// hold to 68%, fade out 32%).
fn cycle_envelope(phase: f32) -> f32 {
    const FADE_IN: f32 = 0.18;
    const HOLD_END: f32 = 0.68;
    let phase = if phase.is_finite() {
        phase.clamp(0.0, 1.0)
    } else {
        0.0
    };
    if phase < FADE_IN {
        smoothstep(phase / FADE_IN)
    } else if phase < HOLD_END {
        1.0
    } else {
        smoothstep(((1.0 - phase) / (1.0 - HOLD_END)).clamp(0.0, 1.0))
    }
}

/// Fading envelope 0..=1 of an afterimage at normalized age `x = age / lifetime`.
fn ghost_envelope(x: f32) -> f32 {
    let x = if x.is_finite() {
        x.clamp(0.0, 1.0)
    } else {
        1.0
    };
    if x < 0.06 {
        smoothstep(x / 0.06)
    } else if x < 0.45 {
        1.0
    } else {
        smoothstep(((1.0 - x) / 0.55).clamp(0.0, 1.0))
    }
}

impl Simulation for WaterMoleculeSim {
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
        self.paused = false;
        self.show_static_cloud = false;
        self.show_bubbles = false;
        self.formation_active = false;
        self.formation_time = 0.0;
        self.sample_clock = 0.0;
        self.rng = SimRng::from_seed(seed);
        let _ = self.params.set(PARAM_APPEAR_RATE, APPEAR_RATE_DEFAULT);
        self.initialize_electrons();
        self.rebuild_actions();
    }

    fn step(&mut self, dt: f64) {
        if !dt.is_finite() || dt <= 0.0 || self.paused {
            return;
        }
        let dt = dt.min(0.05);
        self.sample_clock = safe_clock(self.sample_clock + dt);
        if self.formation_active {
            let next = if self.formation_time.is_finite() {
                self.formation_time + dt
            } else {
                dt
            };
            self.formation_time = next.clamp(0.0, FORMATION_SECS);
        }
        let period = self.sample_period();
        if !period.is_finite() || period <= 0.0 {
            return;
        }
        let lifetime = self.ghost_lifetime();
        for index in 0..self.electrons.len() {
            let electron = &mut self.electrons[index];
            electron.sample_time = if electron.sample_time.is_finite() {
                electron.sample_time + dt
            } else {
                dt
            };
            if electron.sample_time >= period {
                let mut guard = 0;
                while self.electrons[index].sample_time >= period && guard < 64 {
                    self.electrons[index].sample_time -= period;
                    if let Some(point) = self.electron_point(index) {
                        let born_at = self.electrons[index].born_at;
                        self.electrons[index]
                            .ghosts
                            .push_back(SampleGhost { point, born_at });
                    }
                    self.pick_point(index);
                    let remaining = self.electrons[index].sample_time;
                    self.electrons[index].born_at = self.sample_clock - remaining;
                    guard += 1;
                }
                if self.electrons[index].sample_time >= period {
                    let remaining = self.electrons[index].sample_time % period;
                    self.electrons[index].sample_time = remaining;
                    self.electrons[index].born_at = self.sample_clock - remaining;
                }
            }
            self.trim_ghosts(index, lifetime);
        }
    }

    fn output(&self) -> SimOutput {
        let readouts = vec![
            Readout {
                label: "分子式 (formula)".to_owned(),
                value: FORMULA_READOUT.to_owned(),
            },
            Readout {
                label: "电子总数 (electrons)".to_owned(),
                value: ELECTRON_COUNT_READOUT.to_owned(),
            },
            Readout {
                label: "电子分布 (distribution)".to_owned(),
                value: DISTRIBUTION_READOUT.to_owned(),
            },
            Readout {
                label: "键角 (bond angle)".to_owned(),
                value: BOND_ANGLE_READOUT.to_owned(),
            },
            Readout {
                label: "动态采样 (sampling)".to_owned(),
                value: self.sampling_readout(),
            },
            Readout {
                label: FORMATION_LABEL.to_owned(),
                value: self.formation_readout().to_owned(),
            },
        ];
        let mut scene = Scene3D::default();
        scene::add_molecule_scene(self, &mut scene);
        SimOutput {
            scene,
            inset: None,
            chart: None,
            histogram: None,
            panels: Vec::new(),
            readouts,
        }
    }

    fn actions(&self) -> &[ActionSpec] {
        &self.action_list
    }

    fn trigger_action(&mut self, id: &str) -> Result<(), SimError> {
        if id == ACTION_PAUSE {
            self.paused = !self.paused;
            self.rebuild_actions();
            return Ok(());
        }
        if id == ACTION_RESTART {
            self.restart_animation();
            return Ok(());
        }
        if id == ACTION_CLOUD {
            self.show_static_cloud = !self.show_static_cloud;
            self.rebuild_actions();
            return Ok(());
        }
        if id == ACTION_BUBBLE {
            self.show_bubbles = !self.show_bubbles;
            self.rebuild_actions();
            return Ok(());
        }
        if id == ACTION_FORMATION {
            self.formation_active = !self.formation_active;
            self.formation_time = 0.0;
            self.clear_ghosts();
            self.rebuild_actions();
            return Ok(());
        }
        Err(SimError::UnknownAction(id.to_owned()))
    }

    fn active_actions(&self) -> Vec<&'static str> {
        let mut active = Vec::new();
        if self.paused {
            active.push(ACTION_PAUSE);
        }
        if self.show_static_cloud {
            active.push(ACTION_CLOUD);
        }
        if self.show_bubbles {
            active.push(ACTION_BUBBLE);
        }
        if self.formation_active {
            active.push(ACTION_FORMATION);
        }
        active
    }

    fn initial_view(&self) -> Option<CameraPreset> {
        Some(CameraPreset {
            yaw: 0.45,
            pitch: 0.16,
            distance: 36.0,
            target: Vec3::new(0.0, 0.0, 0.8),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::water_molecule::cloud::{COLOR_ELECTRON_H, REGION_POINTS};

    fn make_sim() -> WaterMoleculeSim {
        let mut sim = WaterMoleculeSim::new();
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

    const FORMULA_LABEL: &str = "分子式 (formula)";
    const COUNT_LABEL: &str = "电子总数 (electrons)";
    const DIST_LABEL: &str = "电子分布 (distribution)";
    const ANGLE_LABEL: &str = "键角 (bond angle)";
    const SAMPLING_LABEL: &str = "动态采样 (sampling)";

    #[test]
    fn metadata_and_initial_view_are_pinned() {
        let sim = make_sim();
        let metadata = sim.metadata();
        assert_eq!(metadata.id, "water_molecule");
        assert_eq!(metadata.title, "分子结构：水分子 (Water Molecule)");
        assert_eq!(metadata.subject, Subject::Chemistry);
        assert_eq!(metadata.branch, "分子结构 (Molecular Structure)");
        assert!(metadata.summary.contains("10 个电子"));
        assert!(metadata.hint.contains("电子出现速度"));
        assert!(metadata.note.contains("104.5°"));
        assert!(metadata.note.contains("10 个电子"));
        assert!(metadata.note.contains("教学简化"));
        let view = sim.initial_view().expect("initial view");
        assert!((view.yaw - 0.45).abs() < 1e-6);
        assert!((view.pitch - 0.16).abs() < 1e-6);
        assert!((view.distance - 36.0).abs() < 1e-6);
        assert_eq!(view.target, Vec3::new(0.0, 0.0, 0.8));
    }

    #[test]
    fn default_readouts_actions_and_param_are_pinned() {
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
                (FORMULA_LABEL, FORMULA_READOUT),
                (COUNT_LABEL, ELECTRON_COUNT_READOUT),
                (DIST_LABEL, DISTRIBUTION_READOUT),
                (ANGLE_LABEL, BOND_ANGLE_READOUT),
                (
                    SAMPLING_LABEL,
                    "运行中：每个电子每 0.01 s 随机闪现一次（120.0 次/秒，速度越快残影越多）"
                ),
                (FORMATION_LABEL, FORMATION_IDLE_READOUT),
            ]
        );
        assert!(output.inset.is_none());
        assert!(output.chart.is_none());
        assert!(output.histogram.is_none());
        assert!(output.panels.is_empty());

        let specs = sim.param_set().specs();
        assert_eq!(specs.len(), 1);
        assert_eq!(specs[0].id, "appear_rate");
        assert_eq!(specs[0].label, "电子出现速度 (appear speed)");
        assert_eq!(specs[0].min, APPEAR_RATE_MIN);
        assert_eq!(specs[0].max, APPEAR_RATE_MAX);
        assert_eq!(specs[0].default, APPEAR_RATE_DEFAULT);
        assert_eq!(specs[0].step, APPEAR_RATE_STEP);
        assert_eq!(specs[0].unit, "次/秒");
        assert_eq!(
            sim.param_set().get(PARAM_APPEAR_RATE),
            Some(APPEAR_RATE_DEFAULT)
        );
        assert_eq!(APPEAR_RATE_DEFAULT, 120.0);

        assert_eq!(sim.actions().len(), 5);
        assert_eq!(sim.actions()[0].id, "pause");
        assert_eq!(sim.actions()[0].label, "暂停动画 (pause)");
        assert_eq!(sim.actions()[1].id, "restart");
        assert_eq!(sim.actions()[1].label, "重新开始 (restart)");
        assert_eq!(sim.actions()[2].id, "toggle_cloud");
        assert_eq!(sim.actions()[2].label, "显示静态电子云 (show static cloud)");
        assert_eq!(sim.actions()[3].id, "toggle_bubbles");
        assert_eq!(sim.actions()[3].label, "显示原子泡泡 (show bubbles)");
        assert_eq!(sim.actions()[4].id, "formation");
        assert_eq!(
            sim.actions()[4].label,
            "演示结合过程：2H + O → H₂O (formation process)"
        );
        assert!(sim.active_actions().is_empty());
        assert!(!sim.paused);
        assert!(!sim.show_static_cloud);
        assert!(!sim.show_bubbles);
        assert!(!sim.formation_active);
        assert_eq!(sim.formation_progress(), 1.0);
        assert!(sim.static_cloud_visuals().is_empty());
    }

    #[test]
    fn pause_freezes_clock_points_ghosts_and_readout() {
        let mut sim = make_sim();
        sim.param_set_mut()
            .set(PARAM_APPEAR_RATE, APPEAR_RATE_MAX)
            .expect("max rate");
        for _ in 0..30 {
            sim.step(0.05);
        }
        assert!(sim.afterimages().len() > 100);
        let before_clock = sim.sample_clock;
        let before_visuals = sim.sampled_visuals();
        let before_ghosts = sim.afterimages();
        let before_indices: Vec<usize> = sim.electrons.iter().map(|e| e.point_index).collect();

        sim.trigger_action("pause").expect("pause");
        assert!(sim.paused);
        assert_eq!(sim.active_actions(), vec!["pause"]);
        assert_eq!(sim.actions()[0].label, "继续动画 (resume)");
        assert_eq!(readout(&sim.output(), SAMPLING_LABEL), PAUSED_READOUT);

        for _ in 0..20 {
            sim.step(0.05);
        }
        assert_eq!(sim.sample_clock, before_clock);
        assert_eq!(sim.sampled_visuals(), before_visuals);
        assert_eq!(sim.afterimages(), before_ghosts);
        let indices: Vec<usize> = sim.electrons.iter().map(|e| e.point_index).collect();
        assert_eq!(indices, before_indices);

        // Speed changes while paused still wait; resuming uses the new rate.
        sim.param_set_mut()
            .set(PARAM_APPEAR_RATE, 0.4)
            .expect("slow");
        sim.step(0.05);
        assert_eq!(sim.sample_clock, before_clock);
        sim.trigger_action("pause").expect("resume");
        assert!(!sim.paused);
        assert!(sim.active_actions().is_empty());
        assert_eq!(sim.actions()[0].label, "暂停动画 (pause)");
        let fresh = readout(&sim.output(), SAMPLING_LABEL).to_owned();
        assert!(fresh.contains("运行中"), "readout {fresh}");
        assert!(fresh.contains("0.4 次/秒"), "readout {fresh}");
        sim.step(0.05);
        assert!(sim.sample_clock > before_clock);
    }

    #[test]
    fn restart_clears_ghosts_and_resumes_even_when_paused() {
        let mut sim = make_sim();
        sim.param_set_mut()
            .set(PARAM_APPEAR_RATE, APPEAR_RATE_MAX)
            .expect("max rate");
        for _ in 0..40 {
            sim.step(0.05);
        }
        assert!(sim.afterimages().len() > 100);
        sim.trigger_action("pause").expect("pause");
        assert!(sim.paused);
        sim.trigger_action("restart").expect("restart");
        assert!(!sim.paused);
        assert_eq!(sim.sample_clock, 0.0);
        assert!(sim.electrons.iter().all(|e| e.ghosts.is_empty()));
        assert!(sim.afterimages().is_empty());
        assert!(sim.sampled_visuals().iter().all(|(_, env, _)| *env <= 1.0));
        assert_eq!(
            sim.param_set().get(PARAM_APPEAR_RATE),
            Some(APPEAR_RATE_MAX)
        );
        sim.step(0.05);
        assert!(sim.sample_clock > 0.0);
    }

    #[test]
    fn reset_unknown_action_and_non_finite_dt_are_safe() {
        let mut sim = make_sim();
        sim.trigger_action("pause").expect("pause");
        sim.param_set_mut()
            .set(PARAM_APPEAR_RATE, 60.0)
            .expect("60");
        for _ in 0..10 {
            sim.step(0.05);
        }
        assert!(matches!(
            sim.trigger_action("bogus"),
            Err(SimError::UnknownAction(_))
        ));
        sim.trigger_action("toggle_cloud").expect("cloud on");
        sim.trigger_action("toggle_bubbles").expect("bubbles on");
        sim.trigger_action("formation").expect("formation on");
        sim.reset(9);
        assert!(!sim.paused);
        assert!(!sim.show_static_cloud);
        assert!(!sim.show_bubbles);
        assert!(!sim.formation_active);
        assert_eq!(sim.formation_time, 0.0);
        assert_eq!(sim.sample_clock, 0.0);
        assert_eq!(
            sim.param_set().get(PARAM_APPEAR_RATE),
            Some(APPEAR_RATE_DEFAULT)
        );
        assert!(sim.afterimages().is_empty());
        assert!(sim.active_actions().is_empty());

        let before = (sim.sample_clock, sim.sampled_visuals());
        sim.step(f64::NAN);
        sim.step(f64::INFINITY);
        sim.step(-1.0);
        sim.step(0.0);
        assert_eq!((sim.sample_clock, sim.sampled_visuals()), before);

        // Corrupting the internal timers must not leak NaN into geometry.
        sim.sample_clock = f64::NAN;
        sim.electrons[0].sample_time = f64::NAN;
        sim.electrons[1].born_at = f64::NAN;
        sim.step(0.05);
        assert!(sim.sample_clock.is_finite());
        for (point, env, _) in sim.sampled_visuals() {
            assert!(point.is_finite() && env.is_finite());
        }
        for (point, env, _) in sim.afterimages() {
            assert!(point.is_finite() && env.is_finite());
        }
    }

    #[test]
    fn ghost_lifetime_matches_speed_and_cap() {
        assert!((ghost_lifetime(0.8) - 1.25).abs() < 1e-9);
        assert!((ghost_lifetime(2.0) - 0.5).abs() < 1e-9);
        assert!((ghost_lifetime(30.0) - 0.75).abs() < 1e-9);
        assert!((ghost_lifetime(60.0) - 0.8).abs() < 1e-9);
        assert!((ghost_lifetime(APPEAR_RATE_MAX) - 0.4).abs() < 1e-9);
        assert!((ghost_lifetime(f64::NAN) - 0.4).abs() < 1e-9);
        // Out-of-range rates clamp like the param set.
        assert!((ghost_lifetime(999.0) - 0.4).abs() < 1e-9);
        assert!((ghost_lifetime(0.01) - 2.5).abs() < 1e-9);
    }

    #[test]
    fn slow_rate_shows_no_accumulated_ghosts() {
        let mut sim = make_sim();
        // Default speed is now 120/s; switch to 0.8/s for the slow case.
        assert_eq!(sim.param_set().get(PARAM_APPEAR_RATE), Some(120.0));
        sim.param_set_mut()
            .set(PARAM_APPEAR_RATE, 0.8)
            .expect("slow rate");
        for _ in 0..80 {
            sim.step(0.05);
        }
        assert!(
            sim.afterimages().is_empty(),
            "slow speed must not accumulate afterimages: {}",
            sim.afterimages().len()
        );
        for electron in &sim.electrons {
            assert!(electron.ghosts.len() <= 1);
        }
        // At least some electrons are visible at any moment (staggered phases).
        assert!(!sim.sampled_visuals().is_empty());
    }

    #[test]
    fn fast_rate_accumulates_afterimages_from_each_electrons_own_region() {
        let mut sim = make_sim();
        sim.param_set_mut()
            .set(PARAM_APPEAR_RATE, APPEAR_RATE_MAX)
            .expect("max rate");
        for _ in 0..60 {
            sim.step(0.05);
        }
        let ghosts = sim.afterimages();
        assert!(
            ghosts.len() > 300,
            "max speed should fill colored cloud swarms: {}",
            ghosts.len()
        );
        assert!(ghosts.len() <= 10 * GHOST_MAX_COUNT);
        for (point, env, color) in &ghosts {
            assert!(point.is_finite());
            assert!(
                env.is_finite() && *env > 0.0 && *env <= GHOST_INTENSITY + 1e-6,
                "ghost envelope out of range: {env}"
            );
            assert!(
                sim.electrons.iter().any(|e| e.color == *color
                    && sim
                        .electron_cloud_points(
                            sim.electrons.iter().position(|x| x == e).unwrap_or(0)
                        )
                        .contains(point)),
                "ghost must come from its own region cloud"
            );
        }
        for electron in &sim.electrons {
            assert!(
                electron.ghosts.len() > 20 && electron.ghosts.len() <= GHOST_MAX_COUNT,
                "electron ghosts {}",
                electron.ghosts.len()
            );
            for ghost in &electron.ghosts {
                assert!(sim.clouds[electron.cloud].contains(&ghost.point));
            }
        }
    }

    #[test]
    fn same_seed_produces_identical_dynamics_and_other_seed_differs() {
        let mut a = WaterMoleculeSim::new();
        a.reset(11);
        let mut b = WaterMoleculeSim::new();
        b.reset(11);
        let mut c = WaterMoleculeSim::new();
        c.reset(12);
        for _ in 0..40 {
            for sim in [&mut a, &mut b, &mut c] {
                sim.param_set_mut()
                    .set(PARAM_APPEAR_RATE, APPEAR_RATE_MAX)
                    .expect("fast");
                sim.step(0.05);
            }
        }
        assert_eq!(a.electrons, b.electrons);
        assert_eq!(a.sampled_visuals(), b.sampled_visuals());
        assert_eq!(a.afterimages(), b.afterimages());
        assert_ne!(a.electrons, c.electrons);
    }

    #[test]
    fn every_electron_uses_a_cloud_with_region_points() {
        let sim = make_sim();
        for index in 0..10 {
            let cloud = sim.electron_cloud_points(index);
            assert_eq!(cloud.len(), REGION_POINTS, "electron {index}");
            let electron = &sim.electrons[index];
            let point = cloud.get(electron.point_index).expect("current point");
            assert!(
                sim.sampled_visuals()
                    .iter()
                    .any(|(p, _, col)| p == point && *col == electron.color)
                    || cycle_envelope(
                        ((electron.sample_time.max(0.0) % sim.sample_period())
                            / sim.sample_period()) as f32
                    ) <= 0.005
            );
        }
        assert_eq!(sim.electrons.len(), 10);
        assert_eq!(sim.electrons[0].color, COLOR_ELECTRON_H);
    }

    #[test]
    fn static_cloud_toggle_uses_the_same_colors_as_dynamic_electrons() {
        let mut sim = make_sim();
        assert!(!sim.show_static_cloud);
        assert!(sim.static_cloud_visuals().is_empty());
        sim.trigger_action("toggle_cloud").expect("show");
        assert!(sim.show_static_cloud);
        assert_eq!(sim.active_actions(), vec!["toggle_cloud"]);
        assert_eq!(sim.actions()[2].label, "隐藏静态电子云 (hide static cloud)");
        let dots = sim.static_cloud_visuals();
        assert_eq!(dots.len(), 1400);
        for (point, color) in &dots {
            assert!(point.is_finite());
            assert!(
                sim.electrons.iter().any(|electron| electron.color == *color
                    && sim
                        .electron_cloud_points(
                            sim.electrons
                                .iter()
                                .position(|e| e == electron)
                                .unwrap_or(0)
                        )
                        .contains(point)),
                "static cloud dot must use a dynamic electron color and its region cloud"
            );
        }
        let count = |color: Rgba| dots.iter().filter(|(_, c)| *c == color).count();
        assert_eq!(count(cloud::COLOR_ELECTRON_H), 400);
        assert_eq!(count(cloud::COLOR_ELECTRON_INNER), 100);
        assert_eq!(count(cloud::COLOR_ELECTRON_INNER_CYAN), 100);
        assert_eq!(count(cloud::COLOR_ELECTRON_BOND), 400);
        assert_eq!(count(cloud::COLOR_ELECTRON_BLUE), 100);
        assert_eq!(count(cloud::COLOR_ELECTRON_GREEN), 100);
        assert_eq!(count(cloud::COLOR_ELECTRON_GRAY), 100);
        assert_eq!(count(cloud::COLOR_ELECTRON_PURPLE), 100);

        // Static toggle is independent from pause and survives restart.
        sim.trigger_action("pause").expect("pause");
        assert_eq!(sim.active_actions(), vec!["pause", "toggle_cloud"]);
        sim.trigger_action("restart").expect("restart");
        assert!(sim.show_static_cloud);
        assert!(!sim.paused);
        sim.trigger_action("toggle_cloud").expect("hide");
        assert!(!sim.show_static_cloud);
        assert!(sim.static_cloud_visuals().is_empty());
        assert_eq!(sim.actions()[2].label, "显示静态电子云 (show static cloud)");
    }

    #[test]
    fn bubble_toggle_starts_hidden_and_is_independent_from_other_toggles() {
        let mut sim = make_sim();
        assert!(!sim.show_bubbles);
        sim.trigger_action("toggle_bubbles").expect("show bubbles");
        assert!(sim.show_bubbles);
        assert_eq!(sim.active_actions(), vec!["toggle_bubbles"]);
        assert_eq!(sim.actions()[3].label, "隐藏原子泡泡 (hide bubbles)");
        sim.trigger_action("pause").expect("pause");
        sim.trigger_action("toggle_cloud").expect("cloud");
        assert_eq!(
            sim.active_actions(),
            vec!["pause", "toggle_cloud", "toggle_bubbles"]
        );
        assert_eq!(sim.actions()[3].label, "隐藏原子泡泡 (hide bubbles)");
        sim.trigger_action("restart").expect("restart");
        assert!(sim.show_bubbles);
        assert!(!sim.paused);
        assert_eq!(sim.active_actions(), vec!["toggle_cloud", "toggle_bubbles"]);
        sim.trigger_action("toggle_bubbles").expect("hide bubbles");
        assert!(!sim.show_bubbles);
        assert_eq!(sim.actions()[3].label, "显示原子泡泡 (show bubbles)");
        sim.trigger_action("toggle_bubbles").expect("show again");
        sim.reset(2);
        assert!(!sim.show_bubbles);
        assert!(!sim.show_static_cloud);
    }

    #[test]
    fn formation_story_plays_stages_morphs_clouds_and_freezes_when_paused() {
        let mut sim = make_sim();
        assert!(!sim.formation_active);
        assert_eq!(sim.formation_progress(), 1.0);
        assert_eq!(sim.morph(), 1.0);
        assert_eq!(sim.formation_readout(), FORMATION_IDLE_READOUT);

        // Start the story: isolated atoms, progress 0.
        sim.trigger_action("formation").expect("start formation");
        assert!(sim.formation_active);
        assert_eq!(sim.formation_time, 0.0);
        assert_eq!(sim.formation_progress(), 0.0);
        assert_eq!(sim.morph(), 0.0);
        assert_eq!(sim.actions()[4].label, "退出结合演示 (exit formation)");
        assert_eq!(sim.active_actions(), vec!["formation"]);
        assert_eq!(sim.formation_readout(), FORMATION_STAGE_1);
        assert!(sim.afterimages().is_empty());

        // Electrons sample their start clouds at progress 0.
        for index in 0..sim.electrons.len() {
            let electron = &sim.electrons[index];
            let expected = sim.start_clouds[index][electron.point_index];
            assert!((sim.electron_point(index).expect("point") - expected).length() < 1e-5);
        }
        // Mid-progress: each point is the linear morph between start and final.
        sim.formation_time = FORMATION_SECS * 0.5;
        assert!((sim.formation_progress() - 0.5).abs() < 1e-6);
        assert!((sim.morph() - 0.5).abs() < 1e-6);
        assert_eq!(sim.formation_readout(), FORMATION_STAGE_3);
        for index in 0..sim.electrons.len() {
            let electron = &sim.electrons[index];
            let start = sim.start_clouds[index][electron.point_index];
            let end = sim.clouds[electron.cloud][electron.point_index];
            let expected = start + (end - start) * 0.5;
            assert!((sim.electron_point(index).expect("point") - expected).length() < 1e-5);
        }

        // Step through all four stages and completion.
        sim.formation_time = 0.0;
        for _ in 0..25 {
            sim.step(0.05);
        }
        assert_eq!(sim.formation_readout(), FORMATION_STAGE_2);
        for _ in 0..56 {
            sim.step(0.05);
        }
        assert_eq!(sim.formation_readout(), FORMATION_STAGE_3);
        for _ in 0..56 {
            sim.step(0.05);
        }
        assert_eq!(sim.formation_readout(), FORMATION_STAGE_4);
        for _ in 0..25 {
            sim.step(0.05);
        }
        assert_eq!(sim.formation_time, FORMATION_SECS);
        assert_eq!(sim.formation_progress(), 1.0);
        assert_eq!(sim.morph(), 1.0);
        assert_eq!(sim.formation_readout(), FORMATION_COMPLETE);

        // Pause freezes the formation timer as well as the electrons.
        sim.trigger_action("restart").expect("replay");
        assert_eq!(sim.formation_time, 0.0);
        assert!(sim.formation_active);
        sim.step(0.05);
        let before_time = sim.formation_time;
        sim.trigger_action("pause").expect("pause");
        sim.step(0.05);
        assert_eq!(sim.formation_time, before_time);
        sim.trigger_action("pause").expect("resume");
        sim.step(0.05);
        assert!(sim.formation_time > before_time);

        // Exiting returns to the completed molecule and clears ghosts.
        sim.trigger_action("formation").expect("exit formation");
        assert!(!sim.formation_active);
        assert_eq!(sim.formation_time, 0.0);
        assert_eq!(sim.formation_progress(), 1.0);
        assert_eq!(sim.morph(), 1.0);
        assert!(sim.afterimages().is_empty());
        assert_eq!(sim.formation_readout(), FORMATION_IDLE_READOUT);
        assert_eq!(
            sim.actions()[4].label,
            "演示结合过程：2H + O → H₂O (formation process)"
        );
        // Reset ends formation mode too.
        sim.trigger_action("formation").expect("start again");
        sim.reset(4);
        assert!(!sim.formation_active);
        assert_eq!(sim.formation_progress(), 1.0);
    }
}
