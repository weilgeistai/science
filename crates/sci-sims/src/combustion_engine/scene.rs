//! Main 3D cutaway scene of the four-stroke internal combustion engine.
//!
//! The engine stands along `z` (up): the crankshaft turns around the origin in
//! the x-z plane, the cylinder sits above it (`x = 0`, head at `z ≈ 8.5–9`),
//! and the front half of the cylinder wall and head is cut away so the moving
//! piston, gas particles, valves, spark plug and combustion flame stay
//! visible.
//!
//! Kinematics (TDC at 0°, z up): with crank radius `r` and rod length `L`,
//! the crank pin is at `(r sinθ, 0, r cosθ)` and the piston pin at
//! `(0, 0, r cosθ + sqrt(L² − r² sin²θ))`, so the connecting rod always has
//! length `L` and the piston reaches TDC at 0°/360° and BDC at 180°/540°.
//! (Writing the pin as `(r cosθ, 0, r sinθ)` would make the pin-to-piston
//! distance vary with θ and break the rigid-rod constraint; the two forms
//! differ by a 90° phase.)
//!
//! Everything is a pure function of the simulation state (angle and fixed
//! particle layout); non-finite times or angles never leak into geometry.

use crate::combustion_engine::{
    CombustionEngineSim, GasParticle, IgnitionStage, STROKE_DEG, Stroke, normalize_angle,
};
use sci_core::{Label, Line, Polygon, Rgba, Scene3D, Sphere, Vec3};

// ---- 曲柄滑块几何（钉死尺寸） ----
/// Crank radius `r`.
pub(crate) const CRANK_RADIUS: f32 = 1.4;
/// Connecting-rod length `L`.
pub(crate) const ROD_LENGTH: f32 = 4.6;
/// Inner cylinder bore radius (gas particles stay inside).
pub(crate) const GAS_BORE_RADIUS: f32 = 1.55;
/// Outer radius of the semi-transparent cylinder wall.
const WALL_RADIUS: f32 = 1.72;
/// Underside of the cylinder head (= top of the gas chamber).
pub(crate) const CHAMBER_TOP: f32 = 8.45;
/// Bottom edge of the cylinder wall.
const CYLINDER_BOTTOM: f32 = 2.35;
/// Top surface of the cylinder-head slab.
const HEAD_TOP: f32 = 9.0;
/// Half extents of the translucent head slab.
const HEAD_HALF_X: f32 = 2.35;
const HEAD_HALF_Y: f32 = 1.55;
/// Piston crown sits this far above the piston pin.
const PISTON_PIN_OFFSET: f32 = 0.35;
/// Schematic particle radius.
pub(crate) const PARTICLE_RADIUS: f32 = 0.16;
/// Maximum valve lift (open offset along −z).
pub(crate) const VALVE_LIFT_MAX: f32 = 0.42;

// ---- 气门 / 火花塞 / 活塞 尺寸 ----
/// Valve seat plane (valve heads sit here when closed).
pub(crate) const VALVE_SEAT_Z: f32 = 8.35;
/// Intake valve x position (left).
pub(crate) const INTAKE_VALVE_X: f32 = -1.05;
/// Exhaust valve x position (right).
pub(crate) const EXHAUST_VALVE_X: f32 = 1.05;
/// Top of the valve stems (above the head slab).
pub(crate) const VALVE_STEM_TOP: f32 = 9.92;
/// Valve disc radius.
const VALVE_DISC_RADIUS: f32 = 0.50;
/// Valve ring spheres (give the disc a 3D rim).
const VALVE_RING_COUNT: usize = 8;
const VALVE_RING_RADIUS: f32 = 0.34;
const VALVE_SPHERE_RADIUS: f32 = 0.12;
/// Spark-plug electrode tip inside the chamber.
pub(crate) const SPARK_TIP: Vec3 = Vec3::new(0.0, 0.0, 8.16);
/// Top of the spark plug.
const SPARK_PLUG_TOP: f32 = 9.98;
/// Ignition window: spark visible for crank angles in `[360, 390]`.
pub(crate) const SPARK_START_DEG: f64 = 360.0;
pub(crate) const SPARK_END_DEG: f64 = 390.0;
/// Piston ring spheres (two rings around the skirt).
const PISTON_RING_COUNT: usize = 14;
const PISTON_RING_RADIAL: f32 = 1.18;
const PISTON_SPHERE_RADIUS: f32 = 0.28;
/// Piston crown disc.
const PISTON_CROWN_RADIUS: f32 = 1.44;
const PISTON_CROWN_SEGMENTS: usize = 16;
/// Ring z offsets relative to the piston pin.
const PISTON_RING_OFFSETS: [f32; 2] = [0.06, -0.36];
/// Piston motion arrow x position.
const PISTON_ARROW_X: f32 = 2.15;
/// Crank path circle segments.
const CRANK_PATH_SEGMENTS: usize = 40;
/// Cylinder ring segments.
const CYLINDER_RING_SEGMENTS: usize = 36;
/// Back-half cylinder wall segments.
const WALL_SEGMENTS: usize = 8;
/// Stroke label column on the right.
const STROKE_LABEL_X: f32 = 6.45;
/// Vertical positions of the four stroke labels (cycle order).
const STROKE_LABEL_Z: [f32; 4] = [8.5, 7.15, 5.8, 4.45];
/// Vertical positions of the five ignition-stage labels during the demo.
const STAGE_LABEL_Z: [f32; 5] = [8.5, 7.15, 5.8, 4.45, 3.1];

// ---- 粒子运动参数 ----
/// Particles stay this far above the piston crown / below the head.
const PARTICLE_Z_MARGIN: f32 = 0.25;
/// Radial scale of the particle slots (keeps every particle inside the bore).
const PARTICLE_RADIAL_LIMIT: f32 = 1.12;
/// Intake port mouth (below the intake valve).
const INTAKE_MOUTH: Vec3 = Vec3::new(-1.05, 0.0, 8.12);
/// Exhaust port mouth (below the exhaust valve).
const EXHAUST_MOUTH: Vec3 = Vec3::new(1.05, 0.0, 8.12);
/// Flame spheres stay this far above the piston crown / below the head.
const FLAME_Z_MARGIN: f32 = 0.55;

// ---- 配色 ----
/// Label text (light, readable on the dark canvas).
pub(crate) const COLOR_LABEL: Rgba = Rgba::rgb(241, 245, 249);
/// Inactive stroke label.
pub(crate) const COLOR_DIM: Rgba = Rgba::rgb(100, 116, 139);
/// Active stroke label.
pub(crate) const COLOR_HIGHLIGHT: Rgba = Rgba::rgb(253, 224, 71);
/// Translucent cutaway cylinder wall.
const COLOR_CYLINDER_WALL: Rgba = Rgba::with_alpha(148, 163, 184, 52);
/// Cylinder rings and cut edges.
const COLOR_CYLINDER_EDGE: Rgba = Rgba::with_alpha(148, 163, 184, 165);
/// Translucent head slab.
const COLOR_HEAD_GLASS: Rgba = Rgba::with_alpha(148, 163, 184, 72);
/// Translucent head top cover.
const COLOR_HEAD_TOP: Rgba = Rgba::with_alpha(148, 163, 184, 42);
/// Piston crown.
const COLOR_PISTON_CROWN: Rgba = Rgba::rgb(226, 232, 240);
/// Upper piston ring spheres.
const COLOR_PISTON_RING: Rgba = Rgba::rgb(203, 213, 225);
/// Lower piston ring spheres.
const COLOR_PISTON_RING_LOW: Rgba = Rgba::rgb(148, 163, 184);
/// Piston pin / crank hub / electrode dark steel.
const COLOR_DARK_STEEL: Rgba = Rgba::rgb(71, 85, 105);
/// Crank arm and crankshaft axis.
const COLOR_CRANK_ARM: Rgba = Rgba::rgb(100, 116, 139);
/// Connecting rod (light steel) — also used by tests to find the rod line.
pub(crate) const COLOR_ROD: Rgba = Rgba::rgb(226, 232, 240);
/// Width of the connecting-rod line.
pub(crate) const ROD_LINE_WIDTH: f32 = 0.30;
/// Crank pin sphere.
pub(crate) const COLOR_CRANK_PIN: Rgba = Rgba::rgb(250, 204, 21);
/// Crank path circle.
const COLOR_CRANK_PATH: Rgba = Rgba::with_alpha(148, 163, 184, 135);
/// Intake side (blue): valve, port arrow.
pub(crate) const COLOR_INTAKE: Rgba = Rgba::rgb(56, 189, 248);
/// Exhaust side (orange): valve, port arrow.
pub(crate) const COLOR_EXHAUST: Rgba = Rgba::rgb(249, 115, 22);
/// Spark plug ceramic body.
const COLOR_CERAMIC: Rgba = Rgba::rgb(241, 245, 249);
/// Spark plug metal shell.
const COLOR_PLUG_METAL: Rgba = Rgba::rgb(148, 163, 184);
/// Spark rays.
pub(crate) const COLOR_SPARK: Rgba = Rgba::rgb(254, 240, 138);
/// Spark core.
const COLOR_SPARK_CORE: Rgba = Rgba::rgb(255, 255, 255);
/// Fresh gasoline molecules (blue).
pub(crate) const COLOR_FUEL: Rgba = Rgba::rgb(96, 165, 250);
/// Fresh air molecules (cyan).
pub(crate) const COLOR_AIR: Rgba = Rgba::rgb(34, 211, 238);
/// Exhaust gas (grey).
pub(crate) const COLOR_EXHAUST_GAS: Rgba = Rgba::rgb(148, 163, 184);
/// Hot gas colours used by particles and the inset flame.
pub(crate) const COLOR_HOT_RED: Rgba = Rgba::rgb(239, 68, 68);
pub(crate) const COLOR_HOT_ORANGE: Rgba = Rgba::rgb(249, 115, 22);
pub(crate) const COLOR_HOT_YELLOW: Rgba = Rgba::rgb(253, 224, 71);
/// Piston motion arrow colours per stroke.
const COLOR_ARROW_INTAKE: Rgba = Rgba::rgb(56, 189, 248);
const COLOR_ARROW_COMPRESSION: Rgba = Rgba::rgb(250, 204, 21);
const COLOR_ARROW_POWER: Rgba = Rgba::rgb(251, 146, 60);
const COLOR_ARROW_EXHAUST: Rgba = Rgba::rgb(148, 163, 184);

