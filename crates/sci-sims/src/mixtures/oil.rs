//! Left bottle: water and oil. Nonpolar oil chains do not mix with polar water.

use sci_core::{Line, Scene3D, SimRng, Sphere, Vec3};

use super::{
    BASE_Z, COLOR_OIL, COLOR_OIL_BOND, CONTAIN_RADIUS, GRAVITY, MAX_PAIR_ACCEL, OIL_BEAD_RADIUS,
    OIL_BEAD_SPACING, OIL_BOND_WIDTH, OIL_LIMIT, SHAKE_THERMAL_SPEED, SUBSTEPS, THERMAL_SPEED,
    WaterMolecule, confine_cylinder, langevin_step, random_disk_point, rotate_about_axis,
};

/// Number of water molecules in the oil/water bottle.
pub const N_WATER: usize = 440;
/// Number of oil molecules in the oil/water bottle.
pub const N_OIL: usize = 56;

const WATER_INIT_TOP: f32 = BASE_Z + 30.5;
const OIL_INIT_BOTTOM: f32 = BASE_Z + 32.5;
const OIL_INIT_TOP: f32 = BASE_Z + 48.0;

// Water–water: soft core + hydrogen-bond-like cohesion.
const R_REP_WW: f32 = 3.4;
const K_REP_WW: f32 = 3000.0;
const K_ATTR_WW: f32 = 34.0;
const R_ATTR_WW: f32 = 4.8;

// Oil–oil: larger soft core + weak van der Waals cohesion.
const R_REP_OO: f32 = 4.2;
const K_REP_OO: f32 = 2600.0;
const K_ATTR_OO: f32 = 30.0;
const R_ATTR_OO: f32 = 5.8;

// Water–oil: soft core + extra repulsion (they "dislike" each other).
const R_REP_WO: f32 = 3.7;
const K_REP_WO: f32 = 2800.0;
const K_SEP_WO: f32 = 24.0;
const R_ATTR_WO: f32 = 4.8;

// While the bottle is being shaken, shear breaks oil into droplets that get
// mixed into the water: the water–oil barrier and buoyancy are much weaker.
const R_REP_WO_SHAKE: f32 = 2.2;
const K_REP_WO_SHAKE: f32 = 800.0;
const K_ATTR_OO_SHAKE_FACTOR: f32 = 0.1;
const GRAVITY_OIL_SHAKE_FACTOR: f32 = 0.0;

// Oil is less dense than water: weaker gravity, plus upward buoyancy when
// water molecules are around/above it (so submerged oil rises to the surface).
// Oil is less dense than water: weaker gravity, plus an upward buoyancy force
// whenever the molecule is below the water surface (water is denser, so oil
// rises through it and floats on top).
const GRAVITY_OIL: f32 = 5.0;
const BUOYANCY_MAX: f32 = 60.0;
const BUOYANCY_MARGIN: f32 = 1.0;
const WATER_SURFACE_QUANTILE: f32 = 0.85;

const WALL_RESTITUTION: f32 = 0.25;
const MIX_CONTACT_RADIUS: f32 = 4.2;

/// One coarse-grained oil molecule: a short nonpolar chain.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OilMolecule {
    /// Centre position (world/local bottle coordinates).
    pub pos: Vec3,
    /// Velocity.
    pub vel: Vec3,
    /// Unit vector along the chain axis.
    pub dir: Vec3,
    pub spin_axis: Vec3,
    pub spin_speed: f32,
}

impl OilMolecule {
    fn new(pos: Vec3, rng: &mut SimRng) -> Self {
        Self {
            pos,
            vel: Vec3::ZERO,
            dir: rng.unit_vec3(),
            spin_axis: rng.unit_vec3(),
            spin_speed: rng.range(1.0, 3.0) as f32,
        }
    }

    fn rotate(&mut self, dt: f32) {
        let axis = self.spin_axis.normalized_or(Vec3::new(0.0, 0.0, 1.0));
        let angle = self.spin_speed * dt;
        if angle.is_finite() {
            self.dir =
                rotate_about_axis(self.dir, axis, angle).normalized_or(Vec3::new(1.0, 0.0, 0.0));
        }
    }
}

/// Particles and state of the oil/water bottle.
#[derive(Debug, Clone, PartialEq)]
pub struct OilBottle {
    /// Polar water molecules.
    pub waters: Vec<WaterMolecule>,
    /// Nonpolar oil molecules.
    pub oils: Vec<OilMolecule>,
}

