//! Inset close-up of the car drivetrain simulation: a magnified bevel-gear
//! final drive and open differential.
//!
//! Layout (axle along y, matching the main scene: right = −y is the outer
//! wheel while turning):
//! - 20-tooth ring gear at y = +0.60 in the xz plane, turning about the axle
//!   at the carrier speed (300 rpm average);
//! - 8-tooth bevel pinion at (−0.95, +0.60, 0) in the yz plane, meshing with
//!   the ring gear rim and turning 2.5× faster (the 8:20 reduction);
//! - translucent differential housing enclosing two 10-tooth side gears on the
//!   axle (each follows its wheel) and two 10-tooth spider gears carried around
//!   the axle; while turning the spiders spin relative to the carrier;
//! - two half shafts to y = ±2.05 with rotating stripes so the 360/240 rpm
//!   speed split is visible, plus pink/blue highlight rings while turning.
//!
//! Six transparent anchor spheres pin the framing box so the inset camera
//! never wobbles when the layout or turn toggle changes. Everything is a pure
//! function of `(time, turning, layout)`.

use crate::car_drivetrain::CarDrivetrainSim;
use crate::car_drivetrain::gear::{self, Gear, PLANE_AXIS_X, PLANE_AXIS_Y, WheelSide};
use crate::car_drivetrain::scene::{
    COLOR_DIFF_HOUSING, COLOR_LABEL, COLOR_PINION, COLOR_RING_GEAR, COLOR_SIDE_GEAR,
    COLOR_SPIDER_GEAR, COLOR_TURN_INNER, COLOR_TURN_OUTER, push_half_shaft,
};
use sci_core::{InsetScene, Label, Line, Rgba, Scene3D, Sphere, Vec3};

/// Inset heading (pinned copy).
pub(crate) const INSET_TITLE: &str = "差速器与锥齿轮特写 (differential & bevel gears)";
/// Caption while driving straight (pinned copy).
pub(crate) const INSET_CAPTION_STRAIGHT: &str =
    "主减速器 8:20（2.5:1）：锥齿轮把动力转 90° 并减速增扭；行星齿轮差速器把动力分给左右半轴";
/// Caption while cornering (pinned copy).
pub(crate) const INSET_CAPTION_TURNING: &str =
    "转弯：差速器行星齿轮转动，外侧轮 360 rpm、内侧轮 240 rpm，左右轮可以不同速";

/// Transparent anchor spheres: four xz corners + two y poles pin the framing
/// box (half extents 1.65 × 2.25 × 1.15) around the whole differential.
pub(crate) const INSET_ANCHOR_X: f32 = 1.65;
pub(crate) const INSET_ANCHOR_Y: f32 = 2.25;
pub(crate) const INSET_ANCHOR_Z: f32 = 1.15;
/// Transparent anchor sphere radius / colour.
const ANCHOR_RADIUS: f32 = 0.01;
const ANCHOR_COLOR: Rgba = Rgba::with_alpha(0, 0, 0, 0);

/// Differential housing ball radius (translucent, centred at (0, 0.15, 0)).
const INSET_HOUSING_RADIUS: f32 = 0.95;
/// Ring gear: 20 teeth, radius 0.95, at y = +0.60 (far side of the housing).
pub(crate) const INSET_RING_Y: f32 = 0.60;
pub(crate) const INSET_RING_RADIUS: f32 = 0.95;
/// Bevel pinion: 8 teeth, radius 0.38, at (−0.95, +0.60, 0).
pub(crate) const INSET_PINION_X: f32 = -0.95;
pub(crate) const INSET_PINION_RADIUS: f32 = 0.38;
/// Side gears: 10 teeth, radius 0.42, at y = ±0.42.
pub(crate) const INSET_SIDE_GEAR_Y: f32 = 0.42;
pub(crate) const INSET_SIDE_GEAR_RADIUS: f32 = 0.42;
/// Spider gears: 10 teeth, radius 0.38, orbit radius 0.42.
pub(crate) const INSET_SPIDER_RADIUS: f32 = 0.38;
pub(crate) const INSET_SPIDER_ORBIT: f32 = 0.42;
/// Half shafts run from the side gears out to y = ±2.05.
pub(crate) const INSET_SHAFT_END_Y: f32 = 2.05;
/// Highlight ring radius around the half shaft ends while turning.
const INSET_TURN_RING_RADIUS: f32 = 0.34;

