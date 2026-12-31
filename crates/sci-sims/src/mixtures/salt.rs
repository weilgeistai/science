//! Right bottle: salt (NaCl) dissolving in water. Polar water molecules are
//! attracted to the ions and pull them off the crystal; hydration screening
//! then weakens the ionic bonds so the ions disperse through the water.

use sci_core::{Label, Scene3D, SimRng, Sphere, Vec3};

use super::{
    BASE_Z, BOTTLE_HEIGHT, CL_RADIUS, COLOR_CL, COLOR_NA, CONTAIN_RADIUS, GRAVITY, LIQUID_DAMPING,
    MAX_PAIR_ACCEL, NA_RADIUS, SHAKE_THERMAL_SPEED, SUBSTEPS, THERMAL_SPEED, WaterMolecule,
    confine_cylinder, langevin_step, langevin_step_with_damping, random_disk_point,
    rotate_about_axis,
};

/// Number of water molecules in the salt bottle.
pub const N_WATER: usize = 440;
/// Side length of the cubic salt crystal lattice (3×3×3 = 27 ions).
pub const LATTICE_SIZE: usize = 3;
/// Number of ions in the salt crystal.
pub const N_IONS: usize = LATTICE_SIZE * LATTICE_SIZE * LATTICE_SIZE;

const ION_SPACING: f32 = 2.7;
const WATER_INIT_TOP: f32 = BASE_Z + 32.5;

// Water–water: same soft core + cohesion as in the oil bottle.
const R_REP_WW: f32 = 3.4;
const K_REP_WW: f32 = 3000.0;
const K_ATTR_WW: f32 = 34.0;
const R_ATTR_WW: f32 = 4.8;

// Ion–water: soft core + ion–dipole attraction.
const R_REP_IW: f32 = 2.8;
const K_REP_IW: f32 = 3000.0;
const K_ATTR_IW: f32 = 8.0;
const R_ATTR_IW: f32 = 5.0;

// Ion–ion: opposite charges attract, same charges repel; water molecules
// around an ion screen its charge (hydration), which weakens the lattice bond.
// Two well-hydrated ions also keep their water shells between them.
const R_CORE_II: f32 = 2.25;
const K_CORE_II: f32 = 3000.0;
const R_COUL_II: f32 = 6.8;
const K_OPP_II: f32 = 260.0;
const K_SAME_II: f32 = 50.0;
const R_HYDRATED_II: f32 = 3.8;
const K_HYDRATED_II: f32 = 350.0;
const HYDRATION_RADIUS: f32 = 3.6;
const GRAVITY_ION: f32 = 10.0;
const WALL_RESTITUTION: f32 = 0.25;
const LATTICE_BOND_DISTANCE: f32 = 2.95;
/// Height where a freshly added salt crystal starts, just above the bottle rim.
const SPAWN_BASE_Z: f32 = BOTTLE_HEIGHT + 1.0;
/// Ions cannot fly higher than this (keeps a falling or shaken crystal in view).
const ION_CEILING_Z: f32 = SPAWN_BASE_Z + 2.0 * ION_SPACING + 1.5;
// A crystal falling through the air drops faster and is damped much less than in water.
const GRAVITY_AIR: f32 = 28.0;
const AIR_DAMPING: f32 = 0.25;
const WATER_SURFACE_QUANTILE: f32 = 0.85;

// Water molecules near ions orient their dipole: the oxygen (negative end)
// faces Na+ and the hydrogen side (positive end) faces Cl-.
const ALIGN_RANGE: f32 = 8.0;
const ALIGN_RATE: f32 = 55.0;
const COLOR_CHARGE_MARK: sci_core::Rgba = sci_core::Rgba::rgb(15, 23, 42);
const CHARGE_MARK_SIZE: f32 = 12.0;
const CHARGE_MARK_SIZE_CHLORIDE: f32 = 15.0;

/// The two kinds of salt ions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IonKind {
    /// Na+ (violet).
    Sodium,
    /// Cl- (green).
    Chloride,
}

