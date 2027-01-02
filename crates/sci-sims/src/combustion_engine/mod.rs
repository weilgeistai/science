//! Four-stroke internal combustion engine: a cutaway 3D gasoline engine that
//! walks through intake, compression, power and exhaust.
//!
//! The crank angle `angle_deg` runs through one 720° working cycle: intake
//! `[0, 180)`, compression `[180, 360)`, power `[360, 540)` and exhaust
//! `[540, 720)`. The model (state, stroke classification, actions, readouts)
//! lives here; the 3D scene with the crank-slider kinematics is in `scene.rs`,
//! the cylinder-head close-up in `inset.rs` and the pressure chart in
//! `chart.rs`.

mod chart;
mod inset;
mod scene;

use crate::SimDescriptor;
use sci_core::{
    ActionSpec, CameraPreset, ParamSet, Readout, Scene3D, SimError, SimMetadata, SimOutput, SimRng,
    Simulation, Subject, Vec3,
};

/// Crank angle span of one full working cycle (two crankshaft revolutions).
pub(crate) const CYCLE_DEG: f64 = 720.0;
/// Crank angle span of a single stroke.
pub(crate) const STROKE_DEG: f64 = 180.0;
/// Crank angular speed in degrees per second (slowed down: 12 s per cycle).
pub(crate) const CRANK_SPEED_DEG_S: f64 = 60.0;
/// Largest time step honoured by [`Simulation::step`].
pub(crate) const MAX_DT: f64 = 0.05;
/// Number of schematic gas particles inside the cylinder.
pub(crate) const GAS_PARTICLE_COUNT: usize = 56;
/// Fixed seed for the deterministic mixture layout.
const MIXTURE_SEED: u64 = 0x00C0_FFEE_2027;

pub(crate) const METADATA: SimMetadata = SimMetadata {
    id: "combustion_engine",
    title: "内燃机 (Internal Combustion Engine)",
    subject: Subject::Physics,
    branch: "热学 (Thermal Physics)",
    tags: &[
        "内燃机 (internal combustion engine)",
        "四冲程 (four strokes)",
        "热机 (heat engine)",
        "能量转化 (energy conversion)",
    ],
    summary: "把汽油机切开看个明白：活塞在气缸里上下往复运动，连杆和曲轴把直线运动变成旋转运动，吸气 → 压缩 → 做功 → 排气四个冲程周而复始，曲轴转 2 圈（720°）完成一个工作循环。点「点火过程模拟」按钮还能慢放整个点火过程：压缩末期 → 火花塞跳火 → 火焰核形成 → 火焰传播 → 燃气膨胀做功；也可以一键跳到任一冲程或暂停画面。",
    hint: "点「吸气 / 压缩 / 做功 / 排气冲程」按钮，曲轴会直接跳到该冲程的起点，注意看气门开闭、火花塞点火和活塞运动方向；点「点火过程模拟 (ignition)」按钮，会进入 9 秒慢放点火演示，从压缩末期开始，一步步看火花塞两电极间跳火、火焰核长大、火焰前锋传播到最后燃气膨胀推动活塞，左侧五个点火阶段标签会依次高亮，右上角小窗同步放大火花塞和火焰，读数区显示当前点火阶段；再点一次退出。点「暂停动画」停住画面，再点「继续动画」接着转。下方曲线展示一个循环里气缸压力和活塞高度的变化。",
    note: "小知识：内燃机 (internal combustion engine) 是让燃料在气缸内部燃烧、把燃料的化学能转化为机械能的机器。以汽油机为例：吸气冲程 (intake) 进气门打开、活塞下行，吸入汽油和空气的混合气 (fuel-air mixture)；压缩冲程 (compression) 两气门关闭、活塞上行压缩混合气，机械能 → 内能；做功冲程 (power) 火花塞点火，混合气燃烧膨胀，高温高压燃气推动活塞下行，内能 → 机械能；排气冲程 (exhaust) 排气门打开、活塞上行把废气 (exhaust gas) 排出气缸。四个冲程周而复始：一个工作循环曲轴转 2 圈（720°）、活塞上下 2 次；四个冲程中只有做功冲程对外做功，压缩冲程把机械能转化为内能，吸气冲程和排气冲程只是气体交换 (gas exchange)，它们靠飞轮惯性完成。汽油机吸入的是汽油和空气的混合气，靠火花塞点火；柴油机吸入的是空气，靠压缩空气达到高温后喷入柴油自行点燃（压燃），不需要火花塞。点火过程 (ignition)：汽油机在压缩冲程末、活塞接近上止点时，火花塞两电极间加上高压电，击穿电极间的混合气产生电火花 (electric spark，微观上是气体电离形成的放电通道)；电火花点燃电极附近的混合气，先形成一个很小的火焰核 (flame kernel)，然后火焰前锋 (flame front) 以近似球面向四周传播，把未燃混合气逐层点燃，燃烧放热使缸内温度和压力急剧升高（压力峰值出现在上止点后约 10°），高温高压燃气推动活塞向下做功（内能 → 机械能）。点火时机要合适：点火提前角 (ignition advance) 太早或太晚都会降低效率甚至损坏发动机；柴油机没有火花塞，靠压缩空气产生高温后喷入柴油自燃（压燃）。教学简化：本模拟是剖面示意图 (cutaway schematic)，曲轴转速大幅放慢（60°/s，一个循环 12 s），「点火过程模拟」进一步把 9 s 慢放成五个示意阶段（压缩末期 / 火花塞跳火 / 火焰核形成 / 火焰传播 / 燃气膨胀做功），火花、火焰核和火焰前锋用发光球与线条示意，不是真实燃烧化学反应或火焰传播计算；气体粒子、火焰和压力曲线都是示意性的（不是真实的燃烧模拟或流体力学计算 (CFD)）；忽略了气门重叠、点火提前角、多缸结构、传动和飞轮等细节。",
    canvas_hint: "点冲程按钮跳到对应冲程 · Shift/右键拖拽旋转视角 · 滚轮缩放 · 双击复位",
};

/// Catalog entry for the internal combustion engine simulation.
pub fn descriptor() -> SimDescriptor {
    SimDescriptor {
        metadata: METADATA,
        factory: || Box::new(CombustionEngineSim::new()),
    }
}

const ACTION_INTAKE: &str = "intake";
const ACTION_COMPRESSION: &str = "compression";
const ACTION_POWER: &str = "power";
const ACTION_EXHAUST: &str = "exhaust";
const ACTION_PAUSE: &str = "pause";
const ACTION_IGNITE: &str = "ignite";

/// Duration of the slow-motion ignition demo in seconds.
pub(crate) const IGNITION_DEMO_SECS: f64 = 9.0;

/// End times of the five ignition stages within [`IGNITION_DEMO_SECS`].
pub(crate) const IGNITION_STAGE_ENDS: [f64; 5] = [1.5, 3.2, 4.8, 6.6, 9.0];

/// Crank-angle window `(start, end)` of each ignition stage.
const IGNITION_STAGE_ANGLES: [(f64, f64); 5] = [
    (345.0, 356.0),
    (356.0, 360.0),
    (360.0, 365.0),
    (365.0, 385.0),
    (385.0, 450.0),
];