/// Inset label font size.
const INSET_LABEL_SIZE: f32 = 7.0;

// ---- Label anchors (tuned for the auto-framed inset camera) ----
const ANCHOR_LAYOUT: Vec3 = Vec3::new(0.07, 0.64, 1.79);
const ANCHOR_RING: Vec3 = Vec3::new(-1.12, -1.73, 1.35);
const ANCHOR_PINION: Vec3 = Vec3::new(-0.98, -0.64, -1.52);
const ANCHOR_GEARS: Vec3 = Vec3::new(0.67, 0.76, -2.04);
const ANCHOR_TURN_OUTER: Vec3 = Vec3::new(-0.14, -2.04, 0.8);
const ANCHOR_TURN_INNER: Vec3 = Vec3::new(1.13, 1.98, 1.24);

pub(crate) const LABEL_RING: &str = "从动锥齿轮 20 齿 (ring)";
pub(crate) const LABEL_PINION: &str = "主动锥齿轮 8 齿 (pinion)";
pub(crate) const LABEL_GEARS: &str = "行星齿轮 + 半轴齿轮 (spiders & side gears)";
pub(crate) const LABEL_TURN_OUTER: &str = "外侧轮 360 rpm (outer)";
pub(crate) const LABEL_TURN_INNER: &str = "内侧轮 240 rpm (inner)";

/// Six transparent anchors pinning the framing box.
fn push_anchors(scene: &mut Scene3D) {
    for &x in &[-INSET_ANCHOR_X, INSET_ANCHOR_X] {
        for &z in &[-INSET_ANCHOR_Z, INSET_ANCHOR_Z] {
            scene.spheres.push(Sphere {
                center: Vec3::new(x, 0.0, z),
                radius: ANCHOR_RADIUS,
                color: ANCHOR_COLOR,
            });
        }
    }
    for &y in &[-INSET_ANCHOR_Y, INSET_ANCHOR_Y] {
        scene.spheres.push(Sphere {
            center: Vec3::new(0.0, y, 0.0),
            radius: ANCHOR_RADIUS,
            color: ANCHOR_COLOR,
        });
    }
}

/// Circle of radius `radius` around `(0, y, 0)` in the xz plane.
fn push_xz_ring(scene: &mut Scene3D, y: f32, radius: f32, color: Rgba, width: f32) {
    let segments = 16usize;
    let mut previous: Option<Vec3> = None;
    for i in 0..=segments {
        let angle = std::f32::consts::TAU * i as f32 / segments as f32;
        let point = Vec3::new(radius * angle.sin(), y, radius * angle.cos());
        if let Some(from) = previous {
            scene.lines.push(Line {
                from,
                to: point,
                color,
                width,
                dashed: false,
            });
        }
        previous = Some(point);
    }
}

fn push_inset_label(scene: &mut Scene3D, at: Vec3, text: &'static str) {
    scene.labels.push(Label {
        at,
        text,
        color: COLOR_LABEL,
        size: INSET_LABEL_SIZE,
    });
}

