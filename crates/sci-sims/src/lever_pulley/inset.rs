//! Mode-dependent close-up inset of the lever & pulley simulation.
//!
//! Lever mode shows a 1.2× scaled copy of the current lever state around the
//! origin: beam, fulcrum, both weight groups, dashed arm lines with tick marks
//! and `L₁ = 3` / `L₂ = {d}` labels, plus `F₁` / `F₂` force arrows. Pulley mode
//! shows the movable pulley close-up: fixed anchor, wheel, load, free end with
//! upward arrow, `F = G / 2` and the 1 grid : 2 grids hand-travel note.
//! Transparent anchor spheres pin the framing box so the camera never wobbles
//! as the sliders or the lift animation change the geometry.

use crate::lever_pulley::scene::{
    ARC_SEGMENTS, AXLE_RADIUS, COLOR_ARM_DASH, COLOR_AXLE, COLOR_BEAM_PULLEY, COLOR_FORCE,
    COLOR_FORCE_LABEL, COLOR_HAND, COLOR_LABEL, COLOR_LOAD, COLOR_ROPE, COLOR_STRING, COLOR_WHEEL,
    HAND_RADIUS, HANG_DROP, INSET_LEVER_ANCHOR, INSET_PULLEY_ANCHOR, LOAD_RADIUS, ROPE_WIDTH,
    ROPE_Y, WEIGHT_RADIUS, WHEEL_RADIUS, arc_points, beam_point, push_anchors, push_arrow,
    push_beam, push_fulcrum, push_rope, push_ticks, push_weights, push_wheel,
};
use crate::lever_pulley::{LEFT_ARM, LEFT_WEIGHTS, LeverPulleySim, Mode, right_arm_label};
use sci_core::{InsetScene, Label, Line, Scene3D, Sphere, Vec3};

/// Inset heading in lever mode.
pub(crate) const INSET_TITLE_LEVER: &str = "杠杆平衡特写 (lever balance close-up)";
/// Inset caption in lever mode.
pub(crate) const INSET_CAPTION_LEVER: &str = "动力 × 动力臂 = 阻力 × 阻力臂（F₁·L₁ = F₂·L₂）";
/// Inset heading in pulley mode.
pub(crate) const INSET_TITLE_PULLEY: &str = "动滑轮特写 (movable pulley close-up)";
/// Inset caption in pulley mode.
pub(crate) const INSET_CAPTION_PULLEY: &str =
    "动滑轮：F = G/2，绳端移动距离 = 2 × 重物上升距离（省力不省功）";

const INSET_LEVER_SCALE: f32 = 1.2;
const INSET_LEVER_PIVOT_Z: f32 = 1.8;
const INSET_LABEL_SIZE: f32 = 11.0;
const INSET_ARROW_WIDTH: f32 = 0.14;
const INSET_BEAM_WIDTH: f32 = 0.5;

// Pulley inset layout (movable pulley close-up around the origin).
const PULLEY_WHEEL_X: f32 = 0.0;
const PULLEY_WHEEL_Z0: f32 = -1.5;
const PULLEY_ANCHOR: Vec3 = Vec3::new(-1.8, 0.0, 2.4);
const PULLEY_CEILING_Z: f32 = 2.6;
const PULLEY_FREE_X: f32 = 1.8;
const PULLEY_FREE_Z0: f32 = 0.0;
const PULLEY_LOAD_DROP: f32 = 2.5;
const PULLEY_ARROW_X: f32 = 3.0;
const PULLEY_NOTE_Z: f32 = -5.5;

/// Builds the inset scene for the current mode (pure function of the state).
pub(crate) fn build_inset(sim: &LeverPulleySim) -> InsetScene {
    match sim.mode {
        Mode::Lever => build_lever_inset(sim),
        Mode::Pulley => build_pulley_inset(sim),
    }
}

