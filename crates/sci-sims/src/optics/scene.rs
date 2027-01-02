//! Main xz-plane scene of the periscope: ground, brick wall, yellow star
//! object, eye behind the eyepiece, Z-shaped glass tube, two parallel plane
//! mirrors, the law-of-reflection normal and the traced light ray.

use sci_core::{Label, Line, Polygon, Rgba, Scene3D, Shadow, Sphere, Vec3};

use super::{
    EYE_X, EYE_Z, LOWER_MIRROR_X, LOWER_MIRROR_Z, MIRROR_HALF_LENGTH, OBJECT_X, OBJECT_Z,
    PeriscopeSim, RayTrace, TOP_MIRROR_X, TOP_MIRROR_Z, ray_trace,
};

// ---- Geometry ----
const GROUND_X_MIN: f32 = -16.0;
const GROUND_X_MAX: f32 = 10.5;

const WALL_X_MIN: f32 = 2.5;
const WALL_X_MAX: f32 = 4.0;
const WALL_Z_MIN: f32 = 0.0;
const WALL_Z_MAX: f32 = 10.0;
const BRICK_ROWS: usize = 10;
const BRICK_WIDTH: f32 = 0.75;

const OBJECT_RADIUS: f32 = 1.3;

const EYE_RADIUS: f32 = 1.5;
const EYE_SEGMENTS: usize = 16;
const IRIS_RADIUS: f32 = 0.85;
const PUPIL_RADIUS: f32 = 0.4;
const EYE_SEGMENTS_SMALL: usize = 12;

const TUBE_X_MIN: f32 = -2.4;
const TUBE_X_MAX: f32 = 2.4;
const TUBE_Z_MIN: f32 = 2.0;
const TUBE_Z_MAX: f32 = 18.0;
const TOP_BOX_X_MIN: f32 = -4.5;
const TOP_BOX_X_MAX: f32 = 2.4;
const TOP_BOX_Z_MIN: f32 = 14.4;
const TOP_BOX_Z_MAX: f32 = 17.6;
const BOTTOM_BOX_X_MIN: f32 = -2.4;
const BOTTOM_BOX_X_MAX: f32 = 4.5;
const BOTTOM_BOX_Z_MIN: f32 = 2.9;
const BOTTOM_BOX_Z_MAX: f32 = 6.1;

const MIRROR_WIDTH: f32 = 0.45;
const MIRROR_BACK_OFFSET: f32 = 0.26;
const MIRROR_BACK_WIDTH: f32 = 0.12;
const NORMAL_HALF_LENGTH: f32 = 1.8;
const NORMAL_WIDTH: f32 = 0.1;

const RAY_WIDTH: f32 = 0.28;
const PULSE_RADIUS: f32 = 0.28;
const PULSE_PERIOD_SECS: f64 = 2.4;
const HIT_GLINT_RADIUS: f32 = 0.16;
const BLOCKED_RADIUS: f32 = 0.25;

// ---- Styling ----
const COLOR_GROUND: Rgba = Rgba::rgb(100, 116, 139);
const COLOR_BRICK: Rgba = Rgba::rgb(180, 72, 62);
const COLOR_BRICK_SEAM: Rgba = Rgba::rgb(120, 44, 38);
const COLOR_BRICK_EDGE: Rgba = Rgba::rgb(90, 34, 30);
const COLOR_BRICK_LABEL: Rgba = Rgba::rgb(254, 202, 202);
pub(crate) const COLOR_OBJECT: Rgba = Rgba::rgb(253, 224, 71);
const COLOR_OBJECT_LABEL: Rgba = Rgba::rgb(254, 240, 138);
const COLOR_EYE_WHITE: Rgba = Rgba::rgb(241, 245, 249);
const COLOR_IRIS: Rgba = Rgba::rgb(59, 130, 246);
const COLOR_PUPIL: Rgba = Rgba::rgb(15, 23, 42);
const COLOR_GLASS_FILL: Rgba = Rgba::with_alpha(148, 197, 231, 44);
const COLOR_GLASS_LINE: Rgba = Rgba::rgb(148, 197, 231);
const COLOR_MIRROR: Rgba = Rgba::rgb(203, 213, 225);
const COLOR_MIRROR_BACK: Rgba = Rgba::rgb(71, 85, 105);
const COLOR_NORMAL: Rgba = Rgba::rgb(148, 163, 184);
const COLOR_TEXT: Rgba = Rgba::rgb(226, 232, 240);
const COLOR_LIGHT: Rgba = Rgba::rgb(253, 224, 71);
const COLOR_PULSE: Rgba = Rgba::rgb(255, 251, 235);
const COLOR_GLINT: Rgba = Rgba::rgb(255, 255, 255);
const COLOR_BLOCKED: Rgba = Rgba::rgb(239, 68, 68);
const COLOR_BLOCKED_LABEL: Rgba = Rgba::rgb(248, 113, 113);

