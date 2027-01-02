//! Main xz-plane scene of the plane mirror: a vertical translucent mirror at
//! x = 0, the candle in front of it, its translucent virtual image behind the
//! mirror, the eye, the real rays with arrowheads, the dashed backward
//! extensions that meet at the image, the normal and angle arcs, and the
//! symmetry distance markers.

use std::sync::{Mutex, OnceLock};

use sci_core::{Label, Line, Polygon, Rgba, Scene3D, Shadow, Sphere, Vec3};

use super::{
    CANDLE_BOTTOM_Z, EYE_X, EYE_Z, MIRROR_HALF_DEPTH, MIRROR_HEIGHT, MirrorGeometry,
    PlaneMirrorSim, geometry,
};

// ---- Mirror ----
const FRAME_WIDTH: f32 = 0.08;
const GLARE_WIDTH: f32 = 0.06;

// ---- Candle ----
pub(crate) const CANDLE_HALF_WIDTH: f32 = 0.55;
const CANDLE_HEIGHT: f32 = 2.6;
const CANDLE_RIM_HEIGHT: f32 = 0.13;
const CANDLE_RIM_SEGMENTS: usize = 12;
const WICK_WIDTH: f32 = 0.07;
const FLAME_BASE_Z: f32 = 2.72;
const FLAME_HEIGHT: f32 = 0.28;
const FLAME_HALF_WIDTH: f32 = 0.27;
const INNER_FLAME_HALF_WIDTH: f32 = 0.13;
const FLAME_FLICKER_AMOUNT: f64 = 0.06;
const FLAME_FLICKER_RATE: f64 = 6.0;

// ---- Eye ----
const EYE_RADIUS: f32 = 0.6;
const PUPIL_RADIUS: f32 = 0.24;
const PUPIL_OFFSET_X: f32 = 0.3;
const PUPIL_OFFSET_Y: f32 = -0.36;
const EYE_LABEL_OFFSET_Z: f32 = 1.1;

// ---- Rays and angles ----
pub(crate) const RAY_WIDTH: f32 = 0.12;
const ARROW_WIDTH: f32 = 0.10;
const ARROW_LEN: f64 = 0.38;
const ARROW_HALF_ANGLE: f64 = 0.45;
pub(crate) const EXTENSION_WIDTH: f32 = 0.07;
const NORMAL_HALF_LENGTH: f32 = 1.2;
const NORMAL_WIDTH: f32 = 0.08;
const ARC_RADIUS: f64 = 0.9;
const ARC_SEGMENTS: usize = 8;
const ARC_WIDTH: f32 = 0.09;

// ---- Symmetry markers ----
const SYMMETRY_WIDTH: f32 = 0.08;
const TICK_HALF_HEIGHT: f32 = 0.28;
const SYMMETRY_LABEL_Z: f32 = -0.6;

// ---- Styling ----
pub(crate) const COLOR_MIRROR_FILL: Rgba = Rgba::with_alpha(186, 230, 253, 55);
const COLOR_MIRROR_FRAME: Rgba = Rgba::rgb(203, 213, 225);
const COLOR_MIRROR_GLARE: Rgba = Rgba::with_alpha(224, 242, 254, 190);
const COLOR_CANDLE_BODY: Rgba = Rgba::rgb(251, 191, 36);
pub(crate) const COLOR_CANDLE_RIM: Rgba = Rgba::rgb(254, 240, 138);
const COLOR_WICK: Rgba = Rgba::rgb(68, 64, 60);
pub(crate) const COLOR_FLAME_OUTER: Rgba = Rgba::rgb(251, 146, 60);
pub(crate) const COLOR_FLAME_INNER: Rgba = Rgba::rgb(253, 224, 71);
pub(crate) const COLOR_IMAGE_BODY: Rgba = Rgba::with_alpha(251, 191, 36, 105);
pub(crate) const COLOR_IMAGE_RIM: Rgba = Rgba::with_alpha(254, 240, 138, 100);
const COLOR_IMAGE_WICK: Rgba = Rgba::with_alpha(68, 64, 60, 110);
pub(crate) const COLOR_IMAGE_FLAME_OUTER: Rgba = Rgba::with_alpha(251, 146, 60, 95);
pub(crate) const COLOR_IMAGE_FLAME_INNER: Rgba = Rgba::with_alpha(253, 224, 71, 90);
const COLOR_OBJECT_LABEL: Rgba = Rgba::rgb(254, 240, 138);
pub(crate) const COLOR_IMAGE_LABEL: Rgba = Rgba::rgb(191, 219, 254);
const COLOR_EYE_WHITE: Rgba = Rgba::rgb(241, 245, 249);
const COLOR_PUPIL: Rgba = Rgba::rgb(15, 23, 42);
pub(crate) const COLOR_RAY: Rgba = Rgba::rgb(253, 224, 71);
pub(crate) const COLOR_RAY_EXTENSION: Rgba = Rgba::with_alpha(253, 224, 71, 150);
const COLOR_NORMAL: Rgba = Rgba::rgb(224, 242, 254);
const COLOR_INCIDENT_ARC: Rgba = Rgba::rgb(251, 146, 60);
const COLOR_REFLECT_ARC: Rgba = Rgba::rgb(250, 204, 21);
const COLOR_SYMMETRY: Rgba = Rgba::rgb(148, 163, 184);
const COLOR_TEXT: Rgba = Rgba::rgb(226, 232, 240);

/// Interns a formatted label string so it can live in the `&'static str`
/// field of `Label`. The distinct outputs are bounded by the slider
/// resolution (distance and angle are shown with one decimal).
pub(crate) fn intern_label(text: String) -> &'static str {
    static CACHE: OnceLock<Mutex<Vec<&'static str>>> = OnceLock::new();
    let mut cache = match CACHE.get_or_init(|| Mutex::new(Vec::new())).lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
    for &cached in cache.iter() {
        if cached == text.as_str() {
            return cached;
        }
    }
    let leaked: &'static str = Box::leak(text.into_boxed_str());
    cache.push(leaked);
    leaked
}

