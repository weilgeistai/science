//! Non-molecular scene of the CO₂ cart: ground, scrolling metre ruler,
//! finish barrier, cart frame + three wheels, lying glass bottle and the acid
//! liquid column. Molecular contents, the CO₂ jet and the legend cards are
//! added by the molecular layer.
//!
//! World convention: x is horizontal (right positive), z is up, y is depth;
//! 1 world unit = 1 metre, so the ruler maps straight onto world x. The cart
//! stays centered at x = 0 while the ground/ruler/barrier scroll left by
//! `distance`.

use sci_core::{Label, Line, Polygon, Rgba, Scene3D, Shadow, Sphere, Vec3};

use crate::reaction::molecules::{
    COLOR_SODIUM, RADIUS_NA, push_citric_acid, push_co2, push_equation, push_legend_scaled,
    push_molecule_cards, push_sodium_bicarbonate, push_water,
};

use super::{
    BOTTLE_CENTER_Z, CartSim, FINISH_DISTANCE, JET_FLIGHT_SECS, LINK_SECS, MOUTH_FLIGHT_SECS,
    SodiumIon, WaterMolecule, molecule_pos,
};

// ---- Geometry ----
/// Half-length of the ground line along x.
const GROUND_HALF_WIDTH: f32 = 24.0;
/// The ruler only draws metre marks within this distance of the cart.
const RULER_WINDOW: f32 = 12.0;
/// Static labels of the 0..=30 m ruler marks.
const METER_LABELS: [&str; 31] = [
    "0 m", "1 m", "2 m", "3 m", "4 m", "5 m", "6 m", "7 m", "8 m", "9 m", "10 m", "11 m", "12 m",
    "13 m", "14 m", "15 m", "16 m", "17 m", "18 m", "19 m", "20 m", "21 m", "22 m", "23 m", "24 m",
    "25 m", "26 m", "27 m", "28 m", "29 m", "30 m",
];

// Barrier.
const BARRIER_HALF_WIDTH: f32 = 0.25;
const BARRIER_HEIGHT: f32 = 6.0;
const BARRIER_LABEL_Z: f32 = 6.8;

// Cart.
const CART_FRAME_HALF_WIDTH: f32 = 7.5;
const CART_FRAME_BOTTOM: f32 = 2.7;
const CART_FRAME_TOP: f32 = 3.2;
const WHEEL_RADIUS: f32 = 1.4;
const WHEEL_CENTER_Z: f32 = 1.4;
const WHEEL_XS: [f32; 3] = [-5.2, 0.0, 5.2];
const WHEEL_SEGMENTS: usize = 12;
const HUB_RADIUS: f32 = 0.38;
const HUB_SEGMENTS: usize = 8;
const SPOKE_COUNT: usize = 4;

// Bottle (lying horizontally, mouth on the left).
const BOTTLE_RADIUS: f32 = 3.0;
const BOTTLE_HALF_LENGTH: f32 = 6.5;
/// Center x of the two semicircular end caps of the body capsule.
const BOTTLE_CAP_CENTER_X: f32 = BOTTLE_HALF_LENGTH - BOTTLE_RADIUS;
const BOTTLE_ARC_SEGMENTS: usize = 8;
const NECK_HALF_HEIGHT: f32 = 1.0;
/// x coordinate of the bottle mouth (leftmost point of the bottle).
pub(crate) const MOUTH_X: f32 = -8.2;
/// Center of the bottle mouth, where CO₂ jets leave the bottle.
pub(crate) const MOUTH_POS: Vec3 = Vec3::new(MOUTH_X, 0.0, BOTTLE_CENTER_Z);

// Liquid column (acid solution), only drawn once acid is poured.
const LIQUID_HALF_LENGTH: f32 = 6.2;
const LIQUID_BOTTOM_Z: f32 = 3.4;
const LIQUID_SURFACE_Z: f32 = 5.3;

// Molecules inside the bottle.
const MOLECULE_SCALE: f32 = 0.42;
/// The citric acid that just gave away a proton flashes 1.15× larger.
const ACID_FLASH_GAIN: f32 = 1.15;
const CO2_SCALE: f32 = 0.5;
/// Duration and gain of the birth glow of a fresh in-bottle CO₂ molecule.
const BIRTH_GLOW_SECS: f64 = 0.25;
const BIRTH_GLOW_GAIN: f32 = 0.35;
const LINK_WIDTH: f32 = 0.12;
/// Color of the proton-transfer link.
const COLOR_LINK: Rgba = Rgba::rgb(253, 224, 71);
// Drift amplitudes of the free Na+ ions and water molecules around their
// birth spot.
const ION_DRIFT_XY: f32 = 0.25;
const ION_DRIFT_Z: f32 = 0.2;
const WATER_DRIFT_XY: f32 = 0.2;
const WATER_DRIFT_Z: f32 = 0.15;

// CO₂ jet leaving the mouth to the left.
const JET_REACH: f32 = 3.0;
const JET_SWAY: f32 = 0.3;
/// The jet molecule shrinks by this fraction over its flight.
const JET_SCALE_FADE: f32 = 0.4;
/// How long a fresh jet draws the translucent cone at the mouth.
const JET_CONE_SECS: f64 = 0.18;
const JET_CONE_COLOR: Rgba = Rgba::with_alpha(241, 245, 249, 140);
/// Cone layers: (z offset from the mouth axis, half height at the mouth,
/// reach to the left of the mouth).
const JET_CONE_LAYERS: [(f32, f32, f32); 3] =
    [(-0.55, 0.22, 1.4), (0.0, 0.3, 1.9), (0.55, 0.22, 1.4)];

// ---- Styling ----
const COLOR_GROUND: Rgba = Rgba::rgb(203, 213, 225);
const COLOR_RULER_TICK: Rgba = Rgba::rgb(148, 163, 184);
const COLOR_RULER_LABEL: Rgba = Rgba::rgb(226, 232, 240);
const COLOR_BARRIER: Rgba = Rgba::rgb(180, 83, 9);
const COLOR_BARRIER_LABEL: Rgba = Rgba::rgb(254, 215, 170);
const COLOR_FRAME: Rgba = Rgba::rgb(70, 130, 180);
const COLOR_STRUT: Rgba = Rgba::rgb(71, 85, 105);
const COLOR_TIRE: Rgba = Rgba::rgb(38, 42, 48);
const COLOR_HUB: Rgba = Rgba::rgb(241, 245, 249);
const COLOR_SPOKE: Rgba = Rgba::rgb(241, 245, 249);
const COLOR_GLASS: Rgba = Rgba::rgb(148, 197, 231);
/// Translucent glass body tint (unlit polygon channel).
const COLOR_GLASS_BODY: Rgba = Rgba::with_alpha(148, 197, 231, 22);
/// Translucent glass neck tint (unlit polygon channel).
const COLOR_GLASS_NECK: Rgba = Rgba::with_alpha(148, 197, 231, 18);
/// Contact-shadow opacity under the cart.
const SHADOW_ALPHA: u8 = 90;
const COLOR_LIQUID: Rgba = Rgba::with_alpha(250, 240, 200, 130);
const COLOR_LIQUID_SURFACE: Rgba = Rgba::rgb(148, 197, 231);

