//! The 3D water phase-change simulation.
//!
//! Two coupled layers:
//! - **Thermodynamics** (`thermo`): stored heat `q` maps to temperature and
//!   phase fractions using real constants; integer counts drive phase changes.
//! - **Molecular motion** (this module): 1600 water molecules (blue O + two white H)
//!   vibrate in an ice Ih lattice, flow as a liquid, or fly as a gas. Velocities
//!   and vibration amplitudes scale with √T. All motion is deterministic for a
//!   given seed.

use std::collections::VecDeque;

use sci_core::{
    Chart, Histogram, HistogramBin, InsetScene, Line, ParamSet, ParamSpec, Readout, ReferenceLine,
    Rgba, Scene3D, Series, Shadow, SimMetadata, SimOutput, SimRng, Simulation, Sphere, Subject,
    Vec3,
};

use super::lattice::{
    BASE_Z, BEAKER_HEIGHT, BEAKER_RADIUS, HOH_ANGLE_DEG, LID_Z, LatticeSite, MOLECULE_RADIUS_LIMIT,
    O_H_LENGTH, crystal_cluster, ice_lattice_sites, site_orientation,
};
use super::thermo::{BOIL_C, MELT_C, PhaseCounts, PhaseStage, T_MIN_C, ThermoState, advance_q};

const PARAM_HEAT: &str = "heat";
const HISTORY_SAMPLE_DT: f64 = 0.1;
const HISTORY_MAX_POINTS: usize = 1800;
const MAX_TRANSITIONS_PER_STEP: usize = 8;
const MAX_SUBSTEPS: usize = 12;
const SUBSTEP_DT: f64 = 1.0 / 240.0;
const TILT_RADIANS_PER_POINT: f32 = 0.0032;
/// Limit on the rotation applied by a single drag event (radians).
const MAX_DRAG_ANGLE_PER_EVENT: f32 = 1.0;
const BEAKER_PIVOT: Vec3 = Vec3::new(0.0, 0.0, BEAKER_HEIGHT * 0.5);

// Display sizes (Å) and colors.
const O_DISPLAY_RADIUS: f32 = 0.60;
const H_DISPLAY_RADIUS: f32 = 0.35;
const BOND_DISPLAY_WIDTH: f32 = 0.20;
const FREEZE_GLOW_DECAY_S: f32 = 0.45;
const BEAKER_LINE_WIDTH: f32 = 0.16;
const COLOR_OXYGEN: Rgba = Rgba::rgb(96, 165, 250);
const COLOR_HYDROGEN: Rgba = Rgba::rgb(241, 245, 249);
const COLOR_BOND: Rgba = Rgba::rgb(203, 213, 225);
const COLOR_BEAKER: Rgba = Rgba::with_alpha(148, 197, 255, 150);
const COLOR_LID: Rgba = Rgba::with_alpha(203, 213, 225, 130);
/// Translucent glass side wall tint (unlit polygon channel).
const COLOR_GLASS_WALL: Rgba = Rgba::with_alpha(148, 197, 255, 24);
/// Translucent glass bottom disc tint.
const COLOR_GLASS_BOTTOM: Rgba = Rgba::with_alpha(148, 197, 255, 40);
/// Contact-shadow opacity under the beaker.
const SHADOW_ALPHA: u8 = 90;
/// Number of quads forming the glass side wall.
const GLASS_SIDES: usize = 24;
/// Number of corners of the glass bottom disc.
const GLASS_BOTTOM_SEGMENTS: usize = 32;
const COLOR_CHART_LINE: Rgba = Rgba::rgb(251, 146, 60);
const COLOR_REF_LINE: Rgba = Rgba::with_alpha(125, 211, 252, 200);
// Heat-source visuals below the beaker (drawn with lines only, no atom-like spheres).
const COLOR_FLAME_CORE: Rgba = Rgba::rgb(255, 236, 150);
const COLOR_FLAME_OUTER: Rgba = Rgba::rgb(255, 104, 48);
const COLOR_WIND_LINE: Rgba = Rgba::with_alpha(86, 180, 255, 220);
const COLOR_CRYSTAL_BOND: Rgba = Rgba::with_alpha(125, 225, 255, 220);
const HEAT_SOURCE_THRESHOLD: f64 = 0.02;
const COLOR_ABS_ZERO: Rgba = Rgba::with_alpha(196, 181, 253, 210);
const COLOR_HISTOGRAM_BAR: Rgba = Rgba::with_alpha(96, 165, 250, 190);
const COLOR_HISTOGRAM_CURVE: Rgba = Rgba::rgb(251, 146, 60);
/// Speed histogram: 12 equal bins over 0..40 Å/s, values as percentage of molecules.
const SPEED_HIST_MIN: f64 = 0.0;
const SPEED_HIST_MAX: f64 = 40.0;
const SPEED_HIST_BINS: usize = 12;

// Molecular motion tuning (qualitative, calibrated for visual clarity).
const GRAVITY: f32 = 20.0;
const K_REP: f32 = 2000.0;
const R_REP: f32 = 3.1;
const K_ATTR: f32 = 2.0;
const R_ATTR: f32 = 3.8;
const MAX_PAIR_ACCEL: f32 = 3000.0;
const LIQUID_DAMPING: f32 = 1.5;
const GAS_DAMPING: f32 = 2.0;
/// Solid and liquid motion is displayed at 1/10 of the statistical ("true")
/// Maxwell-Boltzmann speed, so atoms glide smoothly instead of vibrating/
/// jittering on screen. Gas (after vaporisation) is displayed at 1/2 of the
/// true speed so steam molecules visibly zip out of the liquid. The speed
/// histogram always converts back to the true statistical speed.
const DISPLAY_SPEED_SCALE: f32 = 0.1;
const GAS_DISPLAY_SPEED_SCALE: f32 = 0.5;
/// Per-axis velocity standard deviation σ_true (Å/s) of the Maxwell-Boltzmann
/// distribution at the 100 °C reference temperature (373.15 K), in the speed
/// units shown on the histogram axis. All phases share the same σ(T), so the
/// speed histogram follows one Maxwell-Boltzmann distribution at temperature T.
const THERMAL_SIGMA_REF: f32 = 8.0;
/// Harmonic-oscillator frequency scaled together with DISPLAY_SPEED_SCALE so
/// the solid's kinetic temperature matches the displayed σ while its visual
/// vibration amplitude stays near 0.18 Å at 273.15 K (ω / 10 = 6.72 /s ≈ 1 Hz).
const SOLID_OMEGA: f32 = 6.72;
const SOLID_DAMPING: f32 = 3.5;
const SOLID_SPEED_CAP: f32 = 45.0;
const MAX_SPEED_CAP: f32 = 120.0;

pub(crate) const METADATA: SimMetadata = SimMetadata {
    id: "water",
    title: "水的三态变化 (States of Water)",
    subject: Subject::Physics,
    branch: "热学 (Thermal Physics)",
    tags: &["物态变化 (states of matter)", "化学 (chemistry)"],
    summary: "烧杯 (beaker)里 1600 个水分子 (water molecule)，经历冰 (ice)、水、水蒸气 (water vapor)、水、冰的循环。",
    hint: "向右拖动「加热 / 冷却」 (heat / cool)加热，向左吹冷风（最低 -273.15 °C 绝对零度 (absolute zero)）；拖动烧杯 (beaker)可以任意倾斜甚至倒过来：液态 (liquid)的水会流动，固态 (solid)的冰不会。底部右图统计分子速率分布 (molecular speed distribution)：柱子是 1600 个分子的实时统计，橙线是麦克斯韦-玻尔兹曼理论曲线 (Maxwell–Boltzmann theory curve)。",
    note: "说明：为了能反复观察，烧杯 (beaker)加了盖子；水在 100°C 沸腾 (boiling)时变成水蒸气 (water vapor)；分子运动的速度做了缩放；真实的水蒸气其实是看不见的。模拟中所有相的水分子 (water molecule)都按当前温度 (temperature)的麦克斯韦-玻尔兹曼分布 (Maxwell–Boltzmann distribution)取速度：均方根速率 (root-mean-square speed) 正比于 √T，温度越高分布越宽、整体越向右移，到绝对零度 (absolute zero)全部停止。画面里固态 (solid)和液态 (liquid)按统计速率的 1/10 显示（更平滑、不抖动），气态 (gas)按 1/2 显示（让水蒸气分子跑得更快），统计图 (histogram)里的速率已换算回统计速率。",
    canvas_hint: "拖拽倾斜烧杯 · Shift/右键拖拽旋转视角 · 滚轮缩放 · 双击复位",
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Solid,
    Liquid,
    Gas,
}

#[derive(Debug, Clone, PartialEq)]
struct Molecule {
    pos: Vec3,
    vel: Vec3,
    phase: Phase,
    /// Lattice site index while solid (or when pulled back in on freezing).
    site: Option<usize>,
    /// Two unit vectors giving the directions of the O–H bonds.
    dirs: [Vec3; 2],
    spin_axis: Vec3,
    spin_speed: f32,
    /// Decays from 1 to 0 after the molecule freezes into the lattice.
    freeze_glow: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Quat {
    w: f32,
    x: f32,
    y: f32,
    z: f32,
}

impl Quat {
    const IDENTITY: Self = Self {
        w: 1.0,
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };

    fn from_axis_angle(axis: Vec3, angle: f32) -> Self {
        let axis = axis.normalized_or(Vec3::new(0.0, 0.0, 1.0));
        let (sin, cos) = (angle * 0.5).sin_cos();
        Self {
            w: cos,
            x: axis.x * sin,
            y: axis.y * sin,
            z: axis.z * sin,
        }
    }

    fn mul(self, other: Self) -> Self {
        Self {
            w: self.w * other.w - self.x * other.x - self.y * other.y - self.z * other.z,
            x: self.w * other.x + self.x * other.w + self.y * other.z - self.z * other.y,
            y: self.w * other.y - self.x * other.z + self.y * other.w + self.z * other.x,
            z: self.w * other.z + self.x * other.y - self.y * other.x + self.z * other.w,
        }
    }

    fn conjugate(self) -> Self {
        Self {
            w: self.w,
            x: -self.x,
            y: -self.y,
            z: -self.z,
        }
    }

    fn normalized_or_identity(self) -> Self {
        let len = (self.w * self.w + self.x * self.x + self.y * self.y + self.z * self.z).sqrt();
        if len.is_finite() && len > 1e-6 {
            Self {
                w: self.w / len,
                x: self.x / len,
                y: self.y / len,
                z: self.z / len,
            }
        } else {
            Self::IDENTITY
        }
    }

    fn is_finite(self) -> bool {
        self.w.is_finite() && self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
    }

    fn rotate_vec(self, v: Vec3) -> Vec3 {
        let u = Vec3::new(self.x, self.y, self.z);
        let t = u.cross(v) * 2.0;
        v + t * self.w + u.cross(t)
    }

    /// Shortest-arc rotation taking unit vector `from` to unit vector `to`.
    fn from_unit_vectors(from: Vec3, to: Vec3) -> Self {
        let a = from.normalized_or(Vec3::new(0.0, 0.0, -1.0));
        let b = to.normalized_or(Vec3::new(0.0, 0.0, -1.0));
        let dot = a.dot(b).clamp(-1.0, 1.0);
        if dot > 1.0 - 1e-6 {
            return Self::IDENTITY;
        }
        if dot < -1.0 + 1e-6 {
            let mut axis = a.cross(Vec3::new(1.0, 0.0, 0.0));
            if axis.length() < 1e-3 {
                axis = a.cross(Vec3::new(0.0, 1.0, 0.0));
            }
            return Self::from_axis_angle(axis, std::f32::consts::PI);
        }
        let axis = a.cross(b);
        Self::from_axis_angle(axis, dot.acos())
    }
}

/// Uniform spatial grid (cell size = interaction cutoff) for the pair search.
#[derive(Debug)]
struct PairGrid {
    cell: f32,
    nx: usize,
    ny: usize,
    nz: usize,
    cells: Vec<Vec<usize>>,
}

impl PairGrid {
    fn new() -> Self {
        let cell = R_ATTR;
        let nx = ((2.0 * MOLECULE_RADIUS_LIMIT) / cell).ceil() as usize + 1;
        let ny = nx;
        let nz = ((LID_Z - BASE_Z) / cell).ceil() as usize + 1;
        Self {
            cell,
            nx,
            ny,
            nz,
            cells: vec![Vec::new(); nx * ny * nz],
        }
    }

    fn clear(&mut self) {
        for cell in &mut self.cells {
            cell.clear();
        }
    }

    fn coords(&self, pos: Vec3) -> (usize, usize, usize) {
        let clamp = |value: f32, max: usize| -> usize {
            if value.is_finite() {
                (value.floor() as isize).clamp(0, max as isize - 1) as usize
            } else {
                0
            }
        };
        let x = clamp((pos.x + MOLECULE_RADIUS_LIMIT) / self.cell, self.nx);
        let y = clamp((pos.y + MOLECULE_RADIUS_LIMIT) / self.cell, self.ny);
        let z = clamp((pos.z - BASE_Z) / self.cell, self.nz);
        (x, y, z)
    }

    fn index(&self, x: usize, y: usize, z: usize) -> usize {
        (z * self.ny + y) * self.nx + x
    }

