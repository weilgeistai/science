//! CO₂ balloon lift: baking soda + citric acid produce CO₂ that fills the
//! balloon above a basket; the growing balloon's buoyancy lifts the basket
//! once it exceeds the total weight, and the reaction byproducts leak out
//! through the drain hole at the bottom to make the basket lighter.

use std::collections::VecDeque;

use sci_core::{
    ActionSpec, CameraPreset, Chart, ParamSet, ParamSpec, Readout, Rgba, Scene3D, Series, SimError,
    SimMetadata, SimOutput, SimRng, Simulation, Subject, Vec3,
};

use crate::SimDescriptor;

mod inset;
mod scene;

pub(crate) const METADATA: SimMetadata = SimMetadata {
    id: "co2_lift",
    title: "CO₂ 气球提篮 (CO₂ Balloon Lift)",
    subject: Subject::Chemistry,
    branch: "化学反应 (Chemical Reactions)",
    tags: &[
        "二氧化碳 (CO₂)",
        "浮力 (buoyancy)",
        "化学反应 (chemical reaction)",
    ],
    summary: "柠檬酸和小苏打反应生成 CO₂ 进入篮子上方的气球，气球鼓大产生浮力；同时反应副产物从篮底漏孔漏出去，篮子变轻——当浮力大于总重，整个气球提篮就升起来了。",
    hint: "先点「加小苏打 (add baking soda)」把白色小苏打撒进篮子里的小瓶子，再点「倒入柠檬酸溶液 (pour citric acid)」——每 0.08 秒生成一个 CO₂，沿着管子飞进气球，气球鼓大浮力变大；副产物从漏孔漏出去、篮子变轻。浮力大于总重时提篮升起来，直到 8 m 的顶。「小苏打量 (baking soda)」滑块控制 1–5 勺：1 勺气太少升不起来；堵住漏孔（点「堵住漏孔 (plug holes)」）副产物留在篮里，总重不变也升不起来。想看对比：改勺数或堵/开漏孔后点「重新开始 (restart)」。",
    note: "小知识：浮力是物体排开的空气的重量——气球里的气体越多、气球越大，排开的空气越多，浮力就越大。这里每多 1 个 CO₂ 进入气球，浮力增加 0.30 单位；反应生成的副产物（水和柠檬酸钠溶液）每份 0.25 单位，漏孔打开时从篮底漏出去，总重随之下降；漏孔堵住时副产物留在篮里，总重一直是 60.0 单位，最大浮力 39.6 也不够把篮子提起来。只有浮力严格大于总重时才会升空（高度增加），升到 8 m 的顶就停住。教学简化：真实 CO₂ 比空气重（摩尔质量 44 对约 29），不会让气球上浮；这里采用「气球充气撑大产生浮力」的示意模型来表现浮力和重量可以互相比较，质量与浮力都用任意单位，不模拟温度、气压、风或气体泄漏。",
    canvas_hint: "Shift/右键拖拽旋转视角 · 滚轮缩放 · 双击复位",
};

const PARAM_SODA: &str = "soda_amount";
const SODA_MIN: f64 = 1.0;
const SODA_MAX: f64 = 5.0;
const SODA_DEFAULT: f64 = 2.0;
/// Number of baking-soda molecules one scoop stands for.
pub(crate) const SODA_PER_SCOOP: u32 = 66;
/// Number of citric-acid molecules in the bottle.
pub(crate) const ACID_MOLECULES: usize = 66;
/// Number of acidic hydrogens per citric-acid molecule.
pub(crate) const ACID_PROTONS: u8 = 3;
/// Maximum number of CO₂ molecules (66 × 3 acidic hydrogens).
pub(crate) const CO2_CAP: u32 = 198;
/// Time between two proton transfers.
const REACTION_INTERVAL: f64 = 0.08;
/// Time a CO₂ molecule needs to travel from the bottle into the balloon.
const FLIGHT_SECS: f64 = 0.6;
/// Mass of the basket, empty bottle and balloon skin.
const DRY_MASS: f64 = 15.0;
/// Mass of the loaded reactants.
const LOAD_MASS: f64 = 45.0;
/// Byproduct mass produced by one reaction.
const BYPRODUCT_MASS: f64 = 0.25;
/// Rate at which retained byproducts drain once the holes are open again.
const DRAIN_RATE: f64 = 6.0;
/// Buoyancy gained per CO₂ molecule in the balloon.
const BUOYANCY_PER_CO2: f64 = 0.30;
/// How quickly the height grows with the surplus (buoyancy - weight).
const RISE_GAIN: f64 = 0.25;
/// Highest the basket can rise.
const CEILING_HEIGHT: f64 = 8.0;
/// Sampling period of the buoyancy/weight chart.
const HISTORY_SAMPLE_DT: f64 = 0.1;
/// Maximum number of chart samples kept.
const HISTORY_MAX_POINTS: usize = 600;
/// How long an action hint replaces the stage readout.
const HINT_SECS: f64 = 1.5;
/// How long the "byproducts are dripping" marker stays lit after a leak.
const DRIP_TIMER_SECS: f64 = 0.35;

const COLOR_BUOYANCY_SERIES: Rgba = Rgba::rgb(56, 189, 248);
const COLOR_WEIGHT_SERIES: Rgba = Rgba::rgb(239, 68, 68);

const ACTION_ADD_SODA: &str = "add_soda";
const ACTION_POUR_ACID: &str = "pour_acid";
const ACTION_TOGGLE_PLUG: &str = "toggle_plug";
const ACTION_RESTART: &str = "restart";
const HINT_NEED_SODA: &str = "先加小苏打 (add baking soda first)";
const HINT_HAS_SODA: &str = "瓶里已经加过小苏打了 (already added)";
const HINT_ACID_POURED: &str = "柠檬酸溶液已经倒过了 (already poured)";

