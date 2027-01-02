//! Main scene of the CO₂ balloon lift: ground line, wicker basket with a
//! draining leak hole, small glass bottle inside the basket (soda powder,
//! acid column, reacting bubbles), a pipe from the bottle mouth up to a
//! translucent balloon that grows with every CO₂ molecule, the two ropes,
//! flying CO₂ particles, leaking droplets / plug cross and the status labels.

use sci_core::{Label, Line, Polygon, Rgba, Scene3D, Shadow, Sphere, Vec3};

use super::molecules::{push_bicarbonate, push_citric, push_co2 as push_co2_molecule};
use super::{CO2_CAP, FLIGHT_SECS, LiftSim};

// ---- Geometry (world units, x right, z up) ----
/// Half-length of the ground line along x.
const GROUND_HALF_WIDTH: f32 = 16.0;
/// Half-width of the basket at its bottom edge.
const BASKET_BOTTOM_HALF_WIDTH: f32 = 2.3;
/// Half-width of the basket at its rim.
const BASKET_TOP_HALF_WIDTH: f32 = 2.8;
/// Height of the basket body.
const BASKET_HEIGHT: f32 = 2.2;
/// Heights of the three horizontal weave stripes (relative to the bottom).
const BASKET_WEAVE_LEVELS: [f32; 3] = [0.55, 1.1, 1.65];
/// Height of the basket label above the bottom.
const BASKET_LABEL_Z: f32 = 1.1;

/// Short dark drain-hole line at the bottom centre of the basket.
const LEAK_HOLE_HALF_WIDTH: f32 = 0.45;
const LEAK_HOLE_Z_OFFSET: f32 = 0.12;
/// Half size of the two arms of the red plug cross.
const PLUG_ARM: f32 = 0.22;

/// Bottle body inside the basket.
const BOTTLE_HALF_WIDTH: f32 = 1.55;
const BOTTLE_BOTTOM_OFFSET: f32 = 0.1;
const BOTTLE_HEIGHT: f32 = 2.4;
const BOTTLE_TOP_OFFSET: f32 = BOTTLE_BOTTOM_OFFSET + BOTTLE_HEIGHT;
const BOTTLE_NECK_HALF_WIDTH: f32 = 0.3;
/// The bottle mouth sits this far above the basket bottom.
const BOTTLE_MOUTH_OFFSET: f32 = 3.4;
/// Height of the bottle label above the basket bottom.
const BOTTLE_LABEL_Z: f32 = 2.9;
/// Height of the lying soda powder ellipse above the basket bottom.
const SODA_POWDER_CENTER_OFFSET: f32 = 0.36;
const SODA_POWDER_RX: f32 = 1.1;
const SODA_POWDER_RZ: f32 = 0.17;
const SODA_POWDER_SEGMENTS: usize = 10;
/// Acid liquid column inside the bottle.
const LIQUID_HALF_WIDTH: f32 = 1.38;
const LIQUID_BOTTOM_OFFSET: f32 = 0.3;
const LIQUID_TOP_OFFSET: f32 = 1.85;
/// Bubbles rising inside the bottle while the reaction runs.
const BUBBLE_COUNT: usize = 5;
const BUBBLE_RADIUS: f32 = 0.09;
const BUBBLE_BOTTOM_OFFSET: f32 = 0.55;
const BUBBLE_RISE: f32 = 1.2;
const BUBBLE_PERIOD: f64 = 0.8;
const BUBBLE_SPACING: f32 = 0.42;
/// Scaled ball-and-stick molecules drawn inside the small bottle.
const MOL_SCALE: f32 = 0.28;
const SODA_SLOTS: [(f32, f32); 6] = [
    (-1.02, 0.55),
    (-1.02, 1.05),
    (-1.02, 1.55),
    (-0.40, 0.55),
    (-0.40, 1.05),
    (-0.40, 1.55),
];
const ACID_SLOTS: [(f32, f32); 6] = [
    (0.38, 0.62),
    (0.38, 1.16),
    (0.38, 1.70),
    (1.00, 0.62),
    (1.00, 1.16),
    (1.00, 1.70),
];

/// Two parallel pipe lines from the bottle mouth to the balloon bottom.
const PIPE_HALF_GAP: f32 = 0.12;
/// Balloon centre above the basket bottom.
const BALLOON_CENTER_OFFSET: f32 = 9.2;
/// Balloon radius = MIN + GAIN * sqrt(co2 / CO2_CAP).
const BALLOON_MIN_RADIUS: f32 = 1.2;
const BALLOON_GAIN_RADIUS: f32 = 3.4;
/// Small CO₂ markers inside the balloon: one per 6 molecules, at most 24.
const BALLOON_CO2_DIVISOR: u32 = 6;
const BALLOON_CO2_MAX: usize = 24;
const BALLOON_CO2_RADIUS: f32 = 0.12;
const BALLOON_CO2_RING_FRACTION: f32 = 0.62;
/// Golden angle (radians) for the deterministic marker placement.
const BALLOON_CO2_GOLDEN_ANGLE: f32 = 2.399_963;
/// Gap between the balloon top and its label.
const BALLOON_LABEL_GAP: f32 = 0.9;

/// Ropes from the two top corners of the basket to the balloon bottom.
const ROPE_TOP_HALF_GAP: f32 = 2.6;
const ROPE_BOTTOM_HALF_GAP: f32 = 0.6;
/// Slight lateral spread of a fresh CO₂ flight from its spawn position.
const CO2_FLIGHT_X_SPREAD: f32 = 0.25;
/// Position scale of the CO₂ ball-and-stick molecule travelling up the pipe.
const CO2_FLIGHT_SCALE: f32 = 0.30;
/// Leaking byproduct droplets below the basket.
const DROP_COUNT: usize = 5;
const DROP_RADIUS: f32 = 0.18;
const DROP_START_OFFSET: f32 = 0.2;
const DROP_FALL: f32 = 3.0;
const DROP_SPEED: f64 = 1.1;
const DROP_SPACING: f32 = 0.28;