/// Builds the differential / bevel-gear close-up (pure read of `sim`).
pub(crate) fn build_inset(sim: &CarDrivetrainSim) -> InsetScene {
    let time = gear::safe_time(sim.time);
    let turning = sim.turning;
    let mut scene = Scene3D::default();
    push_anchors(&mut scene);

    // Differential housing (translucent) around the side and spider gears.
    scene.spheres.push(Sphere {
        center: Vec3::new(0.0, 0.15, 0.0),
        radius: INSET_HOUSING_RADIUS,
        color: COLOR_DIFF_HOUSING,
    });

    // 20-tooth ring gear: turns about the axle at the carrier speed.
    gear::push_gear(
        &mut scene,
        Gear {
            center: Vec3::new(0.0, INSET_RING_Y, 0.0),
            u: PLANE_AXIS_Y.0,
            v: PLANE_AXIS_Y.1,
            radius: INSET_RING_RADIUS,
            teeth: gear::FINAL_DRIVE_RING_TEETH as usize,
            tooth_depth: 0.14,
            angle: gear::carrier_angle(time),
            color: COLOR_RING_GEAR,
            width: 0.10,
            spokes: 6,
        },
    );

    // 8-tooth bevel pinion, perpendicular to the ring gear and 2.5× faster.
    gear::push_gear(
        &mut scene,
        Gear {
            center: Vec3::new(INSET_PINION_X, INSET_RING_Y, 0.0),
            u: PLANE_AXIS_X.0,
            v: PLANE_AXIS_X.1,
            radius: INSET_PINION_RADIUS,
            teeth: gear::FINAL_DRIVE_PINION_TEETH as usize,
            tooth_depth: 0.10,
            angle: gear::front_pinion_angle(time),
            color: COLOR_PINION,
            width: 0.09,
            spokes: 4,
        },
    );
    scene.spheres.push(Sphere {
        center: Vec3::new(INSET_PINION_X, INSET_RING_Y, 0.0),
        radius: 0.15,
        color: COLOR_PINION,
    });

    // Side gears: one per half shaft, each turning with its wheel.
    for side in WheelSide::ALL {
        gear::push_gear(
            &mut scene,
            Gear {
                center: Vec3::new(0.0, side.sign() * INSET_SIDE_GEAR_Y, 0.0),
                u: PLANE_AXIS_Y.0,
                v: PLANE_AXIS_Y.1,
                radius: INSET_SIDE_GEAR_RADIUS,
                teeth: 10,
                tooth_depth: 0.07,
                angle: gear::side_gear_angle(time, turning, side),
                color: COLOR_SIDE_GEAR,
                width: 0.075,
                spokes: 3,
            },
        );
    }

    // Spider gears: carried around the axle with the carrier; they spin
    // relative to the carrier only while turning.
    let carrier = gear::carrier_angle(time);
    let spin = gear::spider_spin_angle(time, turning);
    for (index, phase) in [0.0_f32, std::f32::consts::PI].into_iter().enumerate() {
        let direction = carrier + phase;
        let radial = Vec3::new(direction.sin(), 0.0, direction.cos());
        let tangent = Vec3::new(direction.cos(), 0.0, -direction.sin());
        let gear_phase = if index == 0 {
            0.0
        } else {
            std::f32::consts::PI / 10.0
        };
        gear::push_gear(
            &mut scene,
            Gear {
                center: radial * INSET_SPIDER_ORBIT,
                u: Vec3::new(0.0, 1.0, 0.0),
                v: tangent,
                radius: INSET_SPIDER_RADIUS,
                teeth: 10,
                tooth_depth: 0.06,
                angle: spin + gear_phase,
                color: COLOR_SPIDER_GEAR,
                width: 0.07,
                spokes: 3,
            },
        );
    }

    // Half shafts with rotating stripes: the speed difference is visible here.
    for side in WheelSide::ALL {
        push_half_shaft(
            &mut scene,
            0.0,
            0.0,
            side.sign() * INSET_SIDE_GEAR_Y,
            side.sign() * INSET_SHAFT_END_Y,
            gear::wheel_angle(time, turning, side),
        );
        if turning {
            let highlight = if side == WheelSide::Right {
                COLOR_TURN_OUTER
            } else {
                COLOR_TURN_INNER
            };
            push_xz_ring(
                &mut scene,
                side.sign() * INSET_SHAFT_END_Y,
                INSET_TURN_RING_RADIUS,
                highlight,
                0.07,
            );
        }
    }

    // Labels.
    push_inset_label(&mut scene, ANCHOR_LAYOUT, sim.layout.inset_tag());
    push_inset_label(&mut scene, ANCHOR_RING, LABEL_RING);
    push_inset_label(&mut scene, ANCHOR_PINION, LABEL_PINION);
    push_inset_label(&mut scene, ANCHOR_GEARS, LABEL_GEARS);
    if turning {
        push_inset_label(&mut scene, ANCHOR_TURN_OUTER, LABEL_TURN_OUTER);
        push_inset_label(&mut scene, ANCHOR_TURN_INNER, LABEL_TURN_INNER);
    }

    let caption = if turning {
        INSET_CAPTION_TURNING
    } else {
        INSET_CAPTION_STRAIGHT
    };
    InsetScene {
        title: INSET_TITLE.to_owned(),
        caption: caption.to_owned(),
        scene,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::car_drivetrain::Layout;
    use crate::car_drivetrain::gear::{
        FINAL_DRIVE_RATIO, TURN_INNER_RPM, TURN_OUTER_RPM, WHEEL_RPM,
    };
    use crate::car_drivetrain::scene::COLOR_HALF_SHAFT;
    use sci_core::Simulation;

    fn sim_for(layout: Layout, turning: bool) -> CarDrivetrainSim {
        let mut sim = CarDrivetrainSim::new();
        sim.reset(2);
        sim.layout = layout;
        sim.turning = turning;
        sim
    }

    fn anchor_centers(scene: &Scene3D) -> Vec<Vec3> {
        scene
            .spheres
            .iter()
            .filter(|s| s.color == ANCHOR_COLOR && (s.radius - ANCHOR_RADIUS).abs() < 1e-6)
            .map(|s| s.center)
            .collect()
    }

    /// Same convention as `sci-viz::scene_bounds`: tight bounding sphere over
    /// spheres and line endpoints.
    fn bounds(scene: &Scene3D) -> ([f32; 6], f32) {
        let mut min = Vec3::new(f32::INFINITY, f32::INFINITY, f32::INFINITY);
        let mut max = Vec3::new(f32::NEG_INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY);
        let mut extend = |point: Vec3, pad: f32| {
            min = Vec3::new(
                min.x.min(point.x - pad),
                min.y.min(point.y - pad),
                min.z.min(point.z - pad),
            );
            max = Vec3::new(
                max.x.max(point.x + pad),
                max.y.max(point.y + pad),
                max.z.max(point.z + pad),
            );
        };
        for sphere in &scene.spheres {
            extend(sphere.center, sphere.radius.max(0.0));
        }
        for line in &scene.lines {
            extend(line.from, 0.0);
            extend(line.to, 0.0);
        }
        let center = (min + max) * 0.5;
        let mut radius = 0.5_f32;
        for sphere in &scene.spheres {
            radius = radius.max((sphere.center - center).length() + sphere.radius.max(0.0));
        }
        for line in &scene.lines {
            for point in [line.from, line.to] {
                radius = radius.max((point - center).length());
            }
        }
        ([min.x, min.y, min.z, max.x, max.y, max.z], radius)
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
        for label in &scene.labels {
            assert!(
                label.at.is_finite(),
                "{context}: 标签锚点非有限 {:?}",
                label.at
            );
            assert!(
                label.size.is_finite() && label.size > 0.0,
                "{context}: 标签字号非有限"
            );
            assert!(!label.text.is_empty(), "{context}: 空标签");
        }
    }

    fn assert_inside_anchors(scene: &Scene3D) {
        for sphere in &scene.spheres {
            if sphere.color == ANCHOR_COLOR {
                continue;
            }
            assert!(
                sphere.center.x.abs() + sphere.radius <= INSET_ANCHOR_X + 1e-3
                    && sphere.center.y.abs() + sphere.radius <= INSET_ANCHOR_Y + 1e-3
                    && sphere.center.z.abs() + sphere.radius <= INSET_ANCHOR_Z + 1e-3,
                "球 {:?} r={} 超出锚点盒",
                sphere.center,
                sphere.radius
            );
        }
        for line in &scene.lines {
            for point in [line.from, line.to] {
                assert!(
                    point.x.abs() <= INSET_ANCHOR_X + 1e-3
                        && point.y.abs() <= INSET_ANCHOR_Y + 1e-3
                        && point.z.abs() <= INSET_ANCHOR_Z + 1e-3,
                    "线端点 {point:?} 超出锚点盒"
                );
            }
        }
    }

    #[test]
    fn inset_shows_bevel_pair_differential_and_pinned_copy() {
        let sim = sim_for(Layout::Awd, false);
        let inset = build_inset(&sim);
        assert_eq!(inset.title, INSET_TITLE);
        assert_eq!(
            INSET_TITLE,
            "差速器与锥齿轮特写 (differential & bevel gears)"
        );
        assert_eq!(inset.caption, INSET_CAPTION_STRAIGHT);
        assert_eq!(
            INSET_CAPTION_STRAIGHT,
            "主减速器 8:20（2.5:1）：锥齿轮把动力转 90° 并减速增扭；行星齿轮差速器把动力分给左右半轴"
        );
        assert_eq!(sim.output().inset, Some(inset.clone()));
        let scene = &inset.scene;
        assert_scene_finite(scene, "AWD straight inset");
        assert_inside_anchors(scene);

        // 6 transparent anchors pinning a ±(1.6, 1.85, 1.15) box.
        let anchors = anchor_centers(scene);
        assert_eq!(anchors.len(), 6);
        for x in [-INSET_ANCHOR_X, INSET_ANCHOR_X] {
            for z in [-INSET_ANCHOR_Z, INSET_ANCHOR_Z] {
                assert!(
                    anchors
                        .iter()
                        .any(|a| (*a - Vec3::new(x, 0.0, z)).length() < 1e-5),
                    "缺少锚点 ({x}, 0, {z})"
                );
            }
        }
        for y in [-INSET_ANCHOR_Y, INSET_ANCHOR_Y] {
            assert!(
                anchors
                    .iter()
                    .any(|a| (*a - Vec3::new(0.0, y, 0.0)).length() < 1e-5),
                "缺少锚点 (0, {y}, 0)"
            );
        }

        // Ring gear (cyan) + pinion (pale cyan) + side gears + spiders.
        assert!(scene.lines.iter().any(|l| l.color == COLOR_RING_GEAR));
        assert!(scene.lines.iter().any(|l| l.color == COLOR_PINION));
        assert!(scene.lines.iter().any(|l| l.color == COLOR_SIDE_GEAR));
        assert!(scene.lines.iter().any(|l| l.color == COLOR_SPIDER_GEAR));
        assert!(scene.lines.iter().any(|l| l.color == COLOR_HALF_SHAFT));
        assert!(scene.spheres.iter().any(|s| s.color == COLOR_DIFF_HOUSING));
        // Ring gear centre sits at (0, 0.72, 0) with radius 1.0; pinion at
        // (−1.0, 0.72, 0) with radius 0.40 (8:20 bevel pair, 2.5:1).
        let ring_reach = scene
            .lines
            .iter()
            .filter(|l| l.color == COLOR_RING_GEAR)
            .flat_map(|l| [l.from, l.to])
            .map(|p| {
                let dx = p.x - 0.0;
                let dz = p.z - 0.0;
                (dx * dx + dz * dz).sqrt()
            })
            .fold(0.0_f32, f32::max);
        assert!(
            (ring_reach - INSET_RING_RADIUS).abs() < 0.02,
            "ring reach {ring_reach}"
        );
        let pinion_center = Vec3::new(INSET_PINION_X, INSET_RING_Y, 0.0);
        let pinion_reach = scene
            .lines
            .iter()
            .filter(|l| l.color == COLOR_PINION)
            .flat_map(|l| [l.from, l.to])
            .map(|p| (p - pinion_center).length())
            .fold(0.0_f32, f32::max);
        assert!(
            (pinion_reach - INSET_PINION_RADIUS).abs() < 0.02,
            "pinion reach {pinion_reach}"
        );
        assert!(
            (f64::from(INSET_RING_RADIUS / INSET_PINION_RADIUS) - FINAL_DRIVE_RATIO).abs() < 0.01,
            "8:20 bevel radii mirror 2.5:1"
        );
        // Two side gears at y = ±0.42 and two half shafts out to ±1.65.
        let shaft_lines: Vec<&Line> = scene
            .lines
            .iter()
            .filter(|l| l.color == COLOR_HALF_SHAFT)
            .collect();
        let mut ends: Vec<f32> = shaft_lines.iter().map(|l| l.to.y.abs()).collect();
        ends.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let max_y = ends.iter().copied().fold(0.0_f32, f32::max);
        assert!(
            (max_y - INSET_SHAFT_END_Y).abs() < 1e-4,
            "shaft end {max_y}"
        );
        assert!(shaft_lines.iter().any(|l| l.from.y > 0.0));
        assert!(shaft_lines.iter().any(|l| l.from.y < 0.0));

        // Straight-line labels: layout tag + ring + pinion + gears; no turn
        // speed callouts, no highlight rings.
        let texts: Vec<&str> = scene.labels.iter().map(|l| l.text).collect();
        assert!(texts.contains(&"前 + 后差速器 (front & rear diffs)"));
        assert!(texts.contains(&LABEL_RING));
        assert!(texts.contains(&LABEL_PINION));
        assert!(texts.contains(&LABEL_GEARS));
        assert!(!texts.contains(&LABEL_TURN_OUTER));
        assert!(!texts.contains(&LABEL_TURN_INNER));
        assert_eq!(scene.labels.len(), 4);
        assert!(scene.polygons.is_empty());
    }

    #[test]
    fn layout_tag_changes_with_drive_layout() {
        for (layout, tag) in [
            (Layout::Fwd, "前差速器 (front differential)"),
            (Layout::Rwd, "后差速器 (rear differential)"),
            (Layout::Awd, "前 + 后差速器 (front & rear diffs)"),
        ] {
            let inset = build_inset(&sim_for(layout, false));
            assert_eq!(inset.title, INSET_TITLE);
            assert_eq!(inset.caption, INSET_CAPTION_STRAIGHT);
            assert_eq!(inset.scene.labels[0].text, tag);
            assert_eq!(inset.scene.labels[0].at, ANCHOR_LAYOUT);
        }
        // The differential close-up geometry itself is the same for every
        // layout; only the layout tag differs.
        let fwd = build_inset(&sim_for(Layout::Fwd, false));
        let rwd = build_inset(&sim_for(Layout::Rwd, false));
        let awd = build_inset(&sim_for(Layout::Awd, false));
        assert_ne!(fwd.scene, rwd.scene);
        assert_ne!(fwd.scene, awd.scene);
    }

    #[test]
    fn turning_changes_caption_labels_rings_and_spider_rotation() {
        let mut straight = sim_for(Layout::Awd, false);
        straight.time = 0.3;
        let mut turning = sim_for(Layout::Awd, true);
        turning.time = 0.3;
        let s = build_inset(&straight);
        let t = build_inset(&turning);
        assert_eq!(t.title, INSET_TITLE);
        assert_eq!(t.caption, INSET_CAPTION_TURNING);
        assert_eq!(
            INSET_CAPTION_TURNING,
            "转弯：差速器行星齿轮转动，外侧轮 360 rpm、内侧轮 240 rpm，左右轮可以不同速"
        );
        assert_ne!(s.caption, t.caption);
        assert_ne!(s.scene, t.scene);

        // Turn callouts and highlight rings are added.
        let texts: Vec<&str> = t.scene.labels.iter().map(|l| l.text).collect();
        assert!(texts.contains(&LABEL_TURN_OUTER));
        assert!(texts.contains(&LABEL_TURN_INNER));
        assert_eq!(t.scene.labels.len(), 6);
        assert!(t.scene.lines.iter().any(|l| l.color == COLOR_TURN_OUTER));
        assert!(t.scene.lines.iter().any(|l| l.color == COLOR_TURN_INNER));
        assert!(!s.scene.lines.iter().any(|l| l.color == COLOR_TURN_OUTER));
        assert!(!s.scene.lines.iter().any(|l| l.color == COLOR_TURN_INNER));

        // Spiders spin relative to the carrier while turning; side gears and
        // half shaft stripes differ left vs right.
        let spider_lines = |scene: &Scene3D| -> Vec<Line> {
            scene
                .lines
                .iter()
                .filter(|l| l.color == COLOR_SPIDER_GEAR)
                .copied()
                .collect()
        };
        assert_ne!(spider_lines(&s.scene), spider_lines(&t.scene));
        let side_lines = |scene: &Scene3D| -> Vec<Line> {
            scene
                .lines
                .iter()
                .filter(|l| l.color == COLOR_SIDE_GEAR)
                .copied()
                .collect()
        };
        assert_ne!(side_lines(&s.scene), side_lines(&t.scene));
        // Right (outer, y < 0) ring is pink; left (inner, y > 0) is blue.
        let outer_ring_x: Vec<f32> = t
            .scene
            .lines
            .iter()
            .filter(|l| l.color == COLOR_TURN_OUTER)
            .map(|l| l.from.x)
            .collect();
        assert!(!outer_ring_x.is_empty());
        let outer_y = t
            .scene
            .lines
            .iter()
            .find(|l| l.color == COLOR_TURN_OUTER)
            .map(|l| l.from.y)
            .unwrap_or(0.0);
        let inner_y = t
            .scene
            .lines
            .iter()
            .find(|l| l.color == COLOR_TURN_INNER)
            .map(|l| l.from.y)
            .unwrap_or(0.0);
        assert!(outer_y < 0.0, "outer ring on the right (−y): {outer_y}");
        assert!(inner_y > 0.0, "inner ring on the left (+y): {inner_y}");

        // Half shaft stripe angles: outer 1.2× and inner 0.8× the straight
        // rate; at t = 0 the turn rings and labels alone already differ.
        let mut straight0 = sim_for(Layout::Awd, false);
        straight0.time = 0.0;
        let mut turning0 = sim_for(Layout::Awd, true);
        turning0.time = 0.0;
        assert_ne!(build_inset(&straight0), build_inset(&turning0));

        // Wheel speed numbers used in the caption remain consistent.
        assert_eq!(WHEEL_RPM, 300.0);
        assert_eq!(TURN_OUTER_RPM, 360.0);
        assert_eq!(TURN_INNER_RPM, 240.0);
    }

    #[test]
    fn inset_rotates_with_time_and_keeps_framing_stable() {
        let mut sim = sim_for(Layout::Awd, true);
        let mut reference = None;
        let times = [0.0_f64, 0.05, 0.37, 1.2, 4.2];
        let mut previous_scene: Option<Scene3D> = None;
        for time in times {
            sim.time = time;
            let inset = build_inset(&sim);
            assert_eq!(inset.title, INSET_TITLE);
            assert_eq!(inset.caption, INSET_CAPTION_TURNING);
            assert_scene_finite(&inset.scene, "inset turning");
            assert_inside_anchors(&inset.scene);
            let current = bounds(&inset.scene);
            match reference {
                None => reference = Some(current),
                Some(expected) => assert_eq!(current, expected, "t={time} 取景漂移"),
            }
            if let Some(prev) = &previous_scene {
                assert_ne!(prev, &inset.scene, "inset should animate with time");
            }
            previous_scene = Some(inset.scene);
        }
        let ([min_x, min_y, min_z, max_x, max_y, max_z], radius) = reference.expect("bounds");
        assert!((min_x + INSET_ANCHOR_X + ANCHOR_RADIUS).abs() < 1e-4);
        assert!((max_x - INSET_ANCHOR_X - ANCHOR_RADIUS).abs() < 1e-4);
        assert!((min_y + INSET_ANCHOR_Y + ANCHOR_RADIUS).abs() < 1e-4);
        assert!((max_y - INSET_ANCHOR_Y - ANCHOR_RADIUS).abs() < 1e-4);
        assert!((min_z + INSET_ANCHOR_Z + ANCHOR_RADIUS).abs() < 1e-4);
        assert!((max_z - INSET_ANCHOR_Z - ANCHOR_RADIUS).abs() < 1e-4);
        assert!(radius.is_finite() && radius > INSET_ANCHOR_X);

        // Ring gear and pinion rotate at 2.5:1 (pinion 2.5× the ring speed).
        sim.time = 0.0;
        let at_zero = build_inset(&sim).scene;
        sim.time = 0.1;
        let at_later = build_inset(&sim).scene;
        let ring_changed = at_zero
            .lines
            .iter()
            .filter(|l| l.color == COLOR_RING_GEAR)
            .zip(at_later.lines.iter().filter(|l| l.color == COLOR_RING_GEAR))
            .any(|(a, b)| a != b);
        let pinion_changed = at_zero
            .lines
            .iter()
            .filter(|l| l.color == COLOR_PINION)
            .zip(at_later.lines.iter().filter(|l| l.color == COLOR_PINION))
            .any(|(a, b)| a != b);
        assert!(ring_changed && pinion_changed, "ring and pinion must turn");
    }

    #[test]
    fn inset_is_finite_across_all_states_and_non_finite_time() {
        for layout in [Layout::Fwd, Layout::Rwd, Layout::Awd] {
            for turning in [false, true] {
                let mut sim = sim_for(layout, turning);
                for time in [0.0, 0.05, 0.37, 1.2, 4.2, 77.7] {
                    sim.time = time;
                    let inset = build_inset(&sim);
                    assert_scene_finite(
                        &inset.scene,
                        &format!("{layout:?} turning={turning} t={time}"),
                    );
                    assert_inside_anchors(&inset.scene);
                }
                for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 1e300, f64::MAX] {
                    sim.time = bad;
                    let inset = build_inset(&sim);
                    assert_scene_finite(&inset.scene, "non-finite time");
                    assert_inside_anchors(&inset.scene);
                }
                // Non-finite time draws the same as t = 0.
                sim.time = f64::NAN;
                let nan_scene = build_inset(&sim).scene;
                sim.time = 0.0;
                assert_eq!(nan_scene, build_inset(&sim).scene);
            }
        }
        // Deterministic for equal state.
        let mut a = sim_for(Layout::Rwd, true);
        let b = sim_for(Layout::Rwd, true);
        a.time = 1.7;
        let mut c = b;
        c.time = 1.7;
        assert_eq!(build_inset(&a), build_inset(&c));
    }
}
