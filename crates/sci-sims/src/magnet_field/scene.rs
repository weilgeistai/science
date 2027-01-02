//! Main 3D scene of the magnet field simulation.
//!
//! [`add_scene`] is a pure function of the model state: it draws the 3D bar
//! magnets (N red / S blue halves with `"N"` / `"S"` labels), the traced field
//! lines with moving yellow flux dots, the compass needles aligned with `B`,
//! the attract/repel force arrows (pair mode) and the ground contact shadows.
//! The helpers that draw magnets, field lines and dots are shared with the
//! inset close-up via [`ViewTransform`].

use sci_core::{Label, Line, Polygon, Rgba, Scene3D, Shadow, Sphere, Vec3};

use super::{
    Charge, HORIZONTAL_DOTS_PER_LINE, LEFT_MAGNET_X, MAGNET_HALF_DEPTH, MAGNET_HEIGHT,
    MAGNET_LENGTH, MAGNET_MID_Z, Magnet, MagnetFieldSim, Mode, STATUS_ATTRACT, STATUS_REPEL,
    STATUS_SINGLE, VERTICAL_DOTS_PER_LINE, charges_for, dot_position, field_xz,
    horizontal_field_lines, vertical_field_lines,
};

// ---- Styling ----
/// N pole (red).
pub(crate) const COLOR_N: Rgba = Rgba::rgb(239, 68, 68);
/// S pole (blue).
pub(crate) const COLOR_S: Rgba = Rgba::rgb(59, 130, 246);
/// Pale cyan field lines (alpha 140).
pub(crate) const COLOR_FIELD_LINE: Rgba = Rgba::with_alpha(165, 243, 252, 140);
/// Bright yellow flux dots.
pub(crate) const COLOR_FIELD_DOT: Rgba = Rgba::rgb(253, 224, 71);
/// Amber force arrows and their heads.
pub(crate) const COLOR_FORCE: Rgba = Rgba::rgb(251, 191, 36);
/// Compass needle N half (red).
pub(crate) const COLOR_COMPASS_N: Rgba = Rgba::rgb(239, 68, 68);
/// Compass needle S half (dark blue).
pub(crate) const COLOR_COMPASS_S: Rgba = Rgba::rgb(30, 64, 175);
/// Compass pivot.
pub(crate) const COLOR_COMPASS_PIVOT: Rgba = Rgba::rgb(203, 213, 225);
/// Main text (title, hints).
pub(crate) const COLOR_TEXT: Rgba = Rgba::rgb(241, 245, 249);
/// `"N"` labels.
pub(crate) const COLOR_LABEL_N: Rgba = Rgba::rgb(254, 202, 202);
/// `"S"` labels.
pub(crate) const COLOR_LABEL_S: Rgba = Rgba::rgb(191, 219, 254);
/// Force-arrow label.
const COLOR_FORCE_LABEL: Rgba = Rgba::rgb(254, 240, 138);

// ---- Sizes ----
/// Field-line stroke width (0.06–0.08 per the spec).
pub(crate) const FIELD_LINE_WIDTH: f32 = 0.07;
/// Flux-dot radius.
pub(crate) const FIELD_DOT_RADIUS: f32 = 0.12;
/// Force arrow shaft width.
pub(crate) const FORCE_ARROW_WIDTH: f32 = 0.16;
/// Force arrow head length.
pub(crate) const FORCE_HEAD_LEN: f32 = 0.32;
/// Force arrow head half width.
pub(crate) const FORCE_HEAD_HALF_W: f32 = 0.17;
/// Clearance between the magnet faces / centre and the force arrows.
const ARROW_MARGIN: f32 = 0.15;
/// Half length of the compass needle's coloured halves (total length 0.9).
pub(crate) const COMPASS_NEEDLE_HALF: f32 = 0.45;
/// Compass needle stroke width.
pub(crate) const COMPASS_NEEDLE_WIDTH: f32 = 0.14;
/// Compass pivot sphere radius.
pub(crate) const COMPASS_PIVOT_RADIUS: f32 = 0.16;
/// Label anchored above each magnet half.
pub(crate) const MAGNET_LABEL_Z: f64 = MAGNET_HEIGHT + 0.55;
/// Main-scene label sizes.
pub(crate) const MAGNET_LABEL_SIZE: f32 = 10.0;
const TITLE_LABEL_SIZE: f32 = 11.0;
const STATUS_LABEL_SIZE: f32 = 10.5;
const HINT_LABEL_SIZE: f32 = 9.2;
const FORCE_LABEL_SIZE: f32 = 9.5;
/// A magnet half must show at least this width in the inset to get a label.
pub(crate) const MIN_HALF_LABEL_WIDTH: f64 = 0.7;

// ---- Label text (pinned copy) ----
pub(crate) const LABEL_TITLE: &str = "磁铁与磁场 (magnets and magnetic field)";
pub(crate) const LABEL_FIELD_LINES_HINT: &str = "磁感线：从 N 极出发，回到 S 极 (field lines)";
pub(crate) const LABEL_COMPASS_HINT: &str = "小磁针 N 极指向磁场方向 (compass)";
pub(crate) const LABEL_ATTRACT: &str = "吸引力 (attraction)";
pub(crate) const LABEL_REPEL: &str = "排斥力 (repulsion)";

// ---- Label placement ----
const TITLE_Z: f32 = 9.4;
const STATUS_Z: f32 = 8.4;
const FIELD_HINT_Z: f32 = 7.4;
const COMPASS_HINT_Z: f32 = 6.6;
const FORCE_LABEL_Z: f32 = 2.6;

// ---- Compass positions (three needles; z ≈ 4.3–4.8) ----
pub(crate) const PAIR_COMPASSES: [(f32, f32, f32); 3] =
    [(-4.0, 0.0, 4.4), (-0.5, 0.0, 4.8), (3.0, 0.0, 4.4)];
pub(crate) const SINGLE_COMPASSES: [(f32, f32, f32); 3] =
    [(-4.2, 0.0, 4.4), (0.0, 0.0, 4.8), (4.2, 0.0, 4.4)];

