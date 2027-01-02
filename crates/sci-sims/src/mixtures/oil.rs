//! Left bottle: water and oil. Nonpolar oil chains do not mix with polar water.

use sci_core::{Line, Scene3D, SimRng, Sphere, Vec3};

use super::{
    BASE_Z, COLOR_OIL_BOND, COLOR_OIL_C, COLOR_OIL_H, COLOR_OIL_O, CONTAIN_RADIUS, GRAVITY,
    MAX_PAIR_ACCEL, OIL_BOND_WIDTH, OIL_C_RADIUS, OIL_H_RADIUS, OIL_LIMIT, OIL_O_RADIUS,
    SHAKE_THERMAL_SPEED, SUBSTEPS, THERMAL_SPEED, WaterMolecule, confine_cylinder, langevin_step,
    random_disk_point, rotate_about_axis,
};

/// Number of water molecules in the oil/water bottle.
pub const N_WATER: usize = 440;
/// Number of oil molecules in the oil/water bottle.
pub const N_OIL: usize = 56;

// ---- Simplified triglyceride molecular structure ----------------------------
//
// Edible oil is a mixture of triglycerides (甘油三酯): a glycerol backbone
// (3 carbons) esterified with three fatty-acid chains. Drawing full C57H104O6
// molecules for all 56 oil molecules would be thousands of atoms, so each oil
// molecule is a simplified triglyceride: 3 backbone C, 6 ester O (two per
// chain), 3 short 3-carbon chains and 6 H (3 terminal H + 3 glycerol H),
// 24 atoms and 23 bonds in total. The template is in molecule-local
// coordinates: x = tail direction, y = across the backbone, z = out of plane.
// C is grey, O is blue (same blue as water's O), H is white; the tails are
// shortened compared with real C18 fatty acids (teaching simplification).

/// Atoms in one simplified oil molecule.
pub(crate) const OIL_ATOM_COUNT: usize = 24;
/// Bonds in one simplified oil molecule.
pub(crate) const OIL_BOND_COUNT: usize = 23;
/// Local template scale applied when placing the molecule in the bottle.
const OIL_TEMPLATE_SCALE: f32 = 0.9;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OilAtomKind {
    Carbon,
    Oxygen,
    Hydrogen,
}

impl OilAtomKind {
    const fn radius(self) -> f32 {
        match self {
            OilAtomKind::Carbon => OIL_C_RADIUS,
            OilAtomKind::Oxygen => OIL_O_RADIUS,
            OilAtomKind::Hydrogen => OIL_H_RADIUS,
        }
    }

    const fn color(self) -> sci_core::Rgba {
        match self {
            OilAtomKind::Carbon => COLOR_OIL_C,
            OilAtomKind::Oxygen => COLOR_OIL_O,
            OilAtomKind::Hydrogen => COLOR_OIL_H,
        }
    }
}

/// One atom of the local oil-molecule template.
#[derive(Debug, Clone, Copy)]
struct OilAtom {
    lx: f32,
    ly: f32,
    lz: f32,
    kind: OilAtomKind,
}

const fn oil_atom(lx: f32, ly: f32, lz: f32, kind: OilAtomKind) -> OilAtom {
    OilAtom { lx, ly, lz, kind }
}

/// Three chain slots: y offset across the backbone and z zig-zag offset.
const OIL_CHAIN_Y: [f32; 3] = [-1.35, 0.0, 1.35];
const OIL_CHAIN_Z: [f32; 3] = [0.15, -0.15, 0.15];

/// Atom template: indices 0..2 glycerol C, 3..5 ester O, 6..8 carbonyl O,
/// 9..11 chain C1, 12..14 chain C2, 15..17 chain C3, 18..20 terminal H,
/// 21..23 glycerol H.
const OIL_ATOMS: [OilAtom; OIL_ATOM_COUNT] = {
    let c = OilAtomKind::Carbon;
    let o = OilAtomKind::Oxygen;
    let h = OilAtomKind::Hydrogen;
    let mut atoms = [oil_atom(0.0, 0.0, 0.0, c); OIL_ATOM_COUNT];
    let mut k = 0;
    while k < 3 {
        let y = OIL_CHAIN_Y[k];
        let z = OIL_CHAIN_Z[k];
        // Glycerol carbon.
        atoms[k] = oil_atom(-1.8, y, z, c);
        // Ester O linking glycerol C to the fatty-acid chain.
        atoms[3 + k] = oil_atom(-1.0, y, z, o);
        // Carbonyl O pointing out of the backbone plane.
        let carbonyl_z = if k == 1 { -0.85 } else { 0.85 };
        atoms[6 + k] = oil_atom(-1.45, y, z + carbonyl_z, o);
        // Three-carbon zig-zag fatty-acid tail.
        atoms[9 + k] = oil_atom(-0.15, y, z, c);
        atoms[12 + k] = oil_atom(0.65, y + 0.24, z + 0.32, c);
        atoms[15 + k] = oil_atom(1.35, y - 0.24, z - 0.28, c);
        // Terminal H on the tail.
        atoms[18 + k] = oil_atom(1.9, y + 0.05, z + 0.3, h);
        k += 1;
    }
    // Three H on the glycerol backbone (outer carbons + central carbon).
    atoms[21] = oil_atom(-2.1, -1.75, 0.75, h);
    atoms[22] = oil_atom(-2.3, 0.0, -0.75, h);
    atoms[23] = oil_atom(-2.1, 1.75, 0.75, h);
    atoms
};