const GROUND_WIDTH: f32 = 0.12;
const RULER_TICK_WIDTH: f32 = 0.12;
const RULER_LABEL_SIZE: f32 = 8.0;
const RULER_MAJOR_LABEL_SIZE: f32 = 10.0;
/// 标尺数字交错排成上下两行（偶数米在上、奇数米在下），相邻 1 m 的数字
/// 不会互相重叠。
const RULER_LABEL_Z_EVEN: f32 = -2.0;
const RULER_LABEL_Z_ODD: f32 = -2.9;
const BARRIER_LABEL_SIZE: f32 = 12.0;
const STRUT_WIDTH: f32 = 0.18;
const SPOKE_WIDTH: f32 = 0.12;
const GLASS_WIDTH: f32 = 0.22;
const LIQUID_SURFACE_WIDTH: f32 = 0.15;

/// Fills `scene` with the non-molecular part of the cart simulation.
pub(crate) fn add_scene(sim: &CartSim, scene: &mut Scene3D) {
    let distance = sim.distance as f32;
    add_ground(scene);
    add_ruler(scene, distance);
    add_barrier(scene, distance);
    add_cart(scene, distance);
    add_bottle(scene);
    // Contact shadow under the cart (it stays centred at x = 0 while the
    // ground and ruler scroll past).
    scene.shadows.push(Shadow {
        center: Vec3::new(0.0, 0.0, 0.0),
        radius_x: CART_FRAME_HALF_WIDTH + 0.4,
        radius_y: 1.9,
        alpha: SHADOW_ALPHA,
    });
    if sim.acid_present {
        add_liquid(scene);
    }
    add_bottle_molecules(sim, scene);
    add_co2_stream(sim, scene);
    push_legend_scaled(scene, 0.55, 16.0);
    push_equation(scene);
    push_molecule_cards(scene);
}

/// Horizontal ground line at z = 0.
fn add_ground(scene: &mut Scene3D) {
    scene.lines.push(Line {
        from: Vec3::new(-GROUND_HALF_WIDTH, 0.0, 0.0),
        to: Vec3::new(GROUND_HALF_WIDTH, 0.0, 0.0),
        color: COLOR_GROUND,
        width: GROUND_WIDTH,
        dashed: false,
    });
}

/// Metre ruler that scrolls left with the cart's distance.
fn add_ruler(scene: &mut Scene3D, distance: f32) {
    for (meter, text) in METER_LABELS.iter().enumerate() {
        let x = meter as f32 - distance;
        if x.abs() > RULER_WINDOW {
            continue;
        }
        let major = meter % 5 == 0;
        let tick_bottom = if major { -1.3 } else { -0.9 };
        scene.lines.push(Line {
            from: Vec3::new(x, 0.0, tick_bottom),
            to: Vec3::new(x, 0.0, 0.0),
            color: COLOR_RULER_TICK,
            width: RULER_TICK_WIDTH,
            dashed: false,
        });
        let label_z = if meter.is_multiple_of(2) {
            RULER_LABEL_Z_EVEN
        } else {
            RULER_LABEL_Z_ODD
        };
        scene.labels.push(Label {
            at: Vec3::new(x, 0.0, label_z),
            text,
            color: COLOR_RULER_LABEL,
            size: if major {
                RULER_MAJOR_LABEL_SIZE
            } else {
                RULER_LABEL_SIZE
            },
        });
    }
}

/// Finish barrier, pinned to world x = 30 - distance.
fn add_barrier(scene: &mut Scene3D, distance: f32) {
    let x = FINISH_DISTANCE as f32 - distance;
    scene.polygons.push(Polygon {
        corners: vec![
            Vec3::new(x - BARRIER_HALF_WIDTH, 0.0, 0.0),
            Vec3::new(x + BARRIER_HALF_WIDTH, 0.0, 0.0),
            Vec3::new(x + BARRIER_HALF_WIDTH, 0.0, BARRIER_HEIGHT),
            Vec3::new(x - BARRIER_HALF_WIDTH, 0.0, BARRIER_HEIGHT),
        ],
        color: COLOR_BARRIER,
    });
    scene.labels.push(Label {
        at: Vec3::new(x, 0.0, BARRIER_LABEL_Z),
        text: "挡板 (finish) 30 m",
        color: COLOR_BARRIER_LABEL,
        size: BARRIER_LABEL_SIZE,
    });
}

/// Cart centered at x = 0: frame plate, two struts and three spoked wheels.
fn add_cart(scene: &mut Scene3D, distance: f32) {
    scene.polygons.push(Polygon {
        corners: vec![
            Vec3::new(-CART_FRAME_HALF_WIDTH, 0.0, CART_FRAME_BOTTOM),
            Vec3::new(CART_FRAME_HALF_WIDTH, 0.0, CART_FRAME_BOTTOM),
            Vec3::new(CART_FRAME_HALF_WIDTH, 0.0, CART_FRAME_TOP),
            Vec3::new(-CART_FRAME_HALF_WIDTH, 0.0, CART_FRAME_TOP),
        ],
        color: COLOR_FRAME,
    });

    // Support struts from the frame down to the two outer wheel axles.
    for x in [WHEEL_XS[0], WHEEL_XS[2]] {
        scene.lines.push(Line {
            from: Vec3::new(x, 0.0, CART_FRAME_BOTTOM),
            to: Vec3::new(x, 0.0, WHEEL_CENTER_Z),
            color: COLOR_STRUT,
            width: STRUT_WIDTH,
            dashed: false,
        });
    }

    // Rolling right on the fixed cart = clockwise spokes; the wheel turns by
    // distance / radius as the ruler scrolls left.
    let wheel_angle = -distance / WHEEL_RADIUS;
    for center_x in WHEEL_XS {
        let center = Vec3::new(center_x, 0.0, WHEEL_CENTER_Z);
        scene.polygons.push(Polygon {
            corners: ring_points(center, WHEEL_RADIUS, WHEEL_SEGMENTS, 0.0),
            color: COLOR_TIRE,
        });
        scene.polygons.push(Polygon {
            corners: ring_points(center, HUB_RADIUS, HUB_SEGMENTS, 0.0),
            color: COLOR_HUB,
        });
        for spoke in 0..SPOKE_COUNT {
            let angle = wheel_angle + spoke as f32 * std::f32::consts::TAU / SPOKE_COUNT as f32;
            let dir = Vec3::new(angle.cos(), 0.0, angle.sin());
            scene.lines.push(Line {
                from: center,
                to: center + dir * WHEEL_RADIUS,
                color: COLOR_SPOKE,
                width: SPOKE_WIDTH,
                dashed: false,
            });
        }
    }
}