// ---- Ground shadows ----
pub(crate) const SHADOW_RADIUS_X: f32 = 2.4;
pub(crate) const SHADOW_RADIUS_Y: f32 = 1.1;
pub(crate) const SHADOW_ALPHA: u8 = 90;

/// World-to-view transform shared by the main scene (identity) and the inset
/// close-up (uniform scale about a focus point in the xz plane).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ViewTransform {
    pub(crate) scale: f32,
    pub(crate) focus_x: f32,
    pub(crate) focus_z: f32,
}

impl ViewTransform {
    pub(crate) const IDENTITY: Self = Self {
        scale: 1.0,
        focus_x: 0.0,
        focus_z: 0.0,
    };

    pub(crate) const fn new(scale: f32, focus_x: f32, focus_z: f32) -> Self {
        Self {
            scale,
            focus_x,
            focus_z,
        }
    }

    /// Maps a world point into view space; non-finite inputs map to the origin.
    pub(crate) fn point(&self, x: f64, y: f64, z: f64) -> Vec3 {
        if !x.is_finite() || !y.is_finite() || !z.is_finite() {
            return Vec3::ZERO;
        }
        let scale = if self.scale.is_finite() {
            self.scale.clamp(0.01, 64.0)
        } else {
            1.0
        };
        Vec3::new(
            (x as f32 - self.focus_x) * scale,
            y as f32 * scale,
            (z as f32 - self.focus_z) * scale,
        )
    }
}

fn push_polygon(scene: &mut Scene3D, corners: Vec<Vec3>, color: Rgba) {
    if corners.len() < 3 || !corners.iter().all(|corner| corner.is_finite()) {
        return;
    }
    scene.polygons.push(Polygon { corners, color });
}

fn push_quad(scene: &mut Scene3D, corners: [Vec3; 4], color: Rgba) {
    push_polygon(scene, corners.to_vec(), color);
}

/// Draws the visible span `x_min..=x_max` of a bar magnet as a 3D box split
/// into its red N and blue S halves (no internal face at the half boundary).
/// Both visible ends are capped, so a clipped inset still shows clear end
/// faces.
pub(crate) fn push_magnet_box(
    scene: &mut Scene3D,
    magnet: &Magnet,
    x_min: f64,
    x_max: f64,
    view: ViewTransform,
) {
    let start = magnet.x_left.max(x_min);
    let end = magnet.x_right().min(x_max);
    if !start.is_finite() || !end.is_finite() || end - start <= 1e-6 {
        return;
    }
    let center = magnet.center_x();
    let left_color = if magnet.n_left { COLOR_N } else { COLOR_S };
    let right_color = if magnet.n_left { COLOR_S } else { COLOR_N };
    let mut pieces: Vec<(f64, f64, Rgba)> = Vec::with_capacity(2);
    if start < center {
        let piece_end = end.min(center);
        if piece_end - start > 1e-6 {
            pieces.push((start, piece_end, left_color));
        }
    }
    if end > center {
        let piece_start = start.max(center);
        if end - piece_start > 1e-6 {
            pieces.push((piece_start, end, right_color));
        }
    }
    let half_depth = MAGNET_HALF_DEPTH;
    let height = MAGNET_HEIGHT;
    let last_piece = pieces.len().saturating_sub(1);
    for (piece_index, &(x0, x1, color)) in pieces.iter().enumerate() {
        let px = |x: f64, y: f64, z: f64| view.point(x, y, z);
        // Top (+z) and bottom (−z) faces.
        push_quad(
            scene,
            [
                px(x0, -half_depth, height),
                px(x1, -half_depth, height),
                px(x1, half_depth, height),
                px(x0, half_depth, height),
            ],
            color,
        );
        push_quad(
            scene,
            [
                px(x0, -half_depth, 0.0),
                px(x0, half_depth, 0.0),
                px(x1, half_depth, 0.0),
                px(x1, -half_depth, 0.0),
            ],
            color,
        );
        // Front (−y) and back (+y) faces.
        push_quad(
            scene,
            [
                px(x0, -half_depth, 0.0),
                px(x1, -half_depth, 0.0),
                px(x1, -half_depth, height),
                px(x0, -half_depth, height),
            ],
            color,
        );
        push_quad(
            scene,
            [
                px(x0, half_depth, 0.0),
                px(x0, half_depth, height),
                px(x1, half_depth, height),
                px(x1, half_depth, 0.0),
            ],
            color,
        );
        // Outer end caps only: never an internal face between the two halves.
        if piece_index == 0 {
            push_quad(
                scene,
                [
                    px(x0, -half_depth, 0.0),
                    px(x0, -half_depth, height),
                    px(x0, half_depth, height),
                    px(x0, half_depth, 0.0),
                ],
                color,
            );
        }
        if piece_index == last_piece {
            push_quad(
                scene,
                [
                    px(x1, -half_depth, 0.0),
                    px(x1, half_depth, 0.0),
                    px(x1, half_depth, height),
                    px(x1, -half_depth, height),
                ],
                color,
            );
        }
    }
}

/// Pushes `"N"` / `"S"` labels above every magnet half that is sufficiently
/// visible in `x_min..=x_max`.
pub(crate) fn push_magnet_labels(
    scene: &mut Scene3D,
    magnet: &Magnet,
    x_min: f64,
    x_max: f64,
    view: ViewTransform,
    label_size: f32,
    min_half_width: f64,
) {
    let center = magnet.center_x();
    let halves = [(magnet.x_left, center), (center, magnet.x_right())];
    for (half_start, half_end) in halves {
        let visible_start = half_start.max(x_min);
        let visible_end = half_end.min(x_max);
        if !visible_start.is_finite()
            || !visible_end.is_finite()
            || visible_end - visible_start < min_half_width
        {
            continue;
        }
        let x_mid = (visible_start + visible_end) * 0.5;
        let is_n = magnet.half_is_n(x_mid);
        scene.labels.push(Label {
            at: view.point(x_mid, 0.0, MAGNET_LABEL_Z),
            text: if is_n { "N" } else { "S" },
            color: if is_n { COLOR_LABEL_N } else { COLOR_LABEL_S },
            size: label_size,
        });
    }
}

