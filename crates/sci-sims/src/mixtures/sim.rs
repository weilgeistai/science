//! The mixtures simulation: an oil/water bottle and a water/salt bottle side by side.

use std::collections::VecDeque;

use sci_core::{
    ActionSpec, Chart, ParamSet, Readout, Rgba, Scene3D, Series, SimError, SimMetadata, SimOutput,
    SimRng, Simulation, Subject,
};

use super::oil::OilBottle;
use super::salt::{N_IONS, SaltBottle};
use super::{LEFT_X, RIGHT_X, add_bottle};

pub(crate) const METADATA: SimMetadata = SimMetadata {
    id: "mixtures",
    title: "油水不溶与盐的溶解 (Oil, Water & Salt)",
    subject: Subject::Chemistry,
    branch: "溶液 (Solutions)",
    tags: &["分子 (molecules)", "溶解 (dissolving)"],
    summary: "左边瓶子里油和水摇匀后还会分开（油分子用球棍模型画成甘油三酯：甘油骨架 + 3 条脂肪酸链）；右边瓶子加盐后，盐晶体 (crystal) 落入水中慢慢溶解成离子 (ions)。",
    hint: "点「加盐」从外面放一小块盐晶体 (salt crystal) 进右边的瓶子，看它落进水里、被水分子 (water molecule) 拆成一个个 Na+ 和 Cl- 离子 (ions)；点「摇一摇」晃一晃两个瓶子：油和水会暂时混在一起，静置后重新分成上下两层，盐也会溶解得更快。左瓶里的油分子画出了分子结构：灰色 C 球、蓝色 O 球、白色 H 球和琥珀色化学键组成甘油三酯（甘油骨架 + 3 条脂肪酸链）。想一想：水分子有极性 (polar)、油分子没有极性，这会带来什么？",
    note: "小知识：水分子是极性的 (polar)（O 端带负电、H 端带正电），能互相吸引；油分子没有极性 (nonpolar)，水分子不愿和它待在一起，所以油会聚成一团浮在水面上。食用油的主要成分是甘油三酯 (triglyceride)：一个甘油骨架 (glycerol) 连着 3 条脂肪酸链 (fatty acid chains)；画面里的油分子用球棍模型表示——灰色球是 C（碳）、蓝色球是 O（氧，和水的氧一样是蓝色）、白色小球是 H（氢）、琥珀色细线是化学键，每个分子有 12 个 C、6 个 O、6 个 H（共 24 个原子）。教学简化：真实食用油分子（如油酸甘油酯）一条链就有 18 个碳、整个分子有 50 多个碳和 100 多个氢，这里把每条脂肪酸链缩短为 3 个碳的示意链（每个分子共 24 个原子、23 根键），只画了少量 H，便于看清球棍结构，不是真实分子大小和原子数；分子仍按粗粒模型运动。盐由 Na+（黄色、较小）和 Cl-（绿色、较大）组成（球上的 +、- 表示电荷 (charge)；离子大小按真实离子半径 (ionic radius) 比例）：水分子会用带负电的 O 端朝向 Na+、带正电的 H 端朝向 Cl-，把它们从晶体 (crystal) 上一个个拉进水里并围住 (hydration)。",
    canvas_hint: "Shift/右键拖拽旋转视角 · 滚轮缩放 · 双击复位",
};

/// Action id of the "摇一摇" button.
pub const ACTION_SHAKE: &str = "shake";
/// Action id of the "加盐" button.
pub const ACTION_ADD_SALT: &str = "add_salt";
const ACTIONS: [ActionSpec; 2] = [
    ActionSpec {
        id: ACTION_SHAKE,
        label: "摇一摇 (shake)",
        description: "用力晃一晃两个瓶子，再静置观察油水分层 (layering) 和盐的溶解 (dissolving)",
    },
    ActionSpec {
        id: ACTION_ADD_SALT,
        label: "加盐 (add salt)",
        description: "从瓶口外面放进一小块盐晶体（NaCl crystal），看它落进水里并慢慢变成 Na+ 和 Cl- 离子 (ions)",
    },
];
/// Maximum number of salt crystals that can be added (27 ions each).
const MAX_SALT_CRYSTALS: usize = 3;

