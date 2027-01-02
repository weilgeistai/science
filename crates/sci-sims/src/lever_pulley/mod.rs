//! Simple machines: a lever balanced by torques, and a fixed vs movable pulley.
//!
//! Two modes share one 3D scene:
//! - **Lever** (default): the left side always hangs 2 weights at 3 cells
//!   (torque 6); two sliders choose the right-hand weight count `w` (1..4)
//!   and arm `d` (1..6). The beam tilts by `clamp((6 - w*d) * 0.05, ±0.35)`
//!   radians, so equal torques give a level beam, and the larger torque side
//!   sinks.
//! - **Pulley**: a fixed pulley on the left (`F = G`, changes force direction
//!   only) and a movable pulley on the right (`F = G / 2`, half the force but
//!   twice the free-end travel). Toggling `lift` raises both loads 2 cells at
//!   1 cell/s while the fixed free end drops 1× and the movable free end
//!   rises 2×.
//!
//! The model (mode, parameters, actions, readouts) lives here; the main 3D
//! scene is in `scene.rs` and the mode-dependent close-up inset in `inset.rs`.

mod inset;
mod scene;

use crate::SimDescriptor;
use sci_core::{
    ActionSpec, CameraPreset, ParamSet, ParamSpec, Readout, Scene3D, SimError, SimMetadata,
    SimOutput, Simulation, Subject, Vec3,
};

pub(crate) const METADATA: SimMetadata = SimMetadata {
    id: "lever_pulley",
    title: "简单机械：杠杆与滑轮 (Simple Machines: Lever & Pulley)",
    subject: Subject::Physics,
    branch: "力学 (Mechanics)",
    tags: &[
        "杠杆 (lever)",
        "滑轮 (pulley)",
        "杠杆平衡 (lever balance)",
        "省力 (mechanical advantage)",
    ],
    summary: "简单机械用两种模式对比：杠杆模式里，支点上的横杆左边固定挂 2 块砝码在 3 格处（力矩 6），右边用滑块选择砝码数（1~4 块）和力臂（1~6 格），两边力矩相等时横杆水平，哪边力矩大哪边就下沉；滑轮模式里，左边定滑轮 F = G 只改变用力方向，右边动滑轮 F = G / 2 省一半力，点「提升重物」两种重物同时被拉起，动滑轮绳端要多拉一倍距离——省力不省功。",
    hint: "杠杆模式（默认）：拖动「右边砝码数」和「右边力臂」两个滑块，看横杆随两边力矩差倾斜——当砝码数 × 力臂 = 2 × 3 = 6 时横杆水平（平衡）；力矩更大的一边下沉，力臂越长越省力。点「滑轮 (pulley)」切换到滑轮模式，再点「提升重物 (lift)」看左边的定滑轮（F = G，不省力）和右边的动滑轮（F = G / 2，省一半力）同时把重物拉起：定滑轮自由端移动距离 = 重物上升距离，动滑轮自由端移动距离 = 重物上升距离的 2 倍。按钮会变成「放下重物 (lower)」，再点一下重物落回原处。",
    note: "小知识：杠杆的平衡条件是动力 × 动力臂 = 阻力 × 阻力臂（F₁·L₁ = F₂·L₂）。力臂是从支点到力的作用线的距离；在力矩相等时，力臂越长需要的力越小，所以「力臂越长越省力」。定滑轮 (fixed pulley) 的轴固定不动，绳子两边拉力相等，F = G，只能改变用力的方向（例如旗杆顶把向上拉变成向下拉）；动滑轮 (movable pulley) 的轴随重物一起移动，由两段绳子承担物重，所以 F = G / 2，省一半力，但绳端要移动重物上升高度的 2 倍——省力不省功 (W = F·s)。教学简化：绳与滑轮质量和摩擦不计、g 取 10 N/kg、杠杆视为轻质杆、砝码简化成 1 单位 = 1 块，实际机械有摩擦和自重；杠杆倾斜角用线性近似 (θ = 力矩差 × 0.05，限幅 ±0.35 弧度) 只是为了直观展示，不是精确的静力平衡计算；滑轮按理想定滑轮 / 动滑轮演示，不涉及滑轮组多段绳子和绳子弹性。",
    canvas_hint: "拖动滑块改变右边砝码数和力臂 · 点击按钮切换杠杆 / 滑轮模式 · Shift/右键拖拽旋转视角 · 滚轮缩放 · 双击复位",
};

/// Catalog entry for the lever & pulley simulation.
pub fn descriptor() -> SimDescriptor {
    SimDescriptor {
        metadata: METADATA,
        factory: || Box::new(LeverPulleySim::new()),
    }
}

