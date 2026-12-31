//! CO₂-powered cart: baking soda + citric acid blow CO₂ out to the left and
//! push the cart to the right (Newton's third law), then the cart coasts on a
//! frictionless floor (Newton's first law) until it hits the 30 m barrier.

use std::collections::VecDeque;

use sci_core::{
    ActionSpec, CameraPreset, Chart, ParamSet, ParamSpec, Readout, ReferenceLine, Rgba, Scene3D,
    Series, SimError, SimMetadata, SimOutput, SimRng, Simulation, Subject, Vec3,
};

use crate::SimDescriptor;
use crate::reaction::molecules::acid_hydrogen_position;

mod inset;
mod scene;

pub(crate) const METADATA: SimMetadata = SimMetadata {
    id: "co2_cart",
    title: "气泡动力小车 (CO₂ Cart)",
    subject: Subject::Chemistry,
    branch: "化学反应 (Chemical Reactions)",
    tags: &[
        "牛顿第三定律 (Newton's third law)",
        "酸碱反应 (acid-base reaction)",
        "二氧化碳 (CO₂)",
    ],
    summary: "横放的瓶子装在小车上：柠檬酸和小苏打反应生成 CO₂，从瓶口向左喷出——瓶推气体向左（作用力），气体推小车向右（反作用力），小车在光滑地面上加速前进，气体用完后匀速滑行。",
    hint: "先点「加小苏打 (add baking soda)」把白色小苏打分子撒进横放的瓶子里，再点「倒入柠檬酸溶液 (pour citric acid)」倒入柠檬酸——每 0.08 秒生成一个 CO₂ 分子，它飞到瓶口向左喷出，每喷出一个就给小车一个向右的冲量（速度加 0.02 m/s）；反应结束后小车在光滑地面上匀速滑行（牛顿第一定律），到 30 m 挡板停下。想看对比：改「小苏打量」滑块再点一次「加小苏打」就是新一局，上一局曲线会以淡色留在图上。",
    note: "小知识：牛顿第三定律指出，作用力与反作用力大小相等、方向相反、并且作用在两个不同的物体上——瓶推气体向左（作用力），气体推瓶和小车向右（反作用力）。气体用完以后，光滑地面上没有摩擦，小车不受水平方向的力，就保持原来的速度做匀速直线运动（牛顿第一定律），直到撞上 30 m 挡板才停下。真实的火箭和喷气飞机也是同样的道理：向后（或向下）喷出气体，自己就被推向相反方向。教学简化：这里用固定冲量模型（每喷出 1 个 CO₂ 速度加 0.02 m/s），而不是精确的动量守恒 m·Δv；也不模拟空气阻力和瓶子变轻。",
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
const ACID_PROTONS: u8 = 3;
/// Maximum number of CO₂ molecules (66 × 3 acidic hydrogens).
pub(crate) const CO2_CAP: u32 = 198;
/// Time between two proton transfers.
const REACTION_INTERVAL: f64 = 0.08;
/// Time a CO₂ molecule needs to travel from its birth spot to the mouth.
const MOUTH_FLIGHT_SECS: f64 = 0.35;
/// Speed gained by the cart each time one CO₂ molecule leaves the mouth.
pub(crate) const DELTA_V_PER_CO2: f64 = 0.02;
/// Distance from the start to the barrier.
pub(crate) const FINISH_DISTANCE: f64 = 30.0;
/// Sampling period of the distance-time curve.
const HISTORY_SAMPLE_DT: f64 = 0.05;
/// Maximum number of samples kept for the current round.
const HISTORY_MAX_POINTS: usize = 1200;
/// Lifetime of a CO₂ jet particle outside the mouth.
const JET_FLIGHT_SECS: f64 = 0.9;
/// Lifetime of a reaction link and of the citric-acid flash.
const LINK_SECS: f64 = 0.25;
/// How long an action hint replaces the stage readout.
const HINT_SECS: f64 = 1.5;

/// Center height of the lying bottle.
const BOTTLE_CENTER_Z: f32 = 6.2;
/// Inner spawn radius that keeps molecules clear of the glass wall.
const SPAWN_RADIUS: f32 = 2.8;

const COLOR_CURRENT_SERIES: Rgba = Rgba::rgb(56, 189, 248);
const COLOR_PREV_SERIES: Rgba = Rgba::with_alpha(148, 163, 184, 160);
const COLOR_FINISH_LINE: Rgba = Rgba::rgb(148, 163, 184);

const ACTION_ADD_SODA: &str = "add_soda";
const ACTION_POUR_ACID: &str = "pour_acid";
const HINT_NEED_SODA: &str = "先加小苏打 (add baking soda first)";
const HINT_ACID_POURED: &str = "柠檬酸溶液已经倒过了 (already poured)";

const ACTIONS: [ActionSpec; 2] = [
    ActionSpec {
        id: ACTION_ADD_SODA,
        label: "加小苏打 (add baking soda)",
        description: "把白色小苏打粉末加进瓶子（用「小苏打量」滑块控制勺数；改勺数后再点一次就是新一局）",
    },
    ActionSpec {
        id: ACTION_POUR_ACID,
        label: "倒入柠檬酸溶液 (pour citric acid)",
        description: "倒入柠檬酸溶液 (citric acid)：和小苏打一接触就开始冒泡产气，CO₂ 从瓶口向左喷出",
    },
];

/// Progress of the cart run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stage {
    /// Waiting for ingredients (empty bottle or powder added, acid not yet poured).
    Waiting,
    /// Acid poured, CO₂ being produced or still flying to the mouth.
    Reacting,
    /// No more reactions and no CO₂ left in the bottle: constant-speed coasting.
    Coasting,
    /// Reached the 30 m barrier: distance frozen at 30.0 m, speed zero.
    Arrived,
}

