//! Inset close-up "pole interaction" of the magnet field simulation.
//!
//! A 1.5× zoom onto the region where the poles face each other (or onto the
//! single magnet in one-magnet mode). It reuses the main scene's magnet-box,
//! field-line and flux-dot helpers, clips the traced lines to the zoom window
//! and draws no compass needles. Six transparent anchor spheres pin the
//! framing bounds so the inset never wobbles with time, gap, slide or flip.

use sci_core::{InsetScene, Rgba, Scene3D, Sphere, Vec3};

use super::scene::{
    MIN_HALF_LABEL_WIDTH, ViewTransform, push_field_dot, push_field_segment, push_magnet_box,
    push_magnet_labels,
};
use super::{
    Magnet, MagnetFieldSim, Mode, VERTICAL_DOTS_PER_LINE, dot_position, vertical_field_lines,
};

/// Inset window heading (pinned copy).
pub(crate) const INSET_TITLE: &str = "磁极间的作用 (pole interaction)";
/// Caption for the single-magnet mode (pinned copy).
pub(crate) const CAPTION_SINGLE: &str = "一块磁铁：磁体外部磁感线从 N 极回到 S 极";
/// Caption for two magnets with unlike poles facing (pinned copy).
pub(crate) const CAPTION_ATTRACT: &str = "异名磁极相吸：磁感线从 N 极连到 S 极，两极被拉近";
/// Caption for two magnets with like poles facing (pinned copy).
pub(crate) const CAPTION_REPEL: &str = "同名磁极相斥：磁感线在两极之间相互推开，两极被推远";

/// Zoom factor of the close-up (about 1.5×).
pub(crate) const INSET_SCALE: f32 = 1.5;
/// Half extents of the fixed anchor box in inset-local coordinates.
pub(crate) const ANCHOR_X: f32 = 6.0;
pub(crate) const ANCHOR_Y: f32 = 1.5;
pub(crate) const ANCHOR_Z: f32 = 4.2;
/// Transparent anchor spheres (same contract as the cell close-up).
pub(crate) const ANCHOR_RADIUS: f32 = 0.01;
pub(crate) const ANCHOR_COLOR: Rgba = Rgba::with_alpha(0, 0, 0, 0);

/// World z the pair close-up looks at (just above the magnet mid-height).
const PAIR_FOCUS_Z: f32 = 1.6;
/// World z the single-magnet close-up looks at.
const SINGLE_FOCUS_Z: f32 = 1.4;
/// `"N"` / `"S"` label size in the inset.
const INSET_LABEL_SIZE: f32 = 9.0;
/// World-space margin kept around dots so their radius stays inside the
/// anchors (0.1 × 1.5 = 0.15 > dot radius 0.12).
const DOT_CLIP_MARGIN: f64 = 0.1;

fn caption_for(sim: &MagnetFieldSim) -> &'static str {
    match sim.mode {
        Mode::Single => CAPTION_SINGLE,
        Mode::Pair if sim.flip_right => CAPTION_REPEL,
        Mode::Pair => CAPTION_ATTRACT,
    }
}

fn inset_view(sim: &MagnetFieldSim, magnets: &[Magnet]) -> ViewTransform {
    match sim.mode {
        Mode::Pair => {
            let focus_x = if magnets.len() >= 2 {
                ((magnets[0].x_right() + magnets[1].x_left) * 0.5) as f32
            } else {
                0.0
            };
            ViewTransform::new(INSET_SCALE, focus_x, PAIR_FOCUS_Z)
        }
        Mode::Single => ViewTransform::new(INSET_SCALE, 0.0, SINGLE_FOCUS_Z),
    }
}

/// World-space rectangle that maps exactly onto the anchor box.
fn world_window(view: ViewTransform) -> (f64, f64, f64, f64) {
    let scale = if view.scale.is_finite() && view.scale > 0.0 {
        view.scale
    } else {
        1.0
    };
    let half_x = f64::from(ANCHOR_X / scale);
    let half_z = f64::from(ANCHOR_Z / scale);
    let focus_x = f64::from(view.focus_x);
    let focus_z = f64::from(view.focus_z);
    (
        focus_x - half_x,
        focus_x + half_x,
        focus_z - half_z,
        focus_z + half_z,
    )
}