const ACTION_PAUSE_BUTTON: ActionSpec = ActionSpec {
    id: ACTION_PAUSE,
    label: "暂停动画 (pause)",
    description: "暂停动画：曲轴停在当前角度，方便观察气门、火花塞和活塞的位置（再点继续）",
};

const ACTION_PLAY_BUTTON: ActionSpec = ActionSpec {
    id: ACTION_PAUSE,
    label: "继续动画 (play)",
    description: "继续播放动画：曲轴恢复转动，按 60°/s 推进四个冲程",
};

const ACTION_IGNITE_BUTTON: ActionSpec = ActionSpec {
    id: ACTION_IGNITE,
    label: "点火过程模拟 (ignition)",
    description: "慢放演示点火全过程：压缩末期 → 火花塞跳火 → 火焰核形成 → 火焰传播 → 燃气膨胀做功；再点一次退出演示",
};

const ACTIONS_PLAYING: [ActionSpec; 6] = [
    ActionSpec {
        id: ACTION_INTAKE,
        label: "吸气冲程 (intake)",
        description: "跳到吸气冲程起点（0°）：进气门打开、活塞下行，吸入汽油和空气的混合气",
    },
    ActionSpec {
        id: ACTION_COMPRESSION,
        label: "压缩冲程 (compression)",
        description: "跳到压缩冲程起点（180°）：两气门关闭、活塞上行，机械能 → 内能",
    },
    ActionSpec {
        id: ACTION_POWER,
        label: "做功冲程 (power)",
        description: "跳到做功冲程起点（360°）：火花塞点火，燃气膨胀推动活塞，内能 → 机械能",
    },
    ActionSpec {
        id: ACTION_EXHAUST,
        label: "排气冲程 (exhaust)",
        description: "跳到排气冲程起点（540°）：排气门打开、活塞上行，把废气排出气缸",
    },
    ACTION_IGNITE_BUTTON,
    ACTION_PAUSE_BUTTON,
];

const ACTIONS_PAUSED: [ActionSpec; 6] = [
    ACTIONS_PLAYING[0],
    ACTIONS_PLAYING[1],
    ACTIONS_PLAYING[2],
    ACTIONS_PLAYING[3],
    ACTIONS_PLAYING[4],
    ACTION_PLAY_BUTTON,
];

const VALVES_INTAKE: &str = "进气门开 · 排气门关";
const VALVES_CLOSED: &str = "两气门都关闭";
const VALVES_CLOSED_SPARK: &str = "两气门都关闭（火花塞点火）";
const VALVES_EXHAUST: &str = "排气门开 · 进气门关";

const ENERGY_INTAKE: &str = "吸入汽油和空气的混合气 (fuel-air mixture)";
const ENERGY_COMPRESSION: &str = "机械能 → 内能（压缩混合气）";
const ENERGY_POWER: &str = "内能 → 机械能（燃气推动活塞做功）";
const ENERGY_EXHAUST: &str = "排出废气 (exhaust gas)";

const CYCLE_RULE: &str =
    "四冲程：吸气 → 压缩 → 做功 → 排气；曲轴转 2 圈（720°）完成 1 个工作循环，只有做功冲程对外做功";

/// The five stages of the slow-motion ignition demo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IgnitionStage {
    /// End of compression: piston nears TDC, mixture heats up.
    CompressionEnd,
    /// Spark plug fires across the electrode gap.
    Spark,
    /// Flame kernel forms and grows near the spark tip.
    Kernel,
    /// Flame front spreads through the chamber; pressure spikes.
    Propagation,
    /// Hot high-pressure gas expands and pushes the piston down.
    Expansion,
}

impl IgnitionStage {
    /// All five stages in time order.
    pub const ALL: [IgnitionStage; 5] = [
        IgnitionStage::CompressionEnd,
        IgnitionStage::Spark,
        IgnitionStage::Kernel,
        IgnitionStage::Propagation,
        IgnitionStage::Expansion,
    ];

    /// Index in time order (`0..=4`).
    pub const fn index(self) -> usize {
        match self {
            IgnitionStage::CompressionEnd => 0,
            IgnitionStage::Spark => 1,
            IgnitionStage::Kernel => 2,
            IgnitionStage::Propagation => 3,
            IgnitionStage::Expansion => 4,
        }
    }

    /// Short Chinese stage name (scene stage list and inset labels).
    pub const fn name_zh(self) -> &'static str {
        match self {
            IgnitionStage::CompressionEnd => "压缩末期",
            IgnitionStage::Spark => "火花塞跳火",
            IgnitionStage::Kernel => "火焰核形成",
            IgnitionStage::Propagation => "火焰传播",
            IgnitionStage::Expansion => "燃气膨胀做功",
        }
    }

    /// Full Chinese + English stage name.
    pub const fn name_full(self) -> &'static str {
        match self {
            IgnitionStage::CompressionEnd => "压缩末期 (compression end)",
            IgnitionStage::Spark => "火花塞跳火 (spark)",
            IgnitionStage::Kernel => "火焰核形成 (flame kernel)",
            IgnitionStage::Propagation => "火焰传播 (flame propagation)",
            IgnitionStage::Expansion => "燃气膨胀做功 (expansion)",
        }
    }

    /// One-sentence explanation shown in the ignition readout.
    pub const fn description(self) -> &'static str {
        match self {
            IgnitionStage::CompressionEnd => {
                "压缩末期：活塞接近上止点，混合气被压缩，温度和压力升高"
            }
            IgnitionStage::Spark => "火花塞跳火：高压电击穿电极间隙，产生明亮的电火花",
            IgnitionStage::Kernel => "火焰核形成：电火花点燃混合气，火花塞附近出现小火焰核并长大",
            IgnitionStage::Propagation => {
                "火焰传播：火焰前锋向四周扩散，未燃混合气被逐层点燃，压力骤升"
            }
            IgnitionStage::Expansion => "燃气膨胀做功：高温高压燃气推动活塞向下，内能 → 机械能",
        }
    }

    /// Start time of this stage inside the demo (seconds).
    pub const fn start_time(self) -> f64 {
        match self {
            IgnitionStage::CompressionEnd => 0.0,
            IgnitionStage::Spark => IGNITION_STAGE_ENDS[0],
            IgnitionStage::Kernel => IGNITION_STAGE_ENDS[1],
            IgnitionStage::Propagation => IGNITION_STAGE_ENDS[2],
            IgnitionStage::Expansion => IGNITION_STAGE_ENDS[3],
        }
    }

    /// End time of this stage inside the demo (seconds).
    pub const fn end_time(self) -> f64 {
        IGNITION_STAGE_ENDS[self.index()]
    }

    /// Stage containing demo time `time` (clamped; non-finite → first stage).
    pub fn from_demo_time(time: f64) -> Self {
        if !time.is_finite() {
            return IgnitionStage::CompressionEnd;
        }
        let t = time.clamp(0.0, IGNITION_DEMO_SECS);
        let index = IGNITION_STAGE_ENDS
            .iter()
            .position(|end| t < *end)
            .unwrap_or(IGNITION_STAGE_ENDS.len() - 1);
        IgnitionStage::ALL[index]
    }

    /// Local progress 0..=1 within this stage at demo time `time`.
    pub fn progress(self, time: f64) -> f32 {
        let start = self.start_time();
        let end = self.end_time();
        if !time.is_finite() || end <= start {
            return 0.0;
        }
        ((time - start) / (end - start)).clamp(0.0, 1.0) as f32
    }
}