const ACTION_MODE_LEVER: &str = "mode_lever";
const ACTION_MODE_PULLEY: &str = "mode_pulley";
const ACTION_LIFT: &str = "lift";

const MODE_LEVER_BUTTON: ActionSpec = ActionSpec {
    id: ACTION_MODE_LEVER,
    label: "杠杆 (lever)",
    description: "切换到杠杆模式：拖动滑块改变右边砝码数和力臂，观察横杆按力矩差倾斜",
};

const MODE_PULLEY_BUTTON: ActionSpec = ActionSpec {
    id: ACTION_MODE_PULLEY,
    label: "滑轮 (pulley)",
    description: "切换到滑轮模式：对比定滑轮与动滑轮，点「提升重物」看两种滑轮同时拉起重物",
};

const LIFT_OFF_BUTTON: ActionSpec = ActionSpec {
    id: ACTION_LIFT,
    label: "提升重物 (lift)",
    description: "让定滑轮和动滑轮同时把重物拉起：定滑轮自由端移动 1 倍距离，动滑轮自由端移动 2 倍距离",
};

const LIFT_ON_BUTTON: ActionSpec = ActionSpec {
    id: ACTION_LIFT,
    label: "放下重物 (lower)",
    description: "把重物放回原处，自由端也回到起始位置",
};

const ACTIONS_LIFT_OFF: [ActionSpec; 3] = [MODE_LEVER_BUTTON, MODE_PULLEY_BUTTON, LIFT_OFF_BUTTON];

const ACTIONS_LIFT_ON: [ActionSpec; 3] = [MODE_LEVER_BUTTON, MODE_PULLEY_BUTTON, LIFT_ON_BUTTON];

const PARAM_WEIGHT: &str = "lever_weight";
const PARAM_ARM: &str = "lever_arm";

const WEIGHT_MIN: f64 = 1.0;
const WEIGHT_MAX: f64 = 4.0;
const WEIGHT_DEFAULT: f64 = 1.0;
const ARM_MIN: f64 = 1.0;
const ARM_MAX: f64 = 6.0;
const ARM_DEFAULT: f64 = 6.0;

/// Fixed left-side load: 2 weights at 3 cells.
pub(crate) const LEFT_WEIGHTS: usize = 2;
/// Fixed left-side arm in cells.
pub(crate) const LEFT_ARM: usize = 3;
/// Fixed left-side torque: 2 × 3 = 6.
pub(crate) const LEFT_TORQUE: usize = LEFT_WEIGHTS * LEFT_ARM;

/// Tilt per unit torque difference (radians).
const TILT_PER_TORQUE: f64 = 0.05;
/// Maximum beam tilt (radians).
const TILT_LIMIT: f64 = 0.35;

/// Maximum lift rise in cells.
pub(crate) const RISE_MAX: f64 = 2.0;
/// Lifting/lowering speed in cells per second.
const LIFT_SPEED: f64 = 1.0;

const READOUT_LABEL_MODE: &str = "模式 (mode)";
const READOUT_LABEL_FORMULA: &str = "当前公式 (formula)";
const READOUT_LABEL_STATE: &str = "状态 (state)";
const READOUT_LABEL_RULE: &str = "结论 (rule)";
const READOUT_LABEL_EXAMPLE: &str = "生活例子 (example)";

const RULE_LEVER: &str = "杠杆平衡条件：F₁·L₁ = F₂·L₂；力臂越长越省力";
const RULE_PULLEY: &str = "省力不省功：W = F·s；动滑轮省一半力，绳端要多拉一倍距离";
const EXAMPLE_LEVER: &str = "跷跷板、剪刀、撬棍、天平都是杠杆";
const EXAMPLE_PULLEY: &str = "旗杆顶的定滑轮改变用力方向；起重机吊钩的动滑轮省力";
const FORMULA_PULLEY: &str = "定滑轮：F = G（不省力）｜ 动滑轮：F = G / 2（省一半力，费一倍距离）";

const STATE_LIFTING: &str = "重物上升中 (lifting)";
const STATE_IDLE: &str = "重物静止 (idle)";