impl OilBottle {
    /// Creates the initial layered state: water below, oil floating above it.
    pub fn new(rng: &mut SimRng) -> Self {
        let mut waters = Vec::with_capacity(N_WATER);
        for _ in 0..N_WATER {
            let mut pos = Vec3::new(0.0, 0.0, BASE_Z + 0.2);
            for _attempt in 0..800 {
                let (x, y) = random_disk_point(rng, CONTAIN_RADIUS);
                let z = rng.range(BASE_Z as f64 + 0.2, WATER_INIT_TOP as f64) as f32;
                pos = Vec3::new(x, y, z);
                if waters
                    .iter()
                    .all(|other: &WaterMolecule| (other.pos - pos).length_squared() >= 2.6 * 2.6)
                {
                    break;
                }
            }
            waters.push(WaterMolecule::new(pos, rng));
        }

        let mut oils = Vec::with_capacity(N_OIL);
        for _ in 0..N_OIL {
            let mut pos = Vec3::new(0.0, 0.0, OIL_INIT_BOTTOM);
            for _attempt in 0..800 {
                let (x, y) = random_disk_point(rng, OIL_LIMIT);
                let z = rng.range(OIL_INIT_BOTTOM as f64, OIL_INIT_TOP as f64) as f32;
                pos = Vec3::new(x, y, z);
                if oils
                    .iter()
                    .all(|other: &OilMolecule| (other.pos - pos).length_squared() >= 3.4 * 3.4)
                {
                    break;
                }
            }
            oils.push(OilMolecule::new(pos, rng));
        }
        Self { waters, oils }
    }

    /// Emulsifies the oil: droplets are broken up and scattered through the
    /// water column (a qualitative stand-in for vigorous shaking).
    pub fn emulsify(&mut self, rng: &mut SimRng, speed: f32) {
        for water in &mut self.waters {
            water.vel = rng.unit_vec3() * (rng.range(0.35, 1.0) as f32 * speed * 0.6);
        }
        let water_top = self.water_surface();
        let top = (water_top - 1.5).max(BASE_Z + 6.0);
        for index in 0..self.oils.len() {
            let mut best = self.oils[index].pos;
            let mut best_score = f32::NEG_INFINITY;
            for _attempt in 0..140 {
                let (x, y) = random_disk_point(rng, OIL_LIMIT);
                let z = rng.range(BASE_Z as f64 + 0.8, top as f64) as f32;
                let candidate = Vec3::new(x, y, z);
                let mut min_dist_sq = f32::INFINITY;
                for water in &self.waters {
                    min_dist_sq = min_dist_sq.min((water.pos - candidate).length_squared());
                }
                for (other_index, oil) in self.oils.iter().enumerate() {
                    if other_index == index {
                        continue;
                    }
                    min_dist_sq = min_dist_sq.min((oil.pos - candidate).length_squared());
                }
                if min_dist_sq > best_score {
                    best_score = min_dist_sq;
                    best = candidate;
                }
                if min_dist_sq > 1.5 * 1.5 {
                    break;
                }
            }
            self.oils[index].pos = best;
            self.oils[index].vel = rng.unit_vec3() * (rng.range(0.5, 1.0) as f32 * speed);
            self.oils[index].dir = rng.unit_vec3();
            self.oils[index].spin_speed = rng.range(1.5, 4.0) as f32;
        }
    }

    /// Advances the bottle by `dt` seconds. `shaking` raises the thermal motion;
    /// `slosh` is an extra oscillating lateral acceleration while shaking.
    pub fn step(&mut self, dt: f64, rng: &mut SimRng, shaking: bool, slosh: [f32; 2]) {
        let h = (dt / SUBSTEPS as f64) as f32;
        for _ in 0..SUBSTEPS {
            let water_surface = self.water_surface();
            self.integrate_substep(h, rng, shaking, slosh, water_surface);
        }
    }

    fn water_surface(&self) -> f32 {
        if self.waters.is_empty() {
            return BASE_Z;
        }
        let mut heights: Vec<f32> = self.waters.iter().map(|w| w.pos.z).collect();
        heights.sort_by(|a, b| a.total_cmp(b));
        let index = ((heights.len() - 1) as f32 * WATER_SURFACE_QUANTILE) as usize;
        heights.get(index).copied().unwrap_or(BASE_Z)
    }

