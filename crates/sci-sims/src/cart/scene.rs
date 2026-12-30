//! Non-molecular scene of the CO₂ cart: ground, scrolling metre ruler,
//! finish barrier, cart frame + three wheels, lying glass bottle and the acid
//! liquid column. Molecular contents, the CO₂ jet and the legend cards are
//! added by the molecular layer.
//!
//! World convention: x is horizontal (right positive), z is up, y is depth;
//! 1 world unit = 1 metre, so the ruler maps straight onto world x. The cart
//! stays centered at x = 0 while the ground/ruler/barrier scroll left by
//! `distance`.

use sci_core::{Label, Line, Polygon, Rgba, Scene3D, Vec3};

use super::{BOTTLE_CENTER_Z, CartSim, FINISH_DISTANCE};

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
const COLOR_LIQUID: Rgba = Rgba::with_alpha(250, 240, 200, 130);
const COLOR_LIQUID_SURFACE: Rgba = Rgba::rgb(148, 197, 231);

const GROUND_WIDTH: f32 = 0.12;
const RULER_TICK_WIDTH: f32 = 0.12;
const RULER_LABEL_SIZE: f32 = 10.0;
const RULER_MAJOR_LABEL_SIZE: f32 = 11.0;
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
    if sim.acid_present {
        add_liquid(scene);
    }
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
        scene.labels.push(Label {
            at: Vec3::new(x, 0.0, -2.0),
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
    use super::*;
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
}
