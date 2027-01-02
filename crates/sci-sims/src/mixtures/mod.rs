//! Mixtures simulation: oil and water do not mix (left bottle) while salt
//! dissolves in water (right bottle), shown side by side at molecular scale.
//!
//! Left bottle: polar water molecules (blue O + two white H) and nonpolar oil
//! molecules (amber chains). Shaking emulsifies them; afterwards the density
//! difference, water cohesion and water–oil repulsion make them separate again
//! with oil floating on top.
//!
//! Right bottle: a small NaCl crystal (alternating Na+ violet and Cl- green
//! ions) in water. Polar water molecules are attracted to the ions and pull
//! them off the crystal; hydration screening weakens the ionic bonds so the
//! salt dissolves and the ions become surrounded by water.

pub mod oil;
pub mod salt;
pub mod sim;

pub use sim::MixturesSim;

use sci_core::{Rgba, Scene3D, Shadow, SimRng, Sphere, Vec3};

use crate::SimDescriptor;

// Bottle geometry (Å). Two identical closed bottles side by side.
/// Outer glass radius of each bottle.
pub const BOTTLE_RADIUS: f32 = 15.75;
/// Maximum radial distance of water/ion centres from the bottle axis.
pub const CONTAIN_RADIUS: f32 = 13.5;
/// Maximum radial distance of oil molecule centres (they are longer chains).
pub const OIL_LIMIT: f32 = 12.3;
/// Height of each bottle.
pub const BOTTLE_HEIGHT: f32 = 62.0;
/// Minimum z of a particle centre.
pub const BASE_Z: f32 = 0.8;
/// Maximum z of a particle centre (just below the lid).
pub const TOP_Z: f32 = 60.0;
/// World x position of the left (oil + water) bottle.
pub const LEFT_X: f32 = -20.25;
/// World x position of the right (water + salt) bottle.
pub const RIGHT_X: f32 = 20.25;

// Display sizes (Å) and colours.
/// Water oxygen sphere radius.
pub const O_RADIUS: f32 = 0.60;
/// Water hydrogen sphere radius.
pub const H_RADIUS: f32 = 0.35;
/// O–H bond length, Å.
pub const O_H_LENGTH: f32 = 0.9584;
/// H–O–H bond angle, degrees.
pub const HOH_ANGLE_DEG: f32 = 104.5;
/// Covalent bond width, Å.
pub const WATER_BOND_WIDTH: f32 = 0.18;
/// Oxygen colour (white).
pub const COLOR_WATER_O: Rgba = Rgba::rgb(96, 165, 250);
/// Hydrogen colour (blue).
pub const COLOR_WATER_H: Rgba = Rgba::rgb(241, 245, 249);
/// O–H bond colour.
pub const COLOR_WATER_BOND: Rgba = Rgba::rgb(203, 213, 225);
/// Oil molecule carbon colour (grey, same convention as other chemistry scenes).
pub const COLOR_OIL_C: Rgba = Rgba::rgb(107, 114, 128);
/// Oil molecule oxygen colour (blue, same convention as water's oxygen).
pub const COLOR_OIL_O: Rgba = Rgba::rgb(96, 165, 250);
/// Oil molecule hydrogen colour (white, same convention as water's hydrogen).
pub const COLOR_OIL_H: Rgba = Rgba::rgb(241, 245, 249);
/// Oil molecule bond colour (warm amber-brown).
pub const COLOR_OIL_BOND: Rgba = Rgba::rgb(180, 110, 30);
/// Oil carbon atom radius, Å.
pub const OIL_C_RADIUS: f32 = 0.38;
/// Oil oxygen atom radius, Å.
pub const OIL_O_RADIUS: f32 = 0.36;
/// Oil hydrogen atom radius, Å.
pub const OIL_H_RADIUS: f32 = 0.24;
/// Oil molecule bond width, Å.
pub const OIL_BOND_WIDTH: f32 = 0.13;
/// Sodium ion colour (bright yellow, like the sodium flame test).
pub const COLOR_NA: Rgba = Rgba::rgb(253, 224, 71);
/// Chloride ion colour (green).
pub const COLOR_CL: Rgba = Rgba::rgb(74, 222, 128);
/// Sodium ion display radius: ionic radius Na+ ≈ 102 pm, about 0.57 of Cl- (181 pm).
pub const NA_RADIUS: f32 = 0.92;
/// Chloride ion display radius: clearly larger than Na+ (0.92 / 1.62 = 0.57, matching real ionic radii).
pub const CL_RADIUS: f32 = 1.62;
/// Glass bottle line colour.
pub const COLOR_BOTTLE: Rgba = Rgba::with_alpha(148, 197, 255, 150);
/// Bottle lid ring colour.
pub const COLOR_BOTTLE_LID: Rgba = Rgba::with_alpha(203, 213, 225, 130);
/// Glass line width, Å.
pub const BOTTLE_LINE_WIDTH: f32 = 0.16;
/// Translucent glass side-wall tint (unlit polygon channel).
pub const COLOR_GLASS_WALL: Rgba = Rgba::with_alpha(148, 197, 255, 24);
/// Translucent glass bottom-disc tint.
pub const COLOR_GLASS_BOTTOM: Rgba = Rgba::with_alpha(148, 197, 255, 40);
/// Number of quads forming the translucent bottle wall.
const GLASS_SIDES: usize = 20;
/// Number of corners of the translucent bottle bottom disc.
const GLASS_BOTTOM_SEGMENTS: usize = 24;
/// Contact-shadow opacity under each bottle.
const SHADOW_ALPHA: u8 = 90;

