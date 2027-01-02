//! Inset close-up of the four-stroke engine: the cylinder head magnified.
//!
//! Shows the two valves (lifted while open), the spark plug with its spark
//! during the ignition window, the combustion flame during the power stroke and
//! a caption naming the current stroke. Six transparent anchor spheres pin the
//! framing cube so the camera never wobbles when the flame or spark appears.

use crate::combustion_engine::scene::{
    COLOR_EXHAUST, COLOR_HIGHLIGHT, COLOR_INTAKE, COLOR_LABEL, COLOR_SPARK, VALVE_LIFT_MAX,
    combustion_strength, exhaust_valve_lift, hot_color, intake_valve_lift, is_sparking, mix_color,
    push_flame_kernel_inset,
};
use crate::combustion_engine::{CombustionEngineSim, IGNITION_DEMO_SECS, IgnitionStage, Stroke};
use sci_core::{InsetScene, Label, Line, Polygon, Rgba, Scene3D, Sphere, Vec3};

/// Inset title (pinned copy).
pub(crate) const INSET_TITLE: &str = "气缸顶部特写 (cylinder head close-up)";
/// Half edge of the transparent anchor cube; pins the inset framing.
pub(crate) const INSET_ANCHOR_HALF: f32 = 4.2;

/// Transparent anchor sphere radius / colour.
const ANCHOR_RADIUS: f32 = 0.01;
const ANCHOR_COLOR: Rgba = Rgba::with_alpha(0, 0, 0, 0);
/// Valve lift is magnified in the close-up.
const INSET_LIFT_SCALE: f32 = 2.4;
/// Valve seat plane in the inset.
const INSET_SEAT_Z: f32 = -0.15;
/// Valve x positions (left intake, right exhaust).
const INSET_VALVE_X: f32 = 2.0;
/// Valve disc radius.
const INSET_DISC_RADIUS: f32 = 0.95;
/// Valve stem top.
const INSET_STEM_TOP: f32 = 2.55;
/// Rim spheres of the valve disc.
const INSET_RING_COUNT: usize = 8;
const INSET_RING_RADIUS: f32 = 0.62;
const INSET_SPHERE_RADIUS: f32 = 0.20;
/// Valve cap sphere radius.
const INSET_CAP_RADIUS: f32 = 0.32;
/// Head slab extents.
const HEAD_HALF_X: f32 = 3.4;
const HEAD_HALF_Y: f32 = 1.35;
const HEAD_TOP: f32 = 0.65;
/// Translucent head slab.
const COLOR_HEAD_GLASS: Rgba = Rgba::with_alpha(148, 163, 184, 80);
const COLOR_HEAD_TOP: Rgba = Rgba::with_alpha(148, 163, 184, 46);
const COLOR_HEAD_EDGE: Rgba = Rgba::with_alpha(148, 163, 184, 170);
/// Spark plug body colours.
const COLOR_CERAMIC: Rgba = Rgba::rgb(241, 245, 249);
const COLOR_PLUG_METAL: Rgba = Rgba::rgb(148, 163, 184);
const COLOR_DARK_STEEL: Rgba = Rgba::rgb(71, 85, 105);
const COLOR_SPARK_CORE: Rgba = Rgba::rgb(255, 255, 255);
/// Spark glow (kept outside the flame-palette range used by tests).
const COLOR_SPARK_GLOW: Rgba = Rgba::with_alpha(255, 248, 190, 100);
/// Spark plug electrode tip in the inset.
pub(crate) const INSET_SPARK_TIP: Vec3 = Vec3::new(0.0, 0.0, 0.05);
/// Spark ray length in the inset.
const INSET_SPARK_RAY: f32 = 0.95;
/// Inset label font size.
const LABEL_SIZE: f32 = 10.0;

/// Spark ray directions (x-z plane plus y).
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

/// Inset flame layout: `(x, y, z, base_radius)`.
const FLAME_INSET: [(f32, f32, f32, f32); 10] = [
    (0.00, 0.00, -1.15, 1.05),
    (-0.85, 0.20, -1.00, 0.85),
    (0.85, -0.20, -1.00, 0.85),
    (-0.50, 0.35, -1.75, 0.90),
    (0.55, -0.30, -1.75, 0.90),
    (0.00, -0.30, -2.15, 0.95),
    (-1.10, 0.10, -1.65, 0.72),
    (1.10, 0.15, -1.60, 0.72),
    (0.25, 0.15, -2.45, 0.78),
    (-0.30, 0.00, -2.35, 0.70),
];