/// Builds the main scene for the current simulation state.
pub(crate) fn add_scene(sim: &PlaneMirrorSim, scene: &mut Scene3D) {
    let geo = geometry(sim.distance());
    let d = geo.distance as f32;
    let time = if sim.time.is_finite() { sim.time } else { 0.0 };
    add_mirror(scene);
    add_shadows(scene, d);
    add_candles(scene, d, sim.show_image(), time);
    add_eye(scene);
    add_symmetry(scene, d);
    if sim.show_rays() {
        add_rays(scene, &geo);
    }
    scene.labels.push(Label {
        at: Vec3::new(0.0, 0.0, 9.6),
        text: "平面镜成像 (plane mirror)",
        color: COLOR_TEXT,
        size: 10.5,
    });
}

/// Vertical translucent mirror sheet at x = 0 (y in [-4, 4], z in [0, 8]),
/// its frame, two diagonal glare lines and the mirror label.
fn add_mirror(scene: &mut Scene3D) {
    let y0 = -(MIRROR_HALF_DEPTH as f32);
    let y1 = MIRROR_HALF_DEPTH as f32;
    let z0 = 0.0;
    let z1 = MIRROR_HEIGHT as f32;
    let bottom_near = Vec3::new(0.0, y0, z0);
    let bottom_far = Vec3::new(0.0, y1, z0);
    let top_far = Vec3::new(0.0, y1, z1);
    let top_near = Vec3::new(0.0, y0, z1);
    scene.unlit_polygons.push(Polygon {
        corners: vec![bottom_near, bottom_far, top_far, top_near],
        color: COLOR_MIRROR_FILL,
    });
    for (from, to) in [
        (bottom_near, bottom_far),
        (bottom_far, top_far),
        (top_far, top_near),
        (top_near, bottom_near),
    ] {
        scene.lines.push(Line {
            from,
            to,
            color: COLOR_MIRROR_FRAME,
            width: FRAME_WIDTH,
            dashed: false,
        });
    }
    for (from, to) in [
        (Vec3::new(0.0, -3.0, 6.0), Vec3::new(0.0, -1.0, 7.5)),
        (Vec3::new(0.0, 0.8, 4.6), Vec3::new(0.0, 2.8, 6.1)),
    ] {
        scene.lines.push(Line {
            from,
            to,
            color: COLOR_MIRROR_GLARE,
            width: GLARE_WIDTH,
            dashed: false,
        });
    }
    scene.labels.push(Label {
        at: Vec3::new(0.0, 0.0, 8.6),
        text: "平面镜 (plane mirror)",
        color: COLOR_TEXT,
        size: 10.0,
    });
}

/// Soft contact shadows under the candle and along the mirror base.
fn add_shadows(scene: &mut Scene3D, d: f32) {
    scene.shadows.push(Shadow {
        center: Vec3::new(-d, 0.0, 0.0),
        radius_x: 0.7,
        radius_y: 0.7,
        alpha: 90,
    });
    scene.shadows.push(Shadow {
        center: Vec3::new(0.0, 0.0, 0.0),
        radius_x: 0.6,
        radius_y: 4.2,
        alpha: 90,
    });
}

/// Points of an axis-aligned rectangle in the xz plane.
pub(crate) fn rect_corners(cx: f32, half_w: f32, z0: f32, z1: f32) -> Vec<Vec3> {
    vec![
        Vec3::new(cx - half_w, 0.0, z0),
        Vec3::new(cx + half_w, 0.0, z0),
        Vec3::new(cx + half_w, 0.0, z1),
        Vec3::new(cx - half_w, 0.0, z1),
    ]
}

/// Points of an axis-aligned ellipse in the xz plane.
pub(crate) fn ellipse_corners(cx: f32, cz: f32, rx: f32, rz: f32, segments: usize) -> Vec<Vec3> {
    if segments == 0 {
        return Vec::new();
    }
    (0..segments)
        .map(|k| {
            let angle = k as f32 / segments as f32 * std::f32::consts::TAU;
            Vec3::new(cx + rx * angle.cos(), 0.0, cz + rz * angle.sin())
        })
        .collect()
}

/// Mirrors polygon corners across the mirror plane x = 0.
pub(crate) fn mirror_x(corners: &[Vec3]) -> Vec<Vec3> {
    corners
        .iter()
        .map(|corner| Vec3::new(-corner.x, corner.y, corner.z))
        .collect()
}

/// Convex teardrop flame with its tip at `base_z + height`.
pub(crate) fn flame_corners(cx: f32, base_z: f32, height: f32, half_width: f32) -> Vec<Vec3> {
    vec![
        Vec3::new(cx, 0.0, base_z + height),
        Vec3::new(cx + half_width * 0.67, 0.0, base_z + height * 0.6),
        Vec3::new(cx + half_width, 0.0, base_z + height * 0.3),
        Vec3::new(cx, 0.0, base_z),
        Vec3::new(cx - half_width, 0.0, base_z + height * 0.3),
        Vec3::new(cx - half_width * 0.67, 0.0, base_z + height * 0.6),
    ]
}

/// Flame height with a subtle deterministic flicker; non-finite time is
/// treated as zero so the geometry always stays finite.
fn flame_height(time: f64) -> f32 {
    let time = if time.is_finite() { time } else { 0.0 };
    let factor = 1.0 + FLAME_FLICKER_AMOUNT * (time * FLAME_FLICKER_RATE).sin();
    (FLAME_HEIGHT as f64 * factor) as f32
}