fn build_lever_inset(sim: &LeverPulleySim) -> InsetScene {
    let mut scene = Scene3D::default();
    let [half_x, half_y, half_z] = INSET_LEVER_ANCHOR;
    push_anchors(&mut scene, half_x, half_y, half_z);

    let theta = sim.tilt();
    let scale = INSET_LEVER_SCALE;
    let pivot = Vec3::new(0.0, 0.0, INSET_LEVER_PIVOT_Z);
    let arm_left = LEFT_ARM as f32;
    let arm_right = sim.right_arm() as f32;

    push_fulcrum(&mut scene, pivot, scale);
    push_beam(&mut scene, pivot, theta, scale, INSET_BEAM_WIDTH * scale);
    push_ticks(&mut scene, pivot, theta, scale, 0.10 * scale);
    push_weights(
        &mut scene,
        pivot,
        theta,
        scale,
        -1.0,
        LEFT_WEIGHTS,
        arm_left,
    );
    push_weights(
        &mut scene,
        pivot,
        theta,
        scale,
        1.0,
        sim.right_weights(),
        arm_right,
    );

    // Dashed arm lines above the beam with L₁ / L₂ labels.
    let (sin_t, cos_t) = theta.sin_cos();
    let perp = Vec3::new(-sin_t as f32, 0.0, cos_t as f32);
    let arm_offset = 0.55 * scale;
    let right_label = right_arm_label(sim.right_arm());
    for (side, arm, text) in [
        (-1.0_f32, arm_left, "L₁ = 3"),
        (1.0_f32, arm_right, right_label),
    ] {
        let start = pivot + perp * arm_offset;
        let end = beam_point(pivot, side * arm, theta, scale) + perp * arm_offset;
        scene.lines.push(Line {
            from: start,
            to: end,
            color: COLOR_ARM_DASH,
            width: 0.10 * scale,
            dashed: true,
        });
        let mid = (start + end) * 0.5 + perp * arm_offset;
        scene.labels.push(Label {
            at: mid,
            text,
            color: COLOR_ARM_DASH,
            size: INSET_LABEL_SIZE,
        });
    }

    // Downward force arrows below each weight group with F₁ / F₂ labels.
    for (side, arm, text) in [(-1.0_f32, arm_left, "F₁"), (1.0_f32, arm_right, "F₂")] {
        let attach = beam_point(pivot, side * arm, theta, scale);
        let group_bottom = attach.z - (HANG_DROP + WEIGHT_RADIUS) * scale;
        let start = Vec3::new(attach.x, 0.0, group_bottom - 0.25 * scale);
        let end = Vec3::new(attach.x, 0.0, start.z - 1.1 * scale);
        push_arrow(
            &mut scene,
            start,
            end,
            COLOR_FORCE,
            INSET_ARROW_WIDTH * scale,
        );
        let label_x = attach.x + side * scale;
        scene.labels.push(Label {
            at: Vec3::new(label_x, 0.0, (start.z + end.z) * 0.5),
            text,
            color: COLOR_FORCE_LABEL,
            size: INSET_LABEL_SIZE,
        });
    }

    InsetScene {
        title: INSET_TITLE_LEVER.to_owned(),
        caption: INSET_CAPTION_LEVER.to_owned(),
        scene,
    }
}

