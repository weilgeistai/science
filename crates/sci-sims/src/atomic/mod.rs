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

use crate::SimDescriptor;
use sci_core::{
    ActionSpec, CameraPreset, ParamSet, Readout, Scene3D, SimError, SimMetadata, SimOutput,
    Simulation, Subject, Vec3,
};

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
    summary: "比较氢原子的两种模型：左边是卢瑟福的行星模型——电子在确定的圆形轨道上绕原子核转（3D 倾斜轨道）；右边是量子力学的电子云模型——电子没有确定轨道，只有概率分布 |ψ|²。可以切换 1s、2s、2p 电子云，还能点按钮看经典电磁理论预言的「电子坍缩」。",
    hint: "拖动旋转 3D 视角，对比左边卢瑟福模型和右边量子力学模型；点「1s / 2s / 2p 轨道」切换右边电子云的形状（球形 / 两层 / 哑铃形）；点「经典预言：电子坍缩」看卢瑟福模型的电子为什么不稳定，再点一次恢复轨道。右上角小窗放大显示当前电子云。",
    note: "小知识：氢原子是最简单的原子，原子核里只有 1 个质子，核外只有 1 个电子。卢瑟福行星模型 (Rutherford model) 根据 α 粒子散射实验提出：原子中心有一个很小、很重的原子核，带负电的电子像行星绕太阳一样在确定的圆形轨道上绕核运动。但按经典电磁理论，电子绕核做圆周运动有加速度，会不断向外辐射电磁波、失去能量，轨道越来越小，很快螺旋坠入原子核——这就是卢瑟福模型的困难（经典电磁预言的不稳定）。量子力学 (quantum mechanics) 用波函数 ψ 描述电子：电子没有确定轨道，也不能同时确定位置和速度，只有电子云 (electron cloud)：越亮的地方电子出现的概率密度 |ψ|² 越大。1s 轨道（基态，能量最低）电子云呈球形，电子最常出现在靠近原子核处；2s 是激发态，电子云分内层和外层，中间有一个概率为零的径向节面；2p 是激发态，电子云呈双叶哑铃形，两叶沿 z 轴分布。能量量子化：氢原子的能量只能取分立的能级 (quantized energy levels)，电子在定态上不辐射能量，所以原子稳定。教学简化：电子云是用波函数概率密度抽样出的 560 个发光点做 3D 示意（不是电子轨迹！也不代表单个电子同时出现在所有点上）；每种轨道都重新缩放到相近的画面半径；原子核尺寸画大了（真实原子核半径约为原子的十万分之一，即 ~10^-15 m 对比 ~10^-10 m）；电子轨道运动的角速度、坍缩动画的时间都被大幅放慢；只展示单电子氢原子的 1s/2s/2p 轨道，不涉及电子自旋、精细结构、多电子原子或薛定谔方程实时求解。",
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

const ACTIONS_OPEN: [ActionSpec; 4] = [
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
];

const ACTIONS_RESTORE: [ActionSpec; 4] = [
    ACTION_COLLAPSE_RESTORE,
    ACTIONS_OPEN[1],
    ACTIONS_OPEN[2],
    ACTIONS_OPEN[3],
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
}

impl Default for HydrogenAtomSim {
    fn default() -> Self {
        Self::new()
    }
}

impl HydrogenAtomSim {
    /// Create the simulation with the 1s orbital selected and cached clouds.
    pub fn new() -> Self {
        Self {
            params: ParamSet::new(Vec::new()).unwrap_or_default(),
            time: 0.0,
            orbital: Orbital::OneS,
            collapse_active: false,
            collapse_time: 0.0,
            clouds: [
                cloud::sample_cloud(Orbital::OneS),
                cloud::sample_cloud(Orbital::TwoS),
                cloud::sample_cloud(Orbital::TwoP),
            ],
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

    fn reset(&mut self, _seed: u64) {
        self.time = 0.0;
        self.orbital = Orbital::OneS;
        self.collapse_active = false;
        self.collapse_time = 0.0;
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
            return Ok(());
        }
        Err(SimError::UnknownAction(id.to_owned()))
    }

    fn active_actions(&self) -> Vec<&'static str> {
        let mut active = vec![self.orbital.action_id()];
        if self.collapse_active {
            active.push(ACTION_COLLAPSE);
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

    #[test]
    fn default_readouts_actions_and_active_actions_are_pinned() {
        let sim = make_sim();
        let output = sim.output();
        assert_eq!(output.readouts.len(), 5);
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
            ]
        );
        assert!(sim.param_set().specs().is_empty());
        assert_eq!(sim.orbital, Orbital::OneS);
        assert!(!sim.collapse_active);
        assert_eq!(sim.collapse_progress(), 0.0);
        assert_eq!(sim.active_actions(), vec!["orbital_1s"]);
        assert_eq!(sim.actions().len(), 4);
        let ids: Vec<&str> = sim.actions().iter().map(|a| a.id).collect();
        assert_eq!(
            ids,
            vec!["collapse", "orbital_1s", "orbital_2s", "orbital_2p"]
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
        sim.step(0.05);
        sim.step(0.05);
        assert!(sim.collapse_time > 0.0);

        sim.reset(99);
        assert_eq!(sim.time, 0.0);
        assert_eq!(sim.orbital, Orbital::OneS);
        assert!(!sim.collapse_active);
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