/// Candle in front of the mirror (x = -d) and, when visible, its translucent
/// virtual image mirrored across x = 0 (x = +d).
fn add_candles(scene: &mut Scene3D, d: f32, show_image: bool, time: f64) {
    let cx = -d;
    let height = flame_height(time);
    let body = rect_corners(cx, CANDLE_HALF_WIDTH, 0.0, CANDLE_HEIGHT);
    let rim = ellipse_corners(
        cx,
        CANDLE_HEIGHT,
        CANDLE_HALF_WIDTH,
        CANDLE_RIM_HEIGHT,
        CANDLE_RIM_SEGMENTS,
    );
    let outer = flame_corners(cx, FLAME_BASE_Z, height, FLAME_HALF_WIDTH);
    let inner = flame_corners(
        cx,
        FLAME_BASE_Z + 0.05,
        0.62 * height,
        INNER_FLAME_HALF_WIDTH,
    );

    scene.polygons.push(Polygon {
        corners: body.clone(),
        color: COLOR_CANDLE_BODY,
    });
    scene.polygons.push(Polygon {
        corners: rim.clone(),
        color: COLOR_CANDLE_RIM,
    });
    scene.lines.push(Line {
        from: Vec3::new(cx, 0.0, CANDLE_HEIGHT),
        to: Vec3::new(cx, 0.0, FLAME_BASE_Z + 0.02),
        color: COLOR_WICK,
        width: WICK_WIDTH,
        dashed: false,
    });
    scene.unlit_polygons.push(Polygon {
        corners: outer.clone(),
        color: COLOR_FLAME_OUTER,
    });
    scene.unlit_polygons.push(Polygon {
        corners: inner.clone(),
        color: COLOR_FLAME_INNER,
    });
    scene.labels.push(Label {
        at: Vec3::new(cx, 0.0, 3.6),
        text: "物体：蜡烛 (object)",
        color: COLOR_OBJECT_LABEL,
        size: 10.0,
    });

    if show_image {
        scene.unlit_polygons.push(Polygon {
            corners: mirror_x(&body),
            color: COLOR_IMAGE_BODY,
        });
        scene.unlit_polygons.push(Polygon {
            corners: mirror_x(&rim),
            color: COLOR_IMAGE_RIM,
        });
        scene.lines.push(Line {
            from: Vec3::new(d, 0.0, CANDLE_HEIGHT),
            to: Vec3::new(d, 0.0, FLAME_BASE_Z + 0.02),
            color: COLOR_IMAGE_WICK,
            width: WICK_WIDTH,
            dashed: false,
        });
        scene.unlit_polygons.push(Polygon {
            corners: mirror_x(&outer),
            color: COLOR_IMAGE_FLAME_OUTER,
        });
        scene.unlit_polygons.push(Polygon {
            corners: mirror_x(&inner),
            color: COLOR_IMAGE_FLAME_INNER,
        });
        scene.labels.push(Label {
            at: Vec3::new(d, 0.0, 3.6),
            text: "虚像 (virtual image)（不是真实光线会聚）",
            color: COLOR_IMAGE_LABEL,
            size: 10.0,
        });
    }
}

/// White eyeball with a dark pupil at E = (-8, 0, 4.5) and its label.
fn add_eye(scene: &mut Scene3D) {
    let center = Vec3::new(EYE_X as f32, 0.0, EYE_Z as f32);
    scene.spheres.push(Sphere {
        center,
        radius: EYE_RADIUS,
        color: COLOR_EYE_WHITE,
    });
    scene.spheres.push(Sphere {
        center: Vec3::new(
            center.x + PUPIL_OFFSET_X,
            center.y + PUPIL_OFFSET_Y,
            center.z,
        ),
        radius: PUPIL_RADIUS,
        color: COLOR_PUPIL,
    });
    scene.labels.push(Label {
        at: Vec3::new(center.x, 0.0, center.z + EYE_LABEL_OFFSET_Z),
        text: "眼睛 (eye)",
        color: COLOR_TEXT,
        size: 10.0,
    });
}

/// Horizontal dashed line from O_bot to I_bot through the mirror, equal-distance
/// ticks and the object/image distance labels. Kept visible even when the rays
/// or the virtual image are hidden.
fn add_symmetry(scene: &mut Scene3D, d: f32) {
    let z = CANDLE_BOTTOM_Z as f32;
    scene.lines.push(Line {
        from: Vec3::new(-d, 0.0, z),
        to: Vec3::new(d, 0.0, z),
        color: COLOR_SYMMETRY,
        width: SYMMETRY_WIDTH,
        dashed: true,
    });
    for x in [-d * 0.5, 0.0, d * 0.5] {
        scene.lines.push(Line {
            from: Vec3::new(x, 0.0, z - TICK_HALF_HEIGHT),
            to: Vec3::new(x, 0.0, z + TICK_HALF_HEIGHT),
            color: COLOR_SYMMETRY,
            width: SYMMETRY_WIDTH,
            dashed: false,
        });
    }
    scene.labels.push(Label {
        at: Vec3::new(-d * 0.5, 0.0, SYMMETRY_LABEL_Z),
        text: intern_label(format!("物距 = {d:.1} 格")),
        color: COLOR_TEXT,
        size: 10.0,
    });
    scene.labels.push(Label {
        at: Vec3::new(d * 0.5, 0.0, SYMMETRY_LABEL_Z),
        text: intern_label(format!("像距 = {d:.1} 格")),
        color: COLOR_TEXT,
        size: 10.0,
    });
}

fn to_vec3(point: (f64, f64)) -> Vec3 {
    Vec3::new(point.0 as f32, 0.0, point.1 as f32)
}