/// One field-line segment (pale cyan, width 0.07, alpha 140).
pub(crate) fn push_field_segment(scene: &mut Scene3D, from: Vec3, to: Vec3) {
    if !from.is_finite() || !to.is_finite() {
        return;
    }
    scene.lines.push(Line {
        from,
        to,
        color: COLOR_FIELD_LINE,
        width: FIELD_LINE_WIDTH,
        dashed: false,
    });
}

/// One moving yellow flux dot (radius 0.12).
pub(crate) fn push_field_dot(scene: &mut Scene3D, center: Vec3) {
    if !center.is_finite() {
        return;
    }
    scene.spheres.push(Sphere {
        center,
        radius: FIELD_DOT_RADIUS,
        color: COLOR_FIELD_DOT,
    });
}

fn push_vertical_lines(scene: &mut Scene3D, sim: &MagnetFieldSim, magnets: &[Magnet]) {
    let view = ViewTransform::IDENTITY;
    for line in vertical_field_lines(magnets) {
        for pair in line.points.windows(2) {
            push_field_segment(
                scene,
                view.point(pair[0][0], 0.0, pair[0][1]),
                view.point(pair[1][0], 0.0, pair[1][1]),
            );
        }
        for index in 0..VERTICAL_DOTS_PER_LINE {
            if let Some(point) = dot_position(&line.points, sim.time, index, VERTICAL_DOTS_PER_LINE)
            {
                push_field_dot(scene, view.point(point[0], 0.0, point[1]));
            }
        }
    }
}

fn push_horizontal_lines(scene: &mut Scene3D, sim: &MagnetFieldSim, magnets: &[Magnet]) {
    for line in horizontal_field_lines(magnets) {
        for pair in line.points.windows(2) {
            push_field_segment(
                scene,
                Vec3::new(pair[0][0] as f32, pair[0][1] as f32, MAGNET_MID_Z as f32),
                Vec3::new(pair[1][0] as f32, pair[1][1] as f32, MAGNET_MID_Z as f32),
            );
        }
        for index in 0..HORIZONTAL_DOTS_PER_LINE {
            if let Some(point) =
                dot_position(&line.points, sim.time, index, HORIZONTAL_DOTS_PER_LINE)
            {
                push_field_dot(
                    scene,
                    Vec3::new(point[0] as f32, point[1] as f32, MAGNET_MID_Z as f32),
                );
            }
        }
    }
}

/// Normalized field direction `(B_x, B_z)` at `(x, z)`; falls back to `+x`.
pub(crate) fn compass_direction(charges: &[Charge], x: f64, z: f64) -> (f64, f64) {
    let (bx, bz) = field_xz(charges, x, z);
    let len = bx.hypot(bz);
    if len.is_finite() && len > 1e-12 {
        (bx / len, bz / len)
    } else {
        (1.0, 0.0)
    }
}

fn compass_positions(mode: Mode) -> [(f32, f32, f32); 3] {
    match mode {
        Mode::Pair => PAIR_COMPASSES,
        Mode::Single => SINGLE_COMPASSES,
    }
}

/// Pushes one compass: grey pivot sphere plus a red N half pointing along
/// `dir` and a dark-blue S half pointing the opposite way (total length 0.9).
pub(crate) fn push_compass(scene: &mut Scene3D, center: Vec3, dir: (f64, f64)) {
    if !center.is_finite() {
        return;
    }
    scene.spheres.push(Sphere {
        center,
        radius: COMPASS_PIVOT_RADIUS,
        color: COLOR_COMPASS_PIVOT,
    });
    let len = dir.0.hypot(dir.1);
    let (ux, uz) = if len.is_finite() && len > 1e-12 {
        (dir.0 / len, dir.1 / len)
    } else {
        (1.0, 0.0)
    };
    let half = f64::from(COMPASS_NEEDLE_HALF);
    let n_end = Vec3::new(
        center.x + (ux * half) as f32,
        center.y,
        center.z + (uz * half) as f32,
    );
    let s_end = Vec3::new(
        center.x - (ux * half) as f32,
        center.y,
        center.z - (uz * half) as f32,
    );
    if !n_end.is_finite() || !s_end.is_finite() {
        return;
    }
    scene.lines.push(Line {
        from: center,
        to: n_end,
        color: COLOR_COMPASS_N,
        width: COMPASS_NEEDLE_WIDTH,
        dashed: false,
    });
    scene.lines.push(Line {
        from: center,
        to: s_end,
        color: COLOR_COMPASS_S,
        width: COMPASS_NEEDLE_WIDTH,
        dashed: false,
    });
}

fn add_compasses(sim: &MagnetFieldSim, charges: &[Charge], scene: &mut Scene3D) {
    for (x, y, z) in compass_positions(sim.mode) {
        let dir = compass_direction(charges, f64::from(x), f64::from(z));
        push_compass(scene, Vec3::new(x, y, z), dir);
    }
}

/// Tail/tip of the two force arrows between the facing magnet faces.
/// Attracting arrows point toward each other; repelling arrows point away.
pub(crate) fn force_arrow_shafts(attract: bool, actual_gap: f64) -> [(Vec3, Vec3); 2] {
    let left_face = (LEFT_MAGNET_X + MAGNET_LENGTH) as f32;
    let gap = if actual_gap.is_finite() {
        actual_gap.clamp(2.0, 6.5) as f32
    } else {
        3.0
    };
    let right_face = left_face + gap;
    let mid = (left_face + right_face) * 0.5;
    let z = MAGNET_MID_Z as f32;
    let left_tail = Vec3::new(left_face + ARROW_MARGIN, 0.0, z);
    let left_tip = Vec3::new(mid - ARROW_MARGIN, 0.0, z);
    let right_tail = Vec3::new(right_face - ARROW_MARGIN, 0.0, z);
    let right_tip = Vec3::new(mid + ARROW_MARGIN, 0.0, z);
    if attract {
        [(left_tail, left_tip), (right_tail, right_tip)]
    } else {
        [(left_tip, left_tail), (right_tip, right_tail)]
    }
}