/// Right-side moment labels for every `(weights 1..=4, arm 1..=6)` pair.
const RIGHT_MOMENT_LABELS: [&str; 24] = [
    "1 块 × 1 格 = 1",
    "1 块 × 2 格 = 2",
    "1 块 × 3 格 = 3",
    "1 块 × 4 格 = 4",
    "1 块 × 5 格 = 5",
    "1 块 × 6 格 = 6",
    "2 块 × 1 格 = 2",
    "2 块 × 2 格 = 4",
    "2 块 × 3 格 = 6",
    "2 块 × 4 格 = 8",
    "2 块 × 5 格 = 10",
    "2 块 × 6 格 = 12",
    "3 块 × 1 格 = 3",
    "3 块 × 2 格 = 6",
    "3 块 × 3 格 = 9",
    "3 块 × 4 格 = 12",
    "3 块 × 5 格 = 15",
    "3 块 × 6 格 = 18",
    "4 块 × 1 格 = 4",
    "4 块 × 2 格 = 8",
    "4 块 × 3 格 = 12",
    "4 块 × 4 格 = 16",
    "4 块 × 5 格 = 20",
    "4 块 × 6 格 = 24",
];

/// Right-arm labels for the close-up inset (`arm 1..=6`).
const RIGHT_ARM_LABELS: [&str; 6] = ["L₂ = 1", "L₂ = 2", "L₂ = 3", "L₂ = 4", "L₂ = 5", "L₂ = 6"];

/// Static label for the right-side moment `w 块 × d 格 = w*d`.
pub(crate) fn right_moment_label(weights: usize, arm: usize) -> &'static str {
    let w = weights.clamp(1, 4);
    let d = arm.clamp(1, 6);
    let index = (w - 1) * 6 + (d - 1);
    RIGHT_MOMENT_LABELS.get(index).copied().unwrap_or("")
}

/// Static label for the right arm in the lever close-up.
pub(crate) fn right_arm_label(arm: usize) -> &'static str {
    let d = arm.clamp(1, 6);
    RIGHT_ARM_LABELS.get(d - 1).copied().unwrap_or("")
}

/// Which simple machine is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    /// Lever balance mode (default).
    #[default]
    Lever,
    /// Fixed vs movable pulley mode.
    Pulley,
}

impl Mode {
    /// Button / `active_actions()` action id for this mode.
    pub const fn action_id(self) -> &'static str {
        match self {
            Mode::Lever => ACTION_MODE_LEVER,
            Mode::Pulley => ACTION_MODE_PULLEY,
        }
    }

    /// Readout value / label for this mode.
    pub const fn label(self) -> &'static str {
        match self {
            Mode::Lever => "杠杆 (lever)",
            Mode::Pulley => "滑轮 (pulley)",
        }
    }
}

/// Which side sinks on the lever.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Balance {
    /// Left torque equals right torque; the beam is level.
    Balanced,
    /// Left torque is larger; the left side sinks and the right end rises.
    LeftSinks,
    /// Right torque is larger; the right side sinks.
    RightSinks,
}

impl Balance {
    /// Pinned status readout / scene label.
    pub const fn label(self) -> &'static str {
        match self {
            Balance::Balanced => "平衡 (balanced)",
            Balance::LeftSinks => "左边下沉 (left sinks down)",
            Balance::RightSinks => "右边下沉 (right sinks down)",
        }
    }
}

/// Lever & pulley simulation state.
pub struct LeverPulleySim {
    params: ParamSet,
    pub(crate) time: f64,
    pub(crate) mode: Mode,
    pub(crate) lift: bool,
    pub(crate) rise: f64,
}

impl Default for LeverPulleySim {
    fn default() -> Self {
        Self::new()
    }
}

impl LeverPulleySim {
    /// Creates the simulation in lever mode with the default balanced setup.
    pub fn new() -> Self {
        let params = ParamSet::new(vec![
            ParamSpec {
                id: PARAM_WEIGHT,
                label: "右边砝码数 (weights on right)",
                description: "右边挂几块砝码（每块按 1 单位计）：右边力矩 = 砝码数 × 右边力臂，等于左边 6 块·格 时平衡",
                min: WEIGHT_MIN,
                max: WEIGHT_MAX,
                default: WEIGHT_DEFAULT,
                step: 1.0,
                unit: "块",
            },
            ParamSpec {
                id: PARAM_ARM,
                label: "右边力臂 (right arm)",
                description: "右边砝码离支点的格数：左边固定为 2 块 × 3 格 = 6 块·格，右边力矩等于 6 时横杆水平",
                min: ARM_MIN,
                max: ARM_MAX,
                default: ARM_DEFAULT,
                step: 1.0,
                unit: "格",
            },
        ])
        .unwrap_or_default();
        Self {
            params,
            time: 0.0,
            mode: Mode::Lever,
            lift: false,
            rise: 0.0,
        }
    }

    /// Right-side weight count after rounding and clamping to 1..=4.
    pub(crate) fn right_weights(&self) -> usize {
        let value = self
            .params
            .get(PARAM_WEIGHT)
            .filter(|value| value.is_finite())
            .unwrap_or(WEIGHT_DEFAULT);
        (value.round() as usize).clamp(1, 4)
    }