fn build_pulley_inset(sim: &LeverPulleySim) -> InsetScene {
    let mut scene = Scene3D::default();
    let [half_x, half_y, half_z] = INSET_PULLEY_ANCHOR;
    push_anchors(&mut scene, half_x, half_y, half_z);

    let rise = sim.rise_f32();
    let wheel_center = Vec3::new(PULLEY_WHEEL_X, 0.0, PULLEY_WHEEL_Z0 + rise);
    let load_center = Vec3::new(PULLEY_WHEEL_X, 0.0, wheel_center.z - PULLEY_LOAD_DROP);
    let free_end = Vec3::new(PULLEY_FREE_X, 0.0, PULLEY_FREE_Z0 + 2.0 * rise);

    // Short ceiling bar and fixed anchor knob.
    scene.lines.push(Line {
        from: Vec3::new(-3.4, 0.0, PULLEY_CEILING_Z),
        to: Vec3::new(-1.6, 0.0, PULLEY_CEILING_Z),
        color: COLOR_BEAM_PULLEY,
        width: 0.3,
        dashed: false,
    });
    scene.spheres.push(Sphere {
        center: PULLEY_ANCHOR,
        radius: AXLE_RADIUS,
        color: COLOR_AXLE,
    });

    // Movable wheel and hanger to the load.
    push_wheel(
        &mut scene,
        wheel_center,
        WHEEL_RADIUS,
        COLOR_WHEEL,
        COLOR_AXLE,
    );
    scene.lines.push(Line {
        from: Vec3::new(wheel_center.x, 0.0, wheel_center.z - WHEEL_RADIUS),
        to: Vec3::new(load_center.x, 0.0, load_center.z + LOAD_RADIUS),
        color: COLOR_STRING,
        width: 0.14,
        dashed: false,
    });
    scene.spheres.push(Sphere {
        center: load_center,
        radius: LOAD_RADIUS,
        color: COLOR_LOAD,
    });

    // Rope: anchor -> left tangent -> under the wheel -> free end.
    let mut rope = Vec::with_capacity(ARC_SEGMENTS + 3);
    rope.push(Vec3::new(PULLEY_ANCHOR.x, ROPE_Y, PULLEY_ANCHOR.z));
    rope.extend(arc_points(
        wheel_center,
        WHEEL_RADIUS,
        std::f64::consts::PI,
        std::f64::consts::TAU,
        ARC_SEGMENTS,
        ROPE_Y,
    ));
    rope.push(Vec3::new(free_end.x, 0.0, free_end.z));
    push_rope(&mut scene, &rope, COLOR_ROPE, ROPE_WIDTH);

    // Hand at the free end and the upward pulling arrow.
    scene.spheres.push(Sphere {
        center: free_end,
        radius: HAND_RADIUS,
        color: COLOR_HAND,
    });
    push_arrow(
        &mut scene,
        Vec3::new(PULLEY_ARROW_X, 0.0, free_end.z - 0.1),
        Vec3::new(PULLEY_ARROW_X, 0.0, free_end.z + 1.2),
        COLOR_FORCE,
        INSET_ARROW_WIDTH,
    );

    scene.labels.push(Label {
        at: Vec3::new(PULLEY_ARROW_X, 0.0, free_end.z + 1.7),
        text: "F = G / 2",
        color: COLOR_FORCE_LABEL,
        size: INSET_LABEL_SIZE,
    });
    scene.labels.push(Label {
        at: Vec3::new(0.0, 0.0, PULLEY_NOTE_Z),
        text: "重物上升 1 格 → 绳端移动 2 格",
        color: COLOR_LABEL,
        size: 10.5,
    });

    InsetScene {
        title: INSET_TITLE_PULLEY.to_owned(),
        caption: INSET_CAPTION_PULLEY.to_owned(),
        scene,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lever_pulley::scene::{COLOR_BEAM, COLOR_TICK, COLOR_WEIGHT};
    use sci_core::{Rgba, Simulation};

    fn lever_sim(w: usize, d: usize) -> LeverPulleySim {
        let mut sim = LeverPulleySim::new();
        sim.reset(3);
        sim.param_set_mut().set("lever_weight", w as f64).unwrap();
        sim.param_set_mut().set("lever_arm", d as f64).unwrap();
        sim
    }

    fn pulley_sim_at(rise: f64) -> LeverPulleySim {
        let mut sim = LeverPulleySim::new();
        sim.reset(3);
        sim.trigger_action("mode_pulley").unwrap();
        sim.rise = rise;
        sim
    }

    fn anchor_centers(scene: &Scene3D) -> Vec<Vec3> {
        scene
            .spheres
            .iter()
            .filter(|sphere| {
                sphere.color == Rgba::with_alpha(0, 0, 0, 0) && (sphere.radius - 0.01).abs() < 1e-6
            })
            .map(|sphere| sphere.center)
            .collect()
    }

    /// Same bounds rule as `sci-viz::camera::scene_bounds` (spheres + lines).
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

    fn polygon_center(polygon: &sci_core::Polygon) -> Vec3 {
        let count = polygon.corners.len() as f32;
        let mut sum = Vec3::ZERO;
        for corner in &polygon.corners {
            sum = sum + *corner;
        }
        sum * (1.0 / count)
    }

    fn assert_inside_box(scene: &Scene3D, half_x: f32, half_y: f32, half_z: f32) {
        let eps = 0.02;
        for sphere in &scene.spheres {
            assert!(
                sphere.center.x.abs() + sphere.radius <= half_x + eps
                    && sphere.center.y.abs() + sphere.radius <= half_y + eps
                    && sphere.center.z.abs() + sphere.radius <= half_z + eps,
                "sphere {:?} r={} outside anchor box",
                sphere.center,
                sphere.radius
            );
        }
        for line in &scene.lines {
            for point in [line.from, line.to] {
                assert!(
                    point.x.abs() <= half_x + eps
                        && point.y.abs() <= half_y + eps
                        && point.z.abs() <= half_z + eps,
                    "line endpoint {point:?} outside anchor box"
                );
            }
        }
        for polygon in &scene.polygons {
            for corner in &polygon.corners {
                assert!(
                    corner.x.abs() <= half_x + eps
                        && corner.y.abs() <= half_y + eps
                        && corner.z.abs() <= half_z + eps,
                    "polygon corner {corner:?} outside anchor box"
                );
            }
        }
        for label in &scene.labels {
            assert!(
                label.at.x.abs() <= half_x + eps
                    && label.at.y.abs() <= half_y + eps
                    && label.at.z.abs() <= half_z + eps,
                "label {:?} outside anchor box",
                label.at
            );
        }
    }

    fn assert_scene_finite(scene: &Scene3D, context: &str) {
        for sphere in &scene.spheres {
            assert!(
                sphere.center.is_finite(),
                "{context}: non-finite sphere center {:?}",
                sphere.center
            );
            assert!(
                sphere.radius.is_finite() && sphere.radius >= 0.0,
                "{context}: bad sphere radius {}",
                sphere.radius
            );
        }
        for line in &scene.lines {
            assert!(
                line.from.is_finite() && line.to.is_finite(),
                "{context}: non-finite line {:?} -> {:?}",
                line.from,
                line.to
            );
            assert!(
                line.width.is_finite() && line.width >= 0.0,
                "{context}: bad line width {}",
                line.width
            );
        }
        for polygon in &scene.polygons {
            assert!(polygon.corners.len() >= 3, "{context}: polygon < 3 corners");
            for corner in &polygon.corners {
                assert!(
                    corner.is_finite(),
                    "{context}: non-finite corner {corner:?}"
                );
            }
        }
        for label in &scene.labels {
            assert!(label.at.is_finite(), "{context}: non-finite label anchor");
            assert!(
                label.size.is_finite() && label.size > 0.0,
                "{context}: bad label size {}",
                label.size
            );
            assert!(!label.text.is_empty(), "{context}: empty label");
        }
    }

    #[test]
    fn lever_inset_matches_the_spec_with_title_caption_labels_and_current_state() {
        let sim = lever_sim(1, 6);
        let inset = build_inset(&sim);
        assert_eq!(inset.title, "杠杆平衡特写 (lever balance close-up)");
        assert_eq!(
            inset.caption,
            "动力 × 动力臂 = 阻力 × 阻力臂（F₁·L₁ = F₂·L₂）"
        );
        assert_eq!(sim.output().inset, Some(inset.clone()));

        let labels: Vec<&str> = inset.scene.labels.iter().map(|label| label.text).collect();
        assert_eq!(labels.len(), 4);
        for expected in ["L₁ = 3", "L₂ = 6", "F₁", "F₂"] {
            assert!(labels.contains(&expected), "missing {expected}");
        }

        // Anchors, 1.2× scaled weights, dashed arm lines and force arrows.
        assert_eq!(anchor_centers(&inset.scene).len(), 6);
        let weights: Vec<&Sphere> = inset
            .scene
            .spheres
            .iter()
            .filter(|sphere| sphere.color == COLOR_WEIGHT)
            .collect();
        assert_eq!(weights.len(), 3);
        for weight in &weights {
            assert!((weight.radius - WEIGHT_RADIUS * INSET_LEVER_SCALE).abs() < 1e-4);
        }
        assert_eq!(
            inset
                .scene
                .lines
                .iter()
                .filter(|line| line.dashed && line.color == COLOR_ARM_DASH)
                .count(),
            2
        );
        assert_eq!(
            inset
                .scene
                .lines
                .iter()
                .filter(|line| line.color == COLOR_FORCE)
                .count(),
            6,
            "2 arrows × (shaft + 2 head strokes)"
        );
        assert_eq!(
            inset
                .scene
                .lines
                .iter()
                .filter(|line| line.color == COLOR_TICK)
                .count(),
            12
        );
        assert_scene_finite(&inset.scene, "lever inset default");

        // Changing weight/arm updates L₂, the weight count and the tilt.
        let sim2 = lever_sim(2, 4);
        let inset2 = build_inset(&sim2);
        let labels2: Vec<&str> = inset2.scene.labels.iter().map(|label| label.text).collect();
        assert!(labels2.contains(&"L₂ = 4"));
        assert!(!labels2.contains(&"L₂ = 6"));
        assert_eq!(
            inset2
                .scene
                .spheres
                .iter()
                .filter(|sphere| sphere.color == COLOR_WEIGHT)
                .count(),
            4,
            "2 left + 2 right"
        );
        assert!((sim2.tilt() + 0.1).abs() < 1e-9);
        let beam = inset2
            .scene
            .lines
            .iter()
            .find(|line| line.color == COLOR_BEAM && !line.dashed)
            .copied()
            .expect("inset beam");
        assert!(beam.to.z < beam.from.z, "right side sinks in the close-up");
    }

    #[test]
    fn pulley_inset_matches_the_spec_and_moves_with_lift() {
        let sim = pulley_sim_at(0.0);
        let inset = build_inset(&sim);
        assert_eq!(inset.title, "动滑轮特写 (movable pulley close-up)");
        assert_eq!(
            inset.caption,
            "动滑轮：F = G/2，绳端移动距离 = 2 × 重物上升距离（省力不省功）"
        );
        assert_eq!(sim.output().inset, Some(inset.clone()));

        let labels: Vec<&str> = inset.scene.labels.iter().map(|label| label.text).collect();
        assert_eq!(labels.len(), 2);
        for expected in ["F = G / 2", "重物上升 1 格 → 绳端移动 2 格"] {
            assert!(labels.contains(&expected), "missing {expected}");
        }
        assert_eq!(anchor_centers(&inset.scene).len(), 6);

        let wheels: Vec<&sci_core::Polygon> = inset
            .scene
            .polygons
            .iter()
            .filter(|polygon| polygon.color == COLOR_WHEEL)
            .collect();
        assert_eq!(wheels.len(), 1);
        assert_eq!(wheels[0].corners.len(), 16);
        let wheel0 = polygon_center(wheels[0]);
        assert!((wheel0.z + 1.5).abs() < 1e-4, "wheel z {}", wheel0.z);

        let load0 = inset
            .scene
            .spheres
            .iter()
            .find(|sphere| sphere.color == COLOR_LOAD)
            .copied()
            .expect("inset load");
        assert!((load0.radius - LOAD_RADIUS).abs() < 1e-5);
        let hand0 = inset
            .scene
            .spheres
            .iter()
            .find(|sphere| sphere.color == COLOR_HAND)
            .copied()
            .expect("inset hand");
        assert!((hand0.radius - HAND_RADIUS).abs() < 1e-5);
        assert!(
            inset
                .scene
                .lines
                .iter()
                .filter(|line| line.color == COLOR_ROPE)
                .count()
                >= 12
        );
        assert_eq!(
            inset
                .scene
                .lines
                .iter()
                .filter(|line| line.color == COLOR_FORCE)
                .count(),
            3
        );
        // Upward arrow: shaft goes up.
        let arrow = inset
            .scene
            .lines
            .iter()
            .find(|line| line.color == COLOR_FORCE)
            .copied()
            .expect("force shaft");
        assert!(arrow.to.z > arrow.from.z, "arrow must point up");
        assert_scene_finite(&inset.scene, "pulley inset rise 0");

        // Rise 2: load and wheel rise 2, free end rises 4 (2×).
        let inset2 = build_inset(&pulley_sim_at(2.0));
        let wheel2 = polygon_center(
            inset2
                .scene
                .polygons
                .iter()
                .find(|polygon| polygon.color == COLOR_WHEEL)
                .expect("inset wheel 2"),
        );
        let load2 = inset2
            .scene
            .spheres
            .iter()
            .find(|sphere| sphere.color == COLOR_LOAD)
            .copied()
            .expect("inset load 2");
        let hand2 = inset2
            .scene
            .spheres
            .iter()
            .find(|sphere| sphere.color == COLOR_HAND)
            .copied()
            .expect("inset hand 2");
        assert!((wheel2.z - wheel0.z - 2.0).abs() < 1e-4);
        assert!((load2.center.z - load0.center.z - 2.0).abs() < 1e-4);
        assert!((hand2.center.z - hand0.center.z - 4.0).abs() < 1e-4);
        let rope0: Vec<Line> = inset
            .scene
            .lines
            .iter()
            .filter(|line| line.color == COLOR_ROPE)
            .copied()
            .collect();
        let rope2: Vec<Line> = inset2
            .scene
            .lines
            .iter()
            .filter(|line| line.color == COLOR_ROPE)
            .copied()
            .collect();
        assert_eq!(rope0.len(), rope2.len());
        assert_ne!(rope0, rope2);
    }

    #[test]
    fn inset_mode_switch_changes_title_caption_and_scene() {
        let mut sim = lever_sim(1, 6);
        let lever = build_inset(&sim);
        sim.trigger_action("mode_pulley").unwrap();
        let pulley = build_inset(&sim);
        assert_ne!(lever.title, pulley.title);
        assert_ne!(lever.caption, pulley.caption);
        assert_ne!(lever.scene, pulley.scene);
        assert_eq!(sim.output().inset, Some(pulley));

        sim.trigger_action("mode_lever").unwrap();
        let back = build_inset(&sim);
        assert_eq!(back, lever);
        assert_eq!(sim.output().inset, Some(back));
    }

    #[test]
    fn inset_anchors_are_stable_across_states_and_time() {
        // Lever: all weight/arm combinations and times keep the same framing.
        let mut expected_anchor: Option<Vec<Vec3>> = None;
        let mut expected_bounds: Option<([f32; 6], f32)> = None;
        for w in 1..=4 {
            for d in 1..=6 {
                for time in [0.0, 0.45, f64::NAN] {
                    let mut sim = lever_sim(w, d);
                    sim.time = time;
                    let inset = build_inset(&sim);
                    let anchors = anchor_centers(&inset.scene);
                    assert_eq!(anchors.len(), 6, "lever w={w} d={d}");
                    match &expected_anchor {
                        None => expected_anchor = Some(anchors.clone()),
                        Some(reference) => {
                            assert_eq!(&anchors, reference, "lever anchors w={w} d={d}")
                        }
                    }
                    let current_bounds = bounds(&inset.scene);
                    match expected_bounds {
                        None => expected_bounds = Some(current_bounds),
                        Some(reference) => {
                            assert_eq!(current_bounds, reference, "lever bounds w={w} d={d}")
                        }
                    }
                    let [half_x, half_y, half_z] = INSET_LEVER_ANCHOR;
                    assert_inside_box(&inset.scene, half_x, half_y, half_z);
                    assert_scene_finite(&inset.scene, "lever inset");
                }
            }
        }

        // Pulley: every rise and time keeps the same framing.
        let mut expected_anchor: Option<Vec<Vec3>> = None;
        let mut expected_bounds: Option<([f32; 6], f32)> = None;
        for rise in [0.0, 0.5, 1.4, 2.0, f64::NAN, 50.0] {
            for time in [0.0, 0.45, f64::NAN] {
                let mut sim = pulley_sim_at(rise);
                sim.time = time;
                let inset = build_inset(&sim);
                let anchors = anchor_centers(&inset.scene);
                assert_eq!(anchors.len(), 6, "pulley rise={rise}");
                match &expected_anchor {
                    None => expected_anchor = Some(anchors.clone()),
                    Some(reference) => {
                        assert_eq!(&anchors, reference, "pulley anchors rise={rise}")
                    }
                }
                let current_bounds = bounds(&inset.scene);
                match expected_bounds {
                    None => expected_bounds = Some(current_bounds),
                    Some(reference) => {
                        assert_eq!(current_bounds, reference, "pulley bounds rise={rise}")
                    }
                }
                let [half_x, half_y, half_z] = INSET_PULLEY_ANCHOR;
                assert_inside_box(&inset.scene, half_x, half_y, half_z);
                assert_scene_finite(&inset.scene, "pulley inset");
            }
        }
    }
}
