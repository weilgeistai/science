//! Main 3D scene for the lever & pulley simulation.
//!
//! Lever mode draws a wooden beam on a gray triangular prism fulcrum, tick
//! marks at 1..6 cells on both sides, two orange weights hanging at the fixed
//! left arm (3) and `w` orange weights hanging at the right arm `d`, all
//! tilted by the torque difference. Pulley mode draws a top beam, a fixed
//! pulley on the left (rope over the top, load hanging on the left, free end
//! on the right) and a movable pulley on the right (anchor on the beam, rope
//! under the wheel, load below the wheel, free end pulled upward).

use sci_core::{Label, Line, Polygon, Rgba, Scene3D, Shadow, Sphere, Vec3};

use crate::lever_pulley::{LEFT_ARM, LEFT_WEIGHTS, LeverPulleySim, Mode, right_moment_label};

// ---- Lever geometry ----
const FULCRUM_APEX: Vec3 = Vec3::new(0.0, 0.0, 4.0);
const FULCRUM_HEIGHT: f32 = 4.0;
const FULCRUM_BASE_HALF: f32 = 1.4;
pub(crate) const BEAM_HALF_LENGTH: f32 = 6.0;
const BEAM_WIDTH: f32 = 0.5;
const TICK_TOTAL_LENGTH: f32 = 0.6;
pub(crate) const HANG_DROP: f32 = 0.9;
pub(crate) const WEIGHT_RADIUS: f32 = 0.5;
pub(crate) const WEIGHT_SPACING: f32 = 1.0;
const STRING_WIDTH: f32 = 0.06;
const SHADOW_RADIUS_X: f32 = 2.2;
const SHADOW_RADIUS_Y: f32 = 1.2;
const SHADOW_ALPHA: u8 = 90;

// ---- Pulley geometry ----
const TOP_BEAM_Z: f32 = 10.0;
const TOP_BEAM_X_MIN: f32 = -8.0;
const TOP_BEAM_X_MAX: f32 = 8.0;
const TOP_BEAM_WIDTH: f32 = 0.45;
const FIXED_WHEEL_X: f32 = -4.0;
const FIXED_WHEEL_Z: f32 = 8.3;
const FIXED_LOAD_Z0: f32 = 3.2;
const FIXED_FREE_Z0: f32 = 3.2;
const MOVABLE_WHEEL_X: f32 = 4.0;
const MOVABLE_WHEEL_Z0: f32 = 4.2;
const MOVABLE_ANCHOR_X: f32 = 2.2;
const MOVABLE_FREE_X: f32 = 5.8;
const MOVABLE_FREE_Z0: f32 = 6.0;
const MOVABLE_LOAD_DROP: f32 = 2.5;
pub(crate) const WHEEL_RADIUS: f32 = 0.9;
pub(crate) const WHEEL_SEGMENTS: usize = 16;
pub(crate) const AXLE_RADIUS: f32 = 0.22;
pub(crate) const ARC_SEGMENTS: usize = 12;
pub(crate) const LOAD_RADIUS: f32 = 0.9;
pub(crate) const HAND_RADIUS: f32 = 0.35;
pub(crate) const ROPE_WIDTH: f32 = 0.14;
/// Rope is shifted slightly toward the default camera so it draws over the
/// filled wheel disc.
pub(crate) const ROPE_Y: f32 = -0.08;
const HANGER_WIDTH: f32 = 0.16;
const FORCE_ARROW_WIDTH: f32 = 0.16;
const FORCE_ARROW_OFFSET: f32 = 1.25;

// ---- Inset anchor boxes (half extents x, y, z) ----
pub(crate) const INSET_LEVER_ANCHOR: [f32; 3] = [9.8, 2.0, 4.8];
pub(crate) const INSET_PULLEY_ANCHOR: [f32; 3] = [3.8, 2.0, 5.8];
const ANCHOR_RADIUS: f32 = 0.01;
const ANCHOR_COLOR: Rgba = Rgba::with_alpha(0, 0, 0, 0);

// ---- Colors ----
pub(crate) const COLOR_BEAM: Rgba = Rgba::rgb(161, 98, 48);
pub(crate) const COLOR_TICK: Rgba = Rgba::rgb(230, 180, 124);
pub(crate) const COLOR_FULCRUM: Rgba = Rgba::rgb(100, 116, 139);
pub(crate) const COLOR_FULCRUM_SIDE: Rgba = Rgba::rgb(71, 85, 105);
pub(crate) const COLOR_WEIGHT: Rgba = Rgba::rgb(249, 115, 22);
pub(crate) const COLOR_STRING: Rgba = Rgba::rgb(203, 213, 225);
pub(crate) const COLOR_LABEL: Rgba = Rgba::rgb(241, 245, 249);
pub(crate) const COLOR_LABEL_ACCENT: Rgba = Rgba::rgb(253, 224, 71);
pub(crate) const COLOR_BALANCED: Rgba = Rgba::rgb(74, 222, 128);
pub(crate) const COLOR_TILTED: Rgba = Rgba::rgb(251, 191, 36);
pub(crate) const COLOR_BEAM_PULLEY: Rgba = Rgba::rgb(148, 163, 184);
pub(crate) const COLOR_WHEEL: Rgba = Rgba::rgb(203, 213, 225);
pub(crate) const COLOR_AXLE: Rgba = Rgba::rgb(71, 85, 105);
pub(crate) const COLOR_ROPE: Rgba = Rgba::rgb(222, 184, 135);
pub(crate) const COLOR_LOAD: Rgba = Rgba::rgb(249, 115, 22);
pub(crate) const COLOR_HAND: Rgba = Rgba::rgb(253, 224, 71);
pub(crate) const COLOR_FORCE: Rgba = Rgba::rgb(248, 113, 113);
pub(crate) const COLOR_FORCE_LABEL: Rgba = Rgba::rgb(252, 165, 165);
pub(crate) const COLOR_ARM_DASH: Rgba = Rgba::rgb(56, 189, 248);