// ---- Styling ----
const COLOR_GROUND: Rgba = Rgba::rgb(203, 213, 225);
const COLOR_BASKET: Rgba = Rgba::with_alpha(180, 138, 90, 85);
const COLOR_BASKET_WEAVE: Rgba = Rgba::rgb(120, 84, 48);
const COLOR_BASKET_RIM: Rgba = Rgba::rgb(146, 105, 62);
const COLOR_LEAK_HOLE: Rgba = Rgba::rgb(68, 64, 60);
const COLOR_PLUG: Rgba = Rgba::rgb(239, 68, 68);
const COLOR_GLASS: Rgba = Rgba::rgb(148, 197, 231);
const COLOR_GLASS_FILL: Rgba = Rgba::with_alpha(186, 230, 253, 90);
const COLOR_SODA_POWDER: Rgba = Rgba::rgb(248, 250, 252);
const COLOR_LIQUID: Rgba = Rgba::with_alpha(250, 240, 200, 130);
const COLOR_BUBBLE: Rgba = Rgba::with_alpha(186, 230, 253, 180);
const COLOR_PIPE: Rgba = Rgba::rgb(191, 203, 216);
const COLOR_BALLOON: Rgba = Rgba::with_alpha(252, 165, 165, 200);
const COLOR_BALLOON_CO2: Rgba = Rgba::rgb(191, 219, 254);
const COLOR_ROPE: Rgba = Rgba::rgb(148, 163, 184);
const COLOR_DROP: Rgba = Rgba::with_alpha(125, 211, 252, 200);

const COLOR_LABEL_GROUND: Rgba = Rgba::rgb(226, 232, 240);
const COLOR_LABEL_BASKET: Rgba = Rgba::rgb(254, 215, 170);
const COLOR_LABEL_BOTTLE: Rgba = Rgba::rgb(224, 242, 254);
const COLOR_LABEL_BALLOON: Rgba = Rgba::rgb(254, 205, 211);
const COLOR_LABEL_LEAK: Rgba = Rgba::rgb(125, 211, 252);
const COLOR_LABEL_PLUG: Rgba = Rgba::rgb(252, 165, 165);
const COLOR_LABEL_LIFT: Rgba = Rgba::rgb(253, 224, 71);
const COLOR_LABEL_HEAVY: Rgba = Rgba::rgb(251, 146, 60);

const GROUND_WIDTH: f32 = 0.12;
const BASKET_WEAVE_WIDTH: f32 = 0.1;
const BASKET_RIM_WIDTH: f32 = 0.16;
const LEAK_HOLE_WIDTH: f32 = 0.16;
const PLUG_WIDTH: f32 = 0.16;
const GLASS_WIDTH: f32 = 0.14;
const LIQUID_SURFACE_WIDTH: f32 = 0.1;
const PIPE_WIDTH: f32 = 0.12;
const ROPE_WIDTH: f32 = 0.16;

/// Balloon radius for a given number of CO₂ molecules in the balloon.
fn balloon_radius(co2_in_balloon: u32) -> f32 {
    let fraction = (co2_in_balloon as f32 / CO2_CAP as f32).clamp(0.0, 1.0);
    BALLOON_MIN_RADIUS + BALLOON_GAIN_RADIUS * fraction.sqrt()
}

/// Fills `scene` with the main CO₂ balloon-lift scene.
pub(crate) fn add_scene(sim: &LiftSim, scene: &mut Scene3D) {
    let height = sim.height as f32;
    let radius = balloon_radius(sim.co2_in_balloon);
    let balloon_bottom = height + BALLOON_CENTER_OFFSET - radius;
    add_ground(scene);
    // Contact shadow under the basket; its center.z carries the lift height so
    // the renderer shrinks and fades it as the basket rises.
    scene.shadows.push(Shadow {
        center: Vec3::new(0.0, 0.0, height),
        radius_x: BASKET_BOTTOM_HALF_WIDTH + 0.5,
        radius_y: 1.4,
        alpha: 90,
    });
    add_basket(scene, height);
    add_bottle(sim, scene, height);
    add_pipe(scene, height, balloon_bottom);
    add_balloon(sim, scene, height, radius);
    add_ropes(scene, height, radius);
    add_co2_flights(sim, scene, height, balloon_bottom);
    add_leak(sim, scene, height);
    add_status_labels(sim, scene, height);
}

/// Ground line at z = 0 plus its label.
fn add_ground(scene: &mut Scene3D) {
    scene.lines.push(Line {
        from: Vec3::new(-GROUND_HALF_WIDTH, 0.0, 0.0),
        to: Vec3::new(GROUND_HALF_WIDTH, 0.0, 0.0),
        color: COLOR_GROUND,
        width: GROUND_WIDTH,
        dashed: false,
    });
    scene.labels.push(Label {
        at: Vec3::new(-GROUND_HALF_WIDTH + 2.0, 0.0, -0.8),
        text: "地面 (ground)",
        color: COLOR_LABEL_GROUND,
        size: 10.0,
    });
}