/// Transparent anchors: four xz corners + two y poles pin the bounding cube.
fn push_anchors(scene: &mut Scene3D, half: f32) {
    for &x in &[-half, half] {
        for &z in &[-half, half] {
            scene.spheres.push(Sphere {
                center: Vec3::new(x, 0.0, z),
                radius: ANCHOR_RADIUS,
                color: ANCHOR_COLOR,
            });
        }
    }
    for &y in &[-half, half] {
        scene.spheres.push(Sphere {
            center: Vec3::new(0.0, y, 0.0),
            radius: ANCHOR_RADIUS,
            color: ANCHOR_COLOR,
        });
    }
}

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

fn push_label(scene: &mut Scene3D, at: Vec3, text: &'static str, color: Rgba, size: f32) {
    scene.labels.push(Label {
        at,
        text,
        color,
        size,
    });
}

fn fade(color: Rgba, factor: f32) -> Rgba {
    let factor = if factor.is_finite() {
        factor.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let alpha = (f32::from(color.a) * factor).round().clamp(0.0, 255.0) as u8;
    Rgba::with_alpha(color.r, color.g, color.b, alpha)
}

/// Magnified valve lift: 0 (closed) .. `VALVE_LIFT_MAX * INSET_LIFT_SCALE`.
pub(crate) fn inset_lift(lift: f32) -> f32 {
    let lift = if lift.is_finite() {
        lift.clamp(0.0, VALVE_LIFT_MAX)
    } else {
        0.0
    };
    lift * INSET_LIFT_SCALE
}

/// Translucent head slab behind the valves and spark plug.
fn push_head(scene: &mut Scene3D) {
    let back = vec![
        Vec3::new(-HEAD_HALF_X, HEAD_HALF_Y, 0.0),
        Vec3::new(HEAD_HALF_X, HEAD_HALF_Y, 0.0),
        Vec3::new(HEAD_HALF_X, HEAD_HALF_Y, HEAD_TOP),
        Vec3::new(-HEAD_HALF_X, HEAD_HALF_Y, HEAD_TOP),
    ];
    scene.polygons.push(Polygon {
        corners: back,
        color: COLOR_HEAD_GLASS,
    });
    let top = vec![
        Vec3::new(-HEAD_HALF_X, -HEAD_HALF_Y, HEAD_TOP),
        Vec3::new(HEAD_HALF_X, -HEAD_HALF_Y, HEAD_TOP),
        Vec3::new(HEAD_HALF_X, HEAD_HALF_Y, HEAD_TOP),
        Vec3::new(-HEAD_HALF_X, HEAD_HALF_Y, HEAD_TOP),
    ];
    scene.polygons.push(Polygon {
        corners: top,
        color: COLOR_HEAD_TOP,
    });
    push_line(
        scene,
        Vec3::new(-HEAD_HALF_X, 0.0, HEAD_TOP),
        Vec3::new(HEAD_HALF_X, 0.0, HEAD_TOP),
        COLOR_HEAD_EDGE,
        0.09,
    );
    for side in [-1.0_f32, 1.0] {
        push_line(
            scene,
            Vec3::new(side * HEAD_HALF_X, 0.0, 0.0),
            Vec3::new(side * HEAD_HALF_X, 0.0, HEAD_TOP),
            COLOR_HEAD_EDGE,
            0.09,
        );
    }
    // Head underside edge (valve seats sit just below it).
    push_line(
        scene,
        Vec3::new(-HEAD_HALF_X + 0.1, 0.0, 0.0),
        Vec3::new(HEAD_HALF_X - 0.1, 0.0, 0.0),
        COLOR_HEAD_EDGE,
        0.08,
    );
}

/// Enlarged valve: stem, cap, disc and rim spheres; lifts by `lift` (already
/// magnified).
fn push_valve(scene: &mut Scene3D, x: f32, lift: f32, base: Rgba) {
    let lift = if lift.is_finite() {
        lift.clamp(0.0, VALVE_LIFT_MAX * INSET_LIFT_SCALE)
    } else {
        0.0
    };
    let open = lift / (VALVE_LIFT_MAX * INSET_LIFT_SCALE);
    let color = mix_color(base, Rgba::rgb(255, 255, 255), 0.28 * open);
    let head = Vec3::new(x, 0.0, INSET_SEAT_Z - lift);
    push_line(scene, head, Vec3::new(x, 0.0, INSET_STEM_TOP), color, 0.30);
    push_sphere(
        scene,
        Vec3::new(x, 0.0, INSET_STEM_TOP),
        INSET_CAP_RADIUS,
        color,
    );
    let corners: Vec<Vec3> = (0..16)
        .map(|index| {
            let angle = std::f32::consts::TAU * index as f32 / 16.0;
            Vec3::new(
                head.x + INSET_DISC_RADIUS * angle.cos(),
                INSET_DISC_RADIUS * angle.sin(),
                head.z,
            )
        })
        .collect();
    scene.polygons.push(Polygon {
        corners,
        color: fade(color, 0.93),
    });
    push_sphere(scene, head, 0.30, color);
    for index in 0..INSET_RING_COUNT {
        let angle = std::f32::consts::TAU * index as f32 / INSET_RING_COUNT as f32;
        push_sphere(
            scene,
            Vec3::new(
                head.x + INSET_RING_RADIUS * angle.cos(),
                INSET_RING_RADIUS * angle.sin(),
                head.z,
            ),
            INSET_SPHERE_RADIUS,
            color,
        );
    }
}

/// Enlarged spark plug at the top centre.
fn push_spark_plug(scene: &mut Scene3D) {
    push_line(
        scene,
        Vec3::new(0.0, 0.0, 0.9),
        Vec3::new(0.0, 0.0, 2.45),
        COLOR_CERAMIC,
        0.44,
    );
    push_sphere(scene, Vec3::new(0.0, 0.0, 2.45), 0.28, COLOR_PLUG_METAL);
    push_line(
        scene,
        Vec3::new(0.0, 0.0, 0.35),
        Vec3::new(0.0, 0.0, 0.9),
        COLOR_PLUG_METAL,
        0.36,
    );
    push_line(
        scene,
        INSET_SPARK_TIP,
        Vec3::new(0.0, 0.0, 0.35),
        COLOR_DARK_STEEL,
        0.14,
    );
    push_sphere(scene, INSET_SPARK_TIP, 0.15, COLOR_DARK_STEEL);
}

fn push_spark(scene: &mut Scene3D) {
    push_sphere(scene, INSET_SPARK_TIP, 0.72, COLOR_SPARK_GLOW);
    push_sphere(scene, INSET_SPARK_TIP, 0.28, COLOR_SPARK_CORE);
    for (dx, dy, dz) in SPARK_RAY_DIRS {
        let dir = Vec3::new(dx, dy, dz).normalized_or(Vec3::new(0.0, 0.0, 1.0));
        push_line(
            scene,
            INSET_SPARK_TIP,
            INSET_SPARK_TIP + dir * INSET_SPARK_RAY,
            COLOR_SPARK,
            0.13,
        );
    }
}

/// Demo spark: the standard spark plus jagged arcs across the electrode gap.
fn push_demo_spark(scene: &mut Scene3D, progress: f32, time: f64) {
    push_spark(scene);
    let pulse = 0.75 + 0.25 * (time * 18.0).sin() as f32;
    let grow = (0.55 + 0.45 * progress.clamp(0.0, 1.0)) * pulse;
    let ground = INSET_SPARK_TIP + Vec3::new(0.82, 0.0, -0.46);
    for (offset, width) in [(0.0_f32, 0.13_f32), (0.16, 0.08)] {
        let points = [
            INSET_SPARK_TIP,
            INSET_SPARK_TIP + Vec3::new(0.22, 0.06, -0.14 + offset * 0.4),
            INSET_SPARK_TIP + Vec3::new(0.48, -0.06, -0.24 - offset * 0.3),
            ground + Vec3::new(0.0, 0.0, offset),
        ];
        for pair in points.windows(2) {
            push_line(scene, pair[0], pair[1], COLOR_SPARK, width * grow);
        }
    }
    push_sphere(
        scene,
        INSET_SPARK_TIP + Vec3::new(0.38, 0.0, -0.20),
        0.12 * grow,
        COLOR_SPARK_CORE,
    );
}

/// Demo flame front: the inset flame layout spreads out from the spark tip.
fn push_flame_front_inset(scene: &mut Scene3D, progress: f32) {
    let p = progress.clamp(0.0, 1.0);
    let front = 0.25 + 0.75 * p;
    let grow = 0.4 + 0.6 * p;
    let alpha = (170.0 * (0.45 + 0.55 * p)).round().clamp(0.0, 255.0) as u8;
    for &(x, y, z, base_radius) in &FLAME_INSET {
        let full = Vec3::new(x, y, z);
        let center = INSET_SPARK_TIP + (full - INSET_SPARK_TIP) * front;
        let vertical = ((z + 2.6) / 1.8).clamp(0.0, 1.0);
        let heat = ((0.55 + 0.45 * p) * (0.5 + 0.5 * vertical)).clamp(0.0, 1.0);
        let color = hot_color(heat);
        push_sphere(
            scene,
            center,
            base_radius * grow,
            Rgba::with_alpha(color.r, color.g, color.b, alpha),
        );
    }
}

fn push_flame(scene: &mut Scene3D, strength: f32) {
    let strength = if strength.is_finite() {
        strength.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let grow = 0.4 + 0.6 * strength;
    let alpha = (170.0 * (0.3 + 0.7 * strength)).round().clamp(0.0, 255.0) as u8;
    for &(x, y, z, base_radius) in &FLAME_INSET {
        // Upper flame is hotter; the whole flame cools as the piston descends.
        let vertical = ((z + 2.6) / 1.8).clamp(0.0, 1.0);
        let heat = (strength * (0.5 + 0.5 * vertical)).clamp(0.0, 1.0);
        let color = hot_color(heat);
        push_sphere(
            scene,
            Vec3::new(x, y, z),
            base_radius * grow,
            Rgba::with_alpha(color.r, color.g, color.b, alpha),
        );
    }
}

/// Builds the inset scene for the current crank angle (pure function of it).
pub(crate) fn build_inset(sim: &CombustionEngineSim) -> InsetScene {
    let angle = sim.effective_angle();
    let stroke = Stroke::from_angle(angle);
    let demo = sim.ignition_stage();
    let strength = combustion_strength(angle);
    let mut scene = Scene3D::default();
    push_anchors(&mut scene, INSET_ANCHOR_HALF);
    push_head(&mut scene);
    push_valve(
        &mut scene,
        -INSET_VALVE_X,
        inset_lift(intake_valve_lift(angle)),
        COLOR_INTAKE,
    );
    push_valve(
        &mut scene,
        INSET_VALVE_X,
        inset_lift(exhaust_valve_lift(angle)),
        COLOR_EXHAUST,
    );
    push_spark_plug(&mut scene);
    if let Some((stage, progress)) = demo {
        match stage {
            IgnitionStage::CompressionEnd => {}
            IgnitionStage::Spark => push_demo_spark(&mut scene, progress, sim.time),
            IgnitionStage::Kernel => {
                push_flame_kernel_inset(&mut scene, INSET_SPARK_TIP, progress, 1.0);
            }
            IgnitionStage::Propagation => push_flame_front_inset(&mut scene, progress),
            IgnitionStage::Expansion => {
                let s = (0.95 - 0.45 * progress).clamp(0.1, 1.0);
                push_flame(&mut scene, s);
            }
        }
    } else {
        if is_sparking(angle) {
            push_spark(&mut scene);
        }
        if strength > 0.0 {
            push_flame(&mut scene, strength);
        }
    }
    push_label(
        &mut scene,
        Vec3::new(-2.25, 0.0, 3.3),
        "进气门",
        COLOR_INTAKE,
        LABEL_SIZE,
    );
    push_label(
        &mut scene,
        Vec3::new(2.25, 0.0, 3.3),
        "排气门",
        COLOR_EXHAUST,
        LABEL_SIZE,
    );
    push_label(
        &mut scene,
        Vec3::new(0.0, 0.0, 3.3),
        "火花塞",
        COLOR_LABEL,
        LABEL_SIZE,
    );
    if let Some((stage, _)) = demo {
        push_label(
            &mut scene,
            Vec3::new(0.0, 0.0, -3.55),
            stage.name_full(),
            COLOR_HIGHLIGHT,
            LABEL_SIZE,
        );
    } else if strength > 0.0 {
        push_label(
            &mut scene,
            Vec3::new(0.0, 0.0, -3.55),
            "火焰 (combustion)",
            COLOR_HIGHLIGHT,
            LABEL_SIZE,
        );
    }
    let caption = if let Some((stage, _)) = demo {
        format!(
            "点火过程模拟：{}（{:.1} s / {:.1} s）",
            stage.name_full(),
            sim.ignition_time,
            IGNITION_DEMO_SECS
        )
    } else {
        format!("{}：{}", stroke.name_full(), stroke.inset_state())
    };
    InsetScene {
        title: INSET_TITLE.to_owned(),
        caption,
        scene,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sci_core::Simulation;

    const FLAME_INSET_COUNT: usize = FLAME_INSET.len();

    fn sim_at(angle: f64) -> CombustionEngineSim {
        let mut sim = CombustionEngineSim::new();
        sim.reset(5);
        sim.set_angle_deg(angle);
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

    /// Same bounds convention as `sci-viz::scene_bounds` (spheres + line ends).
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
            assert!(line.width.is_finite() && line.width >= 0.0);
        }
        for polygon in &scene.polygons {
            assert!(polygon.corners.len() >= 3);
            for corner in &polygon.corners {
                assert!(corner.is_finite(), "{context}: 多边形顶点非有限");
            }
        }
        for label in &scene.labels {
            assert!(
                label.at.is_finite(),
                "{context}: 标签锚点非有限 {:?}",
                label.at
            );
            assert!(label.size.is_finite() && label.size > 0.0);
        }
    }

    fn valve_head(scene: &Scene3D, x: f32) -> Vec3 {
        scene
            .lines
            .iter()
            .find(|l| {
                (l.to.z - INSET_STEM_TOP).abs() < 1e-5
                    && (l.from.x - x).abs() < 1e-5
                    && (l.to.x - x).abs() < 1e-5
            })
            .map(|l| l.from)
            .expect("valve stem line")
    }

    fn flame_spheres(scene: &Scene3D) -> Vec<&Sphere> {
        scene
            .spheres
            .iter()
            .filter(|s| {
                s.color.a < 255
                    && s.color.r >= 180
                    && s.color.g <= 240
                    && s.color.b <= 140
                    && s.color != ANCHOR_COLOR
            })
            .collect()
    }

    #[test]
    fn inset_shows_enlarged_head_components_and_caption_per_stroke() {
        let cases = [
            (90.0, "吸气冲程 (intake)", "进气门打开"),
            (270.0, "压缩冲程 (compression)", "两气门关闭"),
            (450.0, "做功冲程 (power)", "火花塞点火"),
            (630.0, "排气冲程 (exhaust)", "排气门打开"),
        ];
        for (angle, stroke_name, state_hint) in cases {
            let sim = sim_at(angle);
            let inset = build_inset(&sim);
            assert_eq!(inset, sim.output().inset.expect("output inset"));
            assert_eq!(inset.title, INSET_TITLE);
            assert_eq!(inset.title, "气缸顶部特写 (cylinder head close-up)");
            assert!(
                inset.caption.starts_with(&format!("{stroke_name}：")),
                "caption {}",
                inset.caption
            );
            assert!(
                inset.caption.contains(state_hint),
                "caption {}",
                inset.caption
            );
            // Labels: three static head labels; flame label only in power.
            let texts: Vec<&str> = inset.scene.labels.iter().map(|l| l.text).collect();
            for expected in ["进气门", "排气门", "火花塞"] {
                assert!(texts.contains(&expected), "缺少 {expected}");
            }
            let has_flame_label = texts.contains(&"火焰 (combustion)");
            assert_eq!(has_flame_label, (360.0..540.0).contains(&angle));
            // Six transparent anchors.
            assert_eq!(anchor_centers(&inset.scene).len(), 6);
            // Enlarged head geometry: two valve discs + head top + back panel.
            assert_eq!(inset.scene.polygons.len(), 4);
            assert!(inset.scene.spheres.len() < 100, "inset spheres");
            assert_scene_finite(&inset.scene, stroke_name);
        }
        // Captions differ between all four strokes and match the readout stroke.
        let captions: Vec<String> = [90.0, 270.0, 450.0, 630.0]
            .iter()
            .map(|angle| build_inset(&sim_at(*angle)).caption)
            .collect();
        for (index, caption) in captions.iter().enumerate() {
            for other in captions.iter().skip(index + 1) {
                assert_ne!(caption, other);
            }
        }
        assert_eq!(
            build_inset(&sim_at(270.0)).caption,
            "压缩冲程 (compression)：两气门关闭，活塞上行压缩混合气（机械能 → 内能）"
        );
    }

    #[test]
    fn inset_valves_lift_spark_and_flame_follow_the_crank_angle() {
        // Magnified lift helper.
        assert_eq!(inset_lift(0.0), 0.0);
        assert!((inset_lift(VALVE_LIFT_MAX) - VALVE_LIFT_MAX * INSET_LIFT_SCALE).abs() < 1e-5);
        assert_eq!(inset_lift(f32::NAN), 0.0);

        let intake_closed = valve_head(&build_inset(&sim_at(180.0)).scene, -INSET_VALVE_X);
        let intake_open = valve_head(&build_inset(&sim_at(90.0)).scene, -INSET_VALVE_X);
        assert!((intake_closed.z - INSET_SEAT_Z).abs() < 1e-5);
        assert!(
            (intake_closed.z - intake_open.z - VALVE_LIFT_MAX * INSET_LIFT_SCALE).abs() < 1e-5,
            "intake lift {}",
            intake_closed.z - intake_open.z
        );
        let exhaust_closed = valve_head(&build_inset(&sim_at(180.0)).scene, INSET_VALVE_X);
        let exhaust_open = valve_head(&build_inset(&sim_at(630.0)).scene, INSET_VALVE_X);
        assert!((exhaust_closed.z - INSET_SEAT_Z).abs() < 1e-5);
        assert!(
            (exhaust_closed.z - exhaust_open.z - VALVE_LIFT_MAX * INSET_LIFT_SCALE).abs() < 1e-5,
            "exhaust lift {}",
            exhaust_closed.z - exhaust_open.z
        );
        // Both closed during compression and power; the other valve stays shut.
        for angle in [90.0, 270.0, 450.0, 630.0] {
            let scene = build_inset(&sim_at(angle)).scene;
            let intake = valve_head(&scene, -INSET_VALVE_X);
            let exhaust = valve_head(&scene, INSET_VALVE_X);
            if (0.0..180.0).contains(&angle) {
                assert!(intake.z < INSET_SEAT_Z - 0.1);
                assert!((exhaust.z - INSET_SEAT_Z).abs() < 1e-5);
            } else if (540.0..720.0).contains(&angle) {
                assert!(exhaust.z < INSET_SEAT_Z - 0.1);
                assert!((intake.z - INSET_SEAT_Z).abs() < 1e-5);
            } else {
                assert!((intake.z - INSET_SEAT_Z).abs() < 1e-5, "angle {angle}");
                assert!((exhaust.z - INSET_SEAT_Z).abs() < 1e-5, "angle {angle}");
            }
        }

        // Spark rays only during the ignition window.
        let spark_rays = |angle: f64| -> usize {
            build_inset(&sim_at(angle))
                .scene
                .lines
                .iter()
                .filter(|l| l.color == COLOR_SPARK)
                .count()
        };
        for angle in [360.0, 370.0, 390.0] {
            assert_eq!(spark_rays(angle), SPARK_RAY_DIRS.len(), "spark at {angle}");
            assert!(
                build_inset(&sim_at(angle))
                    .scene
                    .spheres
                    .iter()
                    .any(|s| s.center == INSET_SPARK_TIP && s.color == COLOR_SPARK_CORE)
            );
        }
        for angle in [0.0, 90.0, 270.0, 359.0, 400.0, 450.0, 540.0, 630.0] {
            assert_eq!(spark_rays(angle), 0, "no spark at {angle}");
        }

        // Flame spheres only during the power stroke, fading toward 540°.
        for angle in [0.0, 90.0, 180.0, 270.0, 359.0, 540.0, 630.0, 719.0] {
            let scene = build_inset(&sim_at(angle)).scene;
            assert!(flame_spheres(&scene).is_empty(), "no flame at {angle}");
        }
        for angle in [360.0, 400.0, 450.0, 500.0, 530.0] {
            let scene = build_inset(&sim_at(angle)).scene;
            assert_eq!(
                flame_spheres(&scene).len(),
                FLAME_INSET_COUNT,
                "flame spheres at {angle}"
            );
        }
        let max_alpha = |angle: f64| -> u8 {
            let scene = build_inset(&sim_at(angle)).scene;
            flame_spheres(&scene)
                .iter()
                .map(|s| s.color.a)
                .max()
                .unwrap_or(0)
        };
        assert!(max_alpha(370.0) > max_alpha(450.0));
        assert!(max_alpha(450.0) > max_alpha(530.0));
        assert!(max_alpha(530.0) > 0);
        assert_eq!(max_alpha(540.0), 0);
        // Flame spheres stay inside the anchor cube.
        let scene = build_inset(&sim_at(370.0)).scene;
        for sphere in flame_spheres(&scene) {
            assert!(sphere.center.length() + sphere.radius <= INSET_ANCHOR_HALF);
            assert!(sphere.center.z < 0.0, "flame should sit below the head");
        }
        // Non-finite time never changes the inset for a given angle.
        let mut sim = sim_at(450.0);
        let reference = build_inset(&sim);
        sim.time = f64::NAN;
        assert_eq!(build_inset(&sim), reference);
        sim.time = f64::INFINITY;
        assert_eq!(build_inset(&sim), reference);
    }

    fn sim_demo_at(time: f64) -> CombustionEngineSim {
        let mut sim = CombustionEngineSim::new();
        sim.reset(22);
        sim.trigger_action("ignite").expect("start ignition demo");
        let mut left = time;
        while left > 1e-9 {
            let dt = left.min(crate::combustion_engine::MAX_DT);
            sim.step(dt);
            left -= dt;
        }
        sim
    }

    #[test]
    fn inset_follows_every_ignition_demo_stage() {
        let spark_lines = |scene: &Scene3D| -> usize {
            scene
                .lines
                .iter()
                .filter(|l| l.color == COLOR_SPARK)
                .count()
        };
        // Compression end: no spark and no flame, stage label lit.
        let pre = build_inset(&sim_demo_at(0.75));
        assert_eq!(spark_lines(&pre.scene), 0);
        assert!(flame_spheres(&pre.scene).is_empty());
        assert!(pre.caption.starts_with("点火过程模拟：压缩末期"));
        assert!(pre.caption.contains("0.8 s / 9.0 s"));
        assert!(
            pre.scene
                .labels
                .iter()
                .any(|l| l.text == "压缩末期 (compression end)" && l.color == COLOR_HIGHLIGHT)
        );
        assert_eq!(pre.scene.labels.len(), 4);

        // Spark: rays + demo arcs + core; caption names the spark stage.
        let spark = build_inset(&sim_demo_at(2.35));
        assert!(spark_lines(&spark.scene) > SPARK_RAY_DIRS.len());
        assert!(
            spark
                .scene
                .spheres
                .iter()
                .any(|s| s.center == INSET_SPARK_TIP && s.color == COLOR_SPARK_CORE)
        );
        assert!(flame_spheres(&spark.scene).is_empty());
        assert!(spark.caption.starts_with("点火过程模拟：火花塞跳火"));
        assert!(
            spark
                .scene
                .labels
                .iter()
                .any(|l| l.text == "火花塞跳火 (spark)")
        );

        // Kernel: four spheres near the tip that grow; no spark lines.
        let early_kernel = build_inset(&sim_demo_at(3.35));
        let late_kernel = build_inset(&sim_demo_at(4.65));
        assert_eq!(flame_spheres(&early_kernel.scene).len(), 4);
        assert_eq!(flame_spheres(&late_kernel.scene).len(), 4);
        assert_eq!(spark_lines(&late_kernel.scene), 0);
        for s in flame_spheres(&late_kernel.scene) {
            assert!((s.center - INSET_SPARK_TIP).length() < 2.0);
        }
        let max_radius = |inset: &InsetScene| -> f32 {
            flame_spheres(&inset.scene)
                .iter()
                .map(|s| s.radius)
                .fold(0.0_f32, f32::max)
        };
        assert!(max_radius(&late_kernel) > max_radius(&early_kernel));
        assert!(late_kernel.caption.starts_with("点火过程模拟：火焰核形成"));

        // Propagation: full inset flame layout spreads outward from the tip.
        let early_front = build_inset(&sim_demo_at(4.95));
        let late_front = build_inset(&sim_demo_at(6.45));
        assert_eq!(flame_spheres(&early_front.scene).len(), FLAME_INSET.len());
        assert_eq!(flame_spheres(&late_front.scene).len(), FLAME_INSET.len());
        let mean_dist = |inset: &InsetScene| -> f32 {
            let list = flame_spheres(&inset.scene);
            list.iter()
                .map(|s| (s.center - INSET_SPARK_TIP).length())
                .sum::<f32>()
                / list.len() as f32
        };
        assert!(mean_dist(&late_front) > mean_dist(&early_front));
        assert!(late_front.caption.starts_with("点火过程模拟：火焰传播"));

        // Expansion: flame fades while the stage label stays lit.
        let late_expand = build_inset(&sim_demo_at(8.9));
        assert_eq!(flame_spheres(&late_expand.scene).len(), FLAME_INSET.len());
        assert!(
            late_expand
                .caption
                .starts_with("点火过程模拟：燃气膨胀做功")
        );
        assert!(
            late_expand
                .scene
                .labels
                .iter()
                .any(|l| l.text == "燃气膨胀做功 (expansion)" && l.color == COLOR_HIGHLIGHT)
        );

        // Framing stays pinned by anchors across demo stages; all finite.
        let reference = bounds(&build_inset(&sim_demo_at(0.0)).scene);
        for time in [0.0, 0.75, 2.35, 4.0, 5.7, 7.8, 9.0] {
            let inset = build_inset(&sim_demo_at(time));
            assert_eq!(bounds(&inset.scene), reference, "demo t={time}");
            assert_scene_finite(&inset.scene, &format!("demo inset t={time}"));
            assert_eq!(anchor_centers(&inset.scene).len(), 6);
        }
    }

    #[test]
    fn inset_framing_is_stable_across_strokes_and_non_finite_state() {
        let angles = [
            0.0, 45.0, 90.0, 135.0, 180.0, 270.0, 359.0, 360.0, 375.0, 390.0, 420.0, 450.0, 500.0,
            530.0, 540.0, 600.0, 630.0, 719.0,
        ];
        let mut reference: Option<([f32; 6], f32)> = None;
        for angle in angles {
            let inset = build_inset(&sim_at(angle));
            assert_scene_finite(&inset.scene, &format!("inset angle {angle}"));
            // All non-anchor geometry stays inside the anchor cube.
            for sphere in &inset.scene.spheres {
                if sphere.color == ANCHOR_COLOR {
                    continue;
                }
                assert!(
                    sphere.center.length() + sphere.radius <= INSET_ANCHOR_HALF + 1e-4,
                    "angle {angle}: sphere out of anchor cube {:?}",
                    sphere.center
                );
            }
            for line in &inset.scene.lines {
                for point in [line.from, line.to] {
                    assert!(
                        point.length() <= INSET_ANCHOR_HALF + 1e-4,
                        "angle {angle}: line point out of anchor cube {point:?}"
                    );
                }
            }
            let current = bounds(&inset.scene);
            match reference {
                None => reference = Some(current),
                Some(expected) => assert_eq!(current, expected, "angle {angle}: framing drifted"),
            }
        }
        let ([min_x, min_y, min_z, max_x, max_y, max_z], radius) = reference.expect("bounds");
        for (min, max) in [(min_x, max_x), (min_y, max_y), (min_z, max_z)] {
            assert!((min + INSET_ANCHOR_HALF + ANCHOR_RADIUS).abs() < 1e-4);
            assert!((max - INSET_ANCHOR_HALF - ANCHOR_RADIUS).abs() < 1e-4);
        }
        assert!(radius.is_finite() && radius > INSET_ANCHOR_HALF);

        // Non-finite time / angle keep the inset finite and framed.
        let mut sim = CombustionEngineSim::new();
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            sim.time = bad;
            sim.angle_deg = bad;
            let inset = build_inset(&sim);
            assert_scene_finite(&inset.scene, "bad state");
            assert_eq!(bounds(&inset.scene), reference.expect("bounds"));
            assert!(inset.caption.starts_with("吸气冲程 (intake)："));
        }
        // Different strokes produce different geometry.
        let intake = build_inset(&sim_at(90.0));
        let power = build_inset(&sim_at(450.0));
        let exhaust = build_inset(&sim_at(630.0));
        assert_ne!(intake.scene, power.scene);
        assert_ne!(intake.scene, exhaust.scene);
        assert_ne!(power.scene, exhaust.scene);
    }
}