/// One baking-soda molecule (NaHCO₃) floating in the bottle.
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

/// A Na+ ion left behind in the bottle by a consumed baking-soda molecule.
#[derive(Debug, Clone, Copy)]
struct SodiumIon {
    /// Where the baking-soda molecule was when it reacted.
    pos: Vec3,
    /// Drift phase of the ion.
    phase: f32,
}

/// An H₂O molecule left behind in the bottle by a consumed baking-soda molecule.
#[derive(Debug, Clone, Copy)]
struct WaterMolecule {
    /// Where the baking-soda molecule was when it reacted.
    pos: Vec3,
    /// Drift phase of the molecule.
    phase: f32,
}

/// A CO₂ molecule on its way from its birth spot to the bottle mouth.
#[derive(Debug, Clone, Copy)]
struct Co2InBottle {
    /// Where the molecule was created.
    start_pos: Vec3,
    /// When the molecule was created.
    spawn_time: f64,
}

/// A CO₂ particle that has left the mouth and flies to the left.
#[derive(Debug, Clone, Copy)]
struct JetParticle {
    /// When the particle left the mouth.
    spawn_time: f64,
}

/// The proton transfer drawn from an acidic hydrogen to a baking-soda molecule.
#[derive(Debug, Clone, Copy)]
struct ReactionLink {
    /// Position of the acidic hydrogen.
    from: Vec3,
    /// Position of the baking-soda molecule that reacts.
    to: Vec3,
    /// When the transfer happened.
    start: f64,
}

pub struct CartSim {
    params: ParamSet,
    rng: SimRng,
    time: f64,
    sample_timer: f64,
    stage: Stage,
    hint_timer: f64,
    hint_text: &'static str,
    soda_molecules: Vec<Bicarbonate>,
    acid_molecules: Vec<CitricAcid>,
    na_ions: Vec<SodiumIon>,
    water: Vec<WaterMolecule>,
    acid_present: bool,
    reaction_timer: f64,
    reactions_done: u32,
    co2_produced: u32,
    co2_ejected: u32,
    co2_in_bottle: Vec<Co2InBottle>,
    jets: Vec<JetParticle>,
    reaction_links: Vec<ReactionLink>,
    acid_flash: Vec<(usize, f64)>,
    velocity: f64,
    distance: f64,
    history: VecDeque<[f64; 2]>,
    prev_history: VecDeque<[f64; 2]>,
}

impl Default for CartSim {
    fn default() -> Self {
        Self::new()
    }
}

