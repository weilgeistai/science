//! Baking-soda + citric-acid balloon, molecular edition.
//!
//! The bottle is not filled with powder and bubbles: it is filled with
//! molecules. 66 citric-acid molecules (C₆H₈O₇, three acidic hydrogens each)
//! hand their acidic H+ over to the baking-soda molecules (NaHCO₃): the carbon
//! and two oxygens of one baking-soda molecule rearrange in place into a
//! linear CO₂ molecule, which rises out of the bottle mouth and drifts into
//! the balloon. Every CO₂ molecule that arrives makes the balloon grow a
//! little, so the gas curve and the balloon curve lag behind each other.
//! Inside the balloon the CO₂ molecules stay and keep drifting around their
//! own slot, so the child can see the gas that filled the balloon.

use std::collections::VecDeque;

use sci_core::{
    ActionSpec, CameraPreset, Chart, InsetScene, Label, Line, ParamSet, ParamSpec, Polygon,
    Readout, ReferenceLine, Rgba, Scene3D, Series, Shadow, SimError, SimMetadata, SimOutput,
    SimRng, Simulation, Sphere, Subject, Vec3,
};

use crate::SimDescriptor;

pub(crate) mod molecules;

use molecules::{
    COLOR_SODIUM, INSET_CAPTION_REACTION, INSET_CAPTION_SODA, INSET_TITLE, RADIUS_NA,
    acid_hydrogen_position, build_inset_scene, push_citric_acid, push_co2, push_equation,
    push_legend_scaled, push_molecule_cards, push_sodium_bicarbonate, push_water,
};