/// Arrow from `tail` to `tip`: amber shaft plus a triangular head at the tip.
pub(crate) fn push_arrow(scene: &mut Scene3D, tail: Vec3, tip: Vec3) {
    if !tail.is_finite() || !tip.is_finite() {
        return;
    }
    scene.lines.push(Line {
        from: tail,
        to: tip,
        color: COLOR_FORCE,
        width: FORCE_ARROW_WIDTH,
        dashed: false,
    });
    let dx = tip.x - tail.x;
    let dz = tip.z - tail.z;
    let len = dx.hypot(dz);
    if !len.is_finite() || len <= 1e-6 {
        return;
    }
    let ux = dx / len;
    let uz = dz / len;
    let base = Vec3::new(
        tip.x - ux * FORCE_HEAD_LEN,
        0.0,
        tip.z - uz * FORCE_HEAD_LEN,
    );
    let px = -uz * FORCE_HEAD_HALF_W;
    let pz = ux * FORCE_HEAD_HALF_W;
    push_polygon(
        scene,
        vec![
            tip,
            Vec3::new(base.x + px, 0.0, base.z + pz),
            Vec3::new(base.x - px, 0.0, base.z - pz),
        ],
        COLOR_FORCE,
    );
}

fn add_shadows(scene: &mut Scene3D, magnets: &[Magnet]) {
    for magnet in magnets {
        scene.shadows.push(Shadow {
            center: Vec3::new(magnet.center_x() as f32, 0.0, 0.0),
            radius_x: SHADOW_RADIUS_X,
            radius_y: SHADOW_RADIUS_Y,
            alpha: SHADOW_ALPHA,
        });
    }
}

fn add_pair_overlay(sim: &MagnetFieldSim, magnets: &[Magnet], scene: &mut Scene3D) {
    let attract = !sim.flip_right;
    for (tail, tip) in force_arrow_shafts(attract, sim.actual_gap()) {
        push_arrow(scene, tail, tip);
    }
    if magnets.len() >= 2 {
        let mid_x = ((magnets[0].x_right() + magnets[1].x_left) * 0.5) as f32;
        scene.labels.push(Label {
            at: Vec3::new(mid_x, 0.0, FORCE_LABEL_Z),
            text: if attract { LABEL_ATTRACT } else { LABEL_REPEL },
            color: COLOR_FORCE_LABEL,
            size: FORCE_LABEL_SIZE,
        });
    }
}

fn add_labels(sim: &MagnetFieldSim, scene: &mut Scene3D) {
    let status = match sim.mode {
        Mode::Single => STATUS_SINGLE,
        Mode::Pair if sim.flip_right => STATUS_REPEL,
        Mode::Pair => STATUS_ATTRACT,
    };
    scene.labels.push(Label {
        at: Vec3::new(0.0, 0.0, TITLE_Z),
        text: LABEL_TITLE,
        color: COLOR_TEXT,
        size: TITLE_LABEL_SIZE,
    });
    scene.labels.push(Label {
        at: Vec3::new(0.0, 0.0, STATUS_Z),
        text: status,
        color: COLOR_TEXT,
        size: STATUS_LABEL_SIZE,
    });
    scene.labels.push(Label {
        at: Vec3::new(0.0, 0.0, FIELD_HINT_Z),
        text: LABEL_FIELD_LINES_HINT,
        color: COLOR_TEXT,
        size: HINT_LABEL_SIZE,
    });
    scene.labels.push(Label {
        at: Vec3::new(0.0, 0.0, COMPASS_HINT_Z),
        text: LABEL_COMPASS_HINT,
        color: COLOR_TEXT,
        size: HINT_LABEL_SIZE,
    });
}

