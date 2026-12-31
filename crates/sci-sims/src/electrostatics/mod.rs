//! Static electricity: rubbing two materials transfers electrons, leaving
//! equal and opposite charges; a charged rod attracts small paper scraps, and
//! like charges repel while opposite charges attract.

use std::collections::VecDeque;

use sci_core::{
    ActionSpec, CameraPreset, Chart, ParamSet, Readout, Rgba, Scene3D, Series, SimError,
    SimMetadata, SimOutput, SimRng, Simulation, Subject, Vec3,
};

use crate::SimDescriptor;

mod inset;
mod scene;

pub(crate) const METADATA: SimMetadata = SimMetadata {
    id: "static_electricity",
    title: "摩擦生电 (Static Electricity)",
    subject: Subject::Physics,
    branch: "电学 (Electricity)",
    tags: &[
        "摩擦起电 (triboelectric charging)",
        "电荷 (electric charge)",
        "静电 (static electricity)",
    ],
    summary: "用丝绸摩擦玻璃棒，或用毛皮摩擦橡胶棒，摩擦时电子从一个物体转移到另一个物体：失去电子的物体带正电，得到电子的物体带负电。带电的棒能吸引桌上的轻小纸屑；同种电荷互相排斥，异种电荷互相吸引。",
    hint: "点「摩擦 (rub)」让两个物体摩擦（最多 3 次，每次转移 4 个单位的电子），看蓝色电子（e-）从失去电子的物体飞向得到电子的物体；点「换一组材料 (switch materials)」在「丝绸 + 玻璃棒」和「毛皮 + 橡胶棒」之间切换，电荷清零且正负电反转；点「靠近纸屑 (test paper scraps)」把带电的棒靠近桌上的纸屑，纸屑会被吸引上来，不带电时纸屑不动。",
    note: "小知识：摩擦起电 (triboelectric charging) 不是创造了电荷，而是电子 (e-) 从一个物体转移到另一个物体。失去电子的物体带正电，得到电子的物体带负电：丝绸摩擦玻璃棒时，玻璃棒失去电子带正电、丝绸得到电子带负电；毛皮摩擦橡胶棒时，毛皮失去电子带正电、橡胶棒得到电子带负电。两个物体带的是等量异种电荷。带电的物体能吸引轻小物体，比如塑料梳子梳头发会吸起头发、气球摩擦后能吸在墙上、冬天脱毛衣会噼啪响。同种电荷互相排斥，异种电荷互相吸引。教学简化：电荷量用「单位」示意（每摩擦一次转移 4 个单位），不计算库仑力与电场，材料得失电子的难易按理想化处理，也忽略空气放电。",
    canvas_hint: "点「摩擦 / 换一组材料 / 靠近纸屑」按钮操作 · Shift/右键拖拽旋转视角 · 滚轮缩放 · 双击复位",
};

/// Electrons (in arbitrary charge units) transferred by one rub.
pub(crate) const ELECTRONS_PER_RUB: u32 = 4;
/// Maximum number of rubs per material pair.
pub(crate) const MAX_RUBS: u8 = 3;
/// Duration of the rubbing animation.
pub(crate) const RUB_SECS: f64 = 0.8;
/// Time for paper scraps to fly to the rod.
pub(crate) const PAPER_LIFT_SECS: f64 = 0.6;
/// Time for paper scraps to fall back to the table.
pub(crate) const PAPER_FALL_SECS: f64 = 0.4;
/// Period of the inset's repel / attract cycle (read by the inset).
pub(crate) const INSET_CYCLE_SECS: f64 = 4.8;
/// Sampling interval of the charge history chart.
const HISTORY_SAMPLE_DT: f64 = 0.1;
/// Maximum number of points kept in the charge history.
const HISTORY_MAX_POINTS: usize = 600;
/// How long an action hint replaces the rub-count readout.
const HINT_SECS: f64 = 1.5;
/// Number of paper scraps on the table.
const PAPER_SCRAPS: usize = 6;

const HINT_MAX_RUBS: &str = "已经摩擦 3 次了 (3 rubs max)";