    fn integrate_substep(
        &mut self,
        h: f32,
        rng: &mut SimRng,
        shaking: bool,
        slosh: [f32; 2],
        water_surface: f32,
    ) {
        let nw = self.waters.len();
        let no = self.oils.len();
        let mut accel_w = vec![Vec3::ZERO; nw];
        let mut accel_o = vec![Vec3::ZERO; no];

        // Water–water: repulsion + cohesion.
        for i in 0..nw {
            for j in (i + 1)..nw {
                let delta = self.waters[j].pos - self.waters[i].pos;
                let dist_sq = delta.length_squared();
                if !dist_sq.is_finite() || dist_sq >= R_ATTR_WW * R_ATTR_WW {
                    continue;
                }
                let dist = dist_sq.sqrt().max(0.05);
                let dir = delta * (1.0 / dist);
                let force = if dist < R_REP_WW {
                    -K_REP_WW * (R_REP_WW - dist)
                } else {
                    K_ATTR_WW * (R_ATTR_WW - dist) / (R_ATTR_WW - R_REP_WW)
                };
                let force = force.clamp(-MAX_PAIR_ACCEL, MAX_PAIR_ACCEL);
                accel_w[i] = accel_w[i] + dir * force;
                accel_w[j] = accel_w[j] - dir * force;
            }
        }

        // Oil–oil: repulsion + cohesion (shear weakens the cohesion while shaking).
        let k_attr_oo = if shaking {
            K_ATTR_OO * K_ATTR_OO_SHAKE_FACTOR
        } else {
            K_ATTR_OO
        };
        for i in 0..no {
            for j in (i + 1)..no {
                let delta = self.oils[j].pos - self.oils[i].pos;
                let dist_sq = delta.length_squared();
                if !dist_sq.is_finite() || dist_sq >= R_ATTR_OO * R_ATTR_OO {
                    continue;
                }
                let dist = dist_sq.sqrt().max(0.05);
                let dir = delta * (1.0 / dist);
                let force = if dist < R_REP_OO {
                    -K_REP_OO * (R_REP_OO - dist)
                } else {
                    k_attr_oo * (R_ATTR_OO - dist) / (R_ATTR_OO - R_REP_OO)
                };
                let force = force.clamp(-MAX_PAIR_ACCEL, MAX_PAIR_ACCEL);
                accel_o[i] = accel_o[i] + dir * force;
                accel_o[j] = accel_o[j] - dir * force;
            }
        }

        // Water–oil: repulsion (no attraction) keeps the two liquids apart.
        // While shaking, the barrier is lowered so oil droplets get dispersed.
        let (r_rep_wo, k_rep_wo, k_sep_wo) = if shaking {
            (R_REP_WO_SHAKE, K_REP_WO_SHAKE, 0.0)
        } else {
            (R_REP_WO, K_REP_WO, K_SEP_WO)
        };
        for i in 0..nw {
            for j in 0..no {
                let delta = self.oils[j].pos - self.waters[i].pos;
                let dist_sq = delta.length_squared();
                if !dist_sq.is_finite() || dist_sq >= R_ATTR_WO * R_ATTR_WO {
                    continue;
                }
                let dist = dist_sq.sqrt().max(0.05);
                let dir = delta * (1.0 / dist);
                let force = if dist < r_rep_wo {
                    -k_rep_wo * (r_rep_wo - dist)
                } else if k_sep_wo > 0.0 {
                    -k_sep_wo * (R_ATTR_WO - dist) / (R_ATTR_WO - R_REP_WO)
                } else {
                    0.0
                };
                let force = force.clamp(-MAX_PAIR_ACCEL, MAX_PAIR_ACCEL);
                accel_w[i] = accel_w[i] + dir * force;
                accel_o[j] = accel_o[j] - dir * force;
            }
        }

        // Buoyancy: oil below the water surface rises through the denser water.
        if !shaking {
            let threshold = water_surface - BUOYANCY_MARGIN;
            for (j, oil) in self.oils.iter().enumerate() {
                if oil.pos.z < threshold {
                    accel_o[j].z += BUOYANCY_MAX;
                }
            }
        }

        let thermal = if shaking {
            SHAKE_THERMAL_SPEED
        } else {
            THERMAL_SPEED
        };
        for (i, water) in self.waters.iter_mut().enumerate() {
            let mut accel = accel_w[i];
            accel.z -= GRAVITY;
            accel.x += slosh[0];
            accel.y += slosh[1];
            langevin_step(&mut water.vel, accel, h, thermal, rng);
            water.pos = water.pos + water.vel * h;
            confine_cylinder(
                &mut water.pos,
                &mut water.vel,
                CONTAIN_RADIUS,
                WALL_RESTITUTION,
            );
            water.rotate(h);
        }
        let gravity_oil = if shaking {
            GRAVITY_OIL * GRAVITY_OIL_SHAKE_FACTOR
        } else {
            GRAVITY_OIL
        };
        for (j, oil) in self.oils.iter_mut().enumerate() {
            let mut accel = accel_o[j];
            accel.z -= gravity_oil;
            accel.x += slosh[0];
            accel.y += slosh[1];
            langevin_step(&mut oil.vel, accel, h, thermal, rng);
            oil.pos = oil.pos + oil.vel * h;
            confine_cylinder(&mut oil.pos, &mut oil.vel, OIL_LIMIT, WALL_RESTITUTION);
            oil.rotate(h);
        }
        self.sanitize(rng);
    }