impl IonKind {
    /// Electric charge sign: +1 for Na+, −1 for Cl-.
    pub fn charge(self) -> f32 {
        match self {
            Self::Sodium => 1.0,
            Self::Chloride => -1.0,
        }
    }
}

/// One salt ion.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ion {
    pub pos: Vec3,
    pub vel: Vec3,
    /// Initial crystal lattice position, used to measure displacement.
    pub origin: Vec3,
    pub kind: IonKind,
    /// True once the ion has broken free from the crystal lattice (permanent).
    pub dissolved: bool,
}

/// Particles and state of the water/salt bottle.
#[derive(Debug, Clone, PartialEq)]
pub struct SaltBottle {
    /// Water molecules.
    pub waters: Vec<WaterMolecule>,
    /// Na+ and Cl- ions (initially a small crystal at the bottom).
    pub ions: Vec<Ion>,
}

/// Rotates the water molecule's dipole (the O–H bisector) towards `target`.
fn align_water(water: &mut WaterMolecule, target: Vec3, strength: f32, h: f32) {
    let bisector = (water.dirs[0] + water.dirs[1]).normalized_or(Vec3::new(0.0, 0.0, 1.0));
    let cross = bisector.cross(target);
    let sin = cross.length();
    let cos = bisector.dot(target).clamp(-1.0, 1.0);
    let angle = sin.atan2(cos);
    if !angle.is_finite() || angle <= 1e-4 {
        return;
    }
    let axis = if sin > 1e-5 {
        cross * (1.0 / sin)
    } else if cos < 0.0 {
        bisector.cross(Vec3::new(1.0, 0.0, 0.0)).normalized_or(
            bisector
                .cross(Vec3::new(0.0, 1.0, 0.0))
                .normalized_or(Vec3::new(0.0, 0.0, 1.0)),
        )
    } else {
        return;
    };
    let step = angle * (ALIGN_RATE * strength * h).clamp(0.0, 1.0);
    for dir in &mut water.dirs {
        *dir = rotate_about_axis(*dir, axis, step).normalized_or(Vec3::new(0.0, 0.0, 1.0));
    }
}

/// Confines an ion to the bottle cylinder and floor, but lets it fall freely in
/// above the rim (so a freshly added salt crystal can drop in from outside).
fn confine_ion(pos: &mut Vec3, vel: &mut Vec3) {
    let radius = (pos.x * pos.x + pos.y * pos.y).sqrt();
    if radius > CONTAIN_RADIUS && radius.is_finite() {
        let scale = CONTAIN_RADIUS / radius;
        pos.x *= scale;
        pos.y *= scale;
        let nx = pos.x / CONTAIN_RADIUS;
        let ny = pos.y / CONTAIN_RADIUS;
        let normal_speed = vel.x * nx + vel.y * ny;
        if normal_speed > 0.0 {
            let factor = 1.0 + WALL_RESTITUTION;
            vel.x -= factor * normal_speed * nx;
            vel.y -= factor * normal_speed * ny;
        }
    }
    if pos.z < BASE_Z {
        pos.z = BASE_Z;
        if vel.z < 0.0 {
            vel.z *= -WALL_RESTITUTION;
        }
    } else if pos.z > ION_CEILING_Z {
        pos.z = ION_CEILING_Z;
        if vel.z > 0.0 {
            vel.z *= -WALL_RESTITUTION;
        }
    }
}