/// Wicker basket: trapezoid body, three weave stripes, rim line and the dark
/// drain-hole opening at its bottom centre.
fn add_basket(scene: &mut Scene3D, height: f32) {
    let bottom = height;
    let top = height + BASKET_HEIGHT;
    scene.polygons.push(Polygon {
        corners: vec![
            Vec3::new(-BASKET_BOTTOM_HALF_WIDTH, 0.0, bottom),
            Vec3::new(BASKET_BOTTOM_HALF_WIDTH, 0.0, bottom),
            Vec3::new(BASKET_TOP_HALF_WIDTH, 0.0, top),
            Vec3::new(-BASKET_TOP_HALF_WIDTH, 0.0, top),
        ],
        color: COLOR_BASKET,
    });
    for level in BASKET_WEAVE_LEVELS {
        let t = level / BASKET_HEIGHT;
        let half =
            BASKET_BOTTOM_HALF_WIDTH + (BASKET_TOP_HALF_WIDTH - BASKET_BOTTOM_HALF_WIDTH) * t;
        scene.lines.push(Line {
            from: Vec3::new(-half, 0.0, height + level),
            to: Vec3::new(half, 0.0, height + level),
            color: COLOR_BASKET_WEAVE,
            width: BASKET_WEAVE_WIDTH,
            dashed: false,
        });
    }
    scene.lines.push(Line {
        from: Vec3::new(-BASKET_TOP_HALF_WIDTH, 0.0, top),
        to: Vec3::new(BASKET_TOP_HALF_WIDTH, 0.0, top),
        color: COLOR_BASKET_RIM,
        width: BASKET_RIM_WIDTH,
        dashed: false,
    });
    let hole_z = height + LEAK_HOLE_Z_OFFSET;
    scene.lines.push(Line {
        from: Vec3::new(-LEAK_HOLE_HALF_WIDTH, 0.0, hole_z),
        to: Vec3::new(LEAK_HOLE_HALF_WIDTH, 0.0, hole_z),
        color: COLOR_LEAK_HOLE,
        width: LEAK_HOLE_WIDTH,
        dashed: false,
    });
    scene.labels.push(Label {
        at: Vec3::new(-BASKET_TOP_HALF_WIDTH - 1.1, 0.0, height + BASKET_LABEL_Z),
        text: "篮子 (basket)",
        color: COLOR_LABEL_BASKET,
        size: 10.0,
    });
}

/// Small glass bottle inside the basket: translucent fill and outline, acid
/// liquid column, white soda powder at the bottom and reacting bubbles.
fn add_bottle(sim: &LiftSim, scene: &mut Scene3D, height: f32) {
    let bottom = height + BOTTLE_BOTTOM_OFFSET;
    let shoulder = height + BOTTLE_TOP_OFFSET;
    let mouth = height + BOTTLE_MOUTH_OFFSET;

    scene.polygons.push(Polygon {
        corners: vec![
            Vec3::new(-BOTTLE_HALF_WIDTH, 0.0, bottom),
            Vec3::new(BOTTLE_HALF_WIDTH, 0.0, bottom),
            Vec3::new(BOTTLE_HALF_WIDTH, 0.0, shoulder),
            Vec3::new(-BOTTLE_HALF_WIDTH, 0.0, shoulder),
        ],
        color: COLOR_GLASS_FILL,
    });

    if sim.acid_present {
        let liquid_bottom = height + LIQUID_BOTTOM_OFFSET;
        let liquid_top = height + LIQUID_TOP_OFFSET;
        scene.polygons.push(Polygon {
            corners: vec![
                Vec3::new(-LIQUID_HALF_WIDTH, 0.0, liquid_bottom),
                Vec3::new(LIQUID_HALF_WIDTH, 0.0, liquid_bottom),
                Vec3::new(LIQUID_HALF_WIDTH, 0.0, liquid_top),
                Vec3::new(-LIQUID_HALF_WIDTH, 0.0, liquid_top),
            ],
            color: COLOR_LIQUID,
        });
        scene.lines.push(Line {
            from: Vec3::new(-LIQUID_HALF_WIDTH, 0.0, liquid_top),
            to: Vec3::new(LIQUID_HALF_WIDTH, 0.0, liquid_top),
            color: COLOR_GLASS,
            width: LIQUID_SURFACE_WIDTH,
            dashed: false,
        });
    }

    if sim.soda_molecules.iter().any(|molecule| molecule.intact) {
        let center_z = height + SODA_POWDER_CENTER_OFFSET;
        let corners: Vec<Vec3> = (0..SODA_POWDER_SEGMENTS)
            .map(|k| {
                let angle = k as f32 / SODA_POWDER_SEGMENTS as f32 * std::f32::consts::TAU;
                Vec3::new(
                    SODA_POWDER_RX * angle.cos(),
                    0.0,
                    center_z + SODA_POWDER_RZ * angle.sin(),
                )
            })
            .collect();
        scene.polygons.push(Polygon {
            corners,
            color: COLOR_SODA_POWDER,
        });
    }

    // Scaled ball-and-stick molecules inside the bottle: intact baking soda
    // on the left, citric acid (with its remaining acidic H) on the right.
    let bottle_z = height + BOTTLE_BOTTOM_OFFSET;
    for (slot, molecule) in SODA_SLOTS
        .iter()
        .zip(sim.soda_molecules.iter().filter(|m| m.intact))
    {
        let jitter = Vec3::new(
            0.025 * (sim.time as f32 * 1.3 + molecule.phase).sin(),
            0.0,
            0.025 * (sim.time as f32 * 1.2 + molecule.phase * 0.7).cos(),
        );
        push_bicarbonate(
            scene,
            Vec3::new(slot.0, 0.0, bottle_z + slot.1) + jitter,
            MOL_SCALE,
        );
    }
    for (slot, molecule) in ACID_SLOTS
        .iter()
        .zip(sim.acid_molecules.iter().filter(|m| m.protons_left > 0))
    {
        let jitter = Vec3::new(
            0.02 * (sim.time as f32 * 1.1 + molecule.phase * 0.8).sin(),
            0.0,
            0.02 * (sim.time as f32 * 1.4 + molecule.phase).cos(),
        );
        push_citric(
            scene,
            Vec3::new(slot.0, 0.0, bottle_z + slot.1) + jitter,
            molecule.protons_left,
            MOL_SCALE,
        );
    }

    if sim.acid_present && (sim.can_react() || !sim.co2_flights.is_empty()) {
        let time = sim.time;
        for i in 0..BUBBLE_COUNT {
            let frac = (time / BUBBLE_PERIOD + i as f64 * 0.23).rem_euclid(1.0) as f32;
            let x = -0.55 + BUBBLE_SPACING * i as f32 + 0.05 * (time as f32 * 2.0 + i as f32).sin();
            let z = height + BUBBLE_BOTTOM_OFFSET + BUBBLE_RISE * frac;
            scene.spheres.push(Sphere {
                center: Vec3::new(x, 0.0, z),
                radius: BUBBLE_RADIUS,
                color: COLOR_BUBBLE,
            });
        }
    }

    let outline = [
        (
            Vec3::new(-BOTTLE_HALF_WIDTH, 0.0, bottom),
            Vec3::new(BOTTLE_HALF_WIDTH, 0.0, bottom),
        ),
        (
            Vec3::new(-BOTTLE_HALF_WIDTH, 0.0, bottom),
            Vec3::new(-BOTTLE_HALF_WIDTH, 0.0, shoulder),
        ),
        (
            Vec3::new(BOTTLE_HALF_WIDTH, 0.0, bottom),
            Vec3::new(BOTTLE_HALF_WIDTH, 0.0, shoulder),
        ),
        (
            Vec3::new(-BOTTLE_HALF_WIDTH, 0.0, shoulder),
            Vec3::new(-BOTTLE_NECK_HALF_WIDTH, 0.0, shoulder),
        ),
        (
            Vec3::new(BOTTLE_NECK_HALF_WIDTH, 0.0, shoulder),
            Vec3::new(BOTTLE_HALF_WIDTH, 0.0, shoulder),
        ),
        (
            Vec3::new(-BOTTLE_NECK_HALF_WIDTH, 0.0, shoulder),
            Vec3::new(-BOTTLE_NECK_HALF_WIDTH, 0.0, mouth),
        ),
        (
            Vec3::new(BOTTLE_NECK_HALF_WIDTH, 0.0, shoulder),
            Vec3::new(BOTTLE_NECK_HALF_WIDTH, 0.0, mouth),
        ),
        (
            Vec3::new(-BOTTLE_NECK_HALF_WIDTH, 0.0, mouth),
            Vec3::new(BOTTLE_NECK_HALF_WIDTH, 0.0, mouth),
        ),
    ];
    for (from, to) in outline {
        scene.lines.push(Line {
            from,
            to,
            color: COLOR_GLASS,
            width: GLASS_WIDTH,
            dashed: false,
        });
    }

    scene.labels.push(Label {
        at: Vec3::new(1.6, 0.0, height + BOTTLE_LABEL_Z),
        text: "瓶子 (bottle)",
        color: COLOR_LABEL_BOTTLE,
        size: 9.0,
    });
}