const SHAKE_DURATION: f64 = 1.6;
const SHAKE_KICK: f32 = 14.0;
const SLOSH_ACCEL: f32 = 110.0;
const SLOSH_OMEGA: f32 = 8.0;
const HISTORY_SAMPLE_DT: f64 = 0.1;
const HISTORY_MAX_POINTS: usize = 1800;

/// The oil/water + salt/water mixtures simulation.
pub struct MixturesSim {
    params: ParamSet,
    rng: SimRng,
    time: f64,
    oil: OilBottle,
    salt: SaltBottle,
    shake_timer: f64,
    history: VecDeque<[f64; 3]>,
    sample_timer: f64,
}

impl Default for MixturesSim {
    fn default() -> Self {
        Self::new()
    }
}

impl MixturesSim {
    /// Creates the simulation (call [`Simulation::reset`] to seed the bottles).
    pub fn new() -> Self {
        let params = ParamSet::new(Vec::new()).unwrap_or_default();
        let mut rng = SimRng::from_seed(0);
        let oil = OilBottle::new(&mut rng);
        let salt = SaltBottle::new(&mut rng);
        Self {
            params,
            rng,
            time: 0.0,
            oil,
            salt,
            shake_timer: 0.0,
            history: VecDeque::new(),
            sample_timer: 0.0,
        }
    }

    fn record_history(&mut self, dt: f64) {
        self.sample_timer += dt;
        while self.sample_timer >= HISTORY_SAMPLE_DT {
            self.sample_timer -= HISTORY_SAMPLE_DT;
            self.history.push_back([
                self.time,
                f64::from(self.oil.separation_percent()),
                f64::from(self.salt.dissolved_percent()),
            ]);
            while self.history.len() > HISTORY_MAX_POINTS {
                self.history.pop_front();
            }
        }
    }

    /// Access to the left (oil + water) bottle state.
    pub fn oil_bottle(&self) -> &OilBottle {
        &self.oil
    }

    /// Access to the right (water + salt) bottle state.
    pub fn salt_bottle(&self) -> &SaltBottle {
        &self.salt
    }

    /// Remaining shake time in seconds (0 when at rest).
    pub fn shake_timer(&self) -> f64 {
        self.shake_timer
    }

    fn oil_status(&self) -> &'static str {
        if self.shake_timer > 0.0 {
            "摇匀中 (shaking)"
        } else if self.oil.separation_percent() > 70.0 {
            "已分层 (layered)：油在上、水在下"
        } else {
            "正在重新分层 (re-layering)"
        }
    }

    fn salt_status(&self) -> &'static str {
        if self.salt.ions.is_empty() {
            "还没有加盐 (no salt yet)"
        } else if self.salt.dissolved_count() >= self.salt.ions.len() {
            "盐已全部溶解 (fully dissolved)"
        } else if self.salt.crystal_is_falling() {
            "盐正落入水中 (crystal falling)"
        } else if self.shake_timer > 0.0 {
            "摇晃中（加速溶解 dissolving faster）"
        } else {
            "盐正在溶解 (dissolving)"
        }
    }
}