/// Ground line, wall, object, eye, tube, mirrors, normal, ray and labels.
pub(crate) fn add_scene(sim: &PeriscopeSim, scene: &mut Scene3D) {
    let theta_deg = sim.angle();
    let trace = ray_trace(theta_deg);
    add_ground(scene);
    add_wall(scene);
    // Contact shadow under the brick wall standing on the ground (z = 0).
    scene.shadows.push(Shadow {
        center: Vec3::new((WALL_X_MIN + WALL_X_MAX) * 0.5, 0.0, 0.0),
        radius_x: (WALL_X_MAX - WALL_X_MIN) * 0.5 + 0.6,
        radius_y: 1.8,
        alpha: 90,
    });
    add_object(scene);
    add_eye(scene);
    add_tube(scene);
    add_mirrors(scene, theta_deg);
    add_normal_line(scene, theta_deg);
    add_ray(scene, sim.time, &trace);
    add_status(scene, &trace);
}

/// Points of a regular polygon ring in the xz plane.
pub(crate) fn ring_points(center: Vec3, radius: f32, segments: usize, phase: f32) -> Vec<Vec3> {
    if segments == 0 {
        return Vec::new();
    }
    (0..segments)
        .map(|k| {
            let angle = phase + k as f32 / segments as f32 * std::f32::consts::TAU;
            Vec3::new(
                center.x + radius * angle.cos(),
                center.y,
                center.z + radius * angle.sin(),
            )
        })
        .collect()
}

/// Pushes a convex-safe star (8 spikes + centre disk) in the xz plane.
pub(crate) fn push_star(scene: &mut Scene3D, center: Vec3, radius: f32, color: Rgba) {
    if !radius.is_finite() || radius <= 0.0 {
        return;
    }
    let inner = radius * 0.42;
    let spikes = 8usize;
    let half_sector = std::f32::consts::PI / spikes as f32;
    for k in 0..spikes {
        let angle = -std::f32::consts::FRAC_PI_2 + k as f32 * std::f32::consts::TAU / spikes as f32;
        let tip = Vec3::new(
            center.x + radius * angle.cos(),
            center.y,
            center.z + radius * angle.sin(),
        );
        let left_angle = angle - half_sector;
        let right_angle = angle + half_sector;
        let left = Vec3::new(
            center.x + inner * left_angle.cos(),
            center.y,
            center.z + inner * left_angle.sin(),
        );
        let right = Vec3::new(
            center.x + inner * right_angle.cos(),
            center.y,
            center.z + inner * right_angle.sin(),
        );
        scene.polygons.push(Polygon {
            corners: vec![left, tip, right],
            color,
        });
    }
    scene.polygons.push(Polygon {
        corners: ring_points(center, radius * 0.5, 12, 0.0),
        color,
    });
}

/// Horizontal ground line at z = 0.
fn add_ground(scene: &mut Scene3D) {
    scene.lines.push(Line {
        from: Vec3::new(GROUND_X_MIN, 0.0, 0.0),
        to: Vec3::new(GROUND_X_MAX, 0.0, 0.0),
        color: COLOR_GROUND,
        width: 0.12,
        dashed: false,
    });
}

