//! Car drivetrain: how engine power reaches the wheels in FWD, RWD and AWD.
//!
//! Three selectable layouts share one 3D cutaway:
//! - **AWD/4WD** (default): engine → gearbox (16:32 = 2:1) → transfer case
//!   (1:1) splits power: one branch goes to the front differential (8:20 bevel
//!   pair) and front half shafts, the other through the driveshaft to the rear
//!   differential and rear half shafts — all four wheels are driven.
//! - **FWD** (most common family car): engine → gearbox → front differential
//!   → front half shafts; the rear wheels are passive (grey).
//! - **RWD**: engine → gearbox → driveshaft → rear differential → rear half
//!   shafts; the front wheels are passive.
//!
//! A fourth toggle, "模拟转弯", makes the outer (right) driven wheels turn at
//! 360 rpm and the inner (left) wheels at 240 rpm (average still 300 rpm) while
//! the differential side gears follow the wheels and the spider gears spin.
//!
//! The model lives here; the 3D scene is in `scene.rs`, the gear math and
//! drawing helpers in `gear.rs` and the differential close-up in `inset.rs`.

mod gear;
mod inset;
mod scene;

use crate::SimDescriptor;
use sci_core::{
    ActionSpec, CameraPreset, ParamSet, Readout, Scene3D, SimError, SimMetadata, SimOutput,
    Simulation, Subject, Vec3,
};

/// Static catalog metadata for the car drivetrain simulation.
pub const METADATA: SimMetadata = SimMetadata {
    id: "car_drivetrain",
    title: "汽车传动系统 (Car Drivetrain)",
    subject: Subject::Physics,
    branch: "机械与传动 (Machines & Drivetrain)",
    tags: &[
        "传动系统 (drivetrain)",
        "齿轮 (gears)",
        "差速器 (differential)",
        "前驱与四驱 (FWD & AWD)",
    ],
    summary: "发动机在前面，动力怎样传到轮子上？默认是四驱 AWD/4WD：发动机 → 变速箱（16:32 减速增扭）→ 分动箱分成两路，一路到前差速器带动前轮，一路经传动轴到后差速器带动后轮。点按钮切换前驱 FWD（家用轿车最常见）和后驱 RWD 对比，看哪些轮子驱动、哪些是从动轮；再点「模拟转弯」，看差速器怎样让外侧轮 360 rpm、内侧轮 240 rpm。右上角小窗放大展示差速器与锥齿轮。",
    hint: "拖动旋转 3D 视角，看发动机、变速箱、分动箱、传动轴、差速器、半轴和四个车轮怎样连起来；点「前驱 FWD / 后驱 RWD / 四驱 AWD/4WD」切换布局，亮蓝色是驱动轮、灰色是从动轮；点「模拟转弯」看差速器行星齿轮转动、外侧轮比内侧轮转得快。右上角小窗放大显示锥齿轮与差速器。",
    note: "小知识：前置前驱 FWD 是家用轿车最常见的布局 —— 发动机在前，经变速箱、前差速器、半轴直接带动前轮，后轮只是被拖着走的从动轮（普通家用车整体仍以前驱 FWD 最常见）。后驱 RWD (rear-wheel drive) 常见于豪华轿车、跑车和部分卡车：发动机前置、经传动轴把动力送到后桥差速器带动后轮，前轮从动。如果要让前后四个轮子都有动力就是四驱 AWD/4WD (all-wheel drive)，多见于 SUV、越野车和高性能车：变速箱后接分动箱 (transfer case) 把动力分成两路，一路经前差速器到前轮，另一路经传动轴 (driveshaft) 到后桥差速器 (rear differential)，再过左右半轴 (half shafts) 到后轮。主减速器用一对锥齿轮 (bevel gears) 改变方向 90° 并减速增扭；差速器里的行星齿轮/半轴齿轮让左右轮转弯时以不同转速旋转：外侧轮走的路更长、转得更快，内侧轮转得更慢，平均转速保持不变；变速箱用两对齿轮减速增扭。本模拟的数字：变速箱 16:32 = 2:1，分动箱 1:1，主减速器 8:20 = 2.5:1，总传动比 2 × 1 × 2.5 = 5:1；发动机 1500 rpm 时车轮 300 rpm，扭矩放大约 5 倍；转弯时外侧轮 360 rpm、内侧轮 240 rpm。教学简化：齿轮的齿数、半径和传动比都做了简化，只画固定的一档，没有换挡、离合器和液力变矩器；只演示开放式差速器 (open differential)，没有限滑差速器或差速锁；传动路线是示意性剖面图，不是按真实比例制造的模型；车轮与齿轮的旋转角度被大幅放慢以便观察（真实 1500 rpm 时肉眼根本看不清）；发动机的活塞与曲轴只作示意。",
    canvas_hint: "Shift/右键拖拽旋转视角 · 滚轮缩放 · 双击复位",
};

/// Catalog entry for the car drivetrain simulation.
pub fn descriptor() -> SimDescriptor {
    SimDescriptor {
        metadata: METADATA,
        factory: || Box::new(CarDrivetrainSim::new()),
    }
}