/// Two parallel pipe lines from the bottle mouth to the balloon bottom.
fn add_pipe(scene: &mut Scene3D, height: f32, balloon_bottom: f32) {
    let mouth_z = height + BOTTLE_MOUTH_OFFSET;
    for sign in [-1.0_f32, 1.0] {
        let x = sign * PIPE_HALF_GAP;
        scene.lines.push(Line {
            from: Vec3::new(x, 0.0, mouth_z),
            to: Vec3::new(x, 0.0, balloon_bottom),
            color: COLOR_PIPE,
            width: PIPE_WIDTH,
            dashed: false,
        });
    }
}

/// Translucent pink balloon, the CO₂ markers inside it and its label.
fn add_balloon(sim: &LiftSim, scene: &mut Scene3D, height: f32, radius: f32) {
    let center = Vec3::new(0.0, 0.0, height + BALLOON_CENTER_OFFSET);
    scene.spheres.push(Sphere {
        center,
        radius,
        color: COLOR_BALLOON,
    });
    let marker_count = ((sim.co2_in_balloon / BALLOON_CO2_DIVISOR) as usize).min(BALLOON_CO2_MAX);
    for k in 0..marker_count {
        let angle = k as f32 * BALLOON_CO2_GOLDEN_ANGLE;
        let r =
            radius * BALLOON_CO2_RING_FRACTION * ((k as f32 + 0.5) / BALLOON_CO2_MAX as f32).sqrt();
        scene.spheres.push(Sphere {
            center: Vec3::new(r * angle.cos(), 0.0, center.z + r * angle.sin()),
            radius: BALLOON_CO2_RADIUS,
            color: COLOR_BALLOON_CO2,
        });
    }
    scene.labels.push(Label {
        at: Vec3::new(0.0, 0.0, center.z + radius + BALLOON_LABEL_GAP),
        text: "气球 (balloon)",
        color: COLOR_LABEL_BALLOON,
        size: 11.0,
    });
}