/// Brick wall blocking the direct line of sight; seams stagger each row.
fn add_wall(scene: &mut Scene3D) {
    scene.polygons.push(Polygon {
        corners: vec![
            Vec3::new(WALL_X_MIN, 0.0, WALL_Z_MIN),
            Vec3::new(WALL_X_MAX, 0.0, WALL_Z_MIN),
            Vec3::new(WALL_X_MAX, 0.0, WALL_Z_MAX),
            Vec3::new(WALL_X_MIN, 0.0, WALL_Z_MAX),
        ],
        color: COLOR_BRICK,
    });
    let row_height = (WALL_Z_MAX - WALL_Z_MIN) / BRICK_ROWS as f32;
    for row in 1..BRICK_ROWS {
        let z = WALL_Z_MIN + row as f32 * row_height;
        scene.lines.push(Line {
            from: Vec3::new(WALL_X_MIN, 0.0, z),
            to: Vec3::new(WALL_X_MAX, 0.0, z),
            color: COLOR_BRICK_SEAM,
            width: 0.08,
            dashed: false,
        });
    }
    for row in 0..BRICK_ROWS {
        let z0 = WALL_Z_MIN + row as f32 * row_height;
        let z1 = z0 + row_height;
        let offset = if row % 2 == 0 { 0.0 } else { BRICK_WIDTH * 0.5 };
        let mut x = WALL_X_MIN + offset;
        while x < WALL_X_MAX - 1e-3 {
            if x > WALL_X_MIN + 1e-3 {
                scene.lines.push(Line {
                    from: Vec3::new(x, 0.0, z0),
                    to: Vec3::new(x, 0.0, z1),
                    color: COLOR_BRICK_SEAM,
                    width: 0.08,
                    dashed: false,
                });
            }
            x += BRICK_WIDTH;
        }
    }
    let edges = [
        (WALL_X_MIN, WALL_Z_MIN, WALL_X_MAX, WALL_Z_MIN),
        (WALL_X_MAX, WALL_Z_MIN, WALL_X_MAX, WALL_Z_MAX),
        (WALL_X_MAX, WALL_Z_MAX, WALL_X_MIN, WALL_Z_MAX),
        (WALL_X_MIN, WALL_Z_MAX, WALL_X_MIN, WALL_Z_MIN),
    ];
    for (x0, z0, x1, z1) in edges {
        scene.lines.push(Line {
            from: Vec3::new(x0, 0.0, z0),
            to: Vec3::new(x1, 0.0, z1),
            color: COLOR_BRICK_EDGE,
            width: 0.12,
            dashed: false,
        });
    }
    scene.labels.push(Label {
        at: Vec3::new((WALL_X_MIN + WALL_X_MAX) * 0.5, 0.0, WALL_Z_MAX + 0.8),
        text: "墙 (wall)",
        color: COLOR_BRICK_LABEL,
        size: 10.0,
    });
}

/// Yellow star object on the left, in front of the top entrance.
fn add_object(scene: &mut Scene3D) {
    let center = Vec3::new(OBJECT_X as f32, 0.0, OBJECT_Z as f32);
    push_star(scene, center, OBJECT_RADIUS, COLOR_OBJECT);
    scene.labels.push(Label {
        at: Vec3::new(OBJECT_X as f32, 0.0, 13.5),
        text: "物体 (object)",
        color: COLOR_OBJECT_LABEL,
        size: 10.0,
    });
}

/// White eyeball with a blue iris and dark pupil behind the eyepiece.
fn add_eye(scene: &mut Scene3D) {
    let center = Vec3::new(EYE_X as f32, 0.0, EYE_Z as f32);
    scene.polygons.push(Polygon {
        corners: ring_points(center, EYE_RADIUS, EYE_SEGMENTS, 0.0),
        color: COLOR_EYE_WHITE,
    });
    scene.polygons.push(Polygon {
        corners: ring_points(center, IRIS_RADIUS, EYE_SEGMENTS_SMALL, 0.0),
        color: COLOR_IRIS,
    });
    scene.polygons.push(Polygon {
        corners: ring_points(center, PUPIL_RADIUS, EYE_SEGMENTS_SMALL, 0.0),
        color: COLOR_PUPIL,
    });
    scene.labels.push(Label {
        at: Vec3::new(EYE_X as f32, 0.0, EYE_Z as f32 + 2.4),
        text: "眼睛 (eye)",
        color: COLOR_TEXT,
        size: 10.0,
    });
}