    fn offset_index(
        &self,
        x: usize,
        y: usize,
        z: usize,
        dx: i32,
        dy: i32,
        dz: i32,
    ) -> Option<usize> {
        let x = x as isize + dx as isize;
        let y = y as isize + dy as isize;
        let z = z as isize + dz as isize;
        if x < 0
            || y < 0
            || z < 0
            || x >= self.nx as isize
            || y >= self.ny as isize
            || z >= self.nz as isize
        {
            return None;
        }
        Some(self.index(x as usize, y as usize, z as usize))
    }

    fn insert(&mut self, molecule: usize, pos: Vec3) {
        let (x, y, z) = self.coords(pos);
        let index = self.index(x, y, z);
        if let Some(cell) = self.cells.get_mut(index) {
            cell.push(molecule);
        }
    }
}

/// The water phase-change simulation.
pub struct WaterSim {
    params: ParamSet,
    rng: SimRng,
    q: f64,
    /// Local-to-world orientation of the beaker (identity = upright).
    orientation: Quat,
    /// Frame of the ice lattice inside the beaker: rotated so the crystal's
    /// base lies against the beaker wall along local gravity (upright: identity;
    /// upside down: the lattice sits against the lid, so freezing water forms
    /// ice where it has pooled instead of jumping to the far end).
    solid_rotation: Quat,
    solid_translation: Vec3,
    time: f64,
    molecules: Vec<Molecule>,
    sites: Vec<LatticeSite>,
    crystal_sites: Vec<LatticeSite>,
    crystal_pairs: Vec<(usize, usize)>,
    history: VecDeque<[f64; 2]>,
    sample_timer: f64,
    pair_grid: PairGrid,
}

impl Default for WaterSim {
    fn default() -> Self {
        Self::new()
    }
}

impl WaterSim {
    /// Creates the simulation in its catalog default state (reset is needed for molecules).
    pub fn new() -> Self {
        let (crystal_sites, crystal_pairs) = crystal_cluster();
        let params = ParamSet::new(vec![ParamSpec {
            id: PARAM_HEAT,
            label: "加热 / 冷却 (heat / cool)",
            description: "向右拖动加热 (heating)，向左拖动吹冷风 (cold wind)（0 为关闭）",
            min: -1.0,
            max: 1.0,
            default: 0.0,
            step: 0.05,
            unit: "",
        }])
        .unwrap_or_default();
        Self {
            params,
            rng: SimRng::from_seed(0),
            q: ThermoState::q_initial(),
            orientation: Quat::IDENTITY,
            solid_rotation: Quat::IDENTITY,
            solid_translation: Vec3::ZERO,
            time: 0.0,
            molecules: Vec::new(),
            sites: ice_lattice_sites(),
            crystal_sites,
            crystal_pairs,
            history: VecDeque::new(),
            sample_timer: 0.0,
            pair_grid: PairGrid::new(),
        }
    }

    fn heat_param(&self) -> f64 {
        self.params
            .get(PARAM_HEAT)
            .filter(|v| v.is_finite())
            .map_or(0.0, |v| v.clamp(-1.0, 1.0))
    }

    fn local_to_world(&self, point: Vec3) -> Vec3 {
        BEAKER_PIVOT + self.orientation.rotate_vec(point - BEAKER_PIVOT)
    }

    /// Gravity expressed in the beaker's local frame (z is along the beaker axis).
    fn gravity_local(&self) -> Vec3 {
        self.orientation
            .conjugate()
            .rotate_vec(Vec3::new(0.0, 0.0, -GRAVITY))
    }

    fn tilt_radians(&self) -> f32 {
        let up = self.orientation.rotate_vec(Vec3::new(0.0, 0.0, 1.0));
        up.z.clamp(-1.0, 1.0).acos()
    }

    /// Tilts the beaker so its top leans in the drag direction.
    ///
    /// There is no tilt limit: with enough dragging the beaker can be turned
    /// fully upside down (the lid keeps the liquid inside).
    fn apply_drag(&mut self, drag_pixels: [f32; 2], camera_right: Vec3, camera_forward: Vec3) {
        let [dx, dy] = drag_pixels;
        if !dx.is_finite()
            || !dy.is_finite()
            || !camera_right.is_finite()
            || !camera_forward.is_finite()
        {
            return;
        }
        let drag_length = (dx * dx + dy * dy).sqrt();
        if !drag_length.is_finite() || drag_length <= 1e-6 {
            return;
        }
        // Flatten the camera axes onto the horizontal plane so horizontal drags
        // rotate about a horizontal axis and can reach a full 180° upside-down flip.
        let forward = Vec3::new(camera_forward.x, camera_forward.y, 0.0)
            .normalized_or(camera_forward.normalized_or(Vec3::new(0.0, 1.0, 0.0)));
        let right = Vec3::new(camera_right.x, camera_right.y, 0.0)
            .normalized_or(camera_right.normalized_or(Vec3::new(1.0, 0.0, 0.0)));
        let axis = forward * dx + right * dy;
        let axis_length = axis.length();
        if !axis_length.is_finite() || axis_length <= 1e-6 {
            return;
        }
        let angle = (drag_length * TILT_RADIANS_PER_POINT).min(MAX_DRAG_ANGLE_PER_EVENT);
        let delta = Quat::from_axis_angle(axis * (1.0 / axis_length), angle);
        self.orientation = delta.mul(self.orientation).normalized_or_identity();
    }

    fn record_history(&mut self, temperature_c: f64, dt: f64) {
        self.sample_timer += dt;
        while self.sample_timer >= HISTORY_SAMPLE_DT {
            self.sample_timer -= HISTORY_SAMPLE_DT;
            self.history.push_back([self.time, temperature_c]);
            while self.history.len() > HISTORY_MAX_POINTS {
                self.history.pop_front();
            }
        }
    }

    fn phase_counts(&self) -> PhaseCounts {
        let mut counts = PhaseCounts {
            solid: 0,
            liquid: 0,
            gas: 0,
        };
        for mol in &self.molecules {
            match mol.phase {
                Phase::Solid => counts.solid += 1,
                Phase::Liquid => counts.liquid += 1,
                Phase::Gas => counts.gas += 1,
            }
        }
        counts
    }

    /// Position of lattice site `site` in the current solid frame (beaker-local).
    fn solid_site_position(&self, site: &LatticeSite) -> Vec3 {
        self.solid_rotation.rotate_vec(site.position) + self.solid_translation
    }

    /// Places the ice lattice against the beaker wall in the current local
    /// gravity direction. Called when freezing starts from a fully liquid
    /// state: upright the lattice is unchanged; turned upside down the lattice
    /// lands against the lid so ice forms where the water has pooled.
    fn settle_lattice_frame(&mut self) {
        let down = self
            .gravity_local()
            .normalized_or(Vec3::new(0.0, 0.0, -1.0));
        self.solid_rotation = Quat::from_unit_vectors(Vec3::new(0.0, 0.0, -1.0), down);
        let radial = (down.x * down.x + down.y * down.y).sqrt();
        let z_term = if down.z >= 0.0 {
            LID_Z * down.z
        } else {
            BASE_Z * down.z
        };
        let support = z_term + MOLECULE_RADIUS_LIMIT * radial;
        let lowest = self
            .sites
            .iter()
            .map(|site| -site.position.z)
            .fold(f32::NEG_INFINITY, f32::max);
        // Keep a small margin from the wall so thermal jitter stays inside.
        let wall_margin = 0.5_f32;
        let shift = if support.is_finite() && lowest.is_finite() {
            (support - wall_margin - lowest).max(0.0)
        } else {
            0.0
        };
        self.solid_translation = down * shift;
        if !self.solid_rotation.is_finite() || !self.solid_translation.is_finite() {
            self.solid_rotation = Quat::IDENTITY;
            self.solid_translation = Vec3::ZERO;
        }
    }

    fn reconcile_phases(&mut self, state: &ThermoState) {
        let t_k = temperature_kelvin(state.temperature_c);
        let total = self.molecules.len();
        let target = state.counts(total);
        if self.phase_counts().solid == 0 && target.solid > 0 {
            self.settle_lattice_frame();
        }
        for _ in 0..MAX_TRANSITIONS_PER_STEP {
            let counts = self.phase_counts();
            if counts == target {
                break;
            }
            let changed = if counts.solid > target.solid {
                self.melt_one()
            } else if counts.solid < target.solid {
                self.freeze_one()
            } else if counts.gas < target.gas {
                self.boil_one(t_k)
            } else if counts.gas > target.gas {
                self.condense_one(t_k)
            } else {
                false
            };
            if !changed {
                break;
            }
        }
    }

    /// Solid -> liquid: pick the most exposed solid molecule (highest z, with jitter).
    fn melt_one(&mut self) -> bool {
        let t_k = temperature_kelvin(ThermoState::from_q(self.q).temperature_c);
        let rng = &mut self.rng;
        let mut best: Option<(f32, usize)> = None;
        for (index, mol) in self.molecules.iter().enumerate() {
            if mol.phase != Phase::Solid {
                continue;
            }
            let score = mol.pos.z + rng.signed() * 1.5;
            if best.is_none_or(|(previous, _)| score > previous) {
                best = Some((score, index));
            }
        }
        let Some((_, index)) = best else {
            return false;
        };
        let vel = sample_thermal_velocity(rng, t_k, DISPLAY_SPEED_SCALE);
        let spin = rng.range(2.0, 6.0) as f32 * sqrt_temp_factor(t_k);
        if let Some(mol) = self.molecules.get_mut(index) {
            mol.phase = Phase::Liquid;
            mol.site = None;
            mol.vel = vel;
            mol.spin_speed = spin;
            mol.freeze_glow = 0.0;
        }
        true
    }

    /// Liquid -> solid: the lowest vacant lattice site captures its nearest liquid molecule.
    fn freeze_one(&mut self) -> bool {
        let mut occupied = vec![false; self.sites.len()];
        for mol in &self.molecules {
            if mol.phase == Phase::Solid
                && let Some(site) = mol.site
                && let Some(slot) = occupied.get_mut(site)
            {
                *slot = true;
            }
        }
        // The crystal regrows at the vacant lattice site nearest to the liquid
        // pool (bottom-up when upright, lid-side-first when upside down).
        let mut sum = Vec3::ZERO;
        let mut liquid_count = 0usize;
        for mol in &self.molecules {
            if mol.phase == Phase::Liquid {
                sum = sum + mol.pos;
                liquid_count += 1;
            }
        }
        if liquid_count == 0 {
            return false;
        }
        let centroid = sum * (1.0 / liquid_count as f32);
        let mut site_choice: Option<(f32, usize)> = None;
        for (index, site) in self.sites.iter().enumerate() {
            if occupied.get(index).copied().unwrap_or(true) {
                continue;
            }
            let anchor = self.solid_site_position(site);
            let score = (anchor - centroid).length_squared();
            if site_choice.is_none_or(|(best, _)| score < best) {
                site_choice = Some((score, index));
            }
        }
        let Some((_, site_index)) = site_choice else {
            return false;
        };
        let Some(target) = self
            .sites
            .get(site_index)
            .map(|site| self.solid_site_position(site))
        else {
            return false;
        };
        let rng = &mut self.rng;
        let mut best: Option<(f32, usize)> = None;
        for (index, mol) in self.molecules.iter().enumerate() {
            if mol.phase != Phase::Liquid {
                continue;
            }
            let score = (mol.pos - target).length_squared() + rng.unit_f32() * 1.5;
            if best.is_none_or(|(previous, _)| score < previous) {
                best = Some((score, index));
            }
        }
        let Some((_, index)) = best else {
            return false;
        };
        let Some(site) = self.sites.get(site_index) else {
            return false;
        };
        let first = (rng.range(0.0, 4.0) as usize) % 4;
        let mut second = (rng.range(0.0, 4.0) as usize) % 4;
        if second == first {
            second = (first + 1) % 4;
        }
        let dirs = site_orientation(site, [first, second]);
        let dirs = [
            self.solid_rotation.rotate_vec(dirs[0]),
            self.solid_rotation.rotate_vec(dirs[1]),
        ];
        if let Some(mol) = self.molecules.get_mut(index) {
            mol.phase = Phase::Solid;
            mol.site = Some(site_index);
            mol.dirs = dirs;
            mol.spin_speed = 0.0;
            mol.freeze_glow = 1.0;
        }
        true
    }

    /// Liquid -> gas: the liquid molecule closest to the surface jumps out with upward velocity.
    fn boil_one(&mut self, t_k: f32) -> bool {
        let rng = &mut self.rng;
        let mut best: Option<(f32, usize)> = None;
        for (index, mol) in self.molecules.iter().enumerate() {
            if mol.phase != Phase::Liquid {
                continue;
            }
            let score = mol.pos.z + rng.signed();
            if best.is_none_or(|(previous, _)| score > previous) {
                best = Some((score, index));
            }
        }
        let Some((_, index)) = best else {
            return false;
        };
        let vel = sample_thermal_velocity(rng, t_k, GAS_DISPLAY_SPEED_SCALE);
        let spin = rng.range(2.0, 7.0) as f32 * sqrt_temp_factor(t_k);
        if let Some(mol) = self.molecules.get_mut(index) {
            mol.phase = Phase::Gas;
            mol.site = None;
            mol.vel = vel;
            mol.spin_speed = spin;
            mol.freeze_glow = 0.0;
        }
        true
    }