/// The two material pairs and their electron-transfer directions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Pair {
    /// Silk rubs a glass rod: glass loses electrons -> rod +, silk −.
    #[default]
    GlassSilk,
    /// Fur rubs a rubber rod: fur loses electrons -> fur +, rod −.
    RubberFur,
}

const ACTION_RUB: &str = "rub";
const ACTION_SWAP_PAIR: &str = "swap_pair";
const ACTION_TEST_PAPER: &str = "test_paper";

const ACTIONS: [ActionSpec; 3] = [
    ActionSpec {
        id: ACTION_RUB,
        label: "摩擦 (rub)",
        description: "用丝绸摩擦玻璃棒 / 用毛皮摩擦橡胶棒：电子从一个物体转移到另一个，摩擦越多带电越多（最多 3 次）",
    },
    ActionSpec {
        id: ACTION_SWAP_PAIR,
        label: "换一组材料 (switch materials)",
        description: "在「丝绸 + 玻璃棒」与「毛皮 + 橡胶棒」之间切换（电荷清零）",
    },
    ActionSpec {
        id: ACTION_TEST_PAPER,
        label: "靠近纸屑 (test paper scraps)",
        description: "把带电的棒靠近纸屑：带电体吸引轻小物体，不带电时纸屑不动；再点一次移开",
    },
];

pub struct StaticElectricitySim {
    params: ParamSet,
    pair: Pair,
    rubs: u8,
    rub_timer: f64,
    test_paper: bool,
    paper_lift: f32,
    time: f64,
    sample_timer: f64,
    history: VecDeque<[f64; 2]>,
    hint_timer: f64,
    hint_text: &'static str,
    rng: SimRng,
    /// Resting positions of the paper scraps on the table (read by the scene).
    paper_rest: Vec<Vec3>,
}

impl Default for StaticElectricitySim {
    fn default() -> Self {
        Self::new()
    }
}

impl StaticElectricitySim {
    /// Creates the simulation with glass + silk and no charge.
    pub fn new() -> Self {
        let mut sim = Self {
            params: ParamSet::new(Vec::new()).unwrap_or_default(),
            pair: Pair::GlassSilk,
            rubs: 0,
            rub_timer: 0.0,
            test_paper: false,
            paper_lift: 0.0,
            time: 0.0,
            sample_timer: 0.0,
            history: VecDeque::new(),
            hint_timer: 0.0,
            hint_text: "",
            rng: SimRng::from_seed(0),
            paper_rest: Vec::new(),
        };
        sim.reset(0);
        sim
    }

    /// Charge on the rod in arbitrary units.
    pub(crate) fn charge_units(&self) -> u32 {
        u32::from(self.rubs) * ELECTRONS_PER_RUB
    }

    /// Whether the rod is positively charged for the current pair.
    pub(crate) fn rod_positive(&self) -> bool {
        matches!(self.pair, Pair::GlassSilk)
    }

    /// Sign (+1 / −1) of the rod's charge.
    pub(crate) fn rod_sign(&self) -> i32 {
        if self.rod_positive() { 1 } else { -1 }
    }

    /// Sign (+1 / −1) of the cloth's charge.
    pub(crate) fn cloth_sign(&self) -> i32 {
        -self.rod_sign()
    }

    /// Whether electrons fly from the rod to the cloth.
    pub(crate) fn electron_flow_rod_to_cloth(&self) -> bool {
        matches!(self.pair, Pair::GlassSilk)
    }

    /// Appends a charge history sample, dropping the oldest point at the cap.
    fn push_history(&mut self, point: [f64; 2]) {
        if self.history.len() >= HISTORY_MAX_POINTS {
            self.history.pop_front();
        }
        self.history.push_back(point);
    }
}

/// Formats a charge readout ("neutral" at zero, signed units otherwise).
fn charge_text(sign: i32, units: u32) -> String {
    if units == 0 {
        "不带电 (neutral)".to_owned()
    } else if sign > 0 {
        format!("正电 +{units} 个单位 (positive)")
    } else {
        format!("负电 −{units} 个单位 (negative)")
    }
}