    /// Right-side arm in cells after rounding and clamping to 1..=6.
    pub(crate) fn right_arm(&self) -> usize {
        let value = self
            .params
            .get(PARAM_ARM)
            .filter(|value| value.is_finite())
            .unwrap_or(ARM_DEFAULT);
        (value.round() as usize).clamp(1, 6)
    }

    /// Left-side torque: 2 weights × 3 cells = 6.
    pub(crate) fn left_torque(&self) -> usize {
        LEFT_TORQUE
    }

    /// Right-side torque: `w × d`.
    pub(crate) fn right_torque(&self) -> usize {
        self.right_weights() * self.right_arm()
    }

    /// Beam tilt in radians, positive raising the right end.
    pub(crate) fn tilt(&self) -> f64 {
        let diff = self.left_torque() as f64 - self.right_torque() as f64;
        (diff * TILT_PER_TORQUE).clamp(-TILT_LIMIT, TILT_LIMIT)
    }

    /// Which side of the lever sinks.
    pub(crate) fn balance(&self) -> Balance {
        match self.right_torque().cmp(&self.left_torque()) {
            std::cmp::Ordering::Less => Balance::LeftSinks,
            std::cmp::Ordering::Equal => Balance::Balanced,
            std::cmp::Ordering::Greater => Balance::RightSinks,
        }
    }

    /// Lift rise sanitized to a finite `0..=2` value for rendering.
    pub(crate) fn rise_f32(&self) -> f32 {
        let rise = if self.rise.is_finite() {
            self.rise.clamp(0.0, RISE_MAX)
        } else {
            0.0
        };
        rise as f32
    }

    fn readouts(&self) -> Vec<Readout> {
        let (formula, state, rule, example) = match self.mode {
            Mode::Lever => {
                let w = self.right_weights();
                let d = self.right_arm();
                let moment = w * d;
                (
                    format!(
                        "左边：2 块 × 3 格 = 6 块·格 ｜ 右边：{w} 块 × {d} 格 = {moment} 块·格"
                    ),
                    self.balance().label().to_owned(),
                    RULE_LEVER.to_owned(),
                    EXAMPLE_LEVER.to_owned(),
                )
            }
            Mode::Pulley => (
                FORMULA_PULLEY.to_owned(),
                if self.lift { STATE_LIFTING } else { STATE_IDLE }.to_owned(),
                RULE_PULLEY.to_owned(),
                EXAMPLE_PULLEY.to_owned(),
            ),
        };
        vec![
            Readout {
                label: READOUT_LABEL_MODE.to_owned(),
                value: self.mode.label().to_owned(),
            },
            Readout {
                label: READOUT_LABEL_FORMULA.to_owned(),
                value: formula,
            },
            Readout {
                label: READOUT_LABEL_STATE.to_owned(),
                value: state,
            },
            Readout {
                label: READOUT_LABEL_RULE.to_owned(),
                value: rule,
            },
            Readout {
                label: READOUT_LABEL_EXAMPLE.to_owned(),
                value: example,
            },
        ]
    }
}