    /// Gas -> liquid: the lowest gas molecule condenses and falls back into the liquid.
    fn condense_one(&mut self, t_k: f32) -> bool {
        let rng = &mut self.rng;
        let mut best: Option<(f32, usize)> = None;
        for (index, mol) in self.molecules.iter().enumerate() {
            if mol.phase != Phase::Gas {
                continue;
            }
            let score = mol.pos.z + rng.signed() * 2.0;
            if best.is_none_or(|(previous, _)| score < previous) {
                best = Some((score, index));
            }
        }
        let Some((_, index)) = best else {
            return false;
        };
        let spin = rng.range(2.0, 5.0) as f32;
        let vel = sample_thermal_velocity(rng, t_k, DISPLAY_SPEED_SCALE);
        if let Some(mol) = self.molecules.get_mut(index) {
            mol.phase = Phase::Liquid;
            mol.site = None;
            mol.vel = vel;
            mol.spin_speed = spin;
            mol.freeze_glow = 0.0;
        }
        true
    }

    fn integrate(&mut self, dt: f64, state: &ThermoState, gravity_local: Vec3) {
        let t_k = temperature_kelvin(state.temperature_c);
        let substeps = ((dt / SUBSTEP_DT).ceil() as usize).clamp(1, MAX_SUBSTEPS);
        let h = (dt / substeps as f64) as f32;
        for _ in 0..substeps {
            self.integrate_substep(h, t_k, gravity_local);
        }
    }

    fn integrate_substep(&mut self, h: f32, t_k: f32, gravity_local: Vec3) {
        let count = self.molecules.len();
        let mut accel = vec![Vec3::ZERO; count];

        // Soft-sphere repulsion between non-gas molecules; weak attraction between
        // liquid pairs. A spatial grid keeps this O(N) instead of O(N²).
        self.pair_grid.clear();
        for (index, mol) in self.molecules.iter().enumerate() {
            if mol.phase != Phase::Gas {
                self.pair_grid.insert(index, mol.pos);
            }
        }
        let grid = &self.pair_grid;
        for i in 0..count {
            if self.molecules[i].phase != Phase::Liquid {
                continue;
            }
            let (cx, cy, cz) = grid.coords(self.molecules[i].pos);
            for dz in -1i32..=1 {
                for dy in -1i32..=1 {
                    for dx in -1i32..=1 {
                        let Some(cell_index) = grid.offset_index(cx, cy, cz, dx, dy, dz) else {
                            continue;
                        };
                        let Some(cell) = grid.cells.get(cell_index) else {
                            continue;
                        };
                        for &j in cell {
                            if j == i {
                                continue;
                            }
                            let phase_j = self.molecules[j].phase;
                            // Liquid–liquid pairs are handled once (j > i); every
                            // liquid–solid pair is handled from the liquid side.
                            if phase_j == Phase::Liquid && j < i {
                                continue;
                            }
                            let delta = self.molecules[j].pos - self.molecules[i].pos;
                            let dist_sq = delta.length_squared();
                            if !dist_sq.is_finite() || dist_sq >= R_ATTR * R_ATTR {
                                continue;
                            }
                            let dist = dist_sq.sqrt().max(0.05);
                            let dir = delta * (1.0 / dist);
                            let force = if dist < R_REP {
                                -K_REP * (R_REP - dist)
                            } else if phase_j == Phase::Liquid {
                                K_ATTR * (dist - R_REP)
                            } else {
                                0.0
                            };
                            if force != 0.0 {
                                let force = force.clamp(-MAX_PAIR_ACCEL, MAX_PAIR_ACCEL);
                                accel[i] = accel[i] + dir * force;
                                if phase_j == Phase::Liquid {
                                    accel[j] = accel[j] - dir * force;
                                }
                            }
                        }
                    }
                }
            }
        }

        let sites = &self.sites;
        let rng = &mut self.rng;
        // Exact Ornstein-Uhlenbeck discretisation for each phase: damping e^{-γh}
        // and Gaussian noise of variance σ²(1 - e^{-2γh}) keep the velocity
        // distribution at the Maxwell-Boltzmann σ(T) of the current temperature.
        let sigma = thermal_sigma(t_k);
        let gas_sigma = gas_thermal_sigma(t_k);
        let solid_damp = (-SOLID_DAMPING * h).exp();
        let solid_kick = sigma * (1.0 - solid_damp * solid_damp).max(0.0).sqrt();
        let liquid_damp = (-LIQUID_DAMPING * h).exp();
        let liquid_kick = sigma * (1.0 - liquid_damp * liquid_damp).max(0.0).sqrt();
        let gas_damp = (-GAS_DAMPING * h).exp();
        let gas_kick = gas_sigma * (1.0 - gas_damp * gas_damp).max(0.0).sqrt();
        let solid_k = SOLID_OMEGA * SOLID_OMEGA;

        for (index, mol) in self.molecules.iter_mut().enumerate() {
            match mol.phase {
                Phase::Solid => {
                    let Some(site) = mol.site.and_then(|site_index| sites.get(site_index)) else {
                        continue;
                    };
                    let anchor =
                        self.solid_rotation.rotate_vec(site.position) + self.solid_translation;
                    let offset = mol.pos - anchor;
                    let spring = offset * (-solid_k);
                    let noise =
                        Vec3::new(rng.gaussian(), rng.gaussian(), rng.gaussian()) * solid_kick;
                    mol.vel = mol.vel * solid_damp + spring * h + noise;
                    let speed = mol.vel.length();
                    if speed > SOLID_SPEED_CAP {
                        mol.vel = mol.vel * (SOLID_SPEED_CAP / speed);
                    }
                    mol.pos = mol.pos + mol.vel * h;
                    if mol.pos.z < BASE_Z {
                        mol.pos.z = BASE_Z;
                        if mol.vel.z < 0.0 {
                            mol.vel.z = 0.0;
                        }
                    } else if mol.pos.z > LID_Z {
                        mol.pos.z = LID_Z;
                        if mol.vel.z > 0.0 {
                            mol.vel.z = 0.0;
                        }
                    }
                    confine_radial(&mut mol.pos, &mut mol.vel, 0.0);
                }
                Phase::Liquid => {
                    let local_accel = accel[index] + gravity_local;
                    mol.vel = mol.vel + local_accel * h;
                    let noise =
                        Vec3::new(rng.gaussian(), rng.gaussian(), rng.gaussian()) * liquid_kick;
                    mol.vel = mol.vel * liquid_damp + noise;
                    clamp_speed(&mut mol.vel, MAX_SPEED_CAP);
                    mol.pos = mol.pos + mol.vel * h;
                    confine_liquid(&mut mol.pos, &mut mol.vel);
                    rotate_dirs(mol, h);
                }
                Phase::Gas => {
                    mol.pos = mol.pos + mol.vel * h;
                    confine_gas(&mut mol.pos, &mut mol.vel);
                    let noise =
                        Vec3::new(rng.gaussian(), rng.gaussian(), rng.gaussian()) * gas_kick;
                    mol.vel = mol.vel * gas_damp + noise;
                    clamp_speed(&mut mol.vel, MAX_SPEED_CAP);
                    rotate_dirs(mol, h);
                }
            }
        }

        self.sanitize();
    }

    /// Small demonstration window with the minimal ice Ih crystal fragment.
    ///
    /// Shown whenever ice is present or forming; the view is fixed here and the
    /// learner rotates/zooms it with the mouse in the inset window.
    fn crystal_inset(&self, state: &ThermoState, counts: PhaseCounts) -> Option<InsetScene> {
        if counts.solid == 0 && state.solid_fraction <= 0.0 {
            return None;
        }
        if self.crystal_sites.is_empty() {
            return None;
        }
        // Fixed 3/4 presentation; the learner rotates the inset with the mouse.
        let orientation = Quat::from_axis_angle(Vec3::new(1.0, 0.0, 0.0), 0.28);
        let transform = |point: Vec3| orientation.rotate_vec(point);

        let mut scene = Scene3D::default();
        let mut oxygen_centers = Vec::with_capacity(self.crystal_sites.len());
        for (index, site) in self.crystal_sites.iter().enumerate() {
            let first = index % 4;
            let mut second = (index + 1) % 4;
            if second == first {
                second = (first + 1) % 4;
            }
            let dirs = site_orientation(site, [first, second]);
            let oxygen = transform(site.position);
            oxygen_centers.push(oxygen);
            scene.spheres.push(Sphere {
                center: oxygen,
                radius: O_DISPLAY_RADIUS,
                color: COLOR_OXYGEN,
            });
            for dir in dirs {
                let hydrogen = transform(site.position + dir * O_H_LENGTH);
                scene.spheres.push(Sphere {
                    center: hydrogen,
                    radius: H_DISPLAY_RADIUS,
                    color: COLOR_HYDROGEN,
                });
                scene.lines.push(Line {
                    from: oxygen,
                    to: hydrogen,
                    color: COLOR_BOND,
                    width: 0.15,
                    dashed: false,
                });
            }
        }
        for &(a, b) in &self.crystal_pairs {
            if let (Some(&from), Some(&to)) = (oxygen_centers.get(a), oxygen_centers.get(b)) {
                scene.lines.push(Line {
                    from,
                    to,
                    color: COLOR_CRYSTAL_BOND,
                    width: 0.11,
                    dashed: false,
                });
            }
        }
        Some(InsetScene {
            title: "冰的晶体结构（示范） (ice crystal structure)".to_owned(),
            caption: "每个水分子 (water molecule)与 4 个邻居成六边形环 (hexagonal ring)".to_owned(),
            scene,
        })
    }

    /// Draws fire under the beaker while heating, or blue cold wind while cooling.
    fn add_heat_source(&self, scene: &mut Scene3D, transform: &impl Fn(Vec3) -> Vec3) {
        let heat = self.heat_param();
        let time = self.time as f32;
        if !time.is_finite() {
            return;
        }
        if heat > HEAT_SOURCE_THRESHOLD {
            add_flames(scene, transform, heat.clamp(0.0, 1.0) as f32, time);
        } else if heat < -HEAT_SOURCE_THRESHOLD {
            add_cold_wind(scene, transform, (-heat).clamp(0.0, 1.0) as f32, time);
        }
    }

    /// Repairs any molecule that went non-finite so a bad state never propagates.
    fn sanitize(&mut self) {
        let sites = &self.sites;
        let rng = &mut self.rng;
        for mol in &mut self.molecules {
            let finite = mol.pos.is_finite()
                && mol.vel.is_finite()
                && mol.dirs.iter().all(|dir| dir.is_finite());
            if finite {
                continue;
            }
            mol.vel = Vec3::ZERO;
            mol.dirs = random_hydrogen_dirs(rng);
            mol.pos = if mol.phase == Phase::Solid {
                mol.site
                    .and_then(|index| sites.get(index))
                    .map_or(Vec3::new(0.0, 0.0, BASE_Z + 2.0), |site| {
                        self.solid_rotation.rotate_vec(site.position) + self.solid_translation
                    })
            } else {
                let angle = rng.range(0.0, std::f64::consts::TAU) as f32;
                let radius = rng.range(0.0, 3.0) as f32;
                Vec3::new(
                    radius * angle.cos(),
                    radius * angle.sin(),
                    BASE_Z + 2.0 + rng.unit_f32() * 4.0,
                )
            };
            mol.spin_axis = rng.unit_vec3();
            mol.spin_speed = 4.0;
            mol.freeze_glow = 0.0;
        }
    }
}

impl Simulation for WaterSim {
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
        self.q = ThermoState::q_initial();
        self.orientation = Quat::IDENTITY;
        self.solid_rotation = Quat::IDENTITY;
        self.solid_translation = Vec3::ZERO;
        self.time = 0.0;
        self.sample_timer = 0.0;
        self.history.clear();
        let start = ThermoState::from_q(self.q);
        self.history.push_back([0.0, start.temperature_c]);
        self.molecules.clear();
        let t_k = temperature_kelvin(start.temperature_c);
        let sigma = thermal_sigma(t_k);
        let rng = &mut self.rng;
        for (index, site) in self.sites.iter().enumerate() {
            let first = (rng.range(0.0, 4.0) as usize) % 4;
            let mut second = (rng.range(0.0, 4.0) as usize) % 4;
            if second == first {
                second = (first + 1) % 4;
            }
            let dirs = site_orientation(site, [first, second]);
            let spin_axis = rng.unit_vec3();
            self.molecules.push(Molecule {
                pos: site.position,
                vel: Vec3::new(rng.gaussian(), rng.gaussian(), rng.gaussian()) * sigma,
                phase: Phase::Solid,
                site: Some(index),
                dirs,
                spin_axis,
                spin_speed: 0.0,
                freeze_glow: 0.0,
            });
        }
    }