/// The two ropes from the basket top corners to the balloon bottom.
fn add_ropes(scene: &mut Scene3D, height: f32, radius: f32) {
    let top_z = height + BASKET_HEIGHT;
    let bottom_z = height + BALLOON_CENTER_OFFSET - radius;
    for sign in [-1.0_f32, 1.0] {
        scene.lines.push(Line {
            from: Vec3::new(sign * ROPE_TOP_HALF_GAP, 0.0, top_z),
            to: Vec3::new(sign * ROPE_BOTTOM_HALF_GAP, 0.0, bottom_z),
            color: COLOR_ROPE,
            width: ROPE_WIDTH,
            dashed: false,
        });
    }
}

/// Flying CO₂ particles: eased interpolation from the bottle mouth up the
/// pipe to the current bottom of the balloon.
fn add_co2_flights(sim: &LiftSim, scene: &mut Scene3D, height: f32, balloon_bottom: f32) {
    let mouth_z = height + BOTTLE_MOUTH_OFFSET;
    for flight in &sim.co2_flights {
        let raw = ((sim.time - flight.spawn_time) / FLIGHT_SECS).clamp(0.0, 1.0);
        let u = (raw * raw * (3.0 - 2.0 * raw)) as f32;
        let x = flight.start_pos.x * CO2_FLIGHT_X_SPREAD * (1.0 - u);
        let z = mouth_z + (balloon_bottom - mouth_z) * u;
        push_co2_molecule(scene, Vec3::new(x, 0.0, z), CO2_FLIGHT_SCALE);
    }
}

/// Leaking byproduct droplets when the holes are open and dripping; a red
/// cross and the plugged label when the holes are closed.
fn add_leak(sim: &LiftSim, scene: &mut Scene3D, height: f32) {
    let hole_z = height + LEAK_HOLE_Z_OFFSET;
    if sim.plug_closed {
        let cross = [
            (
                Vec3::new(-PLUG_ARM, 0.0, hole_z - PLUG_ARM),
                Vec3::new(PLUG_ARM, 0.0, hole_z + PLUG_ARM),
            ),
            (
                Vec3::new(-PLUG_ARM, 0.0, hole_z + PLUG_ARM),
                Vec3::new(PLUG_ARM, 0.0, hole_z - PLUG_ARM),
            ),
        ];
        for (from, to) in cross {
            scene.lines.push(Line {
                from,
                to,
                color: COLOR_PLUG,
                width: PLUG_WIDTH,
                dashed: false,
            });
        }
        scene.labels.push(Label {
            at: Vec3::new(3.6, 0.0, height + 0.3),
            text: "漏孔堵住 (plugged)",
            color: COLOR_LABEL_PLUG,
            size: 10.0,
        });
    } else if sim.drip_timer > 0.0 {
        for i in 0..DROP_COUNT {
            let frac =
                (sim.time * DROP_SPEED + i as f64 / DROP_COUNT as f64).rem_euclid(1.0) as f32;
            let x = (i as f32 - (DROP_COUNT as f32 - 1.0) * 0.5) * DROP_SPACING;
            let z = height + DROP_START_OFFSET - DROP_FALL * frac;
            scene.spheres.push(Sphere {
                center: Vec3::new(x, 0.0, z),
                radius: DROP_RADIUS,
                color: COLOR_DROP,
            });
        }
        scene.labels.push(Label {
            at: Vec3::new(3.6, 0.0, height - 1.0),
            text: "副产物漏出 (byproducts leak)",
            color: COLOR_LABEL_LEAK,
            size: 10.0,
        });
    }
}