const ACTIONS_OPEN: [ActionSpec; 4] = [
    ActionSpec {
        id: ACTION_ADD_SODA,
        label: "加小苏打 (add baking soda)",
        description: "把白色小苏打粉末加进瓶子里（用「小苏打量」滑块控制 1–5 勺）",
    },
    ActionSpec {
        id: ACTION_POUR_ACID,
        label: "倒入柠檬酸溶液 (pour citric acid)",
        description: "倒入柠檬酸溶液 (citric acid)：和小苏打一接触就开始冒泡产气，CO₂ 沿管子飞进气球",
    },
    ActionSpec {
        id: ACTION_TOGGLE_PLUG,
        label: "堵住漏孔 (plug holes)",
        description: "堵住漏孔：反应副产物留在篮里，篮子会一直很重升不起来",
    },
    ActionSpec {
        id: ACTION_RESTART,
        label: "重新开始 (restart)",
        description: "清空一切回到初始等待状态（副产物、气体、高度、曲线、插头恢复打开）",
    },
];

const ACTIONS_PLUGGED: [ActionSpec; 4] = [
    ActionSpec {
        id: ACTION_ADD_SODA,
        label: "加小苏打 (add baking soda)",
        description: "把白色小苏打粉末加进瓶子里（用「小苏打量」滑块控制 1–5 勺）",
    },
    ActionSpec {
        id: ACTION_POUR_ACID,
        label: "倒入柠檬酸溶液 (pour citric acid)",
        description: "倒入柠檬酸溶液 (citric acid)：和小苏打一接触就开始冒泡产气，CO₂ 沿管子飞进气球",
    },
    ActionSpec {
        id: ACTION_TOGGLE_PLUG,
        label: "打开漏孔 (open holes)",
        description: "打开漏孔：反应副产物从漏孔漏出去，篮子变轻，浮力就能把篮子提起来",
    },
    ActionSpec {
        id: ACTION_RESTART,
        label: "重新开始 (restart)",
        description: "清空一切回到初始等待状态（副产物、气体、高度、曲线、插头恢复打开）",
    },
];

/// One baking-soda molecule (NaHCO₃) floating in the bottle (bottle-local
/// coordinates: x right, y depth, z up).
#[derive(Debug, Clone, Copy)]
struct Bicarbonate {
    /// Base position of the molecule.
    pos: Vec3,
    /// Jitter phase of the molecule.
    phase: f32,
    /// Whether the molecule still carries its acidic hydrogen.
    intact: bool,
}

/// One citric-acid molecule (C₆H₈O₇) floating in the bottle.
#[derive(Debug, Clone, Copy)]
struct CitricAcid {
    /// Base position of the molecule.
    pos: Vec3,
    /// Jitter phase of the molecule.
    phase: f32,
    /// How many acidic hydrogens are still on the molecule.
    protons_left: u8,
}

/// A CO₂ molecule on its way from the bottle into the balloon.
#[derive(Debug, Clone, Copy)]
struct Co2Flight {
    /// Where the molecule was created (bottle-local coordinates).
    start_pos: Vec3,
    /// When the molecule was created.
    spawn_time: f64,
}

pub struct LiftSim {
    params: ParamSet,
    rng: SimRng,
    time: f64,
    sample_timer: f64,
    soda_molecules: Vec<Bicarbonate>,
    acid_molecules: Vec<CitricAcid>,
    acid_present: bool,
    reaction_timer: f64,
    reactions_done: u32,
    co2_produced: u32,
    co2_in_balloon: u32,
    co2_flights: Vec<Co2Flight>,
    /// Whether the drain holes are plugged (`false` = open, the default).
    plug_closed: bool,
    /// Byproduct mass still sitting in the basket.
    retained: f64,
    /// Byproduct mass that already leaked out (subtracted from the weight).
    leaked: f64,
    height: f64,
    hint_timer: f64,
    hint_text: &'static str,
    history: VecDeque<[f64; 3]>,
    /// Seconds left on the "byproducts dripping" marker for the scene.
    drip_timer: f64,
}

impl Default for LiftSim {
    fn default() -> Self {
        Self::new()
    }
}

impl LiftSim {
    /// Creates the simulation (call `reset` to seed the layout randomness).
    pub fn new() -> Self {
        let params = ParamSet::new(vec![ParamSpec {
            id: PARAM_SODA,
            label: "小苏打量 (baking soda)",
            description: "加入瓶中的小苏打勺数：柠檬酸固定时装得越多生成的 CO₂ 越多，但副产物也越多；1 勺气太少升不起来",
            min: SODA_MIN,
            max: SODA_MAX,
            default: SODA_DEFAULT,
            step: 1.0,
            unit: "勺",
        }])
        .unwrap_or_default();
        let mut sim = Self {
            params,
            rng: SimRng::from_seed(0),
            time: 0.0,
            sample_timer: 0.0,
            soda_molecules: Vec::new(),
            acid_molecules: Vec::new(),
            acid_present: false,
            reaction_timer: 0.0,
            reactions_done: 0,
            co2_produced: 0,
            co2_in_balloon: 0,
            co2_flights: Vec::new(),
            plug_closed: false,
            retained: 0.0,
            leaked: 0.0,
            height: 0.0,
            hint_timer: 0.0,
            hint_text: "",
            history: VecDeque::new(),
            drip_timer: 0.0,
        };
        sim.reset(0);
        sim
    }