    fn sanitize(&mut self, rng: &mut SimRng) {
        for water in &mut self.waters {
            if !water.pos.is_finite() || !water.vel.is_finite() {
                water.pos = Vec3::new(rng.signed() * 2.0, rng.signed() * 2.0, BASE_Z + 2.0);
                water.vel = Vec3::ZERO;
                water.dirs = super::random_hydrogen_dirs(rng);
                water.spin_axis = rng.unit_vec3();
            }
        }
        for oil in &mut self.oils {
            if !oil.pos.is_finite() || !oil.vel.is_finite() || !oil.dir.is_finite() {
                oil.pos = Vec3::new(rng.signed() * 2.0, rng.signed() * 2.0, BASE_Z + 2.0);
                oil.vel = Vec3::ZERO;
                oil.dir = Vec3::new(1.0, 0.0, 0.0);
                oil.spin_axis = rng.unit_vec3();
            }
        }
    }

    /// Mean z of water and oil particles.
    pub fn mean_z(&self) -> (f32, f32) {
        let water =
            self.waters.iter().map(|w| w.pos.z).sum::<f32>() / self.waters.len().max(1) as f32;
        let oil = self.oils.iter().map(|o| o.pos.z).sum::<f32>() / self.oils.len().max(1) as f32;
        (water, oil)
    }

    /// Vertical separation between the oil and water layers, Å.
    pub fn stratification(&self) -> f32 {
        let (water, oil) = self.mean_z();
        oil - water
    }

    /// Normalised "how well separated" score in 0–100 %.
    pub fn separation_percent(&self) -> f32 {
        ((self.stratification() - 1.5) / 13.0 * 100.0).clamp(0.0, 100.0)
    }

    /// Fraction of oil molecules sitting below the water's mean height (i.e.
    /// submerged / mixed into the water) rather than floating above it.
    pub fn submerged_oil_fraction(&self) -> f32 {
        let (water_mean_z, _) = self.mean_z();
        let submerged = self
            .oils
            .iter()
            .filter(|oil| oil.pos.z < water_mean_z + 1.0)
            .count();
        submerged as f32 / self.oils.len().max(1) as f32
    }

    /// Fraction of oil molecules touching at least one water molecule.
    pub fn mix_contact_fraction(&self) -> f32 {
        let touching = self
            .oils
            .iter()
            .filter(|oil| {
                self.waters.iter().any(|water| {
                    (water.pos - oil.pos).length_squared() < MIX_CONTACT_RADIUS * MIX_CONTACT_RADIUS
                })
            })
            .count();
        touching as f32 / self.oils.len().max(1) as f32
    }

    /// Adds all molecules to `scene`, shifted to the bottle at `center_x`.
    pub fn emit(&self, scene: &mut Scene3D, center_x: f32) {
        let offset = Vec3::new(center_x, 0.0, 0.0);
        for water in &self.waters {
            water.emit(scene, offset);
        }
        for oil in &self.oils {
            let mut previous: Option<Vec3> = None;
            for step in 0..4 {
                let along = (step as f32 - 1.5) * OIL_BEAD_SPACING;
                let center = offset + oil.pos + oil.dir * along;
                scene.spheres.push(Sphere {
                    center,
                    radius: OIL_BEAD_RADIUS,
                    color: COLOR_OIL,
                });
                if let Some(prev) = previous {
                    scene.lines.push(Line {
                        from: prev,
                        to: center,
                        color: COLOR_OIL_BOND,
                        width: OIL_BOND_WIDTH,
                        dashed: false,
                    });
                }
                previous = Some(center);
            }
        }
    }
}