/// Real rays O -> H -> E for both the flame tip and the candle bottom, with
/// arrowheads, dashed H -> I extensions, the normal, angle arcs and labels.
fn add_rays(scene: &mut Scene3D, geo: &MirrorGeometry) {
    for pair in [&geo.top, &geo.base] {
        let object = to_vec3(pair.object);
        let hit = to_vec3(pair.hit);
        let eye = to_vec3((EYE_X, EYE_Z));
        for (from, to) in [(object, hit), (hit, eye)] {
            scene.lines.push(Line {
                from,
                to,
                color: COLOR_RAY,
                width: RAY_WIDTH,
                dashed: false,
            });
            push_arrow(scene, from, to);
        }
        scene.lines.push(Line {
            from: hit,
            to: to_vec3(pair.image),
            color: COLOR_RAY_EXTENSION,
            width: EXTENSION_WIDTH,
            dashed: true,
        });
    }

    let top = &geo.top;
    let hit_top = to_vec3(top.hit);
    // Horizontal dashed normal through H_top, perpendicular to the mirror.
    scene.lines.push(Line {
        from: Vec3::new(hit_top.x - NORMAL_HALF_LENGTH, 0.0, hit_top.z),
        to: Vec3::new(hit_top.x + NORMAL_HALF_LENGTH, 0.0, hit_top.z),
        color: COLOR_NORMAL,
        width: NORMAL_WIDTH,
        dashed: true,
    });
    scene.labels.push(Label {
        at: Vec3::new(-1.65, 0.0, hit_top.z + 0.18),
        text: "法线 (normal)",
        color: COLOR_NORMAL,
        size: 10.0,
    });

    // Angle arcs between the normal (pointing toward the object side, -x)
    // and the incident / reflected rays.
    let normal_angle = std::f64::consts::PI;
    let incident_dir =
        wrap_angle((top.object.1 - top.hit.1).atan2(top.object.0 - top.hit.0) - normal_angle);
    let reflection_dir = wrap_angle((EYE_Z - top.hit.1).atan2(EYE_X - top.hit.0) - normal_angle);
    push_arc(
        scene,
        top.hit,
        normal_angle,
        incident_dir,
        COLOR_INCIDENT_ARC,
    );
    push_arc(
        scene,
        top.hit,
        normal_angle,
        reflection_dir,
        COLOR_REFLECT_ARC,
    );
    scene.labels.push(Label {
        at: Vec3::new(-1.65, 0.0, hit_top.z - 0.8),
        text: intern_label(format!("入射角 θᵢ = {:.1}°", top.incidence_deg)),
        color: COLOR_INCIDENT_ARC,
        size: 10.0,
    });
    scene.labels.push(Label {
        at: Vec3::new(-1.65, 0.0, hit_top.z + 0.85),
        text: intern_label(format!("反射角 θᵣ = {:.1}°", top.reflection_deg)),
        color: COLOR_REFLECT_ARC,
        size: 10.0,
    });

    // Labels beside the two real rays.
    let incident_mid = midpoint(top.object, top.hit);
    scene.labels.push(Label {
        at: Vec3::new(incident_mid.0 as f32, 0.0, incident_mid.1 as f32 - 0.45),
        text: "入射光线 (incident ray)",
        color: COLOR_RAY,
        size: 10.0,
    });
    let reflected_mid = midpoint(top.hit, (EYE_X, EYE_Z));
    scene.labels.push(Label {
        at: Vec3::new(reflected_mid.0 as f32, 0.0, reflected_mid.1 as f32 + 0.45),
        text: "反射光线 (reflected ray)",
        color: COLOR_RAY,
        size: 10.0,
    });
}