/// One flame layer's radial layout entries `(radial, azimuth, height_frac, radius)`.
type FlameLayout = &'static [(f32, f32, f32, f32)];

// ---- 火焰布局（径向比例, 方位角, 高度比例, 基础半径） ----
/// Bright core spheres near the spark plug / chamber centre.
const FLAME_CORE: [(f32, f32, f32, f32); 6] = [
    (0.00, 0.00, 0.30, 0.85),
    (0.30, 0.60, 0.38, 0.78),
    (0.34, 2.20, 0.30, 0.80),
    (0.32, 3.90, 0.40, 0.76),
    (0.36, 5.30, 0.28, 0.82),
    (0.18, 1.30, 0.58, 0.72),
];
/// Mid orange layer.
const FLAME_MID: [(f32, f32, f32, f32); 6] = [
    (0.24, 2.80, 0.62, 0.70),
    (0.20, 4.60, 0.55, 0.74),
    (0.55, 0.90, 0.22, 0.66),
    (0.58, 2.50, 0.18, 0.64),
    (0.56, 4.10, 0.24, 0.66),
    (0.60, 5.60, 0.20, 0.62),
];
/// Outer red layer reaching up toward the head.
const FLAME_OUTER: [(f32, f32, f32, f32); 4] = [
    (0.12, 0.20, 0.82, 0.66),
    (0.15, 2.00, 0.86, 0.64),
    (0.10, 3.50, 0.80, 0.68),
    (0.14, 5.00, 0.84, 0.62),
];

/// Spark ray directions (unit-ish vectors in the x-z plane plus y).
const SPARK_RAY_DIRS: [(f32, f32, f32); 10] = [
    (1.0, 0.0, 0.0),
    (-1.0, 0.0, 0.0),
    (0.0, 0.0, 1.0),
    (0.0, 0.0, -1.0),
    (0.707, 0.0, 0.707),
    (-0.707, 0.0, 0.707),
    (0.707, 0.0, -0.707),
    (-0.707, 0.0, -0.707),
    (0.0, 1.0, 0.0),
    (0.0, -1.0, 0.0),
];

// ---- 运动学 ----

/// Crank pin position at `angle_deg`; TDC (0°) puts the pin at the top
/// `(0, 0, r)`. (The rod-length invariant to a piston on the z axis requires
/// `(r sinθ, 0, r cosθ)` when the crank angle is measured from TDC.)
pub(crate) fn crank_pin(angle_deg: f64) -> Vec3 {
    let theta = normalize_angle(angle_deg).to_radians() as f32;
    Vec3::new(CRANK_RADIUS * theta.sin(), 0.0, CRANK_RADIUS * theta.cos())
}

/// Piston pin height `z(θ) = r cosθ + sqrt(L² − r² sin²θ)` (z up): 6.0 at TDC
/// (0°/360°) and 3.2 at BDC (180°/540°).
pub(crate) fn piston_pin_height(angle_deg: f64) -> f32 {
    let theta = normalize_angle(angle_deg).to_radians();
    let r = f64::from(CRANK_RADIUS);
    let l = f64::from(ROD_LENGTH);
    let sin = theta.sin();
    let under = (l * l - r * r * sin * sin).max(0.0);
    let z = r * theta.cos() + under.sqrt();
    if z.is_finite() {
        z as f32
    } else {
        ROD_LENGTH - CRANK_RADIUS
    }
}

/// Piston pin position (always on the cylinder axis).
pub(crate) fn piston_pin(angle_deg: f64) -> Vec3 {
    Vec3::new(0.0, 0.0, piston_pin_height(angle_deg))
}

/// Height of the piston crown (top face) at `angle_deg`.
pub(crate) fn piston_top(angle_deg: f64) -> f32 {
    piston_pin_height(angle_deg) + PISTON_PIN_OFFSET
}

/// Intake valve lift: positive only during the intake stroke `(0°, 180°)`.
pub(crate) fn intake_valve_lift(angle_deg: f64) -> f32 {
    let angle = normalize_angle(angle_deg);
    if angle < STROKE_DEG {
        let u = (angle / STROKE_DEG) as f32;
        (std::f32::consts::PI * u).sin().max(0.0) * VALVE_LIFT_MAX
    } else {
        0.0
    }
}

/// Exhaust valve lift: positive only during the exhaust stroke `(540°, 720°)`.
pub(crate) fn exhaust_valve_lift(angle_deg: f64) -> f32 {
    let angle = normalize_angle(angle_deg);
    if angle >= 3.0 * STROKE_DEG {
        let u = ((angle - 3.0 * STROKE_DEG) / STROKE_DEG) as f32;
        (std::f32::consts::PI * u).sin().max(0.0) * VALVE_LIFT_MAX
    } else {
        0.0
    }
}

/// Whether the spark plug fires: visible for crank angles in `[360, 390]`.
pub(crate) fn is_sparking(angle_deg: f64) -> bool {
    let angle = normalize_angle(angle_deg);
    (SPARK_START_DEG..=SPARK_END_DEG).contains(&angle)
}

/// Strength of combustion during the power stroke (`0` outside `[360, 540)`):
/// 1 right after ignition, fading toward 540°.
pub(crate) fn combustion_strength(angle_deg: f64) -> f32 {
    let angle = normalize_angle(angle_deg);
    if !(SPARK_START_DEG..3.0 * STROKE_DEG).contains(&angle) {
        return 0.0;
    }
    let u = ((angle - SPARK_START_DEG) / STROKE_DEG).clamp(0.0, 1.0) as f32;
    (1.0 - u).clamp(0.0, 1.0).powf(1.4)
}

/// Piston motion arrow: `(from, tip, color, length)`. Down for intake and
/// power (blue / orange, power longest), up for compression and exhaust
/// (amber / grey).
pub(crate) fn piston_arrow(angle_deg: f64) -> (Vec3, Vec3, Rgba, f32) {
    let stroke = Stroke::from_angle(angle_deg);
    let z = piston_pin_height(angle_deg) + 0.05;
    let (dir, len, color) = match stroke {
        Stroke::Intake => (-1.0_f32, 1.0_f32, COLOR_ARROW_INTAKE),
        Stroke::Compression => (1.0, 1.3, COLOR_ARROW_COMPRESSION),
        Stroke::Power => (-1.0, 1.6, COLOR_ARROW_POWER),
        Stroke::Exhaust => (1.0, 1.05, COLOR_ARROW_EXHAUST),
    };
    let from = Vec3::new(PISTON_ARROW_X, 0.0, z);
    let tip = Vec3::new(PISTON_ARROW_X, 0.0, z + dir * len);
    (from, tip, color, len)
}

// ---- 颜色辅助 ----