/// Demo time (seconds) → illustrated crank angle. Non-finite time maps to the
/// start of the demo (345°).
pub(crate) fn ignition_angle_at(time: f64) -> f64 {
    if !time.is_finite() {
        return IGNITION_STAGE_ANGLES[0].0;
    }
    let t = time.clamp(0.0, IGNITION_DEMO_SECS);
    let stage = IgnitionStage::from_demo_time(t);
    let (start_angle, end_angle) = IGNITION_STAGE_ANGLES[stage.index()];
    let progress = f64::from(stage.progress(t));
    start_angle + (end_angle - start_angle) * progress
}

/// One of the four strokes of the working cycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Stroke {
    /// Intake: `[0°, 180°)` — intake valve open, piston moves down.
    Intake,
    /// Compression: `[180°, 360°)` — both valves closed, piston moves up.
    Compression,
    /// Power: `[360°, 540°)` — spark ignition, burning gas pushes piston down.
    Power,
    /// Exhaust: `[540°, 720°)` — exhaust valve open, piston moves up.
    Exhaust,
}

impl Stroke {
    /// All four strokes in cycle order.
    pub const ALL: [Stroke; 4] = [
        Stroke::Intake,
        Stroke::Compression,
        Stroke::Power,
        Stroke::Exhaust,
    ];

    /// Stroke containing `angle_deg` (normalised into `[0, 720)`; exact
    /// boundaries start the next stroke, and 720° wraps back to intake).
    pub fn from_angle(angle_deg: f64) -> Self {
        let angle = normalize_angle(angle_deg);
        if angle < STROKE_DEG {
            Stroke::Intake
        } else if angle < 2.0 * STROKE_DEG {
            Stroke::Compression
        } else if angle < 3.0 * STROKE_DEG {
            Stroke::Power
        } else {
            Stroke::Exhaust
        }
    }

    /// Crank angle where the stroke begins (0, 180, 360 or 540 degrees).
    pub const fn start_deg(self) -> f64 {
        match self {
            Stroke::Intake => 0.0,
            Stroke::Compression => 180.0,
            Stroke::Power => 360.0,
            Stroke::Exhaust => 540.0,
        }
    }

    /// Index in cycle order (`0..=3`).
    pub const fn index(self) -> usize {
        match self {
            Stroke::Intake => 0,
            Stroke::Compression => 1,
            Stroke::Power => 2,
            Stroke::Exhaust => 3,
        }
    }

    /// Short Chinese stroke name used by the scene and inset labels.
    pub const fn name_zh(self) -> &'static str {
        match self {
            Stroke::Intake => "吸气冲程",
            Stroke::Compression => "压缩冲程",
            Stroke::Power => "做功冲程",
            Stroke::Exhaust => "排气冲程",
        }
    }

    /// Full stroke name used by the stroke readout, buttons and inset caption.
    pub const fn name_full(self) -> &'static str {
        match self {
            Stroke::Intake => "吸气冲程 (intake)",
            Stroke::Compression => "压缩冲程 (compression)",
            Stroke::Power => "做功冲程 (power)",
            Stroke::Exhaust => "排气冲程 (exhaust)",
        }
    }

    /// Stable action id that jumps the crank to this stroke's start angle.
    pub const fn action_id(self) -> &'static str {
        match self {
            Stroke::Intake => ACTION_INTAKE,
            Stroke::Compression => ACTION_COMPRESSION,
            Stroke::Power => ACTION_POWER,
            Stroke::Exhaust => ACTION_EXHAUST,
        }
    }

    fn from_action_id(id: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|stroke| stroke.action_id() == id)
    }

    /// Readout text for the valve row.
    pub const fn valve_text(self) -> &'static str {
        match self {
            Stroke::Intake => VALVES_INTAKE,
            Stroke::Compression => VALVES_CLOSED,
            Stroke::Power => VALVES_CLOSED_SPARK,
            Stroke::Exhaust => VALVES_EXHAUST,
        }
    }

    /// Readout text for the energy-conversion row.
    pub const fn energy_text(self) -> &'static str {
        match self {
            Stroke::Intake => ENERGY_INTAKE,
            Stroke::Compression => ENERGY_COMPRESSION,
            Stroke::Power => ENERGY_POWER,
            Stroke::Exhaust => ENERGY_EXHAUST,
        }
    }

    /// One-line description of what happens during this stroke (inset caption).
    pub const fn inset_state(self) -> &'static str {
        match self {
            Stroke::Intake => "进气门打开，汽油和空气的混合气被吸入气缸",
            Stroke::Compression => "两气门关闭，活塞上行压缩混合气（机械能 → 内能）",
            Stroke::Power => "火花塞点火，燃气燃烧膨胀推动活塞（内能 → 机械能）",
            Stroke::Exhaust => "排气门打开，活塞上行把废气排出气缸",
        }
    }
}

/// Wraps any crank angle into `[0, 720)`; non-finite input falls back to 0.
pub(crate) fn normalize_angle(angle_deg: f64) -> f64 {
    if !angle_deg.is_finite() {
        return 0.0;
    }
    let wrapped = angle_deg.rem_euclid(CYCLE_DEG);
    if !wrapped.is_finite() || wrapped < 0.0 || wrapped >= CYCLE_DEG {
        0.0
    } else {
        wrapped
    }
}

/// Fixed attributes of one schematic gas particle (positions are recomputed
/// from the crank angle, so the mixture is purely deterministic).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct GasParticle {
    /// Vertical slot inside the chamber: 0 = near piston crown, 1 = near head.
    pub(crate) height: f32,
    /// Radial slot in `[0, 1]` (scaled to the bore radius in the scene).
    pub(crate) radial: f32,
    /// Fixed azimuth around the cylinder axis (radians).
    pub(crate) azimuth: f32,
    /// `true` = gasoline molecule, `false` = air molecule.
    pub(crate) fuel: bool,
    /// Intake progress (0..0.45) after which this particle has entered.
    pub(crate) arrive: f32,
    /// Phase offset for deterministic swirling.
    pub(crate) phase: f32,
}

/// Builds the fixed-seed mixture layout stored in the simulation.
pub(crate) fn sample_gas_particles() -> Vec<GasParticle> {
    let mut rng = SimRng::from_seed(MIXTURE_SEED);
    (0..GAS_PARTICLE_COUNT)
        .map(|index| GasParticle {
            height: 0.04 + 0.92 * rng.unit_f32(),
            radial: rng.unit_f32().sqrt(),
            azimuth: (rng.unit() * std::f64::consts::TAU) as f32,
            fuel: index % 2 == 0,
            arrive: 0.02 + 0.43 * rng.unit_f32(),
            phase: (rng.unit() * std::f64::consts::TAU) as f32,
        })
        .collect()
}

/// The four-stroke internal combustion engine simulation.
pub struct CombustionEngineSim {
    params: ParamSet,
    pub(crate) time: f64,
    pub(crate) angle_deg: f64,
    pub(crate) paused: bool,
    pub(crate) gas: Vec<GasParticle>,
    pub(crate) ignition_demo: bool,
    pub(crate) ignition_time: f64,
}