// Motion tuning.
/// Downward acceleration for water and ions, Å/s².
pub const GRAVITY: f32 = 18.0;
/// Per-axis thermal speed at rest, Å/s.
pub const THERMAL_SPEED: f32 = 3.0;
/// Per-axis thermal speed while shaking, Å/s.
pub const SHAKE_THERMAL_SPEED: f32 = 11.0;
/// Langevin damping rate, 1/s.
pub const LIQUID_DAMPING: f32 = 1.8;
/// Speed cap, Å/s.
pub const MAX_SPEED: f32 = 140.0;
/// Integration substeps per 1/120 s step (h = 1/240 s).
pub const SUBSTEPS: usize = 3;
/// Maximum pair acceleration, Å/s².
pub const MAX_PAIR_ACCEL: f32 = 6000.0;

/// A single water molecule (oxygen position plus two O–H directions).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WaterMolecule {
    pub pos: Vec3,
    pub vel: Vec3,
    pub dirs: [Vec3; 2],
    pub spin_axis: Vec3,
    pub spin_speed: f32,
}

impl WaterMolecule {
    /// Creates a stationary water molecule at `pos` with a random orientation.
    pub fn new(pos: Vec3, rng: &mut SimRng) -> Self {
        Self {
            pos,
            vel: Vec3::ZERO,
            dirs: random_hydrogen_dirs(rng),
            spin_axis: rng.unit_vec3(),
            spin_speed: rng.range(1.5, 4.5) as f32,
        }
    }

    /// Rotates the molecule's O–H directions around its spin axis.
    pub fn rotate(&mut self, dt: f32) {
        let axis = self.spin_axis.normalized_or(Vec3::new(0.0, 0.0, 1.0));
        let angle = self.spin_speed * dt;
        if !angle.is_finite() {
            return;
        }
        for dir in &mut self.dirs {
            *dir = rotate_about_axis(*dir, axis, angle).normalized_or(Vec3::new(0.0, 0.0, 1.0));
        }
    }

    /// Adds this molecule's atoms and bonds to `scene`, shifted by `offset`.
    pub fn emit(&self, scene: &mut Scene3D, offset: Vec3) {
        let oxygen = self.pos + offset;
        scene.spheres.push(Sphere {
            center: oxygen,
            radius: O_RADIUS,
            color: COLOR_WATER_O,
        });
        for dir in self.dirs {
            let hydrogen = oxygen + dir * O_H_LENGTH;
            scene.spheres.push(Sphere {
                center: hydrogen,
                radius: H_RADIUS,
                color: COLOR_WATER_H,
            });
            scene.lines.push(sci_core::Line {
                from: oxygen,
                to: hydrogen,
                color: COLOR_WATER_BOND,
                width: WATER_BOND_WIDTH,
                dashed: false,
            });
        }
    }
}

/// Catalog entry for the mixtures simulation.
pub fn descriptor() -> SimDescriptor {
    SimDescriptor {
        metadata: sim::METADATA,
        factory: || Box::new(MixturesSim::new()),
    }
}