    /// Number of scoops requested by the slider.
    fn scoops(&self) -> usize {
        let raw = self
            .params
            .get(PARAM_SODA)
            .filter(|value| value.is_finite())
            .unwrap_or(SODA_DEFAULT);
        raw.clamp(SODA_MIN, SODA_MAX).round() as usize
    }

    /// Current total weight: dry mass + reactants minus byproducts that leaked.
    fn weight(&self) -> f64 {
        DRY_MASS + LOAD_MASS - self.leaked
    }

    /// Current buoyancy: 0.30 per CO₂ molecule in the balloon.
    fn buoyancy(&self) -> f64 {
        BUOYANCY_PER_CO2 * self.co2_in_balloon as f64
    }

    /// Stage derived from the state, highest priority first: ceiling, lifting,
    /// reacting, too heavy, waiting.
    fn stage_label(&self) -> &'static str {
        if self.height >= CEILING_HEIGHT {
            "飞到顶了 (ceiling)"
        } else if self.height > 0.0 {
            "升起来了 (lifting)"
        } else if self.acid_present && (self.can_react() || !self.co2_flights.is_empty()) {
            "反应推进中 (reacting)"
        } else if self.acid_present {
            "太重升不起来 (too heavy)"
        } else {
            "待加料 (waiting)"
        }
    }

    fn stage_readout(&self) -> &'static str {
        if self.hint_timer > 0.0 && !self.hint_text.is_empty() {
            self.hint_text
        } else {
            self.stage_label()
        }
    }

    fn set_hint(&mut self, text: &'static str) {
        self.hint_timer = HINT_SECS;
        self.hint_text = text;
    }

    fn push_history(&mut self, point: [f64; 3]) {
        self.history.push_back(point);
        while self.history.len() > HISTORY_MAX_POINTS {
            self.history.pop_front();
        }
    }

    /// Fills the bottle with baking-soda molecules (one scoop = 66 molecules).
    fn add_soda(&mut self) {
        let count = self.scoops() * SODA_PER_SCOOP as usize;
        self.soda_molecules.clear();
        for _ in 0..count {
            let x = -0.7 + self.rng.unit_f32() * 1.4;
            let z = self.rng.unit_f32() * 0.6;
            let phase = self.rng.unit_f32() * std::f32::consts::TAU;
            self.soda_molecules.push(Bicarbonate {
                pos: Vec3::new(x, 0.0, z),
                phase,
                intact: true,
            });
        }
    }

    /// Fills the bottle with citric-acid molecules (always 66 molecules).
    fn pour_acid(&mut self) {
        self.acid_molecules.clear();
        for _ in 0..ACID_MOLECULES {
            let x = -0.7 + self.rng.unit_f32() * 1.4;
            let z = 0.2 + self.rng.unit_f32() * 1.4;
            let phase = self.rng.unit_f32() * std::f32::consts::TAU;
            self.acid_molecules.push(CitricAcid {
                pos: Vec3::new(x, 0.0, z),
                phase,
                protons_left: ACID_PROTONS,
            });
        }
        self.acid_present = true;
        self.reaction_timer = 0.0;
        self.reactions_done = 0;
    }

    /// Whether another proton transfer is possible.
    fn can_react(&self) -> bool {
        self.acid_present
            && self.co2_produced < CO2_CAP
            && self.acid_molecules.iter().any(|a| a.protons_left > 0)
            && self.soda_molecules.iter().any(|m| m.intact)
    }

    /// Performs one proton transfer: one baking-soda molecule turns into CO₂.
    fn react_once(&mut self) {
        let k = self.reactions_done as usize;
        let acid_index = k % ACID_MOLECULES;
        if acid_index >= self.acid_molecules.len() {
            return;
        }
        let acid = self.acid_molecules[acid_index];
        let acid_pos = molecule_pos(acid.pos, acid.phase, self.time);
        // The nearest intact baking-soda molecule reacts (ties: lowest index).
        let mut best: Option<(usize, f32)> = None;
        for (index, molecule) in self.soda_molecules.iter().enumerate() {
            if !molecule.intact {
                continue;
            }
            let pos = molecule_pos(molecule.pos, molecule.phase, self.time);
            let distance = (pos - acid_pos).length_squared();
            match best {
                Some((_, best_distance)) if best_distance <= distance => {}
                _ => best = Some((index, distance)),
            }
        }
        let Some((index, _)) = best else {
            return;
        };
        self.soda_molecules[index].intact = false;
        let converted = self.soda_molecules[index];
        let start_pos = molecule_pos(converted.pos, converted.phase, self.time);
        self.acid_molecules[acid_index].protons_left = self.acid_molecules[acid_index]
            .protons_left
            .saturating_sub(1);
        self.co2_flights.push(Co2Flight {
            start_pos,
            spawn_time: self.time,
        });
        // The byproduct (water + sodium citrate) leaks out at once when the
        // holes are open; with plugged holes it stays in the basket.
        if self.plug_closed {
            self.retained += BYPRODUCT_MASS;
        } else {
            self.leaked += BYPRODUCT_MASS;
        }
        self.reactions_done += 1;
        self.co2_produced += 1;
    }

    /// Clears every run-state field (keeps the parameters and the RNG state).
    fn clear_state(&mut self) {
        self.time = 0.0;
        self.sample_timer = 0.0;
        self.soda_molecules.clear();
        self.acid_molecules.clear();
        self.acid_present = false;
        self.reaction_timer = 0.0;
        self.reactions_done = 0;
        self.co2_produced = 0;
        self.co2_in_balloon = 0;
        self.co2_flights.clear();
        self.plug_closed = false;
        self.retained = 0.0;
        self.leaked = 0.0;
        self.height = 0.0;
        self.hint_timer = 0.0;
        self.hint_text = "";
        self.drip_timer = 0.0;
        self.history.clear();
        self.history.push_back([0.0, 0.0, DRY_MASS + LOAD_MASS]);
    }
}