impl Default for CombustionEngineSim {
    fn default() -> Self {
        Self::new()
    }
}

impl CombustionEngineSim {
    /// Create the engine at 0° (start of intake), auto-playing.
    pub fn new() -> Self {
        Self {
            params: ParamSet::new(Vec::new()).unwrap_or_default(),
            time: 0.0,
            angle_deg: 0.0,
            paused: false,
            gas: sample_gas_particles(),
            ignition_demo: false,
            ignition_time: 0.0,
        }
    }

    /// Current stroke derived from the effective (sanitised) crank angle.
    pub(crate) fn stroke(&self) -> Stroke {
        Stroke::from_angle(self.effective_angle())
    }

    /// Crank angle sanitised into `[0, 720)`.
    pub(crate) fn safe_angle(&self) -> f64 {
        normalize_angle(self.angle_deg)
    }

    /// Crank angle actually shown: during the ignition demo it follows the
    /// slow-motion stage timeline, otherwise the stored crank angle.
    pub(crate) fn effective_angle(&self) -> f64 {
        if self.ignition_demo {
            normalize_angle(ignition_angle_at(self.ignition_time))
        } else {
            self.safe_angle()
        }
    }

    /// Current ignition demo stage and local progress, or `None` outside the demo.
    pub(crate) fn ignition_stage(&self) -> Option<(IgnitionStage, f32)> {
        if self.ignition_demo {
            let stage = IgnitionStage::from_demo_time(self.ignition_time);
            Some((stage, stage.progress(self.ignition_time)))
        } else {
            None
        }
    }

    /// Directly sets the crank angle (wrapped into `[0, 720)`); used by tests.
    #[cfg(test)]
    pub(crate) fn set_angle_deg(&mut self, angle: f64) {
        self.angle_deg = normalize_angle(angle);
    }
}