impl CartSim {
    /// Creates the simulation (call `reset` to seed the layout randomness).
    pub fn new() -> Self {
        let params = ParamSet::new(vec![ParamSpec {
            id: PARAM_SODA,
            label: "小苏打量 (baking soda)",
            description: "加入瓶中的小苏打勺数：柠檬酸固定时，加得越多生成的 CO₂ 越多、喷气越多，小车越快到达 30 m 挡板",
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
            stage: Stage::Waiting,
            hint_timer: 0.0,
            hint_text: "",
            soda_molecules: Vec::new(),
            acid_molecules: Vec::new(),
            na_ions: Vec::new(),
            water: Vec::new(),
            acid_present: false,
            reaction_timer: 0.0,
            reactions_done: 0,
            co2_produced: 0,
            co2_ejected: 0,
            co2_in_bottle: Vec::new(),
            jets: Vec::new(),
            reaction_links: Vec::new(),
            acid_flash: Vec::new(),
            velocity: 0.0,
            distance: 0.0,
            history: VecDeque::new(),
            prev_history: VecDeque::new(),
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

    fn stage_label(&self) -> &'static str {
        match self.stage {
            Stage::Waiting => "待加料 (waiting)",
            Stage::Reacting => "反应推进中 (reacting)",
            Stage::Coasting => "匀速滑行 (coasting)",
            Stage::Arrived => "到达终点 (arrived)",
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

    /// Number of baking-soda molecules that still carry their acidic hydrogen.
    fn intact_count(&self) -> usize {
        self.soda_molecules.iter().filter(|m| m.intact).count()
    }

    fn push_history(&mut self, point: [f64; 2]) {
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
            // The powder piles up near the lower-left wall of the lying bottle.
            let x = -5.5 + self.rng.unit_f32() * 4.5;
            let z = 3.8 + self.rng.unit_f32() * 1.4;
            let dz = z - BOTTLE_CENTER_Z;
            let half_y = (SPAWN_RADIUS * SPAWN_RADIUS - dz * dz).max(0.0).sqrt();
            let y = (self.rng.unit_f32() * 2.0 - 1.0) * half_y * 0.8;
            let phase = self.rng.unit_f32() * std::f32::consts::TAU;
            self.soda_molecules.push(Bicarbonate {
                pos: Vec3::new(x, y, z),
                phase,
                intact: true,
            });
        }
    }

    /// Fills the bottle with citric-acid molecules (always 66 molecules).
    fn pour_acid(&mut self) {
        self.acid_molecules.clear();
        for _ in 0..ACID_MOLECULES {
            // The drawn citric-acid molecule reaches 1.7 left/right and 1.29
            // below its anchor, so keep anchors clear of the curved glass.
            let x = -4.2 + self.rng.unit_f32() * 8.4;
            let z = 4.8 + self.rng.unit_f32() * 3.4;
            let dz = z - BOTTLE_CENTER_Z;
            let half_y = (SPAWN_RADIUS * SPAWN_RADIUS - dz * dz).max(0.0).sqrt();
            let y = (self.rng.unit_f32() * 2.0 - 1.0) * half_y;
            let phase = self.rng.unit_f32() * std::f32::consts::TAU;
            self.acid_molecules.push(CitricAcid {
                pos: Vec3::new(x, y, z),
                phase,
                protons_left: ACID_PROTONS,
            });
        }
        self.acid_present = true;
        self.reaction_timer = 0.0;
        self.reactions_done = 0;
        self.stage = Stage::Reacting;
    }

    /// Whether another proton transfer is possible.
    fn can_react(&self) -> bool {
        self.acid_present
            && self.acid_molecules.iter().any(|a| a.protons_left > 0)
            && self.soda_molecules.iter().any(|m| m.intact)
    }

    /// Performs one proton transfer: one baking-soda molecule turns into CO₂.
    fn react_once(&mut self) {
        let k = self.reactions_done as usize;
        let acid_index = k % ACID_MOLECULES;
        let slot = k / ACID_MOLECULES;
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
        self.co2_in_bottle.push(Co2InBottle {
            start_pos,
            spawn_time: self.time,
        });
        let ion_phase = self.rng.unit_f32() * std::f32::consts::TAU;
        self.na_ions.push(SodiumIon {
            pos: start_pos,
            phase: ion_phase,
        });
        let water_phase = self.rng.unit_f32() * std::f32::consts::TAU;
        self.water.push(WaterMolecule {
            pos: start_pos,
            phase: water_phase,
        });
        self.reaction_links.push(ReactionLink {
            from: acid_hydrogen_position(acid_pos, slot),
            to: start_pos,
            start: self.time,
        });
        self.acid_flash.push((acid_index, self.time));
        self.reactions_done += 1;
        self.co2_produced += 1;
    }

    /// Resets the run state (keeps the parameters, the RNG and the ghost curve).
    fn clear_round(&mut self) {
        self.time = 0.0;
        self.sample_timer = 0.0;
        self.stage = Stage::Waiting;
        self.hint_timer = 0.0;
        self.hint_text = "";
        self.history.clear();
        self.soda_molecules.clear();
        self.acid_molecules.clear();
        self.na_ions.clear();
        self.water.clear();
        self.acid_present = false;
        self.reaction_timer = 0.0;
        self.reactions_done = 0;
        self.co2_produced = 0;
        self.co2_ejected = 0;
        self.co2_in_bottle.clear();
        self.jets.clear();
        self.reaction_links.clear();
        self.acid_flash.clear();
        self.velocity = 0.0;
        self.distance = 0.0;
    }

    /// Starts a fresh round with the current scoop count: the current curve
    /// becomes the ghost ("previous round") and the new round starts at t = 0.
    fn start_new_round(&mut self) {
        self.prev_history = std::mem::take(&mut self.history);
        self.clear_round();
        self.add_soda();
    }
}

/// Jittered position of a molecule at the given time.
fn molecule_pos(base: Vec3, phase: f32, time: f64) -> Vec3 {
    let phase = phase as f64;
    Vec3::new(
        base.x + 0.08 * (time * 1.3 + phase).sin() as f32,
        base.y + 0.05 * (time * 1.1 + phase * 1.7).sin() as f32,
        base.z + 0.08 * (time * 1.2 + phase * 0.7).cos() as f32,
    )
}

impl Simulation for CartSim {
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
        self.prev_history.clear();
        self.clear_round();
    }

    fn step(&mut self, dt: f64) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        let dt = dt.min(0.05);

        if self.hint_timer > 0.0 {
            self.hint_timer -= dt;
        }
        self.time += dt;

        if self.stage == Stage::Reacting {
            if self.can_react() {
                self.reaction_timer += dt;
            }
            while self.reaction_timer >= REACTION_INTERVAL && self.can_react() {
                self.reaction_timer -= REACTION_INTERVAL;
                self.react_once();
            }
        }

        // CO₂ molecules that reached the mouth leave the bottle now; only the
        // exit event gives the cart its rightward impulse (Newton's third law).
        let now = self.time;
        let mut ejected = 0u32;
        self.co2_in_bottle.retain(|co2| {
            if now >= co2.spawn_time + MOUTH_FLIGHT_SECS {
                ejected += 1;
                false
            } else {
                true
            }
        });
        for _ in 0..ejected {
            if self.stage != Stage::Arrived {
                self.velocity += DELTA_V_PER_CO2;
            }
            self.co2_ejected += 1;
            self.jets.push(JetParticle { spawn_time: now });
        }

        // Frictionless motion: the cart keeps its speed until the barrier.
        let mut arrived_now = false;
        if self.stage != Stage::Arrived {
            self.distance += self.velocity * dt;
            if self.distance >= FINISH_DISTANCE {
                self.distance = FINISH_DISTANCE;
                self.velocity = 0.0;
                self.stage = Stage::Arrived;
                arrived_now = true;
            }
        }

        if self.stage == Stage::Reacting && !self.can_react() && self.co2_in_bottle.is_empty() {
            self.stage = Stage::Coasting;
        }

        self.reaction_links.retain(|l| now < l.start + LINK_SECS);
        self.acid_flash
            .retain(|(_, until)| now < *until + LINK_SECS);
        self.jets.retain(|j| now < j.spawn_time + JET_FLIGHT_SECS);

        if arrived_now {
            self.push_history([now, FINISH_DISTANCE]);
        } else if self.stage != Stage::Waiting && self.stage != Stage::Arrived {
            self.sample_timer += dt;
            if self.sample_timer >= HISTORY_SAMPLE_DT {
                self.sample_timer -= HISTORY_SAMPLE_DT;
                self.push_history([now, self.distance]);
            }
        }
    }

    fn output(&self) -> SimOutput {
        let mut scene = Scene3D::default();
        scene::add_scene(self, &mut scene);
        let chart = Chart {
            title: "气泡动力小车：行驶距离".to_owned(),
            x_label: "时间 (s)".to_owned(),
            y_label: "距离 (m)".to_owned(),
            series: vec![
                Series {
                    name: "本局 (current)".to_owned(),
                    color: COLOR_CURRENT_SERIES,
                    points: self.history.iter().copied().collect(),
                    dashed: false,
                },
                Series {
                    name: "上一局 (previous)".to_owned(),
                    color: COLOR_PREV_SERIES,
                    points: self.prev_history.iter().copied().collect(),
                    dashed: false,
                },
            ],
            reference_lines: vec![ReferenceLine {
                y: FINISH_DISTANCE,
                label: "到达 (finish)".to_owned(),
                color: COLOR_FINISH_LINE,
            }],
            y_range: Some((0.0, 32.0)),
        };
        let readouts = vec![
            Readout {
                label: "阶段 (stage)".to_owned(),
                value: self.stage_readout().to_owned(),
            },
            Readout {
                label: "已生成 CO₂ (CO₂ produced)".to_owned(),
                value: format!("{} / {} 个", self.co2_produced, CO2_CAP),
            },
            Readout {
                label: "车速 (speed)".to_owned(),
                value: format!("{:.1} m/s", self.velocity),
            },
            Readout {
                label: "已行驶距离 (distance)".to_owned(),
                value: format!("{:.1} m", self.distance),
            },
            Readout {
                label: "剩余小苏打 (baking soda left)".to_owned(),
                value: format!("{} 个 NaHCO₃", self.intact_count()),
            },
        ];
        SimOutput {
            scene,
            inset: Some(inset::build_inset(self.time, self.acid_present)),
            chart: Some(chart),
            histogram: None,
            panels: Vec::new(),
            readouts,
        }
    }

    fn actions(&self) -> &[ActionSpec] {
        &ACTIONS
    }

    /// The gas-jet inset is framed tightly around its wide scene and shown a
    /// bit larger than the default inset window (1.5x, not 2x, to avoid
    /// excessive blank margins).
    fn inset_scale(&self) -> f32 {
        1.5
    }

    fn trigger_action(&mut self, id: &str) -> Result<(), SimError> {
        match id {
            ACTION_ADD_SODA => {
                if self.stage == Stage::Waiting && self.soda_molecules.is_empty() {
                    self.add_soda();
                } else {
                    self.start_new_round();
                }
                Ok(())
            }
            ACTION_POUR_ACID => {
                if self.stage == Stage::Waiting {
                    if self.soda_molecules.is_empty() {
                        self.set_hint(HINT_NEED_SODA);
                    } else {
                        self.pour_acid();
                    }
                } else {
                    self.set_hint(HINT_ACID_POURED);
                }
                Ok(())
            }
            _ => Err(SimError::UnknownAction(id.to_owned())),
        }
    }

    fn initial_view(&self) -> Option<CameraPreset> {
        Some(CameraPreset {
            yaw: 0.0,
            pitch: 0.30,
            distance: 46.0,
            target: Vec3::new(0.0, 0.0, 10.5),
        })
    }
}

/// Catalog entry for the CO₂-cart simulation.
pub fn descriptor() -> SimDescriptor {
    SimDescriptor {
        metadata: METADATA,
        factory: || Box::new(CartSim::new()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sci_core::Simulation;

    /// Starts the reaction: baking soda first, then citric acid.
    fn start_reaction(sim: &mut CartSim) {
        sim.trigger_action("add_soda").unwrap();
        sim.trigger_action("pour_acid").unwrap();
    }

    /// Advances the simulation by the given number of seconds at 120 Hz.
    fn run_seconds(sim: &mut CartSim, seconds: f64) {
        for _ in 0..(seconds * 120.0).round() as usize {
            sim.step(1.0 / 120.0);
        }
    }

    /// Advances at 120 Hz until the simulation reaches `stage` (or fails).
    fn run_until(sim: &mut CartSim, stage: Stage, max_seconds: f64) {
        let mut steps = 0usize;
        while sim.stage != stage && steps < (max_seconds * 120.0).round() as usize {
            sim.step(1.0 / 120.0);
            steps += 1;
        }
        assert_eq!(
            sim.stage, stage,
            "did not reach {:?} within {} s",
            stage, max_seconds
        );
    }

    /// Value of the readout whose label contains the given text.
    fn readout(sim: &CartSim, part: &str) -> String {
        sim.output()
            .readouts
            .iter()
            .find(|r| r.label.contains(part))
            .map(|r| r.value.clone())
            .unwrap_or_default()
    }

    #[test]
    fn impulse_is_applied_only_when_co2_exits_the_mouth() {
        let mut sim = CartSim::new();
        start_reaction(&mut sim);
        sim.step(0.04);
        assert_eq!(sim.co2_produced, 0, "reaction interval has not elapsed yet");
        sim.step(0.04);
        assert_eq!(sim.co2_produced, 1, "first CO₂ is born at 0.08 s");
        assert_eq!(sim.co2_in_bottle.len(), 1);
        assert_eq!(sim.co2_ejected, 0);
        assert_eq!(sim.velocity, 0.0, "no impulse while CO₂ is in the bottle");
        assert!(sim.jets.is_empty());
        assert_eq!(sim.distance, 0.0);

        // Still inside the bottle (mouth flight is 0.35 s): no impulse yet.
        run_seconds(&mut sim, 0.30);
        assert_eq!(sim.co2_ejected, 0);
        assert_eq!(sim.velocity, 0.0);
        assert!(sim.jets.is_empty());

        // After it crosses the mouth the impulse is applied.
        run_seconds(&mut sim, 0.40);
        assert!(sim.co2_ejected >= 1);
        assert!(!sim.jets.is_empty());
        assert!(
            (sim.velocity - sim.co2_ejected as f64 * DELTA_V_PER_CO2).abs() <= 1e-12,
            "velocity {} vs {} x {}",
            sim.velocity,
            sim.co2_ejected,
            DELTA_V_PER_CO2
        );
    }

    #[test]
    fn coasting_keeps_constant_speed_and_stops_at_30m() {
        let mut sim = CartSim::new();
        start_reaction(&mut sim);
        assert_eq!(readout(&sim, "阶段"), "反应推进中 (reacting)");
        run_until(&mut sim, Stage::Coasting, 60.0);
        assert_eq!(readout(&sim, "阶段"), "匀速滑行 (coasting)");
        assert_eq!(sim.co2_ejected, 132);
        let speed = sim.velocity;
        assert!((speed - 132.0 * DELTA_V_PER_CO2).abs() < 1e-9);
        let start_distance = sim.distance;

        // One second of coasting in 0.01 s steps: speed unchanged, distance += v.
        for _ in 0..100 {
            sim.step(0.01);
        }
        assert_eq!(sim.stage, Stage::Coasting);
        assert!((sim.velocity - speed).abs() <= 1e-9);
        assert!((sim.distance - (start_distance + speed)).abs() < 1e-6);

        run_until(&mut sim, Stage::Arrived, 60.0);
        assert_eq!(sim.distance, FINISH_DISTANCE);
        assert_eq!(sim.velocity, 0.0);
        assert_eq!(readout(&sim, "阶段"), "到达终点 (arrived)");
        assert_eq!(readout(&sim, "已行驶距离"), "30.0 m");
        assert_eq!(readout(&sim, "车速"), "0.0 m/s");
        let history_len = sim.history.len();
        let last = *sim.history.back().expect("history");
        assert_eq!(last[1], 30.0);

        // Two more seconds: the cart stays parked and the curve stays frozen.
        for _ in 0..240 {
            sim.step(1.0 / 120.0);
        }
        assert_eq!(sim.stage, Stage::Arrived);
        assert_eq!(sim.distance, 30.0);
        assert_eq!(sim.velocity, 0.0);
        assert_eq!(
            sim.history.len(),
            history_len,
            "the curve freezes on arrival"
        );
        assert_eq!(*sim.history.back().expect("history"), last);
    }

    #[test]
    fn more_scoops_arrive_earlier_and_ghost_curve_keeps_previous() {
        let mut sim = CartSim::new();
        sim.param_set_mut().set(PARAM_SODA, 1.0).unwrap();
        sim.trigger_action("add_soda").unwrap();
        assert!(sim.prev_history.is_empty(), "fresh powder keeps no ghost");
        sim.trigger_action("pour_acid").unwrap();

        run_until(&mut sim, Stage::Coasting, 60.0);
        let v1 = sim.velocity;
        assert!((v1 - 66.0 * DELTA_V_PER_CO2).abs() < 1e-9);
        run_until(&mut sim, Stage::Arrived, 60.0);
        let t1 = sim.time;
        assert!(
            (24.0..=27.0).contains(&t1),
            "1 scoop arrives around 25 s, got {t1}"
        );
        let history_1: VecDeque<[f64; 2]> = sim.history.clone();

        // Same chart, new round with 2 scoops: previous samples become the ghost.
        sim.param_set_mut().set(PARAM_SODA, 2.0).unwrap();
        sim.trigger_action("add_soda").unwrap();
        assert_eq!(sim.prev_history, history_1);
        assert!(!sim.prev_history.is_empty());
        assert!(sim.history.is_empty());
        assert_eq!(sim.time, 0.0);
        assert_eq!(sim.velocity, 0.0);
        assert_eq!(sim.distance, 0.0);
        assert_eq!(sim.stage, Stage::Waiting);
        assert_eq!(sim.soda_molecules.len(), 132);
        assert!(sim.soda_molecules.iter().all(|m| m.intact));
        assert!(sim.acid_molecules.is_empty());
        assert!(!sim.acid_present);
        let chart = sim.output().chart.expect("chart");
        assert_eq!(
            chart.series[1].points,
            history_1.iter().copied().collect::<Vec<_>>()
        );
        assert!(chart.series[0].points.is_empty());

        sim.trigger_action("pour_acid").unwrap();
        assert_eq!(sim.stage, Stage::Reacting);
        run_seconds(&mut sim, 0.2);
        let chart = sim.output().chart.expect("chart");
        assert!(!chart.series[0].points.is_empty());
        assert!(chart.series[0].points[0][0] >= 0.0 && chart.series[0].points[0][0] <= 0.25);
        assert_eq!(chart.series[1].points.len(), history_1.len());

        run_until(&mut sim, Stage::Coasting, 60.0);
        let v2 = sim.velocity;
        assert!((v2 - 2.0 * v1).abs() < 1e-9, "terminal speed doubles");
        run_until(&mut sim, Stage::Arrived, 60.0);
        let t2 = sim.time;
        assert!(
            (16.0..=18.0).contains(&t2),
            "2 scoops arrive around 17 s, got {t2}"
        );
        assert!(t2 < t1 - 3.0, "2 scoops must arrive well before 1 scoop");
        let history_2: VecDeque<[f64; 2]> = sim.history.clone();

        // 3 scoops: even earlier than 2 scoops; the ghost is now the 2-scoop round.
        sim.param_set_mut().set(PARAM_SODA, 3.0).unwrap();
        sim.trigger_action("add_soda").unwrap();
        assert_eq!(sim.prev_history, history_2);
        assert!(sim.history.is_empty());
        sim.trigger_action("pour_acid").unwrap();
        run_until(&mut sim, Stage::Arrived, 60.0);
        let t3 = sim.time;
        assert!(
            (15.0..=16.5).contains(&t3),
            "3 scoops arrive around 15.5 s, got {t3}"
        );
        assert!(
            t3 < t2 - 0.3,
            "3 scoops arrive earlier than 2 scoops: {t3} vs {t2}"
        );
        assert_eq!(sim.co2_produced, 198, "3 scoops use all 198 acidic H+");
    }

    #[test]
    fn readouts_and_chart_match_the_spec() {
        let mut sim = CartSim::new();
        let out = sim.output();
        assert_eq!(
            out.scene.spheres.len(),
            34,
            "waiting scene holds the 4 legend swatches and the 30 molecule-card atoms"
        );
        assert!(!out.scene.lines.is_empty());
        assert!(!out.scene.polygons.is_empty());
        assert!(!out.scene.labels.is_empty());
        let inset = out.inset.as_ref().expect("gas-jet close-up inset");
        assert_eq!(inset.title, "喷气反冲特写 (action–reaction close-up)");
        assert_eq!(out.readouts.len(), 5);
        let labels: Vec<&str> = out.readouts.iter().map(|r| r.label.as_str()).collect();
        assert_eq!(
            labels,
            vec![
                "阶段 (stage)",
                "已生成 CO₂ (CO₂ produced)",
                "车速 (speed)",
                "已行驶距离 (distance)",
                "剩余小苏打 (baking soda left)",
            ]
        );
        let values: Vec<&str> = out.readouts.iter().map(|r| r.value.as_str()).collect();
        assert_eq!(
            values,
            vec![
                "待加料 (waiting)",
                "0 / 198 个",
                "0.0 m/s",
                "0.0 m",
                "0 个 NaHCO₃",
            ]
        );
        let chart = out.chart.expect("chart");
        assert_eq!(chart.title, "气泡动力小车：行驶距离");
        assert_eq!(chart.x_label, "时间 (s)");
        assert_eq!(chart.y_label, "距离 (m)");
        assert_eq!(chart.y_range, Some((0.0, 32.0)));
        assert_eq!(chart.series.len(), 2);
        assert_eq!(chart.series[0].name, "本局 (current)");
        assert_eq!(chart.series[0].color, Rgba::rgb(56, 189, 248));
        assert!(chart.series[0].points.is_empty());
        assert_eq!(chart.series[1].name, "上一局 (previous)");
        assert_eq!(chart.series[1].color, Rgba::with_alpha(148, 163, 184, 160));
        assert!(chart.series[1].points.is_empty());
        assert_eq!(chart.reference_lines.len(), 1);
        assert_eq!(chart.reference_lines[0].y, 30.0);
        assert_eq!(chart.reference_lines[0].label, "到达 (finish)");
        assert_eq!(chart.reference_lines[0].color, Rgba::rgb(148, 163, 184));

        start_reaction(&mut sim);
        assert_eq!(
            readout(&sim, "剩余小苏打"),
            format!("{} 个 NaHCO₃", 2 * SODA_PER_SCOOP)
        );
        run_seconds(&mut sim, 1.0);
        let out = sim.output();
        assert_eq!(out.readouts[3].value, format!("{:.1} m", sim.distance));
        assert_eq!(out.readouts[2].value, format!("{:.1} m/s", sim.velocity));
        assert_eq!(
            out.readouts[1].value,
            format!("{} / 198 个", sim.co2_produced)
        );
        assert_eq!(
            out.readouts[4].value,
            format!("{} 个 NaHCO₃", sim.intact_count())
        );
        let chart = out.chart.expect("chart");
        assert!(!chart.series[0].points.is_empty());
        assert!(
            chart.series[0]
                .points
                .iter()
                .all(|p| p[0] >= 0.0 && (0.0..=32.0).contains(&p[1]))
        );
    }

    #[test]
    fn actions_follow_the_balloon_rules() {
        let mut sim = CartSim::new();
        assert_eq!(sim.actions().len(), 2);
        assert_eq!(sim.actions()[0].id, "add_soda");
        assert_eq!(sim.actions()[1].id, "pour_acid");

        // Pouring acid before adding soda only shows a hint.
        sim.trigger_action("pour_acid").unwrap();
        assert_eq!(sim.stage, Stage::Waiting);
        assert!(sim.acid_molecules.is_empty());
        assert!(!sim.acid_present);
        assert_eq!(readout(&sim, "阶段"), "先加小苏打 (add baking soda first)");

        sim.trigger_action("add_soda").unwrap();
        assert_eq!(sim.soda_molecules.len(), 2 * SODA_PER_SCOOP as usize);
        assert!(sim.soda_molecules.iter().all(|m| m.intact));
        assert!(!sim.acid_present);
        assert_eq!(sim.stage, Stage::Waiting);

        sim.trigger_action("pour_acid").unwrap();
        assert_eq!(sim.stage, Stage::Reacting);
        assert!(sim.acid_present);
        assert_eq!(sim.acid_molecules.len(), ACID_MOLECULES);
        assert_eq!(
            sim.acid_molecules
                .iter()
                .map(|a| a.protons_left as usize)
                .sum::<usize>(),
            ACID_MOLECULES * ACID_PROTONS as usize
        );

        // Re-pouring only shows the already-poured hint.
        sim.trigger_action("pour_acid").unwrap();
        assert_eq!(sim.acid_molecules.len(), ACID_MOLECULES);
        assert_eq!(
            readout(&sim, "阶段"),
            "柠檬酸溶液已经倒过了 (already poured)"
        );

        // The hint expires and the stage label shows again.
        run_seconds(&mut sim, 1.6);
        assert_eq!(sim.stage, Stage::Reacting);
        assert_eq!(readout(&sim, "阶段"), "反应推进中 (reacting)");

        assert!(matches!(
            sim.trigger_action("launch"),
            Err(SimError::UnknownAction(_))
        ));
    }

    #[test]
    fn reset_clears_everything_including_ghost() {
        let mut sim = CartSim::new();
        sim.param_set_mut().set(PARAM_SODA, 1.0).unwrap();
        start_reaction(&mut sim);
        run_until(&mut sim, Stage::Arrived, 60.0);
        sim.param_set_mut().set(PARAM_SODA, 2.0).unwrap();
        sim.trigger_action("add_soda").unwrap();
        sim.trigger_action("pour_acid").unwrap();
        run_seconds(&mut sim, 2.0);
        assert!(!sim.prev_history.is_empty());
        assert!(!sim.history.is_empty());
        assert!(sim.distance > 0.0);
        assert!(sim.velocity > 0.0);

        sim.reset(7);
        assert_eq!(sim.stage, Stage::Waiting);
        assert_eq!(sim.time, 0.0);
        assert_eq!(sim.distance, 0.0);
        assert_eq!(sim.velocity, 0.0);
        assert_eq!(sim.sample_timer, 0.0);
        assert_eq!(sim.reaction_timer, 0.0);
        assert_eq!(sim.reactions_done, 0);
        assert_eq!(sim.co2_produced, 0);
        assert_eq!(sim.co2_ejected, 0);
        assert_eq!(sim.hint_timer, 0.0);
        assert_eq!(sim.hint_text, "");
        assert!(sim.history.is_empty());
        assert!(sim.prev_history.is_empty());
        assert!(sim.soda_molecules.is_empty());
        assert!(sim.acid_molecules.is_empty());
        assert!(sim.na_ions.is_empty());
        assert!(sim.water.is_empty());
        assert!(!sim.acid_present);
        assert!(sim.co2_in_bottle.is_empty());
        assert!(sim.jets.is_empty());
        assert!(sim.reaction_links.is_empty());
        assert!(sim.acid_flash.is_empty());
        let out = sim.output();
        assert_eq!(out.readouts[0].value, "待加料 (waiting)");
        let chart = out.chart.expect("chart");
        assert!(chart.series[0].points.is_empty());
        assert!(chart.series[1].points.is_empty());
    }

    #[test]
    fn non_finite_dt_is_ignored() {
        let mut sim = CartSim::new();
        start_reaction(&mut sim);
        sim.step(f64::NAN);
        sim.step(f64::INFINITY);
        sim.step(f64::NEG_INFINITY);
        sim.step(0.0);
        sim.step(-1.0);
        assert_eq!(sim.time, 0.0);
        assert_eq!(sim.reaction_timer, 0.0);
        assert_eq!(sim.reactions_done, 0);
        assert_eq!(sim.distance, 0.0);
        assert_eq!(sim.velocity, 0.0);
        sim.step(1e9);
        assert!((sim.time - 0.05).abs() < 1e-9, "dt is clamped to 0.05 s");
    }

    #[test]
    fn metadata_and_initial_view_match_the_spec() {
        let sim = CartSim::new();
        let meta = sim.metadata();
        assert_eq!(meta, METADATA);
        assert_eq!(meta.id, "co2_cart");
        assert_eq!(meta.title, "气泡动力小车 (CO₂ Cart)");
        assert_eq!(meta.subject, Subject::Chemistry);
        assert_eq!(meta.branch, "化学反应 (Chemical Reactions)");
        assert!(meta.note.contains("牛顿第三定律"));
        assert!(meta.note.contains("牛顿第一定律"));
        assert!(meta.note.contains("教学简化"));
        let preset = sim.initial_view().expect("preset");
        assert_eq!(
            preset,
            CameraPreset {
                yaw: 0.0,
                pitch: 0.30,
                distance: 46.0,
                target: Vec3::new(0.0, 0.0, 10.5),
            }
        );
        let descriptor = descriptor();
        assert_eq!(descriptor.metadata.id, "co2_cart");
        assert_eq!((descriptor.factory)().metadata(), METADATA);
    }

    #[test]
    fn cart_inset_window_is_larger_and_tightly_framed() {
        let sim = CartSim::new();
        assert_eq!(sim.inset_scale(), 1.5, "co2_cart inset should be 1.5x");
    }
}