/// Key positions of the pulley mode for a given lift rise.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct PulleyPose {
    pub(crate) fixed_wheel: Vec3,
    pub(crate) fixed_load: Vec3,
    pub(crate) fixed_free: Vec3,
    pub(crate) movable_anchor: Vec3,
    pub(crate) movable_wheel: Vec3,
    pub(crate) movable_load: Vec3,
    pub(crate) movable_free: Vec3,
}

/// Computes the main-scene pulley positions for a (sanitized) lift rise.
pub(crate) fn pulley_pose(rise: f32) -> PulleyPose {
    let rise = if rise.is_finite() {
        rise.clamp(0.0, 2.0)
    } else {
        0.0
    };
    let fixed_wheel = Vec3::new(FIXED_WHEEL_X, 0.0, FIXED_WHEEL_Z);
    let fixed_load = Vec3::new(FIXED_WHEEL_X - WHEEL_RADIUS, 0.0, FIXED_LOAD_Z0 + rise);
    let fixed_free = Vec3::new(FIXED_WHEEL_X + WHEEL_RADIUS, 0.0, FIXED_FREE_Z0 - rise);
    let movable_wheel = Vec3::new(MOVABLE_WHEEL_X, 0.0, MOVABLE_WHEEL_Z0 + rise);
    let movable_load = Vec3::new(MOVABLE_WHEEL_X, 0.0, movable_wheel.z - MOVABLE_LOAD_DROP);
    let movable_free = Vec3::new(MOVABLE_FREE_X, 0.0, MOVABLE_FREE_Z0 + 2.0 * rise);
    let movable_anchor = Vec3::new(MOVABLE_ANCHOR_X, 0.0, TOP_BEAM_Z);
    PulleyPose {
        fixed_wheel,
        fixed_load,
        fixed_free,
        movable_anchor,
        movable_wheel,
        movable_load,
        movable_free,
    }
}

/// Adds the main scene for the current mode.
pub(crate) fn add_scene(sim: &LeverPulleySim, scene: &mut Scene3D) {
    match sim.mode {
        Mode::Lever => add_lever_scene(sim, scene),
        Mode::Pulley => add_pulley_scene(sim, scene),
    }
}

/// Point on the lever beam at signed `arm` cells from `pivot`.
pub(crate) fn beam_point(pivot: Vec3, arm: f32, theta: f64, scale: f32) -> Vec3 {
    let theta = if theta.is_finite() { theta } else { 0.0 };
    let (sin_t, cos_t) = theta.sin_cos();
    Vec3::new(
        pivot.x + arm * scale * cos_t as f32,
        pivot.y,
        pivot.z + arm * scale * sin_t as f32,
    )
}

/// Brown beam line from `-BEAM_HALF_LENGTH` to `+BEAM_HALF_LENGTH`.
pub(crate) fn push_beam(scene: &mut Scene3D, pivot: Vec3, theta: f64, scale: f32, width: f32) {
    scene.lines.push(Line {
        from: beam_point(pivot, -BEAM_HALF_LENGTH, theta, scale),
        to: beam_point(pivot, BEAM_HALF_LENGTH, theta, scale),
        color: COLOR_BEAM,
        width,
        dashed: false,
    });
}

/// Gray triangular prism whose base sits `FULCRUM_HEIGHT` below the pivot.
pub(crate) fn push_fulcrum(scene: &mut Scene3D, pivot: Vec3, scale: f32) {
    let base_half = FULCRUM_BASE_HALF * scale;
    let base_z = pivot.z - FULCRUM_HEIGHT * scale;
    let depth = 0.5 * scale;
    let apex = Vec3::new(pivot.x, 0.0, pivot.z);
    let left = Vec3::new(pivot.x - base_half, 0.0, base_z);
    let right = Vec3::new(pivot.x + base_half, 0.0, base_z);
    let at = |point: Vec3, y: f32| Vec3::new(point.x, y, point.z);

    scene.polygons.push(Polygon {
        corners: vec![at(apex, -depth), at(left, -depth), at(right, -depth)],
        color: COLOR_FULCRUM,
    });
    scene.polygons.push(Polygon {
        corners: vec![at(apex, depth), at(right, depth), at(left, depth)],
        color: COLOR_FULCRUM,
    });
    scene.polygons.push(Polygon {
        corners: vec![
            at(apex, -depth),
            at(apex, depth),
            at(left, depth),
            at(left, -depth),
        ],
        color: COLOR_FULCRUM_SIDE,
    });
    scene.polygons.push(Polygon {
        corners: vec![
            at(apex, -depth),
            at(right, -depth),
            at(right, depth),
            at(apex, depth),
        ],
        color: COLOR_FULCRUM_SIDE,
    });
    scene.polygons.push(Polygon {
        corners: vec![
            at(left, -depth),
            at(left, depth),
            at(right, depth),
            at(right, -depth),
        ],
        color: COLOR_FULCRUM_SIDE,
    });
}

/// Tick marks at 1..6 cells on both sides of the pivot.
pub(crate) fn push_ticks(scene: &mut Scene3D, pivot: Vec3, theta: f64, scale: f32, width: f32) {
    let theta = if theta.is_finite() { theta } else { 0.0 };
    let (sin_t, cos_t) = theta.sin_cos();
    let perp = Vec3::new(-sin_t as f32, 0.0, cos_t as f32);
    let half = 0.5 * TICK_TOTAL_LENGTH * scale;
    for arm in 1..=6 {
        for side in [-1.0_f32, 1.0_f32] {
            let base = beam_point(pivot, side * arm as f32, theta, scale);
            scene.lines.push(Line {
                from: base - perp * half,
                to: base + perp * half,
                color: COLOR_TICK,
                width,
                dashed: false,
            });
        }
    }
}