/// Jittered position of a molecule in bottle-local coordinates.
fn molecule_pos(base: Vec3, phase: f32, time: f64) -> Vec3 {
    let phase = phase as f64;
    Vec3::new(
        base.x + 0.025 * (time * 1.3 + phase).sin() as f32,
        base.y + 0.015 * (time * 1.1 + phase * 1.7).sin() as f32,
        base.z + 0.025 * (time * 1.2 + phase * 0.7).cos() as f32,
    )
}

impl Simulation for LiftSim {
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
        self.rng = SimRng::from_seed(seed);
        self.clear_state();
    }

    fn step(&mut self, dt: f64) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        let dt = dt.min(0.05);

        if self.hint_timer > 0.0 {
            self.hint_timer = (self.hint_timer - dt).max(0.0);
        }
        if self.drip_timer > 0.0 {
            self.drip_timer = (self.drip_timer - dt).max(0.0);
        }
        self.time += dt;
        let leaked_before = self.leaked;

        if self.can_react() {
            self.reaction_timer += dt;
        }
        while self.reaction_timer >= REACTION_INTERVAL && self.can_react() {
            self.reaction_timer -= REACTION_INTERVAL;
            self.react_once();
        }

        // CO₂ molecules that reached the balloon inflate it now.
        let now = self.time;
        let mut arrived = 0u32;
        self.co2_flights.retain(|flight| {
            if now >= flight.spawn_time + FLIGHT_SECS {
                arrived += 1;
                false
            } else {
                true
            }
        });
        if arrived > 0 {
            self.co2_in_balloon = (self.co2_in_balloon + arrived).min(CO2_CAP);
        }

        // Byproducts left in the basket drain through the open holes.
        if !self.plug_closed && self.retained > 0.0 {
            let drain = (DRAIN_RATE * dt).min(self.retained);
            self.retained -= drain;
            self.leaked += drain;
        }

        // The basket rises while the buoyancy exceeds the total weight.
        let buoyancy = self.buoyancy();
        let weight = self.weight();
        if buoyancy > weight {
            self.height = (self.height + (buoyancy - weight) * RISE_GAIN * dt).min(CEILING_HEIGHT);
        }

        if !self.plug_closed && self.leaked > leaked_before {
            self.drip_timer = DRIP_TIMER_SECS;
        }

        self.sample_timer += dt;
        if self.sample_timer >= HISTORY_SAMPLE_DT {
            self.sample_timer -= HISTORY_SAMPLE_DT;
            let buoyancy = self.buoyancy();
            let weight = self.weight();
            self.push_history([self.time, buoyancy, weight]);
        }
    }

    fn output(&self) -> SimOutput {
        let chart = Chart {
            title: "浮力与总重随时间变化".to_owned(),
            x_label: "时间 (s)".to_owned(),
            y_label: "浮力 / 总重 (单位)".to_owned(),
            series: vec![
                Series {
                    name: "浮力 (buoyancy)".to_owned(),
                    color: COLOR_BUOYANCY_SERIES,
                    points: self.history.iter().map(|s| [s[0], s[1]]).collect(),
                    dashed: false,
                },
                Series {
                    name: "总重 (weight)".to_owned(),
                    color: COLOR_WEIGHT_SERIES,
                    points: self.history.iter().map(|s| [s[0], s[2]]).collect(),
                    dashed: false,
                },
            ],
            reference_lines: Vec::new(),
            y_range: Some((0.0, 120.0)),
        };
        let readouts = vec![
            Readout {
                label: "阶段 (stage)".to_owned(),
                value: self.stage_readout().to_owned(),
            },
            Readout {
                label: "气球里的 CO₂ (CO₂ in balloon)".to_owned(),
                value: format!("{} / {} 个", self.co2_in_balloon, CO2_CAP),
            },
            Readout {
                label: "浮力 (buoyancy)".to_owned(),
                value: format!("{:.1} 单位", self.buoyancy()),
            },
            Readout {
                label: "总重 (weight)".to_owned(),
                value: format!("{:.1} 单位", self.weight()),
            },
            Readout {
                label: "高度 (height)".to_owned(),
                value: format!("{:.1} m", self.height),
            },
        ];
        let mut scene = Scene3D::default();
        scene::add_scene(self, &mut scene);
        let inset = inset::build_inset(
            self.buoyancy(),
            self.weight(),
            self.plug_closed,
            self.drip_timer > 0.0,
        );
        SimOutput {
            scene,
            inset: Some(inset),
            chart: Some(chart),
            histogram: None,
            panels: Vec::new(),
            readouts,
        }
    }

    fn actions(&self) -> &[ActionSpec] {
        if self.plug_closed {
            &ACTIONS_PLUGGED
        } else {
            &ACTIONS_OPEN
        }
    }

    fn trigger_action(&mut self, id: &str) -> Result<(), SimError> {
        match id {
            ACTION_ADD_SODA => {
                if !self.acid_present && self.soda_molecules.is_empty() {
                    self.add_soda();
                } else {
                    self.set_hint(HINT_HAS_SODA);
                }
                Ok(())
            }
            ACTION_POUR_ACID => {
                if self.acid_present {
                    self.set_hint(HINT_ACID_POURED);
                } else if self.soda_molecules.is_empty() {
                    self.set_hint(HINT_NEED_SODA);
                } else {
                    self.pour_acid();
                }
                Ok(())
            }
            ACTION_TOGGLE_PLUG => {
                self.plug_closed = !self.plug_closed;
                Ok(())
            }
            ACTION_RESTART => {
                self.clear_state();
                Ok(())
            }
            _ => Err(SimError::UnknownAction(id.to_owned())),
        }
    }

    fn initial_view(&self) -> Option<CameraPreset> {
        Some(CameraPreset {
            yaw: 0.0,
            pitch: 0.30,
            distance: 52.0,
            target: Vec3::new(0.0, 0.0, 10.0),
        })
    }
}