fn midpoint(a: (f64, f64), b: (f64, f64)) -> (f64, f64) {
    ((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5)
}

/// Wraps an angle difference into `(-PI, PI]`.
fn wrap_angle(angle: f64) -> f64 {
    let wrapped =
        (angle + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI;
    if wrapped <= -std::f64::consts::PI {
        wrapped + std::f64::consts::TAU
    } else {
        wrapped
    }
}

/// Adds a V-shaped arrowhead at the midpoint of `from -> to`, pointing in the
/// direction of travel.
fn push_arrow(scene: &mut Scene3D, from: Vec3, to: Vec3) {
    let dx = (to.x - from.x) as f64;
    let dz = (to.z - from.z) as f64;
    let len = dx.hypot(dz);
    if !len.is_finite() || len <= 1e-9 {
        return;
    }
    let ux = dx / len;
    let uz = dz / len;
    let mid_x = from.x as f64 + 0.5 * dx;
    let mid_z = from.z as f64 + 0.5 * dz;
    let arrow = ARROW_LEN.min(len * 0.35);
    let middle = Vec3::new(mid_x as f32, 0.0, mid_z as f32);
    for sign in [-1.0_f64, 1.0] {
        let (sin_a, cos_a) = (ARROW_HALF_ANGLE * sign).sin_cos();
        let barb_x = -ux * cos_a + uz * sin_a;
        let barb_z = -ux * sin_a - uz * cos_a;
        scene.lines.push(Line {
            from: middle,
            to: Vec3::new(
                (mid_x + arrow * barb_x) as f32,
                0.0,
                (mid_z + arrow * barb_z) as f32,
            ),
            color: COLOR_RAY,
            width: ARROW_WIDTH,
            dashed: false,
        });
    }
}

fn arc_point(center: (f64, f64), angle: f64) -> Vec3 {
    Vec3::new(
        (center.0 + ARC_RADIUS * angle.cos()) as f32,
        0.0,
        (center.1 + ARC_RADIUS * angle.sin()) as f32,
    )
}

/// Angle arc of `ARC_RADIUS` around `center`, from `start` through `delta`.
fn push_arc(scene: &mut Scene3D, center: (f64, f64), start: f64, delta: f64, color: Rgba) {
    if !center.0.is_finite() || !center.1.is_finite() || !start.is_finite() || !delta.is_finite() {
        return;
    }
    let mut previous = arc_point(center, start);
    for step in 1..=ARC_SEGMENTS {
        let angle = start + delta * step as f64 / ARC_SEGMENTS as f64;
        let point = arc_point(center, angle);
        scene.lines.push(Line {
            from: previous,
            to: point,
            color,
            width: ARC_WIDTH,
            dashed: false,
        });
        previous = point;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plane_mirror::geometry;
    use sci_core::{Polygon, Simulation};

    fn sim_at(distance: f64, time: f64) -> PlaneMirrorSim {
        let mut sim = PlaneMirrorSim::new();
        sim.param_set_mut()
            .set("object_distance", distance)
            .unwrap();
        sim.time = time;
        sim
    }

    fn approx(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    fn has_label(scene: &Scene3D, text: &str) -> bool {
        scene.labels.iter().any(|label| label.text == text)
    }

    fn has_segment(
        scene: &Scene3D,
        from: (f32, f32),
        to: (f32, f32),
        color: Rgba,
        width: f32,
        dashed: bool,
    ) -> bool {
        scene.lines.iter().any(|line| {
            line.color == color
                && (line.width - width).abs() < 1e-6
                && line.dashed == dashed
                && approx(line.from.x, from.0)
                && approx(line.from.z, from.1)
                && line.from.y.abs() < 1e-6
                && approx(line.to.x, to.0)
                && approx(line.to.z, to.1)
                && line.to.y.abs() < 1e-6
        })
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
        for shadow in &scene.shadows {
            assert!(shadow.center.is_finite());
            assert!(shadow.radius_x.is_finite());
            assert!(shadow.radius_y.is_finite());
        }
    }

    #[test]
    fn mirror_sheet_frame_glare_and_titles_match_the_spec() {
        let scene = PlaneMirrorSim::new().output().scene;
        let mirror = scene
            .unlit_polygons
            .iter()
            .find(|poly| poly.color == COLOR_MIRROR_FILL)
            .expect("mirror sheet");
        assert_eq!(mirror.corners.len(), 4);
        assert_eq!(COLOR_MIRROR_FILL.a, 55);
        assert_eq!(COLOR_MIRROR_FILL.r, 186);
        assert_eq!(COLOR_MIRROR_FILL.g, 230);
        assert_eq!(COLOR_MIRROR_FILL.b, 253);
        let mut min_y = f32::INFINITY;
        let mut max_y = f32::NEG_INFINITY;
        let mut min_z = f32::INFINITY;
        let mut max_z = f32::NEG_INFINITY;
        for corner in &mirror.corners {
            assert!(corner.x.abs() < 1e-6, "mirror must sit at x = 0");
            min_y = min_y.min(corner.y);
            max_y = max_y.max(corner.y);
            min_z = min_z.min(corner.z);
            max_z = max_z.max(corner.z);
        }
        assert!((min_y + 4.0).abs() < 1e-4 && (max_y - 4.0).abs() < 1e-4);
        assert!(min_z.abs() < 1e-4 && (max_z - 8.0).abs() < 1e-4);
        assert!(
            scene
                .polygons
                .iter()
                .all(|poly| poly.color != COLOR_MIRROR_FILL),
            "mirror sheet must stay unlit"
        );

        let frame: Vec<&Line> = scene
            .lines
            .iter()
            .filter(|line| line.color == COLOR_MIRROR_FRAME && line.width == FRAME_WIDTH)
            .collect();
        assert_eq!(frame.len(), 4);
        for line in &frame {
            assert!(line.from.x.abs() < 1e-6 && line.to.x.abs() < 1e-6);
            assert!(!line.dashed);
        }
        let glare: Vec<&Line> = scene
            .lines
            .iter()
            .filter(|line| line.color == COLOR_MIRROR_GLARE)
            .collect();
        assert_eq!(glare.len(), 2);
        for line in &glare {
            assert!(line.from.x.abs() < 1e-6 && line.to.x.abs() < 1e-6);
            assert!((line.width - GLARE_WIDTH).abs() < 1e-6);
            assert!(!line.dashed);
        }
        assert!(has_label(&scene, "平面镜 (plane mirror)"));
        assert!(has_label(&scene, "平面镜成像 (plane mirror)"));
        let title = scene
            .labels
            .iter()
            .find(|label| label.text == "平面镜成像 (plane mirror)")
            .expect("title label");
        assert!(title.at.z > 8.0, "title sits at the top");
    }

    #[test]
    fn candle_and_virtual_image_are_mirror_symmetric_and_translucent() {
        for step in 0..=10 {
            let d = 2.0 + 0.5 * step as f64;
            let scene = sim_at(d, 0.0).output().scene;
            let d32 = d as f32;
            let body = scene
                .polygons
                .iter()
                .find(|poly| poly.color == COLOR_CANDLE_BODY)
                .expect("candle body");
            let (min_x, max_x, min_z, max_z) = bounds(body);
            assert!((min_x + d32 + CANDLE_HALF_WIDTH).abs() < 1e-4);
            assert!((max_x + d32 - CANDLE_HALF_WIDTH).abs() < 1e-4);
            assert!(min_z.abs() < 1e-4);
            assert!((max_z - CANDLE_HEIGHT).abs() < 1e-4);
            assert!(body.corners.iter().all(|c| c.y.abs() < 1e-6));

            let image = scene
                .unlit_polygons
                .iter()
                .find(|poly| poly.color == COLOR_IMAGE_BODY)
                .expect("virtual image body");
            assert_eq!(image.corners.len(), body.corners.len());
            for (obj, img) in body.corners.iter().zip(&image.corners) {
                assert!(
                    (img.x + obj.x).abs() < 1e-4,
                    "image corner must mirror the object corner at d={d}"
                );
                assert!((img.z - obj.z).abs() < 1e-4);
            }
            let (i_min_x, i_max_x, i_min_z, i_max_z) = bounds(image);
            assert!((i_min_x - (d32 - CANDLE_HALF_WIDTH)).abs() < 1e-4);
            assert!((i_max_x - (d32 + CANDLE_HALF_WIDTH)).abs() < 1e-4);
            assert!((i_min_z - min_z).abs() < 1e-4 && (i_max_z - max_z).abs() < 1e-4);
            assert!(image.color.a < body.color.a && (90..=110).contains(&image.color.a));
            assert!(
                scene
                    .polygons
                    .iter()
                    .all(|poly| poly.color != COLOR_IMAGE_BODY),
                "virtual image must be unlit/translucent"
            );

            let outer = scene
                .unlit_polygons
                .iter()
                .find(|poly| poly.color == COLOR_FLAME_OUTER)
                .expect("flame");
            let inner = scene
                .unlit_polygons
                .iter()
                .find(|poly| poly.color == COLOR_FLAME_INNER)
                .expect("inner flame");
            let image_outer = scene
                .unlit_polygons
                .iter()
                .find(|poly| poly.color == COLOR_IMAGE_FLAME_OUTER)
                .expect("image flame");
            let image_inner = scene
                .unlit_polygons
                .iter()
                .find(|poly| poly.color == COLOR_IMAGE_FLAME_INNER)
                .expect("image inner flame");
            for (obj, img) in outer.corners.iter().zip(&image_outer.corners) {
                assert!((img.x + obj.x).abs() < 1e-4);
                assert!((img.z - obj.z).abs() < 1e-4);
            }
            for (obj, img) in inner.corners.iter().zip(&image_inner.corners) {
                assert!((img.x + obj.x).abs() < 1e-4);
                assert!((img.z - obj.z).abs() < 1e-4);
            }
            let tip_z = outer
                .corners
                .iter()
                .map(|c| c.z)
                .fold(f32::NEG_INFINITY, f32::max);
            assert!((tip_z - 3.0).abs() < 1e-4, "flame tip z {tip_z} at d={d}");
            assert!(
                image_outer.color.a < outer.color.a && (90..=110).contains(&image_outer.color.a)
            );
            assert!(
                image_inner.color.a < inner.color.a && (90..=110).contains(&image_inner.color.a)
            );
            assert!(has_label(&scene, "物体：蜡烛 (object)"));
            assert!(has_label(
                &scene,
                "虚像 (virtual image)（不是真实光线会聚）"
            ));
        }
    }

    #[test]
    fn rays_follow_object_hit_eye_path_with_arrows_and_extensions() {
        let scene = PlaneMirrorSim::new().output().scene;
        let geo = geometry(4.0);
        for pair in [&geo.top, &geo.base] {
            let object = (pair.object.0 as f32, pair.object.1 as f32);
            let hit = (pair.hit.0 as f32, pair.hit.1 as f32);
            let eye = (EYE_X as f32, EYE_Z as f32);
            let image = (pair.image.0 as f32, pair.image.1 as f32);
            assert!(
                has_segment(&scene, object, hit, COLOR_RAY, RAY_WIDTH, false),
                "missing incident ray {object:?} -> {hit:?}"
            );
            assert!(
                has_segment(&scene, hit, eye, COLOR_RAY, RAY_WIDTH, false),
                "missing reflected ray {hit:?} -> {eye:?}"
            );
            assert!(
                has_segment(
                    &scene,
                    hit,
                    image,
                    COLOR_RAY_EXTENSION,
                    EXTENSION_WIDTH,
                    true
                ),
                "missing dashed extension {hit:?} -> {image:?}"
            );
        }
        assert_eq!(COLOR_RAY_EXTENSION.a, 150);
        assert_eq!(RAY_WIDTH, 0.12);
        assert!((EXTENSION_WIDTH - 0.07).abs() < 1e-6);

        let solid_rays: Vec<&Line> = scene
            .lines
            .iter()
            .filter(|line| line.color == COLOR_RAY && line.width == RAY_WIDTH && !line.dashed)
            .collect();
        assert_eq!(solid_rays.len(), 4, "two rays (top/base) x two legs");
        let arrow_lines: Vec<&Line> = scene
            .lines
            .iter()
            .filter(|line| line.color == COLOR_RAY && line.width == ARROW_WIDTH && !line.dashed)
            .collect();
        assert_eq!(arrow_lines.len(), 8, "one two-barb arrowhead per leg");
        let top_mid = (
            ((geo.top.object.0 + geo.top.hit.0) * 0.5) as f32,
            ((geo.top.object.1 + geo.top.hit.1) * 0.5) as f32,
        );
        let top_arrows: Vec<&&Line> = arrow_lines
            .iter()
            .filter(|line| approx(line.from.x, top_mid.0) && approx(line.from.z, top_mid.1))
            .collect();
        assert_eq!(
            top_arrows.len(),
            2,
            "arrowhead sits at the segment midpoint"
        );
        for arrow in &top_arrows {
            let len =
                ((arrow.to.x - arrow.from.x).powi(2) + (arrow.to.z - arrow.from.z).powi(2)).sqrt();
            assert!((len - ARROW_LEN as f32).abs() < 1e-3, "arrow barb {len}");
            // Barbs point backwards from the midpoint, along the leg.
            let dot = (arrow.to.x - arrow.from.x) * (geo.top.hit.0 - geo.top.object.0) as f32
                + (arrow.to.z - arrow.from.z) * (geo.top.hit.1 - geo.top.object.1) as f32;
            assert!(dot < 0.0);
        }
        assert!(has_label(&scene, "入射光线 (incident ray)"));
        assert!(has_label(&scene, "反射光线 (reflected ray)"));
    }

    #[test]
    fn normal_arcs_and_angle_labels_match_the_geometry() {
        let scene = PlaneMirrorSim::new().output().scene;
        let geo = geometry(4.0);
        let h = geo.top.hit;
        let normals: Vec<&Line> = scene
            .lines
            .iter()
            .filter(|line| line.color == COLOR_NORMAL && line.dashed)
            .collect();
        assert_eq!(normals.len(), 1);
        let normal = normals[0];
        assert!((normal.width - NORMAL_WIDTH).abs() < 1e-6);
        assert!(approx(normal.from.z, h.1 as f32) && approx(normal.to.z, h.1 as f32));
        assert!(approx(normal.from.x, h.0 as f32 - NORMAL_HALF_LENGTH));
        assert!(approx(normal.to.x, h.0 as f32 + NORMAL_HALF_LENGTH));
        assert!(normal.from.y.abs() < 1e-6 && normal.to.y.abs() < 1e-6);
        assert!(has_label(&scene, "法线 (normal)"));

        let inc_arc: Vec<&Line> = scene
            .lines
            .iter()
            .filter(|line| line.color == COLOR_INCIDENT_ARC)
            .collect();
        let ref_arc: Vec<&Line> = scene
            .lines
            .iter()
            .filter(|line| line.color == COLOR_REFLECT_ARC)
            .collect();
        assert_eq!(inc_arc.len(), ARC_SEGMENTS);
        assert_eq!(ref_arc.len(), ARC_SEGMENTS);
        for line in inc_arc.iter().chain(ref_arc.iter()) {
            for point in [line.from, line.to] {
                let r = ((point.x - h.0 as f32).powi(2) + (point.z - h.1 as f32).powi(2)).sqrt();
                assert!((r - ARC_RADIUS as f32).abs() < 1e-3, "arc radius {r}");
            }
            assert!((line.width - ARC_WIDTH).abs() < 1e-6);
            assert!(!line.dashed);
        }
        let inc_min_z = inc_arc
            .iter()
            .flat_map(|line| [line.from.z, line.to.z])
            .fold(f32::INFINITY, f32::min);
        let ref_max_z = ref_arc
            .iter()
            .flat_map(|line| [line.from.z, line.to.z])
            .fold(f32::NEG_INFINITY, f32::max);
        assert!(
            inc_min_z < h.1 as f32 - 0.05,
            "incident arc lies below normal"
        );
        assert!(
            ref_max_z > h.1 as f32 + 0.05,
            "reflected arc lies above normal"
        );

        assert!(has_label(&scene, "入射角 θᵢ = 7.1°"));
        assert!(has_label(&scene, "反射角 θᵣ = 7.1°"));
        let law = &PlaneMirrorSim::new().output().readouts[3].value;
        assert_eq!(law, "入射角 θᵢ = 7.1° = 反射角 θᵣ = 7.1°");

        for d in [2.0, 3.5, 7.0] {
            let out = sim_at(d, 0.0).output();
            let geo = geometry(d);
            let deg_i = format!("{:.1}", geo.top.incidence_deg);
            let deg_r = format!("{:.1}", geo.top.reflection_deg);
            assert_eq!(deg_i, deg_r, "angles display identically at d={d}");
            assert!(
                has_label(&out.scene, &format!("入射角 θᵢ = {deg_i}°")),
                "missing incidence label at d={d}"
            );
            assert!(
                has_label(&out.scene, &format!("反射角 θᵣ = {deg_r}°")),
                "missing reflection label at d={d}"
            );
            assert!(
                has_label(&out.scene, &format!("入射角 θᵢ = {deg_i}°")),
                "label must match the readout at d={d}"
            );
            assert!(
                out.readouts[3]
                    .value
                    .contains(&format!("入射角 θᵢ = {deg_i}°")),
                "readout must use the same angle at d={d}"
            );
        }
        let near = sim_at(2.0, 0.0).output();
        assert!(has_label(&near.scene, "入射角 θᵢ = 8.5°"));
        let far = sim_at(7.0, 0.0).output();
        assert!(has_label(&far.scene, "入射角 θᵢ = 5.7°"));
    }

    #[test]
    fn symmetry_markers_and_distance_labels_follow_the_distance() {
        for d in [2.0, 4.0, 5.5, 7.0] {
            let mut sim = sim_at(d, 0.0);
            let scene = sim.output().scene;
            let d32 = d as f32;
            let dashed = scene
                .lines
                .iter()
                .find(|line| line.color == COLOR_SYMMETRY && line.dashed)
                .expect("symmetry dashed line");
            assert!((dashed.width - SYMMETRY_WIDTH).abs() < 1e-6);
            let lo = dashed.from.x.min(dashed.to.x);
            let hi = dashed.from.x.max(dashed.to.x);
            assert!(approx(lo, -d32) && approx(hi, d32));
            assert!(approx(dashed.from.z, CANDLE_BOTTOM_Z as f32));
            assert!(approx(dashed.to.z, CANDLE_BOTTOM_Z as f32));
            let ticks: Vec<&Line> = scene
                .lines
                .iter()
                .filter(|line| line.color == COLOR_SYMMETRY && !line.dashed)
                .collect();
            assert_eq!(ticks.len(), 3, "ticks at the mirror and both midpoints");
            assert!(
                ticks.iter().any(|tick| {
                    approx(tick.from.x, 0.0)
                        && approx(tick.to.x, 0.0)
                        && (tick.from.z - tick.to.z).abs() > 0.1
                }),
                "mirror-intersection tick missing at d={d}"
            );
            let left = intern_label(format!("物距 = {d:.1} 格"));
            let right = intern_label(format!("像距 = {d:.1} 格"));
            let left_label = scene
                .labels
                .iter()
                .find(|label| label.text == left)
                .expect("object distance label");
            let right_label = scene
                .labels
                .iter()
                .find(|label| label.text == right)
                .expect("image distance label");
            assert!((left_label.at.x + d32 * 0.5).abs() < 1e-4);
            assert!((right_label.at.x - d32 * 0.5).abs() < 1e-4);

            // Hiding the rays keeps both the symmetry markers and the labels.
            sim.trigger_action("toggle_rays").unwrap();
            let off = sim.output().scene;
            assert!(
                off.lines
                    .iter()
                    .any(|line| line.color == COLOR_SYMMETRY && line.dashed)
            );
            assert!(has_label(&off, left));
            assert!(has_label(&off, right));
        }
    }

    #[test]
    fn eye_and_contact_shadows_are_present() {
        for d in [2.0, 4.0, 7.0] {
            let scene = sim_at(d, 0.0).output().scene;
            let eyeball = scene
                .spheres
                .iter()
                .find(|sphere| sphere.color == COLOR_EYE_WHITE)
                .expect("eyeball");
            assert!(approx(eyeball.center.x, EYE_X as f32));
            assert!(approx(eyeball.center.z, EYE_Z as f32));
            assert!(eyeball.center.y.abs() < 1e-6);
            assert!((eyeball.radius - EYE_RADIUS).abs() < 1e-6);
            let pupil = scene
                .spheres
                .iter()
                .find(|sphere| sphere.color == COLOR_PUPIL)
                .expect("pupil");
            assert!(pupil.radius < eyeball.radius);
            assert!(pupil.center.x > eyeball.center.x, "pupil faces the mirror");
            assert!(
                pupil.center.y < eyeball.center.y,
                "pupil sits on the camera-facing side"
            );
            let offset = ((pupil.center.x - eyeball.center.x).powi(2)
                + (pupil.center.y - eyeball.center.y).powi(2)
                + (pupil.center.z - eyeball.center.z).powi(2))
            .sqrt();
            assert!(
                offset + pupil.radius > eyeball.radius,
                "pupil must protrude to stay visible"
            );
            assert!(has_label(&scene, "眼睛 (eye)"));

            assert_eq!(scene.shadows.len(), 2);
            let candle_shadow = scene
                .shadows
                .iter()
                .find(|shadow| approx(shadow.center.x, -d as f32))
                .expect("candle contact shadow");
            assert!(candle_shadow.center.y.abs() < 1e-6);
            assert_eq!(candle_shadow.center.z, 0.0);
            assert!((candle_shadow.radius_x - 0.7).abs() < 1e-6);
            assert!((candle_shadow.radius_y - 0.7).abs() < 1e-6);
            assert_eq!(candle_shadow.alpha, 90);
            let mirror_shadow = scene
                .shadows
                .iter()
                .find(|shadow| shadow.center.x.abs() < 1e-6)
                .expect("mirror bottom shadow");
            assert!(mirror_shadow.center.y.abs() < 1e-6);
            assert_eq!(mirror_shadow.center.z, 0.0);
            assert!((mirror_shadow.radius_x - 0.6).abs() < 1e-6);
            assert!((mirror_shadow.radius_y - 4.2).abs() < 1e-6);
            assert_eq!(mirror_shadow.alpha, 90);
        }
    }

    #[test]
    fn hiding_rays_removes_ray_geometry_but_keeps_image_and_symmetry() {
        let mut sim = PlaneMirrorSim::new();
        let on = sim.output();
        assert!(on.scene.lines.iter().any(|line| line.color == COLOR_RAY));
        sim.trigger_action("toggle_rays").unwrap();
        let off = sim.output();
        assert!(
            off.scene.lines.iter().all(|line| line.color != COLOR_RAY),
            "arrowheads and rays must disappear"
        );
        for color in [
            COLOR_RAY_EXTENSION,
            COLOR_NORMAL,
            COLOR_INCIDENT_ARC,
            COLOR_REFLECT_ARC,
        ] {
            assert!(
                off.scene.lines.iter().all(|line| line.color != color),
                "ray-dependent line colour must disappear"
            );
        }
        for text in [
            "入射光线 (incident ray)",
            "反射光线 (reflected ray)",
            "法线 (normal)",
            "入射角 θᵢ = 7.1°",
            "反射角 θᵣ = 7.1°",
        ] {
            assert!(!has_label(&off.scene, text), "ray label must hide: {text}");
        }
        // The virtual image, the symmetry markers and the eye remain.
        assert!(
            off.scene
                .unlit_polygons
                .iter()
                .any(|poly| poly.color == COLOR_IMAGE_BODY)
        );
        assert!(has_label(
            &off.scene,
            "虚像 (virtual image)（不是真实光线会聚）"
        ));
        assert!(
            off.scene
                .lines
                .iter()
                .any(|line| line.color == COLOR_SYMMETRY && line.dashed)
        );
        assert!(has_label(&off.scene, "物距 = 4.0 格"));
        assert!(has_label(&off.scene, "像距 = 4.0 格"));
        assert!(
            off.scene
                .spheres
                .iter()
                .any(|sphere| sphere.color == COLOR_EYE_WHITE)
        );

        sim.trigger_action("toggle_rays").unwrap();
        let back = sim.output();
        assert_eq!(back.scene.lines, on.scene.lines);
        assert_eq!(back.scene.labels, on.scene.labels);
    }

    #[test]
    fn hiding_virtual_image_removes_image_but_keeps_rays_and_symmetry() {
        let mut sim = PlaneMirrorSim::new();
        let on = sim.output();
        sim.trigger_action("toggle_image").unwrap();
        let off = sim.output();
        for color in [
            COLOR_IMAGE_BODY,
            COLOR_IMAGE_RIM,
            COLOR_IMAGE_FLAME_OUTER,
            COLOR_IMAGE_FLAME_INNER,
        ] {
            assert!(
                off.scene
                    .unlit_polygons
                    .iter()
                    .chain(off.scene.polygons.iter())
                    .all(|poly| poly.color != color),
                "image polygon must disappear"
            );
        }
        assert!(
            off.scene
                .lines
                .iter()
                .all(|line| line.color != COLOR_IMAGE_WICK)
        );
        assert!(!has_label(
            &off.scene,
            "虚像 (virtual image)（不是真实光线会聚）"
        ));
        // Rays and symmetry annotations stay.
        assert!(
            off.scene
                .lines
                .iter()
                .any(|line| line.color == COLOR_RAY && line.width == RAY_WIDTH)
        );
        for text in [
            "入射光线 (incident ray)",
            "反射光线 (reflected ray)",
            "物距 = 4.0 格",
            "像距 = 4.0 格",
        ] {
            assert!(has_label(&off.scene, text), "must remain: {text}");
        }
        assert!(
            off.scene
                .polygons
                .iter()
                .any(|poly| poly.color == COLOR_CANDLE_BODY)
        );

        sim.trigger_action("toggle_image").unwrap();
        let back = sim.output();
        assert_eq!(back, on);
    }

    #[test]
    fn all_scene_primitives_are_finite_across_distances_and_times() {
        for step in 0..=10 {
            let d = 2.0 + 0.5 * step as f64;
            for time in [0.0, 0.6, 1.7, f64::NAN, f64::INFINITY, -3.0] {
                let out = sim_at(d, time).output();
                assert_scene_finite(&out.scene);
                let inset = out.inset.expect("inset present");
                assert_scene_finite(&inset.scene);
                for label in &out.scene.labels {
                    assert!(!label.text.is_empty());
                }
            }
        }
        // Non-finite time behaves like t = 0.
        let nan = sim_at(4.0, f64::NAN).output();
        let zero = sim_at(4.0, 0.0).output();
        assert_eq!(nan, zero);
        // Finite time drives the subtle flame flicker only.
        let later = sim_at(4.0, 0.4).output();
        assert_ne!(later.scene, zero.scene);
        assert_eq!(later.readouts, zero.readouts);
    }
}