/// Hangs `count` orange weights below the beam at `side * arm`, 0.9 scaled
/// cells below the beam, each tied to the beam by a thin string.
pub(crate) fn push_weights(
    scene: &mut Scene3D,
    pivot: Vec3,
    theta: f64,
    scale: f32,
    side: f32,
    count: usize,
    arm: f32,
) {
    if count == 0 {
        return;
    }
    let attach = beam_point(pivot, side * arm, theta, scale);
    let hang_z = attach.z - HANG_DROP * scale;
    let radius = WEIGHT_RADIUS * scale;
    let beam_bottom = attach.z - 0.5 * BEAM_WIDTH * scale;
    for index in 0..count {
        let offset = (index as f32 - (count as f32 - 1.0) * 0.5) * WEIGHT_SPACING * scale;
        let center = Vec3::new(attach.x + offset, 0.0, hang_z);
        scene.spheres.push(Sphere {
            center,
            radius,
            color: COLOR_WEIGHT,
        });
        scene.lines.push(Line {
            from: Vec3::new(attach.x, 0.0, beam_bottom),
            to: Vec3::new(center.x, 0.0, center.z + radius),
            color: COLOR_STRING,
            width: STRING_WIDTH * scale,
            dashed: false,
        });
    }
}

/// Circle sampled in the xz plane at depth `y`.
pub(crate) fn ring_points(center: Vec3, radius: f32, segments: usize, y: f32) -> Vec<Vec3> {
    if segments < 3 || !radius.is_finite() || radius <= 0.0 {
        return Vec::new();
    }
    (0..segments)
        .map(|k| {
            let angle = k as f32 / segments as f32 * std::f32::consts::TAU;
            Vec3::new(
                center.x + radius * angle.cos(),
                y,
                center.z + radius * angle.sin(),
            )
        })
        .collect()
}

/// Arc polyline in the xz plane at depth `y` (angles in radians).
pub(crate) fn arc_points(
    center: Vec3,
    radius: f32,
    start: f64,
    end: f64,
    segments: usize,
    y: f32,
) -> Vec<Vec3> {
    if segments == 0
        || !radius.is_finite()
        || radius <= 0.0
        || !start.is_finite()
        || !end.is_finite()
    {
        return Vec::new();
    }
    (0..=segments)
        .map(|index| {
            let t = index as f64 / segments as f64;
            let angle = start + (end - start) * t;
            Vec3::new(
                center.x + radius * angle.cos() as f32,
                y,
                center.z + radius * angle.sin() as f32,
            )
        })
        .collect()
}

/// Draws a polyline as rope segments.
pub(crate) fn push_rope(scene: &mut Scene3D, points: &[Vec3], color: Rgba, width: f32) {
    for pair in points.windows(2) {
        scene.lines.push(Line {
            from: pair[0],
            to: pair[1],
            color,
            width,
            dashed: false,
        });
    }
}

/// 16-gon wheel disc plus a small axle sphere in front of the rope.
pub(crate) fn push_wheel(
    scene: &mut Scene3D,
    center: Vec3,
    radius: f32,
    color: Rgba,
    axle_color: Rgba,
) {
    let corners = ring_points(center, radius, WHEEL_SEGMENTS, 0.0);
    if corners.len() >= 3 {
        scene.polygons.push(Polygon { corners, color });
    }
    scene.spheres.push(Sphere {
        center: Vec3::new(center.x, -0.18, center.z),
        radius: AXLE_RADIUS,
        color: axle_color,
    });
}

/// Shaft plus a two-stroke arrow head from `from` to `to` in the xz plane.
pub(crate) fn push_arrow(scene: &mut Scene3D, from: Vec3, to: Vec3, color: Rgba, width: f32) {
    let dx = to.x - from.x;
    let dz = to.z - from.z;
    let length = (dx * dx + dz * dz).sqrt();
    if !length.is_finite() || length <= 1e-6 {
        return;
    }
    let ux = dx / length;
    let uz = dz / length;
    let head = (width * 2.4).max(0.35);
    let spread = head * 0.65;
    let base_x = to.x - ux * head;
    let base_z = to.z - uz * head;
    let perp_x = -uz;
    let perp_z = ux;
    scene.lines.push(Line {
        from,
        to,
        color,
        width,
        dashed: false,
    });
    scene.lines.push(Line {
        from: to,
        to: Vec3::new(base_x + perp_x * spread, to.y, base_z + perp_z * spread),
        color,
        width,
        dashed: false,
    });
    scene.lines.push(Line {
        from: to,
        to: Vec3::new(base_x - perp_x * spread, to.y, base_z - perp_z * spread),
        color,
        width,
        dashed: false,
    });
}

/// Six transparent anchor spheres fixing the inset framing box to `±half_*`.
pub(crate) fn push_anchors(scene: &mut Scene3D, half_x: f32, half_y: f32, half_z: f32) {
    for &x in &[-half_x, half_x] {
        for &z in &[-half_z, half_z] {
            scene.spheres.push(Sphere {
                center: Vec3::new(x, 0.0, z),
                radius: ANCHOR_RADIUS,
                color: ANCHOR_COLOR,
            });
        }
    }
    for &y in &[-half_y, half_y] {
        scene.spheres.push(Sphere {
            center: Vec3::new(0.0, y, 0.0),
            radius: ANCHOR_RADIUS,
            color: ANCHOR_COLOR,
        });
    }
}