impl Simulation for StaticElectricitySim {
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
        self.pair = Pair::GlassSilk;
        self.rubs = 0;
        self.rub_timer = 0.0;
        self.test_paper = false;
        self.paper_lift = 0.0;
        self.sample_timer = 0.0;
        self.history.clear();
        self.history.push_back([0.0, 0.0]);
        self.hint_timer = 0.0;
        self.hint_text = "";
        self.rng = SimRng::from_seed(seed);
        self.paper_rest.clear();
        for _ in 0..PAPER_SCRAPS {
            let x = self.rng.range(6.2, 9.2) as f32;
            let z = 0.35 + self.rng.range(-0.05, 0.05) as f32;
            self.paper_rest.push(Vec3::new(x, 0.0, z));
        }
    }

    fn step(&mut self, dt: f64) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        let dt = dt.min(0.05);

        if self.hint_timer > 0.0 {
            self.hint_timer = (self.hint_timer - dt).max(0.0);
        }
        self.time += dt;

        if self.rub_timer > 0.0 {
            self.rub_timer = (self.rub_timer - dt).max(0.0);
        }

        let target: f32 = if self.test_paper && self.charge_units() > 0 {
            1.0
        } else {
            0.0
        };
        if self.paper_lift < target {
            self.paper_lift = (self.paper_lift + (dt / PAPER_LIFT_SECS) as f32).min(1.0);
        } else if self.paper_lift > target {
            self.paper_lift = (self.paper_lift - (dt / PAPER_FALL_SECS) as f32).max(0.0);
        }

        self.sample_timer += dt;
        while self.sample_timer >= HISTORY_SAMPLE_DT {
            self.sample_timer -= HISTORY_SAMPLE_DT;
            let point = [self.time, self.charge_units() as f64];
            self.push_history(point);
        }
    }

    fn output(&self) -> SimOutput {
        let chart = Chart {
            title: "棒的电荷量随时间变化".to_owned(),
            x_label: "时间 (s)".to_owned(),
            y_label: "电荷单位 (e)".to_owned(),
            series: vec![Series {
                name: "棒的电荷量 (charge)".to_owned(),
                color: Rgba::rgb(239, 68, 68),
                points: self.history.iter().copied().collect(),
                dashed: false,
            }],
            reference_lines: Vec::new(),
            y_range: Some((0.0, 14.0)),
        };
        let units = self.charge_units();
        let rubs_text = if self.hint_timer > 0.0 && !self.hint_text.is_empty() {
            self.hint_text.to_owned()
        } else {
            format!("{} / {} 次", self.rubs, MAX_RUBS)
        };
        let paper_text = if self.test_paper && units > 0 && self.paper_lift > 0.5 {
            "被吸引 (attracted)"
        } else if self.test_paper && units == 0 {
            "不动 (still)"
        } else {
            "还没测试 (not tested)"
        };
        let transfer_text = if self.electron_flow_rod_to_cloth() {
            "玻璃棒 -> 丝绸 (glass -> silk)"
        } else {
            "毛皮 -> 橡胶棒 (fur -> rubber)"
        };
        let readouts = vec![
            Readout {
                label: "摩擦次数 (rubs)".to_owned(),
                value: rubs_text,
            },
            Readout {
                label: "棒的电荷 (rod charge)".to_owned(),
                value: charge_text(self.rod_sign(), units),
            },
            Readout {
                label: "织物的电荷 (cloth charge)".to_owned(),
                value: charge_text(self.cloth_sign(), units),
            },
            Readout {
                label: "纸屑 (paper scraps)".to_owned(),
                value: paper_text.to_owned(),
            },
            Readout {
                label: "电子转移 (electron transfer)".to_owned(),
                value: transfer_text.to_owned(),
            },
        ];
        let mut scene = Scene3D::default();
        scene::add_scene(self, &mut scene);
        SimOutput {
            scene,
            inset: Some(inset::build_inset(self.time)),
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
            ACTION_RUB => {
                if self.rubs < MAX_RUBS {
                    self.rubs += 1;
                    self.rub_timer = RUB_SECS;
                    let point = [self.time, self.charge_units() as f64];
                    self.push_history(point);
                } else {
                    self.hint_text = HINT_MAX_RUBS;
                    self.hint_timer = HINT_SECS;
                }
                Ok(())
            }
            ACTION_SWAP_PAIR => {
                self.pair = match self.pair {
                    Pair::GlassSilk => Pair::RubberFur,
                    Pair::RubberFur => Pair::GlassSilk,
                };
                self.rubs = 0;
                self.rub_timer = 0.0;
                self.paper_lift = 0.0;
                self.hint_timer = 0.0;
                self.hint_text = "";
                self.sample_timer = 0.0;
                self.history.clear();
                self.history.push_back([0.0, 0.0]);
                Ok(())
            }
            ACTION_TEST_PAPER => {
                self.test_paper = !self.test_paper;
                Ok(())
            }
            _ => Err(SimError::UnknownAction(id.to_owned())),
        }
    }

    fn initial_view(&self) -> Option<CameraPreset> {
        Some(CameraPreset {
            yaw: 0.0,
            pitch: 0.30,
            distance: 40.0,
            target: Vec3::new(0.0, 0.0, 6.0),
        })
    }
}