/// Linear mix of two opaque colours (`t` clamped to `0..=1`).
pub(crate) fn mix_color(a: Rgba, b: Rgba, t: f32) -> Rgba {
    let t = if t.is_finite() {
        t.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let mix = |x: u8, y: u8| -> u8 {
        (f32::from(x) + (f32::from(y) - f32::from(x)) * t)
            .round()
            .clamp(0.0, 255.0) as u8
    };
    Rgba::with_alpha(mix(a.r, b.r), mix(a.g, b.g), mix(a.b, b.b), a.a)
}

/// Keeps the RGB channels and scales alpha by `factor` (`0..=1`).
fn fade(color: Rgba, factor: f32) -> Rgba {
    let factor = if factor.is_finite() {
        factor.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let alpha = (f32::from(color.a) * factor).round().clamp(0.0, 255.0) as u8;
    Rgba::with_alpha(color.r, color.g, color.b, alpha)
}

/// Heat palette: `0` dark red → `0.33` red → `0.66` orange → `1` bright yellow.
pub(crate) fn hot_color(heat: f32) -> Rgba {
    let heat = if heat.is_finite() {
        heat.clamp(0.0, 1.0)
    } else {
        0.0
    };
    if heat > 0.66 {
        mix_color(COLOR_HOT_ORANGE, COLOR_HOT_YELLOW, (heat - 0.66) / 0.34)
    } else if heat > 0.33 {
        mix_color(COLOR_HOT_RED, COLOR_HOT_ORANGE, (heat - 0.33) / 0.33)
    } else {
        mix_color(Rgba::rgb(185, 28, 28), COLOR_HOT_RED, heat / 0.33)
    }
}

// ---- 粒子位置 ----

/// Deterministic position of one gas particle inside the chamber at
/// `angle_deg`, ignoring intake arrival / exhaust exit.
fn chamber_position(angle_deg: f64, particle: &GasParticle) -> Vec3 {
    let lo = piston_top(angle_deg) + PARTICLE_Z_MARGIN;
    let hi = CHAMBER_TOP - PARTICLE_Z_MARGIN;
    let height = (hi - lo).max(0.1);
    let z = lo + height * (0.06 + 0.88 * particle.height);
    let theta = normalize_angle(angle_deg).to_radians() as f32;
    let swirl = 1.0 + 0.08 * (2.0 * theta + particle.phase).sin();
    // Keep the particle (centre + radius) comfortably inside the inner bore.
    let max_radius = GAS_BORE_RADIUS - PARTICLE_RADIUS - 0.06;
    let radius = (particle.radial * PARTICLE_RADIAL_LIMIT * swirl).min(max_radius);
    Vec3::new(
        radius * particle.azimuth.cos(),
        radius * particle.azimuth.sin(),
        z,
    )
}

fn port_mouth(mouth: Vec3, particle: &GasParticle) -> Vec3 {
    Vec3::new(
        mouth.x + 0.22 * particle.phase.cos(),
        mouth.y + 0.22 * particle.phase.sin(),
        mouth.z,
    )
}

/// Position and colour of one gas particle at `angle_deg`, or `None` when the
/// particle has not entered yet (intake) or has already left (exhaust).
///
/// * Intake: stream in from the intake port and spread into the chamber.
/// * Compression: blue/cyan mixture pushed up with the piston.
/// * Power: hot yellow/orange/red gas expanding down with the piston.
/// * Exhaust: grey gas pushed out through the exhaust port.
pub(crate) fn particle_at(angle_deg: f64, particle: &GasParticle) -> Option<(Vec3, Rgba)> {
    let angle = normalize_angle(angle_deg);
    let mixture = if particle.fuel { COLOR_FUEL } else { COLOR_AIR };
    match Stroke::from_angle(angle) {
        Stroke::Intake => {
            let progress = angle / STROKE_DEG;
            let arrive = f64::from(particle.arrive);
            if progress <= arrive {
                return None;
            }
            let s = ((progress - arrive) / (1.0 - arrive)).clamp(0.0, 1.0);
            let eased = (s * s * (3.0 - 2.0 * s)) as f32;
            let from = port_mouth(INTAKE_MOUTH, particle);
            let target = chamber_position(angle, particle);
            Some((from + (target - from) * eased, mixture))
        }
        Stroke::Compression => Some((chamber_position(angle, particle), mixture)),
        Stroke::Power => {
            let strength = combustion_strength(angle);
            let heat = (strength * (0.55 + 0.45 * particle.height)).clamp(0.0, 1.0);
            Some((chamber_position(angle, particle), hot_color(heat)))
        }
        Stroke::Exhaust => {
            let progress = (angle - 3.0 * STROKE_DEG) / STROKE_DEG;
            let exit_at = 0.14 + 0.72 * (1.0 - particle.height);
            if progress >= f64::from(exit_at) {
                return None;
            }
            let s = (progress / f64::from(exit_at)).clamp(0.0, 1.0);
            let eased = (s * s * (3.0 - 2.0 * s)) as f32;
            let target = chamber_position(angle, particle);
            let mouth = port_mouth(EXHAUST_MOUTH, particle);
            Some((target + (mouth - target) * eased, COLOR_EXHAUST_GAS))
        }
    }
}

// ---- 基础图元 ----

fn push_sphere(scene: &mut Scene3D, center: Vec3, radius: f32, color: Rgba) {
    scene.spheres.push(Sphere {
        center,
        radius,
        color,
    });
}

fn push_line(scene: &mut Scene3D, from: Vec3, to: Vec3, color: Rgba, width: f32) {
    scene.lines.push(Line {
        from,
        to,
        color,
        width,
        dashed: false,
    });
}

fn push_polygon(scene: &mut Scene3D, corners: Vec<Vec3>, color: Rgba) {
    scene.polygons.push(Polygon { corners, color });
}

fn push_label(scene: &mut Scene3D, at: Vec3, text: &'static str, color: Rgba, size: f32) {
    scene.labels.push(Label {
        at,
        text,
        color,
        size,
    });
}

/// Circle of points in the x-y plane around `(0, 0, z)`.
fn ring_points(z: f32, radius: f32, segments: usize) -> Vec<Vec3> {
    (0..segments)
        .map(|index| {
            let angle = std::f32::consts::TAU * index as f32 / segments as f32;
            Vec3::new(radius * angle.cos(), radius * angle.sin(), z)
        })
        .collect()
}

fn push_circle(scene: &mut Scene3D, z: f32, radius: f32, segments: usize, color: Rgba, width: f32) {
    let points = ring_points(z, radius, segments);
    for index in 0..points.len() {
        let from = points[index];
        let to = points[(index + 1) % points.len()];
        push_line(scene, from, to, color, width);
    }
}

/// Horizontal disc polygon filled with `color`.
fn push_disc(scene: &mut Scene3D, center: Vec3, radius: f32, segments: usize, color: Rgba) {
    let corners = ring_points(center.z, radius, segments)
        .into_iter()
        .map(|point| Vec3::new(point.x + center.x, point.y + center.y, point.z))
        .collect();
    push_polygon(scene, corners, color);
}

// ---- 场景部件 ----

/// Cutaway cylinder: translucent back half-wall, edge rings and cut edges.
fn push_cylinder(scene: &mut Scene3D) {
    for index in 0..WALL_SEGMENTS {
        let a0 = std::f32::consts::PI * index as f32 / WALL_SEGMENTS as f32;
        let a1 = std::f32::consts::PI * (index + 1) as f32 / WALL_SEGMENTS as f32;
        let p0 = Vec3::new(WALL_RADIUS * a0.cos(), WALL_RADIUS * a0.sin(), 0.0);
        let p1 = Vec3::new(WALL_RADIUS * a1.cos(), WALL_RADIUS * a1.sin(), 0.0);
        let corners = vec![
            Vec3::new(p0.x, p0.y, CYLINDER_BOTTOM),
            Vec3::new(p1.x, p1.y, CYLINDER_BOTTOM),
            Vec3::new(p1.x, p1.y, CHAMBER_TOP),
            Vec3::new(p0.x, p0.y, CHAMBER_TOP),
        ];
        push_polygon(scene, corners, COLOR_CYLINDER_WALL);
    }
    // Top and bottom rings (full circles make the bore read as a cylinder).
    push_circle(
        scene,
        CHAMBER_TOP,
        WALL_RADIUS,
        CYLINDER_RING_SEGMENTS,
        COLOR_CYLINDER_EDGE,
        0.07,
    );
    push_circle(
        scene,
        CYLINDER_BOTTOM,
        WALL_RADIUS,
        CYLINDER_RING_SEGMENTS,
        COLOR_CYLINDER_EDGE,
        0.07,
    );
    // Two cut edges at the front (y = 0, x = ±WALL_RADIUS).
    for side in [-1.0_f32, 1.0] {
        push_line(
            scene,
            Vec3::new(side * WALL_RADIUS, 0.0, CYLINDER_BOTTOM),
            Vec3::new(side * WALL_RADIUS, 0.0, CHAMBER_TOP),
            COLOR_CYLINDER_EDGE,
            0.09,
        );
    }
}

/// Translucent cylinder-head slab behind the valves and spark plug.
fn push_head(scene: &mut Scene3D) {
    let back = vec![
        Vec3::new(-HEAD_HALF_X, HEAD_HALF_Y, CHAMBER_TOP),
        Vec3::new(HEAD_HALF_X, HEAD_HALF_Y, CHAMBER_TOP),
        Vec3::new(HEAD_HALF_X, HEAD_HALF_Y, HEAD_TOP),
        Vec3::new(-HEAD_HALF_X, HEAD_HALF_Y, HEAD_TOP),
    ];
    push_polygon(scene, back, COLOR_HEAD_GLASS);
    let top = vec![
        Vec3::new(-HEAD_HALF_X, -HEAD_HALF_Y, HEAD_TOP),
        Vec3::new(HEAD_HALF_X, -HEAD_HALF_Y, HEAD_TOP),
        Vec3::new(HEAD_HALF_X, HEAD_HALF_Y, HEAD_TOP),
        Vec3::new(-HEAD_HALF_X, HEAD_HALF_Y, HEAD_TOP),
    ];
    push_polygon(scene, top, COLOR_HEAD_TOP);
    // Front top edge and the two front posts.
    push_line(
        scene,
        Vec3::new(-HEAD_HALF_X, 0.0, HEAD_TOP),
        Vec3::new(HEAD_HALF_X, 0.0, HEAD_TOP),
        COLOR_CYLINDER_EDGE,
        0.08,
    );
    for side in [-1.0_f32, 1.0] {
        push_line(
            scene,
            Vec3::new(side * HEAD_HALF_X, 0.0, CHAMBER_TOP),
            Vec3::new(side * HEAD_HALF_X, 0.0, HEAD_TOP),
            COLOR_CYLINDER_EDGE,
            0.08,
        );
    }
}

/// Crankshaft: rotation axis, crank path circle, arm, hub and crank pin.
fn push_crank(scene: &mut Scene3D, angle: f64) {
    let pin = crank_pin(angle);
    // Shaft axis along y through the origin.
    push_line(
        scene,
        Vec3::new(0.0, -1.25, 0.0),
        Vec3::new(0.0, 1.25, 0.0),
        COLOR_CRANK_ARM,
        0.22,
    );
    // Crank pin path circle in the x-z plane (y = 0).
    for index in 0..CRANK_PATH_SEGMENTS {
        let a0 = std::f32::consts::TAU * index as f32 / CRANK_PATH_SEGMENTS as f32;
        let a1 = std::f32::consts::TAU * (index + 1) as f32 / CRANK_PATH_SEGMENTS as f32;
        push_line(
            scene,
            Vec3::new(CRANK_RADIUS * a0.sin(), 0.0, CRANK_RADIUS * a0.cos()),
            Vec3::new(CRANK_RADIUS * a1.sin(), 0.0, CRANK_RADIUS * a1.cos()),
            COLOR_CRANK_PATH,
            0.06,
        );
    }
    // Arm from the hub to the crank pin.
    push_line(scene, Vec3::ZERO, pin, COLOR_CRANK_ARM, 0.36);
    push_sphere(scene, Vec3::ZERO, 0.42, COLOR_DARK_STEEL);
    push_sphere(scene, pin, 0.24, COLOR_CRANK_PIN);
}

/// Piston: crown disc, two rings of steel spheres and the piston pin.
fn push_piston(scene: &mut Scene3D, angle: f64) {
    let pin = piston_pin(angle);
    let crown_z = pin.z + PISTON_PIN_OFFSET;
    push_disc(
        scene,
        Vec3::new(0.0, 0.0, crown_z),
        PISTON_CROWN_RADIUS,
        PISTON_CROWN_SEGMENTS,
        COLOR_PISTON_CROWN,
    );
    for (ring_index, offset) in PISTON_RING_OFFSETS.iter().enumerate() {
        let color = if ring_index == 0 {
            COLOR_PISTON_RING
        } else {
            COLOR_PISTON_RING_LOW
        };
        for index in 0..PISTON_RING_COUNT {
            let a = std::f32::consts::TAU * index as f32 / PISTON_RING_COUNT as f32;
            push_sphere(
                scene,
                Vec3::new(
                    PISTON_RING_RADIAL * a.cos(),
                    PISTON_RING_RADIAL * a.sin(),
                    pin.z + offset,
                ),
                PISTON_SPHERE_RADIUS,
                color,
            );
        }
    }
    push_sphere(scene, pin, 0.23, COLOR_DARK_STEEL);
}

/// Connecting rod from the crank pin to the piston pin.
fn push_rod(scene: &mut Scene3D, angle: f64) {
    push_line(
        scene,
        crank_pin(angle),
        piston_pin(angle),
        COLOR_ROD,
        ROD_LINE_WIDTH,
    );
}

/// Valve stem, cap, lifted disc and rim ring spheres.
fn push_valve(scene: &mut Scene3D, x: f32, lift: f32, base: Rgba) {
    let lift = if lift.is_finite() {
        lift.clamp(0.0, VALVE_LIFT_MAX)
    } else {
        0.0
    };
    let open = lift / VALVE_LIFT_MAX;
    let color = mix_color(base, Rgba::rgb(255, 255, 255), 0.28 * open);
    let head = Vec3::new(x, 0.0, VALVE_SEAT_Z - lift);
    // Stem and cap above the head slab.
    push_line(scene, head, Vec3::new(x, 0.0, VALVE_STEM_TOP), color, 0.16);
    push_sphere(scene, Vec3::new(x, 0.0, VALVE_STEM_TOP), 0.23, color);
    // Disc polygon (the open lift lowers it into the chamber).
    push_disc(scene, head, VALVE_DISC_RADIUS, 12, fade(color, 0.92));
    // Rim spheres give the disc a 3D body.
    for index in 0..VALVE_RING_COUNT {
        let a = std::f32::consts::TAU * index as f32 / VALVE_RING_COUNT as f32;
        push_sphere(
            scene,
            Vec3::new(
                head.x + VALVE_RING_RADIUS * a.cos(),
                VALVE_RING_RADIUS * a.sin(),
                head.z,
            ),
            VALVE_SPHERE_RADIUS,
            color,
        );
    }
}

/// Intake (left, blue) and exhaust (right, orange) ports as flow arrows.
fn push_ports(scene: &mut Scene3D) {
    // Intake: fresh mixture flows right, into the head.
    push_line(
        scene,
        Vec3::new(-3.35, 0.0, 10.25),
        Vec3::new(-1.85, 0.0, 10.25),
        fade(COLOR_INTAKE, 0.75),
        0.24,
    );
    push_line(
        scene,
        Vec3::new(-1.85, 0.0, 10.25),
        Vec3::new(-2.2, 0.0, 10.49),
        fade(COLOR_INTAKE, 0.75),
        0.20,
    );
    push_line(
        scene,
        Vec3::new(-1.85, 0.0, 10.25),
        Vec3::new(-2.2, 0.0, 10.01),
        fade(COLOR_INTAKE, 0.75),
        0.20,
    );
    // Exhaust: burnt gas flows right, out of the head.
    push_line(
        scene,
        Vec3::new(1.85, 0.0, 10.25),
        Vec3::new(3.35, 0.0, 10.25),
        fade(COLOR_EXHAUST, 0.75),
        0.24,
    );
    push_line(
        scene,
        Vec3::new(3.35, 0.0, 10.25),
        Vec3::new(3.0, 0.0, 10.49),
        fade(COLOR_EXHAUST, 0.75),
        0.20,
    );
    push_line(
        scene,
        Vec3::new(3.35, 0.0, 10.25),
        Vec3::new(3.0, 0.0, 10.01),
        fade(COLOR_EXHAUST, 0.75),
        0.20,
    );
}

/// Spark plug at the top centre, electrode tip at [`SPARK_TIP`].
fn push_spark_plug(scene: &mut Scene3D) {
    // Ceramic body.
    push_line(
        scene,
        Vec3::new(0.0, 0.0, 8.72),
        Vec3::new(0.0, 0.0, SPARK_PLUG_TOP),
        COLOR_CERAMIC,
        0.34,
    );
    push_sphere(
        scene,
        Vec3::new(0.0, 0.0, SPARK_PLUG_TOP),
        0.22,
        COLOR_PLUG_METAL,
    );
    // Metal shell below the head top.
    push_line(
        scene,
        Vec3::new(0.0, 0.0, 8.34),
        Vec3::new(0.0, 0.0, 8.72),
        COLOR_PLUG_METAL,
        0.26,
    );
    // Electrode reaching the tip.
    push_line(
        scene,
        SPARK_TIP,
        Vec3::new(0.0, 0.0, 8.34),
        COLOR_DARK_STEEL,
        0.11,
    );
    push_sphere(scene, SPARK_TIP, 0.13, COLOR_DARK_STEEL);
}

/// Spark flash at the plug tip during the ignition window.
fn push_spark_flash(scene: &mut Scene3D) {
    // Glow colour is kept out of the flame-palette range used by tests.
    push_sphere(scene, SPARK_TIP, 0.50, Rgba::with_alpha(255, 248, 190, 100));
    push_sphere(scene, SPARK_TIP, 0.22, COLOR_SPARK_CORE);
    for (dx, dy, dz) in SPARK_RAY_DIRS {
        let dir = Vec3::new(dx, dy, dz).normalized_or(Vec3::new(0.0, 0.0, 1.0));
        push_line(scene, SPARK_TIP, SPARK_TIP + dir * 0.58, COLOR_SPARK, 0.10);
    }
}

fn push_flame_layer(
    scene: &mut Scene3D,
    angle: f64,
    strength: f32,
    layout: &[(f32, f32, f32, f32)],
    color: Rgba,
    base_alpha: f32,
) {
    let lo = piston_top(angle) + FLAME_Z_MARGIN;
    let hi = CHAMBER_TOP - FLAME_Z_MARGIN - 0.05;
    let height = (hi - lo).max(0.1);
    let grow = 0.4 + 0.6 * strength;
    let alpha = (base_alpha * (0.3 + 0.7 * strength))
        .round()
        .clamp(0.0, 255.0) as u8;
    let fill = Rgba::with_alpha(color.r, color.g, color.b, alpha);
    for &(radial, azimuth, height_frac, base_radius) in layout {
        let r = radial * 0.95;
        let z = lo + height * (0.12 + 0.76 * height_frac);
        push_sphere(
            scene,
            Vec3::new(r * azimuth.cos(), r * azimuth.sin(), z),
            base_radius * grow,
            fill,
        );
    }
}

/// Translucent flame layers filling the chamber during the power stroke.
fn push_flame(scene: &mut Scene3D, angle: f64, strength: f32) {
    let core = mix_color(COLOR_HOT_YELLOW, COLOR_HOT_ORANGE, 1.0 - strength);
    let mid = mix_color(COLOR_HOT_ORANGE, COLOR_HOT_RED, 1.0 - strength);
    push_flame_layer(scene, angle, strength, &FLAME_OUTER, COLOR_HOT_RED, 120.0);
    push_flame_layer(scene, angle, strength, &FLAME_MID, mid, 160.0);
    push_flame_layer(scene, angle, strength, &FLAME_CORE, core, 195.0);
}

/// Extra lightning arcs and pulsing glow drawn during the demo's spark stage.
/// (Normal-cycle sparks stay exactly the standard rays checked by tests.)
fn push_ignition_spark(scene: &mut Scene3D, time: f64, progress: f32) {
    push_spark_flash(scene);
    let pulse = 0.75 + 0.25 * (time * 18.0).sin() as f32;
    let p = progress.clamp(0.0, 1.0);
    let grow = (0.55 + 0.45 * p) * pulse;
    let ground = SPARK_TIP + Vec3::new(0.52, 0.0, -0.34);
    // Two jagged arcs hopping across the electrode gap.
    for (offset, width) in [(0.0_f32, 0.11_f32), (0.16, 0.07)] {
        let points = [
            SPARK_TIP,
            SPARK_TIP + Vec3::new(0.14, 0.05, -0.10 + offset * 0.4),
            SPARK_TIP + Vec3::new(0.30, -0.05, -0.16 - offset * 0.3),
            ground + Vec3::new(0.0, 0.0, offset),
        ];
        for pair in points.windows(2) {
            push_line(scene, pair[0], pair[1], COLOR_SPARK, width * grow);
        }
    }
    push_sphere(
        scene,
        SPARK_TIP + Vec3::new(0.24, 0.0, -0.14),
        0.10 * grow,
        COLOR_SPARK_CORE,
    );
}

/// Small bright flame kernel growing around the spark tip (demo kernel stage).
fn push_flame_kernel(scene: &mut Scene3D, progress: f32) {
    let p = progress.clamp(0.0, 1.0);
    let offsets: [(f32, f32, f32, f32); 4] = [
        (0.0, 0.0, 0.0, 0.30),
        (0.22, 0.05, -0.24, 0.24),
        (-0.20, -0.06, -0.26, 0.23),
        (0.05, 0.12, -0.46, 0.20),
    ];
    let spread = 0.25 + 0.75 * p;
    let radius_scale = 0.35 + 0.65 * p;
    let alpha = (120.0 + 110.0 * p).round().clamp(0.0, 255.0) as u8;
    for (dx, dy, dz, base) in offsets {
        let center = SPARK_TIP + Vec3::new(dx, dy, dz) * spread;
        let heat = 0.55 + 0.45 * p;
        let color = hot_color(heat);
        push_sphere(
            scene,
            center,
            base * radius_scale,
            Rgba::with_alpha(color.r, color.g, color.b, alpha),
        );
    }
}

/// Glowing kernel at the spark tip used by the inset (same five-ish shapes).
pub(crate) fn push_flame_kernel_inset(scene: &mut Scene3D, tip: Vec3, progress: f32, scale: f32) {
    let p = progress.clamp(0.0, 1.0);
    let offsets: [(f32, f32, f32, f32); 4] = [
        (0.0, 0.0, 0.0, 0.34),
        (0.18, 0.04, -0.20, 0.27),
        (-0.17, -0.04, -0.22, 0.26),
        (0.04, 0.10, -0.38, 0.22),
    ];
    let spread = 0.25 + 0.75 * p;
    let radius_scale = (0.35 + 0.65 * p) * scale;
    let alpha = (120.0 + 110.0 * p).round().clamp(0.0, 255.0) as u8;
    for (dx, dy, dz, base) in offsets {
        let center = tip + Vec3::new(dx, dy, dz) * spread;
        let heat = 0.55 + 0.45 * p;
        let color = hot_color(heat);
        push_sphere(
            scene,
            center,
            base * radius_scale,
            Rgba::with_alpha(color.r, color.g, color.b, alpha),
        );
    }
}

/// Flame front spreading outward from the spark tip during propagation.
fn push_flame_front(scene: &mut Scene3D, angle: f64, progress: f32) {
    let p = progress.clamp(0.0, 1.0);
    let front = 0.25 + 0.75 * p;
    let grow = 0.4 + 0.6 * p;
    let lo = piston_top(angle) + FLAME_Z_MARGIN;
    let hi = CHAMBER_TOP - FLAME_Z_MARGIN - 0.05;
    let height = (hi - lo).max(0.1);
    let layers: [(FlameLayout, Rgba, f32); 3] = [
        (&FLAME_OUTER, COLOR_HOT_RED, 115.0),
        (&FLAME_MID, COLOR_HOT_ORANGE, 160.0),
        (&FLAME_CORE, COLOR_HOT_YELLOW, 205.0),
    ];
    for (layout, color, base_alpha) in layers {
        let alpha = (base_alpha * (0.45 + 0.55 * p)).round().clamp(0.0, 255.0) as u8;
        let fill = Rgba::with_alpha(color.r, color.g, color.b, alpha);
        for &(radial, azimuth, height_frac, base_radius) in layout {
            let r = radial * 0.95;
            let z = lo + height * (0.12 + 0.76 * height_frac);
            let full = Vec3::new(r * azimuth.cos(), r * azimuth.sin(), z);
            let center = SPARK_TIP + (full - SPARK_TIP) * front;
            push_sphere(scene, center, base_radius * grow, fill);
        }
    }
}

/// Piston motion arrow (down/up, colour and length by stroke).
fn push_piston_arrow(scene: &mut Scene3D, angle: f64) {
    let (from, tip, color, _) = piston_arrow(angle);
    let up = tip.z > from.z;
    let back = if up { -1.0_f32 } else { 1.0 };
    push_line(scene, from, tip, color, 0.18);
    for side in [-0.26_f32, 0.26] {
        push_line(
            scene,
            tip,
            Vec3::new(tip.x + side, 0.0, tip.z + back * 0.36),
            color,
            0.16,
        );
    }
}

/// Gas particles: deterministic positions and colours for the current angle.
fn push_gas(scene: &mut Scene3D, angle: f64, gas: &[GasParticle]) {
    for particle in gas {
        if let Some((pos, color)) = particle_at(angle, particle) {
            push_sphere(scene, pos, PARTICLE_RADIUS, color);
        }
    }
}

/// Component labels plus the four stroke labels with the active one lit up.
/// During the ignition demo an extra left-hand list of the five stages is shown
/// with the active stage highlighted.
fn push_labels(
    scene: &mut Scene3D,
    angle: f64,
    stroke: Stroke,
    demo_stage: Option<(IgnitionStage, f32)>,
) {
    push_label(
        scene,
        Vec3::new(0.0, 0.0, 11.9),
        "四冲程内燃机 (four-stroke engine)",
        COLOR_LABEL,
        11.5,
    );
    push_label(
        scene,
        Vec3::new(0.0, 0.0, 10.9),
        "火花塞 (spark plug)",
        COLOR_LABEL,
        8.0,
    );
    push_label(
        scene,
        Vec3::new(-2.9, 0.0, 8.9),
        "进气门 (intake valve)",
        COLOR_LABEL,
        8.0,
    );
    push_label(
        scene,
        Vec3::new(2.9, 0.0, 8.9),
        "排气门 (exhaust valve)",
        COLOR_LABEL,
        8.0,
    );
    push_label(
        scene,
        Vec3::new(-3.9, 0.0, 6.4),
        "气缸 (cylinder)",
        COLOR_LABEL,
        8.0,
    );
    push_label(
        scene,
        Vec3::new(3.5, 0.0, piston_pin_height(angle) + 0.3),
        "活塞 (piston)",
        COLOR_LABEL,
        8.0,
    );
    push_label(
        scene,
        Vec3::new(3.5, 0.0, 2.05),
        "连杆 (connecting rod)",
        COLOR_LABEL,
        8.0,
    );
    push_label(
        scene,
        Vec3::new(0.0, 0.0, -2.25),
        "曲轴 (crankshaft)",
        COLOR_LABEL,
        8.0,
    );
    for (index, candidate) in Stroke::ALL.into_iter().enumerate() {
        let active = candidate == stroke;
        let color = if active { COLOR_HIGHLIGHT } else { COLOR_DIM };
        let size = if active { 10.5 } else { 8.5 };
        push_label(
            scene,
            Vec3::new(STROKE_LABEL_X, 0.0, STROKE_LABEL_Z[index]),
            candidate.name_zh(),
            color,
            size,
        );
    }
    if let Some((stage, _)) = demo_stage {
        push_label(
            scene,
            Vec3::new(-STROKE_LABEL_X, 0.0, 9.8),
            "点火过程模拟 (ignition)",
            COLOR_LABEL,
            10.0,
        );
        for (index, candidate) in IgnitionStage::ALL.into_iter().enumerate() {
            let active = candidate == stage;
            let color = if active { COLOR_HIGHLIGHT } else { COLOR_DIM };
            let size = if active { 10.0 } else { 8.2 };
            push_label(
                scene,
                Vec3::new(-STROKE_LABEL_X, 0.0, STAGE_LABEL_Z[index]),
                candidate.name_zh(),
                color,
                size,
            );
        }
    }
}

/// Fills the main 3D scene for the current crank angle (pure read of `sim`).
pub(crate) fn add_engine_scene(sim: &CombustionEngineSim, scene: &mut Scene3D) {
    let angle = sim.effective_angle();
    let stroke = Stroke::from_angle(angle);
    let time = if sim.time.is_finite() { sim.time } else { 0.0 };
    let demo = sim.ignition_stage();
    let normal_strength = combustion_strength(angle);
    push_cylinder(scene);
    push_head(scene);
    push_crank(scene, angle);
    push_rod(scene, angle);
    push_piston(scene, angle);
    push_gas(scene, angle, &sim.gas);
    if let Some((stage, progress)) = demo {
        match stage {
            IgnitionStage::CompressionEnd => {}
            IgnitionStage::Spark => push_ignition_spark(scene, time, progress),
            IgnitionStage::Kernel => push_flame_kernel(scene, progress),
            IgnitionStage::Propagation => push_flame_front(scene, angle, progress),
            IgnitionStage::Expansion => {
                let strength = (0.95 - 0.45 * progress).clamp(0.1, 1.0);
                push_flame(scene, angle, strength);
            }
        }
    } else {
        if normal_strength > 0.0 {
            push_flame(scene, angle, normal_strength);
        }
        if is_sparking(angle) {
            push_spark_flash(scene);
        }
    }
    push_valve(
        scene,
        INTAKE_VALVE_X,
        intake_valve_lift(angle),
        COLOR_INTAKE,
    );
    push_valve(
        scene,
        EXHAUST_VALVE_X,
        exhaust_valve_lift(angle),
        COLOR_EXHAUST,
    );
    push_ports(scene);
    push_spark_plug(scene);
    push_piston_arrow(scene, angle);
    push_labels(scene, angle, stroke, demo);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combustion_engine::{GAS_PARTICLE_COUNT, sample_gas_particles};
    use sci_core::Simulation;

    const FLAME_TOTAL: usize = FLAME_CORE.len() + FLAME_MID.len() + FLAME_OUTER.len();
    const STROKE_LABEL_TEXTS: [&str; 4] = ["吸气冲程", "压缩冲程", "做功冲程", "排气冲程"];

    fn sim_at(angle: f64) -> CombustionEngineSim {
        let mut sim = CombustionEngineSim::new();
        sim.reset(11);
        sim.set_angle_deg(angle);
        sim
    }

    fn scene_at(angle: f64) -> Scene3D {
        let sim = sim_at(angle);
        let mut scene = Scene3D::default();
        add_engine_scene(&sim, &mut scene);
        scene
    }

    /// Translucent flame-palette spheres (excludes opaque parts and the spark).
    fn flame_spheres(scene: &Scene3D) -> Vec<&Sphere> {
        scene
            .spheres
            .iter()
            .filter(|s| s.color.a < 255 && s.color.r >= 180 && s.color.g <= 240 && s.color.b <= 140)
            .collect()
    }

    fn assert_scene_finite(scene: &Scene3D, context: &str) {
        for sphere in &scene.spheres {
            assert!(
                sphere.center.is_finite(),
                "{context}: 球心非有限 {:?}",
                sphere.center
            );
            assert!(
                sphere.radius.is_finite() && sphere.radius >= 0.0,
                "{context}: 球半径非有限 {}",
                sphere.radius
            );
        }
        for line in &scene.lines {
            assert!(
                line.from.is_finite() && line.to.is_finite(),
                "{context}: 线端点非有限"
            );
            assert!(
                line.width.is_finite() && line.width >= 0.0,
                "{context}: 线宽非有限"
            );
        }
        for polygon in &scene.polygons {
            assert!(polygon.corners.len() >= 3, "{context}: 多边形少于 3 个顶点");
            for corner in &polygon.corners {
                assert!(corner.is_finite(), "{context}: 多边形顶点非有限 {corner:?}");
            }
        }
        for label in &scene.labels {
            assert!(
                label.at.is_finite(),
                "{context}: 标签锚点非有限 {:?}",
                label.at
            );
            assert!(
                label.size.is_finite() && label.size > 0.0,
                "{context}: 标签字号非有限 {}",
                label.size
            );
        }
    }

    #[test]
    fn crank_slider_kinematics_tdc_bdc_symmetry_and_rod_invariant() {
        let top = ROD_LENGTH + CRANK_RADIUS;
        let bottom = ROD_LENGTH - CRANK_RADIUS;
        // TDC at 0°/360°, BDC at 180°/540°.
        assert!(
            (piston_pin_height(0.0) - top).abs() < 1e-4,
            "{}",
            piston_pin_height(0.0)
        );
        assert!((piston_pin_height(360.0) - top).abs() < 1e-4);
        assert!((piston_pin_height(720.0) - top).abs() < 1e-4);
        assert!((piston_pin_height(180.0) - bottom).abs() < 1e-4);
        assert!((piston_pin_height(540.0) - bottom).abs() < 1e-4);
        // Crank pin sits on the crank circle; top at 0°, bottom at 180°.
        for step in 0..=72 {
            let angle = step as f64 * 10.0;
            let pin = crank_pin(angle);
            let radius = (pin.x * pin.x + pin.z * pin.z).sqrt();
            assert!((radius - CRANK_RADIUS).abs() < 1e-4, "angle {angle}");
            assert_eq!(pin.y, 0.0);
            // Rod length is constant L for every crank angle.
            let rod = (pin - piston_pin(angle)).length();
            assert!(
                (rod - ROD_LENGTH).abs() < 1e-3,
                "angle {angle}: rod length {rod}"
            );
        }
        let top_pin = crank_pin(0.0);
        assert!(top_pin.z > 1.0 && top_pin.x.abs() < 1e-5);
        let bottom_pin = crank_pin(180.0);
        assert!(bottom_pin.z < -1.0 && bottom_pin.x.abs() < 1e-5);
        assert!(piston_pin(360.0).z > piston_pin(180.0).z);
        assert_eq!(piston_pin(90.0).x, 0.0);
        assert_eq!(piston_pin(90.0).y, 0.0);
        // Symmetry: z(θ) = z(360° − θ) for θ in (0°, 180°), and likewise in
        // the second revolution.
        for angle in [15.0, 45.0, 75.0, 120.0, 165.0] {
            assert!(
                (piston_pin_height(angle) - piston_pin_height(360.0 - angle)).abs() < 1e-4,
                "symmetry at {angle}"
            );
            assert!((piston_pin_height(angle + 360.0) - piston_pin_height(angle)).abs() < 1e-4);
            assert!((piston_pin_height(720.0 - angle) - piston_pin_height(angle)).abs() < 1e-4);
        }
    }

    #[test]
    fn piston_moves_down_up_down_up_in_the_four_strokes() {
        fn samples(start: f64) -> Vec<f32> {
            (0..=36)
                .map(|step| piston_pin_height(start + step as f64 * 5.0))
                .collect()
        }
        // Intake: strictly decreasing (down).
        let intake = samples(0.0);
        for pair in intake.windows(2) {
            assert!(pair[0] > pair[1], "intake should go down: {pair:?}");
        }
        // Compression: strictly increasing (up).
        let compression = samples(180.0);
        for pair in compression.windows(2) {
            assert!(pair[0] < pair[1], "compression should go up: {pair:?}");
        }
        // Power: strictly decreasing (down).
        let power = samples(360.0);
        for pair in power.windows(2) {
            assert!(pair[0] > pair[1], "power should go down: {pair:?}");
        }
        // Exhaust: strictly increasing (up).
        let exhaust = samples(540.0);
        for pair in exhaust.windows(2) {
            assert!(pair[0] < pair[1], "exhaust should go up: {pair:?}");
        }
        // End of exhaust wraps to 0° (TDC at both 0° and 720°).
        assert!((piston_pin_height(720.0) - piston_pin_height(0.0)).abs() < 1e-4);
        // Compression and exhaust both end at TDC; intake and power at BDC.
        assert!((piston_pin_height(360.0) - piston_pin_height(0.0)).abs() < 1e-4);
        assert!((piston_pin_height(540.0) - piston_pin_height(180.0)).abs() < 1e-4);
    }

    #[test]
    fn scene_rod_and_crank_geometry_matches_kinematics() {
        for angle in [
            0.0, 37.0, 90.0, 180.0, 270.0, 360.0, 450.0, 540.0, 630.0, 719.5,
        ] {
            let scene = scene_at(angle);
            let pin = crank_pin(angle);
            let piston = piston_pin(angle);
            // Connecting rod: the light-steel line with the pinned width.
            let rods: Vec<&Line> = scene
                .lines
                .iter()
                .filter(|l| l.color == COLOR_ROD && (l.width - ROD_LINE_WIDTH).abs() < 1e-6)
                .collect();
            assert_eq!(rods.len(), 1, "angle {angle} rod count");
            let rod = rods[0];
            assert!((rod.from - pin).length() < 1e-4, "angle {angle}: rod start");
            assert!((rod.to - piston).length() < 1e-4, "angle {angle}: rod end");
            assert!(
                ((rod.from - rod.to).length() - ROD_LENGTH).abs() < 1e-3,
                "angle {angle}: rod length"
            );
            assert!(!rod.dashed);
            // Crank arm: dark-steel line from the origin to the crank pin.
            assert!(
                scene.lines.iter().any(|l| l.color == COLOR_CRANK_ARM
                    && (l.width - 0.36).abs() < 1e-6
                    && (l.from - Vec3::ZERO).length() < 1e-4
                    && (l.to - pin).length() < 1e-4),
                "angle {angle}: crank arm"
            );
            // Crank pin sphere and piston pin sphere follow the kinematics.
            assert!(
                scene
                    .spheres
                    .iter()
                    .any(|s| s.color == COLOR_CRANK_PIN && (s.center - pin).length() < 1e-4),
                "angle {angle}: crank pin sphere"
            );
            assert!(
                scene
                    .spheres
                    .iter()
                    .any(|s| s.color == COLOR_DARK_STEEL && (s.center - piston).length() < 1e-4),
                "angle {angle}: piston pin sphere"
            );
            // Crank path circle: 40 short segments on radius r, y = 0.
            let path: Vec<&Line> = scene
                .lines
                .iter()
                .filter(|l| l.color == COLOR_CRANK_PATH)
                .collect();
            assert_eq!(path.len(), CRANK_PATH_SEGMENTS);
            for segment in &path {
                for point in [segment.from, segment.to] {
                    assert_eq!(point.y, 0.0);
                    let radius = (point.x * point.x + point.z * point.z).sqrt();
                    assert!((radius - CRANK_RADIUS).abs() < 1e-4);
                }
            }
            // Animation actually moves the crank pin around the circle.
            let moved = crank_pin(angle + 90.0);
            assert!((moved - pin).length() > 0.5);
        }
        // Crank pin rotates in the x-z plane: top → right → bottom → left.
        assert!(crank_pin(0.0).z > 1.0);
        assert!(crank_pin(90.0).x > 1.0);
        assert!(crank_pin(180.0).z < -1.0);
        assert!(crank_pin(270.0).x < -1.0);
    }

    #[test]
    fn valves_open_only_during_their_own_stroke_and_lift_in_the_scene() {
        // Lift helpers: zero at stroke boundaries and outside each valve's stroke.
        for angle in [0.0, 180.0, 270.0, 360.0, 450.0, 540.0, 720.0] {
            assert_eq!(intake_valve_lift(angle), 0.0, "intake lift at {angle}");
            assert_eq!(exhaust_valve_lift(angle), 0.0, "exhaust lift at {angle}");
        }
        assert!((intake_valve_lift(90.0) - VALVE_LIFT_MAX).abs() < 1e-5);
        assert!((exhaust_valve_lift(630.0) - VALVE_LIFT_MAX).abs() < 1e-5);
        for angle in [1.0, 45.0, 90.0, 135.0, 179.0] {
            assert!(intake_valve_lift(angle) > 0.0, "intake open at {angle}");
            assert_eq!(exhaust_valve_lift(angle), 0.0, "exhaust closed at {angle}");
        }
        for angle in [181.0, 270.0, 359.0, 361.0, 450.0, 539.0] {
            assert_eq!(intake_valve_lift(angle), 0.0, "intake closed at {angle}");
            assert_eq!(exhaust_valve_lift(angle), 0.0, "exhaust closed at {angle}");
        }
        for angle in [541.0, 585.0, 630.0, 675.0, 719.0] {
            assert_eq!(intake_valve_lift(angle), 0.0, "intake closed at {angle}");
            assert!(exhaust_valve_lift(angle) > 0.0, "exhaust open at {angle}");
        }
        // Lift profile is symmetric around the mid-stroke.
        assert!((intake_valve_lift(60.0) - intake_valve_lift(120.0)).abs() < 1e-6);
        assert!((exhaust_valve_lift(600.0) - exhaust_valve_lift(660.0)).abs() < 1e-6);

        fn valve_head(scene: &Scene3D, x: f32, base: Rgba) -> Vec3 {
            scene
                .lines
                .iter()
                .find(|l| {
                    (l.to.z - VALVE_STEM_TOP).abs() < 1e-5
                        && (l.from.x - x).abs() < 1e-5
                        && l.color.r >= base.r
                })
                .map(|l| l.from)
                .expect("valve stem line")
        }
        // Intake open at 90°: head is lowered by the lift; other valves closed.
        let intake_closed = valve_head(&scene_at(180.0), INTAKE_VALVE_X, COLOR_INTAKE);
        let intake_open = valve_head(&scene_at(90.0), INTAKE_VALVE_X, COLOR_INTAKE);
        assert!((intake_closed.z - VALVE_SEAT_Z).abs() < 1e-5);
        assert!((intake_closed.z - intake_open.z - VALVE_LIFT_MAX).abs() < 1e-5);
        // Exhaust valve stays on its seat during intake.
        let exhaust_during_intake = valve_head(&scene_at(90.0), EXHAUST_VALVE_X, COLOR_EXHAUST);
        assert!((exhaust_during_intake.z - VALVE_SEAT_Z).abs() < 1e-5);
        // Exhaust open at 630°.
        let exhaust_closed = valve_head(&scene_at(180.0), EXHAUST_VALVE_X, COLOR_EXHAUST);
        let exhaust_open = valve_head(&scene_at(630.0), EXHAUST_VALVE_X, COLOR_EXHAUST);
        assert!((exhaust_closed.z - VALVE_SEAT_Z).abs() < 1e-5);
        assert!((exhaust_closed.z - exhaust_open.z - VALVE_LIFT_MAX).abs() < 1e-5);
        // Both closed during compression and power.
        for angle in [270.0, 450.0] {
            let scene = scene_at(angle);
            let intake = valve_head(&scene, INTAKE_VALVE_X, COLOR_INTAKE);
            let exhaust = valve_head(&scene, EXHAUST_VALVE_X, COLOR_EXHAUST);
            assert!((intake.z - VALVE_SEAT_Z).abs() < 1e-5, "intake at {angle}");
            assert!(
                (exhaust.z - VALVE_SEAT_Z).abs() < 1e-5,
                "exhaust at {angle}"
            );
        }
        // The lifted intake valve carries 8 rim spheres; the cap sits up top.
        let scene = scene_at(90.0);
        let rim = scene
            .spheres
            .iter()
            .filter(|s| {
                (s.radius - VALVE_SPHERE_RADIUS).abs() < 1e-6
                    && s.color.g > 180
                    && s.color.b > 230
                    && s.color.r < 140
            })
            .count();
        assert_eq!(rim, VALVE_RING_COUNT, "intake rim spheres");
        assert!(
            scene
                .spheres
                .iter()
                .any(
                    |s| (s.center - Vec3::new(INTAKE_VALVE_X, 0.0, VALVE_STEM_TOP)).length() < 1e-5
                )
        );
    }

    #[test]
    fn spark_fires_only_in_ignition_window_and_flame_only_in_power() {
        assert!(!is_sparking(0.0));
        assert!(!is_sparking(180.0));
        assert!(!is_sparking(270.0));
        assert!(!is_sparking(359.99));
        assert!(is_sparking(360.0));
        assert!(is_sparking(375.0));
        assert!(is_sparking(390.0));
        assert!(!is_sparking(390.01));
        assert!(!is_sparking(450.0));
        assert!(!is_sparking(540.0));
        assert!(!is_sparking(720.0));

        assert_eq!(combustion_strength(0.0), 0.0);
        assert_eq!(combustion_strength(180.0), 0.0);
        assert_eq!(combustion_strength(359.99), 0.0);
        assert_eq!(combustion_strength(540.0), 0.0);
        assert_eq!(combustion_strength(630.0), 0.0);
        assert!((combustion_strength(360.0) - 1.0).abs() < 1e-6);
        let s370 = combustion_strength(370.0);
        let s420 = combustion_strength(420.0);
        let s480 = combustion_strength(480.0);
        let s530 = combustion_strength(530.0);
        assert!(s370 > s420 && s420 > s480 && s480 > s530 && s530 > 0.0);
        assert!(s370 <= 1.0);

        let spark_lines = |scene: &Scene3D| -> usize {
            scene
                .lines
                .iter()
                .filter(|l| l.color == COLOR_SPARK)
                .count()
        };

        // Ignition: spark rays + bright core + full flame.
        for angle in [360.0, 375.0, 390.0] {
            let scene = scene_at(angle);
            assert_eq!(
                spark_lines(&scene),
                SPARK_RAY_DIRS.len(),
                "spark at {angle}"
            );
            assert!(
                scene
                    .spheres
                    .iter()
                    .any(|s| s.center == SPARK_TIP && s.color == COLOR_SPARK_CORE),
                "spark core at {angle}"
            );
            let flame = flame_spheres(&scene);
            assert_eq!(flame.len(), FLAME_TOTAL, "flame spheres at {angle}");
        }
        // After the spark window: flame still present, no spark.
        let mid = scene_at(450.0);
        assert_eq!(spark_lines(&mid), 0);
        assert!(
            !mid.spheres
                .iter()
                .any(|s| s.center == SPARK_TIP && s.color == COLOR_SPARK_CORE)
        );
        assert_eq!(flame_spheres(&mid).len(), FLAME_TOTAL);
        // Flame fades and reddens toward 540°.
        let early = scene_at(370.0);
        let late = scene_at(530.0);
        let alpha_of = |scene: &Scene3D| -> u8 {
            flame_spheres(scene)
                .iter()
                .map(|s| s.color.a)
                .max()
                .unwrap_or(0)
        };
        let green_of = |scene: &Scene3D| -> u8 {
            flame_spheres(scene)
                .iter()
                .map(|s| s.color.g)
                .max()
                .unwrap_or(0)
        };
        assert!(alpha_of(&early) > alpha_of(&mid));
        assert!(alpha_of(&mid) > alpha_of(&late));
        assert!(alpha_of(&late) > 0);
        assert!(green_of(&early) > green_of(&late));
        // Outside the power stroke there is no spark and no flame.
        for angle in [0.0, 90.0, 180.0, 270.0, 350.0, 540.0, 630.0, 719.0] {
            let scene = scene_at(angle);
            assert_eq!(spark_lines(&scene), 0, "spark outside power at {angle}");
            assert!(
                flame_spheres(&scene).is_empty(),
                "flame outside power at {angle}"
            );
        }
    }

    fn sim_demo_at(time: f64) -> CombustionEngineSim {
        let mut sim = CombustionEngineSim::new();
        sim.reset(21);
        sim.trigger_action("ignite").expect("start ignition demo");
        let mut left = time;
        while left > 1e-9 {
            let dt = left.min(crate::combustion_engine::MAX_DT);
            sim.step(dt);
            left -= dt;
        }
        sim
    }

    fn demo_scene_at(time: f64) -> Scene3D {
        let sim = sim_demo_at(time);
        let mut scene = Scene3D::default();
        add_engine_scene(&sim, &mut scene);
        scene
    }

    #[test]
    fn ignition_demo_stages_show_spark_kernel_front_and_expansion() {
        let spark_lines = |scene: &Scene3D| -> usize {
            scene
                .lines
                .iter()
                .filter(|l| l.color == COLOR_SPARK)
                .count()
        };
        // Compression end: no spark, no flame; demo header + 5 stage labels.
        let pre = demo_scene_at(0.75);
        assert_eq!(spark_lines(&pre), 0);
        assert!(flame_spheres(&pre).is_empty());
        let texts: Vec<&str> = pre.labels.iter().map(|l| l.text).collect();
        assert_eq!(pre.labels.len(), 18, "12 base + ignition header + 5 stages");
        assert!(texts.contains(&"点火过程模拟 (ignition)"));
        for stage in IgnitionStage::ALL {
            assert!(
                texts.contains(&stage.name_zh()),
                "missing stage label {}",
                stage.name_zh()
            );
        }
        let active = pre
            .labels
            .iter()
            .find(|l| l.text == IgnitionStage::CompressionEnd.name_zh())
            .expect("compression stage label");
        assert_eq!(active.color, COLOR_HIGHLIGHT);
        let inactive = pre
            .labels
            .iter()
            .find(|l| l.text == IgnitionStage::Spark.name_zh())
            .expect("spark stage label");
        assert_eq!(inactive.color, COLOR_DIM);

        // Spark stage: standard rays + extra jagged arcs, bright core, no flame yet.
        let spark = demo_scene_at(2.35);
        assert!(
            spark_lines(&spark) > SPARK_RAY_DIRS.len(),
            "demo spark adds arcs: {}",
            spark_lines(&spark)
        );
        assert!(
            spark
                .spheres
                .iter()
                .any(|s| s.center == SPARK_TIP && s.color == COLOR_SPARK_CORE)
        );
        assert!(flame_spheres(&spark).is_empty());
        let active_spark = spark
            .labels
            .iter()
            .find(|l| l.text == IgnitionStage::Spark.name_zh())
            .expect("spark label");
        assert_eq!(active_spark.color, COLOR_HIGHLIGHT);

        // Kernel stage: four growing spheres clustered at the spark tip, no spark lines.
        let early_kernel = demo_scene_at(3.35);
        let late_kernel = demo_scene_at(4.65);
        let early = flame_spheres(&early_kernel);
        let late = flame_spheres(&late_kernel);
        assert_eq!(early.len(), 4);
        assert_eq!(late.len(), 4);
        assert_eq!(spark_lines(&late_kernel), 0);
        for s in &late {
            assert!(
                (s.center - SPARK_TIP).length() < 2.0,
                "kernel should sit near the spark tip: {:?}",
                s.center
            );
        }
        let max_radius = |scene: &Scene3D| -> f32 {
            flame_spheres(scene)
                .iter()
                .map(|s| s.radius)
                .fold(0.0_f32, f32::max)
        };
        assert!(
            max_radius(&late_kernel) > max_radius(&early_kernel),
            "kernel must grow: {} -> {}",
            max_radius(&early_kernel),
            max_radius(&late_kernel)
        );

        // Propagation: full flame layers spreading outward from the spark tip.
        let early_front = demo_scene_at(4.95);
        let late_front = demo_scene_at(6.45);
        assert_eq!(flame_spheres(&early_front).len(), FLAME_TOTAL);
        assert_eq!(flame_spheres(&late_front).len(), FLAME_TOTAL);
        let mean_dist = |scene: &Scene3D| -> f32 {
            let list = flame_spheres(scene);
            list.iter()
                .map(|s| (s.center - SPARK_TIP).length())
                .sum::<f32>()
                / list.len() as f32
        };
        assert!(
            mean_dist(&late_front) > mean_dist(&early_front),
            "flame front must spread: {} -> {}",
            mean_dist(&early_front),
            mean_dist(&late_front)
        );

        // Expansion: piston moves down, flame fades, stage label highlights expansion.
        let expand_early = sim_demo_at(6.7);
        let expand_late = sim_demo_at(8.9);
        assert!(
            piston_pin_height(expand_early.effective_angle())
                > piston_pin_height(expand_late.effective_angle()),
            "piston moves down during expansion"
        );
        let early_scene = scene_of_demo(&expand_early);
        let late_scene = scene_of_demo(&expand_late);
        assert_eq!(flame_spheres(&early_scene).len(), FLAME_TOTAL);
        let max_alpha = |scene: &Scene3D| -> u8 {
            flame_spheres(scene)
                .iter()
                .map(|s| s.color.a)
                .max()
                .unwrap_or(0)
        };
        assert!(max_alpha(&early_scene) > max_alpha(&late_scene));
        let expand_label = late_scene
            .labels
            .iter()
            .find(|l| l.text == IgnitionStage::Expansion.name_zh())
            .expect("expansion label");
        assert_eq!(expand_label.color, COLOR_HIGHLIGHT);
        assert_eq!(spark_lines(&late_scene), 0);
    }

    fn scene_of_demo(sim: &CombustionEngineSim) -> Scene3D {
        let mut scene = Scene3D::default();
        add_engine_scene(sim, &mut scene);
        scene
    }

    #[test]
    fn ignition_demo_primitives_stay_finite_and_bounded() {
        for time in [0.0, 0.75, 1.5, 2.35, 3.2, 4.0, 4.8, 5.7, 6.6, 7.8, 9.0] {
            let sim = sim_demo_at(time);
            let scene = scene_of_demo(&sim);
            assert_scene_finite(&scene, &format!("demo t={time}"));
            assert_eq!(scene.labels.len(), 18);
            assert!(scene.spheres.len() < 400);
            assert!(scene.lines.len() < 400);
        }
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let mut sim = sim_demo_at(4.0);
            sim.ignition_time = bad;
            sim.time = bad;
            let scene = scene_of_demo(&sim);
            assert_scene_finite(&scene, "demo non-finite");
            assert_eq!(scene.labels.len(), 18);
        }
    }

    #[test]
    fn labels_include_components_strokes_and_highlight_the_active_stroke() {
        for stroke in Stroke::ALL {
            let angle = stroke.start_deg() + 45.0;
            let scene = scene_at(angle);
            let texts: Vec<&str> = scene.labels.iter().map(|l| l.text).collect();
            for expected in [
                "四冲程内燃机 (four-stroke engine)",
                "火花塞 (spark plug)",
                "进气门 (intake valve)",
                "排气门 (exhaust valve)",
                "活塞 (piston)",
                "连杆 (connecting rod)",
                "曲轴 (crankshaft)",
                "气缸 (cylinder)",
            ] {
                assert!(texts.contains(&expected), "缺少标签 {expected}");
            }
            for expected in STROKE_LABEL_TEXTS {
                assert!(texts.contains(&expected), "缺少冲程标签 {expected}");
            }
            let title = scene
                .labels
                .iter()
                .find(|l| l.text == "四冲程内燃机 (four-stroke engine)")
                .expect("title");
            assert_eq!(title.color, COLOR_LABEL);
            assert!(title.size > 10.0);
            for candidate in Stroke::ALL {
                let label = scene
                    .labels
                    .iter()
                    .find(|l| l.text == candidate.name_zh())
                    .expect("stroke label");
                if candidate == stroke {
                    assert_eq!(label.color, COLOR_HIGHLIGHT, "{stroke:?} active");
                    assert!(label.size > 10.0);
                } else {
                    assert_eq!(label.color, COLOR_DIM, "{stroke:?} inactive");
                    assert!(label.size < 9.0);
                }
                assert!((label.at.x - STROKE_LABEL_X).abs() < 1e-6);
            }
            // The four stroke labels sit in a vertical column in cycle order.
            let zs: Vec<f32> = STROKE_LABEL_TEXTS
                .iter()
                .map(|text| {
                    scene
                        .labels
                        .iter()
                        .find(|l| l.text == *text)
                        .expect("stroke label")
                        .at
                        .z
                })
                .collect();
            assert!(zs.windows(2).all(|pair| pair[0] > pair[1]));
        }
        // Piston label follows the piston pin.
        let scene = scene_at(0.0);
        let piston_label = scene
            .labels
            .iter()
            .find(|l| l.text == "活塞 (piston)")
            .expect("piston label");
        assert!((piston_label.at.z - (piston_pin_height(0.0) + 0.3)).abs() < 1e-5);
        // The highlight follows a jump to the power stroke.
        let mut sim = CombustionEngineSim::new();
        sim.trigger_action("power").expect("power");
        let mut scene = Scene3D::default();
        add_engine_scene(&sim, &mut scene);
        let active = scene
            .labels
            .iter()
            .find(|l| l.text == "做功冲程")
            .expect("power label");
        assert_eq!(active.color, COLOR_HIGHLIGHT);
    }

    #[test]
    fn scene_is_genuine_3d_and_bounded() {
        // Mid-compression: every particle has fully entered the chamber.
        let scene = scene_at(270.0);
        // Polygons extend into y (back wall of the cutaway cylinder / head).
        let max_poly_y = scene
            .polygons
            .iter()
            .flat_map(|p| p.corners.iter())
            .map(|c| c.y.abs())
            .fold(0.0_f32, f32::max);
        assert!(max_poly_y > 1.5, "polygons flat in y: {max_poly_y}");
        // Particles fill the depth of the cylinder, not a 2D plane.
        let deep_particles = scene
            .spheres
            .iter()
            .filter(|s| (s.radius - PARTICLE_RADIUS).abs() < 1e-6 && s.center.y.abs() > 0.3)
            .count();
        assert!(
            deep_particles > 10,
            "particles lack depth: {deep_particles}"
        );
        // Cylinder wall: 8 translucent quads, two rings, two cut edges.
        let walls = scene
            .polygons
            .iter()
            .filter(|p| p.color == COLOR_CYLINDER_WALL)
            .count();
        assert_eq!(walls, WALL_SEGMENTS);
        let rings = scene
            .lines
            .iter()
            .filter(|l| l.color == COLOR_CYLINDER_EDGE && l.width < 0.08)
            .count();
        assert_eq!(rings, 2 * CYLINDER_RING_SEGMENTS);
        // Sphere budget stays well under 400.
        assert!(scene.spheres.len() < 400, "spheres {}", scene.spheres.len());
        // Camera preset is a tilted three-quarter view.
        let view = sim_at(0.0).initial_view().expect("view");
        assert!((view.yaw - 0.4).abs() < 1e-6);
        assert!((view.pitch - 0.3).abs() < 1e-6);
        assert!((34.0..=42.0).contains(&view.distance));
        // Objects are stacked along z: crank below cylinder, head at the top.
        assert!(piston_pin_height(0.0) > CRANK_RADIUS);
        assert!(CHAMBER_TOP > piston_top(0.0));
        assert!(CHAMBER_TOP > piston_top(180.0));
        assert!(CRANK_RADIUS < piston_top(180.0));
    }

    #[test]
    fn visible_particle_spheres_match_particle_model_and_arrow_follows_stroke() {
        let gas = sample_gas_particles();
        assert_eq!(gas.len(), GAS_PARTICLE_COUNT);
        for angle in [
            0.0, 30.0, 90.0, 180.0, 270.0, 360.0, 450.0, 540.0, 610.0, 719.0,
        ] {
            let scene = scene_at(angle);
            let expected = gas
                .iter()
                .filter(|p| particle_at(angle, p).is_some())
                .count();
            let drawn = scene
                .spheres
                .iter()
                .filter(|s| (s.radius - PARTICLE_RADIUS).abs() < 1e-6)
                .count();
            assert_eq!(drawn, expected, "particle spheres at {angle}");
            for sphere in scene
                .spheres
                .iter()
                .filter(|s| (s.radius - PARTICLE_RADIUS).abs() < 1e-6)
            {
                let radial =
                    (sphere.center.x * sphere.center.x + sphere.center.y * sphere.center.y).sqrt();
                assert!(radial + PARTICLE_RADIUS <= GAS_BORE_RADIUS + 1e-3);
                assert!(sphere.center.z > piston_top(angle));
                assert!(sphere.center.z < CHAMBER_TOP);
            }
        }
        // Piston motion arrow: down for intake/power, up for compression/exhaust.
        let arrow_len = |scene: &Scene3D| -> (f32, f32, Rgba) {
            let line = scene
                .lines
                .iter()
                .find(|l| l.from.x == PISTON_ARROW_X && l.to.x == PISTON_ARROW_X)
                .expect("piston arrow line");
            (line.from.z, line.to.z, line.color)
        };
        let (from, tip, color) = arrow_len(&scene_at(90.0));
        assert!(tip < from && color == COLOR_ARROW_INTAKE);
        let intake_len = from - tip;
        let (from, tip, color) = arrow_len(&scene_at(270.0));
        assert!(tip > from && color == COLOR_ARROW_COMPRESSION);
        let compression_len = tip - from;
        let (from, tip, color) = arrow_len(&scene_at(450.0));
        assert!(tip < from && color == COLOR_ARROW_POWER);
        let power_len = from - tip;
        let (from, tip, color) = arrow_len(&scene_at(630.0));
        assert!(tip > from && color == COLOR_ARROW_EXHAUST);
        let exhaust_len = tip - from;
        assert!(
            power_len > compression_len
                && power_len > intake_len
                && power_len > exhaust_len
                && compression_len > intake_len,
            "arrow lengths: power {power_len}, intake {intake_len}, compression {compression_len}, exhaust {exhaust_len}"
        );
        for angle in [90.0, 270.0, 450.0, 630.0] {
            let (from, tip, _, len) = piston_arrow(angle);
            assert!((from.z - (piston_pin_height(angle) + 0.05)).abs() < 1e-5);
            assert!(((tip.z - from.z).abs() - len).abs() < 1e-5);
        }
    }

    #[test]
    fn all_primitives_are_finite_across_angles_and_non_finite_state() {
        let gas = sample_gas_particles();
        let mut angles: Vec<f64> = (0..=96).map(|step| step as f64 * 7.5).collect();
        angles.extend([359.99, 360.0, 389.99, 390.0, 539.99, 540.0, 719.99]);
        for angle in angles {
            let sim = sim_at(angle);
            let mut scene = Scene3D::default();
            add_engine_scene(&sim, &mut scene);
            assert_scene_finite(&scene, &format!("angle {angle}"));
            assert!(scene.spheres.len() < 400);
            assert!(scene.lines.len() < 400);
            assert!(scene.labels.len() == 12);
        }
        // Non-finite time (and even a corrupted angle) never leak into geometry.
        let mut sim = CombustionEngineSim::new();
        for bad_time in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            sim.time = bad_time;
            let output = sim.output();
            assert_scene_finite(&output.scene, "non-finite time");
            let inset = output.inset.expect("inset");
            assert_scene_finite(&inset.scene, "inset with non-finite time");
        }
        for bad_angle in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            sim.angle_deg = bad_angle;
            let mut scene = Scene3D::default();
            add_engine_scene(&sim, &mut scene);
            assert_scene_finite(&scene, "non-finite angle");
            assert_eq!(sim.stroke(), Stroke::Intake);
            assert_eq!(sim.active_actions(), vec!["intake"]);
        }
        // Every particle point is finite for every angle too.
        for step in 0..=144 {
            let angle = step as f64 * 5.0;
            for particle in &gas {
                if let Some((pos, color)) = particle_at(angle, particle) {
                    assert!(pos.is_finite());
                    assert!(color.a == 255);
                }
            }
        }
    }
}