    fn step(&mut self, dt: f64) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        let dt = dt.min(0.05);
        let heat = self.heat_param();
        self.q = advance_q(self.q, heat, dt);
        self.time += dt;
        let state = ThermoState::from_q(self.q);
        self.record_history(state.temperature_c, dt);
        if !self.orientation.is_finite() {
            self.orientation = Quat::IDENTITY;
        }
        let gravity_local = self.gravity_local();
        self.reconcile_phases(&state);
        self.integrate(dt, &state, gravity_local);
        let decay = (-(dt as f32) / FREEZE_GLOW_DECAY_S).exp();
        for mol in &mut self.molecules {
            if mol.freeze_glow > 0.0 {
                mol.freeze_glow *= decay;
                if mol.freeze_glow < 0.002 {
                    mol.freeze_glow = 0.0;
                }
            }
        }
    }

    fn drag(&mut self, drag_pixels: [f32; 2], camera_right: Vec3, camera_forward: Vec3) {
        self.apply_drag(drag_pixels, camera_right, camera_forward);
    }

    fn reset_interaction(&mut self) {
        self.orientation = Quat::IDENTITY;
    }

    fn output(&self) -> SimOutput {
        let state = ThermoState::from_q(self.q);
        let heat = self.heat_param();
        let counts = state.counts(self.molecules.len());

        let mut scene = Scene3D::default();
        let transform = |point: Vec3| self.local_to_world(point);
        add_beaker(&mut scene, &transform);
        add_glass_walls(&mut scene, &transform);
        scene.shadows.push(Shadow {
            center: Vec3::new(0.0, 0.0, 0.0),
            radius_x: BEAKER_RADIUS * 1.02,
            radius_y: BEAKER_RADIUS * 1.02,
            alpha: SHADOW_ALPHA,
        });
        self.add_heat_source(&mut scene, &transform);

        for mol in &self.molecules {
            let glow = if mol.freeze_glow.is_finite() {
                mol.freeze_glow.clamp(0.0, 1.0)
            } else {
                0.0
            };
            let oxygen = transform(mol.pos);
            scene.spheres.push(Sphere {
                center: oxygen,
                radius: O_DISPLAY_RADIUS * (1.0 + 0.30 * glow),
                color: COLOR_OXYGEN,
            });
            for dir in mol.dirs {
                let hydrogen = transform(mol.pos + dir * O_H_LENGTH);
                scene.spheres.push(Sphere {
                    center: hydrogen,
                    radius: H_DISPLAY_RADIUS * (1.0 + 0.18 * glow),
                    color: COLOR_HYDROGEN,
                });
                scene.lines.push(Line {
                    from: oxygen,
                    to: hydrogen,
                    color: COLOR_BOND,
                    width: BOND_DISPLAY_WIDTH,
                    dashed: false,
                });
            }
        }

        let temperature_text = if state.temperature_c <= T_MIN_C + 1e-6 {
            format!("{T_MIN_C:.2} °C")
        } else {
            format!("{:.1} °C", state.temperature_c)
        };
        let readouts = vec![
            Readout {
                label: "温度 (temperature)".to_owned(),
                value: temperature_text,
            },
            Readout {
                label: "状态".to_owned(),
                value: status_label(&state, heat).to_owned(),
            },
            Readout {
                label: "分子数（冰 · 水 · 气） (molecules: ice · water · gas)".to_owned(),
                value: format!("{} · {} · {}", counts.solid, counts.liquid, counts.gas),
            },
            Readout {
                label: "热源 (heat source)".to_owned(),
                value: heat_label(heat).to_owned(),
            },
            Readout {
                label: "烧杯倾斜角 (beaker tilt angle)".to_owned(),
                value: format!("{:.0}°", self.tilt_radians().to_degrees()),
            },
        ];

        let chart = Chart {
            title: "温度随时间变化 (temperature vs. time)".to_owned(),
            x_label: "时间 (s)".to_owned(),
            y_label: "温度 (°C)".to_owned(),
            series: vec![sci_core::Series {
                name: "温度 (temperature)".to_owned(),
                color: COLOR_CHART_LINE,
                points: self.history.iter().copied().collect(),
                dashed: false,
            }],
            reference_lines: vec![
                ReferenceLine {
                    y: MELT_C,
                    label: "熔点 0°C (melting point)".to_owned(),
                    color: COLOR_REF_LINE,
                },
                ReferenceLine {
                    y: BOIL_C,
                    label: "沸点 100°C (boiling point)".to_owned(),
                    color: COLOR_REF_LINE,
                },
                ReferenceLine {
                    y: T_MIN_C,
                    label: "绝对零度 -273.15 °C (absolute zero)".to_owned(),
                    color: COLOR_ABS_ZERO,
                },
            ],
            y_range: Some((-290.0, 150.0)),
        };

        let histogram = Some(speed_histogram(&self.molecules, &state));
        let inset = self.crystal_inset(&state, counts);
        SimOutput {
            scene,
            inset,
            chart: Some(chart),
            histogram,
            panels: Vec::new(),
            readouts,
        }
    }
}

fn temperature_kelvin(celsius: f64) -> f32 {
    if celsius.is_finite() {
        (celsius as f32 + 273.15).max(0.0)
    } else {
        373.15
    }
}

fn sqrt_temp_factor(t_k: f32) -> f32 {
    (t_k.max(0.0) / 373.15).sqrt()
}

/// Bins the measured molecular speeds (converted from display motion to the
/// statistical speed scale) into `SPEED_HIST_BINS` intervals and overlays the
/// Maxwell-Boltzmann speed distribution for the current T.
fn speed_histogram(molecules: &[Molecule], state: &ThermoState) -> Histogram {
    let bin_width = (SPEED_HIST_MAX - SPEED_HIST_MIN) / SPEED_HIST_BINS as f64;
    let total = molecules.len().max(1) as f64;
    let mut counts = [0usize; SPEED_HIST_BINS];
    for mol in molecules {
        let raw_speed = f64::from(mol.vel.length());
        let speed_scale = f64::from(display_speed_scale(mol.phase));
        let speed = if raw_speed.is_finite() {
            (raw_speed / speed_scale).max(0.0)
        } else {
            0.0
        };
        let index = ((speed - SPEED_HIST_MIN) / bin_width).floor();
        let index = if index.is_finite() {
            (index as isize).clamp(0, SPEED_HIST_BINS as isize - 1) as usize
        } else {
            0
        };
        counts[index] += 1;
    }
    let sigma = f64::from(true_thermal_sigma(temperature_kelvin(state.temperature_c)));
    let mut bins = Vec::with_capacity(SPEED_HIST_BINS);
    let mut curve_points = Vec::with_capacity(SPEED_HIST_BINS);
    let mut max_value = 1.0_f64;
    for (index, &count) in counts.iter().enumerate() {
        let lo = SPEED_HIST_MIN + index as f64 * bin_width;
        let hi = lo + bin_width;
        let percent = count as f64 / total * 100.0;
        let theory = speed_bin_percent(lo, hi, sigma);
        bins.push(HistogramBin {
            lo,
            hi,
            value: percent,
        });
        curve_points.push([0.5 * (lo + hi), theory]);
        max_value = max_value.max(percent).max(theory);
    }
    Histogram {
        title: "分子速率分布（柱=模拟，线=理论） (molecular speed distribution)".to_owned(),
        x_label: "速率 (speed) (Å/s)".to_owned(),
        y_label: "占比 (percentage) (%)".to_owned(),
        color: COLOR_HISTOGRAM_BAR,
        bins,
        curves: vec![Series {
            name: "麦克斯韦-玻尔兹曼理论 (Maxwell–Boltzmann theory)".to_owned(),
            color: COLOR_HISTOGRAM_CURVE,
            points: curve_points,
            dashed: false,
        }],
        x_range: Some((SPEED_HIST_MIN, SPEED_HIST_MAX)),
        y_range: Some((0.0, max_value * 1.12)),
    }
}

/// Display speed factor for a phase: solid/liquid at 1/10, gas at 1/2.
fn display_speed_scale(phase: Phase) -> f32 {
    match phase {
        Phase::Gas => GAS_DISPLAY_SPEED_SCALE,
        Phase::Solid | Phase::Liquid => DISPLAY_SPEED_SCALE,
    }
}

/// Displayed per-axis velocity standard deviation σ(T) for solid/liquid (1/10
/// of the statistical σ_true).
fn thermal_sigma(t_k: f32) -> f32 {
    THERMAL_SIGMA_REF * DISPLAY_SPEED_SCALE * sqrt_temp_factor(t_k)
}

/// Displayed per-axis velocity standard deviation for gas (1/2 of σ_true, so
/// vaporised molecules visibly move faster than liquid molecules).
fn gas_thermal_sigma(t_k: f32) -> f32 {
    THERMAL_SIGMA_REF * GAS_DISPLAY_SPEED_SCALE * sqrt_temp_factor(t_k)
}

/// Statistical ("true") per-axis velocity standard deviation σ_true(T) in Å/s,
/// used by the speed histogram and its theoretical Maxwell-Boltzmann curve.
fn true_thermal_sigma(t_k: f32) -> f32 {
    THERMAL_SIGMA_REF * sqrt_temp_factor(t_k)
}

fn sample_thermal_velocity(rng: &mut SimRng, t_k: f32, scale: f32) -> Vec3 {
    let sigma = THERMAL_SIGMA_REF * scale * sqrt_temp_factor(t_k);
    Vec3::new(rng.gaussian(), rng.gaussian(), rng.gaussian()) * sigma
}

/// 3D Maxwell-Boltzmann speed probability density f(v) for per-axis σ.
fn maxwell_boltzmann_pdf(v: f64, sigma: f64) -> f64 {
    if !v.is_finite() || !sigma.is_finite() || sigma <= 0.0 || v < 0.0 {
        return 0.0;
    }
    let inv = 1.0 / sigma;
    let z = v * inv;
    (2.0 / std::f64::consts::PI).sqrt() * inv * z * z * (-0.5 * z * z).exp()
}

/// Theoretical percentage of molecules whose speed lies in `[lo, hi]`.
fn speed_bin_percent(lo: f64, hi: f64, sigma: f64) -> f64 {
    if !lo.is_finite() || !hi.is_finite() || hi <= lo {
        return 0.0;
    }
    if sigma <= 1e-9 {
        return if lo <= 0.0 && hi > 0.0 { 100.0 } else { 0.0 };
    }
    let steps = 16;
    let dv = (hi - lo) / steps as f64;
    let mut total = 0.0;
    for i in 0..steps {
        let v = lo + (i as f64 + 0.5) * dv;
        total += maxwell_boltzmann_pdf(v, sigma) * dv;
    }
    (total * 100.0).clamp(0.0, 100.0)
}

fn clamp_speed(vel: &mut Vec3, max_speed: f32) {
    let speed = vel.length();
    if speed > max_speed && speed.is_finite() {
        *vel = *vel * (max_speed / speed);
    }
}

fn random_hydrogen_dirs(rng: &mut SimRng) -> [Vec3; 2] {
    let bisector = rng.unit_vec3();
    let random = rng.unit_vec3();
    let perpendicular =
        (random - bisector * random.dot(bisector)).normalized_or(Vec3::new(1.0, 0.0, 0.0));
    let half = (HOH_ANGLE_DEG * 0.5).to_radians();
    let first = (bisector * half.cos() + perpendicular * half.sin())
        .normalized_or(Vec3::new(0.0, 0.0, 1.0));
    let second = (bisector * half.cos() - perpendicular * half.sin())
        .normalized_or(Vec3::new(0.0, 0.0, 1.0));
    [first, second]
}

fn rotate_about_axis(vector: Vec3, axis: Vec3, angle: f32) -> Vec3 {
    let (sin, cos) = angle.sin_cos();
    vector * cos + axis.cross(vector) * sin + axis * (axis.dot(vector) * (1.0 - cos))
}

fn rotate_dirs(mol: &mut Molecule, dt: f32) {
    let axis = mol.spin_axis.normalized_or(Vec3::new(0.0, 0.0, 1.0));
    let angle = mol.spin_speed * dt;
    if !angle.is_finite() {
        return;
    }
    for dir in &mut mol.dirs {
        *dir = rotate_about_axis(*dir, axis, angle).normalized_or(Vec3::new(0.0, 0.0, 1.0));
    }
}

fn confine_liquid(pos: &mut Vec3, vel: &mut Vec3) {
    // Elastic wall reflections keep the velocity distribution Maxwell-Boltzmann:
    // the Langevin thermostat alone sets the temperature (inelastic walls would
    // selectively cool fast molecules that hit the beaker walls).
    confine_radial(pos, vel, 1.0);
    if pos.z < BASE_Z {
        pos.z = BASE_Z;
        if vel.z < 0.0 {
            vel.z = -vel.z;
        }
    } else if pos.z > LID_Z {
        pos.z = LID_Z;
        if vel.z > 0.0 {
            vel.z = -vel.z;
        }
    }
}

fn confine_gas(pos: &mut Vec3, vel: &mut Vec3) {
    confine_radial(pos, vel, 1.0);
    if pos.z < BASE_Z {
        pos.z = BASE_Z;
        if vel.z < 0.0 {
            vel.z = -vel.z;
        }
    } else if pos.z > LID_Z {
        pos.z = LID_Z;
        if vel.z > 0.0 {
            vel.z = -vel.z;
        }
    }
}

fn confine_radial(pos: &mut Vec3, vel: &mut Vec3, restitution: f32) {
    let radius = (pos.x * pos.x + pos.y * pos.y).sqrt();
    if radius > MOLECULE_RADIUS_LIMIT && radius.is_finite() {
        let scale = MOLECULE_RADIUS_LIMIT / radius;
        pos.x *= scale;
        pos.y *= scale;
        let nx = pos.x / MOLECULE_RADIUS_LIMIT;
        let ny = pos.y / MOLECULE_RADIUS_LIMIT;
        let normal_speed = vel.x * nx + vel.y * ny;
        if normal_speed > 0.0 {
            let factor = 1.0 + restitution;
            vel.x -= factor * normal_speed * nx;
            vel.y -= factor * normal_speed * ny;
        }
    }
}