/// Catalog entry for the CO₂ balloon-lift simulation.
pub fn descriptor() -> SimDescriptor {
    SimDescriptor {
        metadata: METADATA,
        factory: || Box::new(LiftSim::new()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sci_core::Simulation;

    /// Starts the reaction: baking soda first, then citric acid.
    fn start_reaction(sim: &mut LiftSim) {
        sim.trigger_action("add_soda").unwrap();
        sim.trigger_action("pour_acid").unwrap();
    }

    /// Advances the simulation by the given number of seconds at 50 Hz.
    fn run_seconds(sim: &mut LiftSim, seconds: f64) {
        for _ in 0..(seconds * 50.0).round() as usize {
            sim.step(0.02);
        }
    }

    /// Value of the readout whose label contains the given text.
    fn readout(sim: &LiftSim, part: &str) -> String {
        sim.output()
            .readouts
            .iter()
            .find(|r| r.label.contains(part))
            .map(|r| r.value.clone())
            .unwrap_or_default()
    }

    #[test]
    fn two_scoops_with_open_holes_lift_off_to_the_ceiling() {
        let mut sim = LiftSim::new();
        start_reaction(&mut sim);
        let mut lift_off: Option<f64> = None;
        for _ in 0..1000 {
            sim.step(0.02);
            if lift_off.is_none() && sim.height > 0.0 {
                lift_off = Some(sim.time);
            }
        }
        let lift_off = lift_off.expect("the basket lifts off with two scoops and open holes");
        assert!(
            (9.0..=11.0).contains(&lift_off),
            "lift-off happens around 9–11 s, got {lift_off}"
        );
        assert_eq!(sim.height, CEILING_HEIGHT);
        assert!(sim.buoyancy() > sim.weight());
        assert!(
            (sim.weight() - 27.0).abs() < 1e-9,
            "weight after all byproducts leaked: {}",
            sim.weight()
        );
        assert_eq!(sim.co2_in_balloon, 132);
        assert!(sim.co2_flights.is_empty());
        assert_eq!(sim.stage_label(), "飞到顶了 (ceiling)");
        assert_eq!(readout(&sim, "阶段"), "飞到顶了 (ceiling)");
        assert_eq!(readout(&sim, "气球里的 CO₂"), "132 / 198 个");
        assert_eq!(readout(&sim, "浮力"), "39.6 单位");
        assert_eq!(readout(&sim, "总重"), "27.0 单位");
        assert_eq!(readout(&sim, "高度"), "8.0 m");
        assert!((200..=201).contains(&sim.history.len()));
    }

    #[test]
    fn plugged_holes_keep_full_weight_and_never_lift() {
        let mut sim = LiftSim::new();
        sim.trigger_action("toggle_plug").unwrap();
        assert!(sim.plug_closed);
        assert_eq!(sim.actions()[2].id, "toggle_plug");
        assert_eq!(sim.actions()[2].label, "打开漏孔 (open holes)");
        start_reaction(&mut sim);
        let mut max_buoyancy = 0.0_f64;
        for _ in 0..1000 {
            sim.step(0.02);
            max_buoyancy = max_buoyancy.max(sim.buoyancy());
            assert_eq!(sim.weight(), 60.0, "plugged holes keep the full weight");
            assert_eq!(sim.height, 0.0, "plugged holes never lift");
        }
        assert!((max_buoyancy - 39.6).abs() < 1e-9);
        assert_eq!(sim.height, 0.0);
        assert_eq!(sim.co2_in_balloon, 132);
        assert!((sim.retained - 33.0).abs() < 1e-9);
        assert_eq!(sim.leaked, 0.0);
        assert_eq!(sim.drip_timer, 0.0);
        assert_eq!(sim.stage_label(), "太重升不起来 (too heavy)");
        assert_eq!(readout(&sim, "阶段"), "太重升不起来 (too heavy)");
        assert_eq!(readout(&sim, "总重"), "60.0 单位");

        // Opening the holes again drains the retained byproducts: the basket
        // gets lighter than the buoyancy and starts to rise.
        sim.trigger_action("toggle_plug").unwrap();
        assert!(!sim.plug_closed);
        assert_eq!(sim.actions()[2].label, "堵住漏孔 (plug holes)");
        for _ in 0..5 {
            sim.step(0.02);
        }
        assert!(sim.drip_timer > 0.0, "draining lights the drip marker");
        for _ in 0..395 {
            sim.step(0.02);
        }
        assert_eq!(sim.retained, 0.0);
        assert!((sim.weight() - 27.0).abs() < 1e-9);
        assert!(sim.buoyancy() > sim.weight());
        assert!(sim.height > 0.0, "the basket starts rising again");
        assert_eq!(sim.drip_timer, 0.0, "drip marker fades after the drain");
    }

    #[test]
    fn one_scoop_never_lifts_even_with_open_holes() {
        let mut sim = LiftSim::new();
        sim.param_set_mut().set(PARAM_SODA, 1.0).unwrap();
        start_reaction(&mut sim);
        let mut max_height = 0.0_f64;
        for _ in 0..1000 {
            sim.step(0.02);
            max_height = max_height.max(sim.height);
        }
        assert_eq!(sim.co2_in_balloon, 66);
        assert!((sim.buoyancy() - 19.8).abs() < 1e-9);
        assert!((sim.weight() - 43.5).abs() < 1e-9);
        assert_eq!(sim.height, 0.0);
        assert_eq!(max_height, 0.0);
        assert_eq!(sim.stage_label(), "太重升不起来 (too heavy)");
        assert_eq!(readout(&sim, "气球里的 CO₂"), "66 / 198 个");
        assert_eq!(readout(&sim, "浮力"), "19.8 单位");
        assert_eq!(readout(&sim, "总重"), "43.5 单位");
        assert_eq!(readout(&sim, "高度"), "0.0 m");
    }

    #[test]
    fn three_scoops_reach_ceiling_with_198_co2() {
        let mut sim = LiftSim::new();
        sim.param_set_mut().set(PARAM_SODA, 3.0).unwrap();
        start_reaction(&mut sim);
        for _ in 0..1100 {
            sim.step(0.02);
        }
        assert_eq!(
            sim.co2_in_balloon, 198,
            "acid limits the reaction to 198 CO₂"
        );
        assert!(sim.co2_flights.is_empty());
        assert!(!sim.can_react());
        assert!((sim.buoyancy() - 59.4).abs() < 1e-9);
        assert!((sim.weight() - 10.5).abs() < 1e-9);
        assert!(sim.buoyancy() > sim.weight());
        assert_eq!(sim.height, CEILING_HEIGHT);
        assert_eq!(sim.stage_label(), "飞到顶了 (ceiling)");
        assert_eq!(readout(&sim, "气球里的 CO₂"), "198 / 198 个");
        assert_eq!(readout(&sim, "浮力"), "59.4 单位");
        assert_eq!(readout(&sim, "总重"), "10.5 单位");
        assert_eq!(readout(&sim, "高度"), "8.0 m");
    }

    #[test]
    fn readouts_and_chart_match_spec() {
        let sim = LiftSim::new();
        let out = sim.output();
        assert!(
            !out.scene.spheres.is_empty() && !out.scene.labels.is_empty(),
            "scene is wired in Task 2"
        );
        assert!(out.inset.is_some());
        assert!(out.histogram.is_none());
        assert!(out.panels.is_empty());
        let labels: Vec<&str> = out.readouts.iter().map(|r| r.label.as_str()).collect();
        assert_eq!(
            labels,
            vec![
                "阶段 (stage)",
                "气球里的 CO₂ (CO₂ in balloon)",
                "浮力 (buoyancy)",
                "总重 (weight)",
                "高度 (height)",
            ]
        );
        let values: Vec<&str> = out.readouts.iter().map(|r| r.value.as_str()).collect();
        assert_eq!(
            values,
            vec![
                "待加料 (waiting)",
                "0 / 198 个",
                "0.0 单位",
                "60.0 单位",
                "0.0 m",
            ]
        );
        let chart = out.chart.expect("chart");
        assert_eq!(chart.title, "浮力与总重随时间变化");
        assert_eq!(chart.x_label, "时间 (s)");
        assert_eq!(chart.y_label, "浮力 / 总重 (单位)");
        assert_eq!(chart.y_range, Some((0.0, 120.0)));
        assert!(chart.reference_lines.is_empty());
        assert_eq!(chart.series.len(), 2);
        assert_eq!(chart.series[0].name, "浮力 (buoyancy)");
        assert_eq!(chart.series[0].color, COLOR_BUOYANCY_SERIES);
        assert_eq!(chart.series[0].color, Rgba::rgb(56, 189, 248));
        assert!(!chart.series[0].dashed);
        assert_eq!(chart.series[0].points, vec![[0.0, 0.0]]);
        assert_eq!(chart.series[1].name, "总重 (weight)");
        assert_eq!(chart.series[1].color, COLOR_WEIGHT_SERIES);
        assert_eq!(chart.series[1].color, Rgba::rgb(239, 68, 68));
        assert!(!chart.series[1].dashed);
        assert_eq!(chart.series[1].points, vec![[0.0, 60.0]]);

        let mut sim = LiftSim::new();
        start_reaction(&mut sim);
        for _ in 0..100 {
            sim.step(0.02);
        }
        let out = sim.output();
        assert_eq!(out.readouts[0].value, "反应推进中 (reacting)");
        assert_eq!(
            out.readouts[1].value,
            format!("{} / {} 个", sim.co2_in_balloon, CO2_CAP)
        );
        assert_eq!(out.readouts[2].value, format!("{:.1} 单位", sim.buoyancy()));
        assert_eq!(out.readouts[3].value, format!("{:.1} 单位", sim.weight()));
        assert_eq!(out.readouts[4].value, format!("{:.1} m", sim.height));
        assert_eq!(out.readouts[4].value, "0.0 m");
        assert!(sim.co2_in_balloon > 0);
        assert!(sim.time > 1.9);
        let chart = out.chart.expect("chart");
        assert_eq!(chart.series[0].points.len(), chart.series[1].points.len());
        assert!((20..=22).contains(&chart.series[0].points.len()));
        assert_eq!(chart.series[0].points.len(), sim.history.len());
        for (i, sample) in sim.history.iter().enumerate() {
            assert_eq!(chart.series[0].points[i][0], sample[0]);
            assert_eq!(chart.series[0].points[i][1], sample[1]);
            assert_eq!(chart.series[1].points[i][0], sample[0]);
            assert_eq!(chart.series[1].points[i][1], sample[2]);
            assert!((0.0..=120.0).contains(&sample[1]));
            assert!((0.0..=120.0).contains(&sample[2]));
            let n = (sample[1] / BUOYANCY_PER_CO2).round();
            assert!(
                (sample[1] - BUOYANCY_PER_CO2 * n).abs() < 1e-9,
                "buoyancy sample {} follows the formula",
                sample[1]
            );
            let r = ((DRY_MASS + LOAD_MASS - sample[2]) / BYPRODUCT_MASS).round();
            assert!(
                (sample[2] - (DRY_MASS + LOAD_MASS - BYPRODUCT_MASS * r)).abs() < 1e-9,
                "weight sample {} follows the formula",
                sample[2]
            );
        }
        let last_buoyancy = chart.series[0].points.last().expect("point");
        assert_eq!(last_buoyancy[0], sim.time);
        assert_eq!(last_buoyancy[1], sim.buoyancy());
        let last_weight = chart.series[1].points.last().expect("point");
        assert_eq!(last_weight[0], sim.time);
        assert_eq!(last_weight[1], sim.weight());
    }

    #[test]
    fn actions_validation_and_hints() {
        let mut sim = LiftSim::new();
        assert_eq!(sim.actions().len(), 4);
        let ids: Vec<&str> = sim.actions().iter().map(|a| a.id).collect();
        assert_eq!(ids, vec!["add_soda", "pour_acid", "toggle_plug", "restart"]);
        assert_eq!(sim.actions()[0].label, "加小苏打 (add baking soda)");
        assert_eq!(sim.actions()[1].label, "倒入柠檬酸溶液 (pour citric acid)");
        assert_eq!(sim.actions()[2].label, "堵住漏孔 (plug holes)");
        assert_eq!(sim.actions()[3].label, "重新开始 (restart)");

        // Pouring acid before adding soda only shows a hint.
        sim.trigger_action("pour_acid").unwrap();
        assert!(!sim.acid_present);
        assert!(sim.acid_molecules.is_empty());
        assert_eq!(sim.stage_label(), "待加料 (waiting)");
        assert_eq!(readout(&sim, "阶段"), "先加小苏打 (add baking soda first)");

        // Adding soda fills the bottle with scoops × 66 molecules.
        sim.trigger_action("add_soda").unwrap();
        assert_eq!(sim.soda_molecules.len(), 2 * SODA_PER_SCOOP as usize);
        assert!(sim.soda_molecules.iter().all(|m| m.intact));
        assert!(!sim.acid_present);

        // Adding a second time only shows the already-added hint.
        sim.trigger_action("add_soda").unwrap();
        assert_eq!(sim.soda_molecules.len(), 2 * SODA_PER_SCOOP as usize);
        assert_eq!(
            readout(&sim, "阶段"),
            "瓶里已经加过小苏打了 (already added)"
        );

        // Pouring acid starts the reaction.
        sim.trigger_action("pour_acid").unwrap();
        assert!(sim.acid_present);
        assert_eq!(sim.acid_molecules.len(), ACID_MOLECULES);
        assert!(
            sim.acid_molecules
                .iter()
                .all(|a| a.protons_left == ACID_PROTONS)
        );
        run_seconds(&mut sim, 1.6);
        assert_eq!(sim.stage_label(), "反应推进中 (reacting)");
        assert_eq!(readout(&sim, "阶段"), "反应推进中 (reacting)");

        // Re-pouring only shows the already-poured hint.
        sim.trigger_action("pour_acid").unwrap();
        assert_eq!(sim.acid_molecules.len(), ACID_MOLECULES);
        assert_eq!(
            readout(&sim, "阶段"),
            "柠檬酸溶液已经倒过了 (already poured)"
        );

        // Toggling the plug swaps the button label.
        sim.trigger_action("toggle_plug").unwrap();
        assert!(sim.plug_closed);
        assert_eq!(sim.actions()[2].id, "toggle_plug");
        assert_eq!(sim.actions()[2].label, "打开漏孔 (open holes)");
        sim.trigger_action("toggle_plug").unwrap();
        assert!(!sim.plug_closed);
        assert_eq!(sim.actions()[2].label, "堵住漏孔 (plug holes)");

        // Restart clears everything, including the plug and the hint.
        sim.trigger_action("toggle_plug").unwrap();
        sim.trigger_action("restart").unwrap();
        assert!(!sim.plug_closed);
        assert_eq!(sim.actions()[2].label, "堵住漏孔 (plug holes)");
        assert_eq!(sim.time, 0.0);
        assert_eq!(sim.hint_timer, 0.0);
        assert_eq!(sim.hint_text, "");
        assert!(sim.soda_molecules.is_empty());
        assert!(sim.acid_molecules.is_empty());
        assert!(!sim.acid_present);
        assert!(sim.co2_flights.is_empty());
        assert_eq!(sim.co2_in_balloon, 0);
        assert_eq!(sim.retained, 0.0);
        assert_eq!(sim.leaked, 0.0);
        assert_eq!(sim.height, 0.0);
        assert_eq!(sim.history.len(), 1);
        assert_eq!(
            sim.history.front().copied(),
            Some([0.0, 0.0, DRY_MASS + LOAD_MASS])
        );
        assert_eq!(readout(&sim, "阶段"), "待加料 (waiting)");

        assert!(matches!(
            sim.trigger_action("launch"),
            Err(SimError::UnknownAction(_))
        ));

        // Parameter: 1–5 scoops, default 2, step 1, unit 勺.
        let mut fresh = LiftSim::new();
        let specs = fresh.param_set().specs();
        assert_eq!(specs.len(), 1);
        let spec = &specs[0];
        assert_eq!(spec.id, PARAM_SODA);
        assert_eq!(spec.label, "小苏打量 (baking soda)");
        assert_eq!(
            (spec.min, spec.max, spec.default, spec.step),
            (1.0, 5.0, 2.0, 1.0)
        );
        assert_eq!(spec.unit, "勺");
        assert_eq!(fresh.param_set().get(PARAM_SODA), Some(2.0));
        assert_eq!(fresh.param_set_mut().set(PARAM_SODA, 9.0).unwrap(), 5.0);
        assert_eq!(fresh.param_set_mut().set(PARAM_SODA, -3.0).unwrap(), 1.0);
        assert_eq!(fresh.param_set_mut().set(PARAM_SODA, 3.0).unwrap(), 3.0);
        fresh.trigger_action("add_soda").unwrap();
        assert_eq!(fresh.soda_molecules.len(), 3 * SODA_PER_SCOOP as usize);
        assert!(matches!(
            fresh.param_set_mut().set(PARAM_SODA, f64::NAN),
            Err(SimError::NonFiniteValue { .. })
        ));
    }

    #[test]
    fn non_finite_dt_and_reset() {
        let mut sim = LiftSim::new();
        start_reaction(&mut sim);
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 0.0, -1.0] {
            sim.step(bad);
        }
        assert_eq!(sim.time, 0.0);
        assert_eq!(sim.reaction_timer, 0.0);
        assert_eq!(sim.reactions_done, 0);
        assert!(sim.co2_flights.is_empty());
        assert_eq!(sim.history.len(), 1);
        sim.step(1e9);
        assert!((sim.time - 0.05).abs() < 1e-9, "dt is clamped to 0.05 s");

        sim.reset(7);
        sim.trigger_action("add_soda").unwrap();
        sim.trigger_action("pour_acid").unwrap();
        run_seconds(&mut sim, 65.0);
        assert!(sim.height > 0.0);
        assert!(sim.co2_in_balloon > 0);
        assert_eq!(sim.history.len(), HISTORY_MAX_POINTS, "history is capped");
        sim.trigger_action("toggle_plug").unwrap();
        assert!(sim.plug_closed);

        sim.reset(7);
        assert_eq!(sim.time, 0.0);
        assert_eq!(sim.sample_timer, 0.0);
        assert!(sim.soda_molecules.is_empty());
        assert!(sim.acid_molecules.is_empty());
        assert!(!sim.acid_present);
        assert_eq!(sim.reaction_timer, 0.0);
        assert_eq!(sim.reactions_done, 0);
        assert_eq!(sim.co2_produced, 0);
        assert_eq!(sim.co2_in_balloon, 0);
        assert!(sim.co2_flights.is_empty());
        assert!(!sim.plug_closed);
        assert_eq!(sim.retained, 0.0);
        assert_eq!(sim.leaked, 0.0);
        assert_eq!(sim.height, 0.0);
        assert_eq!(sim.drip_timer, 0.0);
        assert_eq!(sim.hint_timer, 0.0);
        assert_eq!(sim.hint_text, "");
        assert_eq!(sim.history.len(), 1);
        assert_eq!(
            sim.history.front().copied(),
            Some([0.0, 0.0, DRY_MASS + LOAD_MASS])
        );
        let out = sim.output();
        assert_eq!(out.readouts[0].value, "待加料 (waiting)");
        let chart = out.chart.expect("chart");
        assert_eq!(chart.series[0].points, vec![[0.0, 0.0]]);
        assert_eq!(chart.series[1].points, vec![[0.0, 60.0]]);

        // Same seed, same run, same output.
        let mut a = LiftSim::new();
        let mut b = LiftSim::new();
        a.reset(7);
        b.reset(7);
        start_reaction(&mut a);
        start_reaction(&mut b);
        run_seconds(&mut a, 8.0);
        run_seconds(&mut b, 8.0);
        assert_eq!(a.output(), b.output());
    }

    #[test]
    fn metadata_and_initial_view_match_the_spec() {
        let sim = LiftSim::new();
        let meta = sim.metadata();
        assert_eq!(meta, METADATA);
        assert_eq!(meta.id, "co2_lift");
        assert_eq!(meta.title, "CO₂ 气球提篮 (CO₂ Balloon Lift)");
        assert_eq!(meta.subject, Subject::Chemistry);
        assert_eq!(meta.branch, "化学反应 (Chemical Reactions)");
        assert_eq!(
            meta.tags,
            [
                "二氧化碳 (CO₂)",
                "浮力 (buoyancy)",
                "化学反应 (chemical reaction)",
            ]
        );
        assert!(meta.summary.contains("浮力"));
        assert!(meta.hint.contains("漏孔"));
        assert!(meta.note.contains("浮力"));
        assert!(meta.note.contains("副产物"));
        assert!(meta.note.contains("堵住"));
        assert!(meta.note.contains("教学简化"));
        assert!(meta.note.contains("比空气重"));
        assert_eq!(
            meta.canvas_hint,
            "Shift/右键拖拽旋转视角 · 滚轮缩放 · 双击复位"
        );
        let preset = sim.initial_view().expect("preset");
        assert_eq!(
            preset,
            CameraPreset {
                yaw: 0.0,
                pitch: 0.30,
                distance: 52.0,
                target: Vec3::new(0.0, 0.0, 10.0),
            }
        );
        let descriptor = descriptor();
        assert_eq!(descriptor.metadata.id, "co2_lift");
        assert_eq!((descriptor.factory)().metadata(), METADATA);
    }
}