pub(crate) const METADATA: SimMetadata = SimMetadata {
    id: "co2_balloon",
    title: "小苏打与柠檬酸吹气球 (CO₂ Balloon)",
    subject: Subject::Chemistry,
    branch: "化学反应 (Chemical Reactions)",
    tags: &[
        "酸碱反应 (acid-base reaction)",
        "二氧化碳 (CO₂)",
        "限制试剂 (limiting reagent)",
    ],
    summary: "在分子的世界里看酸碱反应 (acid-base reaction)：柠檬酸分子把酸性 H+ 交给小苏打分子，小苏打里的 C 和 2 个 O 重新组合成 CO₂，一个一个飞进气球。",
    hint: "先点「加小苏打 (add baking soda)」把白色小苏打分子撒进瓶底，再点「倒入柠檬酸溶液 (pour citric acid)」倒进柠檬酸分子——分子开始交换 H+，每 0.08 秒生成一个 CO₂ 分子，CO₂ 飞进瓶口的气球，气球就鼓大一点。「小苏打量 (baking soda)」滑块控制加几勺：柠檬酸固定 66 个分子（共 198 个酸性 H+），所以加得越多气球越大；最多生成 198 个 CO₂ 分子，气球就满了。",
    note: "看懂分子：左边图例里 C 碳是灰色、O 氧是蓝色、H 氢是白色、Na 钠是紫色。小苏打分子 NaHCO₃ 有 6 个原子（1 C、3 O、1 H、1 Na），柠檬酸分子 C₆H₈O₇ 有 21 个原子（6 C、7 O、8 H），其中 3 个 H 是酸性的。真实的化学计量是 3 个 NaHCO₃ 加 1 个 C₆H₈O₇ 生成 3 个 CO₂——屏幕上按示意放大：1 勺小苏打 = 66 个 NaHCO₃ 分子，柠檬酸固定 66 个分子（198 个酸性 H+），最多生成 198 个 CO₂ 分子。简化的部分：小苏打反应后 Na+ 留在溶液里漂（每次反应留下一颗紫色 Na+ 离子小球）；柠檬酸失去 3 个酸性 H 后变成柠檬酸根留在溶液里；生成的水分子（蓝 O 白 H 的小 V 形）留在瓶底溶液里漂。右上角小窗是放大的循环特写，示意酸性 H+ 转移和 C 与 2 个 O 变成 CO₂，不逐个对应主画面里的反应。气球随 CO₂ 分子飞抵而鼓大。",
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
/// Time a CO₂ molecule needs to reach the balloon.
const FLIGHT_SECS: f64 = 2.5;
/// Duration of the birth glow of a fresh CO₂ molecule.
const BIRTH_GLOW_SECS: f64 = 0.25;
/// Duration of the reaction link and of the citric-acid flash.
const LINK_SECS: f64 = 0.25;
const HISTORY_SAMPLE_DT: f64 = 0.25;
const HISTORY_MAX_POINTS: usize = 600;

const BOTTLE_HALF_W: f32 = 8.5;
const BOTTLE_BODY_TOP: f32 = 13.5;
const NECK_HALF_W: f32 = 1.6;
const NECK_TOP_Z: f32 = 17.0;
const LIQUID_TOP_Z: f32 = 10.5;
/// Radius of the liquid column inside the bottle.
const LIQUID_RADIUS: f32 = 8.35;
/// Bottom of the liquid column.
const LIQUID_BOTTOM_Z: f32 = 0.2;
/// Number of segments of a horizontal ring.
const RING_SEGMENTS: usize = 32;
/// Number of side walls of the liquid column.
const LIQUID_SIDES: usize = 12;
/// Stroke width of the glass rings.
const GLASS_RING_WIDTH: f32 = 0.22;
/// Stroke width of the glass body and shoulder lines.
const GLASS_WALL_WIDTH: f32 = 0.18;
/// Stroke width of the ring at the liquid surface.
const LIQUID_RING_WIDTH: f32 = 0.15;
/// Balloon radius when empty and the extra radius at full inflation.
const BALLOON_RADIUS_MIN: f32 = 1.4;
const BALLOON_RADIUS_GAIN: f32 = 3.4;
/// Vertical gap between the balloon top and its label.
const BALLOON_LABEL_GAP: f32 = 1.0;
/// Largest distance of a drifting slot from the balloon center, in balloon radii.
const BALLOON_SLOT_RADIUS: f32 = 0.72;
/// Display scale of the CO₂ molecules drifting inside the balloon.
const BALLOON_CO2_SCALE: f32 = 0.65;

const COLOR_LIQUID: Rgba = Rgba::with_alpha(250, 240, 200, 130);
/// Color of the translucent side walls of the liquid column.
const COLOR_LIQUID_SIDE: Rgba = Rgba::with_alpha(250, 240, 200, 36);
const COLOR_SPOON: Rgba = Rgba::rgb(203, 213, 225);
const COLOR_GLASS: Rgba = Rgba::rgb(148, 197, 231);
/// Translucent glass side-wall tint (unlit polygon channel).
const COLOR_GLASS_WALL: Rgba = Rgba::with_alpha(148, 197, 231, 22);
/// Translucent shoulder collar tint.
const COLOR_GLASS_SHOULDER: Rgba = Rgba::with_alpha(148, 197, 231, 16);
/// Translucent glass bottom-disc tint.
const COLOR_GLASS_BOTTOM: Rgba = Rgba::with_alpha(148, 197, 231, 38);
/// Number of quads forming the translucent bottle wall.
const GLASS_SIDES: usize = 16;
/// Number of corners of the translucent bottle bottom disc.
const GLASS_BOTTOM_SEGMENTS: usize = 20;
/// Contact-shadow opacity under the bottle.
const SHADOW_ALPHA: u8 = 90;
const COLOR_BALLOON_FILL: Rgba = Rgba::with_alpha(252, 165, 165, 200);
const COLOR_LABEL: Rgba = Rgba::rgb(241, 245, 249);
/// Color of the powder waiting in the spoon.
const COLOR_POWDER: Rgba = Rgba::rgb(235, 232, 225);
/// Color of the proton-transfer link.
const COLOR_LINK: Rgba = Rgba::rgb(253, 224, 71);
const COLOR_CO2_SERIES: Rgba = Rgba::rgb(96, 165, 250);
const COLOR_BALLOON_SERIES: Rgba = Rgba::rgb(252, 165, 165);

const ACTION_ADD_SODA: &str = "add_soda";
const ACTION_POUR_ACID: &str = "pour_acid";
const HINT_NEED_SODA: &str = "先加小苏打 (add baking soda first)";
const HINT_HAS_SODA: &str = "瓶里已经加过小苏打了 (already added)";
const HINT_ACID_POURED: &str = "柠檬酸溶液已经倒过了 (already poured)";

const ACTIONS: [ActionSpec; 2] = [
    ActionSpec {
        id: ACTION_ADD_SODA,
        label: "加小苏打 (add baking soda)",
        description: "把白色小苏打粉末加进空瓶（用「小苏打量」滑块控制勺数）",
    },
    ActionSpec {
        id: ACTION_POUR_ACID,
        label: "倒入柠檬酸溶液 (pour citric acid)",
        description: "倒入柠檬酸溶液 (citric acid)：和小苏打一接触就开始冒泡产气",
    },
];

/// Reaction progress: empty bottle -> powder added -> reacting -> done.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Stage {
    /// Empty bottle, nothing added yet.
    Empty,
    /// Baking soda sits at the bottom, acid not poured yet.
    PowderAdded,
    /// Acid poured, CO₂ being produced.
    Reacting,
    /// One reagent exhausted, the reaction stopped.
    Done,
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

/// A Na+ ion left behind by a consumed baking-soda molecule: it stays in the
/// solution and keeps drifting around where the molecule was converted.
#[derive(Debug, Clone, Copy)]
struct SodiumIon {
    /// Where the baking-soda molecule was when it reacted.
    pos: Vec3,
    /// Drift phase of the ion.
    phase: f32,
}

/// An H₂O molecule left behind by a consumed baking-soda molecule: it stays
/// in the solution and keeps drifting around where the CO₂ was born.
#[derive(Debug, Clone, Copy)]
struct WaterMolecule {
    /// Where the baking-soda molecule was when it reacted.
    pos: Vec3,
    /// Drift phase of the molecule.
    phase: f32,
}

/// A CO₂ molecule on its way from the bottle to the balloon.
#[derive(Debug, Clone, Copy)]
struct Co2Flight {
    /// Where the molecule was created.
    start_pos: Vec3,
    /// When the molecule was created.
    spawn_time: f64,
    /// The drifting slot the molecule will occupy inside the balloon.
    slot: Vec3,
    /// Jitter phase of the drift inside the balloon.
    phase: f32,
}

/// A CO₂ molecule that has arrived and drifts inside the balloon.
#[derive(Debug, Clone, Copy)]
struct BalloonCo2 {
    /// The slot inside the unit ball the molecule drifts around.
    slot: Vec3,
    /// Jitter phase of the drift.
    phase: f32,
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

pub struct BalloonReactionSim {
    params: ParamSet,
    rng: SimRng,
    time: f64,
    sample_timer: f64,
    stage: Stage,
    hint_timer: f64,
    hint_text: &'static str,
    history: VecDeque<[f64; 3]>,
    soda_molecules: Vec<Bicarbonate>,
    acid_molecules: Vec<CitricAcid>,
    na_ions: Vec<SodiumIon>,
    water: Vec<WaterMolecule>,
    acid_present: bool,
    reaction_timer: f64,
    reactions_done: u32,
    co2_produced: u32,
    co2_delivered: u32,
    co2_flights: Vec<Co2Flight>,
    balloon_co2: Vec<BalloonCo2>,
    reaction_links: Vec<ReactionLink>,
    acid_flash: Vec<(usize, f64)>,
}

impl Default for BalloonReactionSim {
    fn default() -> Self {
        Self::new()
    }
}

impl BalloonReactionSim {
    /// Creates the simulation (call `reset` to seed the layout randomness).
    pub fn new() -> Self {
        let params = ParamSet::new(vec![ParamSpec {
            id: PARAM_SODA,
            label: "小苏打量 (baking soda)",
            description:
                "加入瓶中的小苏打勺数：柠檬酸固定时，小苏打是限制试剂 (limiting reagent)——加得越多气球越大",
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
            stage: Stage::Empty,
            hint_timer: 0.0,
            hint_text: "",
            history: VecDeque::new(),
            soda_molecules: Vec::new(),
            acid_molecules: Vec::new(),
            na_ions: Vec::new(),
            water: Vec::new(),
            acid_present: false,
            reaction_timer: 0.0,
            reactions_done: 0,
            co2_produced: 0,
            co2_delivered: 0,
            co2_flights: Vec::new(),
            balloon_co2: Vec::new(),
            reaction_links: Vec::new(),
            acid_flash: Vec::new(),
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

    /// Fraction of the balloon that is filled (1.0 when the balloon is full).
    fn balloon_fraction(&self) -> f64 {
        (self.co2_delivered as f64 / CO2_CAP as f64).min(1.0)
    }

    /// Radius and center height of the balloon sphere.
    fn balloon_geometry(&self) -> (f32, f32) {
        let radius = BALLOON_RADIUS_MIN + BALLOON_RADIUS_GAIN * self.balloon_fraction() as f32;
        (radius, NECK_TOP_Z + radius)
    }

    /// A random drifting slot inside the unit ball of the balloon.
    ///
    /// The slot is drawn uniformly from the ball (`r = u^{1/3}`) so the CO₂
    /// molecules fill the balloon evenly instead of clustering in the middle.
    fn random_slot(&mut self) -> (Vec3, f32) {
        let u = self.rng.unit_f32();
        let theta = self.rng.unit_f32() * std::f32::consts::TAU;
        let cos_phi = -1.0 + 2.0 * self.rng.unit_f32();
        let r = u.cbrt() * BALLOON_SLOT_RADIUS;
        let sin_phi = (1.0 - cos_phi * cos_phi).max(0.0).sqrt();
        let slot = Vec3::new(
            r * sin_phi * theta.cos(),
            r * sin_phi * theta.sin(),
            r * cos_phi,
        );
        let phase = self.rng.unit_f32() * std::f32::consts::TAU;
        (slot, phase)
    }

    fn stage_label(&self) -> &'static str {
        match self.stage {
            Stage::Empty => "空瓶 (empty)",
            Stage::PowderAdded => "已加小苏打 (powder added)",
            Stage::Reacting => "反应中 (reacting)",
            Stage::Done => "反应结束 (done)",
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
        self.hint_timer = 1.5;
        self.hint_text = text;
    }

    /// Number of baking-soda molecules that still carry their acidic hydrogen.
    fn intact_count(&self) -> usize {
        self.soda_molecules.iter().filter(|m| m.intact).count()
    }

    /// Number of acidic hydrogens left on all citric-acid molecules.
    fn protons_left_sum(&self) -> usize {
        self.acid_molecules
            .iter()
            .map(|a| a.protons_left as usize)
            .sum()
    }

    fn record_history(&mut self) {
        // The gas curve and the balloon curve are two different quantities: the
        // CO₂ molecules have to fly to the balloon before the balloon grows.
        let produced = self.co2_produced as f64 / CO2_CAP as f64 * 100.0;
        let delivered = self.co2_delivered as f64 / CO2_CAP as f64 * 100.0;
        self.history.push_back([self.time, produced, delivered]);
        while self.history.len() > HISTORY_MAX_POINTS {
            self.history.pop_front();
        }
    }

    /// Fills the bottle with baking-soda molecules (one scoop = 66 molecules).
    fn add_soda(&mut self) {
        let count = self.scoops() * SODA_PER_SCOOP as usize;
        self.soda_molecules.clear();
        for _ in 0..count {
            let theta = self.rng.unit_f32() * std::f32::consts::TAU;
            let radius = self.rng.unit_f32().sqrt() * (BOTTLE_HALF_W - 1.3);
            let pos = Vec3::new(
                radius * theta.cos(),
                radius * theta.sin(),
                0.55 + self.rng.unit_f32() * 1.95,
            );
            let phase = self.rng.unit_f32() * std::f32::consts::TAU;
            self.soda_molecules.push(Bicarbonate {
                pos,
                phase,
                intact: true,
            });
        }
        self.stage = Stage::PowderAdded;
    }

    /// Fills the bottle with citric-acid molecules (always 66 molecules).
    fn pour_acid(&mut self) {
        self.acid_molecules.clear();
        for _ in 0..ACID_MOLECULES {
            let theta = self.rng.unit_f32() * std::f32::consts::TAU;
            let radius = self.rng.unit_f32().sqrt() * (BOTTLE_HALF_W - 2.5);
            let pos = Vec3::new(
                radius * theta.cos(),
                radius * theta.sin(),
                3.0 + self.rng.unit_f32() * 6.2,
            );
            let phase = self.rng.unit_f32() * std::f32::consts::TAU;
            self.acid_molecules.push(CitricAcid {
                pos,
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
        let (drift_slot, drift_phase) = self.random_slot();
        self.co2_flights.push(Co2Flight {
            start_pos,
            spawn_time: self.time,
            slot: drift_slot,
            phase: drift_phase,
        });
        // The sodium of the consumed molecule stays behind as a Na+ ion that
        // drifts around the spot where the CO₂ was born.
        let ion_phase = self.rng.unit_f32() * std::f32::consts::TAU;
        self.na_ions.push(SodiumIon {
            pos: start_pos,
            phase: ion_phase,
        });
        // The water of this reaction — the soda's third oxygen plus the
        // transferred acidic hydrogen — stays in the solution at the same
        // spot where the CO₂ was born.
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

    /// Renders the reaction scene: bottle, acid liquid, molecules, the CO₂
    /// molecules on their way, the balloon on the neck and the waiting spoon.
    fn add_scene(&self, scene: &mut Scene3D) {
        // Bottle: a 3D glass vessel. Three horizontal rings (bottom, shoulder
        // joint, mouth) describe the circular cross sections, eight vertical
        // lines the body and eight slanted lines the shoulder.
        push_ring(scene, 0.0, BOTTLE_HALF_W, COLOR_GLASS, GLASS_RING_WIDTH);
        push_ring(
            scene,
            BOTTLE_BODY_TOP,
            BOTTLE_HALF_W,
            COLOR_GLASS,
            GLASS_RING_WIDTH,
        );
        push_ring(
            scene,
            NECK_TOP_Z,
            NECK_HALF_W,
            COLOR_GLASS,
            GLASS_RING_WIDTH,
        );
        for i in 0..8 {
            let angle = i as f32 / 8.0 * std::f32::consts::TAU;
            let (sin, cos) = angle.sin_cos();
            let body = Vec3::new(BOTTLE_HALF_W * cos, BOTTLE_HALF_W * sin, 0.0);
            let shoulder = Vec3::new(BOTTLE_HALF_W * cos, BOTTLE_HALF_W * sin, BOTTLE_BODY_TOP);
            let mouth = Vec3::new(NECK_HALF_W * cos, NECK_HALF_W * sin, NECK_TOP_Z);
            scene.lines.push(Line {
                from: body,
                to: shoulder,
                color: COLOR_GLASS,
                width: GLASS_WALL_WIDTH,
                dashed: false,
            });
            scene.lines.push(Line {
                from: shoulder,
                to: mouth,
                color: COLOR_GLASS,
                width: GLASS_WALL_WIDTH,
                dashed: false,
            });
        }
        // Translucent glass body wall, shoulder collar and bottom disc (unlit
        // polygon channel) so the bottle reads as glass, not a wireframe cage.
        let identity = |point: Vec3| point;
        let body = crate::glass::GlassCylinder {
            center_x: 0.0,
            center_y: 0.0,
            radius: BOTTLE_HALF_W,
            z_bottom: 0.0,
            z_top: BOTTLE_BODY_TOP,
            sides: GLASS_SIDES,
        };
        crate::glass::push_glass_wall(scene, &identity, &body, COLOR_GLASS_WALL);
        let shoulder = crate::glass::GlassFrustum {
            center_x: 0.0,
            center_y: 0.0,
            r_bottom: BOTTLE_HALF_W,
            z_bottom: BOTTLE_BODY_TOP,
            r_top: NECK_HALF_W,
            z_top: NECK_TOP_Z,
            sides: GLASS_SIDES,
        };
        crate::glass::push_glass_frustum(scene, &identity, &shoulder, COLOR_GLASS_SHOULDER);
        crate::glass::push_glass_bottom(
            scene,
            &identity,
            &body,
            GLASS_BOTTOM_SEGMENTS,
            COLOR_GLASS_BOTTOM,
        );
        scene.shadows.push(Shadow {
            center: Vec3::new(0.0, 0.0, 0.0),
            radius_x: BOTTLE_HALF_W * 1.02,
            radius_y: BOTTLE_HALF_W * 1.02,
            alpha: SHADOW_ALPHA,
        });

        // The acid solution once poured: a 3D column of liquid with a round
        // surface and twelve translucent side walls.
        if self.acid_present {
            let mut surface = Vec::with_capacity(RING_SEGMENTS);
            for i in 0..RING_SEGMENTS {
                let angle = i as f32 / RING_SEGMENTS as f32 * std::f32::consts::TAU;
                surface.push(Vec3::new(
                    LIQUID_RADIUS * angle.cos(),
                    LIQUID_RADIUS * angle.sin(),
                    LIQUID_TOP_Z,
                ));
            }
            scene.polygons.push(Polygon {
                corners: surface,
                color: COLOR_LIQUID,
            });
            push_ring(
                scene,
                LIQUID_TOP_Z,
                LIQUID_RADIUS,
                COLOR_GLASS,
                LIQUID_RING_WIDTH,
            );
            for i in 0..LIQUID_SIDES {
                let a0 = i as f32 / LIQUID_SIDES as f32 * std::f32::consts::TAU;
                let a1 = (i + 1) as f32 / LIQUID_SIDES as f32 * std::f32::consts::TAU;
                scene.polygons.push(Polygon {
                    corners: vec![
                        Vec3::new(
                            LIQUID_RADIUS * a0.cos(),
                            LIQUID_RADIUS * a0.sin(),
                            LIQUID_BOTTOM_Z,
                        ),
                        Vec3::new(
                            LIQUID_RADIUS * a1.cos(),
                            LIQUID_RADIUS * a1.sin(),
                            LIQUID_BOTTOM_Z,
                        ),
                        Vec3::new(
                            LIQUID_RADIUS * a1.cos(),
                            LIQUID_RADIUS * a1.sin(),
                            LIQUID_TOP_Z,
                        ),
                        Vec3::new(
                            LIQUID_RADIUS * a0.cos(),
                            LIQUID_RADIUS * a0.sin(),
                            LIQUID_TOP_Z,
                        ),
                    ],
                    color: COLOR_LIQUID_SIDE,
                });
            }
        }

        // Molecules: only intact baking soda is drawn, citric acid loses the
        // acidic hydrogens it has handed over.
        for molecule in self.soda_molecules.iter().filter(|m| m.intact) {
            push_sodium_bicarbonate(
                scene,
                molecule_pos(molecule.pos, molecule.phase, self.time),
                1.0,
            );
        }
        for (index, acid) in self.acid_molecules.iter().enumerate() {
            let flashing = self
                .acid_flash
                .iter()
                .any(|(other, until)| *other == index && self.time < *until + LINK_SECS);
            let scale = if flashing { 1.15 } else { 1.0 };
            push_citric_acid(
                scene,
                molecule_pos(acid.pos, acid.phase, self.time),
                acid.protons_left,
                scale,
            );
        }

        // The Na+ ions left behind stay in the solution and keep drifting;
        // no bond lines: they are free ions.
        for ion in &self.na_ions {
            scene.spheres.push(Sphere {
                center: sodium_ion_position(ion, self.time),
                radius: RADIUS_NA,
                color: COLOR_SODIUM,
            });
        }

        // The water molecules left behind stay in the solution and keep
        // drifting as little V-shaped H₂O molecules.
        for molecule in &self.water {
            push_water(scene, water_position(molecule, self.time), 1.0);
        }

        // The CO₂ molecules that are on their way to the balloon.
        let (radius, center_z) = self.balloon_geometry();
        for flight in &self.co2_flights {
            let elapsed = self.time - flight.spawn_time;
            let scale = if elapsed < BIRTH_GLOW_SECS {
                (1.0 + 0.35 * (1.0 - elapsed / BIRTH_GLOW_SECS).max(0.0)) as f32
            } else {
                1.0
            };
            let pos = flight_position(flight, self.time, center_z, radius);
            push_co2(scene, pos, scale);
        }

        // The proton transfer that just happened.
        for link in &self.reaction_links {
            scene.lines.push(Line {
                from: link.from,
                to: link.to,
                color: COLOR_LINK,
                width: 0.12,
                dashed: true,
            });
        }

        // Balloon on the neck: a real 3D sphere that grows with the CO₂ that
        // arrived and whose bottom rests on the bottle mouth.
        scene.spheres.push(Sphere {
            center: Vec3::new(0.0, 0.0, center_z),
            radius,
            color: COLOR_BALLOON_FILL,
        });
        // The CO₂ molecules that arrived drift slowly inside the balloon.
        for molecule in &self.balloon_co2 {
            push_co2(
                scene,
                balloon_co2_position(molecule, self.time, center_z, radius),
                BALLOON_CO2_SCALE,
            );
        }
        scene.labels.push(Label {
            at: Vec3::new(0.0, 0.0, center_z + radius + BALLOON_LABEL_GAP),
            text: "气球 (balloon)",
            color: COLOR_LABEL,
            size: 13.0,
        });

        // Static labels for the molecules in the bottle.
        if self.intact_count() > 0 {
            scene.labels.push(Label {
                at: Vec3::new(-11.0, 0.0, 2.0),
                text: "小苏打 NaHCO₃ (baking soda)",
                color: COLOR_LABEL,
                size: 12.0,
            });
        }
        if self.acid_present {
            scene.labels.push(Label {
                at: Vec3::new(11.0, 0.0, 8.5),
                text: "柠檬酸 C₆H₈O₇ (citric acid)",
                color: COLOR_LABEL,
                size: 12.0,
            });
        }
        if self.co2_produced > 0 {
            scene.labels.push(Label {
                at: Vec3::new(3.0, 0.0, 15.0),
                text: "CO₂ (carbon dioxide)",
                color: COLOR_LABEL,
                size: 12.0,
            });
        }

        // The waiting spoon with a scoop of soda, only before adding.
        if self.stage == Stage::Empty {
            scene.lines.push(Line {
                from: Vec3::new(10.2, 0.0, 8.2),
                to: Vec3::new(10.2, 0.0, 10.4),
                color: COLOR_SPOON,
                width: 0.3,
                dashed: false,
            });
            let mut bowl = Vec::with_capacity(8);
            for k in 0..8 {
                let angle = k as f32 / 8.0 * std::f32::consts::TAU;
                bowl.push(Vec3::new(
                    10.2 + angle.cos() * 0.8,
                    0.0,
                    8.2 + angle.sin() * 0.8,
                ));
            }
            scene.polygons.push(Polygon {
                corners: bowl,
                color: COLOR_SPOON,
            });
            scene.spheres.push(Sphere {
                center: Vec3::new(10.2, 0.0, 8.45),
                radius: 0.5,
                color: COLOR_POWDER,
            });
        }

        // The atom color legend is always visible, and so are the three
        // molecule reference cards on the right (citric acid with the 3
        // acidic hydrogens in gold, baking soda, CO₂).
        push_legend_scaled(scene, 0.52, 15.0);
        push_equation(scene);
        push_molecule_cards(scene);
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

/// Position of a Na+ ion drifting in the solution around its birth spot.
fn sodium_ion_position(ion: &SodiumIon, time: f64) -> Vec3 {
    let t = time as f32;
    let phase = ion.phase;
    ion.pos
        + Vec3::new(
            0.25 * (t * 0.8 + phase).sin(),
            0.25 * (t * 0.7 + phase * 1.3).sin(),
            0.2 * (t * 0.9 + phase * 0.7).cos(),
        )
}

/// Position of a water molecule drifting in the solution around its birth spot.
fn water_position(molecule: &WaterMolecule, time: f64) -> Vec3 {
    let t = time as f32;
    let phase = molecule.phase;
    molecule.pos
        + Vec3::new(
            0.2 * (t * 0.9 + phase).sin(),
            0.18 * (t * 0.8 + 1.1 * phase).sin(),
            0.15 * (t * 1.0 + 0.9 * phase).cos(),
        )
}

/// Position of a CO₂ molecule on its way to the balloon.
fn flight_position(flight: &Co2Flight, time: f64, balloon_center_z: f32, radius: f32) -> Vec3 {
    let u = ((time - flight.spawn_time) / FLIGHT_SECS).clamp(0.0, 1.0);
    let mouth = Vec3::new(0.0, 0.0, NECK_TOP_Z + 0.4);
    if u < 0.45 {
        // Rise to the bottle mouth while the molecule drifts to the middle.
        let s = (u / 0.45) as f32;
        let sway = (s * 3.0 * std::f32::consts::PI).sin() * 0.35 * (1.0 - s);
        Vec3::new(
            flight.start_pos.x * (1.0 - s) + sway,
            flight.start_pos.y * (1.0 - s),
            flight.start_pos.z + (mouth.z - flight.start_pos.z) * s,
        )
    } else {
        // Drift into the balloon, towards the slot the molecule will keep
        // drifting around once it has arrived.
        let s = ((u - 0.45) / 0.55) as f32;
        let eased = 1.0 - (1.0 - s).powi(3);
        let target = Vec3::new(0.0, 0.0, balloon_center_z) + flight.slot * radius;
        mouth + (target - mouth) * eased
    }
}

/// Position of a CO₂ molecule that drifts inside the balloon.
fn balloon_co2_position(molecule: &BalloonCo2, time: f64, center_z: f32, radius: f32) -> Vec3 {
    let t = time as f32;
    let phase = molecule.phase;
    let wobble = Vec3::new(
        0.06 * (t * 0.9 + phase).sin(),
        0.06 * (t * 1.1 + phase * 1.3).sin(),
        0.06 * (t * 1.0 + phase * 0.7).cos(),
    );
    Vec3::new(0.0, 0.0, center_z) + molecule.slot * radius + wobble * radius
}

/// Pushes a closed horizontal ring of line segments into the scene.
fn push_ring(scene: &mut Scene3D, z: f32, radius: f32, color: Rgba, width: f32) {
    for i in 0..RING_SEGMENTS {
        let a0 = i as f32 / RING_SEGMENTS as f32 * std::f32::consts::TAU;
        let a1 = (i + 1) as f32 / RING_SEGMENTS as f32 * std::f32::consts::TAU;
        let (s0, c0) = a0.sin_cos();
        let (s1, c1) = a1.sin_cos();
        scene.lines.push(Line {
            from: Vec3::new(radius * c0, radius * s0, z),
            to: Vec3::new(radius * c1, radius * s1, z),
            color,
            width,
            dashed: false,
        });
    }
}

impl Simulation for BalloonReactionSim {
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
        self.time = 0.0;
        self.sample_timer = 0.0;
        self.stage = Stage::Empty;
        self.hint_timer = 0.0;
        self.hint_text = "";
        self.history.clear();
        self.history.push_back([0.0, 0.0, 0.0]);
        self.soda_molecules.clear();
        self.acid_molecules.clear();
        self.na_ions.clear();
        self.water.clear();
        self.acid_present = false;
        self.reaction_timer = 0.0;
        self.reactions_done = 0;
        self.co2_produced = 0;
        self.co2_delivered = 0;
        self.co2_flights.clear();
        self.balloon_co2.clear();
        self.reaction_links.clear();
        self.acid_flash.clear();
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
            // The CO₂ molecules that reached the balloon fill the balloon and
            // stay inside it, drifting around their own slot.
            let now = self.time;
            let mut arrived: Vec<(Vec3, f32)> = Vec::new();
            self.co2_flights.retain(|flight| {
                if now >= flight.spawn_time + FLIGHT_SECS {
                    arrived.push((flight.slot, flight.phase));
                    false
                } else {
                    true
                }
            });
            self.co2_delivered = (self.co2_delivered + arrived.len() as u32).min(CO2_CAP);
            for (slot, phase) in arrived {
                self.balloon_co2.push(BalloonCo2 { slot, phase });
            }
            self.reaction_links.retain(|l| now < l.start + LINK_SECS);
            self.acid_flash
                .retain(|(_, until)| now < *until + LINK_SECS);
            if !self.can_react() && self.co2_flights.is_empty() {
                self.stage = Stage::Done;
            }
        }

        self.sample_timer += dt;
        if self.sample_timer >= HISTORY_SAMPLE_DT {
            self.sample_timer -= HISTORY_SAMPLE_DT;
            self.record_history();
        }
    }

    fn output(&self) -> SimOutput {
        let chart = Chart {
            title: "小苏打 + 柠檬酸：产气与气球".to_owned(),
            x_label: "时间 (s)".to_owned(),
            y_label: "CO₂ 生成 / 气球大小 (%)".to_owned(),
            series: vec![
                Series {
                    name: "CO₂ 生成 (%)".to_owned(),
                    color: COLOR_CO2_SERIES,
                    points: self.history.iter().map(|s| [s[0], s[1]]).collect(),
                    dashed: false,
                },
                Series {
                    name: "气球大小 (%)".to_owned(),
                    color: COLOR_BALLOON_SERIES,
                    points: self.history.iter().map(|s| [s[0], s[2]]).collect(),
                    dashed: false,
                },
            ],
            reference_lines: vec![ReferenceLine {
                y: 100.0,
                label: "气球满 (full)".to_owned(),
                color: Rgba::rgb(148, 163, 184),
            }],
            y_range: Some((0.0, 105.0)),
        };
        let balloon_value = if self.co2_delivered >= CO2_CAP {
            "100 %（已封顶）".to_owned()
        } else {
            format!("{:.0} %", self.balloon_fraction() * 100.0)
        };
        let readouts = vec![
            Readout {
                label: "阶段 (stage)".to_owned(),
                value: self.stage_readout().to_owned(),
            },
            Readout {
                label: "气球大小 (balloon)".to_owned(),
                value: balloon_value,
            },
            Readout {
                label: "已生成二氧化碳 (CO₂ produced)".to_owned(),
                value: format!("{} / 198 个", self.co2_produced),
            },
            Readout {
                label: "剩余小苏打 (baking soda left)".to_owned(),
                value: format!("{} 个 NaHCO₃", self.intact_count()),
            },
            Readout {
                label: "剩余柠檬酸 (citric acid left)".to_owned(),
                value: format!("{} / 198 个 H+", self.protons_left_sum()),
            },
        ];
        let mut scene = Scene3D::default();
        self.add_scene(&mut scene);
        let caption = if self.acid_present {
            INSET_CAPTION_REACTION
        } else {
            INSET_CAPTION_SODA
        };
        SimOutput {
            scene,
            inset: Some(InsetScene {
                title: INSET_TITLE.to_owned(),
                caption: caption.to_owned(),
                scene: build_inset_scene(self.time, self.acid_present),
            }),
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
            ACTION_ADD_SODA => {
                if self.stage == Stage::Empty {
                    self.add_soda();
                } else {
                    self.set_hint(HINT_HAS_SODA);
                }
                Ok(())
            }
            ACTION_POUR_ACID => {
                match self.stage {
                    Stage::PowderAdded => {
                        self.pour_acid();
                    }
                    Stage::Empty => self.set_hint(HINT_NEED_SODA),
                    _ => self.set_hint(HINT_ACID_POURED),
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
            distance: 40.0,
            // Aimed above the bottle middle so the inflated balloon (which
            // reaches well above the neck) still fits into the canvas.
            target: Vec3::new(0.0, 0.0, 13.5),
        })
    }
}

/// Catalog entry for the CO₂-balloon simulation.
pub fn descriptor() -> SimDescriptor {
    SimDescriptor {
        metadata: METADATA,
        factory: || Box::new(BalloonReactionSim::new()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use molecules::{COLOR_CARBON, COLOR_HYDROGEN, COLOR_OXYGEN, WATER_H_OFFSET};
    use sci_core::Simulation;

    /// Starts the reaction: baking soda first, then citric acid.
    fn start_reaction(sim: &mut BalloonReactionSim) {
        sim.trigger_action("add_soda").unwrap();
        sim.trigger_action("pour_acid").unwrap();
    }

    /// Advances the simulation by the given number of seconds.
    fn run_seconds(sim: &mut BalloonReactionSim, seconds: f64) {
        for _ in 0..(seconds * 120.0) as usize {
            sim.step(1.0 / 120.0);
        }
    }

    /// The atom-sized spheres of a scene (the legend and the powder are
    /// bigger; the always-on reference cards on the right, x ≥ 12, are not
    /// part of the simulated bottle and stay out of the atom counts).
    fn atom_spheres(scene: &Scene3D) -> Vec<&Sphere> {
        scene
            .spheres
            .iter()
            .filter(|s| s.radius > 0.0 && s.radius < 0.36 && s.center.x < 12.0)
            .collect()
    }

    /// The molecule-card spheres of a scene (right of the card corridor edge
    /// at x = 12; the bottle and the balloon stay left of it).
    fn card_spheres(scene: &Scene3D) -> Vec<&Sphere> {
        scene
            .spheres
            .iter()
            .filter(|s| s.center.x >= 12.0)
            .collect()
    }

    /// Counts the atoms of one element in a scene.
    fn count_color(scene: &Scene3D, color: Rgba) -> usize {
        atom_spheres(scene)
            .iter()
            .filter(|s| s.color == color)
            .count()
    }

    /// The balloon sphere of a scene.
    fn balloon_sphere(scene: &Scene3D) -> &Sphere {
        scene
            .spheres
            .iter()
            .find(|s| s.color == COLOR_BALLOON_FILL)
            .expect("balloon sphere")
    }

    /// The polygons of the liquid column (surface disc and side walls).
    fn liquid_polygons(scene: &Scene3D) -> Vec<&Polygon> {
        scene
            .polygons
            .iter()
            .filter(|p| p.color.r == 250 && p.color.g == 240 && p.color.b == 200)
            .collect()
    }

    /// The atom spheres of the small CO₂ molecules drifting inside the balloon.
    fn balloon_co2_atoms(scene: &Scene3D) -> Vec<&Sphere> {
        scene
            .spheres
            .iter()
            .filter(|s| {
                s.radius < 0.16
                    && s.center.x < 12.0
                    && (s.color == COLOR_CARBON || s.color == COLOR_OXYGEN)
            })
            .collect()
    }

    /// Value of the readout whose label contains the given text.
    fn readout(sim: &BalloonReactionSim, part: &str) -> String {
        sim.output()
            .readouts
            .iter()
            .find(|r| r.label.contains(part))
            .map(|r| r.value.clone())
            .unwrap_or_default()
    }

    /// Highest y value of a chart series.
    fn series_max(series: &sci_core::Series) -> f64 {
        series
            .points
            .iter()
            .map(|p| p[1])
            .fold(f64::NEG_INFINITY, f64::max)
    }

    /// The three atom centers of one water molecule (the oxygen plus the two
    /// pinned hydrogen offsets, drawn flat in the XZ plane).
    fn water_atom_centers(molecule: &WaterMolecule, time: f64) -> [Vec3; 3] {
        let pos = water_position(molecule, time);
        let h = Vec3::new(WATER_H_OFFSET.0, 0.0, WATER_H_OFFSET.1);
        [pos, pos + h, pos + Vec3::new(-h.x, 0.0, h.z)]
    }

    /// Expected number of white-H spheres on the scene: every intact baking
    /// soda carries 1, every citric acid 5 + its remaining acidic hydrogens,
    /// and every water molecule in the solution adds exactly 2.
    fn expected_hydrogens(sim: &BalloonReactionSim) -> usize {
        let acid: usize = sim
            .acid_molecules
            .iter()
            .map(|a| 5 + a.protons_left as usize)
            .sum();
        sim.intact_count() + acid + 2 * sim.water.len()
    }

    /// Expected number of red-O spheres on the scene: every intact baking
    /// soda carries 3, every citric acid 7, every CO₂ (flying or in the
    /// balloon) 2, and every water molecule in the solution exactly 1.
    fn expected_oxygens(sim: &BalloonReactionSim) -> usize {
        let co2 = sim.co2_flights.len() + sim.balloon_co2.len();
        3 * sim.intact_count() + 7 * ACID_MOLECULES + 2 * co2 + sim.water.len()
    }

    #[test]
    fn action_order_and_repeat_are_guarded() {
        let mut sim = BalloonReactionSim::new();
        // 空瓶倒酸：只出提示。
        sim.trigger_action("pour_acid").unwrap();
        assert_eq!(sim.stage, Stage::Empty);
        assert!(sim.acid_molecules.is_empty());
        assert!(readout(&sim, "阶段").contains("先加小苏打"));
        // 重复加料：提示，分子数不变（第一次加 2 勺 = 132 个分子）。
        sim.trigger_action("add_soda").unwrap();
        assert_eq!(sim.stage, Stage::PowderAdded);
        let after_first = sim.soda_molecules.len();
        sim.trigger_action("add_soda").unwrap();
        assert_eq!(sim.soda_molecules.len(), after_first);
        assert_eq!(sim.soda_molecules.len(), 132);
        assert!(readout(&sim, "阶段").contains("已经加过小苏打"));
        // 重复倒酸：提示，酸分子数不变。
        sim.trigger_action("pour_acid").unwrap();
        assert_eq!(sim.stage, Stage::Reacting);
        assert_eq!(sim.acid_molecules.len(), ACID_MOLECULES);
        sim.trigger_action("pour_acid").unwrap();
        assert_eq!(sim.acid_molecules.len(), ACID_MOLECULES);
        assert!(readout(&sim, "阶段").contains("已经倒过"));
        // 未知动作报错。
        assert!(sim.trigger_action("shake").is_err());
    }

    #[test]
    fn default_two_scoops_creates_132_bicarbonates() {
        let mut sim = BalloonReactionSim::new();
        sim.trigger_action("add_soda").unwrap();
        assert_eq!(sim.soda_molecules.len(), 132);
        assert!(sim.soda_molecules.iter().all(|m| m.intact));
        assert_eq!(sim.stage, Stage::PowderAdded);
        assert!(sim.acid_molecules.is_empty());
        let out = sim.output();
        assert_eq!(count_color(&out.scene, COLOR_CARBON), 132);
        assert!(
            !out.scene.polygons.iter().any(|p| p.color == COLOR_LIQUID),
            "还没倒酸，瓶里没有液体"
        );
    }

    #[test]
    fn molecular_counts_match_stoichiometry() {
        let mut sim = BalloonReactionSim::new();
        start_reaction(&mut sim);
        assert_eq!(sim.acid_molecules.len(), 66);
        assert_eq!(sim.protons_left_sum(), 198);
        assert_eq!(sim.stage, Stage::Reacting);
        let out = sim.output();
        // 132 个 NaHCO₃ 加 66 个 C₆H₈O₇。
        assert_eq!(count_color(&out.scene, COLOR_CARBON), 132 + 66 * 6);
        assert_eq!(count_color(&out.scene, COLOR_OXYGEN), 132 * 3 + 66 * 7);
        assert_eq!(count_color(&out.scene, COLOR_HYDROGEN), 132 + 66 * 8);
        assert_eq!(count_color(&out.scene, COLOR_SODIUM), 132);
        assert!(
            out.scene.polygons.iter().any(|p| p.color == COLOR_LIQUID),
            "倒酸后有液体"
        );
    }

    #[test]
    fn sodium_ions_stay_in_solution() {
        let mut sim = BalloonReactionSim::new();
        start_reaction(&mut sim);
        // 反应前：132 个完整小苏打各带 1 个钠，还没有 Na+ 离子。
        assert_eq!(count_color(&sim.output().scene, COLOR_SODIUM), 132);
        assert!(sim.na_ions.is_empty());
        sim.step(0.04);
        sim.step(0.04);
        assert_eq!(sim.na_ions.len(), 1, "第一次反应留下一颗 Na+");
        assert_eq!(sim.intact_count(), 131);
        let out = sim.output();
        assert_eq!(
            count_color(&out.scene, COLOR_SODIUM),
            132,
            "钠守恒：131 个小苏打 + 1 个 Na+"
        );
        // 反应结束：132 个 Na+ 留在溶液里漂，钠总数不变。
        run_seconds(&mut sim, 30.0);
        assert_eq!(sim.stage, Stage::Done);
        assert_eq!(sim.na_ions.len(), 132);
        let out = sim.output();
        assert_eq!(count_color(&out.scene, COLOR_SODIUM), 132);
        for ion in &sim.na_ions {
            let pos = sodium_ion_position(ion, sim.time);
            let distance = (pos.x * pos.x + pos.y * pos.y).sqrt();
            assert!(distance <= 7.5, "Na+ 仍在瓶里：{}", distance);
            assert!((0.25..=2.9).contains(&pos.z), "Na+ 的高度：{}", pos.z);
        }
        // 离子继续在溶液里漂动，但不会漂出瓶子。
        let before: Vec<Vec3> = sim
            .na_ions
            .iter()
            .map(|ion| sodium_ion_position(ion, sim.time))
            .collect();
        run_seconds(&mut sim, 0.5);
        let after: Vec<Vec3> = sim
            .na_ions
            .iter()
            .map(|ion| sodium_ion_position(ion, sim.time))
            .collect();
        assert!(
            before
                .iter()
                .zip(after.iter().copied())
                .any(|(b, a)| (a - *b).length() > 1e-3),
            "Na+ 没有漂动"
        );
        for pos in &after {
            let distance = (pos.x * pos.x + pos.y * pos.y).sqrt();
            assert!(distance <= 8.5, "漂动后 Na+ 跑出瓶了：{}", distance);
        }
    }

    #[test]
    fn water_molecules_stay_in_solution() {
        let mut sim = BalloonReactionSim::new();
        start_reaction(&mut sim);
        sim.step(0.04);
        sim.step(0.04);
        assert_eq!(sim.water.len(), 1, "第一次反应留下一颗水分子");
        let out = sim.output();
        // 反应点处画出整颗水分子：蓝 O 在漂移位置上，两颗白 H 分居两侧，
        // 三个原子都在瓶内。
        for center in water_atom_centers(&sim.water[0], sim.time) {
            let sphere = out
                .scene
                .spheres
                .iter()
                .find(|s| (s.center - center).length() < 1e-3)
                .expect("水分子原子画在漂移位置上");
            assert!(
                sphere.color == COLOR_OXYGEN || sphere.color == COLOR_HYDROGEN,
                "水分子原子是蓝 O 或白 H"
            );
            let distance =
                (sphere.center.x * sphere.center.x + sphere.center.y * sphere.center.y).sqrt();
            assert!(distance <= 7.5, "水分子仍在瓶里：{}", distance);
            assert!(
                (0.25..=2.9).contains(&sphere.center.z),
                "水分子的高度：{}",
                sphere.center.z
            );
        }
        // 反应式两行常驻上墙。
        assert_eq!(
            out.scene
                .labels
                .iter()
                .filter(|l| l.text.starts_with("反应式：") || l.text.starts_with("柠檬酸钠"))
                .count(),
            2,
            "反应式两行标签"
        );
        // 反应结束：每反应留一颗水，与 Na+ 一一对应，全部留在瓶里。
        run_seconds(&mut sim, 30.0);
        assert_eq!(sim.stage, Stage::Done);
        assert_eq!(sim.water.len(), 132);
        assert_eq!(sim.water.len(), sim.na_ions.len());
        for molecule in &sim.water {
            for center in water_atom_centers(molecule, sim.time) {
                let distance = (center.x * center.x + center.y * center.y).sqrt();
                assert!(distance <= 7.5, "水分子原子仍在瓶里：{}", distance);
                assert!(
                    (0.25..=2.9).contains(&center.z),
                    "水分子原子的高度：{}",
                    center.z
                );
            }
        }
        // 水分子继续在溶液里漂动，但不会漂出瓶子。
        let before: Vec<Vec3> = sim
            .water
            .iter()
            .map(|m| water_position(m, sim.time))
            .collect();
        run_seconds(&mut sim, 0.5);
        let after: Vec<Vec3> = sim
            .water
            .iter()
            .map(|m| water_position(m, sim.time))
            .collect();
        assert!(
            before
                .iter()
                .zip(after.iter().copied())
                .any(|(b, a)| (a - *b).length() > 1e-3),
            "水分子没有漂动"
        );
        for pos in &after {
            let distance = (pos.x * pos.x + pos.y * pos.y).sqrt();
            assert!(distance <= 8.5, "漂动后水分子跑出瓶了：{}", distance);
        }
    }

    #[test]
    fn water_counts_one_per_reaction() {
        let mut sim = BalloonReactionSim::new();
        sim.param_set_mut().set("soda_amount", 5.0).unwrap();
        start_reaction(&mut sim);
        // 逐次反应核对：每反应恰好多一颗水分子（+2 白 H、+1 蓝 O），而场景
        // 的 H/O 色球总数严格守恒——消失的小苏打（1 H、3 O）与柠檬酸的酸性
        // H（1 H）正好被新的水（2 H、1 O）和新 CO₂（2 个 O）抵消。
        let mut reactions = 0;
        while sim.stage != Stage::Done {
            let before = sim.reactions_done;
            sim.step(1.0 / 120.0);
            if sim.reactions_done > before {
                reactions += 1;
                assert_eq!(sim.water.len(), reactions, "每次反应恰好留下一颗水分子");
                let out = sim.output();
                assert_eq!(
                    count_color(&out.scene, COLOR_HYDROGEN),
                    expected_hydrogens(&sim),
                    "第 {} 次反应后的白 H 数",
                    reactions
                );
                assert_eq!(
                    count_color(&out.scene, COLOR_OXYGEN),
                    expected_oxygens(&sim),
                    "第 {} 次反应后的蓝 O 数",
                    reactions
                );
            }
        }
        assert_eq!(reactions, 198, "5 勺共 198 次反应");
        assert_eq!(sim.water.len(), 198);
        assert_eq!(sim.water.len(), sim.na_ions.len());
    }

    #[test]
    fn reaction_timing_and_flight() {
        let mut sim = BalloonReactionSim::new();
        start_reaction(&mut sim);
        sim.step(0.04);
        assert_eq!(sim.co2_produced, 0, "反应间隔内还没有 CO₂");
        sim.step(0.04);
        assert_eq!(sim.co2_produced, 1);
        assert_eq!(sim.co2_flights.len(), 1);
        assert_eq!(sim.co2_delivered, 0);
        run_seconds(&mut sim, FLIGHT_SECS - 0.1);
        assert_eq!(sim.co2_delivered, 0, "CO₂ 还在路上");
        assert_eq!(readout(&sim, "气球大小"), "0 %");
        run_seconds(&mut sim, 0.2);
        assert!(sim.co2_delivered >= 1, "CO₂ 到达气球");
        let out = sim.output();
        let carbon_radii: Vec<f32> = atom_spheres(&out.scene)
            .iter()
            .filter(|s| s.color == COLOR_CARBON)
            .map(|s| s.radius)
            .collect();
        assert!(
            carbon_radii.iter().any(|r| *r > 0.22),
            "刚出生的 CO₂ 有一圈光晕"
        );
        assert!(
            carbon_radii.iter().all(|r| *r <= 0.22 * 1.35 + 1e-4),
            "光晕不会超过 1.35 倍"
        );
    }

    #[test]
    fn balloon_grows_only_on_arrival() {
        let mut sim = BalloonReactionSim::new();
        start_reaction(&mut sim);
        let out = sim.output();
        let balloon = balloon_sphere(&out.scene);
        assert!(
            (balloon.radius - BALLOON_RADIUS_MIN).abs() < 1e-4,
            "瘪气球的半径：{}",
            balloon.radius
        );
        assert!(
            (balloon.center.z - (NECK_TOP_Z + BALLOON_RADIUS_MIN)).abs() < 1e-4,
            "瘪气球的球心：{:?}",
            balloon.center
        );
        // 已经生成但还没到达：气球不动。
        run_seconds(&mut sim, 0.1);
        let out = sim.output();
        let balloon = balloon_sphere(&out.scene);
        assert!(
            (balloon.radius - BALLOON_RADIUS_MIN).abs() < 1e-4,
            "到达之前气球不变"
        );
        // 一直走到第一个 CO₂ 到达。
        for _ in 0..1000 {
            sim.step(1.0 / 120.0);
            if sim.co2_delivered == 1 {
                break;
            }
        }
        assert_eq!(sim.co2_delivered, 1);
        let out = sim.output();
        let balloon = balloon_sphere(&out.scene);
        let expected = BALLOON_RADIUS_MIN + BALLOON_RADIUS_GAIN / CO2_CAP as f32;
        assert!(
            (balloon.radius - expected).abs() < 1e-4,
            "气球刚鼓起来一个 CO₂ 的量：{} vs {}",
            balloon.radius,
            expected
        );
        assert!((balloon.center.z - (NECK_TOP_Z + expected)).abs() < 1e-4);
        assert_eq!(balloon.center.x, 0.0);
        assert_eq!(balloon.center.y, 0.0);
    }

    #[test]
    fn one_scoop_exhausts_soda_first() {
        let mut sim = BalloonReactionSim::new();
        sim.param_set_mut().set("soda_amount", 1.0).unwrap();
        start_reaction(&mut sim);
        run_seconds(&mut sim, 30.0);
        assert_eq!(sim.stage, Stage::Done);
        assert_eq!(sim.co2_produced, 66);
        assert_eq!(sim.co2_delivered, 66);
        assert_eq!(readout(&sim, "气球大小"), "33 %");
        assert_eq!(readout(&sim, "已生成二氧化碳"), "66 / 198 个");
        assert_eq!(readout(&sim, "剩余小苏打"), "0 个 NaHCO₃");
        assert_eq!(readout(&sim, "剩余柠檬酸"), "132 / 198 个 H+");
    }

    #[test]
    fn two_scoops_gives_67_percent_balloon() {
        let mut sim = BalloonReactionSim::new();
        start_reaction(&mut sim);
        run_seconds(&mut sim, 30.0);
        assert_eq!(sim.stage, Stage::Done);
        assert_eq!(sim.co2_produced, 132);
        assert_eq!(sim.co2_delivered, 132);
        assert_eq!(readout(&sim, "气球大小"), "67 %");
        assert_eq!(readout(&sim, "剩余小苏打"), "0 个 NaHCO₃");
        assert_eq!(readout(&sim, "剩余柠檬酸"), "66 / 198 个 H+");
    }

    #[test]
    fn three_scoops_uses_everything_exactly() {
        let mut sim = BalloonReactionSim::new();
        sim.param_set_mut().set("soda_amount", 3.0).unwrap();
        start_reaction(&mut sim);
        run_seconds(&mut sim, 30.0);
        assert_eq!(sim.stage, Stage::Done);
        assert_eq!(sim.co2_produced, 198);
        assert_eq!(sim.co2_delivered, 198);
        assert_eq!(readout(&sim, "气球大小"), "100 %（已封顶）");
        assert_eq!(readout(&sim, "剩余小苏打"), "0 个 NaHCO₃");
        assert_eq!(readout(&sim, "剩余柠檬酸"), "0 / 198 个 H+");
    }

    #[test]
    fn five_scoops_is_limited_by_acid() {
        let mut sim = BalloonReactionSim::new();
        sim.param_set_mut().set("soda_amount", 5.0).unwrap();
        start_reaction(&mut sim);
        run_seconds(&mut sim, 30.0);
        assert_eq!(sim.stage, Stage::Done);
        assert_eq!(sim.co2_produced, 198);
        assert_eq!(sim.co2_delivered, 198);
        assert_eq!(readout(&sim, "气球大小"), "100 %（已封顶）");
        assert_eq!(readout(&sim, "剩余小苏打"), "132 个 NaHCO₃");
        assert_eq!(readout(&sim, "剩余柠檬酸"), "0 / 198 个 H+");
        let out = sim.output();
        assert_eq!(
            count_color(&out.scene, COLOR_SODIUM),
            330,
            "剩下的 132 个完整小苏打的钠 + 198 个 Na+ 离子"
        );
        assert_eq!(sim.na_ions.len(), 198, "每次反应留下一颗 Na+");
    }

    #[test]
    fn citric_acid_loses_hydrogen_one_slot_per_round() {
        let mut sim = BalloonReactionSim::new();
        start_reaction(&mut sim);
        while sim.reactions_done < 67 {
            sim.step(1.0 / 120.0);
        }
        assert_eq!(sim.acid_molecules[0].protons_left, 1);
        assert_eq!(sim.acid_molecules[1].protons_left, 2);
        assert!(sim.acid_molecules[2..].iter().all(|a| a.protons_left == 2));
        assert_eq!(sim.protons_left_sum(), 198 - 67);
    }

    #[test]
    fn nearest_bicarbonate_to_acid_is_consumed_first() {
        let mut sim = BalloonReactionSim::new();
        start_reaction(&mut sim);
        // 第一次反应发生在 t = 0.08 s，用同一时刻的位置找最近的分子。
        let acid = sim.acid_molecules[0];
        let acid_pos = molecule_pos(acid.pos, acid.phase, 0.08);
        let mut best = (0usize, f32::INFINITY);
        for (index, molecule) in sim.soda_molecules.iter().enumerate() {
            let pos = molecule_pos(molecule.pos, molecule.phase, 0.08);
            let distance = (pos - acid_pos).length_squared();
            if distance < best.1 {
                best = (index, distance);
            }
        }
        sim.step(0.04);
        sim.step(0.04);
        assert_eq!(sim.reactions_done, 1);
        assert!(!sim.soda_molecules[best.0].intact, "最近的小苏打先反应");
        assert!(
            sim.soda_molecules
                .iter()
                .enumerate()
                .all(|(index, m)| index == best.0 || m.intact),
            "其它小苏打分子不受影响"
        );
    }

    #[test]
    fn reaction_link_and_acid_flash() {
        let mut sim = BalloonReactionSim::new();
        start_reaction(&mut sim);
        sim.step(0.04);
        sim.step(0.04);
        assert_eq!(sim.reaction_links.len(), 1);
        let acid = sim.acid_molecules[0];
        let expected = acid_hydrogen_position(molecule_pos(acid.pos, acid.phase, sim.time), 0);
        assert!(
            (sim.reaction_links[0].from - expected).length() < 1e-3,
            "连线从酸性 H 的位置出发"
        );
        let out = sim.output();
        assert_eq!(
            out.scene
                .lines
                .iter()
                .filter(|l| l.color == COLOR_LINK && l.dashed)
                .count(),
            1,
            "画出一条淡黄色虚线"
        );
        assert!(
            atom_spheres(&out.scene)
                .iter()
                .any(|s| { s.color == COLOR_CARBON && (0.24..0.27).contains(&s.radius) }),
            "刚给出 H+ 的柠檬酸被放大 1.15 倍"
        );
        run_seconds(&mut sim, 30.0);
        sim.step(0.5);
        assert!(sim.reaction_links.is_empty());
        assert!(sim.acid_flash.is_empty());
        assert!(
            !sim.output()
                .scene
                .lines
                .iter()
                .any(|l| l.color == COLOR_LINK),
            "连线会消失"
        );
    }

    #[test]
    fn changing_scoop_param_after_adding_freezes_amount() {
        let mut sim = BalloonReactionSim::new();
        sim.trigger_action("add_soda").unwrap();
        sim.param_set_mut().set("soda_amount", 5.0).unwrap();
        assert_eq!(sim.soda_molecules.len(), 132, "加料后改滑块不影响已加的量");
        start_reaction(&mut sim);
        run_seconds(&mut sim, 30.0);
        assert_eq!(sim.co2_produced, 132);
    }

    #[test]
    fn done_state_is_stable_over_time() {
        let mut sim = BalloonReactionSim::new();
        sim.param_set_mut().set("soda_amount", 3.0).unwrap();
        start_reaction(&mut sim);
        run_seconds(&mut sim, 30.0);
        assert_eq!(sim.stage, Stage::Done);
        let produced = sim.co2_produced;
        let delivered = sim.co2_delivered;
        let last = *sim.history.back().expect("history");
        let balloon = readout(&sim, "气球大小");
        for _ in 0..1200 {
            sim.step(0.05);
        }
        assert_eq!(sim.stage, Stage::Done);
        assert_eq!(sim.co2_produced, produced);
        assert_eq!(sim.co2_delivered, delivered);
        assert!(sim.co2_flights.is_empty());
        let now = *sim.history.back().expect("history");
        assert_eq!(now[1], last[1], "CO₂ 曲线停在满值");
        assert_eq!(now[2], last[2], "气球曲线停在满值");
        assert_eq!(readout(&sim, "气球大小"), balloon);
        let out = sim.output();
        assert!(
            out.scene.spheres.iter().all(|s| s.center.x.is_finite()
                && s.center.y.is_finite()
                && s.center.z.is_finite())
        );
        assert!(
            out.scene
                .lines
                .iter()
                .all(|l| l.from.x.is_finite() && l.to.z.is_finite())
        );
    }

    #[test]
    fn reset_clears_everything() {
        let mut sim = BalloonReactionSim::new();
        start_reaction(&mut sim);
        run_seconds(&mut sim, 5.0);
        sim.reset(9);
        assert_eq!(sim.stage, Stage::Empty);
        assert!(sim.soda_molecules.is_empty());
        assert!(sim.acid_molecules.is_empty());
        assert!(sim.na_ions.is_empty());
        assert!(sim.water.is_empty());
        assert!(sim.co2_flights.is_empty());
        assert!(sim.balloon_co2.is_empty());
        assert!(sim.reaction_links.is_empty());
        assert!(sim.acid_flash.is_empty());
        assert!(!sim.acid_present);
        assert_eq!(sim.reactions_done, 0);
        assert_eq!(sim.co2_produced, 0);
        assert_eq!(sim.co2_delivered, 0);
        assert_eq!(readout(&sim, "气球大小"), "0 %");
        assert_eq!(readout(&sim, "已生成二氧化碳"), "0 / 198 个");
        assert_eq!(readout(&sim, "剩余小苏打"), "0 个 NaHCO₃");
        assert_eq!(readout(&sim, "剩余柠檬酸"), "0 / 198 个 H+");
        let chart = sim.output().chart.expect("chart");
        assert_eq!(chart.series[0].points.len(), 1);
        assert_eq!(chart.series[1].points.len(), 1);
        assert_eq!(chart.series[0].points[0], [0.0, 0.0]);
        assert_eq!(chart.series[1].points[0], [0.0, 0.0]);
    }

    #[test]
    fn same_seed_same_result() {
        let mut a = BalloonReactionSim::new();
        let mut b = BalloonReactionSim::new();
        a.reset(7);
        b.reset(7);
        start_reaction(&mut a);
        start_reaction(&mut b);
        run_seconds(&mut a, 8.0);
        run_seconds(&mut b, 8.0);
        assert_eq!(a.history, b.history);
        assert_eq!(a.output(), b.output());
    }

    #[test]
    fn non_finite_or_zero_dt_is_ignored() {
        let mut sim = BalloonReactionSim::new();
        start_reaction(&mut sim);
        sim.step(f64::NAN);
        sim.step(f64::INFINITY);
        sim.step(0.0);
        sim.step(-1.0);
        assert_eq!(sim.time, 0.0, "无效 dt 不推进模拟");
        assert_eq!(sim.reactions_done, 0);
        assert_eq!(sim.reaction_timer, 0.0);
        sim.step(1e9);
        assert!((sim.time - 0.05).abs() < 1e-9, "dt 被钳到 0.05");
    }

    #[test]
    fn history_stays_bounded() {
        let mut sim = BalloonReactionSim::new();
        start_reaction(&mut sim);
        run_seconds(&mut sim, 200.0);
        assert!(sim.history.len() <= HISTORY_MAX_POINTS);
    }

    #[test]
    fn chart_series_are_two_different_quantities() {
        let mut sim = BalloonReactionSim::new();
        start_reaction(&mut sim);
        run_seconds(&mut sim, 1.0);
        let chart = sim.output().chart.expect("chart");
        assert_eq!(chart.series[0].name, "CO₂ 生成 (%)");
        assert_eq!(chart.series[1].name, "气球大小 (%)");
        assert!(series_max(&chart.series[0]) > 0.0, "CO₂ 已经在生成");
        assert_eq!(series_max(&chart.series[1]), 0.0, "CO₂ 还在路上");
        assert_eq!(chart.y_range, Some((0.0, 105.0)));
        assert_eq!(chart.reference_lines.len(), 1);
        assert_eq!(chart.reference_lines[0].y, 100.0);
    }

    #[test]
    fn five_scoop_chart_stays_inside_the_plot_range() {
        let mut sim = BalloonReactionSim::new();
        sim.param_set_mut().set("soda_amount", 5.0).unwrap();
        start_reaction(&mut sim);
        run_seconds(&mut sim, 30.0);
        let chart = sim.output().chart.expect("chart");
        let (low, high) = chart.y_range.expect("fixed y range");
        for series in &chart.series {
            for point in &series.points {
                assert!(
                    point[1] >= low && point[1] <= high,
                    "{} 的点 {} 超出绘图区 {:?}",
                    series.name,
                    point[1],
                    chart.y_range
                );
            }
        }
        assert_eq!(chart.series[0].points.last().expect("point")[1], 100.0);
        assert_eq!(chart.series[1].points.last().expect("point")[1], 100.0);
    }

    #[test]
    fn output_has_chart_and_readouts_and_inset() {
        let mut sim = BalloonReactionSim::new();
        let out = sim.output();
        assert_eq!(out.readouts.len(), 5);
        for part in [
            "阶段",
            "气球大小",
            "已生成二氧化碳",
            "剩余小苏打",
            "剩余柠檬酸",
        ] {
            assert!(
                out.readouts.iter().any(|r| r.label.contains(part)),
                "读数缺少 {}",
                part
            );
        }
        let inset = out.inset.expect("inset");
        assert_eq!(inset.title, INSET_TITLE);
        assert_eq!(inset.caption, INSET_CAPTION_SODA);
        assert!(!inset.caption.is_empty());
        start_reaction(&mut sim);
        let inset = sim.output().inset.expect("inset");
        assert_eq!(inset.caption, INSET_CAPTION_REACTION);
        assert!(out.chart.is_some());
        assert!(out.panels.is_empty());
    }

    #[test]
    fn empty_scene_shows_spoon_legend_and_limp_balloon() {
        let sim = BalloonReactionSim::new();
        let out = sim.output();
        assert!(
            out.scene.polygons.iter().any(|p| p.color == COLOR_SPOON),
            "勺碗"
        );
        assert!(
            out.scene.lines.iter().any(|l| l.color == COLOR_SPOON),
            "勺柄"
        );
        assert!(atom_spheres(&out.scene).is_empty(), "空瓶里没有分子");
        let legend = out
            .scene
            .spheres
            .iter()
            .filter(|s| (s.radius - 0.52).abs() < 1e-6)
            .count();
        assert_eq!(legend, 4, "图例有 4 个原子球");
        assert_eq!(
            out.scene
                .lines
                .iter()
                .filter(|l| l.color == COLOR_GLASS)
                .count(),
            112,
            "空瓶的玻璃线框"
        );
        assert_eq!(liquid_polygons(&out.scene).len(), 0, "还没倒酸，没有液体");
        let balloon = balloon_sphere(&out.scene);
        assert!(
            (balloon.radius - BALLOON_RADIUS_MIN).abs() < 1e-4,
            "瘪气球的半径：{}",
            balloon.radius
        );
        assert_eq!(
            balloon.center,
            Vec3::new(0.0, 0.0, NECK_TOP_Z + BALLOON_RADIUS_MIN),
            "气球坐在瓶口上"
        );
    }

    #[test]
    fn done_scene_keeps_liquid_and_balloon() {
        let mut sim = BalloonReactionSim::new();
        start_reaction(&mut sim);
        run_seconds(&mut sim, 30.0);
        let out = sim.output();
        assert_eq!(liquid_polygons(&out.scene).len(), 13, "反应结束后液体还在");
        assert!(
            out.scene.polygons.iter().any(|p| p.color == COLOR_LIQUID),
            "液面圆盘"
        );
        assert!(
            !out.scene.polygons.iter().any(|p| p.color == COLOR_SPOON),
            "勺子只在空瓶时出现"
        );
        assert!(!out.scene.lines.iter().any(|l| l.color == COLOR_SPOON));
        assert_eq!(
            out.scene
                .lines
                .iter()
                .filter(|l| l.color == COLOR_GLASS)
                .count(),
            144,
            "玻璃线框 + 液面圆环"
        );
        let balloon = balloon_sphere(&out.scene);
        let expected = BALLOON_RADIUS_MIN + BALLOON_RADIUS_GAIN * 132.0 / 198.0;
        assert!(
            (balloon.radius - expected).abs() < 1e-2,
            "{}",
            balloon.radius
        );
        assert!((balloon.center.z - (NECK_TOP_Z + expected)).abs() < 1e-2);
    }

    #[test]
    fn bottle_is_three_dimensional() {
        let sim = BalloonReactionSim::new();
        let out = sim.output();
        let glass: Vec<&Line> = out
            .scene
            .lines
            .iter()
            .filter(|l| l.color == COLOR_GLASS)
            .collect();
        assert_eq!(glass.len(), 112, "3 圈 32 段 + 8 竖线 + 8 肩线");
        assert!(
            glass
                .iter()
                .any(|l| l.from.y.abs() > 1.0 && l.to.y.abs() > 1.0),
            "有绕着 y 轴的圆环线段"
        );
        let shoulders: Vec<&&Line> = glass
            .iter()
            .filter(|l| {
                (l.from.z - BOTTLE_BODY_TOP).abs() < 1e-3 && (l.to.z - NECK_TOP_Z).abs() < 1e-3
            })
            .collect();
        assert_eq!(shoulders.len(), 8, "8 条肩部斜线");
        for z in [0.0, BOTTLE_BODY_TOP, NECK_TOP_Z] {
            assert!(
                glass
                    .iter()
                    .any(|l| (l.from.z - z).abs() < 1e-3 || (l.to.z - z).abs() < 1e-3),
                "玻璃线没有覆盖 z = {}",
                z
            );
        }
        assert!(glass.iter().all(|l| {
            l.from.x.is_finite()
                && l.from.y.is_finite()
                && l.from.z.is_finite()
                && l.to.x.is_finite()
                && l.to.y.is_finite()
                && l.to.z.is_finite()
        }));
    }

    #[test]
    fn liquid_is_three_dimensional() {
        let mut sim = BalloonReactionSim::new();
        start_reaction(&mut sim);
        let out = sim.output();
        let liquid = liquid_polygons(&out.scene);
        assert_eq!(liquid.len(), 13, "1 个液面圆盘 + 12 片侧面");
        let surfaces: Vec<&&Polygon> = liquid
            .iter()
            .filter(|p| p.corners.iter().all(|c| (c.z - LIQUID_TOP_Z).abs() < 1e-3))
            .collect();
        assert_eq!(surfaces.len(), 1, "只有一个液面");
        assert!(
            surfaces[0].corners.iter().any(|c| c.y.abs() > 1e-6),
            "液面是一个 XY 圆盘，不是一条线"
        );
        let sides: Vec<&&Polygon> = liquid
            .iter()
            .filter(|p| {
                let low = p
                    .corners
                    .iter()
                    .filter(|c| (c.z - LIQUID_BOTTOM_Z).abs() < 1e-3)
                    .count();
                let high = p
                    .corners
                    .iter()
                    .filter(|c| (c.z - LIQUID_TOP_Z).abs() < 1e-3)
                    .count();
                low == 2 && high == 2
            })
            .collect();
        assert_eq!(sides.len(), 12, "12 片竖直侧面");
        assert!(
            sides
                .iter()
                .all(|p| p.corners.iter().any(|c| c.y.abs() > 1e-6))
        );
    }

    #[test]
    fn arrived_co2_stays_and_drifts_inside_balloon() {
        let mut sim = BalloonReactionSim::new();
        sim.param_set_mut().set("soda_amount", 1.0).unwrap();
        start_reaction(&mut sim);
        for _ in 0..2000 {
            sim.step(1.0 / 120.0);
            if sim.co2_delivered == 1 {
                break;
            }
        }
        assert_eq!(sim.co2_delivered, 1);
        assert_eq!(sim.balloon_co2.len(), 1, "到达的 CO₂ 留在气球里");

        let out = sim.output();
        let balloon = balloon_sphere(&out.scene);
        assert!(
            (balloon.center.z - (NECK_TOP_Z + balloon.radius)).abs() < 1e-4,
            "气球球心在瓶口上方一个半径：{:?}",
            balloon.center
        );
        let atoms = balloon_co2_atoms(&out.scene);
        assert_eq!(atoms.len(), 3, "一个 CO₂ 分子：1 个 C + 2 个 O");
        for atom in &atoms {
            assert!(
                (atom.center - balloon.center).length() < balloon.radius,
                "CO₂ 原子跑出气球了：{:?}",
                atom.center
            );
        }
        // 碳原子总数自洽：完整小苏打 + 柠檬酸 + 飞行中的 CO₂ + 气球里的 CO₂。
        assert_eq!(
            count_color(&out.scene, COLOR_CARBON),
            sim.intact_count() + 66 * 6 + sim.co2_flights.len() + sim.balloon_co2.len()
        );

        // 继续跑半秒：分子漂动了，但仍然留在气球里。
        let before = balloon_co2_position(
            &sim.balloon_co2[0],
            sim.time,
            balloon.center.z,
            balloon.radius,
        );
        run_seconds(&mut sim, 0.5);
        let out = sim.output();
        let balloon = balloon_sphere(&out.scene);
        let after = balloon_co2_position(
            &sim.balloon_co2[0],
            sim.time,
            balloon.center.z,
            balloon.radius,
        );
        assert!(
            (after - before).length() > 1e-3,
            "气球里的 CO₂ 没有漂动：{:?} -> {:?}",
            before,
            after
        );
        let atoms = balloon_co2_atoms(&out.scene);
        assert_eq!(atoms.len(), 3 * sim.balloon_co2.len());
        assert!(
            atoms
                .iter()
                .any(|a| { a.color == COLOR_CARBON && (a.center - after).length() < 0.02 })
        );
        for atom in &atoms {
            assert!(
                (atom.center - balloon.center).length() < balloon.radius,
                "漂动之后 CO₂ 原子跑出气球了：{:?}",
                atom.center
            );
        }
    }

    #[test]
    fn five_scoops_all_fly_into_balloon_and_stay_in_it() {
        let mut sim = BalloonReactionSim::new();
        sim.param_set_mut().set("soda_amount", 5.0).unwrap();
        start_reaction(&mut sim);
        run_seconds(&mut sim, 30.0);
        assert_eq!(sim.stage, Stage::Done);
        assert_eq!(sim.co2_delivered, 198);
        assert_eq!(sim.balloon_co2.len(), 198, "每个 CO₂ 都留在气球里");
        assert!(
            sim.balloon_co2
                .iter()
                .all(|m| m.slot.length() <= BALLOON_SLOT_RADIUS + 1e-3)
        );
        let out = sim.output();
        assert!(out.scene.spheres.iter().all(|s| {
            s.center.x.is_finite()
                && s.center.y.is_finite()
                && s.center.z.is_finite()
                && s.radius.is_finite()
        }));
        let balloon = balloon_sphere(&out.scene);
        for atom in balloon_co2_atoms(&out.scene) {
            assert!(
                (atom.center - balloon.center).length() < balloon.radius,
                "CO₂ 原子跑出气球了：{:?}",
                atom.center
            );
        }
    }

    #[test]
    fn initial_view_frames_the_inflated_balloon() {
        let preset = BalloonReactionSim::new().initial_view().expect("preset");
        assert_eq!(
            preset,
            CameraPreset {
                yaw: 0.0,
                pitch: 0.30,
                distance: 40.0,
                target: Vec3::new(0.0, 0.0, 13.5),
            }
        );
    }

    #[test]
    fn flight_positions_stay_finite_and_inside_scene() {
        let mut sim = BalloonReactionSim::new();
        start_reaction(&mut sim);
        run_seconds(&mut sim, 2.0);
        let out = sim.output();
        assert!(
            out.scene.spheres.iter().all(|s| s.center.x.is_finite()
                && s.center.y.is_finite()
                && s.center.z.is_finite())
        );
        assert!(
            out.scene
                .lines
                .iter()
                .all(|l| l.from.x.is_finite() && l.from.z.is_finite())
        );
        for sphere in atom_spheres(&out.scene) {
            assert!(sphere.center.x.abs() <= 12.0, "{}", sphere.center.x);
            assert!(sphere.center.z <= 30.0, "{}", sphere.center.z);
        }
    }

    #[test]
    fn molecule_cards_present_in_every_stage() {
        // 空瓶：三张小图已经常驻。
        let sim = BalloonReactionSim::new();
        assert_eq!(
            card_spheres(&sim.output().scene).len(),
            30,
            "空瓶阶段卡区 21 + 6 + 3 个原子"
        );
        // 加粉后。
        let mut sim = BalloonReactionSim::new();
        sim.trigger_action("add_soda").unwrap();
        assert_eq!(
            card_spheres(&sim.output().scene).len(),
            30,
            "已加小苏打阶段卡区 21 + 6 + 3 个原子"
        );
        // 反应结束。
        start_reaction(&mut sim);
        run_seconds(&mut sim, 30.0);
        assert_eq!(sim.stage, Stage::Done);
        assert_eq!(
            card_spheres(&sim.output().scene).len(),
            30,
            "反应结束阶段卡区 21 + 6 + 3 个原子"
        );
    }

    #[test]
    fn card_atoms_excluded_from_conservation_counts() {
        // 卡区里确实有小苏打卡的 1 个紫色 Na（不过滤就会多数 1 个）。
        let mut sim = BalloonReactionSim::new();
        sim.trigger_action("add_soda").unwrap();
        let out = sim.output();
        assert_eq!(
            out.scene
                .spheres
                .iter()
                .filter(|s| s.center.x >= 12.0 && s.color == COLOR_SODIUM)
                .count(),
            1,
            "小苏打卡上有 1 个钠"
        );
        // 过滤卡区后守恒计数不变：默认 2 勺是 132 个钠。
        assert_eq!(count_color(&out.scene, COLOR_SODIUM), 132);
        // 5 勺反应结束：330 = 132 个完整小苏打 + 198 个 Na+，卡区不参与。
        let mut sim = BalloonReactionSim::new();
        sim.param_set_mut().set("soda_amount", 5.0).unwrap();
        start_reaction(&mut sim);
        run_seconds(&mut sim, 30.0);
        assert_eq!(count_color(&sim.output().scene, COLOR_SODIUM), 330);
    }

    #[test]
    fn catalog_exposes_co2_balloon_next_to_mixtures() {
        let catalog = crate::catalog();
        let index = catalog
            .iter()
            .position(|d| d.metadata.id == "co2_balloon")
            .expect("co2_balloon in catalog");
        assert_eq!(
            catalog[index].metadata.subject,
            sci_core::Subject::Chemistry
        );
        assert_eq!(
            catalog[index - 1].metadata.id,
            "mixtures",
            "化学目录在 mixtures 之后"
        );
        let sim = (catalog[index].factory)();
        assert_eq!(sim.metadata(), catalog[index].metadata);
    }

    #[test]
    fn bottle_has_translucent_glass_walls_and_ground_shadow() {
        let sim = BalloonReactionSim::new();
        let scene = sim.output().scene;
        assert_eq!(
            scene
                .unlit_polygons
                .iter()
                .filter(|poly| poly.color == COLOR_GLASS_WALL)
                .count(),
            GLASS_SIDES,
            "translucent glass body wall quads"
        );
        assert_eq!(
            scene
                .unlit_polygons
                .iter()
                .filter(|poly| poly.color == COLOR_GLASS_SHOULDER)
                .count(),
            GLASS_SIDES,
            "translucent shoulder collar quads"
        );
        assert!(
            scene
                .unlit_polygons
                .iter()
                .any(|poly| poly.color == COLOR_GLASS_BOTTOM)
        );
        assert_eq!(scene.shadows.len(), 1);
        let shadow = scene.shadows[0];
        assert_eq!(shadow.center, Vec3::new(0.0, 0.0, 0.0));
        assert!((shadow.radius_x - BOTTLE_HALF_W * 1.02).abs() < 1e-4);
        assert_eq!(shadow.alpha, SHADOW_ALPHA);
    }
}