impl Simulation for MixturesSim {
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
        self.shake_timer = 0.0;
        self.sample_timer = 0.0;
        self.history.clear();
        self.oil = OilBottle::new(&mut self.rng);
        self.salt = SaltBottle::new(&mut self.rng);
        self.history.push_back([
            0.0,
            f64::from(self.oil.separation_percent()),
            f64::from(self.salt.dissolved_percent()),
        ]);
    }

    fn step(&mut self, dt: f64) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        let dt = dt.min(0.05);
        self.time += dt;
        let shaking = self.shake_timer > 0.0;
        let slosh = if shaking {
            let t = self.time as f32;
            [
                SLOSH_ACCEL * (t * SLOSH_OMEGA).sin(),
                SLOSH_ACCEL * 0.7 * (t * SLOSH_OMEGA * 0.83 + 1.0).cos(),
            ]
        } else {
            [0.0, 0.0]
        };
        self.oil.step(dt, &mut self.rng, shaking, slosh);
        self.salt.step(dt, &mut self.rng, shaking, slosh);
        if shaking {
            self.shake_timer = (self.shake_timer - dt).max(0.0);
            if self.shake_timer < 1e-9 {
                self.shake_timer = 0.0;
            }
        }
        self.record_history(dt);
    }

    fn output(&self) -> SimOutput {
        let mut scene = Scene3D::default();
        add_bottle(&mut scene, LEFT_X);
        add_bottle(&mut scene, RIGHT_X);
        self.oil.emit(&mut scene, LEFT_X);
        self.salt.emit(&mut scene, RIGHT_X);

        let oil_series = Series {
            name: "油水是否分层 (layering)".to_owned(),
            color: Rgba::rgb(251, 146, 60),
            points: self.history.iter().map(|s| [s[0], s[1]]).collect(),
            dashed: false,
        };
        let salt_series = Series {
            name: "盐的溶解进度 (dissolving progress)".to_owned(),
            color: Rgba::rgb(74, 222, 128),
            points: self.history.iter().map(|s| [s[0], s[2]]).collect(),
            dashed: false,
        };
        let chart = Chart {
            title: "混合与溶解进度 (mixing & dissolving) (%)".to_owned(),
            x_label: "时间 (s)".to_owned(),
            y_label: "百分比 (%)".to_owned(),
            series: vec![oil_series, salt_series],
            reference_lines: Vec::new(),
            y_range: Some((0.0, 105.0)),
        };

        let dissolved = self.salt.dissolved_count();
        let total_ions = self.salt.ions.len();
        let salt_progress = if total_ions == 0 {
            "还没有加盐 (no salt yet)".to_owned()
        } else {
            format!("{dissolved} / {total_ions} 个离子 (ions)")
        };
        let readouts = vec![
            Readout {
                label: "左瓶（油和水 oil & water）".to_owned(),
                value: self.oil_status().to_owned(),
            },
            Readout {
                label: "右瓶（水和盐 water & salt）".to_owned(),
                value: self.salt_status().to_owned(),
            },
            Readout {
                label: "油水分层 (oil-water layering)".to_owned(),
                value: format!("{:.0}%", self.oil.separation_percent()),
            },
            Readout {
                label: "盐已溶解 (salt dissolved)".to_owned(),
                value: salt_progress,
            },
        ];

        SimOutput {
            scene,
            inset: None,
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
            ACTION_SHAKE => {
                self.shake_timer = SHAKE_DURATION;
                self.oil.emulsify(&mut self.rng, SHAKE_KICK);
                self.salt.kick(&mut self.rng, SHAKE_KICK);
                Ok(())
            }
            ACTION_ADD_SALT => {
                // Add a crystal once the previous one has fully dissolved (up to
                // MAX_SALT_CRYSTALS batches), so newly dropped crystals never overlap.
                let undissolved = self
                    .salt
                    .ions
                    .len()
                    .saturating_sub(self.salt.dissolved_count());
                if undissolved == 0 && self.salt.ions.len() < MAX_SALT_CRYSTALS * N_IONS {
                    self.salt.add_crystal();
                }
                Ok(())
            }
            _ => Err(SimError::UnknownAction(id.to_owned())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::BOTTLE_HEIGHT;
    use super::super::oil::{N_OIL, N_WATER as N_WATER_OIL, OIL_ATOM_COUNT};
    use super::super::salt::{IonKind, N_IONS, N_WATER as N_WATER_SALT};
    use super::super::{BASE_Z, CONTAIN_RADIUS, OIL_LIMIT, TOP_Z};
    use super::*;
    use sci_core::{FIXED_DT, Simulation, Vec3};

    fn make_sim(seed: u64) -> MixturesSim {
        let mut sim = MixturesSim::new();
        sim.reset(seed);
        sim
    }

    fn run(sim: &mut MixturesSim, seconds: f64) {
        let steps = (seconds / FIXED_DT).round() as usize;
        for _ in 0..steps {
            sim.step(FIXED_DT);
        }
    }

    fn assert_valid(sim: &MixturesSim) {
        let oil = sim.oil_bottle();
        for water in &oil.waters {
            assert!(water.pos.is_finite() && water.vel.is_finite());
            let r = (water.pos.x * water.pos.x + water.pos.y * water.pos.y).sqrt();
            assert!(r <= CONTAIN_RADIUS + 0.1, "water escaped: {r}");
            assert!(water.pos.z >= BASE_Z - 0.1 && water.pos.z <= TOP_Z + 0.1);
            assert!(water.dirs.iter().all(|d| d.is_finite()));
        }
        for molecule in &oil.oils {
            assert!(molecule.pos.is_finite() && molecule.vel.is_finite());
            let r = (molecule.pos.x * molecule.pos.x + molecule.pos.y * molecule.pos.y).sqrt();
            assert!(r <= OIL_LIMIT + 0.1, "oil escaped: {r}");
            assert!(molecule.pos.z >= BASE_Z - 0.1 && molecule.pos.z <= TOP_Z + 0.1);
        }
        let salt = sim.salt_bottle();
        for water in &salt.waters {
            assert!(water.pos.is_finite() && water.vel.is_finite());
            let r = (water.pos.x * water.pos.x + water.pos.y * water.pos.y).sqrt();
            assert!(r <= CONTAIN_RADIUS + 0.1, "salt water escaped: {r}");
            assert!(water.pos.z >= BASE_Z - 0.1 && water.pos.z <= TOP_Z + 0.1);
        }
        for ion in &salt.ions {
            assert!(ion.pos.is_finite() && ion.vel.is_finite());
            let r = (ion.pos.x * ion.pos.x + ion.pos.y * ion.pos.y).sqrt();
            assert!(r <= CONTAIN_RADIUS + 0.1, "ion escaped: {r}");
            // Ions may start above the rim while a crystal is being dropped in.
            assert!(ion.pos.z >= BASE_Z - 0.1 && ion.pos.z <= BOTTLE_HEIGHT + 12.0);
        }
    }

    fn readout<'a>(output: &'a SimOutput, label: &str) -> &'a str {
        output
            .readouts
            .iter()
            .find(|r| r.label == label)
            .map_or("", |r| r.value.as_str())
    }

    fn mean_ion_z(sim: &MixturesSim) -> f32 {
        let ions = &sim.salt_bottle().ions;
        ions.iter().map(|i| i.pos.z).sum::<f32>() / ions.len().max(1) as f32
    }

    #[test]
    fn initial_state_has_two_bottles_side_by_side() {
        let sim = make_sim(42);
        let oil = sim.oil_bottle();
        let salt = sim.salt_bottle();
        assert_eq!(oil.waters.len(), N_WATER_OIL);
        assert_eq!(oil.oils.len(), N_OIL);
        assert_eq!(salt.waters.len(), N_WATER_SALT);
        assert!(salt.ions.is_empty(), "salt starts outside the bottle");
        assert!(
            oil.separation_percent() > 80.0,
            "oil floats on water initially"
        );
        assert_valid(&sim);

        let output = sim.output();
        // 2 bottles × 440 water × 3 atoms + 56 oil × 24 atoms (simplified
        // triglyceride structure); no ions yet.
        assert_eq!(
            output.scene.spheres.len(),
            2 * N_WATER_OIL * 3 + N_OIL * OIL_ATOM_COUNT
        );
        assert!(output.scene.labels.is_empty());
        assert!(output.inset.is_none());
        let chart = output.chart.as_ref().expect("progress chart");
        assert_eq!(chart.series.len(), 2);
        assert_eq!(chart.y_range, Some((0.0, 105.0)));
        assert_eq!(output.readouts.len(), 4);
        assert!(readout(&output, "左瓶（油和水 oil & water）").contains("分层"));
        assert!(readout(&output, "右瓶（水和盐 water & salt）").contains("还没有加盐"));
        assert_eq!(
            readout(&output, "盐已溶解 (salt dissolved)"),
            "还没有加盐 (no salt yet)"
        );
        assert_eq!(sim.metadata().subject, Subject::Chemistry);
        assert_eq!(sim.actions().len(), 2);
        assert_eq!(sim.actions()[0].id, ACTION_SHAKE);
        assert_eq!(sim.actions()[0].label, "摇一摇 (shake)");
        assert_eq!(sim.actions()[1].id, ACTION_ADD_SALT);
        assert_eq!(sim.actions()[1].label, "加盐 (add salt)");
    }

    #[test]
    fn adding_salt_drops_a_crystal_from_outside_which_breaks_into_ions() {
        let mut sim = make_sim(42);
        sim.trigger_action(ACTION_ADD_SALT).expect("add salt");
        assert_eq!(sim.salt_bottle().ions.len(), N_IONS);
        assert!(mean_ion_z(&sim) > BOTTLE_HEIGHT + 1.0);
        let output = sim.output();
        assert_eq!(output.scene.labels.len(), N_IONS);
        assert_eq!(
            output.scene.labels.iter().filter(|l| l.text == "+").count(),
            14
        );
        assert_eq!(
            output.scene.labels.iter().filter(|l| l.text == "-").count(),
            13
        );
        assert!(
            output
                .scene
                .labels
                .iter()
                .any(|l| l.text == "+" && l.size < 13.0)
        );
        assert!(
            output
                .scene
                .labels
                .iter()
                .any(|l| l.text == "-" && l.size > 13.0)
        );
        assert!(readout(&output, "右瓶（水和盐 water & salt）").contains("落入水中"));
        assert_eq!(
            readout(&output, "盐已溶解 (salt dissolved)"),
            "0 / 27 个离子 (ions)"
        );

        // Pressing "加盐" again while the crystal is still there does not duplicate it.
        sim.trigger_action(ACTION_ADD_SALT).expect("add salt");
        assert_eq!(sim.salt_bottle().ions.len(), N_IONS);

        // The crystal falls down from above the rim into the water.
        let top_z = mean_ion_z(&sim);
        run(&mut sim, 0.8);
        let falling_z = mean_ion_z(&sim);
        assert!(
            falling_z < top_z - 4.0,
            "crystal should drop: {top_z} -> {falling_z}"
        );
        assert!(sim.salt_bottle().crystal_is_falling());
        run(&mut sim, 2.0);
        // By now it has reached the water; bonds start breaking.
        run(&mut sim, 6.0);
        assert_valid(&sim);
        let dissolved = sim.salt_bottle().dissolved_count();
        assert!(
            dissolved >= 15,
            "crystal should break up into ions: {dissolved}/27"
        );
        run(&mut sim, 15.0);
        let salt = sim.salt_bottle();
        assert_eq!(salt.dissolved_count(), N_IONS, "all ions dissolved");
        assert!(salt.mean_hydration() > 3.0);
        for index in 0..salt.ions.len() {
            assert!(salt.hydration(index) >= 1, "ion {index} has no water shell");
        }
        assert!(salt.max_displacement() > 8.0);

        // Once dissolved, another pinch of salt can be added on top.
        sim.trigger_action(ACTION_ADD_SALT).expect("add salt again");
        assert_eq!(sim.salt_bottle().ions.len(), 2 * N_IONS);
    }

    #[test]
    fn shaking_mixes_oil_and_water_then_they_separate_again() {
        let mut sim = make_sim(42);
        run(&mut sim, 2.0);
        let oil = sim.oil_bottle();
        assert!(oil.separation_percent() > 90.0);
        assert!(oil.submerged_oil_fraction() < 0.05);
        let layered_mean = oil.mean_z();
        assert!(layered_mean.1 > layered_mean.0 + 15.0);

        sim.trigger_action(ACTION_SHAKE).expect("shake action");
        assert!(sim.shake_timer() > 0.0);
        let mixed = sim.oil_bottle();
        assert!(
            mixed.submerged_oil_fraction() > 0.4,
            "oil should be dispersed in the water right after shaking: {}",
            mixed.submerged_oil_fraction()
        );
        assert!(
            mixed.separation_percent() < 20.0,
            "layering score should drop on shaking: {}",
            mixed.separation_percent()
        );
        assert!(readout(&sim.output(), "左瓶（油和水 oil & water）").contains("摇匀"));

        run(&mut sim, 1.6); // shaking duration
        assert_eq!(sim.shake_timer(), 0.0);
        assert_valid(&sim);
        assert!(
            sim.oil_bottle().submerged_oil_fraction() > 0.2,
            "oil is still mostly mixed at the end of shaking"
        );

        // After resting, the oil rises back to the top and forms a layer again.
        run(&mut sim, 3.0);
        assert!(
            sim.oil_bottle().separation_percent() > 70.0,
            "oil should re-separate: {}",
            sim.oil_bottle().separation_percent()
        );
        run(&mut sim, 3.0);
        assert_valid(&sim);
        let settled = sim.oil_bottle();
        assert!(
            settled.submerged_oil_fraction() < 0.05,
            "submerged oil left: {}",
            settled.submerged_oil_fraction()
        );
        let (water_z, oil_z) = settled.mean_z();
        assert!(
            oil_z > water_z + 15.0,
            "oil must float on top: {water_z} vs {oil_z}"
        );
        assert!(readout(&sim.output(), "左瓶（油和水 oil & water）").contains("已分层"));

        // The chart records the dip during shaking and the recovery.
        let chart = sim.output().chart.expect("chart");
        let oil_curve: Vec<[f64; 2]> = chart.series[0].points.clone();
        let min_pct = oil_curve.iter().map(|p| p[1]).fold(f64::INFINITY, f64::min);
        let last_pct = oil_curve.last().map_or(0.0, |p| p[1]);
        assert!(min_pct < 25.0, "chart should dip when shaken: {min_pct}");
        assert!(
            last_pct > 90.0,
            "chart should recover after settling: {last_pct}"
        );
    }

    #[test]
    fn salt_dissolves_and_shaking_speeds_it_up() {
        // Shaken bottle: let the crystal fall into the water, then shake to speed
        // up dissolution.
        let mut shaken = make_sim(42);
        shaken.trigger_action(ACTION_ADD_SALT).expect("add salt");
        run(&mut shaken, 2.0);
        shaken.trigger_action(ACTION_SHAKE).expect("shake");
        run(&mut shaken, 2.0);
        let shaken_dissolved = shaken.salt_bottle().dissolved_count();
        assert!(
            shaken_dissolved >= 18,
            "shaking should dissolve most of the salt quickly: {shaken_dissolved}"
        );

        // Quiet bottle: same total time, dissolves more slowly on its own.
        let mut quiet = make_sim(42);
        quiet.trigger_action(ACTION_ADD_SALT).expect("add salt");
        run(&mut quiet, 4.0);
        let quiet_dissolved = quiet.salt_bottle().dissolved_count();
        assert!(
            quiet_dissolved < shaken_dissolved,
            "shaking should speed up dissolution: quiet {quiet_dissolved} vs shaken {shaken_dissolved}"
        );
        assert!(
            quiet_dissolved > 0,
            "salt should also dissolve without shaking"
        );

        // Eventually all ions are dissolved and surrounded by water.
        run(&mut quiet, 20.0);
        assert_valid(&quiet);
        let salt = quiet.salt_bottle();
        assert_eq!(salt.dissolved_count(), N_IONS, "all ions dissolved");
        assert!(salt.mean_hydration() > 3.0, "ions are hydrated");
        for index in 0..salt.ions.len() {
            assert!(salt.hydration(index) >= 1, "ion {index} has no water shell");
        }
        assert!(
            salt.max_displacement() > 8.0,
            "ions dispersed through the water"
        );
        let output = quiet.output();
        assert!(readout(&output, "右瓶（水和盐 water & salt）").contains("全部溶解"));
        assert!(readout(&output, "盐已溶解 (salt dissolved)").starts_with("27 / 27"));
    }

    #[test]
    fn water_molecules_orient_around_ions() {
        let mut sim = make_sim(42);
        sim.trigger_action(ACTION_ADD_SALT).expect("add salt");
        run(&mut sim, 10.0);
        let salt = sim.salt_bottle();
        let mut sodium_sum = 0.0_f32;
        let mut sodium_count = 0usize;
        let mut chloride_sum = 0.0_f32;
        let mut chloride_count = 0usize;
        for water in &salt.waters {
            let bisector = (water.dirs[0] + water.dirs[1]).normalized_or(Vec3::new(0.0, 0.0, 1.0));
            let mut nearest: Option<(f32, IonKind, Vec3)> = None;
            for ion in &salt.ions {
                let dist = (water.pos - ion.pos).length();
                if dist < 4.5 && nearest.is_none_or(|(best, _, _)| dist < best) {
                    nearest = Some((dist, ion.kind, ion.pos));
                }
            }
            let Some((_, kind, ion_pos)) = nearest else {
                continue;
            };
            match kind {
                // Oxygen (the negative end, opposite the H bisector) faces Na+.
                IonKind::Sodium => {
                    let expected = (water.pos - ion_pos).normalized_or(Vec3::ZERO);
                    sodium_sum += bisector.dot(expected);
                    sodium_count += 1;
                }
                // Hydrogens (the H bisector, positive end) face Cl-.
                IonKind::Chloride => {
                    let expected = (ion_pos - water.pos).normalized_or(Vec3::ZERO);
                    chloride_sum += bisector.dot(expected);
                    chloride_count += 1;
                }
            }
        }
        assert!(
            sodium_count >= 5 && chloride_count >= 5,
            "expected waters near both ion kinds: {sodium_count}, {chloride_count}"
        );
        let sodium_bias = sodium_sum / sodium_count as f32;
        let chloride_bias = chloride_sum / chloride_count as f32;
        assert!(
            sodium_bias > 0.5,
            "water O should face Na+: mean alignment {sodium_bias}"
        );
        assert!(
            chloride_bias > 0.5,
            "water H should face Cl-: mean alignment {chloride_bias}"
        );
    }

    #[test]
    fn oil_molecules_are_drawn_as_triglyceride_ball_and_stick_structures() {
        use super::super::{COLOR_OIL_BOND, COLOR_OIL_C, COLOR_OIL_H, COLOR_OIL_O, OIL_BOND_WIDTH};
        let sim = make_sim(5);
        let output = sim.output();
        // Every oil molecule contributes 12 grey C, 6 blue O, 6 white H and
        // 23 amber bonds. Water's O/H share the same blue/white colours, so
        // carbon spheres and amber bonds isolate the oil molecules.
        let grey_c = output
            .scene
            .spheres
            .iter()
            .filter(|s| s.color == COLOR_OIL_C)
            .count();
        assert_eq!(grey_c, N_OIL * 12, "oil carbon spheres");
        let amber_bonds = output
            .scene
            .lines
            .iter()
            .filter(|l| {
                l.color == COLOR_OIL_BOND && (l.width - OIL_BOND_WIDTH).abs() < 1e-6 && !l.dashed
            })
            .count();
        assert_eq!(amber_bonds, N_OIL * 23, "oil bonds");
        // Blue O: 2 bottles × 440 water O + 56 × 6 oil O.
        let blue_o = output
            .scene
            .spheres
            .iter()
            .filter(|s| s.color == COLOR_OIL_O)
            .count();
        assert_eq!(blue_o, 2 * N_WATER_OIL + N_OIL * 6);
        // White H: 2 × 440 × 2 water H + 56 × 6 oil H.
        let white_h = output
            .scene
            .spheres
            .iter()
            .filter(|s| s.color == COLOR_OIL_H)
            .count();
        assert_eq!(white_h, 2 * N_WATER_OIL * 2 + N_OIL * 6);
        assert!(output.scene.spheres.iter().all(|s| s.center.is_finite()));
        assert!(
            output
                .scene
                .lines
                .iter()
                .all(|l| { l.from.is_finite() && l.to.is_finite() && !l.dashed })
        );
    }

    #[test]
    fn unknown_actions_are_rejected_and_reset_restores_start() {
        let mut sim = make_sim(7);
        run(&mut sim, 3.0);
        sim.trigger_action(ACTION_ADD_SALT).expect("add salt");
        sim.trigger_action(ACTION_SHAKE).expect("shake");
        run(&mut sim, 2.0);
        assert_eq!(
            sim.trigger_action("fly"),
            Err(SimError::UnknownAction("fly".to_owned()))
        );
        sim.reset(7);
        assert_eq!(sim.shake_timer(), 0.0);
        assert!(sim.oil_bottle().separation_percent() > 80.0);
        assert!(sim.salt_bottle().ions.is_empty());
        assert!(sim.output().scene.labels.is_empty());
        let chart = sim.output().chart.expect("chart");
        assert_eq!(chart.series[0].points.len(), 1);
        assert_eq!(chart.series[1].points.len(), 1);
    }

    #[test]
    fn simulation_is_deterministic_for_a_seed() {
        let mut a = make_sim(1234);
        let mut b = make_sim(1234);
        let mut c = make_sim(4321);
        for sim in [&mut a, &mut b, &mut c] {
            sim.trigger_action(ACTION_ADD_SALT).expect("add salt");
            sim.trigger_action(ACTION_SHAKE).expect("shake");
            run(sim, 4.0);
        }
        assert_eq!(a.oil_bottle(), b.oil_bottle());
        assert_eq!(a.salt_bottle(), b.salt_bottle());
        assert_eq!(a.output(), b.output());
        assert_ne!(a.oil_bottle(), c.oil_bottle());
    }

    #[test]
    fn long_random_shaking_stays_valid_and_bounded() {
        let mut sim = make_sim(99);
        sim.trigger_action(ACTION_ADD_SALT).expect("add salt");
        for step in 0..12_000 {
            if step % 400 == 0 {
                sim.trigger_action(ACTION_SHAKE).expect("shake");
            }
            if step % 1500 == 0 {
                sim.trigger_action(ACTION_ADD_SALT).expect("add salt");
            }
            sim.step(FIXED_DT);
            if step % 250 == 0 {
                assert_valid(&sim);
            }
        }
        assert_valid(&sim);
    }

    #[test]
    fn bottles_have_translucent_glass_walls_and_ground_shadows() {
        use crate::mixtures::{
            COLOR_GLASS_BOTTOM, COLOR_GLASS_WALL, GLASS_SIDES, LEFT_X, RIGHT_X, SHADOW_ALPHA,
        };
        let sim = make_sim(5);
        let scene = sim.output().scene;
        assert_eq!(
            scene
                .unlit_polygons
                .iter()
                .filter(|poly| poly.color == COLOR_GLASS_WALL)
                .count(),
            GLASS_SIDES * 2
        );
        assert_eq!(
            scene
                .unlit_polygons
                .iter()
                .filter(|poly| poly.color == COLOR_GLASS_BOTTOM)
                .count(),
            2
        );
        assert_eq!(scene.shadows.len(), 2);
        assert!((scene.shadows[0].center.x - LEFT_X).abs() < 1e-4);
        assert!((scene.shadows[1].center.x - RIGHT_X).abs() < 1e-4);
        for shadow in &scene.shadows {
            assert_eq!(shadow.alpha, SHADOW_ALPHA);
            assert!(shadow.radius_x > crate::mixtures::BOTTLE_RADIUS);
            assert_eq!(shadow.center.z, 0.0);
        }
    }
}