/// Lying glass bottle: cylindrical body capsule + neck + open mouth on the left.
fn add_bottle(scene: &mut Scene3D) {
    let cz = BOTTLE_CENTER_Z;
    let top = cz + BOTTLE_RADIUS;
    let bottom = cz - BOTTLE_RADIUS;

    // Translucent glass body silhouette (unlit polygon channel): straight top
    // and bottom walls closed by the two semicircular end caps, plus a
    // translucent neck quad. Drawn behind the outline lines so the bottle
    // reads as glass rather than a bare wireframe capsule.
    let mut body = vec![
        Vec3::new(-BOTTLE_CAP_CENTER_X, 0.0, top),
        Vec3::new(BOTTLE_CAP_CENTER_X, 0.0, top),
    ];
    for i in 1..BOTTLE_ARC_SEGMENTS {
        let angle = std::f32::consts::FRAC_PI_2
            - std::f32::consts::PI * i as f32 / BOTTLE_ARC_SEGMENTS as f32;
        body.push(Vec3::new(
            BOTTLE_CAP_CENTER_X + BOTTLE_RADIUS * angle.cos(),
            0.0,
            cz + BOTTLE_RADIUS * angle.sin(),
        ));
    }
    body.push(Vec3::new(BOTTLE_CAP_CENTER_X, 0.0, bottom));
    body.push(Vec3::new(-BOTTLE_CAP_CENTER_X, 0.0, bottom));
    for i in 1..BOTTLE_ARC_SEGMENTS {
        let angle = -std::f32::consts::FRAC_PI_2
            - std::f32::consts::PI * i as f32 / BOTTLE_ARC_SEGMENTS as f32;
        body.push(Vec3::new(
            -BOTTLE_CAP_CENTER_X + BOTTLE_RADIUS * angle.cos(),
            0.0,
            cz + BOTTLE_RADIUS * angle.sin(),
        ));
    }
    scene.unlit_polygons.push(Polygon {
        corners: body,
        color: COLOR_GLASS_BODY,
    });
    let shoulder_x = -BOTTLE_CAP_CENTER_X
        - (BOTTLE_RADIUS * BOTTLE_RADIUS - NECK_HALF_HEIGHT * NECK_HALF_HEIGHT).sqrt();
    let neck_top = MOUTH_POS.z + NECK_HALF_HEIGHT;
    let neck_bottom = MOUTH_POS.z - NECK_HALF_HEIGHT;
    scene.unlit_polygons.push(Polygon {
        corners: vec![
            Vec3::new(shoulder_x, 0.0, neck_top),
            Vec3::new(MOUTH_POS.x, 0.0, neck_top),
            Vec3::new(MOUTH_POS.x, 0.0, neck_bottom),
            Vec3::new(shoulder_x, 0.0, neck_bottom),
        ],
        color: COLOR_GLASS_NECK,
    });

    // Straight top and bottom walls of the body.
    push_glass_segment(
        scene,
        Vec3::new(-BOTTLE_CAP_CENTER_X, 0.0, top),
        Vec3::new(BOTTLE_CAP_CENTER_X, 0.0, top),
    );
    push_glass_segment(
        scene,
        Vec3::new(-BOTTLE_CAP_CENTER_X, 0.0, bottom),
        Vec3::new(BOTTLE_CAP_CENTER_X, 0.0, bottom),
    );

    // Left end cap: semicircle bulging left from top to bottom.
    push_glass_arc(
        scene,
        Vec3::new(-BOTTLE_CAP_CENTER_X, 0.0, cz),
        std::f32::consts::FRAC_PI_2,
        std::f32::consts::PI,
    );
    // Right end cap: semicircle bulging right from bottom to top.
    push_glass_arc(
        scene,
        Vec3::new(BOTTLE_CAP_CENTER_X, 0.0, cz),
        -std::f32::consts::FRAC_PI_2,
        std::f32::consts::PI,
    );

    // Neck: two horizontal walls meeting the left shoulder of the body, plus
    // the vertical mouth opening at MOUTH_X.
    let shoulder_x = -BOTTLE_CAP_CENTER_X
        - (BOTTLE_RADIUS * BOTTLE_RADIUS - NECK_HALF_HEIGHT * NECK_HALF_HEIGHT).sqrt();
    let neck_top = MOUTH_POS.z + NECK_HALF_HEIGHT;
    let neck_bottom = MOUTH_POS.z - NECK_HALF_HEIGHT;
    push_glass_segment(
        scene,
        Vec3::new(shoulder_x, 0.0, neck_top),
        Vec3::new(MOUTH_POS.x, 0.0, neck_top),
    );
    push_glass_segment(
        scene,
        Vec3::new(shoulder_x, 0.0, neck_bottom),
        Vec3::new(MOUTH_POS.x, 0.0, neck_bottom),
    );
    push_glass_segment(
        scene,
        Vec3::new(MOUTH_POS.x, 0.0, neck_bottom),
        Vec3::new(MOUTH_POS.x, 0.0, neck_top),
    );
}

/// Semi-transparent acid solution resting at the bottom of the bottle.
fn add_liquid(scene: &mut Scene3D) {
    scene.polygons.push(Polygon {
        corners: vec![
            Vec3::new(-LIQUID_HALF_LENGTH, 0.0, LIQUID_BOTTOM_Z),
            Vec3::new(LIQUID_HALF_LENGTH, 0.0, LIQUID_BOTTOM_Z),
            Vec3::new(LIQUID_HALF_LENGTH, 0.0, LIQUID_SURFACE_Z),
            Vec3::new(-LIQUID_HALF_LENGTH, 0.0, LIQUID_SURFACE_Z),
        ],
        color: COLOR_LIQUID,
    });
    scene.lines.push(Line {
        from: Vec3::new(-LIQUID_HALF_LENGTH, 0.0, LIQUID_SURFACE_Z),
        to: Vec3::new(LIQUID_HALF_LENGTH, 0.0, LIQUID_SURFACE_Z),
        color: COLOR_LIQUID_SURFACE,
        width: LIQUID_SURFACE_WIDTH,
        dashed: false,
    });
}

/// Molecular world inside the bottle: intact baking soda, citric acid losing
/// its acidic hydrogens, drifting Na+ ions and water molecules, and the fresh
/// proton-transfer links.
fn add_bottle_molecules(sim: &CartSim, scene: &mut Scene3D) {
    for molecule in sim.soda_molecules.iter().filter(|m| m.intact) {
        push_sodium_bicarbonate(
            scene,
            molecule_pos(molecule.pos, molecule.phase, sim.time),
            MOLECULE_SCALE,
        );
    }
    for (index, acid) in sim.acid_molecules.iter().enumerate() {
        let flashing = sim
            .acid_flash
            .iter()
            .any(|(other, until)| *other == index && sim.time < *until + LINK_SECS);
        let scale = if flashing {
            MOLECULE_SCALE * ACID_FLASH_GAIN
        } else {
            MOLECULE_SCALE
        };
        push_citric_acid(
            scene,
            molecule_pos(acid.pos, acid.phase, sim.time),
            acid.protons_left,
            scale,
        );
    }
    for ion in &sim.na_ions {
        scene.spheres.push(Sphere {
            center: sodium_ion_position(ion, sim.time),
            radius: RADIUS_NA * MOLECULE_SCALE,
            color: COLOR_SODIUM,
        });
    }
    for molecule in &sim.water {
        push_water(scene, water_position(molecule, sim.time), MOLECULE_SCALE);
    }
    for link in &sim.reaction_links {
        scene.lines.push(Line {
            from: link.from,
            to: link.to,
            color: COLOR_LINK,
            width: LINK_WIDTH,
            dashed: true,
        });
    }
}