/// Fills the main magnet field scene (pure read of `sim`).
pub(crate) fn add_scene(sim: &MagnetFieldSim, scene: &mut Scene3D) {
    let view = ViewTransform::IDENTITY;
    let magnets = sim.magnets();
    let charges = charges_for(&magnets);
    add_shadows(scene, &magnets);
    for magnet in &magnets {
        push_magnet_box(scene, magnet, magnet.x_left, magnet.x_right(), view);
        push_magnet_labels(
            scene,
            magnet,
            magnet.x_left,
            magnet.x_right(),
            view,
            MAGNET_LABEL_SIZE,
            0.0,
        );
    }
    push_vertical_lines(scene, sim, &magnets);
    if sim.mode == Mode::Single {
        push_horizontal_lines(scene, sim, &magnets);
    }
    add_compasses(sim, &charges, scene);
    if sim.mode == Mode::Pair {
        add_pair_overlay(sim, &magnets, scene);
    }
    add_labels(sim, scene);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::magnet_field::{MAGNET_DEPTH, Mode, charges_for};
    use sci_core::Simulation;

    fn make_sim() -> MagnetFieldSim {
        let mut sim = MagnetFieldSim::new();
        sim.reset(5);
        sim
    }

    fn scene_of(sim: &MagnetFieldSim) -> Scene3D {
        let mut scene = Scene3D::default();
        add_scene(sim, &mut scene);
        scene
    }

    fn has_label(scene: &Scene3D, text: &str) -> bool {
        scene.labels.iter().any(|label| label.text == text)
    }

    fn field_lines(scene: &Scene3D) -> Vec<&Line> {
        scene
            .lines
            .iter()
            .filter(|line| line.color == COLOR_FIELD_LINE && line.width == FIELD_LINE_WIDTH)
            .collect()
    }

    fn field_dots(scene: &Scene3D) -> Vec<&Sphere> {
        scene
            .spheres
            .iter()
            .filter(|sphere| sphere.color == COLOR_FIELD_DOT)
            .collect()
    }

    fn compass_red_lines(scene: &Scene3D) -> Vec<&Line> {
        scene
            .lines
            .iter()
            .filter(|line| line.color == COLOR_COMPASS_N)
            .collect()
    }

    fn compass_blue_lines(scene: &Scene3D) -> Vec<&Line> {
        scene
            .lines
            .iter()
            .filter(|line| line.color == COLOR_COMPASS_S)
            .collect()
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
            assert!(
                shadow.radius_x.is_finite() && shadow.radius_x > 0.0,
                "{context}: bad shadow radius_x"
            );
            assert!(
                shadow.radius_y.is_finite() && shadow.radius_y > 0.0,
                "{context}: bad shadow radius_y"
            );
        }
    }

    /// Squared distance from `p` to segment `a`–`b` in the xz plane.
    fn dist_to_segment_3d(p: Vec3, a: Vec3, b: Vec3) -> f32 {
        let ab = b - a;
        let len2 = ab.x * ab.x + ab.y * ab.y + ab.z * ab.z;
        let t = if len2 > 1e-12 {
            let ap = p - a;
            ((ap.x * ab.x + ap.y * ab.y + ap.z * ab.z) / len2).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let closest = a + ab * t;
        (p - closest).length()
    }

    #[test]
    fn pair_scene_draws_magnets_labels_shadows_and_compasses() {
        let mut sim = make_sim();
        let scene = scene_of(&sim);

        // Pinned labels: title, attract status, field-line hint, compass hint.
        for text in [
            "磁铁与磁场 (magnets and magnetic field)",
            "异名磁极相吸 (unlike poles attract)",
            "磁感线：从 N 极出发，回到 S 极 (field lines)",
            "小磁针 N 极指向磁场方向 (compass)",
            "吸引力 (attraction)",
        ] {
            assert!(has_label(&scene, text), "missing label {text}");
        }
        assert!(!has_label(&scene, "一块条形磁铁 (bar magnet)"));
        assert!(!has_label(&scene, "同名磁极相斥 (like poles repel)"));
        assert!(!has_label(&scene, "排斥力 (repulsion)"));
        let n_labels = scene.labels.iter().filter(|l| l.text == "N").count();
        let s_labels = scene.labels.iter().filter(|l| l.text == "S").count();
        assert_eq!((n_labels, s_labels), (2, 2));
        for label in scene.labels.iter().filter(|l| l.text == "N") {
            assert_eq!(label.color, COLOR_LABEL_N);
            assert!((label.at.z - MAGNET_LABEL_Z as f32).abs() < 1e-4);
        }
        for label in scene.labels.iter().filter(|l| l.text == "S") {
            assert_eq!(label.color, COLOR_LABEL_S);
        }

        // Two 3D bar magnets: each half = 4 side faces + 1 outer end face.
        let n_polys: Vec<&Polygon> = scene
            .polygons
            .iter()
            .filter(|poly| poly.color == COLOR_N)
            .collect();
        let s_polys: Vec<&Polygon> = scene
            .polygons
            .iter()
            .filter(|poly| poly.color == COLOR_S)
            .collect();
        assert_eq!(n_polys.len(), 10, "two N halves × 5 faces");
        assert_eq!(s_polys.len(), 10, "two S halves × 5 faces");
        let force_heads: Vec<&Polygon> = scene
            .polygons
            .iter()
            .filter(|poly| poly.color == COLOR_FORCE)
            .collect();
        assert_eq!(force_heads.len(), 2, "two triangular arrow heads");
        for poly in &force_heads {
            assert_eq!(poly.corners.len(), 3);
        }
        // N halves cover x ∈ [-4, -2] and [3, 5]; S halves [-6, -4] and [1, 3].
        for poly in &n_polys {
            for corner in &poly.corners {
                let in_left = (-4.0..=-2.0).contains(&corner.x);
                let in_right = (3.0..=5.0).contains(&corner.x);
                assert!(in_left || in_right, "N corner x {} in wrong half", corner.x);
                assert!(corner.y.abs() <= MAGNET_HALF_DEPTH as f32 + 1e-4);
                assert!((-1e-4..=MAGNET_HEIGHT as f32 + 1e-4).contains(&corner.z));
            }
        }
        for poly in &s_polys {
            for corner in &poly.corners {
                let in_left = (-6.0..=-4.0).contains(&corner.x);
                let in_right = (1.0..=3.0).contains(&corner.x);
                assert!(in_left || in_right, "S corner x {} in wrong half", corner.x);
            }
        }
        // Full 3D extent: depth 1.4 and height 1.6 with bottom at z = 0.
        let max_y = scene
            .polygons
            .iter()
            .flat_map(|p| p.corners.iter())
            .map(|c| c.y.abs())
            .fold(0.0_f32, f32::max);
        assert!((max_y - (MAGNET_DEPTH as f32 * 0.5)).abs() < 1e-4);
        let min_z = scene
            .polygons
            .iter()
            .flat_map(|p| p.corners.iter())
            .map(|c| c.z)
            .fold(f32::INFINITY, f32::min);
        let max_z = scene
            .polygons
            .iter()
            .filter(|p| p.color == COLOR_N || p.color == COLOR_S)
            .flat_map(|p| p.corners.iter())
            .map(|c| c.z)
            .fold(f32::NEG_INFINITY, f32::max);
        assert!(min_z.abs() < 1e-4, "magnets rest on ground z=0: {min_z}");
        assert!((max_z - MAGNET_HEIGHT as f32).abs() < 1e-4);

        // Ground contact shadows (alpha 90), following the magnet centres.
        assert_eq!(scene.shadows.len(), 2);
        let shadows = &scene.shadows;
        assert_eq!(shadows[0].alpha, 90);
        assert_eq!(shadows[1].alpha, 90);
        assert!((shadows[0].center.x + 4.0).abs() < 1e-4);
        assert!((shadows[1].center.x - 3.0).abs() < 1e-4);
        for shadow in shadows {
            assert_eq!(shadow.center.y, 0.0);
            assert_eq!(shadow.center.z, 0.0);
            assert!((shadow.radius_x - 2.4).abs() < 1e-6);
            assert!((shadow.radius_y - 1.1).abs() < 1e-6);
        }

        // Three compass pivots above the magnets.
        let pivots: Vec<&Sphere> = scene
            .spheres
            .iter()
            .filter(|s| s.color == COLOR_COMPASS_PIVOT)
            .collect();
        assert_eq!(pivots.len(), 3);
        for (x, y, z) in PAIR_COMPASSES {
            assert!(
                pivots
                    .iter()
                    .any(|s| (s.center - Vec3::new(x, y, z)).length() < 1e-6),
                "missing compass at ({x}, {y}, {z})"
            );
        }
        assert!(pivots.iter().all(|s| (4.3..=4.8).contains(&s.center.z)));
        assert_scene_finite(&scene, "pair scene");

        // Shadows follow the gap parameter, the flip slide and single mode.
        sim.param_set_mut().set("gap", 4.5).expect("gap");
        let widened = scene_of(&sim);
        assert_eq!(widened.shadows.len(), 2);
        assert!((widened.shadows[0].center.x + 4.0).abs() < 1e-4);
        assert!((widened.shadows[1].center.x - 4.5).abs() < 1e-4);
        sim.trigger_action("flip_right").expect("flip");
        for _ in 0..30 {
            sim.step(0.05);
        }
        let slid = scene_of(&sim);
        assert_eq!(slid.shadows.len(), 2);
        assert!((slid.shadows[0].center.x + 4.0).abs() < 1e-4);
        assert!(
            (slid.shadows[1].center.x - 6.0).abs() < 1e-4,
            "right shadow follows the slid magnet: {}",
            slid.shadows[1].center.x
        );
        sim.trigger_action("mode_single").expect("single");
        let single = scene_of(&sim);
        assert_eq!(single.shadows.len(), 1);
        assert!(single.shadows[0].center.x.abs() < 1e-4);
        for shadow in &single.shadows {
            assert_eq!(shadow.alpha, 90);
            assert_eq!(shadow.radius_x, 2.4);
            assert_eq!(shadow.radius_y, 1.1);
        }
    }

    #[test]
    fn single_scene_has_one_magnet_horizontal_loops_and_no_force_arrows() {
        let mut sim = make_sim();
        sim.trigger_action("mode_single").expect("single");
        let scene = scene_of(&sim);

        for text in [
            "磁铁与磁场 (magnets and magnetic field)",
            "一块条形磁铁 (bar magnet)",
            "磁感线：从 N 极出发，回到 S 极 (field lines)",
            "小磁针 N 极指向磁场方向 (compass)",
        ] {
            assert!(has_label(&scene, text), "missing label {text}");
        }
        assert!(!has_label(&scene, "异名磁极相吸 (unlike poles attract)"));
        assert!(!has_label(&scene, "同名磁极相斥 (like poles repel)"));
        assert!(!has_label(&scene, "吸引力 (attraction)"));
        assert!(!has_label(&scene, "排斥力 (repulsion)"));
        let n_labels = scene.labels.iter().filter(|l| l.text == "N").count();
        let s_labels = scene.labels.iter().filter(|l| l.text == "S").count();
        assert_eq!((n_labels, s_labels), (1, 1));

        // One magnet centred on x = 0: S half [-2, 0], N half [0, 2].
        let n_polys: Vec<&Polygon> = scene
            .polygons
            .iter()
            .filter(|poly| poly.color == COLOR_N)
            .collect();
        let s_polys: Vec<&Polygon> = scene
            .polygons
            .iter()
            .filter(|poly| poly.color == COLOR_S)
            .collect();
        assert_eq!(n_polys.len(), 5);
        assert_eq!(s_polys.len(), 5);
        for poly in &n_polys {
            for corner in &poly.corners {
                assert!((0.0..=2.0).contains(&corner.x), "N corner x {}", corner.x);
            }
        }
        for poly in &s_polys {
            for corner in &poly.corners {
                assert!((-2.0..=0.0).contains(&corner.x), "S corner x {}", corner.x);
            }
        }
        // No force arrows in single mode.
        assert!(!scene.lines.iter().any(|l| l.color == COLOR_FORCE));
        assert!(!scene.polygons.iter().any(|p| p.color == COLOR_FORCE));
        assert_eq!(scene.shadows.len(), 1);
        assert!(scene.shadows[0].center.x.abs() < 1e-4);

        // 3 compasses around the magnet.
        let pivots: Vec<&Sphere> = scene
            .spheres
            .iter()
            .filter(|s| s.color == COLOR_COMPASS_PIVOT)
            .collect();
        assert_eq!(pivots.len(), 3);
        for (x, y, z) in SINGLE_COMPASSES {
            assert!(
                pivots
                    .iter()
                    .any(|s| (s.center - Vec3::new(x, y, z)).length() < 1e-6)
            );
        }

        // Vertical lines (10 per magnet) + horizontal xy loops (6) → 16 lines
        // with 3 dots each for vertical and 2 each for horizontal = 42 dots.
        assert_eq!(field_dots(&scene).len(), 10 * 3 + 6 * 2);
        let lines = field_lines(&scene);
        assert!(!lines.is_empty());
        let vertical_segments = lines
            .iter()
            .filter(|l| l.from.y == 0.0 && l.to.y == 0.0)
            .count();
        let horizontal_segments = lines
            .iter()
            .filter(|l| {
                (l.from.z - MAGNET_MID_Z as f32).abs() < 1e-4
                    && (l.to.z - MAGNET_MID_Z as f32).abs() < 1e-4
                    && (l.from.y != 0.0 || l.to.y != 0.0)
            })
            .count();
        assert!(
            vertical_segments > 50,
            "vertical segments {vertical_segments}"
        );
        assert!(
            horizontal_segments > 20,
            "horizontal segments {horizontal_segments}"
        );
        let max_abs_y = lines
            .iter()
            .flat_map(|l| [l.from.y, l.to.y])
            .map(f32::abs)
            .fold(0.0_f32, f32::max);
        assert!(
            max_abs_y > 1.0,
            "horizontal loops wrap around the magnet in y"
        );
        assert_scene_finite(&scene, "single scene");
    }

    #[test]
    fn compass_needles_align_with_the_local_field_and_turn() {
        for single in [false, true] {
            let mut sim = make_sim();
            if single {
                sim.trigger_action("mode_single").expect("single");
            }
            let scene = scene_of(&sim);
            let charges = charges_for(&sim.magnets());
            let pivots: Vec<&Sphere> = scene
                .spheres
                .iter()
                .filter(|s| s.color == COLOR_COMPASS_PIVOT)
                .collect();
            assert_eq!(pivots.len(), 3);
            let reds = compass_red_lines(&scene);
            let blues = compass_blue_lines(&scene);
            assert_eq!(reds.len(), 3);
            assert_eq!(blues.len(), 3);
            for pivot in &pivots {
                let expected = compass_direction(
                    &charges,
                    f64::from(pivot.center.x),
                    f64::from(pivot.center.z),
                );
                let expected = Vec3::new(expected.0 as f32, 0.0, expected.1 as f32);
                let red = reds
                    .iter()
                    .find(|l| (l.from - pivot.center).length() < 1e-5)
                    .expect("red half starts at the pivot");
                let blue = blues
                    .iter()
                    .find(|l| (l.from - pivot.center).length() < 1e-5)
                    .expect("blue half starts at the pivot");
                let red_vec = red.to - red.from;
                let blue_vec = blue.to - blue.from;
                assert!((red_vec.length() - COMPASS_NEEDLE_HALF).abs() < 1e-5);
                assert!((blue_vec.length() - COMPASS_NEEDLE_HALF).abs() < 1e-5);
                assert!(
                    red_vec.normalized_or(Vec3::ZERO).dot(expected) > 0.9999,
                    "red N half must point along B"
                );
                assert!(
                    blue_vec.normalized_or(Vec3::ZERO).dot(expected) < -0.9999,
                    "blue S half must point opposite to B"
                );
            }
        }

        // Flipping the right magnet turns the compass above the gap: the
        // field there switches from mostly +x to mostly +z.
        let mut sim = make_sim();
        let attract_scene = scene_of(&sim);
        let gap_pivot = Vec3::new(-0.5, 0.0, 4.8);
        let attract_dir = |scene: &Scene3D| -> Vec3 {
            let line = compass_red_lines(scene)
                .into_iter()
                .find(|l| (l.from - gap_pivot).length() < 1e-5)
                .expect("gap compass");
            (line.to - line.from).normalized_or(Vec3::ZERO)
        };
        let attract = attract_dir(&attract_scene);
        assert!(
            attract.x > 0.9,
            "above the gap field points +x: {attract:?}"
        );

        sim.trigger_action("flip_right").expect("flip");
        let repel_scene = scene_of(&sim);
        let repel = attract_dir(&repel_scene);
        assert!(repel.z > 0.9, "flipped gap field points +z: {repel:?}");
        assert!(
            attract.dot(repel) < 0.5,
            "needle must turn when poles flip: {}",
            attract.dot(repel)
        );

        // Changing the gap also moves the needle direction.
        let mut near = make_sim();
        near.param_set_mut().set("gap", 2.0).expect("gap");
        let mut far = make_sim();
        far.param_set_mut().set("gap", 5.0).expect("gap");
        let right_pivot = Vec3::new(3.0, 0.0, 4.4);
        let dir_at = |sim: &MagnetFieldSim| -> Vec3 {
            let scene = scene_of(sim);
            let line = compass_red_lines(&scene)
                .into_iter()
                .find(|l| (l.from - right_pivot).length() < 1e-5)
                .expect("right compass");
            (line.to - line.from).normalized_or(Vec3::ZERO)
        };
        let dir_near = dir_at(&near);
        let dir_far = dir_at(&far);
        assert!(
            (dir_near - dir_far).length() > 0.02,
            "gap must change the needle direction: {dir_near:?} vs {dir_far:?}"
        );
    }

    #[test]
    fn force_arrows_switch_between_attract_and_repel() {
        let mut sim = make_sim();
        let attract = scene_of(&sim);
        let attract_shafts: Vec<&Line> = attract
            .lines
            .iter()
            .filter(|l| l.color == COLOR_FORCE)
            .collect();
        assert_eq!(attract_shafts.len(), 2);
        for shaft in &attract_shafts {
            assert!((shaft.width - FORCE_ARROW_WIDTH).abs() < 1e-6);
        }
        // Attracting pair: left arrow points right, right arrow points left.
        assert!(attract_shafts[0].to.x > attract_shafts[0].from.x);
        assert!(attract_shafts[1].to.x < attract_shafts[1].from.x);
        assert!(has_label(&attract, "吸引力 (attraction)"));
        assert!(!has_label(&attract, "排斥力 (repulsion)"));
        let expected = force_arrow_shafts(true, 3.0);
        assert!((attract_shafts[0].from - expected[0].0).length() < 1e-5);
        assert!((attract_shafts[0].to - expected[0].1).length() < 1e-5);
        assert!((attract_shafts[1].from - expected[1].0).length() < 1e-5);
        assert!((attract_shafts[1].to - expected[1].1).length() < 1e-5);
        // The arrow label sits between the magnets.
        let force_label = attract
            .labels
            .iter()
            .find(|l| l.text == "吸引力 (attraction)")
            .expect("attraction label");
        assert!(
            (force_label.at.x + 0.5).abs() < 1e-4,
            "label at gap midpoint -0.5: {}",
            force_label.at.x
        );
        assert!((force_label.at.z - FORCE_LABEL_Z).abs() < 1e-4);

        // Flip: repelling arrows point away from each other.
        sim.trigger_action("flip_right").expect("flip");
        let repel = scene_of(&sim);
        let repel_shafts: Vec<&Line> = repel
            .lines
            .iter()
            .filter(|l| l.color == COLOR_FORCE)
            .collect();
        assert_eq!(repel_shafts.len(), 2);
        assert!(repel_shafts[0].to.x < repel_shafts[0].from.x);
        assert!(repel_shafts[1].to.x > repel_shafts[1].from.x);
        assert!(has_label(&repel, "排斥力 (repulsion)"));
        assert!(!has_label(&repel, "吸引力 (attraction)"));
        let expected = force_arrow_shafts(false, 3.0);
        assert!((repel_shafts[0].from - expected[0].0).length() < 1e-5);
        assert!((repel_shafts[0].to - expected[0].1).length() < 1e-5);
        assert!((repel_shafts[1].from - expected[1].0).length() < 1e-5);
        assert!((repel_shafts[1].to - expected[1].1).length() < 1e-5);

        // After the slide settles, the arrows follow the wider actual gap and
        // stay inside the gap between the facing faces.
        for _ in 0..30 {
            sim.step(0.05);
        }
        let settled = scene_of(&sim);
        let settled_shafts: Vec<&Line> = settled
            .lines
            .iter()
            .filter(|l| l.color == COLOR_FORCE)
            .collect();
        assert_eq!(settled_shafts.len(), 2);
        let expected = force_arrow_shafts(false, 4.5);
        assert!((settled_shafts[0].from - expected[0].0).length() < 1e-5);
        assert!((settled_shafts[1].to - expected[1].1).length() < 1e-5);
        let left_face = -2.0_f32;
        let right_face = 2.5_f32;
        for shaft in &settled_shafts {
            for point in [shaft.from, shaft.to] {
                assert!(point.x > left_face && point.x < right_face);
            }
        }
    }

    #[test]
    fn scene_is_deterministic_and_dots_move_along_field_lines() {
        let mut sim = make_sim();
        let first = scene_of(&sim);
        let second = scene_of(&sim);
        assert_eq!(first, second, "scene output is deterministic");

        sim.time = 0.4;
        let later = scene_of(&sim);
        // Static geometry stays identical; only the flux dots move.
        assert_eq!(field_lines(&first).len(), field_lines(&later).len());
        let line_pairs = |scene: &Scene3D| -> Vec<(Vec3, Vec3)> {
            field_lines(scene)
                .into_iter()
                .map(|l| (l.from, l.to))
                .collect()
        };
        assert_eq!(line_pairs(&first), line_pairs(&later));
        assert_eq!(
            first
                .polygons
                .iter()
                .filter(|p| p.color == COLOR_N || p.color == COLOR_S)
                .count(),
            later
                .polygons
                .iter()
                .filter(|p| p.color == COLOR_N || p.color == COLOR_S)
                .count()
        );
        assert_eq!(first.shadows, later.shadows);
        let dots_initial: Vec<Vec3> = field_dots(&first).iter().map(|s| s.center).collect();
        let dots_later: Vec<Vec3> = field_dots(&later).iter().map(|s| s.center).collect();
        assert_eq!(dots_initial.len(), dots_later.len());
        assert_ne!(dots_initial, dots_later, "dots must move with time");

        // Every dot lies on a field-line segment at both times.
        for scene in [&first, &later] {
            let segments = field_lines(scene);
            for dot in field_dots(scene) {
                let nearest = segments
                    .iter()
                    .map(|line| dist_to_segment_3d(dot.center, line.from, line.to))
                    .fold(f32::INFINITY, f32::min);
                assert!(
                    nearest < 0.05,
                    "dot at {:?} is {nearest} from the field lines",
                    dot.center
                );
                assert!((dot.radius - 0.12).abs() < 1e-6);
            }
        }

        // Non-finite time is treated like the initial frame.
        sim.time = f64::NAN;
        let nan_scene = scene_of(&sim);
        let nan_dots: Vec<Vec3> = field_dots(&nan_scene).iter().map(|s| s.center).collect();
        assert_eq!(nan_dots, dots_initial);
        assert_scene_finite(&nan_scene, "NaN time");
        sim.time = f64::INFINITY;
        let inf_scene = scene_of(&sim);
        assert_scene_finite(&inf_scene, "inf time");
    }

    #[test]
    fn all_primitives_are_finite_across_states_and_times() {
        let times = [
            0.0,
            0.07,
            0.5,
            2.4,
            f64::NAN,
            f64::INFINITY,
            f64::NEG_INFINITY,
        ];
        for mode in [Mode::Pair, Mode::Single] {
            for flipped in [false, true] {
                for gap in [2.0, 3.5, 5.0] {
                    for steps in [0, 30] {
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
                        for time in times {
                            probe.time = time;
                            let scene = scene_of(&probe);
                            assert_scene_finite(&scene, "main scene");
                            assert_eq!(
                                scene.shadows.len(),
                                if mode == Mode::Single { 1 } else { 2 }
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn attract_and_repel_draw_different_field_lines() {
        let attract = scene_of(&make_sim());
        let mut sim = make_sim();
        sim.trigger_action("flip_right").expect("flip");
        let repel = scene_of(&sim);
        let attract_lines: Vec<(Vec3, Vec3)> = field_lines(&attract)
            .into_iter()
            .map(|l| (l.from, l.to))
            .collect();
        let repel_lines: Vec<(Vec3, Vec3)> = field_lines(&repel)
            .into_iter()
            .map(|l| (l.from, l.to))
            .collect();
        assert_ne!(attract_lines, repel_lines);
        assert!(attract_lines.len() > 100, "many field segments");
        assert!(repel_lines.len() > 100, "many field segments");
        // Labels status switches and the magnet halves swap colours on the right.
        assert!(has_label(&attract, "异名磁极相吸 (unlike poles attract)"));
        assert!(has_label(&repel, "同名磁极相斥 (like poles repel)"));
        let right_n_corners: Vec<f32> = repel
            .polygons
            .iter()
            .filter(|p| p.color == COLOR_N)
            .flat_map(|p| p.corners.iter())
            .filter(|c| c.x > 0.5)
            .map(|c| c.x)
            .collect();
        assert!(
            right_n_corners.iter().any(|x| (0.5..=2.5).contains(x)),
            "flipped right magnet has its N half on the left"
        );
    }
}