/// Catalog entry for the static-electricity simulation.
pub fn descriptor() -> SimDescriptor {
    SimDescriptor {
        metadata: METADATA,
        factory: || Box::new(StaticElectricitySim::new()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sci_core::Simulation;

    fn readout(sim: &StaticElectricitySim, part: &str) -> String {
        sim.output()
            .readouts
            .iter()
            .find(|r| r.label.contains(part))
            .map(|r| r.value.clone())
            .unwrap_or_default()
    }

    /// Advances in 0.01 s steps so each step stays below the 0.05 s clamp.
    fn advance(sim: &mut StaticElectricitySim, secs: f64) {
        let steps = (secs / 0.01).round() as usize;
        for _ in 0..steps {
            sim.step(0.01);
        }
    }

    #[test]
    fn rubbing_glass_with_silk_makes_glass_positive_and_silk_negative() {
        let mut sim = StaticElectricitySim::new();
        let labels: Vec<String> = sim
            .output()
            .readouts
            .iter()
            .map(|r| r.label.clone())
            .collect();
        assert_eq!(
            labels,
            vec![
                "摩擦次数 (rubs)".to_owned(),
                "棒的电荷 (rod charge)".to_owned(),
                "织物的电荷 (cloth charge)".to_owned(),
                "纸屑 (paper scraps)".to_owned(),
                "电子转移 (electron transfer)".to_owned(),
            ]
        );
        assert_eq!(readout(&sim, "摩擦次数"), "0 / 3 次");
        assert_eq!(readout(&sim, "棒的电荷"), "不带电 (neutral)");
        assert_eq!(readout(&sim, "织物的电荷"), "不带电 (neutral)");
        assert_eq!(readout(&sim, "纸屑"), "还没测试 (not tested)");
        assert_eq!(readout(&sim, "电子转移"), "玻璃棒 -> 丝绸 (glass -> silk)");

        sim.trigger_action("rub").unwrap();
        assert_eq!(sim.rubs, 1);
        assert_eq!(sim.charge_units(), 4);
        assert_eq!(readout(&sim, "摩擦次数"), "1 / 3 次");
        assert_eq!(readout(&sim, "棒的电荷"), "正电 +4 个单位 (positive)");
        assert_eq!(readout(&sim, "织物的电荷"), "负电 −4 个单位 (negative)");

        sim.trigger_action("rub").unwrap();
        assert_eq!(sim.rubs, 2);
        assert_eq!(sim.charge_units(), 8);
        assert_eq!(readout(&sim, "棒的电荷"), "正电 +8 个单位 (positive)");
        assert_eq!(readout(&sim, "织物的电荷"), "负电 −8 个单位 (negative)");

        sim.trigger_action("rub").unwrap();
        assert_eq!(sim.rubs, 3);
        assert_eq!(sim.charge_units(), 12);
        assert_eq!(readout(&sim, "棒的电荷"), "正电 +12 个单位 (positive)");
        assert_eq!(readout(&sim, "织物的电荷"), "负电 −12 个单位 (negative)");
        assert_eq!(readout(&sim, "摩擦次数"), "3 / 3 次");

        sim.trigger_action("rub").unwrap();
        assert_eq!(sim.rubs, 3);
        assert_eq!(sim.charge_units(), 12);
        assert_eq!(readout(&sim, "摩擦次数"), "已经摩擦 3 次了 (3 rubs max)");
    }

    #[test]
    fn switching_materials_reverses_charge_signs_and_clears_charge() {
        let mut sim = StaticElectricitySim::new();
        sim.trigger_action("rub").unwrap();
        sim.trigger_action("rub").unwrap();
        assert_eq!(sim.charge_units(), 8);

        sim.trigger_action("swap_pair").unwrap();
        assert_eq!(sim.pair, Pair::RubberFur);
        assert_eq!(sim.rubs, 0);
        assert_eq!(sim.charge_units(), 0);
        assert_eq!(readout(&sim, "棒的电荷"), "不带电 (neutral)");
        assert_eq!(readout(&sim, "织物的电荷"), "不带电 (neutral)");
        let chart = sim.output().chart.expect("chart");
        assert_eq!(chart.series[0].points, vec![[0.0, 0.0]]);
        assert_eq!(readout(&sim, "电子转移"), "毛皮 -> 橡胶棒 (fur -> rubber)");

        sim.trigger_action("rub").unwrap();
        assert_eq!(sim.charge_units(), 4);
        assert_eq!(readout(&sim, "棒的电荷"), "负电 −4 个单位 (negative)");
        assert_eq!(readout(&sim, "织物的电荷"), "正电 +4 个单位 (positive)");
        assert_eq!(readout(&sim, "电子转移"), "毛皮 -> 橡胶棒 (fur -> rubber)");
    }

    #[test]
    fn paper_scraps_only_move_when_charged_and_testing() {
        let mut sim = StaticElectricitySim::new();
        sim.trigger_action("test_paper").unwrap();
        advance(&mut sim, 1.0);
        assert_eq!(sim.paper_lift, 0.0);
        assert_eq!(readout(&sim, "纸屑"), "不动 (still)");

        sim.trigger_action("rub").unwrap();
        advance(&mut sim, 1.0);
        assert_eq!(sim.paper_lift, 1.0);
        assert_eq!(readout(&sim, "纸屑"), "被吸引 (attracted)");

        sim.trigger_action("test_paper").unwrap();
        advance(&mut sim, 1.0);
        assert_eq!(sim.paper_lift, 0.0);
        assert_eq!(readout(&sim, "纸屑"), "还没测试 (not tested)");
    }

    #[test]
    fn rubbing_animation_timer_runs_down_and_retriggers() {
        let mut sim = StaticElectricitySim::new();
        sim.trigger_action("rub").unwrap();
        assert_eq!(sim.rubs, 1);
        assert!((sim.rub_timer - RUB_SECS).abs() < 1e-12);
        advance(&mut sim, 0.4);
        assert!((sim.rub_timer - 0.4).abs() < 1e-9);
        advance(&mut sim, 0.5);
        assert_eq!(sim.rub_timer, 0.0);

        sim.trigger_action("rub").unwrap();
        assert_eq!(sim.rubs, 2);
        assert!((sim.rub_timer - RUB_SECS).abs() < 1e-12);
        sim.trigger_action("rub").unwrap();
        assert_eq!(sim.rubs, 3);
        assert!((sim.rub_timer - RUB_SECS).abs() < 1e-12);
        advance(&mut sim, 1.0);
        assert_eq!(sim.rub_timer, 0.0);

        sim.trigger_action("rub").unwrap();
        assert_eq!(sim.rubs, 3);
        assert_eq!(sim.rub_timer, 0.0);
        assert_eq!(readout(&sim, "摩擦次数"), "已经摩擦 3 次了 (3 rubs max)");
        advance(&mut sim, 2.0);
        assert_eq!(readout(&sim, "摩擦次数"), "3 / 3 次");
    }

    #[test]
    fn chart_records_charge_steps_over_time() {
        let mut sim = StaticElectricitySim::new();
        let out = sim.output();
        let chart = out.chart.clone().expect("chart");
        assert_eq!(chart.title, "棒的电荷量随时间变化");
        assert_eq!(chart.x_label, "时间 (s)");
        assert_eq!(chart.y_label, "电荷单位 (e)");
        assert_eq!(chart.y_range, Some((0.0, 14.0)));
        assert!(chart.reference_lines.is_empty());
        assert_eq!(chart.series.len(), 1);
        let series = &chart.series[0];
        assert_eq!(series.name, "棒的电荷量 (charge)");
        assert_eq!(series.color, Rgba::rgb(239, 68, 68));
        assert!(!series.dashed);
        assert_eq!(series.points, vec![[0.0, 0.0]]);

        sim.trigger_action("rub").unwrap();
        advance(&mut sim, 0.2);
        sim.trigger_action("rub").unwrap();
        advance(&mut sim, 0.2);

        let out = sim.output();
        let chart = out.chart.expect("chart");
        let points = &chart.series[0].points;
        assert!(points.len() >= 2);
        let history: Vec<[f64; 2]> = sim.history.iter().copied().collect();
        assert_eq!(points, &history);
        assert!(points.iter().any(|p| (p[1] - 4.0).abs() < 1e-12));
        assert!(points.iter().any(|p| (p[1] - 8.0).abs() < 1e-12));
        for pair in points.windows(2) {
            assert!(pair[1][1] >= pair[0][1], "charge never decreases");
            assert!(pair[1][0] >= pair[0][0], "time never decreases");
        }
        assert!(points.last().is_some_and(|p| p[1] == 8.0));
    }

    #[test]
    fn actions_unknown_and_non_finite_dt() {
        let sim = StaticElectricitySim::new();
        let actions = sim.actions();
        assert_eq!(actions.len(), 3);
        assert_eq!(actions[0].id, "rub");
        assert_eq!(actions[0].label, "摩擦 (rub)");
        assert_eq!(
            actions[0].description,
            "用丝绸摩擦玻璃棒 / 用毛皮摩擦橡胶棒：电子从一个物体转移到另一个，摩擦越多带电越多（最多 3 次）"
        );
        assert_eq!(actions[1].id, "swap_pair");
        assert_eq!(actions[1].label, "换一组材料 (switch materials)");
        assert_eq!(
            actions[1].description,
            "在「丝绸 + 玻璃棒」与「毛皮 + 橡胶棒」之间切换（电荷清零）"
        );
        assert_eq!(actions[2].id, "test_paper");
        assert_eq!(actions[2].label, "靠近纸屑 (test paper scraps)");
        assert_eq!(
            actions[2].description,
            "把带电的棒靠近纸屑：带电体吸引轻小物体，不带电时纸屑不动；再点一次移开"
        );

        let mut sim = StaticElectricitySim::new();
        assert!(matches!(
            sim.trigger_action("spark"),
            Err(SimError::UnknownAction(_))
        ));
        sim.trigger_action("rub").unwrap();
        advance(&mut sim, 0.1);
        let time = sim.time;
        let timer = sim.rub_timer;
        sim.step(f64::NAN);
        sim.step(f64::INFINITY);
        sim.step(f64::NEG_INFINITY);
        sim.step(0.0);
        sim.step(-1.0);
        assert_eq!(sim.time, time);
        assert_eq!(sim.rub_timer, timer);

        sim.step(1e9);
        assert!(
            (sim.time - (time + 0.05)).abs() < 1e-12,
            "dt clamped to 0.05 s"
        );

        let mut sim = StaticElectricitySim::new();
        assert!(!sim.test_paper);
        sim.trigger_action("test_paper").unwrap();
        assert!(sim.test_paper);
        sim.trigger_action("test_paper").unwrap();
        assert!(!sim.test_paper);
        sim.trigger_action("test_paper").unwrap();
        assert!(sim.test_paper);
    }

    #[test]
    fn reset_clears_everything() {
        let mut sim = StaticElectricitySim::new();
        sim.trigger_action("swap_pair").unwrap();
        sim.trigger_action("rub").unwrap();
        sim.trigger_action("rub").unwrap();
        sim.trigger_action("test_paper").unwrap();
        advance(&mut sim, 2.0);
        assert_eq!(sim.pair, Pair::RubberFur);
        assert_eq!(sim.rubs, 2);
        assert!(sim.test_paper);
        assert!(sim.time > 0.0);

        sim.reset(3);
        assert_eq!(sim.time, 0.0);
        assert_eq!(sim.pair, Pair::GlassSilk);
        assert_eq!(sim.rubs, 0);
        assert_eq!(sim.rub_timer, 0.0);
        assert!(!sim.test_paper);
        assert_eq!(sim.paper_lift, 0.0);
        assert_eq!(sim.sample_timer, 0.0);
        assert_eq!(sim.hint_timer, 0.0);
        assert_eq!(sim.hint_text, "");
        assert_eq!(sim.history.len(), 1);
        assert_eq!(sim.history[0], [0.0, 0.0]);
        assert_eq!(readout(&sim, "摩擦次数"), "0 / 3 次");
        assert_eq!(readout(&sim, "棒的电荷"), "不带电 (neutral)");
        assert_eq!(readout(&sim, "织物的电荷"), "不带电 (neutral)");
        assert_eq!(readout(&sim, "纸屑"), "还没测试 (not tested)");
        assert_eq!(readout(&sim, "电子转移"), "玻璃棒 -> 丝绸 (glass -> silk)");
        let chart = sim.output().chart.expect("chart");
        assert_eq!(chart.series[0].points, vec![[0.0, 0.0]]);

        // Paper scrap layout is deterministic for a given seed.
        assert_eq!(sim.paper_rest.len(), PAPER_SCRAPS);
        for p in &sim.paper_rest {
            assert!(p.is_finite());
            assert!((6.2..=9.2).contains(&p.x));
            assert!((p.z - 0.35).abs() <= 0.06);
        }
        let mut other = StaticElectricitySim::new();
        other.reset(3);
        assert_eq!(other.paper_rest, sim.paper_rest);
        other.reset(4);
        assert_ne!(other.paper_rest, sim.paper_rest);
    }

    #[test]
    fn metadata_and_initial_view_match_the_spec() {
        let sim = StaticElectricitySim::new();
        let meta = sim.metadata();
        assert_eq!(meta, METADATA);
        assert_eq!(meta.id, "static_electricity");
        assert_eq!(meta.title, "摩擦生电 (Static Electricity)");
        assert_eq!(meta.subject, Subject::Physics);
        assert_eq!(meta.branch, "电学 (Electricity)");
        assert_eq!(
            meta.tags,
            &[
                "摩擦起电 (triboelectric charging)",
                "电荷 (electric charge)",
                "静电 (static electricity)",
            ]
        );
        assert!(meta.summary.contains("电子"));
        assert!(meta.summary.contains("正电"));
        assert!(meta.summary.contains("负电"));
        assert!(meta.summary.contains("吸引"));
        assert!(meta.hint.contains("摩擦"));
        assert!(meta.hint.contains("换一组材料"));
        assert!(meta.hint.contains("靠近纸屑"));
        assert!(meta.note.contains("电子"));
        assert!(meta.note.contains("正电"));
        assert!(meta.note.contains("负电"));
        assert!(meta.note.contains("同种电荷"));
        assert!(meta.note.contains("异种电荷"));
        assert!(meta.note.contains("轻小物体"));
        assert!(meta.note.contains("梳子"));
        assert!(meta.note.contains("气球"));
        assert!(meta.note.contains("教学简化"));
        assert!(meta.canvas_hint.contains("摩擦"));
        assert!(meta.canvas_hint.contains("旋转视角"));

        let preset = sim.initial_view().expect("preset");
        assert_eq!(
            preset,
            CameraPreset {
                yaw: 0.0,
                pitch: 0.30,
                distance: 40.0,
                target: Vec3::new(0.0, 0.0, 6.0),
            }
        );

        let out = sim.output();
        assert!(!out.scene.lines.is_empty());
        assert!(out.scene.spheres.is_empty());
        assert!(!out.scene.polygons.is_empty());
        assert!(!out.scene.labels.is_empty());
        assert!(out.inset.is_some());
        assert!(out.histogram.is_none());
        assert!(out.panels.is_empty());
        assert!(out.chart.is_some());
        assert_eq!(out.readouts.len(), 5);

        let descriptor = descriptor();
        assert_eq!(descriptor.metadata.id, "static_electricity");
        assert_eq!((descriptor.factory)().metadata(), METADATA);
    }
}