/// CO₂ inside the bottle on its way to the mouth, the jet flying left out of
/// the mouth, and the translucent cone at the mouth right after an ejection.
fn add_co2_stream(sim: &CartSim, scene: &mut Scene3D) {
    for co2 in &sim.co2_in_bottle {
        let elapsed = sim.time - co2.spawn_time;
        let glow = if elapsed < BIRTH_GLOW_SECS {
            1.0 + BIRTH_GLOW_GAIN * (1.0 - elapsed / BIRTH_GLOW_SECS) as f32
        } else {
            1.0
        };
        let pos = co2_in_bottle_position(co2.start_pos, co2.spawn_time, sim.time);
        push_co2(scene, pos, CO2_SCALE * glow);
    }
    for jet in &sim.jets {
        let u = jet_u(jet.spawn_time, sim.time);
        let pos = jet_position(jet.spawn_time, sim.time);
        push_co2(scene, pos, CO2_SCALE * (1.0 - JET_SCALE_FADE * u));
    }
    if sim
        .jets
        .iter()
        .any(|jet| sim.time - jet.spawn_time < JET_CONE_SECS)
    {
        add_jet_cone(scene);
    }
}

/// Three translucent white layers fanning left from the mouth.
fn add_jet_cone(scene: &mut Scene3D) {
    let x0 = MOUTH_POS.x;
    let z0 = MOUTH_POS.z;
    for (dz, half, reach) in JET_CONE_LAYERS {
        let center_z = z0 + dz;
        scene.polygons.push(Polygon {
            corners: vec![
                Vec3::new(x0, 0.0, center_z - half),
                Vec3::new(x0, 0.0, center_z + half),
                Vec3::new(x0 - reach, 0.0, center_z + half * 0.25),
                Vec3::new(x0 - reach, 0.0, center_z - half * 0.25),
            ],
            color: JET_CONE_COLOR,
        });
    }
}

/// Position of a Na+ ion drifting around its birth spot.
fn sodium_ion_position(ion: &SodiumIon, time: f64) -> Vec3 {
    let t = time as f32;
    let phase = ion.phase;
    ion.pos
        + Vec3::new(
            ION_DRIFT_XY * (t * 0.8 + phase).sin(),
            ION_DRIFT_XY * (t * 0.7 + phase * 1.3).sin(),
            ION_DRIFT_Z * (t * 0.9 + phase * 0.7).cos(),
        )
}

/// Position of a water molecule drifting around its birth spot.
fn water_position(molecule: &WaterMolecule, time: f64) -> Vec3 {
    let t = time as f32;
    let phase = molecule.phase;
    molecule.pos
        + Vec3::new(
            WATER_DRIFT_XY * (t * 0.9 + phase).sin(),
            WATER_DRIFT_XY * (t * 0.8 + 1.1 * phase).sin(),
            WATER_DRIFT_Z * (t * 1.0 + 0.9 * phase).cos(),
        )
}

/// Position of a CO₂ molecule flying from its birth spot to the mouth: a
/// smooth (ease-in-out) interpolation over MOUTH_FLIGHT_SECS.
fn co2_in_bottle_position(start_pos: Vec3, spawn_time: f64, time: f64) -> Vec3 {
    let u = ((time - spawn_time) / MOUTH_FLIGHT_SECS).clamp(0.0, 1.0) as f32;
    let eased = u * u * (3.0 - 2.0 * u);
    start_pos + (MOUTH_POS - start_pos) * eased
}

/// Normalized age (0..=1) of a jet particle.
fn jet_u(spawn_time: f64, time: f64) -> f32 {
    ((time - spawn_time) / JET_FLIGHT_SECS).clamp(0.0, 1.0) as f32
}

/// Position of a jet particle: strictly to the left of the mouth, with a
/// small vertical sway.
fn jet_position(spawn_time: f64, time: f64) -> Vec3 {
    let u = jet_u(spawn_time, time);
    let sway = (u * std::f32::consts::TAU + spawn_time as f32 * 3.0).sin() * JET_SWAY;
    MOUTH_POS + Vec3::new(-JET_REACH * u, 0.0, sway)
}

/// Points around a circle in the xz plane.
fn ring_points(center: Vec3, radius: f32, segments: usize, rotation: f32) -> Vec<Vec3> {
    (0..segments)
        .map(|i| {
            let angle = rotation + i as f32 * std::f32::consts::TAU / segments as f32;
            center + Vec3::new(angle.cos(), 0.0, angle.sin()) * radius
        })
        .collect()
}

fn push_glass_segment(scene: &mut Scene3D, from: Vec3, to: Vec3) {
    scene.lines.push(Line {
        from,
        to,
        color: COLOR_GLASS,
        width: GLASS_WIDTH,
        dashed: false,
    });
}

/// Pushes a glass arc in the xz plane from `start_angle` sweeping `sweep`.
fn push_glass_arc(scene: &mut Scene3D, center: Vec3, start_angle: f32, sweep: f32) {
    let mut previous =
        center + Vec3::new(start_angle.cos(), 0.0, start_angle.sin()) * BOTTLE_RADIUS;
    for i in 1..=BOTTLE_ARC_SEGMENTS {
        let angle = start_angle + sweep * i as f32 / BOTTLE_ARC_SEGMENTS as f32;
        let next = center + Vec3::new(angle.cos(), 0.0, angle.sin()) * BOTTLE_RADIUS;
        push_glass_segment(scene, previous, next);
        previous = next;
    }
}

#[cfg(test)]
mod tests {
    use super::super::Stage;
    use super::*;
    use crate::reaction::molecules::{COLOR_HYDROGEN, COLOR_OXYGEN, RADIUS_O, WATER_H_OFFSET};
    use sci_core::Simulation;