pub(super) fn random_hydrogen_dirs(rng: &mut SimRng) -> [Vec3; 2] {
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

pub(super) fn rotate_about_axis(vector: Vec3, axis: Vec3, angle: f32) -> Vec3 {
    let (sin, cos) = angle.sin_cos();
    vector * cos + axis.cross(vector) * sin + axis * (axis.dot(vector) * (1.0 - cos))
}

/// Uniform random point inside a disk of the given radius.
pub(super) fn random_disk_point(rng: &mut SimRng, radius: f32) -> (f32, f32) {
    let r = radius * rng.unit_f32().sqrt();
    let angle = rng.range(0.0, std::f64::consts::TAU) as f32;
    (r * angle.cos(), r * angle.sin())
}

/// Clamps a speed to `max_speed`.
pub(super) fn clamp_speed(vel: &mut Vec3, max_speed: f32) {
    let speed = vel.length();
    if speed > max_speed && speed.is_finite() {
        *vel = *vel * (max_speed / speed);
    }
}

/// Keeps a particle inside the cylinder of radius `radius_limit`, between
/// [`BASE_Z`] and [`TOP_Z`], bouncing off the walls with `restitution`.
pub(super) fn confine_cylinder(
    pos: &mut Vec3,
    vel: &mut Vec3,
    radius_limit: f32,
    restitution: f32,
) {
    let radius = (pos.x * pos.x + pos.y * pos.y).sqrt();
    if radius > radius_limit && radius.is_finite() {
        let scale = radius_limit / radius;
        pos.x *= scale;
        pos.y *= scale;
        let nx = pos.x / radius_limit;
        let ny = pos.y / radius_limit;
        let normal_speed = vel.x * nx + vel.y * ny;
        if normal_speed > 0.0 {
            let factor = 1.0 + restitution;
            vel.x -= factor * normal_speed * nx;
            vel.y -= factor * normal_speed * ny;
        }
    }
    if pos.z < BASE_Z {
        pos.z = BASE_Z;
        if vel.z < 0.0 {
            vel.z *= -restitution;
        }
    } else if pos.z > TOP_Z {
        pos.z = TOP_Z;
        if vel.z > 0.0 {
            vel.z *= -restitution;
        }
    }
}

/// Langevin thermostat integration step for one particle in a liquid.
pub(super) fn langevin_step(
    vel: &mut Vec3,
    accel: Vec3,
    h: f32,
    thermal_per_axis: f32,
    rng: &mut SimRng,
) {
    langevin_step_with_damping(vel, accel, h, LIQUID_DAMPING, thermal_per_axis, rng);
}

/// Langevin thermostat step with an explicit damping rate (e.g. low damping in air).
pub(super) fn langevin_step_with_damping(
    vel: &mut Vec3,
    accel: Vec3,
    h: f32,
    damping: f32,
    thermal_per_axis: f32,
    rng: &mut SimRng,
) {
    let damp = (1.0 - damping * h).max(0.0);
    let kick = (2.0 * damping).sqrt() * thermal_per_axis * h.sqrt();
    *vel = *vel + accel * h;
    *vel = *vel * damp + Vec3::new(rng.gaussian(), rng.gaussian(), rng.gaussian()) * kick;
    clamp_speed(vel, MAX_SPEED);
}

/// Adds a transparent glass bottle wireframe (closed with a lid ring) at `center_x`.
pub(super) fn add_bottle(scene: &mut Scene3D, center_x: f32) {
    push_ring(scene, center_x, 0.0, COLOR_BOTTLE);
    push_ring(scene, center_x, BOTTLE_HEIGHT, COLOR_BOTTLE_LID);
    // A subtle ring at the neck/shoulder height marks the liquid-capacity region.
    push_ring(scene, center_x, BOTTLE_HEIGHT * 0.78, COLOR_BOTTLE);
    for i in 0..8 {
        let angle = i as f32 / 8.0 * std::f32::consts::TAU;
        let (sin, cos) = angle.sin_cos();
        scene.lines.push(sci_core::Line {
            from: Vec3::new(center_x + BOTTLE_RADIUS * cos, BOTTLE_RADIUS * sin, 0.0),
            to: Vec3::new(
                center_x + BOTTLE_RADIUS * cos,
                BOTTLE_RADIUS * sin,
                BOTTLE_HEIGHT,
            ),
            color: COLOR_BOTTLE,
            width: BOTTLE_LINE_WIDTH,
            dashed: false,
        });
    }
    // Translucent glass side wall + bottom disc (unlit polygon channel) so the
    // bottle reads as glass instead of a bare wireframe cage.
    let identity = |point: Vec3| point;
    let cylinder = crate::glass::GlassCylinder {
        center_x,
        center_y: 0.0,
        radius: BOTTLE_RADIUS,
        z_bottom: 0.0,
        z_top: BOTTLE_HEIGHT,
        sides: GLASS_SIDES,
    };
    crate::glass::push_glass_wall(scene, &identity, &cylinder, COLOR_GLASS_WALL);
    crate::glass::push_glass_bottom(
        scene,
        &identity,
        &cylinder,
        GLASS_BOTTOM_SEGMENTS,
        COLOR_GLASS_BOTTOM,
    );
    scene.shadows.push(Shadow {
        center: Vec3::new(center_x, 0.0, 0.0),
        radius_x: BOTTLE_RADIUS * 1.02,
        radius_y: BOTTLE_RADIUS * 1.02,
        alpha: SHADOW_ALPHA,
    });
}

fn push_ring(scene: &mut Scene3D, center_x: f32, z: f32, color: Rgba) {
    const SEGMENTS: usize = 36;
    for i in 0..SEGMENTS {
        let a0 = i as f32 / SEGMENTS as f32 * std::f32::consts::TAU;
        let a1 = (i + 1) as f32 / SEGMENTS as f32 * std::f32::consts::TAU;
        let (s0, c0) = a0.sin_cos();
        let (s1, c1) = a1.sin_cos();
        scene.lines.push(sci_core::Line {
            from: Vec3::new(center_x + BOTTLE_RADIUS * c0, BOTTLE_RADIUS * s0, z),
            to: Vec3::new(center_x + BOTTLE_RADIUS * c1, BOTTLE_RADIUS * s1, z),
            color,
            width: BOTTLE_LINE_WIDTH,
            dashed: false,
        });
    }
}