fn add_lever_scene(sim: &LeverPulleySim, scene: &mut Scene3D) {
    let theta = sim.tilt();
    let scale = 1.0;
    let weights = sim.right_weights();
    let arm = sim.right_arm() as f32;

    push_fulcrum(scene, FULCRUM_APEX, scale);
    push_beam(scene, FULCRUM_APEX, theta, scale, BEAM_WIDTH);
    push_ticks(scene, FULCRUM_APEX, theta, scale, 0.12);
    push_weights(
        scene,
        FULCRUM_APEX,
        theta,
        scale,
        -1.0,
        LEFT_WEIGHTS,
        LEFT_ARM as f32,
    );
    push_weights(scene, FULCRUM_APEX, theta, scale, 1.0, weights, arm);

    scene.shadows.push(Shadow {
        center: Vec3::new(0.0, 0.0, 0.0),
        radius_x: SHADOW_RADIUS_X,
        radius_y: SHADOW_RADIUS_Y,
        alpha: SHADOW_ALPHA,
    });

    let balance = sim.balance();
    scene.labels.push(Label {
        at: Vec3::new(0.0, 0.0, 8.6),
        text: "杠杆原理 (lever)",
        color: COLOR_LABEL_ACCENT,
        size: 11.5,
    });
    scene.labels.push(Label {
        at: Vec3::new(0.0, 0.0, 7.2),
        text: balance.label(),
        color: if balance == crate::lever_pulley::Balance::Balanced {
            COLOR_BALANCED
        } else {
            COLOR_TILTED
        },
        size: 10.5,
    });
    scene.labels.push(Label {
        at: Vec3::new(-5.6, 0.0, 6.9),
        text: "2 块 × 3 格 = 6",
        color: COLOR_LABEL_ACCENT,
        size: 9.5,
    });
    scene.labels.push(Label {
        at: Vec3::new(5.6, 0.0, 6.9),
        text: right_moment_label(weights, sim.right_arm()),
        color: COLOR_LABEL_ACCENT,
        size: 9.5,
    });
    scene.labels.push(Label {
        at: Vec3::new(2.0, 0.0, 1.3),
        text: "支点 (fulcrum)",
        color: COLOR_LABEL,
        size: 9.5,
    });
    scene.labels.push(Label {
        at: Vec3::new(-7.7, 0.0, 5.2),
        text: "左 (left)",
        color: COLOR_LABEL,
        size: 10.0,
    });
    scene.labels.push(Label {
        at: Vec3::new(7.7, 0.0, 5.2),
        text: "右 (right)",
        color: COLOR_LABEL,
        size: 10.0,
    });
}