/// Z-shaped glass tube: three translucent fills and an open outline.
fn add_tube(scene: &mut Scene3D) {
    let rect = |x0: f32, x1: f32, z0: f32, z1: f32| Polygon {
        corners: vec![
            Vec3::new(x0, 0.0, z0),
            Vec3::new(x1, 0.0, z0),
            Vec3::new(x1, 0.0, z1),
            Vec3::new(x0, 0.0, z1),
        ],
        color: COLOR_GLASS_FILL,
    };
    scene
        .polygons
        .push(rect(TUBE_X_MIN, TUBE_X_MAX, TUBE_Z_MIN, TUBE_Z_MAX));
    scene.polygons.push(rect(
        TOP_BOX_X_MIN,
        TOP_BOX_X_MAX,
        TOP_BOX_Z_MIN,
        TOP_BOX_Z_MAX,
    ));
    scene.polygons.push(rect(
        BOTTOM_BOX_X_MIN,
        BOTTOM_BOX_X_MAX,
        BOTTOM_BOX_Z_MIN,
        BOTTOM_BOX_Z_MAX,
    ));

    // Boundary of the union with the top entrance (x = -4.5) and the bottom
    // eyepiece (x = 4.5) left open.
    let segments = [
        (TUBE_X_MIN, TUBE_Z_MIN, TUBE_X_MAX, TUBE_Z_MIN),
        (TUBE_X_MAX, TUBE_Z_MIN, TUBE_X_MAX, BOTTOM_BOX_Z_MIN),
        (
            TUBE_X_MAX,
            BOTTOM_BOX_Z_MIN,
            BOTTOM_BOX_X_MAX,
            BOTTOM_BOX_Z_MIN,
        ),
        (
            BOTTOM_BOX_X_MAX,
            BOTTOM_BOX_Z_MAX,
            TUBE_X_MAX,
            BOTTOM_BOX_Z_MAX,
        ),
        (TUBE_X_MAX, BOTTOM_BOX_Z_MAX, TUBE_X_MAX, TUBE_Z_MAX),
        (TUBE_X_MAX, TUBE_Z_MAX, TUBE_X_MIN, TUBE_Z_MAX),
        (TUBE_X_MIN, TUBE_Z_MAX, TUBE_X_MIN, TOP_BOX_Z_MAX),
        (TUBE_X_MIN, TOP_BOX_Z_MAX, TOP_BOX_X_MIN, TOP_BOX_Z_MAX),
        (TOP_BOX_X_MIN, TOP_BOX_Z_MIN, TUBE_X_MIN, TOP_BOX_Z_MIN),
        (TUBE_X_MIN, TOP_BOX_Z_MIN, TUBE_X_MIN, TUBE_Z_MIN),
    ];
    for (x0, z0, x1, z1) in segments {
        scene.lines.push(Line {
            from: Vec3::new(x0, 0.0, z0),
            to: Vec3::new(x1, 0.0, z1),
            color: COLOR_GLASS_LINE,
            width: 0.18,
            dashed: false,
        });
    }
}

/// Two parallel plane mirrors: a thick silver stroke with a dark back edge.
fn add_mirrors(scene: &mut Scene3D, theta_deg: f64) {
    let theta = theta_deg.to_radians();
    let (sin_t, cos_t) = theta.sin_cos();
    let mirror_dir = Vec3::new(cos_t as f32, 0.0, -sin_t as f32);
    let normal = Vec3::new(sin_t as f32, 0.0, cos_t as f32);
    let half = MIRROR_HALF_LENGTH as f32;
    let back = normal * MIRROR_BACK_OFFSET;

    for (cx, cz) in [
        (TOP_MIRROR_X, TOP_MIRROR_Z),
        (LOWER_MIRROR_X, LOWER_MIRROR_Z),
    ] {
        let center = Vec3::new(cx as f32, 0.0, cz as f32);
        let delta = mirror_dir * half;
        let from = center - delta;
        let to = center + delta;
        scene.lines.push(Line {
            from,
            to,
            color: COLOR_MIRROR,
            width: MIRROR_WIDTH,
            dashed: false,
        });
        scene.lines.push(Line {
            from: from + back,
            to: to + back,
            color: COLOR_MIRROR_BACK,
            width: MIRROR_BACK_WIDTH,
            dashed: false,
        });
    }
    scene.labels.push(Label {
        at: Vec3::new(3.2, 0.0, 17.4),
        text: "上镜 (top mirror)",
        color: COLOR_TEXT,
        size: 10.0,
    });
    scene.labels.push(Label {
        at: Vec3::new(-3.6, 0.0, 4.5),
        text: "下镜 (bottom mirror)",
        color: COLOR_TEXT,
        size: 10.0,
    });
}

/// Dashed normal through the top mirror centre plus the reflection-law label.
fn add_normal_line(scene: &mut Scene3D, theta_deg: f64) {
    let theta = theta_deg.to_radians();
    let (sin_t, cos_t) = theta.sin_cos();
    let center = Vec3::new(TOP_MIRROR_X as f32, 0.0, TOP_MIRROR_Z as f32);
    let offset = Vec3::new(
        sin_t as f32 * NORMAL_HALF_LENGTH,
        0.0,
        cos_t as f32 * NORMAL_HALF_LENGTH,
    );
    scene.lines.push(Line {
        from: center - offset,
        to: center + offset,
        color: COLOR_NORMAL,
        width: NORMAL_WIDTH,
        dashed: true,
    });
    scene.labels.push(Label {
        at: Vec3::new(-1.0, 0.0, 19.4),
        text: "入射角 = 反射角 (law of reflection)",
        color: COLOR_TEXT,
        size: 10.0,
    });
}