fn status_label(state: &ThermoState, heat: f64) -> &'static str {
    if state.stage() == PhaseStage::SolidIce && state.temperature_c <= T_MIN_C + 0.05 {
        return "绝对零度（冰） (absolute zero, ice)";
    }
    match state.stage() {
        PhaseStage::SolidIce => "固态（冰） (solid, ice)",
        PhaseStage::Melting => {
            if heat < -0.01 {
                "凝固中 (freezing)"
            } else {
                "熔化中 (melting)"
            }
        }
        PhaseStage::LiquidWater => "液态（水） (liquid, water)",
        PhaseStage::Boiling => {
            if heat < -0.01 {
                "凝结中 (condensing)"
            } else {
                "沸腾中 (boiling)"
            }
        }
        PhaseStage::Steam => "气态（水蒸气） (gas, water vapor)",
    }
}

fn heat_label(heat: f64) -> &'static str {
    if heat > 0.01 {
        "加热 (heating)"
    } else if heat < -0.01 {
        "吹冷风 (cold wind)"
    } else {
        "关闭 (off)"
    }
}

/// Half-width profile of a flame silhouette for vertical fraction `t` (0 = base, 1 = tip).
fn flame_half_width(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let body = (1.0 - t).powf(0.65);
    let lower = 0.30 + 0.70 * (t / 0.22).min(1.0);
    body * lower
}

/// Solid-looking cartoon flames below the beaker bottom (local −z), drawn with
/// horizontal scanline strokes in two crossed planes and flickering with `time`.
fn add_flames(scene: &mut Scene3D, transform: &impl Fn(Vec3) -> Vec3, intensity: f32, time: f32) {
    const CLUSTERS: usize = 10;
    const OUTER_STEPS: usize = 12;
    const INNER_STEPS: usize = 7;
    let ring_radius = BEAKER_RADIUS * 0.80;
    let scale = 0.62 + 0.50 * intensity;

    for i in 0..CLUSTERS {
        let seed = i as f32;
        let angle = seed / CLUSTERS as f32 * std::f32::consts::TAU + 0.25;
        let radius = ring_radius * (0.88 + 0.12 * (seed * 1.7).sin().abs());
        let (base_x, base_y) = (radius * angle.cos(), radius * angle.sin());
        let flicker = 0.80 + 0.20 * (time * 8.5 + seed * 1.7).sin();
        let height = (4.8 + 3.4 * intensity) * flicker;
        let half_width = 1.75 * scale * flicker.max(0.8);
        let sway_x = (time * 5.8 + seed * 2.1).sin() * 0.55;
        let sway_y = (time * 5.1 + seed * 1.3).cos() * 0.55;
        let base_z = -1.0;

        for plane in 0..2 {
            let axis = if plane == 0 {
                Vec3::new(1.0, 0.0, 0.0)
            } else {
                Vec3::new(0.0, 1.0, 0.0)
            };
            let sway = if plane == 0 { sway_x } else { sway_y };

            // Outer flame silhouette, filled with thick horizontal strokes.
            for step in 0..OUTER_STEPS {
                let t = (step as f32 + 0.5) / OUTER_STEPS as f32;
                let w = flame_half_width(t) * half_width;
                if w <= 0.04 {
                    continue;
                }
                let center = Vec3::new(
                    base_x + axis.x * sway * t,
                    base_y + axis.y * sway * t,
                    base_z - height * t,
                );
                scene.lines.push(Line {
                    from: transform(center - axis * w),
                    to: transform(center + axis * w),
                    color: COLOR_FLAME_OUTER,
                    width: height / OUTER_STEPS as f32 * 1.35,
                    dashed: false,
                });
            }
            // Bright yellow core over the lower part of the flame.
            for step in 0..INNER_STEPS {
                let t = (step as f32 + 0.5) / INNER_STEPS as f32;
                let inner_t = t * 0.72;
                let w = flame_half_width(inner_t) * half_width * 0.55;
                if w <= 0.04 {
                    continue;
                }
                let center = Vec3::new(
                    base_x + axis.x * sway * inner_t,
                    base_y + axis.y * sway * inner_t,
                    base_z - 0.55 - height * inner_t,
                );
                scene.lines.push(Line {
                    from: transform(center - axis * w),
                    to: transform(center + axis * w),
                    color: COLOR_FLAME_CORE,
                    width: height * 0.72 / INNER_STEPS as f32 * 1.35,
                    dashed: false,
                });
            }
        }
    }
}

/// Blue arrows blowing upward towards the beaker bottom while cold air is blown.
fn add_cold_wind(
    scene: &mut Scene3D,
    transform: &impl Fn(Vec3) -> Vec3,
    intensity: f32,
    time: f32,
) {
    const ARROWS: usize = 10;
    let ring = BEAKER_RADIUS * 0.72;
    let speed = 0.42 + 0.30 * intensity;
    let length = 3.4 + 1.4 * intensity;
    let width = 0.48 + 0.12 * intensity;
    for i in 0..ARROWS {
        let theta = i as f32 / ARROWS as f32 * std::f32::consts::TAU + 0.2;
        let cycle = (time * speed + i as f32 * 0.37).rem_euclid(1.0);
        let base_z = -14.2 + cycle * 6.2;
        let (sin, cos) = theta.sin_cos();
        let radial = Vec3::new(cos, sin, 0.0);
        let tangent = Vec3::new(-sin, cos, 0.0);
        let start = radial * ring + Vec3::new(0.0, 0.0, base_z);
        let direction =
            (Vec3::new(0.0, 0.0, 1.0) - radial * 0.16).normalized_or(Vec3::new(0.0, 0.0, 1.0));
        let tip = start + direction * length;
        let wing_back = tip - direction * (length * 0.42);
        let wing_side = tangent * (length * 0.30);
        for (from, to) in [
            (start, tip),
            (tip, wing_back + wing_side),
            (tip, wing_back - wing_side),
        ] {
            scene.lines.push(Line {
                from: transform(from),
                to: transform(to),
                color: COLOR_WIND_LINE,
                width,
                dashed: false,
            });
        }
    }
}

fn add_beaker(scene: &mut Scene3D, transform: &impl Fn(Vec3) -> Vec3) {
    push_ring(scene, 0.0, COLOR_BEAKER, transform);
    push_ring(scene, BEAKER_HEIGHT, COLOR_LID, transform);
    for i in 0..8 {
        let angle = i as f32 / 8.0 * std::f32::consts::TAU;
        let (sin, cos) = angle.sin_cos();
        scene.lines.push(Line {
            from: transform(Vec3::new(BEAKER_RADIUS * cos, BEAKER_RADIUS * sin, 0.0)),
            to: transform(Vec3::new(
                BEAKER_RADIUS * cos,
                BEAKER_RADIUS * sin,
                BEAKER_HEIGHT,
            )),
            color: COLOR_BEAKER,
            width: BEAKER_LINE_WIDTH,
            dashed: false,
        });
    }
}

/// Translucent glass side wall + bottom disc on the unlit polygon channel so
/// the beaker reads as glass instead of a wireframe cage; the outline lines
/// from [`add_beaker`] stay on top as the crisp rim.
fn add_glass_walls(scene: &mut Scene3D, transform: &impl Fn(Vec3) -> Vec3) {
    let beaker = crate::glass::GlassCylinder {
        center_x: 0.0,
        center_y: 0.0,
        radius: BEAKER_RADIUS,
        z_bottom: 0.0,
        z_top: BEAKER_HEIGHT,
        sides: GLASS_SIDES,
    };
    crate::glass::push_glass_wall(scene, transform, &beaker, COLOR_GLASS_WALL);
    crate::glass::push_glass_bottom(
        scene,
        transform,
        &beaker,
        GLASS_BOTTOM_SEGMENTS,
        COLOR_GLASS_BOTTOM,
    );
}