const ACTION_FWD: &str = "fwd";
const ACTION_RWD: &str = "rwd";
const ACTION_AWD: &str = "awd";
const ACTION_TURN: &str = "turn";

const ACTIONS: [ActionSpec; 4] = [
    ActionSpec {
        id: ACTION_FWD,
        label: "前驱 FWD（最常见）(front-wheel drive)",
        description: "切换到前驱 FWD：发动机前置，经变速箱、前差速器和半轴直接带动前轮，后轮从动（家用轿车最常见）",
    },
    ActionSpec {
        id: ACTION_RWD,
        label: "后驱 RWD (rear-wheel drive)",
        description: "切换到后驱 RWD：发动机前置，经变速箱、传动轴把动力送到后桥差速器带动后轮，前轮从动",
    },
    ActionSpec {
        id: ACTION_AWD,
        label: "四驱 AWD/4WD (all-wheel drive)",
        description: "切换到四驱 AWD/4WD：变速箱后接分动箱，把动力分给前差速器并经传动轴送到后桥差速器，四个轮子都驱动",
    },
    ActionSpec {
        id: ACTION_TURN,
        label: "模拟转弯 (turn)",
        description: "打开/关闭模拟转弯：外侧（右）轮 360 rpm、内侧（左）轮 240 rpm，看差速器行星齿轮转动",
    },
];

// ---- Readout labels (pinned copy) ----
pub(crate) const LABEL_LAYOUT: &str = "驱动布局 (layout)";
pub(crate) const LABEL_POWER_PATH: &str = "动力传递路线 (power path)";
pub(crate) const LABEL_GEAR_TRAIN: &str = "齿轮组合 (gear train)";
pub(crate) const LABEL_SPEED_RATIO: &str = "转速与传动比 (speed & ratio)";
pub(crate) const LABEL_REAL_CARS: &str = "现实汽车 (real cars)";

/// Formatted "转速与传动比 (speed & ratio)" readout, built from the gear
/// constants so the numbers always match the model: 1500 rpm ÷ 5 = 300 rpm
/// (torque ×5) going straight; 360 rpm outer / 240 rpm inner while turning.
pub(crate) fn speed_readout(turning: bool) -> String {
    if turning {
        format!(
            "转弯：外侧轮 {} rpm · 内侧轮 {} rpm（差速器让左右轮不同速）",
            gear::TURN_OUTER_RPM,
            gear::TURN_INNER_RPM
        )
    } else {
        format!(
            "发动机 {} rpm ÷ {} = 车轮 {} rpm（扭矩放大约 {} 倍）",
            gear::ENGINE_RPM,
            gear::TOTAL_RATIO,
            gear::WHEEL_RPM,
            gear::TORQUE_MULTIPLIER
        )
    }
}

/// Drivetrain layout shown in the main scene.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Layout {
    /// 前置前驱: front engine directly drives the front wheels; rear wheels
    /// are passive (the most common layout for family cars).
    Fwd,
    /// 前置后驱: front engine sends power through the driveshaft to the rear
    /// axle; front wheels are passive.
    Rwd,
    /// 四驱: transfer case splits power to the front axle and (through the
    /// driveshaft) to the rear axle; all four wheels are driven.
    #[default]
    Awd,
}