/// Six transparent anchors: four xz corners plus the two y poles.
fn push_anchors(scene: &mut Scene3D) {
    for &x in &[-ANCHOR_X, ANCHOR_X] {
        for &z in &[-ANCHOR_Z, ANCHOR_Z] {
            scene.spheres.push(Sphere {
                center: Vec3::new(x, 0.0, z),
                radius: ANCHOR_RADIUS,
                color: ANCHOR_COLOR,
            });
        }
    }
    for &y in &[-ANCHOR_Y, ANCHOR_Y] {
        scene.spheres.push(Sphere {
            center: Vec3::new(0.0, y, 0.0),
            radius: ANCHOR_RADIUS,
            color: ANCHOR_COLOR,
        });
    }
}

/// Liang–Barsky segment clip to an axis-aligned rectangle in the xz plane.
fn clip_segment(
    a: [f64; 2],
    b: [f64; 2],
    min_x: f64,
    max_x: f64,
    min_z: f64,
    max_z: f64,
) -> Option<([f64; 2], [f64; 2])> {
    if !a.iter().all(|v| v.is_finite()) || !b.iter().all(|v| v.is_finite()) {
        return None;
    }
    let dx = b[0] - a[0];
    let dz = b[1] - a[1];
    let mut t0 = 0.0_f64;
    let mut t1 = 1.0_f64;
    let p = [-dx, dx, -dz, dz];
    let q = [a[0] - min_x, max_x - a[0], a[1] - min_z, max_z - a[1]];
    for index in 0..4 {
        if p[index].abs() < 1e-12 {
            if q[index] < 0.0 {
                return None;
            }
        } else {
            let r = q[index] / p[index];
            if !r.is_finite() {
                return None;
            }
            if p[index] < 0.0 {
                if r > t1 {
                    return None;
                }
                if r > t0 {
                    t0 = r;
                }
            } else {
                if r < t0 {
                    return None;
                }
                if r < t1 {
                    t1 = r;
                }
            }
        }
    }
    if t0 > t1 {
        return None;
    }
    let start = [a[0] + t0 * dx, a[1] + t0 * dz];
    let end = [a[0] + t1 * dx, a[1] + t1 * dz];
    if start.iter().all(|v| v.is_finite()) && end.iter().all(|v| v.is_finite()) {
        Some((start, end))
    } else {
        None
    }
}