impl Simulation for CombustionEngineSim {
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
        self.angle_deg = 0.0;
        self.paused = false;
        self.ignition_demo = false;
        self.ignition_time = 0.0;
    }

    fn step(&mut self, dt: f64) {
        if self.paused || !dt.is_finite() || dt <= 0.0 {
            return;
        }
        let dt = dt.min(MAX_DT);
        self.time += dt;
        if !self.time.is_finite() {
            self.time = 0.0;
        }
        if self.ignition_demo {
            self.ignition_time = (self.ignition_time + dt).clamp(0.0, IGNITION_DEMO_SECS);
            if !self.ignition_time.is_finite() {
                self.ignition_time = 0.0;
            }
        } else {
            self.angle_deg = normalize_angle(self.angle_deg + CRANK_SPEED_DEG_S * dt);
        }
    }

    fn output(&self) -> SimOutput {
        let stroke = self.stroke();
        let angle = self.effective_angle();
        let readouts = vec![
            Readout {
                label: "当前冲程 (stroke)".to_owned(),
                value: stroke.name_full().to_owned(),
            },
            Readout {
                label: "曲轴转角 (crank angle)".to_owned(),
                value: format!("{angle:.0}° / 720°"),
            },
            Readout {
                label: "气门状态 (valves)".to_owned(),
                value: stroke.valve_text().to_owned(),
            },
            Readout {
                label: "能量转化 (energy)".to_owned(),
                value: stroke.energy_text().to_owned(),
            },
            Readout {
                label: "循环规律 (cycle)".to_owned(),
                value: CYCLE_RULE.to_owned(),
            },
            Readout {
                label: "点火过程 (ignition)".to_owned(),
                value: match self.ignition_stage() {
                    Some((stage, _)) => {
                        format!("{:.1} s · {}", self.ignition_time, stage.description())
                    }
                    None => "未播放点火演示：点「点火过程模拟」慢放观看".to_owned(),
                },
            },
        ];
        let mut scene = Scene3D::default();
        scene::add_engine_scene(self, &mut scene);
        SimOutput {
            scene,
            inset: Some(inset::build_inset(self)),
            chart: Some(chart::build_chart()),
            histogram: None,
            panels: Vec::new(),
            readouts,
        }
    }

    fn actions(&self) -> &[ActionSpec] {
        if self.paused {
            &ACTIONS_PAUSED
        } else {
            &ACTIONS_PLAYING
        }
    }

    fn trigger_action(&mut self, id: &str) -> Result<(), SimError> {
        if id == ACTION_PAUSE {
            self.paused = !self.paused;
            return Ok(());
        }
        if id == ACTION_IGNITE {
            if self.ignition_demo {
                let angle = ignition_angle_at(self.ignition_time);
                self.angle_deg = normalize_angle(angle);
                self.ignition_demo = false;
                self.ignition_time = 0.0;
            } else {
                self.ignition_demo = true;
                self.ignition_time = 0.0;
            }
            return Ok(());
        }
        if let Some(stroke) = Stroke::from_action_id(id) {
            self.ignition_demo = false;
            self.ignition_time = 0.0;
            self.angle_deg = stroke.start_deg();
            return Ok(());
        }
        Err(SimError::UnknownAction(id.to_owned()))
    }

    fn active_actions(&self) -> Vec<&'static str> {
        let mut active = if self.ignition_demo {
            vec![ACTION_IGNITE]
        } else {
            vec![self.stroke().action_id()]
        };
        if self.paused {
            active.push(ACTION_PAUSE);
        }
        active
    }

    fn initial_view(&self) -> Option<CameraPreset> {
        Some(CameraPreset {
            yaw: 0.4,
            pitch: 0.3,
            distance: 40.0,
            target: Vec3::new(0.6, 0.0, 4.7),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combustion_engine::scene::{
        CHAMBER_TOP, GAS_BORE_RADIUS, PARTICLE_RADIUS, particle_at, piston_top,
    };

    const STROKE_LABEL: &str = "当前冲程 (stroke)";
    const ANGLE_LABEL: &str = "曲轴转角 (crank angle)";
    const VALVE_LABEL: &str = "气门状态 (valves)";
    const ENERGY_LABEL: &str = "能量转化 (energy)";
    const CYCLE_LABEL: &str = "循环规律 (cycle)";
    const IGNITION_LABEL: &str = "点火过程 (ignition)";
    const IGNITION_IDLE: &str = "未播放点火演示：点「点火过程模拟」慢放观看";

    fn make_sim() -> CombustionEngineSim {
        let mut sim = CombustionEngineSim::new();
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

    fn visible_count(angle: f64) -> usize {
        let gas = sample_gas_particles();
        gas.iter()
            .filter(|particle| particle_at(angle, particle).is_some())
            .count()
    }

    fn mean_particle_z(angle: f64) -> f32 {
        let gas = sample_gas_particles();
        let points: Vec<Vec3> = gas
            .iter()
            .filter_map(|particle| particle_at(angle, particle).map(|(pos, _)| pos))
            .collect();
        points.iter().map(|p| p.z).sum::<f32>() / points.len() as f32
    }

    fn mean_particle_x(angle: f64) -> f32 {
        let gas = sample_gas_particles();
        let points: Vec<Vec3> = gas
            .iter()
            .filter_map(|particle| particle_at(angle, particle).map(|(pos, _)| pos))
            .collect();
        points.iter().map(|p| p.x).sum::<f32>() / points.len() as f32
    }

    #[test]
    fn metadata_descriptor_and_initial_view_are_pinned() {
        let sim = make_sim();
        let metadata = sim.metadata();
        assert_eq!(metadata, METADATA);
        assert_eq!(metadata.id, "combustion_engine");
        assert_eq!(metadata.title, "内燃机 (Internal Combustion Engine)");
        assert_eq!(metadata.subject, Subject::Physics);
        assert_eq!(metadata.branch, "热学 (Thermal Physics)");
        assert_eq!(
            metadata.tags,
            &[
                "内燃机 (internal combustion engine)",
                "四冲程 (four strokes)",
                "热机 (heat engine)",
                "能量转化 (energy conversion)",
            ]
        );
        assert!(metadata.summary.contains("吸气"));
        assert!(metadata.summary.contains("720°"));
        assert!(metadata.hint.contains("暂停动画"));
        assert!(metadata.hint.contains("继续动画"));
        for needle in [
            "内燃机",
            "气缸内部燃烧",
            "汽油机",
            "混合气",
            "火花塞",
            "吸气冲程 (intake)",
            "压缩冲程 (compression)",
            "做功冲程 (power)",
            "排气冲程 (exhaust)",
            "720°",
            "活塞上下 2 次",
            "只有做功冲程对外做功",
            "机械能 → 内能",
            "内能 → 机械能",
            "气体交换",
            "柴油机",
            "压燃",
            "教学简化",
            "cutaway schematic",
            "60°/s",
            "12 s",
            "CFD",
            "气门重叠",
            "点火提前角",
            "多缸",
            "点火过程",
            "电火花",
            "火焰核",
            "火焰前锋",
            "点火提前角",
        ] {
            assert!(metadata.note.contains(needle), "note 缺少 {needle}");
        }
        assert!(!metadata.note.contains('⁻'), "note 不能含上标负号");
        assert!(metadata.canvas_hint.contains("旋转视角"));

        let view = sim.initial_view().expect("initial view");
        assert!((view.yaw - 0.4).abs() < 1e-6, "yaw {}", view.yaw);
        assert!((view.pitch - 0.3).abs() < 1e-6, "pitch {}", view.pitch);
        assert!(
            (34.0..=42.0).contains(&view.distance),
            "distance {}",
            view.distance
        );
        assert_eq!(view.target, Vec3::new(0.6, 0.0, 4.7));

        let entry = descriptor();
        assert_eq!(entry.metadata, METADATA);
        let fresh = (entry.factory)();
        assert_eq!(fresh.metadata(), METADATA);
        assert_eq!(sim.active_actions(), vec!["intake"]);
        assert_eq!(fresh.active_actions(), vec!["intake"]);
    }

    #[test]
    fn stroke_classification_handles_boundaries_and_wrap() {
        let cases = [
            (0.0, Stroke::Intake),
            (0.001, Stroke::Intake),
            (90.0, Stroke::Intake),
            (179.99, Stroke::Intake),
            (180.0, Stroke::Compression),
            (270.0, Stroke::Compression),
            (359.99, Stroke::Compression),
            (360.0, Stroke::Power),
            (450.0, Stroke::Power),
            (539.99, Stroke::Power),
            (540.0, Stroke::Exhaust),
            (630.0, Stroke::Exhaust),
            (719.99, Stroke::Exhaust),
            (720.0, Stroke::Intake),
            (720.5, Stroke::Intake),
            (900.0, Stroke::Compression),
            (1080.0, Stroke::Power),
            (1260.0, Stroke::Exhaust),
            (-1.0, Stroke::Exhaust),
            (-180.0, Stroke::Exhaust),
            (-360.0, Stroke::Power),
            (-540.0, Stroke::Compression),
            (-720.0, Stroke::Intake),
            (-1080.0, Stroke::Power),
            (-1440.0, Stroke::Intake),
            (f64::NAN, Stroke::Intake),
            (f64::INFINITY, Stroke::Intake),
            (f64::NEG_INFINITY, Stroke::Intake),
        ];
        for (angle, expected) in cases {
            assert_eq!(Stroke::from_angle(angle), expected, "angle {angle}");
        }
        assert_eq!(normalize_angle(720.0), 0.0);
        assert_eq!(normalize_angle(-1e-20), 0.0);
        assert!((normalize_angle(719.5) - 719.5).abs() < 1e-9);
        for stroke in Stroke::ALL {
            assert_eq!(Stroke::from_angle(stroke.start_deg()), stroke);
            assert_eq!(Stroke::from_action_id(stroke.action_id()), Some(stroke));
            assert_eq!(
                stroke.name_zh(),
                stroke.name_full().split(' ').next().unwrap()
            );
        }
        assert_eq!(Stroke::from_action_id("nope"), None);
        assert_eq!(Stroke::ALL.map(Stroke::index), [0, 1, 2, 3]);
    }

    #[test]
    fn default_state_and_readouts_are_pinned() {
        let sim = make_sim();
        assert_eq!(sim.angle_deg, 0.0);
        assert_eq!(sim.time, 0.0);
        assert!(!sim.paused);
        assert!(sim.param_set().specs().is_empty());
        assert_eq!(sim.gas.len(), GAS_PARTICLE_COUNT);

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
                (STROKE_LABEL, "吸气冲程 (intake)"),
                (ANGLE_LABEL, "0° / 720°"),
                (VALVE_LABEL, VALVES_INTAKE),
                (ENERGY_LABEL, ENERGY_INTAKE),
                (CYCLE_LABEL, CYCLE_RULE),
                (IGNITION_LABEL, IGNITION_IDLE),
            ]
        );
        assert!(output.panels.is_empty());
        assert!(output.chart.is_some());
        assert!(output.inset.is_some());
        assert!(output.histogram.is_none());

        assert_eq!(sim.actions().len(), 6);
        let ids: Vec<&str> = sim.actions().iter().map(|a| a.id).collect();
        assert_eq!(
            ids,
            vec![
                "intake",
                "compression",
                "power",
                "exhaust",
                "ignite",
                "pause"
            ]
        );
        let labels: Vec<&str> = sim.actions().iter().map(|a| a.label).collect();
        assert_eq!(
            labels,
            vec![
                "吸气冲程 (intake)",
                "压缩冲程 (compression)",
                "做功冲程 (power)",
                "排气冲程 (exhaust)",
                "点火过程模拟 (ignition)",
                "暂停动画 (pause)",
            ]
        );
        assert_eq!(sim.active_actions(), vec!["intake"]);
    }

    #[test]
    fn readouts_follow_each_stroke() {
        let cases = [
            (90.0, Stroke::Intake, "90° / 720°"),
            (270.0, Stroke::Compression, "270° / 720°"),
            (450.0, Stroke::Power, "450° / 720°"),
            (630.0, Stroke::Exhaust, "630° / 720°"),
        ];
        for (angle, stroke, angle_text) in cases {
            let mut sim = make_sim();
            sim.set_angle_deg(angle);
            assert_eq!(sim.stroke(), stroke);
            let output = sim.output();
            assert_eq!(readout(&output, STROKE_LABEL), stroke.name_full());
            assert_eq!(readout(&output, ANGLE_LABEL), angle_text);
            assert_eq!(readout(&output, VALVE_LABEL), stroke.valve_text());
            assert_eq!(readout(&output, ENERGY_LABEL), stroke.energy_text());
            assert_eq!(readout(&output, CYCLE_LABEL), CYCLE_RULE);
        }
        // Exact per-stroke strings pinned.
        let mut sim = make_sim();
        let expectations = [
            (
                90.0,
                "吸气冲程 (intake)",
                "进气门开 · 排气门关",
                "吸入汽油和空气的混合气 (fuel-air mixture)",
            ),
            (
                270.0,
                "压缩冲程 (compression)",
                "两气门都关闭",
                "机械能 → 内能（压缩混合气）",
            ),
            (
                450.0,
                "做功冲程 (power)",
                "两气门都关闭（火花塞点火）",
                "内能 → 机械能（燃气推动活塞做功）",
            ),
            (
                630.0,
                "排气冲程 (exhaust)",
                "排气门开 · 进气门关",
                "排出废气 (exhaust gas)",
            ),
        ];
        for (angle, stroke_text, valve_text, energy_text) in expectations {
            sim.set_angle_deg(angle);
            let output = sim.output();
            assert_eq!(readout(&output, STROKE_LABEL), stroke_text);
            assert_eq!(readout(&output, VALVE_LABEL), valve_text);
            assert_eq!(readout(&output, ENERGY_LABEL), energy_text);
        }
        // Angle readout rounds to whole degrees and stays inside 0..720.
        sim.set_angle_deg(719.6);
        assert_eq!(readout(&sim.output(), ANGLE_LABEL), "720° / 720°");
        sim.set_angle_deg(12.4);
        assert_eq!(readout(&sim.output(), ANGLE_LABEL), "12° / 720°");
    }

    #[test]
    fn stroke_actions_jump_to_stroke_start_and_keep_pause_state() {
        let mut sim = make_sim();
        for (id, start, stroke) in [
            ("compression", 180.0, Stroke::Compression),
            ("power", 360.0, Stroke::Power),
            ("exhaust", 540.0, Stroke::Exhaust),
            ("intake", 0.0, Stroke::Intake),
        ] {
            sim.trigger_action(id).expect("stroke action");
            assert_eq!(sim.angle_deg, start);
            assert_eq!(sim.stroke(), stroke);
            assert!(!sim.paused);
            assert_eq!(sim.active_actions(), vec![id]);
        }
        // Pausing first: stroke buttons leave the pause state untouched.
        sim.trigger_action("pause").expect("pause");
        sim.trigger_action("power").expect("jump to power");
        assert_eq!(sim.angle_deg, 360.0);
        assert!(sim.paused);
        assert_eq!(sim.active_actions(), vec!["power", "pause"]);
        // Jump while paused does not clear the pause, and intake re-arms idle.
        sim.trigger_action("intake").expect("jump to intake");
        assert_eq!(sim.angle_deg, 0.0);
        assert!(sim.paused);
        assert_eq!(sim.active_actions(), vec!["intake", "pause"]);
        // Unknown action is rejected without mutating state.
        let before = (sim.angle_deg, sim.paused);
        assert!(matches!(
            sim.trigger_action("turbo"),
            Err(SimError::UnknownAction(message)) if message == "turbo"
        ));
        assert_eq!((sim.angle_deg, sim.paused), before);
    }

    #[test]
    fn pause_toggle_swaps_label_active_actions_and_freezes_step() {
        let mut sim = make_sim();
        sim.trigger_action("pause").expect("pause");
        assert!(sim.paused);
        assert_eq!(sim.actions()[5].id, "pause");
        assert_eq!(sim.actions()[5].label, "继续动画 (play)");
        assert_eq!(sim.active_actions(), vec!["intake", "pause"]);
        assert_eq!(sim.actions()[0].label, "吸气冲程 (intake)");

        // While paused, step does nothing (angle and time frozen).
        for _ in 0..40 {
            sim.step(0.05);
        }
        assert_eq!(sim.angle_deg, 0.0);
        assert_eq!(sim.time, 0.0);

        sim.trigger_action("pause").expect("play");
        assert!(!sim.paused);
        assert_eq!(sim.actions()[5].label, "暂停动画 (pause)");
        assert_eq!(sim.active_actions(), vec!["intake"]);
        sim.step(0.05);
        assert!((sim.angle_deg - 3.0).abs() < 1e-9);
        assert!((sim.time - 0.05).abs() < 1e-12);
        // Pause mid-stroke: angle stays where it was.
        sim.set_angle_deg(400.0);
        sim.trigger_action("pause").expect("pause");
        sim.step(0.05);
        assert_eq!(sim.angle_deg, 400.0);
        assert_eq!(sim.active_actions(), vec!["power", "pause"]);
    }

    #[test]
    fn step_advances_60_deg_per_second_clamps_dt_and_wraps() {
        let mut sim = make_sim();
        // 60°/s -> 3° per 0.05 s step; a 180° stroke takes 3 s, a full cycle 12 s.
        for _ in 0..20 {
            sim.step(0.05);
        }
        assert!((sim.angle_deg - 60.0).abs() < 1e-6);
        assert!((sim.time - 1.0).abs() < 1e-9);
        for _ in 0..40 {
            sim.step(0.05);
        }
        assert!((sim.angle_deg - 180.0).abs() < 1e-6);
        assert_eq!(sim.stroke(), Stroke::Compression);
        for _ in 0..180 {
            sim.step(0.05);
        }
        // 12 s total: back at 0° (wrapped modulo 720).
        assert!(sim.angle_deg.abs() < 1e-6 || (720.0 - sim.angle_deg).abs() < 1e-6);
        assert_eq!(sim.stroke(), Stroke::Intake);
        assert!((sim.time - 12.0).abs() < 1e-9);

        // dt is clamped to 0.05 s -> at most 3° per call.
        let mut clamped = make_sim();
        clamped.step(1e9);
        assert!((clamped.angle_deg - 3.0).abs() < 1e-9);
        assert!((clamped.time - 0.05).abs() < 1e-12);
        clamped.step(f64::MAX);
        assert!((clamped.angle_deg - 6.0).abs() < 1e-9);

        // Non-finite / non-positive dt are ignored.
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 0.0, -0.5, -1e9] {
            clamped.step(bad);
        }
        assert!((clamped.angle_deg - 6.0).abs() < 1e-9);
        assert!((clamped.time - 0.1).abs() < 1e-12);

        // Wrap across 720° exactly: 717 -> 720 -> 0 -> 3.
        let mut wrap = make_sim();
        wrap.set_angle_deg(717.0);
        wrap.step(0.05);
        assert_eq!(wrap.angle_deg, 0.0);
        assert_eq!(wrap.stroke(), Stroke::Intake);
        wrap.step(0.05);
        assert!((wrap.angle_deg - 3.0).abs() < 1e-9);
        // Large angle jumps are wrapped too.
        let mut jump = make_sim();
        jump.set_angle_deg(1000.0);
        assert_eq!(jump.angle_deg, 280.0);
        assert_eq!(jump.stroke(), Stroke::Compression);
        // Corrupted non-finite state falls back to 0° and stays finite.
        let mut broken = make_sim();
        broken.angle_deg = f64::NAN;
        broken.step(0.05);
        assert_eq!(broken.angle_deg, 0.0);
        assert_eq!(broken.stroke(), Stroke::Intake);
        broken.angle_deg = f64::INFINITY;
        broken.step(0.05);
        assert_eq!(broken.angle_deg, 0.0);
        broken.angle_deg = f64::NEG_INFINITY;
        broken.step(0.05);
        assert_eq!(broken.angle_deg, 0.0);
    }

    #[test]
    fn reset_restores_initial_state() {
        let mut sim = make_sim();
        sim.trigger_action("exhaust").expect("exhaust");
        sim.trigger_action("pause").expect("pause");
        for _ in 0..5 {
            sim.step(0.05);
        }
        sim.trigger_action("pause").expect("play");
        for _ in 0..5 {
            sim.step(0.05);
        }
        assert!(sim.time > 0.0);
        assert!(sim.angle_deg > 540.0);
        sim.reset(99);
        assert_eq!(sim.angle_deg, 0.0);
        assert_eq!(sim.time, 0.0);
        assert!(!sim.paused);
        assert_eq!(sim.active_actions(), vec!["intake"]);
        assert_eq!(sim.actions()[5].label, "暂停动画 (pause)");
        assert_eq!(sim.gas, sample_gas_particles());
    }

    fn advance_demo(sim: &mut CombustionEngineSim, seconds: f64) {
        let mut left = seconds;
        while left > 1e-9 {
            let dt = left.min(MAX_DT);
            sim.step(dt);
            left -= dt;
        }
    }

    #[test]
    fn ignition_demo_walks_through_five_stages_and_restores() {
        let mut sim = make_sim();
        assert!(sim.ignition_stage().is_none());
        sim.trigger_action("ignite").expect("start ignition demo");
        assert!(sim.ignition_demo);
        assert_eq!(sim.ignition_time, 0.0);
        assert_eq!(sim.active_actions(), vec!["ignite"]);
        assert_eq!(sim.effective_angle(), 345.0);
        assert_eq!(sim.stroke(), Stroke::Compression);
        let output = sim.output();
        assert_eq!(readout(&output, STROKE_LABEL), "压缩冲程 (compression)");
        assert_eq!(readout(&output, ANGLE_LABEL), "345° / 720°");
        assert!(
            readout(&output, IGNITION_LABEL).contains("压缩末期"),
            "ignition readout {:?}",
            readout(&output, IGNITION_LABEL)
        );
        assert!(readout(&output, IGNITION_LABEL).starts_with("0.0 s"));

        // Midpoint of each stage: stage, angle window, readout and highlight.
        let expectations = [
            (
                0.75,
                IgnitionStage::CompressionEnd,
                "压缩末期",
                "压缩冲程 (compression)",
                "345° / 720°",
            ),
            (
                2.35,
                IgnitionStage::Spark,
                "火花塞跳火",
                "压缩冲程 (compression)",
                "358° / 720°",
            ),
            (
                4.0,
                IgnitionStage::Kernel,
                "火焰核形成",
                "做功冲程 (power)",
                "363° / 720°",
            ),
            (
                5.7,
                IgnitionStage::Propagation,
                "火焰传播",
                "做功冲程 (power)",
                "375° / 720°",
            ),
            (
                7.8,
                IgnitionStage::Expansion,
                "燃气膨胀做功",
                "做功冲程 (power)",
                "418° / 720°",
            ),
        ];
        for (target_time, stage, needle, stroke_name, _angle_text) in expectations {
            let mut sim = make_sim();
            sim.trigger_action("ignite").expect("ignite");
            advance_demo(&mut sim, target_time);
            assert!(
                (sim.ignition_time - target_time).abs() < 1e-6,
                "demo time {}",
                sim.ignition_time
            );
            let (current, _) = sim.ignition_stage().expect("stage");
            assert_eq!(current, stage, "t={target_time}");
            let output = sim.output();
            assert!(
                readout(&output, IGNITION_LABEL).contains(needle),
                "t={target_time} readout {:?}",
                readout(&output, IGNITION_LABEL)
            );
            assert_eq!(readout(&output, STROKE_LABEL), stroke_name);
            let expected_angle = format!("{:.0}° / 720°", ignition_angle_at(target_time));
            assert_eq!(readout(&output, ANGLE_LABEL), expected_angle);
            let (lo, hi) = IGNITION_STAGE_ANGLES[stage.index()];
            let angle = sim.effective_angle();
            assert!(
                angle >= lo && angle <= hi,
                "t={target_time} angle {angle} outside {lo}..={hi}"
            );
            assert_eq!(sim.active_actions(), vec!["ignite"]);
        }

        // Demo clamps at the end and no longer advances.
        let mut sim = make_sim();
        sim.trigger_action("ignite").expect("start demo");
        advance_demo(&mut sim, 12.0);
        assert!(
            (sim.ignition_time - IGNITION_DEMO_SECS).abs() < 1e-9,
            "ignition_time {}",
            sim.ignition_time
        );
        assert_eq!(
            sim.ignition_stage().expect("stage").0,
            IgnitionStage::Expansion
        );
        assert_eq!(sim.effective_angle(), 450.0);
        assert_eq!(sim.active_actions(), vec!["ignite"]);

        // Pause freezes the demo and active_actions shows ignite + pause.
        sim.trigger_action("pause").expect("pause");
        assert_eq!(sim.active_actions(), vec!["ignite", "pause"]);
        let frozen = sim.ignition_time;
        sim.step(0.05);
        assert_eq!(sim.ignition_time, frozen);
        sim.trigger_action("pause").expect("resume");

        // Toggling ignite off returns to normal play at the same crank angle.
        sim.trigger_action("ignite").expect("exit demo");
        assert!(!sim.ignition_demo);
        assert_eq!(sim.ignition_time, 0.0);
        assert_eq!(sim.angle_deg, 450.0);
        assert_eq!(sim.active_actions(), vec!["power"]);
        assert_eq!(readout(&sim.output(), IGNITION_LABEL), IGNITION_IDLE);

        // Stroke buttons also leave the demo and jump to the stroke start.
        sim.trigger_action("ignite").expect("start demo");
        assert!(sim.ignition_demo);
        sim.trigger_action("exhaust").expect("jump exhaust");
        assert!(!sim.ignition_demo);
        assert_eq!(sim.ignition_time, 0.0);
        assert_eq!(sim.angle_deg, 540.0);
        assert_eq!(sim.active_actions(), vec!["exhaust"]);
        // Reset clears the demo too.
        sim.trigger_action("ignite").expect("start demo");
        sim.reset(3);
        assert!(!sim.ignition_demo);
        assert_eq!(sim.ignition_time, 0.0);
        assert_eq!(sim.angle_deg, 0.0);
    }

    #[test]
    fn ignition_stage_helpers_cover_boundaries_and_bad_inputs() {
        assert_eq!(
            IgnitionStage::ALL.map(IgnitionStage::index),
            [0, 1, 2, 3, 4]
        );
        for stage in IgnitionStage::ALL {
            assert!(!stage.name_zh().is_empty());
            assert!(!stage.name_full().is_empty());
            assert!(!stage.description().is_empty());
            assert_eq!(IgnitionStage::from_demo_time(stage.start_time()), stage);
            assert!((0.0..=1.0).contains(&stage.progress(stage.end_time())));
        }
        let cases = [
            (0.0, IgnitionStage::CompressionEnd),
            (1.499, IgnitionStage::CompressionEnd),
            (1.5, IgnitionStage::Spark),
            (3.199, IgnitionStage::Spark),
            (3.2, IgnitionStage::Kernel),
            (4.8, IgnitionStage::Propagation),
            (6.6, IgnitionStage::Expansion),
            (9.0, IgnitionStage::Expansion),
            (99.0, IgnitionStage::Expansion),
            (-5.0, IgnitionStage::CompressionEnd),
            (f64::NAN, IgnitionStage::CompressionEnd),
            (f64::INFINITY, IgnitionStage::CompressionEnd),
        ];
        for (time, stage) in cases {
            assert_eq!(IgnitionStage::from_demo_time(time), stage, "t={time}");
        }
        // Angle mapping follows the stage windows and stays finite.
        let angle_cases = [
            (0.0, 345.0),
            (1.5, 356.0),
            (3.2, 360.0),
            (4.8, 365.0),
            (6.6, 385.0),
            (9.0, 450.0),
            (100.0, 450.0),
        ];
        for (time, angle) in angle_cases {
            assert!(
                (ignition_angle_at(time) - angle).abs() < 1e-6,
                "t={time}: {}",
                ignition_angle_at(time)
            );
        }
        assert_eq!(ignition_angle_at(f64::NAN), 345.0);
        assert_eq!(ignition_angle_at(f64::INFINITY), 345.0);
        for step in 0..=180 {
            let t = step as f64 * 0.05;
            let angle = ignition_angle_at(t);
            assert!(angle.is_finite() && (345.0..=450.0).contains(&angle));
        }
    }

    #[test]
    fn gas_particles_are_deterministic_and_fill_cylinder() {
        let a = sample_gas_particles();
        let b = sample_gas_particles();
        assert_eq!(a, b);
        assert_eq!(a.len(), GAS_PARTICLE_COUNT);
        assert_eq!(a.iter().filter(|p| p.fuel).count(), GAS_PARTICLE_COUNT / 2);
        assert!(a.iter().any(|p| p.fuel) && a.iter().any(|p| !p.fuel));

        // Every particle stays finite and inside the bore / chamber at every angle.
        for step in 0..=144 {
            let angle = step as f64 * 5.0;
            let top = piston_top(angle);
            for particle in &a {
                if let Some((pos, color)) = particle_at(angle, particle) {
                    assert!(pos.is_finite(), "angle {angle}: {pos:?}");
                    assert!(color.a == 255, "particle alpha");
                    let radial = (pos.x * pos.x + pos.y * pos.y).sqrt();
                    assert!(
                        radial + PARTICLE_RADIUS <= GAS_BORE_RADIUS + 1e-3,
                        "angle {angle}: particle at {pos:?} leaves bore"
                    );
                    assert!(
                        pos.z > top && pos.z < CHAMBER_TOP,
                        "angle {angle}: particle z {} outside chamber ({top}, {CHAMBER_TOP})",
                        pos.z
                    );
                }
            }
        }
        // Visible counts: empty at 0°, full from mid-intake through the power
        // stroke, then draining during exhaust and empty again at 720°.
        assert_eq!(visible_count(0.0), 0);
        assert!(visible_count(30.0) > 5 && visible_count(30.0) < GAS_PARTICLE_COUNT);
        for angle in [
            90.0, 120.0, 180.0, 270.0, 360.0, 450.0, 530.0, 539.99, 540.0,
        ] {
            assert_eq!(visible_count(angle), GAS_PARTICLE_COUNT, "angle {angle}");
        }
        let mid_exhaust = visible_count(630.0);
        assert!(
            mid_exhaust > 0 && mid_exhaust < GAS_PARTICLE_COUNT,
            "exhaust visible {mid_exhaust}"
        );
        assert!(visible_count(700.0) < mid_exhaust);
        assert_eq!(visible_count(719.99), 0);
        assert_eq!(visible_count(720.0), 0);
        // Exhaust count is monotonically non-increasing.
        let mut previous = GAS_PARTICLE_COUNT;
        for step in 0..=36 {
            let angle = 540.0 + step as f64 * 5.0;
            let count = visible_count(angle);
            assert!(count <= previous, "exhaust count rose at {angle}");
            previous = count;
        }
    }

    #[test]
    fn gas_particles_follow_the_strokes_and_change_color() {
        let gas = sample_gas_particles();
        // Intake: particles that have just entered (high arrival threshold)
        // are still streaming in from the intake port on the left, near the top.
        let angle = 30.0;
        let arriving: Vec<Vec3> = gas
            .iter()
            .filter(|particle| particle.arrive > 0.06)
            .filter_map(|particle| particle_at(angle, particle).map(|(pos, _)| pos))
            .collect();
        assert!(arriving.len() >= 5, "arrivals {}", arriving.len());
        for pos in &arriving {
            assert!(pos.x < -0.4 && pos.z > 7.4, "arrival at {pos:?}");
        }

        // Compression pushes the mixture up toward TDC: mean height rises.
        let z_190 = mean_particle_z(190.0);
        let z_270 = mean_particle_z(270.0);
        let z_350 = mean_particle_z(350.0);
        assert!(z_190 < z_270 && z_270 < z_350, "{z_190} {z_270} {z_350}");
        // Power expands downward: mean height falls.
        let z_370 = mean_particle_z(370.0);
        let z_450 = mean_particle_z(450.0);
        let z_530 = mean_particle_z(530.0);
        assert!(z_370 > z_450 && z_450 > z_530, "{z_370} {z_450} {z_530}");
        // Exhaust: the remaining gas drifts toward the exhaust port on the right.
        let x_550 = mean_particle_x(550.0);
        let x_610 = mean_particle_x(610.0);
        assert!(
            x_610 > x_550 && x_610 > 0.2,
            "exhaust drift x(550)={x_550}, x(610)={x_610}"
        );
        assert!(mean_particle_z(600.0) > piston_top(600.0));

        // Colors: blue/cyan mixture during intake & compression, hot during
        // power, grey during exhaust.
        let mix_colors = [scene::COLOR_FUEL, scene::COLOR_AIR];
        for angle in [90.0, 200.0, 300.0] {
            for particle in &gas {
                let (_, color) = particle_at(angle, particle).expect("visible");
                assert!(mix_colors.contains(&color), "angle {angle} color {color:?}");
            }
        }
        for angle in [360.0, 400.0, 500.0] {
            for particle in &gas {
                let (_, color) = particle_at(angle, particle).expect("visible");
                assert!(
                    !mix_colors.contains(&color) && color != scene::COLOR_EXHAUST_GAS,
                    "angle {angle} should be hot"
                );
                assert!(color.r >= color.b, "hot color {color:?}");
            }
        }
        // At ignition the hottest particles are bright yellow; later they cool to red.
        let hottest = |angle: f64| -> u8 {
            gas.iter()
                .filter_map(|particle| particle_at(angle, particle).map(|(_, c)| c.g))
                .max()
                .unwrap_or(0)
        };
        assert!(hottest(365.0) > hottest(450.0));
        assert!(hottest(450.0) > hottest(530.0));
        for particle in &gas {
            if let Some((_, color)) = particle_at(600.0, particle) {
                assert_eq!(color, scene::COLOR_EXHAUST_GAS);
            }
        }
    }
}