impl Layout {
    /// Button id / `active_actions()` entry for this layout.
    pub const fn action_id(self) -> &'static str {
        match self {
            Layout::Fwd => ACTION_FWD,
            Layout::Rwd => ACTION_RWD,
            Layout::Awd => ACTION_AWD,
        }
    }

    fn from_action_id(id: &str) -> Option<Self> {
        match id {
            ACTION_FWD => Some(Layout::Fwd),
            ACTION_RWD => Some(Layout::Rwd),
            ACTION_AWD => Some(Layout::Awd),
            _ => None,
        }
    }

    /// Whether the front axle is driven (FWD and AWD).
    pub const fn is_front_driven(self) -> bool {
        matches!(self, Layout::Fwd | Layout::Awd)
    }

    /// Whether the rear axle is driven (RWD and AWD).
    pub const fn is_rear_driven(self) -> bool {
        matches!(self, Layout::Rwd | Layout::Awd)
    }

    /// Whether a transfer case splits power between the axles (AWD only).
    pub const fn has_transfer_case(self) -> bool {
        matches!(self, Layout::Awd)
    }

    /// Whether the driveshaft is connected to the gearbox/transfer case.
    pub const fn has_driveshaft(self) -> bool {
        matches!(self, Layout::Rwd | Layout::Awd)
    }

    /// Readout value for "驱动布局 (layout)".
    pub const fn readout(self) -> &'static str {
        match self {
            Layout::Fwd => "前驱 (FWD) — 最常见",
            Layout::Rwd => "后驱 (RWD)",
            Layout::Awd => "四驱 (AWD/4WD) — 前后轮都有动力",
        }
    }

    /// Readout value for "动力传递路线 (power path)", built from the gear
    /// tooth counts so the route always matches the drawn gears.
    pub fn power_path(self) -> String {
        let gearbox = format!(
            "{}:{}",
            gear::GEARBOX_DRIVE_TEETH,
            gear::GEARBOX_DRIVEN_TEETH
        );
        let final_drive = format!(
            "{}:{}",
            gear::FINAL_DRIVE_PINION_TEETH,
            gear::FINAL_DRIVE_RING_TEETH
        );
        match self {
            Layout::Fwd => format!(
                "发动机 → 变速箱（{gearbox}）→ 前差速器（{final_drive}）→ 前轮半轴 → 前轮；后轮从动"
            ),
            Layout::Rwd => format!(
                "发动机 → 变速箱（{gearbox}）→ 传动轴 → 后差速器（{final_drive}）→ 后轮半轴 → 后轮；前轮从动"
            ),
            Layout::Awd => format!(
                "发动机 → 变速箱（{gearbox}）→ 分动箱（1:1）→ 前差速器（{final_drive}）→ 前轮；分动箱 → 传动轴 → 后差速器（{final_drive}）→ 后轮"
            ),
        }
    }

    /// Readout value for "齿轮组合 (gear train)", built from the gear
    /// constants (16:32 = 2:1, transfer 1:1, 8:20 = 2.5:1, total 5:1).
    pub fn gear_train(self) -> String {
        format!(
            "变速箱 {}:{}（{}:1）× {}主减速器 {}:{}（{}:1）= 总传动比 {}:1（锥齿轮 + 差速器行星齿轮）",
            gear::GEARBOX_DRIVE_TEETH,
            gear::GEARBOX_DRIVEN_TEETH,
            gear::GEARBOX_RATIO,
            if self.has_transfer_case() {
                format!("分动箱 {}:1 × ", gear::TRANSFER_RATIO)
            } else {
                String::new()
            },
            gear::FINAL_DRIVE_PINION_TEETH,
            gear::FINAL_DRIVE_RING_TEETH,
            gear::FINAL_DRIVE_RATIO,
            gear::TOTAL_RATIO
        )
    }

    /// Readout value for "现实汽车 (real cars)".
    pub const fn real_cars(self) -> &'static str {
        match self {
            Layout::Fwd => "家用轿车最常见：发动机前置、前轮驱动，后轮不驱动",
            Layout::Rwd => "常见于豪华轿车、跑车和部分卡车：前轮不驱动",
            Layout::Awd => {
                "多见于 SUV、越野车和高性能车：四个轮子都驱动；普通家用车整体仍以前驱 FWD 最常见"
            }
        }
    }

    /// Short layout tag shown at the top of the differential inset.
    pub(crate) const fn inset_tag(self) -> &'static str {
        match self {
            Layout::Fwd => "前差速器 (front differential)",
            Layout::Rwd => "后差速器 (rear differential)",
            Layout::Awd => "前 + 后差速器 (front & rear diffs)",
        }
    }
}

/// The car drivetrain simulation.
pub struct CarDrivetrainSim {
    params: ParamSet,
    pub(crate) time: f64,
    pub(crate) layout: Layout,
    pub(crate) turning: bool,
}

impl Default for CarDrivetrainSim {
    fn default() -> Self {
        Self::new()
    }
}

impl CarDrivetrainSim {
    /// Creates the simulation in the default state: AWD, driving straight.
    pub fn new() -> Self {
        Self {
            params: ParamSet::new(Vec::new()).unwrap_or_default(),
            time: 0.0,
            layout: Layout::Awd,
            turning: false,
        }
    }
}