/// Looping white-yellow pulse position along the polyline, by arc length.
fn pulse_position(path: &[Vec3], time: f64) -> Option<Vec3> {
    if path.len() < 2 {
        return None;
    }
    let mut total = 0.0_f64;
    for pair in path.windows(2) {
        let dx = (pair[1].x - pair[0].x) as f64;
        let dy = (pair[1].y - pair[0].y) as f64;
        let dz = (pair[1].z - pair[0].z) as f64;
        total += (dx * dx + dy * dy + dz * dz).sqrt();
    }
    if !total.is_finite() || total <= 1e-9 {
        return None;
    }
    let time = if time.is_finite() { time } else { 0.0 };
    let phase = (time / PULSE_PERIOD_SECS).rem_euclid(1.0);
    let mut remaining = phase * total;
    for (index, pair) in path.windows(2).enumerate() {
        let dx = (pair[1].x - pair[0].x) as f64;
        let dy = (pair[1].y - pair[0].y) as f64;
        let dz = (pair[1].z - pair[0].z) as f64;
        let len = (dx * dx + dy * dy + dz * dz).sqrt();
        if remaining <= len || index + 2 == path.len() {
            let frac = if len > 1e-12 {
                (remaining / len).clamp(0.0, 1.0)
            } else {
                0.0
            };
            return Some(Vec3::new(
                (pair[0].x as f64 + frac * dx) as f32,
                (pair[0].y as f64 + frac * dy) as f32,
                (pair[0].z as f64 + frac * dz) as f32,
            ));
        }
        remaining -= len;
    }
    path.last().copied()
}

/// Glowing yellow ray polyline, reflection glint and moving light pulse.
fn add_ray(scene: &mut Scene3D, time: f64, trace: &RayTrace) {
    for pair in trace.path.windows(2) {
        scene.lines.push(Line {
            from: pair[0],
            to: pair[1],
            color: COLOR_LIGHT,
            width: RAY_WIDTH,
            dashed: false,
        });
    }
    if let Some(hit) = trace.hit_lower {
        scene.spheres.push(Sphere {
            center: hit,
            radius: HIT_GLINT_RADIUS,
            color: COLOR_GLINT,
        });
    }
    if let Some(position) = pulse_position(&trace.path, time) {
        scene.spheres.push(Sphere {
            center: position,
            radius: PULSE_RADIUS,
            color: COLOR_PULSE,
        });
    }
}