impl Simulation for LeverPulleySim {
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
        self.mode = Mode::Lever;
        self.lift = false;
        self.rise = 0.0;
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
        if self.mode == Mode::Pulley {
            if !self.rise.is_finite() {
                self.rise = 0.0;
            }
            let target = if self.lift { RISE_MAX } else { 0.0 };
            let delta = LIFT_SPEED * dt;
            if self.rise < target {
                self.rise = (self.rise + delta).min(target);
            } else if self.rise > target {
                self.rise = (self.rise - delta).max(target);
            }
            self.rise = self.rise.clamp(0.0, RISE_MAX);
        }
    }

    fn output(&self) -> SimOutput {
        let mut scene = Scene3D::default();
        scene::add_scene(self, &mut scene);
        SimOutput {
            scene,
            inset: Some(inset::build_inset(self)),
            chart: None,
            histogram: None,
            panels: Vec::new(),
            readouts: self.readouts(),
        }
    }

    fn actions(&self) -> &[ActionSpec] {
        if self.lift {
            &ACTIONS_LIFT_ON
        } else {
            &ACTIONS_LIFT_OFF
        }
    }

    fn trigger_action(&mut self, id: &str) -> Result<(), SimError> {
        match id {
            ACTION_MODE_LEVER => {
                self.mode = Mode::Lever;
                Ok(())
            }
            ACTION_MODE_PULLEY => {
                self.mode = Mode::Pulley;
                Ok(())
            }
            ACTION_LIFT => {
                self.lift = !self.lift;
                Ok(())
            }
            _ => Err(SimError::UnknownAction(id.to_owned())),
        }
    }

    fn active_actions(&self) -> Vec<&'static str> {
        let mut active = vec![self.mode.action_id()];
        if self.mode == Mode::Pulley && self.lift {
            active.push(ACTION_LIFT);
        }
        active
    }

    fn initial_view(&self) -> Option<CameraPreset> {
        Some(CameraPreset {
            yaw: 0.0,
            pitch: 0.25,
            distance: 44.0,
            target: Vec3::new(0.0, 0.0, 4.5),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_sim() -> LeverPulleySim {
        let mut sim = LeverPulleySim::new();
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

    #[test]
    fn metadata_initial_view_and_descriptor_match_the_spec() {
        let sim = make_sim();
        let meta = sim.metadata();
        assert_eq!(meta, METADATA);
        assert_eq!(meta.id, "lever_pulley");
        assert_eq!(
            meta.title,
            "简单机械：杠杆与滑轮 (Simple Machines: Lever & Pulley)"
        );
        assert_eq!(meta.subject, Subject::Physics);
        assert_eq!(meta.branch, "力学 (Mechanics)");
        assert_eq!(
            meta.tags,
            &[
                "杠杆 (lever)",
                "滑轮 (pulley)",
                "杠杆平衡 (lever balance)",
                "省力 (mechanical advantage)",
            ]
        );
        for needle in ["杠杆", "滑轮", "F = G / 2", "定滑轮", "动滑轮"] {
            assert!(meta.summary.contains(needle), "summary missing {needle}");
        }
        for needle in ["右边砝码数", "右边力臂", "提升重物", "滑轮 (pulley)"] {
            assert!(meta.hint.contains(needle), "hint missing {needle}");
        }
        for needle in [
            "教学简化",
            "绳与滑轮质量和摩擦不计",
            "g 取 10 N/kg",
            "杠杆视为轻质杆",
            "砝码简化成 1 单位 = 1 块",
            "实际机械有摩擦和自重",
            "F₁·L₁ = F₂·L₂",
            "W = F·s",
        ] {
            assert!(meta.note.contains(needle), "note missing {needle}");
        }
        assert!(meta.canvas_hint.contains("旋转视角"));

        let view = sim.initial_view().expect("initial view");
        assert_eq!(
            view,
            CameraPreset {
                yaw: 0.0,
                pitch: 0.25,
                distance: 44.0,
                target: Vec3::new(0.0, 0.0, 4.5),
            }
        );

        let entry = descriptor();
        assert_eq!(entry.metadata, METADATA);
        let fresh = (entry.factory)();
        assert_eq!(fresh.metadata(), METADATA);
        let output = fresh.output();
        assert_eq!(output.readouts.len(), 5);
        assert_eq!(readout(&output, READOUT_LABEL_MODE), "杠杆 (lever)");
        assert!(output.inset.is_some());
        assert_eq!(output.chart, None);
        assert_eq!(output.histogram, None);
        assert!(output.panels.is_empty());
    }

    #[test]
    fn default_lever_is_balanced_with_pinned_readouts() {
        let sim = make_sim();
        assert_eq!(sim.mode, Mode::Lever);
        assert!(!sim.lift);
        assert_eq!(sim.rise, 0.0);
        assert_eq!(sim.time, 0.0);
        assert_eq!(sim.right_weights(), 1);
        assert_eq!(sim.right_arm(), 6);
        assert_eq!(sim.left_torque(), 6);
        assert_eq!(sim.right_torque(), 6);
        assert_eq!(sim.balance(), Balance::Balanced);
        assert_eq!(sim.tilt(), 0.0);

        let output = sim.output();
        let pairs: Vec<(&str, &str)> = output
            .readouts
            .iter()
            .map(|r| (r.label.as_str(), r.value.as_str()))
            .collect();
        assert_eq!(
            pairs,
            vec![
                ("模式 (mode)", "杠杆 (lever)"),
                (
                    "当前公式 (formula)",
                    "左边：2 块 × 3 格 = 6 块·格 ｜ 右边：1 块 × 6 格 = 6 块·格"
                ),
                ("状态 (state)", "平衡 (balanced)"),
                ("结论 (rule)", "杠杆平衡条件：F₁·L₁ = F₂·L₂；力臂越长越省力"),
                ("生活例子 (example)", "跷跷板、剪刀、撬棍、天平都是杠杆"),
            ]
        );
        assert_eq!(sim.active_actions(), vec!["mode_lever"]);
        assert_eq!(output, sim.output(), "output is deterministic");
    }

    #[test]
    fn params_specs_defaults_and_clamping() {
        let mut sim = make_sim();
        let specs = sim.param_set().specs();
        assert_eq!(specs.len(), 2);
        let weight = &specs[0];
        assert_eq!(weight.id, "lever_weight");
        assert_eq!(weight.label, "右边砝码数 (weights on right)");
        assert_eq!(
            (
                weight.min,
                weight.max,
                weight.default,
                weight.step,
                weight.unit
            ),
            (1.0, 4.0, 1.0, 1.0, "块")
        );
        let arm = &specs[1];
        assert_eq!(arm.id, "lever_arm");
        assert_eq!(arm.label, "右边力臂 (right arm)");
        assert_eq!(
            (arm.min, arm.max, arm.default, arm.step, arm.unit),
            (1.0, 6.0, 6.0, 1.0, "格")
        );
        assert_eq!(sim.param_set().get(PARAM_WEIGHT), Some(1.0));
        assert_eq!(sim.param_set().get(PARAM_ARM), Some(6.0));

        assert_eq!(sim.param_set_mut().set(PARAM_WEIGHT, 9.0).unwrap(), 4.0);
        assert_eq!(sim.param_set_mut().set(PARAM_ARM, 0.0).unwrap(), 1.0);
        assert!(matches!(
            sim.param_set_mut().set(PARAM_WEIGHT, f64::NAN),
            Err(SimError::NonFiniteValue { .. })
        ));

        // Non-integer slider writes are rounded to whole weights / cells.
        sim.param_set_mut().set(PARAM_WEIGHT, 2.4).unwrap();
        sim.param_set_mut().set(PARAM_ARM, 2.6).unwrap();
        assert_eq!(sim.right_weights(), 2);
        assert_eq!(sim.right_arm(), 3);
        assert_eq!(sim.right_torque(), 6);
        assert_eq!(sim.balance(), Balance::Balanced);
    }

    #[test]
    fn every_weight_arm_combination_balances_tilts_and_updates_readouts() {
        let mut sim = make_sim();
        let (mut balanced, mut left, mut right) = (0, 0, 0);
        for w in 1..=4 {
            for d in 1..=6 {
                sim.param_set_mut().set(PARAM_WEIGHT, w as f64).unwrap();
                sim.param_set_mut().set(PARAM_ARM, d as f64).unwrap();
                let moment = w * d;
                let expected = if moment == LEFT_TORQUE {
                    Balance::Balanced
                } else if moment < LEFT_TORQUE {
                    Balance::LeftSinks
                } else {
                    Balance::RightSinks
                };
                assert_eq!(sim.balance(), expected, "w={w} d={d}");
                let theta = sim.tilt();
                match expected {
                    Balance::Balanced => {
                        assert_eq!(theta, 0.0, "w={w} d={d}");
                        balanced += 1;
                    }
                    Balance::LeftSinks => {
                        assert!(theta > 0.0, "w={w} d={d} θ={theta}");
                        assert!(theta <= TILT_LIMIT, "w={w} d={d} θ={theta}");
                        left += 1;
                    }
                    Balance::RightSinks => {
                        assert!(theta < 0.0, "w={w} d={d} θ={theta}");
                        assert!(theta >= -TILT_LIMIT, "w={w} d={d} θ={theta}");
                        right += 1;
                    }
                }
                let output = sim.output();
                assert_eq!(readout(&output, READOUT_LABEL_STATE), expected.label());
                assert_eq!(
                    readout(&output, READOUT_LABEL_FORMULA),
                    format!(
                        "左边：2 块 × 3 格 = 6 块·格 ｜ 右边：{w} 块 × {d} 格 = {moment} 块·格"
                    )
                );
                let labels: Vec<&str> = output.scene.labels.iter().map(|l| l.text).collect();
                assert!(labels.contains(&expected.label()), "w={w} d={d}");
                assert!(labels.contains(&right_moment_label(w, d)), "w={w} d={d}");
                assert_eq!(
                    right_moment_label(w, d),
                    format!("{w} 块 × {d} 格 = {moment}")
                );
            }
        }
        assert_eq!(balanced, 3, "1×6, 2×3, 3×2");
        assert_eq!(left, 9);
        assert_eq!(right, 12);
    }

    #[test]
    fn tilt_formula_sign_clamp_and_monotonicity() {
        let mut sim = make_sim();
        for (w, d, expected) in [
            (1, 3, 0.15_f64),
            (2, 2, 0.10),
            (2, 3, 0.0),
            (2, 6, -0.30),
            (4, 6, -0.35),
            (1, 1, 0.25),
            (3, 4, -0.30),
            (1, 6, 0.0),
        ] {
            sim.param_set_mut().set(PARAM_WEIGHT, w as f64).unwrap();
            sim.param_set_mut().set(PARAM_ARM, d as f64).unwrap();
            let expected = expected.clamp(-TILT_LIMIT, TILT_LIMIT);
            assert!(
                (sim.tilt() - expected).abs() < 1e-9,
                "w={w} d={d} θ={} expected {expected}",
                sim.tilt()
            );
        }

        // Fixed weight 1: a longer arm lowers the right torque, so θ decreases.
        sim.param_set_mut().set(PARAM_WEIGHT, 1.0).unwrap();
        let mut previous = f64::INFINITY;
        for d in 1..=6 {
            sim.param_set_mut().set(PARAM_ARM, d as f64).unwrap();
            let theta = sim.tilt();
            assert!(theta < previous, "arm {d} θ={theta} prev={previous}");
            previous = theta;
        }

        // Fixed arm 6: more weights lower θ monotonically until the clamp.
        sim.param_set_mut().set(PARAM_ARM, 6.0).unwrap();
        let mut previous = f64::INFINITY;
        for w in 1..=4 {
            sim.param_set_mut().set(PARAM_WEIGHT, w as f64).unwrap();
            let theta = sim.tilt();
            assert!(theta <= previous, "weight {w} θ={theta} prev={previous}");
            if w <= 2 {
                assert!(theta < previous, "weight {w} θ={theta} prev={previous}");
            }
            previous = theta;
        }
        assert_eq!(sim.tilt(), -TILT_LIMIT);
    }

    #[test]
    fn mode_switch_updates_readouts_labels_and_active_actions() {
        let mut sim = make_sim();
        sim.trigger_action(ACTION_MODE_PULLEY).unwrap();
        assert_eq!(sim.mode, Mode::Pulley);
        assert_eq!(sim.active_actions(), vec!["mode_pulley"]);

        let actions = sim.actions();
        assert_eq!(actions.len(), 3);
        assert_eq!(
            actions.iter().map(|a| a.id).collect::<Vec<_>>(),
            vec!["mode_lever", "mode_pulley", "lift"]
        );
        assert_eq!(actions[0].label, "杠杆 (lever)");
        assert_eq!(actions[1].label, "滑轮 (pulley)");
        assert_eq!(actions[2].label, "提升重物 (lift)");

        let output = sim.output();
        assert_eq!(readout(&output, READOUT_LABEL_MODE), "滑轮 (pulley)");
        assert_eq!(
            readout(&output, READOUT_LABEL_FORMULA),
            "定滑轮：F = G（不省力）｜ 动滑轮：F = G / 2（省一半力，费一倍距离）"
        );
        assert_eq!(readout(&output, READOUT_LABEL_STATE), "重物静止 (idle)");
        assert_eq!(
            readout(&output, READOUT_LABEL_RULE),
            "省力不省功：W = F·s；动滑轮省一半力，绳端要多拉一倍距离"
        );
        assert_eq!(
            readout(&output, READOUT_LABEL_EXAMPLE),
            "旗杆顶的定滑轮改变用力方向；起重机吊钩的动滑轮省力"
        );

        sim.trigger_action(ACTION_MODE_LEVER).unwrap();
        assert_eq!(sim.mode, Mode::Lever);
        assert_eq!(sim.active_actions(), vec!["mode_lever"]);
        let output = sim.output();
        assert_eq!(readout(&output, READOUT_LABEL_MODE), "杠杆 (lever)");
        assert_eq!(readout(&output, READOUT_LABEL_STATE), "平衡 (balanced)");
    }

    #[test]
    fn lift_toggles_label_animates_bounds_and_orders_active_actions() {
        let mut sim = make_sim();
        sim.trigger_action(ACTION_MODE_PULLEY).unwrap();
        sim.trigger_action(ACTION_LIFT).unwrap();
        assert!(sim.lift);
        assert_eq!(sim.active_actions(), vec!["mode_pulley", "lift"]);
        assert_eq!(sim.actions()[2].id, "lift");
        assert_eq!(sim.actions()[2].label, "放下重物 (lower)");
        let output = sim.output();
        assert_eq!(readout(&output, READOUT_LABEL_STATE), STATE_LIFTING);

        // 1.0 cell/s and dt clamp 0.05 => 0.5 cell after 10 steps.
        for _ in 0..10 {
            sim.step(0.05);
        }
        assert!((sim.rise - 0.5).abs() < 1e-12, "rise {}", sim.rise);

        // Holds at the 2.0-cell ceiling.
        for _ in 0..100 {
            sim.step(0.05);
        }
        assert_eq!(sim.rise, RISE_MAX);

        // Turning lift off lowers at 1.0 cell/s back to 0.
        sim.trigger_action(ACTION_LIFT).unwrap();
        assert!(!sim.lift);
        assert_eq!(sim.active_actions(), vec!["mode_pulley"]);
        assert_eq!(sim.actions()[2].label, "提升重物 (lift)");
        let output = sim.output();
        assert_eq!(readout(&output, READOUT_LABEL_STATE), STATE_IDLE);
        for _ in 0..7 {
            sim.step(0.05);
        }
        assert!((sim.rise - 1.65).abs() < 1e-12, "rise {}", sim.rise);
        for _ in 0..100 {
            sim.step(0.05);
        }
        assert_eq!(sim.rise, 0.0);

        // A huge dt is clamped to 0.05 s.
        sim.trigger_action(ACTION_LIFT).unwrap();
        sim.step(1e9);
        assert!((sim.rise - 0.05).abs() < 1e-12, "rise {}", sim.rise);
    }

    #[test]
    fn lift_toggle_is_inactive_and_frozen_in_lever_mode() {
        let mut sim = make_sim();
        sim.trigger_action(ACTION_LIFT).unwrap();
        assert!(sim.lift);
        assert_eq!(sim.active_actions(), vec!["mode_lever"]);
        assert_eq!(sim.actions()[2].label, "放下重物 (lower)");
        for _ in 0..10 {
            sim.step(0.05);
        }
        assert_eq!(sim.rise, 0.0, "lever mode never animates rise");

        sim.trigger_action(ACTION_MODE_PULLEY).unwrap();
        assert_eq!(sim.active_actions(), vec!["mode_pulley", "lift"]);
        sim.step(0.05);
        assert!((sim.rise - 0.05).abs() < 1e-12, "rise {}", sim.rise);
    }

    #[test]
    fn reset_restores_lever_mode_lift_off_rise_zero_and_time_zero() {
        let mut sim = make_sim();
        sim.param_set_mut().set(PARAM_WEIGHT, 3.0).unwrap();
        sim.trigger_action(ACTION_MODE_PULLEY).unwrap();
        sim.trigger_action(ACTION_LIFT).unwrap();
        for _ in 0..10 {
            sim.step(0.05);
        }
        assert!(sim.rise > 0.0);
        assert!(sim.time > 0.0);

        sim.reset(123);
        assert_eq!(sim.mode, Mode::Lever);
        assert!(!sim.lift);
        assert_eq!(sim.rise, 0.0);
        assert_eq!(sim.time, 0.0);
        assert_eq!(sim.active_actions(), vec!["mode_lever"]);
        assert_eq!(sim.actions()[2].label, "提升重物 (lift)");
        // Slider choices survive a reset.
        assert_eq!(sim.right_weights(), 3);
        assert_eq!(sim.right_arm(), 6);
        assert_eq!(sim.balance(), Balance::RightSinks);
    }

    #[test]
    fn unknown_actions_are_rejected() {
        let mut sim = make_sim();
        assert!(matches!(
            sim.trigger_action("nope"),
            Err(SimError::UnknownAction(message)) if message == "nope"
        ));
        sim.trigger_action(ACTION_MODE_PULLEY).unwrap();
        assert!(matches!(
            sim.trigger_action("lift_up"),
            Err(SimError::UnknownAction(_))
        ));
        assert_eq!(sim.mode, Mode::Pulley);
        assert!(!sim.lift);
        assert_eq!(sim.rise, 0.0);
    }

    #[test]
    fn step_ignores_bad_dt_clamps_and_sanitizes_nan_state() {
        let mut sim = make_sim();
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 0.0, -0.5] {
            sim.step(bad);
        }
        assert_eq!(sim.time, 0.0);
        sim.step(0.02);
        assert!((sim.time - 0.02).abs() < 1e-12);
        sim.step(1e9);
        assert!((sim.time - 0.07).abs() < 1e-12, "dt clamped to 0.05 s");

        sim.trigger_action(ACTION_MODE_PULLEY).unwrap();
        sim.trigger_action(ACTION_LIFT).unwrap();
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 0.0, -1.0] {
            sim.step(bad);
        }
        assert_eq!(sim.rise, 0.0);
        sim.step(f64::MAX);
        assert!((sim.rise - 0.05).abs() < 1e-12);

        // A poisoned rise is sanitized for rendering and recovers on step.
        sim.rise = f64::NAN;
        assert_eq!(sim.rise_f32(), 0.0);
        let output = sim.output();
        assert_eq!(readout(&output, READOUT_LABEL_STATE), STATE_LIFTING);
        sim.step(0.05);
        assert!((sim.rise - 0.05).abs() < 1e-12, "rise {}", sim.rise);
    }
}