fn push_ring(scene: &mut Scene3D, z: f32, color: Rgba, transform: &impl Fn(Vec3) -> Vec3) {
    const SEGMENTS: usize = 40;
    for i in 0..SEGMENTS {
        let a0 = i as f32 / SEGMENTS as f32 * std::f32::consts::TAU;
        let a1 = (i + 1) as f32 / SEGMENTS as f32 * std::f32::consts::TAU;
        let (s0, c0) = a0.sin_cos();
        let (s1, c1) = a1.sin_cos();
        scene.lines.push(Line {
            from: transform(Vec3::new(BEAKER_RADIUS * c0, BEAKER_RADIUS * s0, z)),
            to: transform(Vec3::new(BEAKER_RADIUS * c1, BEAKER_RADIUS * s1, z)),
            color,
            width: BEAKER_LINE_WIDTH,
            dashed: false,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::water::thermo::NUM_MOLECULES;
    use sci_core::{FIXED_DT, SimRunner};

    fn make_sim(seed: u64) -> WaterSim {
        let mut sim = WaterSim::new();
        sim.reset(seed);
        sim
    }

    fn set_heat(sim: &mut WaterSim, heat: f64) {
        let stored = sim
            .param_set_mut()
            .set(PARAM_HEAT, heat)
            .expect("heat param");
        assert!(stored.is_finite());
    }

    fn run(sim: &mut WaterSim, seconds: f64) {
        let steps = (seconds / FIXED_DT).round() as usize;
        for _ in 0..steps {
            sim.step(FIXED_DT);
        }
    }

    fn assert_state_valid(sim: &WaterSim) {
        assert!(sim.orientation.is_finite(), "non-finite orientation");
        let up = sim.orientation.rotate_vec(Vec3::new(0.0, 0.0, 1.0));
        assert!(
            (up.length() - 1.0).abs() < 1e-3,
            "orientation is not unit length: {}",
            up.length()
        );
        let tilt = up.z.clamp(-1.0, 1.0).acos();
        assert!(
            tilt.is_finite() && tilt <= std::f32::consts::PI + 1e-3,
            "tilt out of range: {tilt}"
        );
        let target = ThermoState::from_q(sim.q).counts(sim.molecules.len());
        assert_eq!(
            sim.phase_counts(),
            target,
            "phase counts must track thermodynamics"
        );
        let mut sites = std::collections::HashSet::new();
        for mol in &sim.molecules {
            assert!(mol.pos.is_finite(), "non-finite position");
            assert!(mol.vel.is_finite(), "non-finite velocity");
            assert!(mol.dirs.iter().all(|d| d.is_finite()), "non-finite dirs");
            let r = (mol.pos.x * mol.pos.x + mol.pos.y * mol.pos.y).sqrt();
            assert!(
                r <= MOLECULE_RADIUS_LIMIT + 0.05,
                "molecule escaped radially: {r}"
            );
            assert!(
                mol.pos.z >= BASE_Z - 0.05 && mol.pos.z <= LID_Z + 0.05,
                "molecule escaped vertically: {}",
                mol.pos.z
            );
            match mol.phase {
                Phase::Solid => {
                    let site = mol.site.expect("solid molecule must own a site");
                    assert!(site < sim.sites.len());
                    assert!(sites.insert(site), "duplicate lattice site {site}");
                }
                Phase::Liquid | Phase::Gas => assert!(mol.site.is_none()),
            }
        }
    }

    fn readout<'a>(output: &'a SimOutput, label: &str) -> &'a str {
        output
            .readouts
            .iter()
            .find(|r| r.label == label)
            .map_or("", |r| r.value.as_str())
    }

    #[test]
    fn initial_state_is_ice_at_minus_15() {
        let sim = make_sim(42);
        assert_eq!(sim.molecules.len(), NUM_MOLECULES);
        let counts = sim.phase_counts();
        assert_eq!(
            counts,
            PhaseCounts {
                solid: NUM_MOLECULES,
                liquid: 0,
                gas: 0
            }
        );
        let output = sim.output();
        assert_eq!(output.scene.spheres.len(), 3 * NUM_MOLECULES);
        assert_eq!(
            output
                .scene
                .spheres
                .iter()
                .filter(|s| s.color == COLOR_OXYGEN)
                .count(),
            NUM_MOLECULES
        );
        assert_eq!(
            output
                .scene
                .spheres
                .iter()
                .filter(|s| s.color == COLOR_HYDROGEN)
                .count(),
            2 * NUM_MOLECULES
        );
        let bond_lines = output
            .scene
            .lines
            .iter()
            .filter(|l| l.color == COLOR_BOND)
            .count();
        assert_eq!(
            bond_lines,
            2 * NUM_MOLECULES,
            "two covalent bonds per molecule"
        );
        assert!(
            output.scene.lines.iter().all(|l| !l.dashed),
            "no crystal wireframe lines"
        );
        assert!(readout(&output, "温度 (temperature)").starts_with("-15.0"));
        assert!(readout(&output, "状态").contains("固态"));
        assert!(
            readout(
                &output,
                "分子数（冰 · 水 · 气） (molecules: ice · water · gas)"
            )
            .starts_with("1600 · 0 · 0")
        );
        let mut sites = std::collections::HashSet::new();
        for mol in &sim.molecules {
            assert_eq!(mol.phase, Phase::Solid);
            assert!(sites.insert(mol.site.expect("site")));
        }
        let chart = output.chart.expect("chart");
        assert_eq!(chart.series[0].points.len(), 1);
        assert_eq!(chart.reference_lines.len(), 3);
        assert_eq!(chart.y_range, Some((-290.0, 150.0)));
        let histogram = output.histogram.expect("speed histogram");
        assert_eq!(histogram.bins.len(), SPEED_HIST_BINS);
        assert_eq!(histogram.curves.len(), 1);
        assert!(histogram.title.contains("速率"));

        let inset = output.inset.expect("crystal demo inset in ice");
        assert!(inset.title.contains("晶体"));
        assert!(inset.caption.contains("六边形"));
        assert_eq!(inset.scene.spheres.len(), 3 * sim.crystal_sites.len());
        assert_eq!(
            inset
                .scene
                .spheres
                .iter()
                .filter(|s| s.color == COLOR_OXYGEN)
                .count(),
            sim.crystal_sites.len()
        );
        assert_eq!(
            inset
                .scene
                .lines
                .iter()
                .filter(|l| l.color == COLOR_CRYSTAL_BOND)
                .count(),
            sim.crystal_pairs.len()
        );
    }

    #[test]
    fn heating_melts_through_the_zero_plateau() {
        let mut sim = make_sim(7);
        set_heat(&mut sim, 1.0);
        run(&mut sim, 5.0);
        let state = ThermoState::from_q(sim.q);
        assert!(
            (state.temperature_c - 0.0).abs() < 1e-9,
            "should be on melting plateau"
        );
        let counts = sim.phase_counts();
        assert!(
            counts.solid > 0 && counts.liquid > 0,
            "mixed phase expected: {counts:?}"
        );
        let melting_output = sim.output();
        assert!(readout(&melting_output, "状态").contains("熔化中"));
        assert!(
            melting_output.inset.is_some(),
            "crystal inset visible while ice is melting"
        );
        assert_state_valid(&sim);
        run(&mut sim, 3.0);
        let state = ThermoState::from_q(sim.q);
        assert!(state.temperature_c > 0.0);
        let counts = sim.phase_counts();
        assert_eq!(counts.solid, 0);
        assert_eq!(counts.liquid, NUM_MOLECULES);
        assert!(sim.output().inset.is_none(), "no crystal inset in liquid");
        assert_state_valid(&sim);
    }

    #[test]
    fn full_cycle_boils_condenses_and_refreezes() {
        let mut sim = make_sim(11);
        set_heat(&mut sim, 1.0);
        run(&mut sim, 70.0);
        let counts = sim.phase_counts();
        assert_eq!(
            counts,
            PhaseCounts {
                solid: 0,
                liquid: 0,
                gas: NUM_MOLECULES
            }
        );
        assert_eq!(sim.q, super::super::thermo::Q_MAX);
        assert_state_valid(&sim);
        let output = sim.output();
        assert!(readout(&output, "状态").contains("气态"));
        assert!(output.scene.lines.iter().all(|l| !l.dashed));
        assert!(output.inset.is_none(), "no crystal inset in gas");
        let chart = output.chart.expect("chart");
        let plateau_points = chart.series[0]
            .points
            .iter()
            .filter(|p| (p[1] - 100.0).abs() < 1e-9)
            .count();
        assert!(
            plateau_points > 300,
            "boiling plateau should span many samples: {plateau_points}"
        );
        assert!(chart.series[0].points.len() <= HISTORY_MAX_POINTS);

        // Boiling fraction actually passed through a mixed liquid/gas state.
        set_heat(&mut sim, -1.0);
        run(&mut sim, 10.0);
        let state = ThermoState::from_q(sim.q);
        assert!((state.temperature_c - 100.0).abs() < 1e-9);
        let counts = sim.phase_counts();
        assert!(
            counts.gas > 0 && counts.liquid > 0,
            "condensing should be mixed: {counts:?}"
        );
        assert!(readout(&sim.output(), "状态").contains("凝结中"));
        assert_state_valid(&sim);

        run(&mut sim, 65.0);
        assert_eq!(sim.q, 0.0);
        let counts = sim.phase_counts();
        assert_eq!(
            counts,
            PhaseCounts {
                solid: NUM_MOLECULES,
                liquid: 0,
                gas: 0
            }
        );
        assert_state_valid(&sim);

        // Frozen molecules settle back onto their distinct lattice sites.
        set_heat(&mut sim, 0.0);
        run(&mut sim, 5.0);
        let mut sites = std::collections::HashSet::new();
        for mol in &sim.molecules {
            let site_index = mol.site.expect("solid owns a site");
            assert!(sites.insert(site_index));
            let site = &sim.sites[site_index];
            let distance = (mol.pos - site.position).length();
            assert!(distance < 1.5, "molecule not back on lattice: {distance}");
        }
        let final_output = sim.output();
        assert_eq!(final_output.scene.spheres.len(), 3 * NUM_MOLECULES);
        assert!(final_output.scene.lines.iter().all(|l| !l.dashed));
        assert!(final_output.inset.is_some(), "crystal inset returns in ice");
    }

    #[test]
    fn cooling_direction_reports_freezing_and_condensing() {
        let mut sim = make_sim(3);
        set_heat(&mut sim, 1.0);
        run(&mut sim, 70.0);
        set_heat(&mut sim, -1.0);
        run(&mut sim, 60.0);
        // Q = Q_MAX - 52*60 = 9.7 -> just below initial heat, ice state at ~ -15.4 °C.
        let state = ThermoState::from_q(sim.q);
        assert!(state.temperature_c < 0.0);
        assert_state_valid(&sim);

        // Hit the freezing plateau exactly: Q_ICE_WARM + 0.5 * L_FUSION.
        let target = super::super::thermo::Q_ICE_WARM + 0.5 * super::super::thermo::L_FUSION;
        sim.q = target;
        set_heat(&mut sim, -0.2);
        run(&mut sim, 1.0);
        let counts = sim.phase_counts();
        assert!(counts.solid > 0 && counts.liquid > 0);
        assert!(readout(&sim.output(), "状态").contains("凝固中"));
        assert_state_valid(&sim);
    }

    #[test]
    fn extreme_clamps_and_direction_reversal_are_safe() {
        let mut sim = make_sim(5);
        set_heat(&mut sim, 100.0);
        assert_eq!(sim.param_set().get(PARAM_HEAT), Some(1.0));
        run(&mut sim, 80.0);
        assert_eq!(sim.q, super::super::thermo::Q_MAX);
        assert_eq!(sim.phase_counts().gas, NUM_MOLECULES);
        // Keep heating at the clamp; nothing may break.
        run(&mut sim, 2.0);
        assert_state_valid(&sim);

        let mut sim = make_sim(6);
        set_heat(&mut sim, -1.0);
        run(&mut sim, 80.0);
        assert_eq!(sim.q, 0.0);
        assert_eq!(sim.phase_counts().solid, NUM_MOLECULES);
        run(&mut sim, 2.0);
        assert_state_valid(&sim);

        // Reverse mid-melt.
        let mut sim = make_sim(8);
        set_heat(&mut sim, 1.0);
        run(&mut sim, 5.0);
        set_heat(&mut sim, -1.0);
        run(&mut sim, 1.0);
        assert!(sim.phase_counts().solid > 0 && sim.phase_counts().liquid > 0);
        assert_state_valid(&sim);
    }

    #[test]
    fn simulation_is_deterministic_for_a_seed() {
        let mut a = make_sim(1234);
        let mut b = make_sim(1234);
        let mut c = make_sim(4321);
        for s in [&mut a, &mut b, &mut c] {
            set_heat(s, 1.0);
            run(s, 5.0);
        }
        assert_eq!(a.molecules, b.molecules);
        assert_ne!(a.molecules, c.molecules);
        assert_eq!(a.output(), b.output());
    }

    #[test]
    fn long_random_run_stays_valid_and_bounded() {
        let mut sim = make_sim(99);
        let mut rng = SimRng::from_seed(2026);
        let right = Vec3::new(1.0, 0.0, 0.0);
        let forward = Vec3::new(0.0, 1.0, 0.0);
        for step in 0..30_000 {
            if step % 240 == 0 {
                let heat = rng.range(-1.0, 1.0);
                set_heat(&mut sim, heat);
                let dx = rng.range(-80.0, 80.0) as f32;
                let dy = rng.range(-80.0, 80.0) as f32;
                sim.drag([dx, dy], right, forward);
                if rng.unit() < 0.1 {
                    sim.reset_interaction();
                }
            }
            sim.step(FIXED_DT);
            if step % 500 == 0 {
                assert_state_valid(&sim);
            }
        }
        assert_state_valid(&sim);
    }

    #[test]
    fn upside_down_liquid_pools_on_lid_while_solid_stays_anchored() {
        let right = Vec3::new(1.0, 0.0, 0.0);
        let forward = Vec3::new(0.0, 1.0, 0.0);
        let flip = |sim: &mut WaterSim| {
            let step_px = (std::f32::consts::FRAC_PI_2 / TILT_RADIANS_PER_POINT) / 2.0;
            for _ in 0..4 {
                sim.drag([step_px, 0.0], right, forward);
            }
            let up = sim.orientation.rotate_vec(Vec3::new(0.0, 0.0, 1.0));
            assert!(up.z < -0.98, "expected upside down, got {up:?}");
        };

        // Solid ice stays anchored to the lattice even when the beaker is upside down.
        let mut ice = make_sim(7);
        flip(&mut ice);
        set_heat(&mut ice, 0.0);
        run(&mut ice, 5.0);
        assert_state_valid(&ice);
        for mol in &ice.molecules {
            let site = &ice.sites[mol.site.expect("solid site")];
            assert!(
                (mol.pos - site.position).length() < 1.0,
                "upside-down solid drifted off its lattice site"
            );
        }

        // Liquid water melts upright, then the flipped beaker makes it fall onto the lid.
        let mut sim = make_sim(11);
        set_heat(&mut sim, 1.0);
        run(&mut sim, 10.0);
        assert_eq!(sim.phase_counts().liquid, NUM_MOLECULES);
        let temperature_before = ThermoState::from_q(sim.q).temperature_c;
        flip(&mut sim);
        set_heat(&mut sim, 0.0);
        run(&mut sim, 9.0);
        assert_state_valid(&sim);
        assert_eq!(sim.phase_counts().liquid, NUM_MOLECULES);
        let mean_z =
            sim.molecules.iter().map(|m| m.pos.z).sum::<f32>() / sim.molecules.len() as f32;
        assert!(
            mean_z > 45.0,
            "liquid should pool against the lid (local +z): mean_z={mean_z}"
        );
        let min_z = sim
            .molecules
            .iter()
            .map(|m| m.pos.z)
            .fold(f32::INFINITY, f32::min);
        assert!(
            min_z > 24.0,
            "liquid should be pooled at the lid: min_z={min_z}"
        );
        let temperature_after = ThermoState::from_q(sim.q).temperature_c;
        assert!((temperature_after - temperature_before).abs() < 1e-9);

        // In world space the pooled liquid (local top) sits near the bottom of
        // the inverted beaker (pivot z = 36).
        let output = sim.output();
        let oxygens: Vec<Vec3> = output
            .scene
            .spheres
            .iter()
            .filter(|s| s.color == COLOR_OXYGEN)
            .map(|s| s.center)
            .collect();
        assert_eq!(oxygens.len(), NUM_MOLECULES);
        let rendered_mean_z = oxygens.iter().map(|p| p.z).sum::<f32>() / oxygens.len() as f32;
        assert!(
            rendered_mean_z < 25.0,
            "rendered upside-down liquid should sit low in world space: {rendered_mean_z}"
        );
    }

    #[test]
    fn freezing_highlights_new_crystal_molecules_without_wireframe_lines() {
        let mut sim = make_sim(17);
        set_heat(&mut sim, 1.0);
        run(&mut sim, 10.0); // fully liquid at ~37 °C
        assert_eq!(sim.phase_counts().liquid, NUM_MOLECULES);
        assert!(sim.molecules.iter().all(|mol| mol.freeze_glow == 0.0));
        assert!(sim.output().scene.lines.iter().all(|l| !l.dashed));

        // Cool for 6 s: ~3 s to reach 0 °C plus ~3 s of freezing.
        set_heat(&mut sim, -1.0);
        run(&mut sim, 6.0);
        let counts = sim.phase_counts();
        assert!(
            counts.solid > 10 && counts.liquid > 0,
            "should be mid-freeze: {counts:?}"
        );
        let glowing = sim
            .molecules
            .iter()
            .filter(|mol| mol.freeze_glow > 0.3)
            .count();
        assert!(glowing > 0, "newly frozen molecules should glow");
        let output = sim.output();
        assert!(
            output.scene.lines.iter().all(|l| !l.dashed),
            "crystal structure is shown by the molecules, not by wireframe lines"
        );
        let max_oxygen_radius = output
            .scene
            .spheres
            .iter()
            .filter(|s| s.color == COLOR_OXYGEN)
            .map(|s| s.radius)
            .fold(0.0_f32, f32::max);
        assert!(
            max_oxygen_radius > O_DISPLAY_RADIUS * 1.05,
            "glowing molecules should pop slightly: {max_oxygen_radius}"
        );
        let max_hydrogen_radius = output
            .scene
            .spheres
            .iter()
            .filter(|s| s.color == COLOR_HYDROGEN)
            .map(|s| s.radius)
            .fold(0.0_f32, f32::max);
        assert!(max_hydrogen_radius > H_DISPLAY_RADIUS * 1.05);
        assert_state_valid(&sim);

        // Finish freezing and idle: the glow fades back to normal sphere sizes.
        run(&mut sim, 4.0);
        set_heat(&mut sim, 0.0);
        run(&mut sim, 3.0);
        assert_eq!(sim.phase_counts().solid, NUM_MOLECULES);
        assert!(
            sim.molecules.iter().all(|mol| mol.freeze_glow < 0.05),
            "freeze glow should decay after freezing"
        );
        let output = sim.output();
        let max_oxygen_radius = output
            .scene
            .spheres
            .iter()
            .filter(|s| s.color == COLOR_OXYGEN)
            .map(|s| s.radius)
            .fold(0.0_f32, f32::max);
        assert!((max_oxygen_radius - O_DISPLAY_RADIUS).abs() < 1e-3);
    }

    #[test]
    fn crystal_inset_is_static_and_only_shows_with_ice() {
        let mut sim = make_sim(5);
        set_heat(&mut sim, 0.0);
        run(&mut sim, 0.3);
        let first = sim.output().inset.expect("ice has crystal inset");
        run(&mut sim, 0.4);
        let second = sim.output().inset.expect("ice has crystal inset");
        assert_eq!(
            first, second,
            "the demo crystal is static (rotated by the user)"
        );

        // Melting everything hides the inset; freezing brings it back.
        set_heat(&mut sim, 1.0);
        run(&mut sim, 9.0);
        assert_eq!(sim.phase_counts().liquid, NUM_MOLECULES);
        assert!(sim.output().inset.is_none());
        set_heat(&mut sim, -1.0);
        run(&mut sim, 6.0);
        assert!(sim.phase_counts().solid > 0);
        assert!(sim.output().inset.is_some());
    }

    #[test]
    fn quaternion_rotations_are_consistent() {
        let z = Vec3::new(0.0, 0.0, 1.0);
        assert_eq!(Quat::IDENTITY.rotate_vec(z), z);

        let quarter = Quat::from_axis_angle(z, std::f32::consts::FRAC_PI_2);
        let rotated = quarter.rotate_vec(Vec3::new(1.0, 0.0, 0.0));
        assert!(
            rotated.x.abs() < 1e-5 && (rotated.y - 1.0).abs() < 1e-5,
            "{rotated:?}"
        );

        let lean = Quat::from_axis_angle(Vec3::new(0.0, 1.0, 0.0), 0.5);
        let expected = Vec3::new(0.5_f32.sin(), 0.0, 0.5_f32.cos());
        let actual = lean.rotate_vec(z);
        assert!((actual - expected).length() < 1e-5, "{actual:?}");

        let round_trip = lean
            .conjugate()
            .rotate_vec(lean.rotate_vec(Vec3::new(1.0, 2.0, 3.0)));
        assert!((round_trip - Vec3::new(1.0, 2.0, 3.0)).length() < 1e-4);

        let combined = lean.mul(quarter);
        let via_combined = combined.rotate_vec(Vec3::new(1.0, 0.0, 0.0));
        let via_steps = lean.rotate_vec(quarter.rotate_vec(Vec3::new(1.0, 0.0, 0.0)));
        assert!((via_combined - via_steps).length() < 1e-5);

        let half_turn = Quat::from_axis_angle(Vec3::new(0.0, 1.0, 0.0), std::f32::consts::PI);
        let flipped = half_turn.rotate_vec(z);
        assert!(flipped.z < -0.999 && flipped.x.abs() < 1e-4, "{flipped:?}");

        let bad = Quat {
            w: f32::NAN,
            x: 0.0,
            y: 0.0,
            z: 0.0,
        }
        .normalized_or_identity();
        assert_eq!(bad, Quat::IDENTITY);
    }

    #[test]
    fn drag_tilts_beaker_and_can_turn_it_upside_down() {
        let right = Vec3::new(1.0, 0.0, 0.0);
        let forward = Vec3::new(0.0, 1.0, 0.0);
        let mut sim = make_sim(1);
        let up = |sim: &WaterSim| sim.orientation.rotate_vec(Vec3::new(0.0, 0.0, 1.0));

        // Dragging right tilts the top of the beaker toward camera-right (+x).
        sim.drag([100.0, 0.0], right, forward);
        let tilted = up(&sim);
        assert!(tilted.x > 0.2 && tilted.z > 0.9, "{tilted:?}");
        assert!(
            (sim.tilt_radians() - 100.0 * TILT_RADIANS_PER_POINT).abs() < 1e-3,
            "horizontal drag should tilt by exactly drag_px * sensitivity"
        );
        let tilt_text = readout(&sim.output(), "烧杯倾斜角 (beaker tilt angle)").to_owned();
        assert!(
            tilt_text.ends_with('°') && !tilt_text.starts_with('0'),
            "{tilt_text}"
        );

        // Dragging down tilts the top toward the viewer (-y).
        sim.reset_interaction();
        sim.drag([0.0, 100.0], right, forward);
        let tilted = up(&sim);
        assert!(tilted.y < -0.1, "{tilted:?}");

        // Half a turn: four ~45° drags reach exactly 180° (upside down), and
        // another four bring the beaker back upright.
        let step_px = (std::f32::consts::FRAC_PI_2 / TILT_RADIANS_PER_POINT) / 2.0;
        sim.reset_interaction();
        for _ in 0..4 {
            sim.drag([step_px, 0.0], right, forward);
        }
        let flipped = up(&sim);
        assert!(
            flipped.z < -0.98,
            "beaker should be upside down: {flipped:?}"
        );
        assert!(sim.tilt_radians() > 3.0, "tilt={}", sim.tilt_radians());
        assert!(readout(&sim.output(), "烧杯倾斜角 (beaker tilt angle)").starts_with("180"));
        assert_state_valid(&sim);
        for _ in 0..4 {
            sim.drag([step_px, 0.0], right, forward);
        }
        assert!(up(&sim).z > 0.98, "beaker should be upright again");
        assert_state_valid(&sim);

        // Non-finite input is ignored.
        let before = sim.orientation;
        sim.drag([f32::NAN, 10.0], right, forward);
        sim.drag([10.0, 10.0], Vec3::new(f32::INFINITY, 0.0, 0.0), forward);
        assert_eq!(sim.orientation, before);

        // reset_interaction rights the beaker.
        sim.reset_interaction();
        assert_eq!(sim.orientation, Quat::IDENTITY);
        assert!(readout(&sim.output(), "烧杯倾斜角 (beaker tilt angle)").starts_with('0'));
    }

    #[test]
    fn tilted_liquid_flows_while_solid_stays_put() {
        let right = Vec3::new(1.0, 0.0, 0.0);
        let forward = Vec3::new(0.0, 1.0, 0.0);

        // Frozen ice: tilting the beaker does not make the crystal flow.
        let mut ice = make_sim(7);
        ice.drag([400.0, 0.0], right, forward); // ≈ 73° toward +x
        assert!(ice.orientation.rotate_vec(Vec3::new(0.0, 0.0, 1.0)).x > 0.8);
        set_heat(&mut ice, 0.0);
        run(&mut ice, 5.0);
        assert_state_valid(&ice);
        let mut mean_x = 0.0;
        for mol in &ice.molecules {
            let site = &ice.sites[mol.site.expect("solid site")];
            assert!(
                (mol.pos - site.position).length() < 1.0,
                "solid molecule drifted from its lattice site"
            );
            mean_x += mol.pos.x;
        }
        mean_x /= ice.molecules.len() as f32;
        assert!(mean_x.abs() < 0.3, "solid must not flow: mean_x={mean_x}");

        // Liquid water: tilted 60°, it flows toward the lower (+x) side.
        let mut sim = make_sim(11);
        set_heat(&mut sim, 1.0);
        run(&mut sim, 10.0);
        assert_eq!(sim.phase_counts().liquid, NUM_MOLECULES);
        let temperature_before = ThermoState::from_q(sim.q).temperature_c;
        sim.drag([400.0, 0.0], right, forward);
        set_heat(&mut sim, 0.0);
        run(&mut sim, 4.0);
        assert_state_valid(&sim);
        assert_eq!(sim.phase_counts().liquid, NUM_MOLECULES);
        let mean_x =
            sim.molecules.iter().map(|m| m.pos.x).sum::<f32>() / sim.molecules.len() as f32;
        assert!(
            mean_x > 1.5,
            "liquid should pool on the lower +x side: mean_x={mean_x}"
        );
        let temperature_after = ThermoState::from_q(sim.q).temperature_c;
        assert!(
            (temperature_after - temperature_before).abs() < 1e-9,
            "tilting must not change temperature"
        );

        // The rendered scene is rotated with the beaker: because the beaker
        // pivots around its middle, the pooled liquid (local +x, low z) ends up
        // on the lower-left side in world space, and every atom stays inside
        // the tilted container.
        let output = sim.output();
        let oxygens: Vec<Vec3> = output
            .scene
            .spheres
            .iter()
            .filter(|s| s.color == COLOR_OXYGEN)
            .map(|s| s.center)
            .collect();
        assert_eq!(oxygens.len(), NUM_MOLECULES);
        let rendered_mean_x = oxygens.iter().map(|p| p.x).sum::<f32>() / oxygens.len() as f32;
        assert!(
            rendered_mean_x < -5.0,
            "rendered liquid not rotated with the beaker: {rendered_mean_x}"
        );
        for point in &oxygens {
            let local = sim
                .orientation
                .conjugate()
                .rotate_vec(*point - BEAKER_PIVOT)
                + BEAKER_PIVOT;
            let r = (local.x * local.x + local.y * local.y).sqrt();
            assert!(r <= MOLECULE_RADIUS_LIMIT + 0.05);
            assert!(local.z >= BASE_Z - 0.05 && local.z <= LID_Z + 0.05);
        }

        sim.reset_interaction();
        assert_eq!(sim.orientation, Quat::IDENTITY);
        assert!(readout(&sim.output(), "烧杯倾斜角 (beaker tilt angle)").starts_with('0'));
    }

    #[test]
    fn runner_drives_the_simulation_through_the_catalog_factory() {
        let descriptor = super::super::descriptor();
        let mut runner = SimRunner::new((descriptor.factory)(), 77);
        assert!(runner.sim_mut().param_set_mut().set("heat", 1.0).is_ok());
        for _ in 0..300 {
            runner.advance(1.0 / 60.0);
        }
        assert!(runner.sim_time() > 4.9);
        let output = runner.sim().output();
        let oxygen_count = output
            .scene
            .spheres
            .iter()
            .filter(|s| s.color == COLOR_OXYGEN)
            .count();
        assert_eq!(oxygen_count, NUM_MOLECULES);
        assert!(output.scene.spheres.len() >= 3 * NUM_MOLECULES);
        assert!(output.chart.is_some());
        assert_eq!(output.readouts.len(), 5);
    }

    fn solid_rms_offset(sim: &WaterSim) -> f32 {
        let mut sum = 0.0;
        let mut count = 0usize;
        for mol in &sim.molecules {
            if let Some(site) = mol.site.and_then(|index| sim.sites.get(index)) {
                let distance = (mol.pos - site.position).length();
                sum += distance * distance;
                count += 1;
            }
        }
        if count == 0 {
            0.0
        } else {
            (sum / count as f32).sqrt()
        }
    }

    #[test]
    fn cooling_reaches_absolute_zero_and_motion_stops() {
        let mut sim = make_sim(21);
        set_heat(&mut sim, 0.0);
        run(&mut sim, 1.0);
        let vibration_at_minus_15 = solid_rms_offset(&sim);
        assert!(
            vibration_at_minus_15 > 0.05,
            "ice should vibrate at -15 °C: {vibration_at_minus_15}"
        );

        set_heat(&mut sim, -1.0);
        run(&mut sim, 12.0); // ~10.4 s are needed to reach Q = 0
        assert_eq!(sim.q, 0.0);
        let state = ThermoState::from_q(sim.q);
        assert!((state.temperature_c - T_MIN_C).abs() < 1e-9);
        assert_eq!(sim.phase_counts().solid, NUM_MOLECULES);
        let output = sim.output();
        assert_eq!(readout(&output, "温度 (temperature)"), "-273.15 °C");
        assert!(readout(&output, "状态").contains("绝对零度"));
        assert_state_valid(&sim);

        // With no heat exchange, the zero-temperature motion decays to a stop.
        set_heat(&mut sim, 0.0);
        run(&mut sim, 3.0);
        let vibration_at_zero = solid_rms_offset(&sim);
        let max_speed = sim
            .molecules
            .iter()
            .map(|mol| mol.vel.length())
            .fold(0.0_f32, f32::max);
        assert!(
            vibration_at_zero < 0.05,
            "motion should vanish at absolute zero: rms={vibration_at_zero}"
        );
        assert!(
            max_speed < 0.05,
            "velocities should vanish at absolute zero: {max_speed}"
        );
        assert_state_valid(&sim);

        // Heating back up restores thermal motion (temperature remains monotonic).
        set_heat(&mut sim, 1.0);
        run(&mut sim, 1.0);
        let state = ThermoState::from_q(sim.q);
        assert!(state.temperature_c > -273.15);
    }

    #[test]
    fn heat_source_visuals_use_flame_art_and_blue_arrows() {
        let mut sim = make_sim(31);
        let base_spheres = 3 * NUM_MOLECULES;
        let base_lines = 2 * NUM_MOLECULES; // covalent O–H bonds
        let flame_colors = [COLOR_FLAME_OUTER, COLOR_FLAME_CORE];

        // Heat off: only molecules and the glass beaker are drawn.
        let output = sim.output();
        assert_eq!(output.scene.spheres.len(), base_spheres);
        assert!(output.scene.lines.len() > base_lines);

        // Heating: orange/yellow flame shapes appear below the beaker.
        set_heat(&mut sim, 0.8);
        run(&mut sim, 0.2);
        let warm = sim.output();
        assert_eq!(
            warm.scene.spheres.len(),
            base_spheres,
            "fire must not add sphere primitives"
        );
        let flame_lines = warm
            .scene
            .lines
            .iter()
            .filter(|l| flame_colors.contains(&l.color))
            .count();
        assert!(
            flame_lines >= 200,
            "flame art expected, found {flame_lines}"
        );
        for color in flame_colors {
            assert!(
                warm.scene.lines.iter().any(|l| l.color == color),
                "flame colour {color:?} missing"
            );
        }
        assert!(
            warm.scene.lines.iter().all(|l| l.color != COLOR_WIND_LINE),
            "no cold wind while heating"
        );
        let min_z = warm
            .scene
            .lines
            .iter()
            .filter(|l| flame_colors.contains(&l.color))
            .map(|l| l.from.z.min(l.to.z))
            .fold(f32::INFINITY, f32::min);
        let max_z = warm
            .scene
            .lines
            .iter()
            .filter(|l| flame_colors.contains(&l.color))
            .map(|l| l.from.z.max(l.to.z))
            .fold(f32::NEG_INFINITY, f32::max);
        assert!(
            min_z < -4.0 && max_z < 0.0,
            "flames should sit below the beaker: {min_z}..{max_z}"
        );

        // Animation: the flame picture changes over time.
        let snapshot_a = warm.clone();
        run(&mut sim, 0.25);
        let snapshot_b = sim.output();
        assert_ne!(snapshot_a, snapshot_b);

        // Cooling: blue arrows appear, no spheres are added and no flames remain.
        set_heat(&mut sim, -0.8);
        run(&mut sim, 0.2);
        let cold = sim.output();
        assert_eq!(
            cold.scene.spheres.len(),
            base_spheres,
            "cold wind must not add sphere primitives"
        );
        assert!(
            cold.scene
                .lines
                .iter()
                .all(|l| !flame_colors.contains(&l.color)),
            "no flames while cooling"
        );
        let wind_lines = cold
            .scene
            .lines
            .iter()
            .filter(|l| l.color == COLOR_WIND_LINE)
            .count();
        assert!(wind_lines >= 24, "blue wind arrows expected: {wind_lines}");
        let min_z = cold
            .scene
            .lines
            .iter()
            .filter(|l| l.color == COLOR_WIND_LINE)
            .map(|l| l.from.z.min(l.to.z))
            .fold(f32::INFINITY, f32::min);
        assert!(
            min_z < -8.0,
            "wind arrows should start below the beaker: {min_z}"
        );

        // Heat off again: the visuals disappear.
        set_heat(&mut sim, 0.0);
        let neutral = sim.output();
        assert_eq!(neutral.scene.spheres.len(), base_spheres);
        assert!(
            neutral
                .scene
                .lines
                .iter()
                .all(|l| { l.color != COLOR_WIND_LINE && !flame_colors.contains(&l.color) })
        );
    }

    fn histogram_tv_and_moments(sim: &WaterSim) -> (f64, f64, f64, f64) {
        let state = ThermoState::from_q(sim.q);
        let histogram = speed_histogram(&sim.molecules, &state);
        let sigma = f64::from(true_thermal_sigma(temperature_kelvin(state.temperature_c)));
        let n = sim.molecules.len() as f64;
        let mean_speed = sim
            .molecules
            .iter()
            .map(|m| f64::from(m.vel.length()) / f64::from(display_speed_scale(m.phase)))
            .sum::<f64>()
            / n;
        let mean_v2 = sim
            .molecules
            .iter()
            .map(|m| {
                let scale = f64::from(display_speed_scale(m.phase));
                f64::from(m.vel.length_squared()) / (scale * scale)
            })
            .sum::<f64>()
            / n;
        let tv = histogram
            .bins
            .iter()
            .zip(histogram.curves.first().map_or(&[][..], |c| &c.points))
            .map(|(bin, point)| (bin.value - point[1]).abs())
            .sum::<f64>()
            / 200.0;
        (sigma, mean_speed, mean_v2.sqrt(), tv)
    }

    #[test]
    fn speed_distribution_follows_maxwell_boltzmann() {
        // σ(T) scales as √T and vanishes at absolute zero; displayed motion is 1/10.
        assert!((true_thermal_sigma(373.15) - THERMAL_SIGMA_REF).abs() < 1e-5);
        assert!((thermal_sigma(373.15) - THERMAL_SIGMA_REF * DISPLAY_SPEED_SCALE).abs() < 1e-6);
        assert!(
            (gas_thermal_sigma(373.15) - THERMAL_SIGMA_REF * GAS_DISPLAY_SPEED_SCALE).abs() < 1e-6
        );
        assert!(gas_thermal_sigma(373.15) > 4.0 * thermal_sigma(373.15));
        assert!((true_thermal_sigma(0.0)).abs() < 1e-6);
        assert!((thermal_sigma(0.0)).abs() < 1e-6);
        let ratio = true_thermal_sigma(293.15) / true_thermal_sigma(373.15);
        assert!((ratio - (293.15_f32 / 373.15).sqrt()).abs() < 1e-5);
        // Theoretical bin percentages integrate to ~100% over 0..40 Å/s.
        let sigma = 8.0_f64;
        let bin_width = (SPEED_HIST_MAX - SPEED_HIST_MIN) / SPEED_HIST_BINS as f64;
        let theory_sum: f64 = (0..SPEED_HIST_BINS)
            .map(|i| {
                let lo = SPEED_HIST_MIN + i as f64 * bin_width;
                speed_bin_percent(lo, lo + bin_width, sigma)
            })
            .sum();
        assert!((theory_sum - 100.0).abs() < 0.01, "theory sum {theory_sum}");
        assert!(speed_bin_percent(0.0, bin_width, 0.0) == 100.0);
        assert!(speed_bin_percent(bin_width, 2.0 * bin_width, 0.0) == 0.0);

        // Solid ice at -15 °C: harmonic vibrations follow the same MB speed law.
        let mut ice = make_sim(42);
        run(&mut ice, 2.0);
        let (sigma, mean_speed, rms, tv) = histogram_tv_and_moments(&ice);
        let theory_mean = sigma * (8.0 / std::f64::consts::PI).sqrt();
        let theory_rms = sigma * 3.0_f64.sqrt();
        assert!(tv < 0.08, "ice histogram TV {tv}");
        assert!((mean_speed / theory_mean - 1.0).abs() < 0.08);
        assert!((rms / theory_rms - 1.0).abs() < 0.06);

        // Liquid water at ~37 °C: same check after the thermostat settles.
        let mut liquid = make_sim(7);
        set_heat(&mut liquid, 1.0);
        run(&mut liquid, 10.0);
        set_heat(&mut liquid, 0.0);
        run(&mut liquid, 4.0);
        let (sigma, mean_speed, rms, tv) = histogram_tv_and_moments(&liquid);
        let theory_mean = sigma * (8.0 / std::f64::consts::PI).sqrt();
        let theory_rms = sigma * 3.0_f64.sqrt();
        assert!(tv < 0.08, "liquid histogram TV {tv}");
        assert!((mean_speed / theory_mean - 1.0).abs() < 0.08);
        assert!((rms / theory_rms - 1.0).abs() < 0.06);

        // Gas at the top temperature (fully boiled, then held): MB speed law.
        let mut gas = make_sim(11);
        set_heat(&mut gas, 1.0);
        run(&mut gas, 70.0);
        set_heat(&mut gas, 0.0);
        run(&mut gas, 4.0);
        let (sigma, mean_speed, rms, tv) = histogram_tv_and_moments(&gas);
        let theory_mean = sigma * (8.0 / std::f64::consts::PI).sqrt();
        let theory_rms = sigma * 3.0_f64.sqrt();
        assert!(tv < 0.08, "gas histogram TV {tv}");
        assert!((mean_speed / theory_mean - 1.0).abs() < 0.08);
        assert!((rms / theory_rms - 1.0).abs() < 0.06);

        // The published histogram matches the same measured distribution.
        let output = gas.output();
        let histogram = output.histogram.expect("speed histogram");
        assert_eq!(histogram.bins.len(), SPEED_HIST_BINS);
        assert_eq!(histogram.curves.len(), 1);
        let total: f64 = histogram.bins.iter().map(|b| b.value).sum();
        assert!((total - 100.0).abs() < 1e-6, "percent sum {total}");
        assert!(
            histogram
                .bins
                .iter()
                .all(|b| b.lo.is_finite() && b.hi.is_finite() && b.value.is_finite())
        );
        assert_eq!(histogram.x_range, Some((SPEED_HIST_MIN, SPEED_HIST_MAX)));
        let (y_min, y_max) = histogram.y_range.expect("fixed y range");
        assert!(y_min == 0.0 && y_max > 20.0);
    }

    #[test]
    fn non_finite_heat_and_dt_are_ignored() {
        let mut sim = make_sim(1);
        let _ = sim.param_set_mut().set(PARAM_HEAT, f64::NAN);
        assert_eq!(sim.param_set().get(PARAM_HEAT), Some(0.0));
        let before = sim.q;
        sim.step(f64::NAN);
        sim.step(f64::INFINITY);
        sim.step(0.0);
        sim.step(-1.0);
        assert_eq!(sim.q, before);
        assert_eq!(sim.phase_counts().solid, NUM_MOLECULES);
    }

    #[test]
    fn refreezing_upside_down_forms_ice_at_the_lid_not_the_far_end() {
        let right = Vec3::new(1.0, 0.0, 0.0);
        let forward = Vec3::new(0.0, 1.0, 0.0);
        let mut sim = make_sim(23);
        // Melt upright, then flip the beaker upside down and let the liquid pool on the lid.
        set_heat(&mut sim, 1.0);
        run(&mut sim, 10.0);
        assert_eq!(sim.phase_counts().liquid, NUM_MOLECULES);
        let step_px = (std::f32::consts::FRAC_PI_2 / TILT_RADIANS_PER_POINT) / 2.0;
        for _ in 0..4 {
            sim.drag([step_px, 0.0], right, forward);
        }
        let up = sim.orientation.rotate_vec(Vec3::new(0.0, 0.0, 1.0));
        assert!(up.z < -0.98, "expected upside down: {up:?}");
        set_heat(&mut sim, 0.0);
        run(&mut sim, 9.0);
        let mean_liquid_z =
            sim.molecules.iter().map(|m| m.pos.z).sum::<f32>() / sim.molecules.len() as f32;
        assert!(
            mean_liquid_z > 45.0,
            "liquid pooled at lid: {mean_liquid_z}"
        );
        // Now cool until everything freezes.
        set_heat(&mut sim, -1.0);
        let mut guard = 0;
        while sim.phase_counts().solid < NUM_MOLECULES && guard < 4000 {
            sim.step(FIXED_DT);
            guard += 1;
        }
        assert_eq!(sim.phase_counts().solid, NUM_MOLECULES);
        // Let the newly frozen molecules settle onto the shifted lattice.
        set_heat(&mut sim, 0.0);
        run(&mut sim, 4.0);
        assert_state_valid(&sim);
        // The ice lattice now sits against the lid (local +z), near the pooled water,
        // instead of jumping to the original base lattice at the far end.
        let mean_solid_z =
            sim.molecules.iter().map(|m| m.pos.z).sum::<f32>() / sim.molecules.len() as f32;
        let min_solid_z = sim
            .molecules
            .iter()
            .map(|m| m.pos.z)
            .fold(f32::INFINITY, f32::min);
        assert!(
            mean_solid_z > 45.0 && min_solid_z > 25.0,
            "upside-down ice should form at the lid: mean z {mean_solid_z}, min z {min_solid_z}"
        );
        for mol in &sim.molecules {
            let site = &sim.sites[mol.site.expect("solid site")];
            let anchor = sim.solid_rotation.rotate_vec(site.position) + sim.solid_translation;
            assert!(
                (mol.pos - anchor).length() < 1.5,
                "upside-down solid should settle on the shifted lattice: {:?} vs {:?}",
                mol.pos,
                anchor
            );
        }
        // In world space the frozen ice is near the bottom of the inverted beaker,
        // not floating near the top.
        let output = sim.output();
        let oxygens: Vec<Vec3> = output
            .scene
            .spheres
            .iter()
            .filter(|s| s.color == COLOR_OXYGEN)
            .map(|s| s.center)
            .collect();
        let rendered_mean_z = oxygens.iter().map(|p| p.z).sum::<f32>() / oxygens.len() as f32;
        assert!(
            rendered_mean_z < 30.0,
            "upside-down ice should render low in world space: {rendered_mean_z}"
        );
    }

    #[test]
    fn beaker_has_translucent_glass_walls_and_ground_shadow() {
        let sim = make_sim(7);
        let output = sim.output();
        let walls = output
            .scene
            .unlit_polygons
            .iter()
            .filter(|poly| poly.color == COLOR_GLASS_WALL)
            .count();
        assert_eq!(walls, GLASS_SIDES, "translucent glass side wall quads");
        let bottom = output
            .scene
            .unlit_polygons
            .iter()
            .find(|poly| poly.color == COLOR_GLASS_BOTTOM)
            .expect("translucent glass bottom disc");
        assert_eq!(bottom.corners.len(), GLASS_BOTTOM_SEGMENTS);
        assert!(bottom.corners.iter().all(|corner| corner.z.abs() < 1e-4));
        assert_eq!(output.scene.shadows.len(), 1);
        let shadow = output.scene.shadows[0];
        assert_eq!(shadow.center, Vec3::new(0.0, 0.0, 0.0));
        assert!((shadow.radius_x - BEAKER_RADIUS * 1.02).abs() < 1e-4);
        assert!((shadow.radius_y - BEAKER_RADIUS * 1.02).abs() < 1e-4);
        assert_eq!(shadow.alpha, SHADOW_ALPHA);
    }
}