/// Builds the pole-interaction inset (pure function of the model state).
pub(crate) fn build_inset(sim: &MagnetFieldSim) -> InsetScene {
    let magnets = sim.magnets();
    let view = inset_view(sim, &magnets);
    let (min_x, max_x, min_z, max_z) = world_window(view);
    let mut scene = Scene3D::default();
    push_anchors(&mut scene);
    for magnet in &magnets {
        push_magnet_box(&mut scene, magnet, min_x, max_x, view);
        push_magnet_labels(
            &mut scene,
            magnet,
            min_x,
            max_x,
            view,
            INSET_LABEL_SIZE,
            MIN_HALF_LABEL_WIDTH,
        );
    }
    for line in &vertical_field_lines(&magnets) {
        for pair in line.points.windows(2) {
            if let Some((start, end)) = clip_segment(pair[0], pair[1], min_x, max_x, min_z, max_z)
                && (end[0] - start[0]).hypot(end[1] - start[1]) > 1e-6
            {
                push_field_segment(
                    &mut scene,
                    view.point(start[0], 0.0, start[1]),
                    view.point(end[0], 0.0, end[1]),
                );
            }
        }
        for index in 0..VERTICAL_DOTS_PER_LINE {
            if let Some(point) = dot_position(&line.points, sim.time, index, VERTICAL_DOTS_PER_LINE)
            {
                let inside = point[0] >= min_x + DOT_CLIP_MARGIN
                    && point[0] <= max_x - DOT_CLIP_MARGIN
                    && point[1] >= min_z + DOT_CLIP_MARGIN
                    && point[1] <= max_z - DOT_CLIP_MARGIN;
                if inside {
                    push_field_dot(&mut scene, view.point(point[0], 0.0, point[1]));
                }
            }
        }
    }
    InsetScene {
        title: INSET_TITLE.to_owned(),
        caption: caption_for(sim).to_owned(),
        scene,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::magnet_field::scene::{
        COLOR_COMPASS_N, COLOR_COMPASS_PIVOT, COLOR_COMPASS_S, COLOR_FIELD_DOT, COLOR_FIELD_LINE,
        COLOR_N, COLOR_S,
    };
    use crate::magnet_field::{LEFT_MAGNET_X, MAGNET_MID_Z};
    use sci_core::Simulation;

    fn make_sim() -> MagnetFieldSim {
        let mut sim = MagnetFieldSim::new();
        sim.reset(11);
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

    /// Same bounds contract as `sci-viz` (spheres + line endpoints).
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

    fn assert_inside_anchors(scene: &Scene3D, context: &str) {
        for sphere in &scene.spheres {
            if sphere.color == ANCHOR_COLOR {
                continue;
            }
            assert!(
                sphere.center.x.abs() + sphere.radius <= ANCHOR_X + 1e-3,
                "{context}: sphere x {} escapes anchors",
                sphere.center.x
            );
            assert!(
                sphere.center.y.abs() + sphere.radius <= ANCHOR_Y + 1e-3,
                "{context}: sphere y {} escapes anchors",
                sphere.center.y
            );
            assert!(
                sphere.center.z.abs() + sphere.radius <= ANCHOR_Z + 1e-3,
                "{context}: sphere z {} escapes anchors",
                sphere.center.z
            );
        }
        for line in &scene.lines {
            for point in [line.from, line.to] {
                assert!(
                    point.x.abs() <= ANCHOR_X + 1e-3
                        && point.y.abs() <= ANCHOR_Y + 1e-3
                        && point.z.abs() <= ANCHOR_Z + 1e-3,
                    "{context}: line point {point:?} escapes anchors"
                );
            }
        }
        for polygon in &scene.polygons {
            for corner in &polygon.corners {
                assert!(
                    corner.x.abs() <= ANCHOR_X + 1e-3
                        && corner.y.abs() <= ANCHOR_Y + 1e-3
                        && corner.z.abs() <= ANCHOR_Z + 1e-3,
                    "{context}: polygon corner {corner:?} escapes anchors"
                );
            }
        }
        for label in &scene.labels {
            assert!(
                label.at.x.abs() <= ANCHOR_X + 1e-3
                    && label.at.y.abs() <= ANCHOR_Y + 1e-3
                    && label.at.z.abs() <= ANCHOR_Z + 1e-3,
                "{context}: label {} escapes anchors at {:?}",
                label.text,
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
            assert!(
                polygon.corners.len() >= 3,
                "{context}: polygon with fewer than 3 corners"
            );
            for corner in &polygon.corners {
                assert!(
                    corner.is_finite(),
                    "{context}: non-finite corner {corner:?}"
                );
            }
        }
        for label in &scene.labels {
            assert!(label.at.is_finite(), "{context}: non-finite label");
            assert!(
                label.size.is_finite() && label.size > 0.0,
                "{context}: bad label size"
            );
            assert!(!label.text.is_empty(), "{context}: empty label");
        }
        for shadow in &scene.shadows {
            assert!(shadow.center.is_finite(), "{context}: non-finite shadow");
        }
    }

    fn label_texts(scene: &Scene3D) -> Vec<&'static str> {
        let mut texts: Vec<&'static str> = scene.labels.iter().map(|l| l.text).collect();
        texts.sort_unstable();
        texts
    }

    #[test]
    fn inset_title_and_captions_match_the_spec_in_every_state() {
        let mut sim = make_sim();
        let attract = build_inset(&sim);
        assert_eq!(attract.title, "磁极间的作用 (pole interaction)");
        assert_eq!(
            attract.caption,
            "异名磁极相吸：磁感线从 N 极连到 S 极，两极被拉近"
        );
        assert_eq!(sim.output().inset, Some(attract));

        sim.trigger_action("flip_right").expect("flip");
        let repel = build_inset(&sim);
        assert_eq!(repel.title, INSET_TITLE);
        assert_eq!(repel.caption, CAPTION_REPEL);
        assert_eq!(
            repel.caption,
            "同名磁极相斥：磁感线在两极之间相互推开，两极被推远"
        );

        sim.trigger_action("mode_single").expect("single");
        let single = build_inset(&sim);
        assert_eq!(single.title, INSET_TITLE);
        assert_eq!(single.caption, CAPTION_SINGLE);
        assert_eq!(single.caption, "一块磁铁：磁体外部磁感线从 N 极回到 S 极");
    }

    #[test]
    fn inset_has_six_transparent_anchors_and_all_geometry_stays_inside() {
        // Every state: flip mid-slide, flipped settled, single, gap extremes.
        for mode in [Mode::Pair, Mode::Single] {
            for flipped in [false, true] {
                for gap in [2.0, 3.0, 5.0] {
                    let mut sim = make_sim();
                    if mode == Mode::Single {
                        sim.trigger_action("mode_single").expect("single");
                    }
                    if flipped {
                        sim.trigger_action("flip_right").expect("flip");
                    }
                    sim.param_set_mut().set("gap", gap).expect("gap");
                    for _ in 0..30 {
                        sim.step(0.05);
                    }
                    for time in [0.0, 0.37, 2.2] {
                        sim.time = time;
                        let scene = build_inset(&sim).scene;
                        let centers = anchor_centers(&scene);
                        assert_eq!(centers.len(), 6, "six transparent anchors");
                        for x in [-ANCHOR_X, ANCHOR_X] {
                            for z in [-ANCHOR_Z, ANCHOR_Z] {
                                assert!(
                                    centers
                                        .iter()
                                        .any(|p| (*p - Vec3::new(x, 0.0, z)).length() < 1e-5),
                                    "missing corner ({x}, 0, {z})"
                                );
                            }
                        }
                        for y in [-ANCHOR_Y, ANCHOR_Y] {
                            assert!(
                                centers
                                    .iter()
                                    .any(|p| (*p - Vec3::new(0.0, y, 0.0)).length() < 1e-5),
                                "missing y anchor {y}"
                            );
                        }
                        assert_inside_anchors(&scene, "all states");
                        // No compass geometry in the inset.
                        assert!(!scene.spheres.iter().any(|s| s.color == COLOR_COMPASS_PIVOT));
                        assert!(
                            !scene
                                .lines
                                .iter()
                                .any(|l| l.color == COLOR_COMPASS_N || l.color == COLOR_COMPASS_S)
                        );
                    }
                }
            }
        }

        // The close-up window is centred on the gap and clipped exactly to the
        // anchor box: the visible magnet pieces reach both x anchors.
        let sim = make_sim();
        let view = inset_view(&sim, &sim.magnets());
        let (min_x, max_x, min_z, max_z) = world_window(view);
        assert!(min_x < LEFT_MAGNET_X + 4.0);
        assert!(max_x > 1.0);
        let inset = build_inset(&sim);
        let mut min_corner_x = f32::INFINITY;
        let mut max_corner_x = f32::NEG_INFINITY;
        for polygon in &inset.scene.polygons {
            for corner in &polygon.corners {
                min_corner_x = min_corner_x.min(corner.x);
                max_corner_x = max_corner_x.max(corner.x);
            }
        }
        assert!(
            (min_corner_x + ANCHOR_X).abs() < 1e-3,
            "left reaches anchor"
        );
        assert!(
            (max_corner_x - ANCHOR_X).abs() < 1e-3,
            "right reaches anchor"
        );
        assert!(min_z.is_finite() && max_z.is_finite());
        assert!(clip_segment([20.0, 20.0], [21.0, 21.0], min_x, max_x, min_z, max_z).is_none());
        let (a, b) = clip_segment(
            [min_x - 1.0, 0.0],
            [max_x + 1.0, 0.0],
            min_x,
            max_x,
            min_z,
            max_z,
        )
        .expect("crossing segment clips");
        assert!((a[0] - min_x).abs() < 1e-9);
        assert!((b[0] - max_x).abs() < 1e-9);
    }

    #[test]
    fn inset_framing_bounds_are_identical_across_modes_flip_gap_and_time() {
        let expected = bounds(&build_inset(&make_sim()).scene);
        // Anchors alone define the box: ±(ANCHOR + ANCHOR_RADIUS).
        let pad = ANCHOR_RADIUS;
        assert!(
            (expected.0[0] + ANCHOR_X + pad).abs() < 1e-4,
            "{:?}",
            expected.0
        );
        assert!(
            (expected.0[3] - ANCHOR_X - pad).abs() < 1e-4,
            "{:?}",
            expected.0
        );
        assert!(
            (expected.0[2] + ANCHOR_Z + pad).abs() < 1e-4,
            "{:?}",
            expected.0
        );
        assert!(
            (expected.0[5] - ANCHOR_Z - pad).abs() < 1e-4,
            "{:?}",
            expected.0
        );

        for mode in [Mode::Pair, Mode::Single] {
            for flipped in [false, true] {
                for gap in [2.0, 3.0, 4.5, 5.0] {
                    for steps in [0, 3, 30] {
                        let mut probe = make_sim();
                        if mode == Mode::Single {
                            probe.trigger_action("mode_single").expect("single");
                        }
                        if flipped {
                            probe.trigger_action("flip_right").expect("flip");
                        }
                        probe.param_set_mut().set("gap", gap).expect("gap");
                        for _ in 0..steps {
                            probe.step(0.05);
                        }
                        for time in [0.0, 0.19, 0.8, 3.7] {
                            probe.time = time;
                            let inset = build_inset(&probe);
                            assert_eq!(
                                bounds(&inset.scene),
                                expected,
                                "bounds drifted for mode {mode:?} flip {flipped} gap {gap} steps {steps} t {time}"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn inset_changes_with_mode_and_flip() {
        let mut sim = make_sim();
        let attract = build_inset(&sim);
        assert_eq!(label_texts(&attract.scene), vec!["N", "S"]);
        // Attracting gap: field lines cross from N to S inside the window.
        let attract_lines = attract
            .scene
            .lines
            .iter()
            .filter(|l| l.color == COLOR_FIELD_LINE)
            .count();
        assert!(attract_lines > 0, "attract inset has field lines");
        let attract_dots = attract
            .scene
            .spheres
            .iter()
            .filter(|s| s.color == COLOR_FIELD_DOT)
            .count();
        assert!(attract_dots > 0, "attract inset has flux dots");

        sim.trigger_action("flip_right").expect("flip");
        let repel = build_inset(&sim);
        assert_eq!(repel.caption, CAPTION_REPEL);
        assert_eq!(label_texts(&repel.scene), vec!["N", "N"]);
        assert_ne!(repel.scene, attract.scene, "flip must change the inset");
        assert!(
            repel
                .scene
                .lines
                .iter()
                .filter(|l| l.color == COLOR_FIELD_LINE)
                .count()
                > 0
        );

        sim.trigger_action("mode_single").expect("single");
        let single = build_inset(&sim);
        assert_eq!(single.caption, CAPTION_SINGLE);
        assert_eq!(label_texts(&single.scene), vec!["N", "S"]);
        assert_ne!(single.scene, repel.scene);
        assert_ne!(single.scene, attract.scene);
        // Single magnet: both halves are visible with their full width.
        assert_eq!(
            single
                .scene
                .polygons
                .iter()
                .filter(|p| p.color == COLOR_N)
                .count(),
            5,
            "N half: four side faces + outer end cap"
        );
        assert_eq!(
            single
                .scene
                .polygons
                .iter()
                .filter(|p| p.color == COLOR_S)
                .count(),
            5,
            "S half: four side faces + outer end cap"
        );
    }

    #[test]
    fn inset_shows_repel_bend_out_in_the_gap() {
        // z heights where inset field-line segments cross the middle of the
        // close-up (local x = 0).
        let crossing_heights = |scene: &Scene3D| -> Vec<f32> {
            let mut heights = Vec::new();
            for line in scene.lines.iter().filter(|l| l.color == COLOR_FIELD_LINE) {
                let (a, b) = (line.from, line.to);
                let side_a = a.x;
                let side_b = b.x;
                if side_a * side_b <= 0.0 && (side_b - side_a).abs() > 1e-6 {
                    let t = -side_a / (side_b - side_a);
                    heights.push(a.z + t * (b.z - a.z));
                }
            }
            heights
        };

        // Attracting pair: several gap-crossing lines pass through the middle
        // at magnet mid-height.
        let attract = build_inset(&make_sim());
        let mid_z = (MAGNET_MID_Z as f32 - PAIR_FOCUS_Z) * INSET_SCALE;
        let attract_crossings = crossing_heights(&attract.scene);
        let near_mid = attract_crossings
            .iter()
            .filter(|z| (**z - mid_z).abs() < 2.0)
            .count();
        assert!(
            near_mid >= 4,
            "attracting lines should cross the gap near magnet height: {attract_crossings:?}"
        );

        // Repelling pair after settling: the gap opens in the middle — no
        // field line crosses local x = 0, and lines bend to the top/bottom.
        let mut sim = make_sim();
        sim.trigger_action("flip_right").expect("flip");
        for _ in 0..30 {
            sim.step(0.05);
        }
        let repel = build_inset(&sim);
        let repel_crossings = crossing_heights(&repel.scene);
        assert!(
            repel_crossings.is_empty(),
            "repelled field lines must bend away from the gap centre: {repel_crossings:?}"
        );
        let repel_top = repel
            .scene
            .lines
            .iter()
            .filter(|l| l.color == COLOR_FIELD_LINE)
            .flat_map(|l| [l.from, l.to])
            .map(|p| p.z.abs())
            .fold(0.0_f32, f32::max);
        assert!(
            repel_top > 3.5,
            "repelled field lines should bend toward the top/bottom of the inset: {repel_top}"
        );
    }

    #[test]
    fn inset_is_finite_for_all_states_and_non_finite_time() {
        for mode in [Mode::Pair, Mode::Single] {
            for flipped in [false, true] {
                for gap in [2.0, 3.5, 5.0] {
                    let mut sim = make_sim();
                    if mode == Mode::Single {
                        sim.trigger_action("mode_single").expect("single");
                    }
                    if flipped {
                        sim.trigger_action("flip_right").expect("flip");
                    }
                    sim.param_set_mut().set("gap", gap).expect("gap");
                    for time in [0.0, 0.05, 0.45, 2.2, f64::NAN, f64::INFINITY] {
                        sim.time = time;
                        let inset = build_inset(&sim);
                        assert_eq!(inset.title, INSET_TITLE);
                        assert_eq!(anchor_centers(&inset.scene).len(), 6);
                        assert_scene_finite(&inset.scene, "inset");
                        assert_inside_anchors(&inset.scene, "inset");
                    }
                }
            }
        }
    }

    #[test]
    fn inset_flux_dots_match_the_main_scene_and_advance_with_time() {
        let mut sim = make_sim();
        // Default attracting pair: main scene has only vertical field lines.
        for time in [0.0, 0.35, 1.1] {
            sim.time = time;
            let output = sim.output();
            let main_scene = &output.scene;
            let inset = output.inset.expect("inset present");
            let view = ViewTransform::new(INSET_SCALE, -0.5, PAIR_FOCUS_Z);
            let main_dots: Vec<Vec3> = main_scene
                .spheres
                .iter()
                .filter(|s| s.color == COLOR_FIELD_DOT)
                .map(|s| s.center)
                .collect();
            let inset_dots: Vec<Vec3> = inset
                .scene
                .spheres
                .iter()
                .filter(|s| s.color == COLOR_FIELD_DOT)
                .map(|s| s.center)
                .collect();
            assert!(!inset_dots.is_empty(), "inset dots at t={time}");
            for dot in &inset_dots {
                // Map the inset dot back to world space and find its main dot.
                let world_x = f64::from(dot.x) / f64::from(INSET_SCALE) + f64::from(view.focus_x);
                let world_z = f64::from(dot.z) / f64::from(INSET_SCALE) + f64::from(view.focus_z);
                assert!(
                    main_dots.iter().any(|m| {
                        (f64::from(m.x) - world_x).abs() < 1e-3
                            && (f64::from(m.z) - world_z).abs() < 1e-3
                    }),
                    "inset dot at {dot:?} has no main-scene counterpart at t={time}"
                );
                assert!(dot.is_finite());
            }
        }

        // Dots move with time while the inset field lines stay put.
        sim.time = 0.0;
        let first = build_inset(&sim);
        sim.time = 0.3;
        let later = build_inset(&sim);
        let first_lines: Vec<_> = first
            .scene
            .lines
            .iter()
            .filter(|l| l.color == COLOR_FIELD_LINE)
            .collect();
        let later_lines: Vec<_> = later
            .scene
            .lines
            .iter()
            .filter(|l| l.color == COLOR_FIELD_LINE)
            .collect();
        assert_eq!(first_lines, later_lines, "field lines are static");
        let dots_at = |scene: &Scene3D| -> Vec<Vec3> {
            scene
                .spheres
                .iter()
                .filter(|s| s.color == COLOR_FIELD_DOT)
                .map(|s| s.center)
                .collect()
        };
        assert_ne!(dots_at(&first.scene), dots_at(&later.scene), "dots move");
    }
}