/// Visible label beside the eye, or a red block dot and label at the end.
fn add_status(scene: &mut Scene3D, trace: &RayTrace) {
    if trace.reaches_eye {
        scene.labels.push(Label {
            at: Vec3::new(EYE_X as f32, 0.0, EYE_Z as f32 - 2.6),
            text: "看到物体！(visible)",
            color: COLOR_LIGHT,
            size: 10.5,
        });
    } else if let Some(end) = trace.path.last().copied() {
        scene.spheres.push(Sphere {
            center: end,
            radius: BLOCKED_RADIUS,
            color: COLOR_BLOCKED,
        });
        scene.labels.push(Label {
            at: Vec3::new(end.x, 0.0, end.z + 1.3),
            text: "光线被挡住 (blocked)",
            color: COLOR_BLOCKED_LABEL,
            size: 10.0,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::optics::ray_trace;
    use sci_core::Simulation;

    fn sim_at(angle: f64, time: f64) -> PeriscopeSim {
        let mut sim = PeriscopeSim::new();
        sim.param_set_mut().set("mirror_angle", angle).unwrap();
        sim.time = time;
        sim
    }

    fn has_label(scene: &Scene3D, text: &str) -> bool {
        scene.labels.iter().any(|label| label.text == text)
    }

    fn light_lines(scene: &Scene3D) -> Vec<&Line> {
        scene
            .lines
            .iter()
            .filter(|line| line.color == COLOR_LIGHT && line.width == RAY_WIDTH)
            .collect()
    }

    fn bounds(poly: &Polygon) -> (f32, f32, f32, f32) {
        let min_x = poly
            .corners
            .iter()
            .map(|c| c.x)
            .fold(f32::INFINITY, f32::min);
        let max_x = poly
            .corners
            .iter()
            .map(|c| c.x)
            .fold(f32::NEG_INFINITY, f32::max);
        let min_z = poly
            .corners
            .iter()
            .map(|c| c.z)
            .fold(f32::INFINITY, f32::min);
        let max_z = poly
            .corners
            .iter()
            .map(|c| c.z)
            .fold(f32::NEG_INFINITY, f32::max);
        (min_x, max_x, min_z, max_z)
    }

    fn has_rect(scene: &Scene3D, color: Rgba, x0: f32, x1: f32, z0: f32, z1: f32) -> bool {
        scene.polygons.iter().any(|poly| {
            if poly.color != color {
                return false;
            }
            let (min_x, max_x, min_z, max_z) = bounds(poly);
            (min_x - x0).abs() < 1e-4
                && (max_x - x1).abs() < 1e-4
                && (min_z - z0).abs() < 1e-4
                && (max_z - z1).abs() < 1e-4
        })
    }

    fn dist_to_segment(p: Vec3, a: Vec3, b: Vec3) -> f32 {
        let abx = b.x - a.x;
        let abz = b.z - a.z;
        let len2 = abx * abx + abz * abz;
        let t = if len2 > 1e-12 {
            (((p.x - a.x) * abx + (p.z - a.z) * abz) / len2).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let cx = a.x + t * abx;
        let cz = a.z + t * abz;
        ((p.x - cx).powi(2) + (p.z - cz).powi(2)).sqrt()
    }

    fn min_path_distance(p: Vec3, path: &[Vec3]) -> f32 {
        path.windows(2)
            .map(|pair| dist_to_segment(p, pair[0], pair[1]))
            .fold(f32::INFINITY, f32::min)
    }

    fn pulse_spheres(scene: &Scene3D) -> Vec<&Sphere> {
        scene
            .spheres
            .iter()
            .filter(|s| s.color == COLOR_PULSE && s.radius == PULSE_RADIUS)
            .collect()
    }

    fn assert_scene_finite(scene: &Scene3D) {
        for sphere in &scene.spheres {
            assert!(sphere.center.is_finite());
            assert!(sphere.radius.is_finite());
        }
        for line in &scene.lines {
            assert!(line.from.is_finite() && line.to.is_finite());
            assert!(line.width.is_finite());
        }
        for poly in scene.polygons.iter().chain(scene.unlit_polygons.iter()) {
            assert!(poly.corners.len() >= 3);
            for corner in &poly.corners {
                assert!(corner.is_finite());
            }
        }
        for label in &scene.labels {
            assert!(label.at.is_finite());
            assert!(label.size.is_finite());
        }
        for image in &scene.images {
            for corner in &image.corners {
                assert!(corner.is_finite());
            }
            assert!(image.opacity.is_finite());
        }
        for shadow in &scene.shadows {
            assert!(shadow.center.is_finite());
            assert!(shadow.radius_x.is_finite());
            assert!(shadow.radius_y.is_finite());
        }
    }

    #[test]
    fn scene_has_periscope_mirrors_walls_and_labels() {
        let scene = PeriscopeSim::new().output().scene;

        for text in [
            "上镜 (top mirror)",
            "下镜 (bottom mirror)",
            "物体 (object)",
            "眼睛 (eye)",
            "墙 (wall)",
            "入射角 = 反射角 (law of reflection)",
        ] {
            assert!(has_label(&scene, text), "missing label {text}");
        }

        // Two silver-grey thick mirror lines centred at z = 16 and z = 4.5.
        let mirrors: Vec<&Line> = scene
            .lines
            .iter()
            .filter(|line| line.color == COLOR_MIRROR && line.width == MIRROR_WIDTH)
            .collect();
        assert_eq!(mirrors.len(), 2, "expected two mirror strokes");
        let mut centers: Vec<(f32, f32)> = mirrors
            .iter()
            .map(|line| {
                assert!(line.from.is_finite() && line.to.is_finite());
                let len =
                    ((line.to.x - line.from.x).powi(2) + (line.to.z - line.from.z).powi(2)).sqrt();
                assert!((len - 2.0 * 2.5).abs() < 1e-3, "mirror length {len}");
                (
                    (line.from.x + line.to.x) * 0.5,
                    (line.from.z + line.to.z) * 0.5,
                )
            })
            .collect();
        centers.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
        assert!((centers[0].0).abs() < 1e-4 && (centers[0].1 - 4.5).abs() < 1e-4);
        assert!((centers[1].0).abs() < 1e-4 && (centers[1].1 - 16.0).abs() < 1e-4);

        // Dashed normal through the top mirror centre.
        let normals: Vec<&Line> = scene
            .lines
            .iter()
            .filter(|line| line.color == COLOR_NORMAL && line.dashed && line.width == NORMAL_WIDTH)
            .collect();
        assert_eq!(normals.len(), 1);
        let normal = normals[0];
        assert!(((normal.from.x + normal.to.x) * 0.5).abs() < 1e-4);
        assert!((((normal.from.z + normal.to.z) * 0.5) - 16.0).abs() < 1e-4);
        let normal_len =
            ((normal.to.x - normal.from.x).powi(2) + (normal.to.z - normal.from.z).powi(2)).sqrt();
        assert!((normal_len - 3.6).abs() < 1e-3);

        // Z-shaped glass tube: three translucent fills and an open outline.
        assert!(has_rect(&scene, COLOR_GLASS_FILL, -2.4, 2.4, 2.0, 18.0));
        assert!(has_rect(&scene, COLOR_GLASS_FILL, -4.5, 2.4, 14.4, 17.6));
        assert!(has_rect(&scene, COLOR_GLASS_FILL, -2.4, 4.5, 2.9, 6.1));
        let outline: Vec<&Line> = scene
            .lines
            .iter()
            .filter(|line| line.color == COLOR_GLASS_LINE)
            .collect();
        assert!(!outline.is_empty());
        assert!(
            outline
                .iter()
                .all(|line| line.from.y == 0.0 && line.to.y == 0.0)
        );
        // Top entrance (x = -4.5) and bottom eyepiece (x = 4.5) stay open.
        assert!(
            !outline
                .iter()
                .any(|line| { (line.from.x + 4.5).abs() < 1e-4 && (line.to.x + 4.5).abs() < 1e-4 })
        );
        assert!(
            !outline
                .iter()
                .any(|line| { (line.from.x - 4.5).abs() < 1e-4 && (line.to.x - 4.5).abs() < 1e-4 })
        );

        // Brick wall fill, seams and ground.
        assert!(has_rect(&scene, COLOR_BRICK, 2.5, 4.0, 0.0, 10.0));
        let seams: Vec<&Line> = scene
            .lines
            .iter()
            .filter(|line| line.color == COLOR_BRICK_SEAM)
            .collect();
        assert!(!seams.is_empty());
        let mut horizontal = 0;
        let mut vertical = 0;
        for seam in &seams {
            for p in [seam.from, seam.to] {
                assert!((2.5..=4.0).contains(&p.x));
                assert!((0.0..=10.0).contains(&p.z));
            }
            if (seam.from.z - seam.to.z).abs() < 1e-4 {
                horizontal += 1;
            }
            if (seam.from.x - seam.to.x).abs() < 1e-4 {
                vertical += 1;
            }
        }
        assert!(horizontal >= 5 && vertical >= 5);
        let ground = scene
            .lines
            .iter()
            .find(|line| line.color == COLOR_GROUND)
            .expect("ground line");
        assert_eq!(ground.from.z, 0.0);
        assert_eq!(ground.to.z, 0.0);
        assert!(ground.from.x.min(ground.to.x) <= -12.5);
        assert!(ground.from.x.max(ground.to.x) >= 7.5);

        // Yellow star object around (-12.5, 16).
        let star: Vec<&Polygon> = scene
            .polygons
            .iter()
            .filter(|poly| poly.color == COLOR_OBJECT)
            .collect();
        assert_eq!(star.len(), 9, "8 spikes + centre disk");
        let mut max_r = 0.0_f32;
        for poly in &star {
            for corner in &poly.corners {
                let r = ((corner.x + 12.5).powi(2) + (corner.z - 16.0).powi(2)).sqrt();
                assert!(r <= 1.3 + 1e-3, "star corner escapes radius: {r}");
                max_r = max_r.max(r);
            }
        }
        assert!((max_r - 1.3).abs() < 1e-3, "star outer radius {max_r}");

        // Eye polygons around (7.5, 4.5).
        for color in [COLOR_EYE_WHITE, COLOR_IRIS, COLOR_PUPIL] {
            let poly = scene
                .polygons
                .iter()
                .find(|poly| poly.color == color)
                .expect("eye layer");
            for corner in &poly.corners {
                let r = ((corner.x - 7.5).powi(2) + (corner.z - 4.5).powi(2)).sqrt();
                assert!(r <= 1.5 + 1e-3, "eye corner escapes: {r}");
            }
        }
    }

    #[test]
    fn ray_path_is_drawn_to_the_eye_when_aligned() {
        // 45°: the yellow polyline runs from the object to the eye.
        let aligned = PeriscopeSim::new().output().scene;
        let trace = ray_trace(45.0);
        let lines = light_lines(&aligned);
        assert_eq!(lines.len(), trace.path.len() - 1);
        for (index, line) in lines.iter().enumerate() {
            assert!((line.from.x - trace.path[index].x).abs() < 1e-4);
            assert!((line.from.z - trace.path[index].z).abs() < 1e-4);
            assert!((line.to.x - trace.path[index + 1].x).abs() < 1e-4);
            assert!((line.to.z - trace.path[index + 1].z).abs() < 1e-4);
        }
        let last = lines.last().unwrap().to;
        assert!(last.x >= 6.5 && (last.x - 7.5).abs() < 1e-4);
        assert!((last.z - 4.5).abs() < 1e-4);
        assert!(has_label(&aligned, "看到物体！(visible)"));
        assert!(!has_label(&aligned, "光线被挡住 (blocked)"));

        // 30°: the ray stops at the tube wall with a red dot and label.
        let blocked = sim_at(30.0, 0.0).output().scene;
        let lines = light_lines(&blocked);
        assert!(!lines.is_empty());
        let end = lines.last().unwrap().to;
        let max_x = lines
            .iter()
            .flat_map(|line| [line.from.x, line.to.x])
            .fold(f32::NEG_INFINITY, f32::max);
        assert!(
            max_x < 4.5,
            "blocked ray must not reach the eyepiece: {max_x}"
        );
        assert!(max_x < 4.5 && ((end.x - 7.5).powi(2) + (end.z - 4.5).powi(2)).sqrt() > 2.0);
        let dots: Vec<&Sphere> = blocked
            .spheres
            .iter()
            .filter(|s| s.color == COLOR_BLOCKED && s.radius == BLOCKED_RADIUS)
            .collect();
        assert_eq!(dots.len(), 1);
        assert!((dots[0].center.x - end.x).abs() < 1e-4);
        assert!((dots[0].center.z - end.z).abs() < 1e-4);
        assert!(has_label(&blocked, "光线被挡住 (blocked)"));
        assert!(!has_label(&blocked, "看到物体！(visible)"));
    }

    #[test]
    fn moving_light_pulse_follows_the_ray_path() {
        let path_45 = ray_trace(45.0).path;
        let static_readouts = sim_at(45.0, 0.0).output().readouts;
        let static_chart = sim_at(45.0, 0.0).output().chart;
        let static_lines = sim_at(45.0, 0.0).output().scene.lines;
        let static_labels = sim_at(45.0, 0.0).output().scene.labels;
        let mut positions = Vec::new();
        for time in [0.0, 0.6, 1.2, 1.8] {
            let sim = sim_at(45.0, time);
            let output = sim.output();
            let pulses = pulse_spheres(&output.scene);
            assert_eq!(pulses.len(), 1, "one moving light pulse at t={time}");
            let pulse = pulses[0];
            assert!(pulse.center.is_finite());
            assert!(
                min_path_distance(pulse.center, &path_45) < 1e-3,
                "pulse escaped the ray path at t={time}: {:?}",
                pulse.center
            );
            positions.push(pulse.center);
            assert_eq!(output.readouts, static_readouts);
            assert_eq!(output.chart, static_chart);
            assert_eq!(output.scene.lines, static_lines);
            assert_eq!(output.scene.labels, static_labels);
        }
        assert!((positions[0].x + 12.5).abs() < 1e-4 && (positions[0].z - 16.0).abs() < 1e-4);
        for pair in positions.windows(2) {
            assert!(
                (pair[0].x - pair[1].x).abs() > 1e-2 || (pair[0].z - pair[1].z).abs() > 1e-2,
                "pulse did not move"
            );
        }
        // One full 2.4 s period returns to the start of the path.
        let wrapped = pulse_spheres(&sim_at(45.0, 2.4).output().scene)[0].center;
        assert!(((wrapped.x + 12.5).powi(2) + (wrapped.z - 16.0).powi(2)).sqrt() < 1e-2);

        // 30°: the pulse stays on the blocked ray and never passes the wall.
        let path_30 = ray_trace(30.0).path;
        for time in [0.3, 0.9, 1.5] {
            let output = sim_at(30.0, time).output();
            let pulses = pulse_spheres(&output.scene);
            assert_eq!(pulses.len(), 1);
            let pulse = pulses[0];
            assert!(pulse.center.is_finite());
            assert!(pulse.center.x <= 2.4 + 1e-4, "pulse passed the wall");
            assert!(
                min_path_distance(pulse.center, &path_30) < 1e-3,
                "pulse escaped the blocked path"
            );
        }
    }

    #[test]
    fn all_scene_primitives_are_finite() {
        for angle in [20.0, 30.0, 45.0, 60.0, 70.0] {
            for time in [0.0, 0.7, 1.5, 2.4] {
                let output = sim_at(angle, time).output();
                assert_scene_finite(&output.scene);
                let inset = output.inset.expect("inset present");
                assert_scene_finite(&inset.scene);
            }
        }
    }

    #[test]
    fn brick_wall_has_ground_contact_shadow() {
        let scene = sim_at(45.0, 0.0).output().scene;
        assert_eq!(scene.shadows.len(), 1);
        let shadow = scene.shadows[0];
        assert_eq!(
            shadow.center,
            Vec3::new((WALL_X_MIN + WALL_X_MAX) * 0.5, 0.0, 0.0)
        );
        assert!((shadow.radius_x - ((WALL_X_MAX - WALL_X_MIN) * 0.5 + 0.6)).abs() < 1e-4);
        assert_eq!(shadow.alpha, 90);
    }
}