/// Bonds as `(atom_a, atom_b)` indices into [`OIL_ATOMS`].
const OIL_BONDS: [(usize, usize); OIL_BOND_COUNT] = [
    // Glycerol C–C–C backbone.
    (0, 1),
    (1, 2),
    // Chain 0 (y = -1.35).
    (0, 3),
    (3, 9),
    (0, 6),
    (9, 12),
    (12, 15),
    (15, 18),
    // Chain 1 (y = 0).
    (1, 4),
    (4, 10),
    (1, 7),
    (10, 13),
    (13, 16),
    (16, 19),
    // Chain 2 (y = +1.35).
    (2, 5),
    (5, 11),
    (2, 8),
    (11, 14),
    (14, 17),
    (17, 20),
    // Glycerol C–H bonds.
    (0, 21),
    (1, 22),
    (2, 23),
];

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
            let base = offset + oil.pos;
            let dir = oil.dir.normalized_or(Vec3::new(1.0, 0.0, 0.0));
            let spin = oil.spin_axis.normalized_or(Vec3::new(0.0, 0.0, 1.0));
            let side = spin.cross(dir).normalized_or(Vec3::new(0.0, 1.0, 0.0));
            let normal = dir.cross(side).normalized_or(Vec3::new(0.0, 0.0, 1.0));
            let place = |atom: OilAtom| -> Vec3 {
                base + (dir * atom.lx + side * atom.ly + normal * atom.lz) * OIL_TEMPLATE_SCALE
            };
            let mut centers = [Vec3::ZERO; OIL_ATOM_COUNT];
            for (index, atom) in OIL_ATOMS.iter().enumerate() {
                let center = place(*atom);
                centers[index] = center;
                scene.spheres.push(Sphere {
                    center,
                    radius: atom.kind.radius(),
                    color: atom.kind.color(),
                });
            }
            for &(a, b) in &OIL_BONDS {
                scene.lines.push(Line {
                    from: centers[a],
                    to: centers[b],
                    color: COLOR_OIL_BOND,
                    width: OIL_BOND_WIDTH,
                    dashed: false,
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sci_core::Scene3D;

    #[test]
    fn one_oil_molecule_is_a_24_atom_triglyceride_ball_and_stick() {
        let mut rng = SimRng::from_seed(17);
        let molecule = OilMolecule::new(Vec3::new(1.0, -2.0, 3.0), &mut rng);
        let bottle = OilBottle {
            waters: Vec::new(),
            oils: vec![molecule],
        };
        let mut scene = Scene3D::default();
        bottle.emit(&mut scene, 5.0);
        assert_eq!(scene.spheres.len(), OIL_ATOM_COUNT);
        assert_eq!(scene.lines.len(), OIL_BOND_COUNT);
        let count = |color: sci_core::Rgba| -> usize {
            scene.spheres.iter().filter(|s| s.color == color).count()
        };
        assert_eq!(count(COLOR_OIL_C), 12, "12 carbon atoms");
        assert_eq!(count(COLOR_OIL_O), 6, "6 oxygen atoms (blue)");
        assert_eq!(count(COLOR_OIL_H), 6, "6 hydrogen atoms (white)");
        assert_eq!(
            COLOR_OIL_O,
            super::super::COLOR_WATER_O,
            "oxygen stays blue"
        );
        assert_eq!(COLOR_OIL_H, super::super::COLOR_WATER_H);
        for sphere in &scene.spheres {
            assert!(sphere.center.is_finite());
            // Compact enough to sit inside the bottle around the molecule centre.
            assert!((sphere.center - Vec3::new(6.0, -2.0, 3.0)).length() < 5.0);
            if sphere.color == COLOR_OIL_C {
                assert!((sphere.radius - OIL_C_RADIUS).abs() < 1e-6);
            } else if sphere.color == COLOR_OIL_O {
                assert!((sphere.radius - OIL_O_RADIUS).abs() < 1e-6);
            } else {
                assert!((sphere.radius - OIL_H_RADIUS).abs() < 1e-6);
            }
        }
        // Every bond joins two atom centres and is drawn as an amber stick.
        for line in &scene.lines {
            assert_eq!(line.color, COLOR_OIL_BOND);
            assert!((line.width - OIL_BOND_WIDTH).abs() < 1e-6);
            assert!(!line.dashed);
            assert!(line.from.is_finite() && line.to.is_finite());
            assert!(
                scene
                    .spheres
                    .iter()
                    .any(|s| (s.center - line.from).length() < 1e-5),
                "bond start should be an atom centre"
            );
            assert!(
                scene
                    .spheres
                    .iter()
                    .any(|s| (s.center - line.to).length() < 1e-5),
                "bond end should be an atom centre"
            );
        }
        // Genuine 3D structure: atoms span all three axes.
        for axis in 0..3 {
            let values: Vec<f32> = scene
                .spheres
                .iter()
                .map(|s| match axis {
                    0 => s.center.x,
                    1 => s.center.y,
                    _ => s.center.z,
                })
                .collect();
            let lo = values.iter().fold(f32::INFINITY, |a, b| a.min(*b));
            let hi = values.iter().fold(f32::NEG_INFINITY, |a, b| a.max(*b));
            assert!(
                hi - lo > 1.0,
                "oil molecule should span axis {axis}: {lo}..{hi}"
            );
        }

        // Rotating the molecule changes the emitted atom positions.
        let mut rotated = OilMolecule::new(Vec3::new(1.0, -2.0, 3.0), &mut SimRng::from_seed(17));
        rotated.dir = Vec3::new(0.0, 1.0, 0.0);
        let bottle2 = OilBottle {
            waters: Vec::new(),
            oils: vec![rotated],
        };
        let mut scene2 = Scene3D::default();
        bottle2.emit(&mut scene2, 5.0);
        assert_ne!(scene.spheres, scene2.spheres);
    }
}