    fn label_at<'a>(scene: &'a Scene3D, text: &str) -> &'a Label {
        scene
            .labels
            .iter()
            .find(|label| label.text == text)
            .unwrap_or_else(|| panic!("missing label {text:?}"))
    }

    fn ruler_ticks(scene: &Scene3D) -> Vec<&Line> {
        scene
            .lines
            .iter()
            .filter(|line| line.color == COLOR_RULER_TICK && line.width == RULER_TICK_WIDTH)
            .collect()
    }

    fn ground_lines(scene: &Scene3D) -> Vec<&Line> {
        scene
            .lines
            .iter()
            .filter(|line| line.color == COLOR_GROUND)
            .collect()
    }

    fn barrier_polygons(scene: &Scene3D) -> Vec<&Polygon> {
        scene
            .polygons
            .iter()
            .filter(|poly| poly.color == COLOR_BARRIER)
            .collect()
    }

    fn glass_lines(scene: &Scene3D) -> Vec<&Line> {
        scene
            .lines
            .iter()
            .filter(|line| line.color == COLOR_GLASS)
            .collect()
    }

    fn frame_polygons(scene: &Scene3D) -> Vec<&Polygon> {
        scene
            .polygons
            .iter()
            .filter(|poly| poly.color == COLOR_FRAME)
            .collect()
    }

    fn hub_centers(scene: &Scene3D) -> Vec<Vec3> {
        scene
            .polygons
            .iter()
            .filter(|poly| poly.color == COLOR_HUB)
            .map(|poly| {
                let sum = poly
                    .corners
                    .iter()
                    .fold(Vec3::new(0.0, 0.0, 0.0), |acc, corner| acc + *corner);
                sum * (1.0 / poly.corners.len() as f32)
            })
            .collect()
    }

    fn spokes(scene: &Scene3D) -> Vec<&Line> {
        scene
            .lines
            .iter()
            .filter(|line| line.color == COLOR_SPOKE && line.width == SPOKE_WIDTH)
            .collect()
    }

    #[test]
    fn ground_ruler_and_barrier_scroll_with_distance() {
        let mut sim = CartSim::new();
        let at0 = sim.output().scene;

        for (text, x) in [("0 m", 0.0), ("5 m", 5.0), ("10 m", 10.0)] {
            assert!(
                (label_at(&at0, text).at.x - x).abs() < 1e-4,
                "{text} should start at x={x}"
            );
        }
        // Ruler number labels alternate between two rows so adjacent 1 m
        // labels never overlap: even meters on the upper row, odd on the lower.
        let number_labels: Vec<&Label> = at0
            .labels
            .iter()
            .filter(|l| {
                l.text.ends_with(" m")
                    && l.text.chars().next().is_some_and(|ch| ch.is_ascii_digit())
            })
            .collect();
        assert_eq!(number_labels.len(), 13);
        for label in &number_labels {
            let meter: usize = label
                .text
                .trim_end_matches(" m")
                .parse()
                .expect("meter number");
            let expected_z = if meter.is_multiple_of(2) {
                RULER_LABEL_Z_EVEN
            } else {
                RULER_LABEL_Z_ODD
            };
            assert!(
                (label.at.z - expected_z).abs() < 1e-4,
                "{} should sit on its alternating row: z={}",
                label.text,
                label.at.z
            );
        }
        for a in &number_labels {
            for b in &number_labels {
                if a.text != b.text && (a.at.z - b.at.z).abs() < 0.5 {
                    assert!(
                        (a.at.x - b.at.x).abs() >= 1.9,
                        "same-row ruler labels overlap: {} vs {}",
                        a.text,
                        b.text
                    );
                }
            }
        }
        // distance 0: marks 0..=12 m are inside the 12 m window -> 13 ticks.
        assert_eq!(ruler_ticks(&at0).len(), 13);
        let ground0 = ground_lines(&at0);
        assert_eq!(ground0.len(), 1);
        assert_eq!(ground0[0].from, Vec3::new(-24.0, 0.0, 0.0));
        assert_eq!(ground0[0].to, Vec3::new(24.0, 0.0, 0.0));

        let wall0 = barrier_polygons(&at0);
        assert_eq!(wall0.len(), 1);
        let wall_min_x0 = wall0[0]
            .corners
            .iter()
            .map(|corner| corner.x)
            .fold(f32::INFINITY, f32::min);
        assert!((wall_min_x0 - 29.75).abs() < 1e-4);
        assert!((label_at(&at0, "挡板 (finish) 30 m").at.x - 30.0).abs() < 1e-4);

        sim.distance = 5.0;
        let at5 = sim.output().scene;
        for (text, x_before) in [("0 m", 0.0), ("5 m", 5.0), ("10 m", 10.0)] {
            let x_after = label_at(&at5, text).at.x;
            assert!(
                (x_after - (x_before - 5.0)).abs() < 1e-4,
                "{text} should move left by 5.0, got {x_after}"
            );
        }
        assert!((label_at(&at5, "10 m").at.x - 5.0).abs() < 1e-4);

        // distance 5: marks 0..=17 m -> 18 ticks at x = m - 5.
        let ticks5 = ruler_ticks(&at5);
        assert_eq!(ticks5.len(), 18);
        let mut tick_xs: Vec<f32> = ticks5.iter().map(|line| line.from.x).collect();
        tick_xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
        for (meter, x) in tick_xs.iter().enumerate() {
            assert!(
                (x - (meter as f32 - 5.0)).abs() < 1e-4,
                "tick {meter} at {x}"
            );
        }
        // Major marks (every 5 m) are longer than minor ones.
        let major5 = ticks5
            .iter()
            .find(|line| (line.from.x - 0.0).abs() < 1e-4)
            .expect("5 m tick");
        assert!((major5.from.z - (-1.3)).abs() < 1e-4);
        let minor5 = ticks5
            .iter()
            .find(|line| (line.from.x - 1.0).abs() < 1e-4)
            .expect("6 m tick");
        assert!((minor5.from.z - (-0.9)).abs() < 1e-4);

        let wall5 = barrier_polygons(&at5);
        let wall_min_x5 = wall5[0]
            .corners
            .iter()
            .map(|corner| corner.x)
            .fold(f32::INFINITY, f32::min);
        assert!((wall_min_x5 - 24.75).abs() < 1e-4);
        assert!((label_at(&at5, "挡板 (finish) 30 m").at.x - 25.0).abs() < 1e-4);

        // The ground line never moves.
        let ground5 = ground_lines(&at5);
        assert_eq!(ground5.len(), 1);
        assert_eq!(ground5[0].from, ground0[0].from);
        assert_eq!(ground5[0].to, ground0[0].to);

        // Fixed full window: at distance 15, marks 3..=27 m -> 25 ticks.
        sim.distance = 15.0;
        let at15 = sim.output().scene;
        assert_eq!(ruler_ticks(&at15).len(), 25);
        assert!((label_at(&at15, "挡板 (finish) 30 m").at.x - 15.0).abs() < 1e-4);
    }

    #[test]
    fn cart_stays_centered_while_wheels_rotate() {
        let mut sim = CartSim::new();
        let at0 = sim.output().scene;
        sim.distance = 5.0;
        let at5 = sim.output().scene;

        // Frame plate stays put.
        let frame0 = frame_polygons(&at0);
        let frame5 = frame_polygons(&at5);
        assert_eq!(frame0.len(), 1);
        assert_eq!(frame0[0].corners, frame5[0].corners);

        // Three wheel hubs at the pinned centers.
        let centers0 = hub_centers(&at0);
        let centers5 = hub_centers(&at5);
        assert_eq!(centers0.len(), 3);
        for (center, expected_x) in centers0.iter().zip(WHEEL_XS) {
            assert!((center.x - expected_x).abs() < 1e-4);
            assert!((center.z - WHEEL_CENTER_Z).abs() < 1e-4);
        }
        for (before, after) in centers0.iter().zip(&centers5) {
            assert!((*before - *after).length() < 1e-4, "wheel center moved");
        }

        // Spokes rotate by distance / radius while staying on the rim.
        let spokes0 = spokes(&at0);
        let spokes5 = spokes(&at5);
        assert_eq!(spokes0.len(), 3 * SPOKE_COUNT);
        assert_eq!(spokes5.len(), 3 * SPOKE_COUNT);
        let expected_delta = (5.0_f32 / WHEEL_RADIUS).rem_euclid(std::f32::consts::TAU);
        let mut rotated = false;
        for (before, after) in spokes0.iter().zip(&spokes5) {
            let center = before.from;
            assert_eq!(before.from, after.from, "spoke hub moves with the cart");
            let r0 = (before.to - center).length();
            let r5 = (after.to - center).length();
            assert!((r0 - WHEEL_RADIUS).abs() < 1e-4);
            assert!((r5 - WHEEL_RADIUS).abs() < 1e-4);
            let a0 = (before.to.z - center.z).atan2(before.to.x - center.x);
            let a5 = (after.to.z - center.z).atan2(after.to.x - center.x);
            let delta = (a0 - a5).rem_euclid(std::f32::consts::TAU);
            assert!(
                (delta - expected_delta).abs() < 1e-3,
                "spoke rotation {delta} vs {expected_delta}"
            );
            if (before.to - after.to).length() > 1e-3 {
                rotated = true;
            }
        }
        assert!(rotated, "at least one spoke endpoint must move");
    }

    #[test]
    fn bottle_is_horizontal_with_mouth_on_the_left() {
        let mut sim = CartSim::new();
        let at0 = sim.output().scene;
        let glass0 = glass_lines(&at0);
        assert!(!glass0.is_empty());

        // With no acid poured yet, every glass-coloured line belongs to the bottle.
        let vertices: Vec<Vec3> = glass0
            .iter()
            .flat_map(|line| [line.from, line.to])
            .collect();
        let min_x = vertices.iter().map(|v| v.x).fold(f32::INFINITY, f32::min);
        let max_x = vertices
            .iter()
            .map(|v| v.x)
            .fold(f32::NEG_INFINITY, f32::max);
        let min_z = vertices.iter().map(|v| v.z).fold(f32::INFINITY, f32::min);
        let max_z = vertices
            .iter()
            .map(|v| v.z)
            .fold(f32::NEG_INFINITY, f32::max);
        let x_span = max_x - min_x;
        let z_span = max_z - min_z;
        assert!(
            x_span > z_span,
            "bottle should lie horizontally: x span {x_span}, z span {z_span}"
        );

        // The mouth is the leftmost point and sticks out beyond the body.
        assert!((min_x - MOUTH_X).abs() < 1e-4, "min x {min_x}");
        assert!(min_x < -BOTTLE_HALF_LENGTH);
        assert!(
            (max_x - BOTTLE_HALF_LENGTH).abs() < 1e-4,
            "right end {max_x}"
        );

        // The neck is centered on the bottle axis (z = 6.2).
        let mouth_z: Vec<f32> = vertices
            .iter()
            .filter(|v| (v.x - MOUTH_X).abs() < 1e-3)
            .map(|v| v.z)
            .collect();
        assert!(!mouth_z.is_empty());
        let neck_min = mouth_z.iter().copied().fold(f32::INFINITY, f32::min);
        let neck_max = mouth_z.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        assert!((neck_min - 5.2).abs() < 1e-4);
        assert!((neck_max - 7.2).abs() < 1e-4);
        assert!(((neck_min + neck_max) * 0.5 - BOTTLE_CENTER_Z).abs() < 1e-4);

        // The bottle rests on the cart frame (z = 3.2).
        assert!(min_z >= 3.2 - 0.05, "bottle bottom z {min_z}");
        assert!((min_z - CART_FRAME_TOP).abs() < 1e-4);

        // Scrolling the ruler never moves the cart or the bottle.
        sim.distance = 5.0;
        let at5 = sim.output().scene;
        let glass5 = glass_lines(&at5);
        assert_eq!(glass0.len(), glass5.len());
        for (before, after) in glass0.iter().zip(&glass5) {
            assert_eq!(before.from, after.from);
            assert_eq!(before.to, after.to);
        }
        assert_eq!(
            frame_polygons(&at0)[0].corners,
            frame_polygons(&at5)[0].corners
        );
    }

    #[test]
    fn liquid_appears_only_after_pouring() {
        let mut sim = CartSim::new();
        let has_liquid =
            |scene: &Scene3D| scene.polygons.iter().any(|poly| poly.color == COLOR_LIQUID);
        assert!(!has_liquid(&sim.output().scene));

        sim.trigger_action("add_soda").unwrap();
        assert!(
            !has_liquid(&sim.output().scene),
            "powder alone does not draw the liquid column"
        );

        sim.trigger_action("pour_acid").unwrap();
        let scene = sim.output().scene;
        let liquid: Vec<&Polygon> = scene
            .polygons
            .iter()
            .filter(|poly| poly.color == COLOR_LIQUID)
            .collect();
        assert_eq!(liquid.len(), 1);
        let fill = liquid[0];
        assert!(fill.color.a < 255 && fill.color.a > 0);
        assert!(fill.corners.len() >= 3);
        for corner in &fill.corners {
            assert!(
                (-BOTTLE_HALF_LENGTH..=BOTTLE_HALF_LENGTH).contains(&corner.x),
                "liquid x {} outside the bottle body",
                corner.x
            );
            assert!(
                (CART_FRAME_TOP..=BOTTLE_CENTER_Z + BOTTLE_RADIUS).contains(&corner.z),
                "liquid z {} outside the bottle",
                corner.z
            );
            assert_eq!(corner.y, 0.0);
        }
        let surface = scene
            .lines
            .iter()
            .find(|line| line.color == COLOR_LIQUID_SURFACE && line.width == LIQUID_SURFACE_WIDTH)
            .expect("liquid surface line");
        assert!((surface.from.z - LIQUID_SURFACE_Z).abs() < 1e-4);
        assert!((surface.to.z - LIQUID_SURFACE_Z).abs() < 1e-4);

        // Pouring again does not duplicate the liquid.
        sim.trigger_action("pour_acid").unwrap();
        assert_eq!(
            sim.output()
                .scene
                .polygons
                .iter()
                .filter(|poly| poly.color == COLOR_LIQUID)
                .count(),
            1
        );
    }

    /// Spheres of the bottle world: excludes the legend (x = -28) and the
    /// molecule reference cards (x >= 12).
    fn bottle_spheres(scene: &Scene3D) -> Vec<&Sphere> {
        scene
            .spheres
            .iter()
            .filter(|s| s.center.x > -12.0 && s.center.x < 12.0)
            .collect()
    }

    fn cone_polygons(scene: &Scene3D) -> Vec<&Polygon> {
        scene
            .polygons
            .iter()
            .filter(|poly| poly.color == JET_CONE_COLOR)
            .collect()
    }

    #[test]
    fn molecules_stay_inside_the_horizontal_bottle() {
        let mut sim = CartSim::new();
        sim.trigger_action("add_soda").unwrap();

        // Powder only: all baking-soda atoms sit in the lower-left of the
        // lying bottle.
        let scene = sim.output().scene;
        let spheres = bottle_spheres(&scene);
        assert!(!spheres.is_empty());
        let count = spheres.len() as f32;
        let mean_x: f32 = spheres.iter().map(|s| s.center.x).sum::<f32>() / count;
        let mean_z: f32 = spheres.iter().map(|s| s.center.z).sum::<f32>() / count;
        assert!(mean_x < 0.0, "soda mean x {mean_x}");
        assert!(mean_z < BOTTLE_CENTER_Z, "soda mean z {mean_z}");
        for sphere in &spheres {
            assert!(
                (-8.2..=6.8).contains(&sphere.center.x),
                "soda x {} outside the bottle",
                sphere.center.x
            );
            assert!(
                (3.0..=9.4).contains(&sphere.center.z),
                "soda z {} outside the bottle",
                sphere.center.z
            );
        }

        // After pouring acid and reacting for 0.3 s, soda, acid, Na+, water
        // and the in-bottle CO₂ are all present and inside the bottle.
        sim.trigger_action("pour_acid").unwrap();
        for _ in 0..36 {
            sim.step(1.0 / 120.0);
        }
        assert!(!sim.co2_in_bottle.is_empty());
        assert!(!sim.na_ions.is_empty());
        assert!(!sim.water.is_empty());
        assert!(sim.jets.is_empty(), "no jet has left the mouth yet");
        let scene = sim.output().scene;
        let spheres = bottle_spheres(&scene);
        assert!(spheres.len() > 100);
        for sphere in &spheres {
            assert!(
                (-8.2..=6.8).contains(&sphere.center.x),
                "molecule x {} outside the bottle (z {}, r {}, color {:?})",
                sphere.center.x,
                sphere.center.z,
                sphere.radius,
                sphere.color
            );
            assert!(
                (3.0..=9.4).contains(&sphere.center.z),
                "molecule z {} outside the bottle (x {}, r {})",
                sphere.center.z,
                sphere.center.x,
                sphere.radius
            );
        }
    }

    #[test]
    fn co2_travels_left_from_mouth_and_fades() {
        let mut sim = CartSim::new();
        sim.trigger_action("add_soda").unwrap();
        sim.trigger_action("pour_acid").unwrap();
        let mut steps = 0usize;
        while sim.co2_ejected == 0 && steps < 600 {
            sim.step(1.0 / 120.0);
            steps += 1;
        }
        assert!(sim.co2_ejected >= 1, "first CO₂ leaves the mouth");
        assert!(!sim.jets.is_empty());

        // Soon after the first ejection, a jet CO₂ atom is left of the mouth
        // and keeps moving further left over time.
        let leftmost = |scene: &Scene3D| -> f32 {
            scene
                .spheres
                .iter()
                .filter(|s| s.center.x > -12.0 && s.center.x < MOUTH_X)
                .map(|s| s.center.x)
                .fold(f32::INFINITY, f32::min)
        };
        let x0 = leftmost(&sim.output().scene);
        assert!(x0 < MOUTH_X, "jet CO₂ atom left of the mouth: {x0}");
        for _ in 0..6 {
            sim.step(1.0 / 120.0);
        }
        let x1 = leftmost(&sim.output().scene);
        assert!(x1 < x0 - 0.05, "jet travels strictly left: {x0} -> {x1}");
        for _ in 0..24 {
            sim.step(1.0 / 120.0);
        }
        let x2 = leftmost(&sim.output().scene);
        assert!(x2 < x1, "jet keeps moving left: {x1} -> {x2}");

        // Run until the reaction is over (Coasting): no further jet is born.
        // The last jet is fresh on arrival, then after more than
        // JET_FLIGHT_SECS every jet has faded away.
        let mut coast_steps = 0usize;
        while sim.stage != Stage::Coasting && coast_steps < 60 * 120 {
            sim.step(1.0 / 120.0);
            coast_steps += 1;
        }
        assert_eq!(sim.stage, Stage::Coasting);
        assert!(leftmost(&sim.output().scene) < MOUTH_X, "last jet is out");
        for _ in 0..120 {
            sim.step(1.0 / 120.0);
        }
        assert!(sim.jets.is_empty(), "jets expire after JET_FLIGHT_SECS");
        let remaining = leftmost(&sim.output().scene);
        assert!(
            remaining.is_infinite(),
            "no CO₂ atoms stay left of the mouth: {remaining}"
        );
    }

    #[test]
    fn jet_cone_appears_right_after_ejection() {
        let mut sim = CartSim::new();
        sim.trigger_action("add_soda").unwrap();
        sim.trigger_action("pour_acid").unwrap();
        let mut steps = 0usize;
        while sim.co2_ejected == 0 && steps < 600 {
            sim.step(1.0 / 120.0);
            steps += 1;
        }
        assert!(sim.co2_ejected >= 1);

        let scene = sim.output().scene;
        let cones = cone_polygons(&scene);
        assert!(
            (2..=3).contains(&cones.len()),
            "cone layers: {}",
            cones.len()
        );
        for cone in &cones {
            assert!(cone.corners.len() >= 3);
            assert!(cone.color.a > 0 && cone.color.a < 255, "translucent cone");
            for corner in &cone.corners {
                assert!(
                    corner.x <= MOUTH_X + 1e-4,
                    "cone extends right of the mouth: {}",
                    corner.x
                );
                assert!(
                    corner.x >= MOUTH_X - 2.0 - 1e-4,
                    "cone reaches too far: {}",
                    corner.x
                );
                assert!(corner.x.is_finite() && corner.z.is_finite());
            }
            let min_x = cone
                .corners
                .iter()
                .map(|c| c.x)
                .fold(f32::INFINITY, f32::min);
            assert!(min_x < MOUTH_X - 1.0, "cone reaches left: {min_x}");
        }

        // Run to coasting: no more CO₂ leaves the mouth. The last jet is
        // fresh, then 0.3 s later the cone has disappeared while the jet
        // particles are still flying.
        let mut coast_steps = 0usize;
        while sim.stage != Stage::Coasting && coast_steps < 60 * 120 {
            sim.step(1.0 / 120.0);
            coast_steps += 1;
        }
        assert_eq!(sim.stage, Stage::Coasting);
        assert_eq!(
            cone_polygons(&sim.output().scene).len(),
            3,
            "the last fresh jet draws the cone"
        );
        for _ in 0..36 {
            sim.step(1.0 / 120.0);
        }
        assert!(!sim.jets.is_empty(), "jets are still flying");
        assert!(
            cone_polygons(&sim.output().scene).is_empty(),
            "the cone only lasts 0.18 s"
        );
    }

    #[test]
    fn legend_equation_and_cards_are_always_drawn() {
        let pinned = [
            "C 碳 (carbon)",
            "反应式：柠檬酸 + 3 小苏打 ->",
            "柠檬酸 C₆H₈O₇",
            "小苏打 NaHCO₃",
            "二氧化碳 CO₂",
        ];
        let mut sim = CartSim::new();
        let waiting = sim.output().scene;
        let waiting_at: Vec<Vec3> = pinned
            .iter()
            .map(|text| label_at(&waiting, text).at)
            .collect();

        // Reacting: the reference labels stay in exactly the same place even
        // after the cart has travelled (the ruler/barrier scroll, these do not).
        sim.trigger_action("add_soda").unwrap();
        sim.trigger_action("pour_acid").unwrap();
        for _ in 0..120 {
            sim.step(1.0 / 120.0);
        }
        assert!(sim.distance > 0.0);
        let reacting = sim.output().scene;
        for (text, at) in pinned.iter().zip(&waiting_at) {
            assert_eq!(label_at(&reacting, text).at, *at, "{text} moved");
        }
        sim.distance = 5.0;
        let scrolled = sim.output().scene;
        for (text, at) in pinned.iter().zip(&waiting_at) {
            assert_eq!(
                label_at(&scrolled, text).at,
                *at,
                "{text} moved with distance"
            );
        }

        // The four legend atom swatches are drawn every frame too.
        let legend = reacting
            .spheres
            .iter()
            .filter(|s| (s.radius - 0.55).abs() < 1e-6)
            .count();
        assert_eq!(legend, 4, "four legend atom swatches");
    }

    #[test]
    fn water_and_sodium_stay_in_bottle_drifting() {
        let mut sim = CartSim::new();
        sim.trigger_action("add_soda").unwrap();
        sim.trigger_action("pour_acid").unwrap();
        for _ in 0..48 {
            sim.step(1.0 / 120.0);
        }
        let reactions = sim.reactions_done as usize;
        assert!(reactions >= 3, "reactions done: {reactions}");
        assert_eq!(sim.water.len(), reactions);
        assert_eq!(sim.na_ions.len(), reactions);

        let scene = sim.output().scene;
        let in_bottle = |p: Vec3| (-8.2..=6.8).contains(&p.x) && (3.0..=9.4).contains(&p.z);

        // Every reaction leaves one water molecule (red O + two white H at
        // the pinned V offsets) drifting inside the bottle.
        for molecule in &sim.water {
            let o_pos = water_position(molecule, sim.time);
            assert!(in_bottle(o_pos), "water O at {o_pos:?}");
            assert!(
                scene.spheres.iter().any(|s| {
                    s.color == COLOR_OXYGEN
                        && (s.center - o_pos).length() < 1e-3
                        && (s.radius - RADIUS_O * MOLECULE_SCALE).abs() < 1e-4
                }),
                "water O sphere at {o_pos:?}"
            );
            let h = Vec3::new(WATER_H_OFFSET.0, 0.0, WATER_H_OFFSET.1) * MOLECULE_SCALE;
            for offset in [h, Vec3::new(-h.x, 0.0, h.z)] {
                let pos = o_pos + offset;
                assert!(
                    scene
                        .spheres
                        .iter()
                        .any(|s| s.color == COLOR_HYDROGEN && (s.center - pos).length() < 1e-3),
                    "water H sphere at {pos:?}"
                );
            }
        }

        // Every reaction leaves one purple Na+ sphere drifting in the bottle.
        for ion in &sim.na_ions {
            let pos = sodium_ion_position(ion, sim.time);
            assert!(in_bottle(pos), "Na+ at {pos:?}");
            assert!(
                scene.spheres.iter().any(|s| {
                    s.color == COLOR_SODIUM
                        && (s.center - pos).length() < 1e-3
                        && (s.radius - RADIUS_NA * MOLECULE_SCALE).abs() < 1e-4
                }),
                "Na+ sphere at {pos:?}"
            );
        }

        // Sodium is conserved: bottle purple spheres = intact soda + free Na+.
        let purple = scene
            .spheres
            .iter()
            .filter(|s| s.center.x > -12.0 && s.center.x < 12.0 && s.color == COLOR_SODIUM)
            .count();
        assert_eq!(purple, sim.intact_count() + sim.na_ions.len());

        // The fresh proton-transfer link is drawn dashed in the link colour.
        assert!(
            scene
                .lines
                .iter()
                .any(|l| l.dashed && l.color == COLOR_LINK),
            "reaction link dashed line"
        );

        // Water and Na+ keep drifting but stay inside the bottle.
        let before_water: Vec<Vec3> = sim
            .water
            .iter()
            .map(|m| water_position(m, sim.time))
            .collect();
        let before_ions: Vec<Vec3> = sim
            .na_ions
            .iter()
            .map(|i| sodium_ion_position(i, sim.time))
            .collect();
        for _ in 0..60 {
            sim.step(1.0 / 120.0);
        }
        let after_water: Vec<Vec3> = sim
            .water
            .iter()
            .map(|m| water_position(m, sim.time))
            .collect();
        let after_ions: Vec<Vec3> = sim
            .na_ions
            .iter()
            .map(|i| sodium_ion_position(i, sim.time))
            .collect();
        assert!(
            before_water
                .iter()
                .zip(&after_water)
                .any(|(b, a)| (*a - *b).length() > 1e-3),
            "water does not drift"
        );
        assert!(
            before_ions
                .iter()
                .zip(&after_ions)
                .any(|(b, a)| (*a - *b).length() > 1e-3),
            "Na+ does not drift"
        );
        for pos in after_water.iter().chain(after_ions.iter()) {
            assert!(in_bottle(*pos), "drifted molecule left the bottle: {pos:?}");
        }
    }

    #[test]
    fn cart_has_contact_shadow_and_translucent_glass_bottle() {
        let sim = CartSim::new();
        let scene = sim.output().scene;
        assert_eq!(scene.shadows.len(), 1);
        let shadow = scene.shadows[0];
        assert_eq!(shadow.center, Vec3::new(0.0, 0.0, 0.0));
        assert!((shadow.radius_x - (CART_FRAME_HALF_WIDTH + 0.4)).abs() < 1e-4);
        assert_eq!(shadow.alpha, SHADOW_ALPHA);
        let body = scene
            .unlit_polygons
            .iter()
            .find(|poly| poly.color == COLOR_GLASS_BODY)
            .expect("translucent glass body silhouette");
        assert!(body.corners.len() >= 12);
        assert!(body.corners.iter().all(|corner| corner.y == 0.0));
        assert!(
            scene
                .unlit_polygons
                .iter()
                .any(|poly| poly.color == COLOR_GLASS_NECK && poly.corners.len() == 4)
        );
    }
}