impl SaltBottle {
    /// Creates the initial state: the bottle holds water only (no salt yet).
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
        Self {
            waters,
            ions: Vec::new(),
        }
    }

    /// Drops a new cubic salt crystal (27 ions) from above the bottle mouth.
    /// Returns the total number of ions now in the bottle.
    pub fn add_crystal(&mut self) -> usize {
        let half = (LATTICE_SIZE as f32 - 1.0) * 0.5;
        for ix in 0..LATTICE_SIZE {
            for iy in 0..LATTICE_SIZE {
                for iz in 0..LATTICE_SIZE {
                    let pos = Vec3::new(
                        (ix as f32 - half) * ION_SPACING,
                        (iy as f32 - half) * ION_SPACING,
                        SPAWN_BASE_Z + iz as f32 * ION_SPACING,
                    );
                    let kind = if (ix + iy + iz) % 2 == 0 {
                        IonKind::Sodium
                    } else {
                        IonKind::Chloride
                    };
                    self.ions.push(Ion {
                        pos,
                        vel: Vec3::ZERO,
                        origin: pos,
                        kind,
                        dissolved: false,
                    });
                }
            }
        }
        self.ions.len()
    }

    /// Whether part of an undissolved crystal is still above the water surface
    /// (i.e. the salt is falling in from the bottle mouth).
    pub fn crystal_is_falling(&self) -> bool {
        let surface = self.water_surface();
        self.ions
            .iter()
            .any(|ion| !ion.dissolved && ion.pos.z > surface + 1.0)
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

    /// Gives every water molecule and ion a random velocity kick.
    pub fn kick(&mut self, rng: &mut SimRng, speed: f32) {
        for water in &mut self.waters {
            water.vel = rng.unit_vec3() * (rng.range(0.35, 1.0) as f32 * speed);
            water.spin_speed = rng.range(2.0, 6.0) as f32;
        }
        let surface = self.water_surface();
        for ion in &mut self.ions {
            if ion.pos.z <= surface {
                ion.vel = rng.unit_vec3() * (rng.range(0.5, 1.0) as f32 * speed * 0.8);
            }
        }
    }

    /// Advances the bottle by `dt` seconds.
    pub fn step(&mut self, dt: f64, rng: &mut SimRng, shaking: bool, slosh: [f32; 2]) {
        let h = (dt / SUBSTEPS as f64) as f32;
        for _ in 0..SUBSTEPS {
            self.integrate_substep(h, rng, shaking, slosh);
        }
    }

    fn integrate_substep(&mut self, h: f32, rng: &mut SimRng, shaking: bool, slosh: [f32; 2]) {
        let nw = self.waters.len();
        let ni = self.ions.len();
        let water_surface = self.water_surface();
        let mut accel_w = vec![Vec3::ZERO; nw];
        let mut accel_i = vec![Vec3::ZERO; ni];

        // Hydration count and charge screening for each ion.
        let mut screening = vec![1.0_f32; ni];
        let mut hydration = vec![0usize; ni];
        for (k, ion) in self.ions.iter().enumerate() {
            let count = self
                .waters
                .iter()
                .filter(|water| {
                    (water.pos - ion.pos).length_squared() < HYDRATION_RADIUS * HYDRATION_RADIUS
                })
                .count();
            hydration[k] = count;
            let h = count as f32;
            screening[k] = 1.0 / (1.0 + 0.08 * h * h);
        }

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

        // Ion–water: ion–dipole attraction pulls water and ions together.
        // Ions still above the water surface are part of a falling crystal and
        // do not interact yet (kept rigid while falling through the air).
        for i in 0..nw {
            for k in 0..ni {
                if self.ions[k].pos.z > water_surface {
                    continue;
                }
                let delta = self.ions[k].pos - self.waters[i].pos;
                let dist_sq = delta.length_squared();
                if !dist_sq.is_finite() || dist_sq >= R_ATTR_IW * R_ATTR_IW {
                    continue;
                }
                let dist = dist_sq.sqrt().max(0.05);
                let dir = delta * (1.0 / dist);
                let force = if dist < R_REP_IW {
                    -K_REP_IW * (R_REP_IW - dist)
                } else {
                    K_ATTR_IW * (R_ATTR_IW - dist) / (R_ATTR_IW - R_REP_IW)
                };
                let force = force.clamp(-MAX_PAIR_ACCEL, MAX_PAIR_ACCEL);
                accel_w[i] = accel_w[i] + dir * force;
                accel_i[k] = accel_i[k] - dir * force;
            }
        }

        // Ion–ion: screened Coulomb-like attraction / repulsion + strong core.
        // Shaking shears the crystal and brings fresh water to its surface, so
        // the lattice attraction is effectively weaker while shaking.
        let k_opp = if shaking { K_OPP_II * 0.30 } else { K_OPP_II };
        for k in 0..ni {
            if self.ions[k].pos.z > water_surface {
                continue;
            }
            for l in (k + 1)..ni {
                if self.ions[l].pos.z > water_surface {
                    continue;
                }
                let delta = self.ions[l].pos - self.ions[k].pos;
                let dist_sq = delta.length_squared();
                if !dist_sq.is_finite() || dist_sq >= R_COUL_II * R_COUL_II {
                    continue;
                }
                let dist = dist_sq.sqrt().max(0.05);
                let dir = delta * (1.0 / dist);
                let mut force = if dist < R_CORE_II {
                    -K_CORE_II * (R_CORE_II - dist)
                } else {
                    let fade = 1.0 - dist / R_COUL_II;
                    if self.ions[k].kind.charge() * self.ions[l].kind.charge() > 0.0 {
                        -K_SAME_II * fade
                    } else {
                        k_opp * fade * screening[k] * screening[l]
                    }
                };
                // Two hydrated ions keep their water shells between them.
                if dist < R_HYDRATED_II {
                    let shared = (hydration[k].min(hydration[l]) as f32 - 1.0) / 4.0;
                    let shell = shared.clamp(0.0, 1.0);
                    force -= K_HYDRATED_II * (R_HYDRATED_II - dist) * shell;
                }
                let force = force.clamp(-MAX_PAIR_ACCEL, MAX_PAIR_ACCEL);
                accel_i[k] = accel_i[k] + dir * force;
                accel_i[l] = accel_i[l] - dir * force;
            }
        }

        let thermal = if shaking {
            SHAKE_THERMAL_SPEED
        } else {
            THERMAL_SPEED
        };
        // Preferred dipole orientation for each water molecule from nearby ions.
        let alignments: Vec<(Vec3, f32)> = self
            .waters
            .iter()
            .map(|water| self.alignment_target(water.pos))
            .collect();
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
            let (target, strength) = alignments.get(i).copied().unwrap_or((Vec3::ZERO, 0.0));
            // Near an ion the thermal tumbling is damped and the dipole turns
            // to point its charged end at the ion.
            water.rotate(h * (1.0 - 0.95 * strength));
            if strength > 0.01 {
                align_water(water, target, strength, h);
            }
        }
        for (k, ion) in self.ions.iter_mut().enumerate() {
            if ion.pos.z > water_surface {
                // Falling through air as part of the rigid crystal: identical
                // deterministic motion for every ion keeps the lattice intact.
                let accel = Vec3::new(slosh[0], slosh[1], -GRAVITY_AIR);
                let damp = (1.0 - AIR_DAMPING * h).max(0.0);
                ion.vel = (ion.vel + accel * h) * damp;
            } else {
                let mut accel = accel_i[k];
                accel.z -= GRAVITY_ION;
                accel.x += slosh[0];
                accel.y += slosh[1];
                langevin_step_with_damping(
                    &mut ion.vel,
                    accel,
                    h,
                    LIQUID_DAMPING,
                    thermal * 0.85,
                    rng,
                );
            }
            ion.pos = ion.pos + ion.vel * h;
            confine_ion(&mut ion.pos, &mut ion.vel);
        }
        self.sanitize(rng);
        self.update_dissolved_flags();
    }

    /// Marks ions that no longer have an opposite-charge lattice neighbour as
    /// dissolved. The flag is permanent so the dissolution progress is monotonic.
    fn update_dissolved_flags(&mut self) {
        let count = self.ions.len();
        for index in 0..count {
            if self.ions.get(index).is_some_and(|ion| ion.dissolved) {
                continue;
            }
            if self.lattice_bond_count(index) == 0
                && let Some(ion) = self.ions.get_mut(index)
            {
                ion.dissolved = true;
            }
        }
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
        for ion in &mut self.ions {
            if !ion.pos.is_finite() || !ion.vel.is_finite() {
                ion.pos = ion.origin;
                ion.vel = Vec3::ZERO;
            }
        }
    }

    /// Preferred O–H bisector direction and strength (0–1) for a water molecule
    /// at `pos`: it points its dipole towards the nearest ion — oxygen (the
    /// negative end) towards Na+, the hydrogen side (positive end) towards Cl-.
    fn alignment_target(&self, pos: Vec3) -> (Vec3, f32) {
        let mut nearest: Option<(f32, &Ion)> = None;
        for ion in &self.ions {
            let dist = (pos - ion.pos).length();
            if !dist.is_finite() || dist >= ALIGN_RANGE {
                continue;
            }
            if nearest.is_none_or(|(best, _)| dist < best) {
                nearest = Some((dist, ion));
            }
        }
        let Some((dist, ion)) = nearest else {
            return (Vec3::ZERO, 0.0);
        };
        let away = (pos - ion.pos).normalized_or(Vec3::new(0.0, 0.0, 1.0));
        let target = match ion.kind {
            // Bisector points away from Na+, so the oxygen faces Na+.
            IonKind::Sodium => away,
            // Bisector points towards Cl-, so the hydrogens face Cl-.
            IonKind::Chloride => -away,
        };
        let strength = (1.6 / (1.0 + (dist / 4.5) * (dist / 4.5))).clamp(0.0, 1.0);
        (target, strength)
    }

    /// Number of water molecules within the first hydration shell of an ion.
    pub fn hydration(&self, ion_index: usize) -> usize {
        let Some(ion) = self.ions.get(ion_index) else {
            return 0;
        };
        self.waters
            .iter()
            .filter(|water| {
                (water.pos - ion.pos).length_squared() < HYDRATION_RADIUS * HYDRATION_RADIUS
            })
            .count()
    }

    /// Mean hydration number over all ions.
    pub fn mean_hydration(&self) -> f32 {
        if self.ions.is_empty() {
            return 0.0;
        }
        let total: usize = (0..self.ions.len()).map(|k| self.hydration(k)).sum();
        total as f32 / self.ions.len() as f32
    }

    /// Number of opposite-charge ions still bonded within crystal distance.
    pub fn lattice_bond_count(&self, ion_index: usize) -> usize {
        let Some(ion) = self.ions.get(ion_index) else {
            return 0;
        };
        self.ions
            .iter()
            .enumerate()
            .filter(|(other_index, other)| {
                *other_index != ion_index
                    && ion.kind.charge() * other.kind.charge() < 0.0
                    && (other.pos - ion.pos).length_squared()
                        < LATTICE_BOND_DISTANCE * LATTICE_BOND_DISTANCE
            })
            .count()
    }

    /// Ions that have broken free from the salt crystal lattice.
    pub fn dissolved_count(&self) -> usize {
        self.ions.iter().filter(|ion| ion.dissolved).count()
    }

    /// Fraction of salt ions that have dissolved, 0–100 %.
    pub fn dissolved_percent(&self) -> f32 {
        if self.ions.is_empty() {
            return 0.0;
        }
        self.dissolved_count() as f32 / self.ions.len() as f32 * 100.0
    }

    /// Largest displacement of any ion from its original lattice site.
    pub fn max_displacement(&self) -> f32 {
        self.ions
            .iter()
            .map(|ion| (ion.pos - ion.origin).length())
            .fold(0.0_f32, f32::max)
    }

    /// Adds all water molecules and ions to `scene`, shifted to `center_x`.
    pub fn emit(&self, scene: &mut Scene3D, center_x: f32) {
        let offset = Vec3::new(center_x, 0.0, 0.0);
        for water in &self.waters {
            water.emit(scene, offset);
        }
        for ion in &self.ions {
            let (radius, color) = match ion.kind {
                IonKind::Sodium => (NA_RADIUS, COLOR_NA),
                IonKind::Chloride => (CL_RADIUS, COLOR_CL),
            };
            let center = ion.pos + offset;
            scene.spheres.push(Sphere {
                center,
                radius,
                color,
            });
            let (text, size) = match ion.kind {
                IonKind::Sodium => ("+", CHARGE_MARK_SIZE),
                IonKind::Chloride => ("-", CHARGE_MARK_SIZE_CHLORIDE),
            };
            scene.labels.push(Label {
                at: center,
                text,
                color: COLOR_CHARGE_MARK,
                size,
            });
        }
    }
}