fn add_pulley_scene(sim: &LeverPulleySim, scene: &mut Scene3D) {
    let pose = pulley_pose(sim.rise_f32());

    // Top beam.
    scene.lines.push(Line {
        from: Vec3::new(TOP_BEAM_X_MIN, 0.0, TOP_BEAM_Z),
        to: Vec3::new(TOP_BEAM_X_MAX, 0.0, TOP_BEAM_Z),
        color: COLOR_BEAM_PULLEY,
        width: TOP_BEAM_WIDTH,
        dashed: false,
    });

    // Fixed pulley: hanger, wheel, rope over the top, load and free end.
    scene.lines.push(Line {
        from: Vec3::new(FIXED_WHEEL_X, 0.0, TOP_BEAM_Z),
        to: Vec3::new(FIXED_WHEEL_X, 0.0, FIXED_WHEEL_Z + WHEEL_RADIUS),
        color: COLOR_BEAM_PULLEY,
        width: HANGER_WIDTH,
        dashed: false,
    });
    push_wheel(
        scene,
        pose.fixed_wheel,
        WHEEL_RADIUS,
        COLOR_WHEEL,
        COLOR_AXLE,
    );
    let mut fixed_rope = Vec::with_capacity(ARC_SEGMENTS + 3);
    fixed_rope.push(Vec3::new(
        pose.fixed_load.x,
        0.0,
        pose.fixed_load.z + LOAD_RADIUS,
    ));
    fixed_rope.extend(arc_points(
        pose.fixed_wheel,
        WHEEL_RADIUS,
        std::f64::consts::PI,
        0.0,
        ARC_SEGMENTS,
        ROPE_Y,
    ));
    fixed_rope.push(Vec3::new(pose.fixed_free.x, 0.0, pose.fixed_free.z));
    push_rope(scene, &fixed_rope, COLOR_ROPE, ROPE_WIDTH);
    scene.spheres.push(Sphere {
        center: pose.fixed_load,
        radius: LOAD_RADIUS,
        color: COLOR_LOAD,
    });
    scene.spheres.push(Sphere {
        center: pose.fixed_free,
        radius: HAND_RADIUS,
        color: COLOR_HAND,
    });
    let fixed_arrow_x = pose.fixed_free.x + FORCE_ARROW_OFFSET;
    push_arrow(
        scene,
        Vec3::new(fixed_arrow_x, 0.0, pose.fixed_free.z + 0.9),
        Vec3::new(fixed_arrow_x, 0.0, pose.fixed_free.z - 0.7),
        COLOR_FORCE,
        FORCE_ARROW_WIDTH,
    );

    // Movable pulley: anchor knob, wheel, rope under the wheel, load and free
    // end pulled upward.
    scene.spheres.push(Sphere {
        center: pose.movable_anchor,
        radius: AXLE_RADIUS,
        color: COLOR_AXLE,
    });
    push_wheel(
        scene,
        pose.movable_wheel,
        WHEEL_RADIUS,
        COLOR_WHEEL,
        COLOR_AXLE,
    );
    scene.lines.push(Line {
        from: Vec3::new(
            pose.movable_wheel.x,
            0.0,
            pose.movable_wheel.z - WHEEL_RADIUS,
        ),
        to: Vec3::new(pose.movable_load.x, 0.0, pose.movable_load.z + LOAD_RADIUS),
        color: COLOR_STRING,
        width: HANGER_WIDTH,
        dashed: false,
    });
    let mut movable_rope = Vec::with_capacity(ARC_SEGMENTS + 3);
    movable_rope.push(Vec3::new(
        pose.movable_anchor.x,
        ROPE_Y,
        pose.movable_anchor.z,
    ));
    movable_rope.extend(arc_points(
        pose.movable_wheel,
        WHEEL_RADIUS,
        std::f64::consts::PI,
        std::f64::consts::TAU,
        ARC_SEGMENTS,
        ROPE_Y,
    ));
    movable_rope.push(Vec3::new(pose.movable_free.x, 0.0, pose.movable_free.z));
    push_rope(scene, &movable_rope, COLOR_ROPE, ROPE_WIDTH);
    scene.spheres.push(Sphere {
        center: pose.movable_load,
        radius: LOAD_RADIUS,
        color: COLOR_LOAD,
    });
    scene.spheres.push(Sphere {
        center: pose.movable_free,
        radius: HAND_RADIUS,
        color: COLOR_HAND,
    });
    let movable_arrow_x = pose.movable_free.x + FORCE_ARROW_OFFSET;
    push_arrow(
        scene,
        Vec3::new(movable_arrow_x, 0.0, pose.movable_free.z - 0.3),
        Vec3::new(movable_arrow_x, 0.0, pose.movable_free.z + 1.2),
        COLOR_FORCE,
        FORCE_ARROW_WIDTH,
    );

    // Labels.
    scene.labels.push(Label {
        at: Vec3::new(-6.8, 0.0, 9.2),
        text: "定滑轮 (fixed pulley)",
        color: COLOR_LABEL,
        size: 10.0,
    });
    scene.labels.push(Label {
        at: Vec3::new(-7.8, 0.0, 7.8),
        text: "不省力，只改变用力方向",
        color: COLOR_LABEL,
        size: 9.0,
    });
    scene.labels.push(Label {
        at: Vec3::new(fixed_arrow_x, 0.0, pose.fixed_free.z + 1.45),
        text: "F = G",
        color: COLOR_FORCE_LABEL,
        size: 10.5,
    });
    scene.labels.push(Label {
        at: Vec3::new(7.0, 0.0, 9.2),
        text: "动滑轮 (movable pulley)",
        color: COLOR_LABEL,
        size: 10.0,
    });
    scene.labels.push(Label {
        at: Vec3::new(7.8, 0.0, 7.8),
        text: "省一半力，多拉一倍距离",
        color: COLOR_LABEL,
        size: 9.0,
    });
    scene.labels.push(Label {
        at: Vec3::new(movable_arrow_x, 0.0, pose.movable_free.z + 1.75),
        text: "F = G / 2",
        color: COLOR_FORCE_LABEL,
        size: 10.5,
    });
    scene.labels.push(Label {
        at: Vec3::new(pose.fixed_load.x - 1.9, 0.0, pose.fixed_load.z),
        text: "重物 (load)",
        color: COLOR_LABEL,
        size: 9.5,
    });
    scene.labels.push(Label {
        at: Vec3::new(0.0, 0.0, 11.4),
        text: "省力不省功：W = F · s",
        color: COLOR_LABEL_ACCENT,
        size: 10.5,
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lever_pulley::{ACTION_LIFT, ACTION_MODE_PULLEY, PARAM_ARM, PARAM_WEIGHT};
    use sci_core::Simulation;

    fn lever_sim(w: usize, d: usize) -> LeverPulleySim {
        let mut sim = LeverPulleySim::new();
        sim.reset(1);
        sim.param_set_mut().set(PARAM_WEIGHT, w as f64).unwrap();
        sim.param_set_mut().set(PARAM_ARM, d as f64).unwrap();
        sim
    }

    fn pulley_sim_at(rise: f64) -> LeverPulleySim {
        let mut sim = LeverPulleySim::new();
        sim.reset(1);
        sim.trigger_action(ACTION_MODE_PULLEY).unwrap();
        sim.rise = rise;
        sim
    }

    fn beam_line(scene: &Scene3D) -> Line {
        scene
            .lines
            .iter()
            .find(|line| line.color == COLOR_BEAM && !line.dashed)
            .copied()
            .expect("beam line")
    }

    fn polygon_center(polygon: &Polygon) -> Vec3 {
        let count = polygon.corners.len() as f32;
        let mut sum = Vec3::ZERO;
        for corner in &polygon.corners {
            sum = sum + *corner;
        }
        sum * (1.0 / count)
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
        for shadow in &scene.shadows {
            assert!(shadow.center.is_finite(), "{context}: non-finite shadow");
            assert!(
                shadow.radius_x.is_finite() && shadow.radius_x > 0.0,
                "{context}: bad shadow radius_x {}",
                shadow.radius_x
            );
            assert!(
                shadow.radius_y.is_finite() && shadow.radius_y > 0.0,
                "{context}: bad shadow radius_y {}",
                shadow.radius_y
            );
        }
    }

    #[test]
    fn lever_scene_draws_fulcrum_beam_ticks_weights_labels_and_shadow() {
        let sim = lever_sim(1, 6);
        let scene = sim.output().scene;

        let labels: Vec<&str> = scene.labels.iter().map(|label| label.text).collect();
        assert_eq!(labels.len(), 7);
        for expected in [
            "杠杆原理 (lever)",
            "支点 (fulcrum)",
            "左 (left)",
            "右 (right)",
            "2 块 × 3 格 = 6",
            "1 块 × 6 格 = 6",
            "平衡 (balanced)",
        ] {
            assert!(labels.contains(&expected), "missing label {expected}");
        }

        // Default beam is horizontal, half-length 6 at z = 4.
        let beam = beam_line(&scene);
        assert!((beam.from.x + 6.0).abs() < 1e-5);
        assert!((beam.to.x - 6.0).abs() < 1e-5);
        assert!((beam.from.z - 4.0).abs() < 1e-5);
        assert!((beam.to.z - 4.0).abs() < 1e-5);

        // Gray triangular prism fulcrum reaches the ground z = 0 and apex z = 4.
        let fulcrum: Vec<&Polygon> = scene
            .polygons
            .iter()
            .filter(|polygon| polygon.color == COLOR_FULCRUM || polygon.color == COLOR_FULCRUM_SIDE)
            .collect();
        assert!(!fulcrum.is_empty());
        let max_z = fulcrum
            .iter()
            .flat_map(|polygon| polygon.corners.iter())
            .map(|corner| corner.z)
            .fold(f32::NEG_INFINITY, f32::max);
        let min_z = fulcrum
            .iter()
            .flat_map(|polygon| polygon.corners.iter())
            .map(|corner| corner.z)
            .fold(f32::INFINITY, f32::min);
        assert!((max_z - 4.0).abs() < 1e-5, "fulcrum apex {max_z}");
        assert!(min_z.abs() < 1e-5, "fulcrum base {min_z}");

        // 6 tick marks on each side.
        assert_eq!(
            scene
                .lines
                .iter()
                .filter(|line| line.color == COLOR_TICK)
                .count(),
            12
        );

        // Default loads: 2 left weights at -3 cells, 1 right weight at +6 cells.
        let weights: Vec<&Sphere> = scene
            .spheres
            .iter()
            .filter(|sphere| sphere.color == COLOR_WEIGHT)
            .collect();
        assert_eq!(weights.len(), 3);
        for weight in &weights {
            assert!((weight.radius - WEIGHT_RADIUS).abs() < 1e-5);
            assert!((weight.center.z - (4.0 - HANG_DROP)).abs() < 1e-5);
            assert!(weight.center.y.abs() < 1e-6);
        }
        let left_xs: Vec<f32> = weights
            .iter()
            .filter(|weight| weight.center.x < 0.0)
            .map(|weight| weight.center.x)
            .collect();
        assert_eq!(left_xs.len(), 2);
        assert!(left_xs.iter().all(|x| (x + 3.0).abs() <= 0.6));
        let right = weights
            .iter()
            .find(|weight| weight.center.x > 0.0)
            .expect("right weight");
        assert!((right.center.x - 6.0).abs() < 1e-5);
        assert_eq!(
            scene
                .lines
                .iter()
                .filter(|line| line.color == COLOR_STRING)
                .count(),
            3
        );

        // One contact shadow under the fulcrum base.
        assert_eq!(scene.shadows.len(), 1);
        let shadow = scene.shadows[0];
        assert_eq!(shadow.center, Vec3::new(0.0, 0.0, 0.0));
        assert!((shadow.radius_x - 2.2).abs() < 1e-6);
        assert!((shadow.radius_y - 1.2).abs() < 1e-6);
        assert_eq!(shadow.alpha, 90);

        assert_scene_finite(&scene, "lever default");
    }

    #[test]
    fn lever_beam_tilt_and_weight_positions_follow_the_torque_imbalance() {
        // Left sinks: w * d = 3 < 6 => θ = +0.15, right end raises.
        let left = lever_sim(1, 3);
        let scene = left.output().scene;
        let beam = beam_line(&scene);
        let theta = left.tilt() as f32;
        assert!(theta > 0.0);
        assert!((beam.to.z - (4.0 + 6.0 * theta.sin())).abs() < 1e-4);
        assert!((beam.from.z - (4.0 - 6.0 * theta.sin())).abs() < 1e-4);
        assert!(beam.to.z > 4.0 && beam.from.z < 4.0);
        assert!(
            scene
                .labels
                .iter()
                .any(|label| label.text == "左边下沉 (left sinks down)")
        );
        let right_weight = scene
            .spheres
            .iter()
            .find(|sphere| sphere.color == COLOR_WEIGHT && sphere.center.x > 0.0)
            .expect("right weight");
        let attach = beam_point(FULCRUM_APEX, 3.0, left.tilt(), 1.0);
        assert!((right_weight.center.x - attach.x).abs() < 1e-4);
        assert!((right_weight.center.z - (attach.z - HANG_DROP)).abs() < 1e-4);
        // Shadow persists while tilted.
        assert_eq!(scene.shadows.len(), 1);

        // Right sinks: w * d = 12 > 6 => θ = -0.3, right end lowers.
        let right = lever_sim(2, 6);
        let scene = right.output().scene;
        let beam = beam_line(&scene);
        assert!(right.tilt() < 0.0);
        assert!(beam.to.z < 4.0 && beam.from.z > 4.0);
        assert!(
            scene
                .labels
                .iter()
                .any(|label| label.text == "右边下沉 (right sinks down)")
        );
        assert!(
            scene
                .labels
                .iter()
                .any(|label| label.text == "2 块 × 6 格 = 12")
        );
        let weights: Vec<&Sphere> = scene
            .spheres
            .iter()
            .filter(|sphere| sphere.color == COLOR_WEIGHT)
            .collect();
        assert_eq!(weights.len(), 4, "2 left + 2 right");
        let right_weights: Vec<&Sphere> = weights
            .iter()
            .copied()
            .filter(|sphere| sphere.center.x > 0.0)
            .collect();
        assert_eq!(right_weights.len(), 2);
        let attach = beam_point(FULCRUM_APEX, 6.0, right.tilt(), 1.0);
        let mean_x = right_weights
            .iter()
            .map(|sphere| sphere.center.x)
            .sum::<f32>()
            / 2.0;
        let mean_z = right_weights
            .iter()
            .map(|sphere| sphere.center.z)
            .sum::<f32>()
            / 2.0;
        assert!((mean_x - attach.x).abs() < 1e-4);
        assert!((mean_z - (attach.z - HANG_DROP)).abs() < 1e-4);
        // The two right weights sit side by side around the attach point.
        let spread = (right_weights[0].center.x - right_weights[1].center.x).abs();
        assert!((spread - WEIGHT_SPACING).abs() < 1e-4);

        // Balanced again: w = 2, d = 3 => torque 6 => horizontal.
        let balanced = lever_sim(2, 3);
        let scene = balanced.output().scene;
        let beam = beam_line(&scene);
        assert!(balanced.tilt().abs() < 1e-12);
        assert!((beam.from.z - 4.0).abs() < 1e-5);
        assert!((beam.to.z - 4.0).abs() < 1e-5);
        assert!(
            scene
                .labels
                .iter()
                .any(|label| label.text == "平衡 (balanced)")
        );
    }

    #[test]
    fn pulley_scene_shows_both_pulleys_rope_loads_labels_and_no_shadow() {
        let sim = pulley_sim_at(0.0);
        let scene = sim.output().scene;

        let labels: Vec<&str> = scene.labels.iter().map(|label| label.text).collect();
        assert_eq!(labels.len(), 8);
        for expected in [
            "定滑轮 (fixed pulley)",
            "不省力，只改变用力方向",
            "F = G",
            "动滑轮 (movable pulley)",
            "省一半力，多拉一倍距离",
            "F = G / 2",
            "重物 (load)",
            "省力不省功：W = F · s",
        ] {
            assert!(labels.contains(&expected), "missing label {expected}");
        }
        assert!(scene.shadows.is_empty(), "pulley mode has no shadow");

        // Top beam spans x = -8..8 at z = 10.
        let beam = scene
            .lines
            .iter()
            .find(|line| line.color == COLOR_BEAM_PULLEY && (line.from.z - 10.0).abs() < 1e-5)
            .copied()
            .expect("top beam");
        assert!((beam.from.x + 8.0).abs() < 1e-5);
        assert!((beam.to.x - 8.0).abs() < 1e-5);

        // Two 16-gon wheels at the fixed and movable positions.
        let wheels: Vec<&Polygon> = scene
            .polygons
            .iter()
            .filter(|polygon| polygon.color == COLOR_WHEEL)
            .collect();
        assert_eq!(wheels.len(), 2);
        for wheel in &wheels {
            assert_eq!(wheel.corners.len(), WHEEL_SEGMENTS);
        }
        let centers: Vec<Vec3> = wheels.iter().map(|wheel| polygon_center(wheel)).collect();
        let fixed_wheel = centers
            .iter()
            .find(|center| (center.x + 4.0).abs() < 1e-4)
            .expect("fixed wheel");
        assert!((fixed_wheel.z - 8.3).abs() < 1e-4);
        let movable_wheel = centers
            .iter()
            .find(|center| (center.x - 4.0).abs() < 1e-4)
            .expect("movable wheel");
        assert!((movable_wheel.z - 4.2).abs() < 1e-4);
        assert_eq!(
            scene
                .spheres
                .iter()
                .filter(|sphere| sphere.color == COLOR_AXLE)
                .count(),
            3,
            "2 axle spheres + 1 anchor knob"
        );

        // Loads: fixed at (-4.9, 3.2), movable at (4.0, 1.7), radius 0.9.
        let loads: Vec<&Sphere> = scene
            .spheres
            .iter()
            .filter(|sphere| sphere.color == COLOR_LOAD)
            .collect();
        assert_eq!(loads.len(), 2);
        for load in &loads {
            assert!((load.radius - LOAD_RADIUS).abs() < 1e-5);
        }
        let fixed_load = loads
            .iter()
            .find(|load| load.center.x < 0.0)
            .expect("fixed load");
        assert!((fixed_load.center.x + 4.9).abs() < 1e-4);
        assert!((fixed_load.center.z - 3.2).abs() < 1e-4);
        let movable_load = loads
            .iter()
            .find(|load| load.center.x > 0.0)
            .expect("movable load");
        assert!((movable_load.center.x - 4.0).abs() < 1e-4);
        assert!((movable_load.center.z - 1.7).abs() < 1e-4);

        // Two hands (free ends), radius 0.35.
        let hands: Vec<&Sphere> = scene
            .spheres
            .iter()
            .filter(|sphere| sphere.color == COLOR_HAND)
            .collect();
        assert_eq!(hands.len(), 2);
        for hand in &hands {
            assert!((hand.radius - HAND_RADIUS).abs() < 1e-5);
        }

        // Rope polyline segments and two force arrows (3 lines each).
        assert!(
            scene
                .lines
                .iter()
                .filter(|line| line.color == COLOR_ROPE)
                .count()
                >= 20
        );
        assert_eq!(
            scene
                .lines
                .iter()
                .filter(|line| line.color == COLOR_FORCE)
                .count(),
            6
        );
        assert_scene_finite(&scene, "pulley default");
    }

    #[test]
    fn pulley_lift_raises_loads_and_moves_free_ends_one_vs_two_cells() {
        let scene0 = pulley_sim_at(0.0).output().scene;
        let scene2 = pulley_sim_at(2.0).output().scene;

        let loads0: Vec<&Sphere> = scene0
            .spheres
            .iter()
            .filter(|sphere| sphere.color == COLOR_LOAD)
            .collect();
        let loads2: Vec<&Sphere> = scene2
            .spheres
            .iter()
            .filter(|sphere| sphere.color == COLOR_LOAD)
            .collect();
        let fixed_load0 = loads0
            .iter()
            .find(|load| load.center.x < 0.0)
            .expect("fixed load 0");
        let fixed_load2 = loads2
            .iter()
            .find(|load| load.center.x < 0.0)
            .expect("fixed load 2");
        let movable_load0 = loads0
            .iter()
            .find(|load| load.center.x > 0.0)
            .expect("movable load 0");
        let movable_load2 = loads2
            .iter()
            .find(|load| load.center.x > 0.0)
            .expect("movable load 2");
        assert!((fixed_load2.center.z - fixed_load0.center.z - 2.0).abs() < 1e-4);
        assert!((movable_load2.center.z - movable_load0.center.z - 2.0).abs() < 1e-4);

        // Fixed free end drops 2.0 (1×); movable free end rises 4.0 (2×).
        let hands0: Vec<&Sphere> = scene0
            .spheres
            .iter()
            .filter(|sphere| sphere.color == COLOR_HAND)
            .collect();
        let hands2: Vec<&Sphere> = scene2
            .spheres
            .iter()
            .filter(|sphere| sphere.color == COLOR_HAND)
            .collect();
        let fixed_hand0 = hands0
            .iter()
            .find(|hand| hand.center.x < 0.0)
            .expect("fixed hand 0");
        let fixed_hand2 = hands2
            .iter()
            .find(|hand| hand.center.x < 0.0)
            .expect("fixed hand 2");
        let movable_hand0 = hands0
            .iter()
            .find(|hand| hand.center.x > 0.0)
            .expect("movable hand 0");
        let movable_hand2 = hands2
            .iter()
            .find(|hand| hand.center.x > 0.0)
            .expect("movable hand 2");
        let fixed_travel = fixed_hand0.center.z - fixed_hand2.center.z;
        let movable_travel = movable_hand2.center.z - movable_hand0.center.z;
        assert!(
            (fixed_travel - 2.0).abs() < 1e-4,
            "fixed travel {fixed_travel}"
        );
        assert!(
            (movable_travel - 4.0).abs() < 1e-4,
            "movable travel {movable_travel}"
        );
        assert!((movable_travel - 2.0 * fixed_travel).abs() < 1e-4);

        // Fixed wheel stays put; movable wheel rises 2.0 cells (4.2 -> 6.2).
        let wheels0: Vec<Vec3> = scene0
            .polygons
            .iter()
            .filter(|polygon| polygon.color == COLOR_WHEEL)
            .map(polygon_center)
            .collect();
        let wheels2: Vec<Vec3> = scene2
            .polygons
            .iter()
            .filter(|polygon| polygon.color == COLOR_WHEEL)
            .map(polygon_center)
            .collect();
        let fixed0 = wheels0
            .iter()
            .find(|center| center.x < 0.0)
            .expect("fixed wheel 0");
        let fixed2 = wheels2
            .iter()
            .find(|center| center.x < 0.0)
            .expect("fixed wheel 2");
        assert!((fixed0.z - 8.3).abs() < 1e-4 && (fixed2.z - 8.3).abs() < 1e-4);
        let movable0 = wheels0
            .iter()
            .find(|center| center.x > 0.0)
            .expect("movable wheel 0");
        let movable2 = wheels2
            .iter()
            .find(|center| center.x > 0.0)
            .expect("movable wheel 2");
        assert!((movable0.z - 4.2).abs() < 1e-4);
        assert!((movable2.z - 6.2).abs() < 1e-4);

        // Rope geometry changes with the lift.
        let rope0: Vec<Line> = scene0
            .lines
            .iter()
            .filter(|line| line.color == COLOR_ROPE)
            .copied()
            .collect();
        let rope2: Vec<Line> = scene2
            .lines
            .iter()
            .filter(|line| line.color == COLOR_ROPE)
            .copied()
            .collect();
        assert_eq!(rope0.len(), rope2.len());
        assert_ne!(rope0, rope2);
        assert!(scene2.shadows.is_empty());

        // Animation drives the same end state: 40 × 0.05 s = 2.0 s.
        let mut anim = LeverPulleySim::new();
        anim.reset(5);
        anim.trigger_action(ACTION_MODE_PULLEY).unwrap();
        anim.trigger_action(ACTION_LIFT).unwrap();
        for _ in 0..40 {
            anim.step(0.05);
        }
        assert!((anim.rise - 2.0).abs() < 1e-12, "rise {}", anim.rise);
        let scene_anim = anim.output().scene;
        let hand_anim = scene_anim
            .spheres
            .iter()
            .find(|sphere| sphere.color == COLOR_HAND && sphere.center.x < 0.0)
            .expect("fixed hand animated");
        assert!((hand_anim.center.z - fixed_hand2.center.z).abs() < 1e-4);
        assert_eq!(
            scene_anim
                .lines
                .iter()
                .filter(|line| line.color == COLOR_ROPE)
                .count(),
            rope2.len()
        );
    }

    #[test]
    fn scene_primitives_are_finite_across_every_state_and_nan_time() {
        let times = [0.0, 0.37, 12.5, f64::NAN, f64::INFINITY];
        for (w, d) in [(1, 6), (2, 3), (1, 1), (2, 6), (4, 6), (3, 2), (4, 1)] {
            let mut sim = lever_sim(w, d);
            for time in times {
                sim.time = time;
                let output = sim.output();
                assert_scene_finite(&output.scene, "lever main");
                assert_eq!(output.scene.shadows.len(), 1);
            }
        }
        for rise in [0.0, 0.4, 1.0, 2.0, f64::NAN, 99.0] {
            let mut sim = pulley_sim_at(rise);
            for time in times {
                sim.time = time;
                let output = sim.output();
                assert_scene_finite(&output.scene, "pulley main");
                assert!(output.scene.shadows.is_empty());
            }
        }
    }
}