impl Simulation for CarDrivetrainSim {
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
        self.layout = Layout::Awd;
        self.turning = false;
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
        let readouts = vec![
            Readout {
                label: LABEL_LAYOUT.to_owned(),
                value: self.layout.readout().to_owned(),
            },
            Readout {
                label: LABEL_POWER_PATH.to_owned(),
                value: self.layout.power_path(),
            },
            Readout {
                label: LABEL_GEAR_TRAIN.to_owned(),
                value: self.layout.gear_train(),
            },
            Readout {
                label: LABEL_SPEED_RATIO.to_owned(),
                value: speed_readout(self.turning),
            },
            Readout {
                label: LABEL_REAL_CARS.to_owned(),
                value: self.layout.real_cars().to_owned(),
            },
        ];
        let mut scene = Scene3D::default();
        scene::add_drivetrain_scene(self, &mut scene);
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
        &ACTIONS
    }

    fn trigger_action(&mut self, id: &str) -> Result<(), SimError> {
        if let Some(layout) = Layout::from_action_id(id) {
            self.layout = layout;
            return Ok(());
        }
        if id == ACTION_TURN {
            self.turning = !self.turning;
            return Ok(());
        }
        Err(SimError::UnknownAction(id.to_owned()))
    }

    fn active_actions(&self) -> Vec<&'static str> {
        let mut active = vec![self.layout.action_id()];
        if self.turning {
            active.push(ACTION_TURN);
        }
        active
    }

    /// Three-quarter view from the front-right above: all four wheels, the
    /// front engine/gearbox, the transfer case and both differentials fit.
    fn initial_view(&self) -> Option<CameraPreset> {
        Some(CameraPreset {
            yaw: 0.66,
            pitch: 0.52,
            distance: 38.0,
            target: Vec3::new(0.0, 0.0, 1.5),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::car_drivetrain::gear::{
        ENGINE_RPM, FINAL_DRIVE_RATIO, GEARBOX_RATIO, TOTAL_RATIO, TURN_INNER_RPM, TURN_OUTER_RPM,
        WHEEL_RPM,
    };
    use crate::car_drivetrain::scene::{
        COLOR_DRIVESHAFT, COLOR_HALF_SHAFT, COLOR_PINION, COLOR_RING_GEAR, COLOR_SPIDER_GEAR,
        COLOR_TRANSFER_INPUT, COLOR_TRANSFER_OUTPUT, COLOR_WHEEL_DRIVEN, COLOR_WHEEL_PASSIVE,
        FRONT_AXLE_X, REAR_AXLE_X,
    };

    const SPEED_STRAIGHT_PINNED: &str = "发动机 1500 rpm ÷ 5 = 车轮 300 rpm（扭矩放大约 5 倍）";
    const SPEED_TURNING_PINNED: &str =
        "转弯：外侧轮 360 rpm · 内侧轮 240 rpm（差速器让左右轮不同速）";

    fn make_sim() -> CarDrivetrainSim {
        let mut sim = CarDrivetrainSim::new();
        sim.reset(7);
        sim
    }

    fn sim_for_layout(layout: Layout) -> CarDrivetrainSim {
        let mut sim = make_sim();
        sim.layout = layout;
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

    fn label_texts(output: &SimOutput) -> Vec<&'static str> {
        output.scene.labels.iter().map(|l| l.text).collect()
    }

    #[test]
    fn default_awd_readouts_actions_and_active_actions_are_pinned() {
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
                (LABEL_LAYOUT, "四驱 (AWD/4WD) — 前后轮都有动力"),
                (
                    LABEL_POWER_PATH,
                    "发动机 → 变速箱（16:32）→ 分动箱（1:1）→ 前差速器（8:20）→ 前轮；分动箱 → 传动轴 → 后差速器（8:20）→ 后轮"
                ),
                (
                    LABEL_GEAR_TRAIN,
                    "变速箱 16:32（2:1）× 分动箱 1:1 × 主减速器 8:20（2.5:1）= 总传动比 5:1（锥齿轮 + 差速器行星齿轮）"
                ),
                (LABEL_SPEED_RATIO, SPEED_STRAIGHT_PINNED),
                (
                    LABEL_REAL_CARS,
                    "多见于 SUV、越野车和高性能车：四个轮子都驱动；普通家用车整体仍以前驱 FWD 最常见"
                ),
            ]
        );
        assert_eq!(sim.layout, Layout::Awd);
        assert_eq!(Layout::default(), Layout::Awd);
        assert!(!sim.turning);
        assert_eq!(sim.active_actions(), vec!["awd"]);
        assert!(sim.param_set().specs().is_empty());
        assert_eq!(sim.actions().len(), 4);
        let ids: Vec<&str> = sim.actions().iter().map(|a| a.id).collect();
        assert_eq!(ids, vec!["fwd", "rwd", "awd", "turn"]);
        assert_eq!(
            sim.actions()[0].label,
            "前驱 FWD（最常见）(front-wheel drive)"
        );
        assert_eq!(sim.actions()[1].label, "后驱 RWD (rear-wheel drive)");
        assert_eq!(sim.actions()[2].label, "四驱 AWD/4WD (all-wheel drive)");
        assert_eq!(sim.actions()[3].label, "模拟转弯 (turn)");
        assert_eq!(
            sim.actions()[0].description,
            "切换到前驱 FWD：发动机前置，经变速箱、前差速器和半轴直接带动前轮，后轮从动（家用轿车最常见）"
        );
        assert!(sim.actions()[1].description.contains("传动轴"));
        assert!(sim.actions()[2].description.contains("分动箱"));
        assert!(sim.actions()[3].description.contains("360 rpm"));
        // Output is wired to the scene and inset builders.
        let mut expected_scene = Scene3D::default();
        scene::add_drivetrain_scene(&sim, &mut expected_scene);
        assert_eq!(output.scene, expected_scene);
        assert_eq!(output.inset, Some(inset::build_inset(&sim)));
        assert_eq!(output.chart, None);
        assert_eq!(output.histogram, None);
        assert!(output.panels.is_empty());
    }

    #[test]
    fn switching_layout_updates_readouts_active_actions_and_geometry() {
        let mut sim = make_sim();
        let awd = sim.output();
        let awd_labels = label_texts(&awd);
        // AWD: both axles driven, transfer case + driveshaft present.
        for expected in [
            "前差速器 (front differential)",
            "后差速器 (rear differential)",
            "分动箱 (transfer case)",
            "传动轴 (driveshaft)",
            "前轮 (front wheels)",
            "后轮 (rear wheels)",
            "发动机 (engine)",
            "变速箱 (gearbox)",
            "汽车传动系统 (car drivetrain)",
        ] {
            assert!(awd_labels.contains(&expected), "AWD 缺少标签 {expected}");
        }
        assert!(!awd_labels.contains(&"从动轮 (passive)"));

        // FWD: no transfer case, no driveshaft, no rear differential.
        sim.trigger_action("fwd").expect("switch to fwd");
        assert_eq!(sim.layout, Layout::Fwd);
        assert_eq!(sim.active_actions(), vec!["fwd"]);
        let fwd = sim.output();
        let fwd_labels = label_texts(&fwd);
        assert!(fwd_labels.contains(&"从动轮 (passive)"));
        assert!(fwd_labels.contains(&"前差速器 (front differential)"));
        assert!(!fwd_labels.contains(&"分动箱 (transfer case)"));
        assert!(!fwd_labels.contains(&"传动轴 (driveshaft)"));
        assert!(!fwd_labels.contains(&"后差速器 (rear differential)"));
        assert_eq!(readout(&fwd, LABEL_LAYOUT), "前驱 (FWD) — 最常见");
        assert_eq!(
            readout(&fwd, LABEL_POWER_PATH),
            "发动机 → 变速箱（16:32）→ 前差速器（8:20）→ 前轮半轴 → 前轮；后轮从动"
        );
        assert_eq!(
            readout(&fwd, LABEL_GEAR_TRAIN),
            "变速箱 16:32（2:1）× 主减速器 8:20（2.5:1）= 总传动比 5:1（锥齿轮 + 差速器行星齿轮）"
        );
        assert_eq!(readout(&fwd, LABEL_SPEED_RATIO), SPEED_STRAIGHT_PINNED);
        assert_eq!(
            readout(&fwd, LABEL_REAL_CARS),
            "家用轿车最常见：发动机前置、前轮驱动，后轮不驱动"
        );

        // RWD: driveshaft + rear differential, no front differential/shafts.
        sim.trigger_action("rwd").expect("switch to rwd");
        assert_eq!(sim.layout, Layout::Rwd);
        assert_eq!(sim.active_actions(), vec!["rwd"]);
        let rwd = sim.output();
        let rwd_labels = label_texts(&rwd);
        assert!(rwd_labels.contains(&"从动轮 (passive)"));
        assert!(rwd_labels.contains(&"后差速器 (rear differential)"));
        assert!(rwd_labels.contains(&"传动轴 (driveshaft)"));
        assert!(!rwd_labels.contains(&"前差速器 (front differential)"));
        assert!(!rwd_labels.contains(&"分动箱 (transfer case)"));
        assert_eq!(readout(&rwd, LABEL_LAYOUT), "后驱 (RWD)");
        assert_eq!(
            readout(&rwd, LABEL_POWER_PATH),
            "发动机 → 变速箱（16:32）→ 传动轴 → 后差速器（8:20）→ 后轮半轴 → 后轮；前轮从动"
        );
        assert_eq!(
            readout(&rwd, LABEL_REAL_CARS),
            "常见于豪华轿车、跑车和部分卡车：前轮不驱动"
        );

        // Geometry differs across the three layouts.
        assert_ne!(awd.scene, fwd.scene);
        assert_ne!(awd.scene, rwd.scene);
        assert_ne!(fwd.scene, rwd.scene);

        // Clicking the already-active layout is a harmless no-op.
        sim.trigger_action("rwd").expect("same layout no-op");
        assert_eq!(sim.layout, Layout::Rwd);
        assert_eq!(sim.active_actions(), vec!["rwd"]);

        // Back to AWD.
        sim.trigger_action("awd").expect("back to awd");
        assert_eq!(sim.layout, Layout::Awd);
        assert_eq!(sim.active_actions(), vec!["awd"]);
        assert_eq!(sim.output().scene, awd.scene);
    }

    #[test]
    fn layout_geometry_matches_driven_axles() {
        let mut sim = make_sim();
        // Helper counts of key part colours.
        let count_color = |scene: &Scene3D, color: sci_core::Rgba| -> usize {
            let lines = scene.lines.iter().filter(|l| l.color == color).count();
            let spheres = scene.spheres.iter().filter(|s| s.color == color).count();
            lines + spheres
        };
        let diff_colors = |scene: &Scene3D| -> [usize; 5] {
            [
                count_color(scene, COLOR_RING_GEAR),
                count_color(scene, COLOR_PINION),
                count_color(scene, COLOR_SPIDER_GEAR),
                count_color(scene, COLOR_HALF_SHAFT),
                count_color(scene, COLOR_DRIVESHAFT),
            ]
        };
        let awd = diff_colors(&sim.output().scene);
        assert!(
            awd[0] > 0 && awd[1] > 0 && awd[2] > 0,
            "AWD ring/pinion/spider"
        );
        assert!(awd[3] > 0 && awd[4] > 0, "AWD half shafts + driveshaft");
        assert!(count_color(&sim.output().scene, COLOR_TRANSFER_INPUT) > 0);
        assert!(count_color(&sim.output().scene, COLOR_TRANSFER_OUTPUT) > 0);

        sim.trigger_action("fwd").expect("fwd");
        let fwd_scene = sim.output().scene;
        assert!(
            count_color(&fwd_scene, COLOR_DRIVESHAFT) == 0,
            "FWD 无传动轴"
        );
        assert!(
            count_color(&fwd_scene, COLOR_TRANSFER_INPUT) == 0,
            "FWD 无分动箱"
        );
        assert!(
            count_color(&fwd_scene, COLOR_TRANSFER_OUTPUT) == 0,
            "FWD 无分动箱"
        );
        // Only the front differential (ring gear x > 0) and front half shafts.
        assert!(
            fwd_scene
                .lines
                .iter()
                .filter(|l| l.color == COLOR_RING_GEAR)
                .all(|l| l.from.x > 0.0 && l.to.x > 0.0)
        );
        assert!(
            fwd_scene
                .lines
                .iter()
                .filter(|l| l.color == COLOR_HALF_SHAFT)
                .all(|l| (l.from.x - FRONT_AXLE_X).abs() < 0.01)
        );
        // Driven front wheels, passive rear wheels.
        let near = |scene: &Scene3D, x: f32, color: sci_core::Rgba| -> bool {
            scene
                .lines
                .iter()
                .any(|l| l.color == color && (l.from.x - x).abs() < 1.2 && (l.to.x - x).abs() < 1.2)
        };
        assert!(near(&fwd_scene, FRONT_AXLE_X, COLOR_WHEEL_DRIVEN));
        assert!(!near(&fwd_scene, REAR_AXLE_X, COLOR_WHEEL_DRIVEN));
        assert!(near(&fwd_scene, REAR_AXLE_X, COLOR_WHEEL_PASSIVE));
        assert!(!near(&fwd_scene, FRONT_AXLE_X, COLOR_WHEEL_PASSIVE));

        sim.trigger_action("rwd").expect("rwd");
        let rwd_scene = sim.output().scene;
        assert!(
            count_color(&rwd_scene, COLOR_DRIVESHAFT) > 0,
            "RWD 有传动轴"
        );
        assert_eq!(count_color(&rwd_scene, COLOR_TRANSFER_INPUT), 0);
        // Front differential absent: every ring gear is at the rear axle.
        assert!(
            rwd_scene
                .lines
                .iter()
                .filter(|l| l.color == COLOR_RING_GEAR)
                .all(|l| l.from.x < 0.0 && l.to.x < 0.0)
        );
        assert!(
            rwd_scene
                .lines
                .iter()
                .filter(|l| l.color == COLOR_HALF_SHAFT)
                .all(|l| (l.from.x - REAR_AXLE_X).abs() < 0.01)
        );
        assert!(near(&rwd_scene, REAR_AXLE_X, COLOR_WHEEL_DRIVEN));
        assert!(!near(&rwd_scene, FRONT_AXLE_X, COLOR_WHEEL_DRIVEN));
        assert!(near(&rwd_scene, FRONT_AXLE_X, COLOR_WHEEL_PASSIVE));
        assert!(!near(&rwd_scene, REAR_AXLE_X, COLOR_WHEEL_PASSIVE));
    }

    #[test]
    fn turning_toggle_updates_readout_active_actions_and_resets() {
        let mut sim = make_sim();
        sim.trigger_action("turn").expect("turn on");
        assert!(sim.turning);
        assert_eq!(sim.active_actions(), vec!["awd", "turn"]);
        let output = sim.output();
        assert_eq!(readout(&output, LABEL_SPEED_RATIO), SPEED_TURNING_PINNED);
        assert_eq!(
            SPEED_TURNING_PINNED,
            "转弯：外侧轮 360 rpm · 内侧轮 240 rpm（差速器让左右轮不同速）"
        );
        let texts = label_texts(&output);
        assert!(texts.contains(&"外侧轮 360 rpm (outer)"));
        assert!(texts.contains(&"内侧轮 240 rpm (inner)"));
        assert!(
            output
                .scene
                .lines
                .iter()
                .any(|l| l.color == crate::car_drivetrain::scene::COLOR_TURN_OUTER)
        );
        assert!(
            output
                .scene
                .lines
                .iter()
                .any(|l| l.color == crate::car_drivetrain::scene::COLOR_TURN_INNER)
        );

        // Layout change keeps the turn toggle on; ordering: mode first, then turn.
        sim.trigger_action("fwd").expect("fwd");
        assert!(sim.turning);
        assert_eq!(sim.active_actions(), vec!["fwd", "turn"]);
        sim.trigger_action("rwd").expect("rwd");
        assert_eq!(sim.active_actions(), vec!["rwd", "turn"]);

        // Toggling off restores straight-line readout and active list.
        sim.trigger_action("turn").expect("turn off");
        assert!(!sim.turning);
        assert_eq!(sim.active_actions(), vec!["rwd"]);
        let straight = sim.output();
        assert_eq!(readout(&straight, LABEL_SPEED_RATIO), SPEED_STRAIGHT_PINNED);
        assert!(!label_texts(&straight).contains(&"外侧轮 360 rpm (outer)"));

        // Reset returns to AWD straight at t = 0.
        sim.trigger_action("turn").expect("turn on again");
        sim.step(0.05);
        sim.reset(99);
        assert_eq!(sim.time, 0.0);
        assert_eq!(sim.layout, Layout::Awd);
        assert!(!sim.turning);
        assert_eq!(sim.active_actions(), vec!["awd"]);
        assert_eq!(
            readout(&sim.output(), LABEL_SPEED_RATIO),
            SPEED_STRAIGHT_PINNED
        );
    }

    #[test]
    fn unknown_action_is_rejected_without_mutating_state() {
        let mut sim = make_sim();
        sim.trigger_action("turn").expect("turn on");
        for bad in ["nope", "FWD", "AWD", "", "4wd", "front"] {
            assert!(
                matches!(sim.trigger_action(bad), Err(SimError::UnknownAction(message)) if message == bad),
                "should reject {bad}"
            );
        }
        assert_eq!(sim.layout, Layout::Awd);
        assert!(sim.turning);
        assert_eq!(sim.active_actions(), vec!["awd", "turn"]);
    }

    #[test]
    fn step_clamps_dt_and_ignores_non_finite_input() {
        let mut sim = make_sim();
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 0.0, -0.5, -1e9] {
            sim.step(bad);
        }
        assert_eq!(sim.time, 0.0);
        sim.step(1e9);
        assert!((sim.time - 0.05).abs() < 1e-12, "dt clamped to 0.05");
        sim.step(0.02);
        assert!((sim.time - 0.07).abs() < 1e-12);
        for _ in 0..10 {
            sim.step(0.05);
        }
        assert!((sim.time - 0.57).abs() < 1e-9);
        // Overflowing a huge finite time falls back to 0 (stays finite).
        sim.time = f64::MAX;
        sim.step(0.05);
        assert!(sim.time.is_finite());
        sim.reset(0);
        assert_eq!(sim.time, 0.0);
        sim.step(f64::MAX);
        assert!((sim.time - 0.05).abs() < 1e-12);
    }

    #[test]
    fn output_is_deterministic_for_equal_state() {
        let mut a = make_sim();
        let mut b = make_sim();
        for sim in [&mut a, &mut b] {
            sim.trigger_action("rwd").expect("rwd");
            sim.trigger_action("turn").expect("turn");
            for _ in 0..12 {
                sim.step(0.05);
            }
        }
        assert_eq!(a.output(), b.output());
        // Different seeds produce the same deterministic state.
        let mut c = make_sim();
        c.reset(12345);
        assert_eq!(c.output(), make_sim().output());
        // Layout/turn buttons do not rewind time (rotation stays continuous).
        let before_time = a.time;
        a.trigger_action("awd").expect("awd");
        assert_eq!(a.time, before_time);
    }

    #[test]
    fn gear_ratio_numbers_are_consistent_with_readouts() {
        assert_eq!(GEARBOX_RATIO, 2.0);
        assert_eq!(FINAL_DRIVE_RATIO, 2.5);
        assert_eq!(TOTAL_RATIO, 5.0);
        assert_eq!(ENGINE_RPM, 1500.0);
        assert_eq!(WHEEL_RPM, 300.0);
        assert_eq!(TURN_OUTER_RPM, 360.0);
        assert_eq!(TURN_INNER_RPM, 240.0);
        assert_eq!(WHEEL_RPM, ENGINE_RPM / TOTAL_RATIO);
        assert!((TURN_OUTER_RPM / TURN_INNER_RPM - 1.5).abs() < 1e-12);
        // Every layout's readouts mention the ratio 5:1 and the 16:32 / 8:20
        // gear pairs.
        for layout in [Layout::Fwd, Layout::Rwd, Layout::Awd] {
            assert!(layout.power_path().contains("16:32"));
            assert!(layout.power_path().contains("8:20"));
            assert!(layout.gear_train().contains("总传动比 5:1"));
            assert!(layout.gear_train().contains("2:1"));
            assert!(layout.gear_train().contains("2.5:1"));
        }
        assert!(Layout::Awd.gear_train().contains("分动箱 1:1"));
        assert!(!Layout::Fwd.gear_train().contains("分动箱"));
        assert!(!Layout::Rwd.gear_train().contains("分动箱"));
        assert!(SPEED_STRAIGHT_PINNED.contains("1500 rpm"));
        assert!(SPEED_STRAIGHT_PINNED.contains("300 rpm"));
        assert!(SPEED_STRAIGHT_PINNED.contains("5 倍"));
        assert_eq!(
            SPEED_STRAIGHT_PINNED,
            "发动机 1500 rpm ÷ 5 = 车轮 300 rpm（扭矩放大约 5 倍）"
        );
        assert_eq!(
            speed_readout(false),
            SPEED_STRAIGHT_PINNED,
            "speed readout must be built from the gear constants"
        );
        assert_eq!(speed_readout(true), SPEED_TURNING_PINNED);
        for layout in [Layout::Fwd, Layout::Rwd, Layout::Awd] {
            assert_eq!(
                readout(&sim_for_layout(layout).output(), LABEL_POWER_PATH),
                layout.power_path(),
                "power path readout matches the formatted constant"
            );
            assert_eq!(
                readout(&sim_for_layout(layout).output(), LABEL_GEAR_TRAIN),
                layout.gear_train()
            );
        }
    }

    #[test]
    fn metadata_initial_view_and_descriptor_match_the_plan() {
        let sim = make_sim();
        let metadata = sim.metadata();
        assert_eq!(metadata, METADATA);
        assert_eq!(metadata.id, "car_drivetrain");
        assert_eq!(metadata.title, "汽车传动系统 (Car Drivetrain)");
        assert_eq!(metadata.subject, Subject::Physics);
        assert_eq!(metadata.branch, "机械与传动 (Machines & Drivetrain)");
        assert_eq!(
            metadata.tags,
            &[
                "传动系统 (drivetrain)",
                "齿轮 (gears)",
                "差速器 (differential)",
                "前驱与四驱 (FWD & AWD)",
            ]
        );
        // Summary / hint / note / canvas hint content.
        assert!(metadata.summary.contains("四驱"));
        assert!(metadata.summary.contains("前驱"));
        assert!(metadata.summary.contains("差速器"));
        assert!(metadata.hint.contains("前驱 FWD"));
        assert!(metadata.hint.contains("模拟转弯"));
        assert!(
            metadata
                .note
                .contains("前置前驱 FWD 是家用轿车最常见的布局")
        );
        assert!(metadata.note.contains("后驱 RWD"));
        assert!(metadata.note.contains("传动轴"));
        assert!(metadata.note.contains("后桥差速器 (rear differential)"));
        assert!(metadata.note.contains("分动箱 (transfer case)"));
        assert!(metadata.note.contains("半轴 (half shafts)"));
        assert!(metadata.note.contains("AWD/4WD"));
        assert!(metadata.note.contains("锥齿轮 (bevel gears)"));
        assert!(metadata.note.contains("90°"));
        assert!(metadata.note.contains("行星齿轮/半轴齿轮"));
        assert!(metadata.note.contains("变速箱用两对齿轮减速增扭"));
        assert!(metadata.note.contains("16:32 = 2:1"));
        assert!(metadata.note.contains("分动箱 1:1"));
        assert!(metadata.note.contains("8:20 = 2.5:1"));
        assert!(metadata.note.contains("5:1"));
        assert!(metadata.note.contains("1500 rpm"));
        assert!(metadata.note.contains("300 rpm"));
        assert!(metadata.note.contains("360 rpm"));
        assert!(metadata.note.contains("240 rpm"));
        assert!(metadata.note.contains("前驱 FWD 最常见"));
        assert!(metadata.note.contains("教学简化"));
        assert!(metadata.note.contains("开放式差速器"));
        assert!(metadata.note.contains("换挡"));
        assert!(metadata.note.contains("旋转角度"));
        assert!(metadata.canvas_hint.contains("旋转视角"));
        // No superscript-minus glyph (the bundled font lacks it).
        for text in [
            metadata.title,
            metadata.summary,
            metadata.hint,
            metadata.note,
            metadata.canvas_hint,
        ] {
            assert!(!text.contains('⁻'), "avoid unrenderable superscript minus");
        }
        for action in sim.actions() {
            assert!(!action.label.contains('⁻'));
            assert!(!action.description.contains('⁻'));
        }

        let view = sim.initial_view().expect("initial view");
        assert!((0.55..=0.70).contains(&view.yaw), "yaw {}", view.yaw);
        assert!((0.45..=0.60).contains(&view.pitch), "pitch {}", view.pitch);
        assert!(
            (36.0..=44.0).contains(&view.distance),
            "distance {}",
            view.distance
        );
        assert!(
            (0.0..=2.0).contains(&view.target.z),
            "target z {}",
            view.target.z
        );
        assert_eq!(view.target.x, 0.0);
        assert_eq!(view.target.y, 0.0);
        assert!((view.yaw - 0.66).abs() < 1e-6);
        assert!((view.pitch - 0.52).abs() < 1e-6);
        assert!((view.distance - 38.0).abs() < 1e-6);
        assert_eq!(view.target, Vec3::new(0.0, 0.0, 1.5));

        let entry = descriptor();
        assert_eq!(entry.metadata, METADATA);
        let fresh = (entry.factory)();
        assert_eq!(fresh.metadata(), METADATA);
        let output = fresh.output();
        assert_eq!(
            readout(&output, LABEL_LAYOUT),
            "四驱 (AWD/4WD) — 前后轮都有动力"
        );
        assert!(!output.scene.spheres.is_empty());
        assert!(output.inset.is_some());
        assert_eq!(output.chart, None);
    }
}