/// Lift-off and too-heavy status labels.
fn add_status_labels(sim: &LiftSim, scene: &mut Scene3D, height: f32) {
    if sim.height > 0.0 {
        scene.labels.push(Label {
            at: Vec3::new(5.0, 0.0, height + 6.2),
            text: "升起来了！(lift off!)",
            color: COLOR_LABEL_LIFT,
            size: 12.0,
        });
    }
    if sim.stage_label() == "太重升不起来 (too heavy)" {
        scene.labels.push(Label {
            at: Vec3::new(4.6, 0.0, height + 3.4),
            text: "太重整不动 (too heavy)",
            color: COLOR_LABEL_HEAVY,
            size: 11.0,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reaction::molecules::{COLOR_BOND, COLOR_CARBON, COLOR_SODIUM, RADIUS_C};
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

    fn has_label(scene: &Scene3D, text: &str) -> bool {
        scene.labels.iter().any(|label| label.text == text)
    }

    fn balloon_sphere(scene: &Scene3D) -> &Sphere {
        scene
            .spheres
            .iter()
            .find(|sphere| sphere.color == COLOR_BALLOON)
            .unwrap_or_else(|| panic!("missing balloon sphere"))
    }

    fn assert_scene_finite(scene: &Scene3D, state: &str) {
        for sphere in &scene.spheres {
            assert!(
                sphere.center.is_finite() && sphere.radius.is_finite() && sphere.radius >= 0.0,
                "{state}: bad sphere {sphere:?}"
            );
        }
        for line in &scene.lines {
            assert!(
                line.from.is_finite() && line.to.is_finite() && line.width.is_finite(),
                "{state}: bad line {line:?}"
            );
        }
        for polygon in &scene.polygons {
            assert!(polygon.corners.len() >= 3, "{state}: degenerate polygon");
            assert!(
                polygon.corners.iter().all(|corner| corner.is_finite()),
                "{state}: bad polygon corners"
            );
        }
        for label in &scene.labels {
            assert!(
                label.at.is_finite() && label.size.is_finite(),
                "{state}: bad label {label:?}"
            );
        }
    }

    #[test]
    fn scene_has_basket_bottle_balloon_and_ropes() {
        let sim = LiftSim::new();
        let scene = sim.output().scene;
        for text in [
            "地面 (ground)",
            "篮子 (basket)",
            "瓶子 (bottle)",
            "气球 (balloon)",
        ] {
            assert!(has_label(&scene, text), "missing label {text:?}");
        }
        let ground = scene
            .lines
            .iter()
            .find(|line| line.color == COLOR_GROUND)
            .expect("ground line");
        assert_eq!(ground.from, Vec3::new(-GROUND_HALF_WIDTH, 0.0, 0.0));
        assert_eq!(ground.to, Vec3::new(GROUND_HALF_WIDTH, 0.0, 0.0));

        let basket = scene
            .polygons
            .iter()
            .find(|polygon| polygon.color == COLOR_BASKET)
            .expect("basket body");
        let min_x = basket
            .corners
            .iter()
            .map(|corner| corner.x)
            .fold(f32::INFINITY, f32::min);
        let max_x = basket
            .corners
            .iter()
            .map(|corner| corner.x)
            .fold(f32::NEG_INFINITY, f32::max);
        let min_z = basket
            .corners
            .iter()
            .map(|corner| corner.z)
            .fold(f32::INFINITY, f32::min);
        let max_z = basket
            .corners
            .iter()
            .map(|corner| corner.z)
            .fold(f32::NEG_INFINITY, f32::max);
        assert!((max_x - min_x - 2.0 * BASKET_TOP_HALF_WIDTH).abs() < 1e-4);
        assert!((max_z - min_z - BASKET_HEIGHT).abs() < 1e-4);
        assert!(min_z.abs() < 1e-4, "basket rests on the ground");
        let weave = scene
            .lines
            .iter()
            .filter(|line| line.color == COLOR_BASKET_WEAVE)
            .count();
        assert_eq!(weave, 3);
        assert!(
            scene
                .polygons
                .iter()
                .any(|polygon| polygon.color == COLOR_GLASS_FILL),
            "bottle body fill"
        );
        assert!(
            scene
                .lines
                .iter()
                .filter(|line| line.color == COLOR_GLASS)
                .count()
                >= 8,
            "bottle outline"
        );

        let balloon = balloon_sphere(&scene);
        assert!((balloon.radius - BALLOON_MIN_RADIUS).abs() < 1e-4);
        assert!((balloon.center.z - BALLOON_CENTER_OFFSET).abs() < 1e-4);
        assert_eq!(balloon.color.a, 200, "translucent pink balloon");
        let ropes: Vec<&Line> = scene
            .lines
            .iter()
            .filter(|line| line.color == COLOR_ROPE && line.width == ROPE_WIDTH)
            .collect();
        assert_eq!(ropes.len(), 2);
        for (line, sign) in ropes.iter().zip([-1.0_f32, 1.0]) {
            assert!((line.from.x - sign * ROPE_TOP_HALF_GAP).abs() < 1e-4);
            assert!((line.from.z - BASKET_HEIGHT).abs() < 1e-4);
            assert!((line.to.x - sign * ROPE_BOTTOM_HALF_GAP).abs() < 1e-4);
            assert!((line.to.z - (BALLOON_CENTER_OFFSET - BALLOON_MIN_RADIUS)).abs() < 1e-4);
        }
        assert_eq!(
            scene
                .spheres
                .iter()
                .filter(|sphere| sphere.color == COLOR_BUBBLE)
                .count(),
            0,
            "no bubbles before the acid is poured"
        );

        // Reaction inflates the balloon.
        let mut sim = LiftSim::new();
        start_reaction(&mut sim);
        run_seconds(&mut sim, 3.0);
        assert!(sim.co2_in_balloon > 0);
        let inflated = sim.output().scene;
        let balloon = balloon_sphere(&inflated);
        assert!(
            balloon.radius > BALLOON_MIN_RADIUS + 0.5,
            "balloon grows with CO₂: {}",
            balloon.radius
        );
        assert!((balloon.radius - balloon_radius(sim.co2_in_balloon)).abs() < 1e-4);
        let balloon_label = inflated
            .labels
            .iter()
            .find(|label| label.text == "气球 (balloon)")
            .expect("balloon label");
        assert!(balloon_label.at.z > balloon.center.z + balloon.radius);

        // Lift off translates basket, balloon, ropes and labels upward together.
        let mut guard = 0;
        while sim.height <= 0.0 && guard < 800 {
            sim.step(0.02);
            guard += 1;
        }
        assert!(sim.height > 0.0, "2 scoops with open holes lift off");
        let height = sim.height as f32;
        let lifted = sim.output().scene;
        let basket = lifted
            .polygons
            .iter()
            .find(|polygon| polygon.color == COLOR_BASKET)
            .expect("basket body");
        let basket_min_z = basket
            .corners
            .iter()
            .map(|corner| corner.z)
            .fold(f32::INFINITY, f32::min);
        assert!(
            (basket_min_z - height).abs() < 1e-3,
            "basket at height {height}, got {basket_min_z}"
        );
        let balloon = balloon_sphere(&lifted);
        assert!((balloon.center.z - (height + BALLOON_CENTER_OFFSET)).abs() < 1e-3);
        let rope = lifted
            .lines
            .iter()
            .find(|line| line.color == COLOR_ROPE && line.width == ROPE_WIDTH)
            .expect("rope");
        assert!((rope.from.z - (height + BASKET_HEIGHT)).abs() < 1e-3);
        let basket_label = lifted
            .labels
            .iter()
            .find(|label| label.text == "篮子 (basket)")
            .expect("basket label");
        assert!((basket_label.at.z - (height + BASKET_LABEL_Z)).abs() < 1e-3);
    }

    #[test]
    fn co2_gas_flows_from_bottle_into_balloon() {
        let mut sim = LiftSim::new();
        start_reaction(&mut sim);
        let mut guard = 0;
        while sim.co2_flights.is_empty() && guard < 100 {
            sim.step(0.02);
            guard += 1;
        }
        assert!(!sim.co2_flights.is_empty(), "first CO₂ flight spawns");
        for _ in 0..8 {
            sim.step(0.02);
        }
        assert_eq!(sim.co2_in_balloon, 0, "no CO₂ reached the balloon yet");
        assert_eq!(sim.height, 0.0);
        let radius = balloon_radius(sim.co2_in_balloon);
        let mouth_z = BOTTLE_MOUTH_OFFSET;
        let bottom_z = BALLOON_CENTER_OFFSET - radius;
        let scene = sim.output().scene;
        let flight_c_radius = RADIUS_C * CO2_FLIGHT_SCALE * 2.0;
        let is_flight_carbon = |sphere: &Sphere| {
            sphere.color == COLOR_CARBON
                && (sphere.radius - flight_c_radius).abs() < 1e-4
                && sphere.center.z >= mouth_z - 1e-3
        };
        let flights: Vec<&Sphere> = scene
            .spheres
            .iter()
            .filter(|s| is_flight_carbon(s))
            .collect();
        assert_eq!(flights.len(), sim.co2_flights.len());
        assert!(!flights.is_empty());
        for sphere in &flights {
            assert!(
                sphere.center.z >= mouth_z - 1e-3 && sphere.center.z <= bottom_z + 1e-3,
                "flight z {} outside [{mouth_z}, {bottom_z}]",
                sphere.center.z
            );
        }
        let max_before = flights
            .iter()
            .map(|sphere| sphere.center.z)
            .fold(f32::MIN, f32::max);
        assert!(
            max_before > mouth_z + 0.3,
            "some CO₂ is already climbing the pipe: {max_before}"
        );
        assert_eq!(
            scene
                .spheres
                .iter()
                .filter(|sphere| sphere.color == COLOR_BUBBLE)
                .count(),
            BUBBLE_COUNT,
            "bubbles rise in the bottle while reacting"
        );
        for _ in 0..4 {
            sim.step(0.02);
        }
        let later = sim.output().scene;
        let max_after = later
            .spheres
            .iter()
            .filter(|sphere| is_flight_carbon(sphere))
            .map(|sphere| sphere.center.z)
            .fold(f32::MIN, f32::max);
        assert!(
            max_after > max_before,
            "CO₂ moves up the pipe: {max_before} -> {max_after}"
        );

        let mut guard = 0;
        while sim.co2_in_balloon == 0 && guard < 100 {
            sim.step(0.02);
            guard += 1;
        }
        assert!(sim.co2_in_balloon > 0, "first CO₂ arrives in the balloon");
        let arrived = sim.output().scene;
        let balloon = balloon_sphere(&arrived);
        assert!(balloon.radius > radius, "balloon inflates on arrival");
        assert!((balloon.radius - balloon_radius(sim.co2_in_balloon)).abs() < 1e-4);
    }

    #[test]
    fn leaking_byproducts_drip_only_when_holes_open() {
        // Open holes: reacting byproducts drip out of the basket.
        let mut sim = LiftSim::new();
        start_reaction(&mut sim);
        run_seconds(&mut sim, 0.5);
        assert!(sim.drip_timer > 0.0);
        let scene = sim.output().scene;
        let drops: Vec<&Sphere> = scene
            .spheres
            .iter()
            .filter(|sphere| sphere.color == COLOR_DROP)
            .collect();
        assert_eq!(drops.len(), DROP_COUNT);
        for drop in &drops {
            assert!((drop.radius - DROP_RADIUS).abs() < 1e-5);
            assert_eq!(drop.color, Rgba::with_alpha(125, 211, 252, 200));
            assert!(
                drop.center.z <= DROP_START_OFFSET + 1e-3
                    && drop.center.z >= DROP_START_OFFSET - DROP_FALL - 1e-3,
                "drop z {} outside the falling band",
                drop.center.z
            );
            assert!(drop.center.x.abs() <= DROP_SPACING * 2.0 + 1e-3);
        }
        assert!(has_label(&scene, "副产物漏出 (byproducts leak)"));
        assert!(!has_label(&scene, "漏孔堵住 (plugged)"));
        assert!(scene.lines.iter().all(|line| line.color != COLOR_PLUG));

        // Plugged holes: no droplets, a red cross and the plugged label instead.
        let mut plugged = LiftSim::new();
        plugged.trigger_action("toggle_plug").unwrap();
        start_reaction(&mut plugged);
        run_seconds(&mut plugged, 2.0);
        assert_eq!(plugged.drip_timer, 0.0);
        let scene = plugged.output().scene;
        assert!(
            scene
                .spheres
                .iter()
                .all(|sphere| sphere.color != COLOR_DROP)
        );
        assert!(!has_label(&scene, "副产物漏出 (byproducts leak)"));
        assert!(has_label(&scene, "漏孔堵住 (plugged)"));
        let crosses = scene
            .lines
            .iter()
            .filter(|line| line.color == COLOR_PLUG && line.width == PLUG_WIDTH)
            .count();
        assert_eq!(crosses, 2);

        // After the reaction ends the drip marker fades and drops disappear.
        run_seconds(&mut sim, 20.0);
        assert_eq!(sim.drip_timer, 0.0);
        let settled = sim.output().scene;
        assert!(
            settled
                .spheres
                .iter()
                .all(|sphere| sphere.color != COLOR_DROP)
        );
        assert!(!has_label(&settled, "副产物漏出 (byproducts leak)"));
    }

    #[test]
    fn lift_off_label_appears_when_rising() {
        let mut sim = LiftSim::new();
        start_reaction(&mut sim);
        let mut guard = 0;
        while sim.height <= 0.0 && guard < 800 {
            sim.step(0.02);
            guard += 1;
        }
        assert!(sim.height > 0.0, "2 scoops with open holes lift off");
        let scene = sim.output().scene;
        assert!(has_label(&scene, "升起来了！(lift off!)"));
        assert!(!has_label(&scene, "太重整不动 (too heavy)"));

        // Plugged holes: too heavy, never lifts.
        let mut plugged = LiftSim::new();
        plugged.trigger_action("toggle_plug").unwrap();
        start_reaction(&mut plugged);
        run_seconds(&mut plugged, 20.0);
        assert_eq!(plugged.height, 0.0);
        let scene = plugged.output().scene;
        assert!(!has_label(&scene, "升起来了！(lift off!)"));
        assert!(has_label(&scene, "太重整不动 (too heavy)"));

        // One scoop with open holes: still too heavy.
        let mut one = LiftSim::new();
        one.param_set_mut()
            .set(super::super::PARAM_SODA, 1.0)
            .unwrap();
        start_reaction(&mut one);
        run_seconds(&mut one, 20.0);
        assert_eq!(one.height, 0.0);
        let scene = one.output().scene;
        assert!(!has_label(&scene, "升起来了！(lift off!)"));
        assert!(has_label(&scene, "太重整不动 (too heavy)"));
    }

    #[test]
    fn all_scene_primitives_are_finite_across_states() {
        let mut sim = LiftSim::new();
        assert_scene_finite(&sim.output().scene, "initial");
        sim.trigger_action("add_soda").unwrap();
        assert_scene_finite(&sim.output().scene, "soda");
        sim.trigger_action("pour_acid").unwrap();
        run_seconds(&mut sim, 0.5);
        assert_scene_finite(&sim.output().scene, "reacting");
        sim.trigger_action("toggle_plug").unwrap();
        run_seconds(&mut sim, 1.0);
        assert_scene_finite(&sim.output().scene, "plugged");
        sim.trigger_action("toggle_plug").unwrap();
        run_seconds(&mut sim, 20.0);
        assert_scene_finite(&sim.output().scene, "lifted");

        let mut ceiling = LiftSim::new();
        start_reaction(&mut ceiling);
        run_seconds(&mut ceiling, 20.0);
        assert_eq!(ceiling.height, 8.0);
        assert_scene_finite(&ceiling.output().scene, "ceiling");
    }

    #[test]
    fn basket_is_translucent_and_bottle_draws_molecule_structures() {
        let mut sim = LiftSim::new();
        sim.trigger_action("add_soda").unwrap();
        let scene = sim.output().scene;
        let basket = scene
            .polygons
            .iter()
            .find(|polygon| polygon.color == COLOR_BASKET)
            .expect("basket body");
        assert!(
            basket.color.a < 255,
            "basket poly should be translucent: {:?}",
            basket.color
        );
        // Baking-soda molecules (CPK atoms + bonds) sit inside the bottle.
        let in_bottle = |sphere: &Sphere| {
            sphere.center.x.abs() <= BOTTLE_HALF_WIDTH + 0.1
                && sphere.center.z >= BOTTLE_BOTTOM_OFFSET - 0.05
                && sphere.center.z <= BOTTLE_TOP_OFFSET + 0.5
        };
        assert!(
            scene
                .spheres
                .iter()
                .any(|s| in_bottle(s) && s.color == COLOR_SODIUM),
            "soda molecule Na atoms drawn inside the bottle"
        );
        let bonds_a = scene
            .lines
            .iter()
            .filter(|l| l.color == COLOR_BOND && l.from.z <= BOTTLE_TOP_OFFSET + 0.5)
            .count();
        assert!(bonds_a > 0, "ball-and-stick bonds inside the bottle");

        // Pouring acid adds citric-acid molecules too.
        sim.trigger_action("pour_acid").unwrap();
        let mut more = LiftSim::new();
        more.trigger_action("add_soda").unwrap();
        let soda_only = more.output().scene;
        let bonds_before = soda_only
            .lines
            .iter()
            .filter(|l| l.color == COLOR_BOND)
            .count();
        let reacting = sim.output().scene;
        let bonds_after = reacting
            .lines
            .iter()
            .filter(|l| l.color == COLOR_BOND)
            .count();
        assert!(
            bonds_after > bonds_before,
            "acid molecules add bond lines: {bonds_before} -> {bonds_after}"
        );
    }

    #[test]
    fn basket_shadow_sits_on_the_ground_and_rises_with_lift_off() {
        let mut sim = LiftSim::new();
        let grounded = sim.output().scene;
        assert_eq!(grounded.shadows.len(), 1);
        assert_eq!(grounded.shadows[0].center, Vec3::new(0.0, 0.0, 0.0));
        assert!((grounded.shadows[0].radius_x - (BASKET_BOTTOM_HALF_WIDTH + 0.5)).abs() < 1e-4);
        assert_eq!(grounded.shadows[0].alpha, 90);

        start_reaction(&mut sim);
        let mut guard = 0;
        while sim.height <= 0.0 && guard < 800 {
            sim.step(0.02);
            guard += 1;
        }
        assert!(sim.height > 0.0, "lift-off happens with open leak holes");
        let lifted = sim.output().scene;
        assert_eq!(lifted.shadows.len(), 1);
        // The renderer fades and shrinks shadows with height, so the lift
        // height is carried in center.z.
        assert!((lifted.shadows[0].center.z - sim.height as f32).abs() < 1e-4);
    }
}
