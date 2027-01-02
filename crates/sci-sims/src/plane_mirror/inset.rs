//! Close-up inset "imaging rule": a front-view enlargement of the mirror, the
//! candle in front of it and the translucent virtual image behind it, with a
//! horizontal dashed line through the mirror showing `object distance = image
//! distance`.

use sci_core::{InsetScene, Label, Line, Polygon, Rgba, Scene3D, Sphere, Vec3};

use super::geometry;
use super::scene::{
    COLOR_IMAGE_LABEL, COLOR_MIRROR_FILL, ellipse_corners, flame_corners, intern_label, mirror_x,
    rect_corners,
};

const INSET_TITLE: &str = "平面镜成像特点 (imaging rule)";
const INSET_CAPTION: &str =
    "像与物到镜面的距离相等、大小相等，关于镜面对称（虚像不能承接在光屏上）";

// ---- Frame and anchors ----
const ANCHOR_MARGIN_X: f32 = 3.5;
const ANCHOR_Z_BOTTOM: f32 = -3.5;
const ANCHOR_Z_TOP: f32 = 6.5;
const ANCHOR_RADIUS: f32 = 0.01;

// ---- Mirror ----
const MIRROR_HALF_THICKNESS: f32 = 0.2;
const MIRROR_Z_MIN: f32 = -0.1;
const MIRROR_Z_MAX: f32 = 5.6;
const MIRROR_LINE_WIDTH: f32 = 0.22;
const FRAME_HALF_WIDTH: f32 = 0.42;
const FRAME_Z_MIN: f32 = -0.3;
const FRAME_Z_MAX: f32 = 5.8;
const FRAME_WIDTH: f32 = 0.07;
const MIRROR_LABEL_Z: f32 = 6.15;

// ---- Candle ----
const CANDLE_HALF_WIDTH: f32 = 0.35;
const CANDLE_HEIGHT: f32 = 2.0;
const CANDLE_RIM_HEIGHT: f32 = 0.08;
const CANDLE_RIM_SEGMENTS: usize = 12;
const FLAME_BASE_Z: f32 = 2.1;
const FLAME_HEIGHT: f32 = 0.3;
const FLAME_HALF_WIDTH: f32 = 0.2;
const INNER_FLAME_HALF_WIDTH: f32 = 0.1;
const CANDLE_LABEL_Z: f32 = 2.9;

// ---- Measurement ----
const SYMMETRY_Z: f32 = -0.4;
const TICK_HALF_HEIGHT: f32 = 0.22;
const DASH_WIDTH: f32 = 0.07;
const DISTANCE_LABEL_Z: f32 = -0.95;

// ---- Styling ----
const COLOR_MIRROR_LINE: Rgba = Rgba::rgb(125, 211, 252);
const COLOR_FRAME: Rgba = Rgba::rgb(148, 163, 184);
const COLOR_CANDLE_BODY: Rgba = Rgba::rgb(251, 191, 36);
const COLOR_CANDLE_RIM: Rgba = Rgba::rgb(254, 240, 138);
const COLOR_FLAME_OUTER: Rgba = Rgba::rgb(251, 146, 60);
const COLOR_FLAME_INNER: Rgba = Rgba::rgb(253, 224, 71);
const COLOR_IMAGE_BODY: Rgba = Rgba::with_alpha(251, 191, 36, 105);
const COLOR_IMAGE_RIM: Rgba = Rgba::with_alpha(254, 240, 138, 100);
const COLOR_IMAGE_FLAME_OUTER: Rgba = Rgba::with_alpha(251, 146, 60, 95);
const COLOR_IMAGE_FLAME_INNER: Rgba = Rgba::with_alpha(253, 224, 71, 90);
const COLOR_ANCHOR: Rgba = Rgba::with_alpha(0, 0, 0, 0);
const COLOR_DASH: Rgba = Rgba::rgb(226, 232, 240);
const COLOR_TEXT: Rgba = Rgba::rgb(226, 232, 240);

/// Builds the close-up imaging-rule inset for the given object distance.
pub(crate) fn build_inset(distance: f64) -> InsetScene {
    let d = geometry(distance).distance as f32;
    let mut scene = Scene3D::default();
    add_anchors(&mut scene, d);
    add_mirror(&mut scene);
    add_candles(&mut scene, d);
    add_measurement(&mut scene, d);
    scene.labels.push(Label {
        at: Vec3::new(0.0, 0.0, MIRROR_LABEL_Z),
        text: "镜面",
        color: COLOR_TEXT,
        size: 10.0,
    });
    InsetScene {
        title: INSET_TITLE.to_owned(),
        caption: INSET_CAPTION.to_owned(),
        scene,
    }
}

/// Four transparent corner anchors at x = ±(d + 3.5) and top/bottom z so the
/// framing stays stable while the object distance changes.
fn add_anchors(scene: &mut Scene3D, d: f32) {
    let far_x = d + ANCHOR_MARGIN_X;
    for x in [-far_x, far_x] {
        for z in [ANCHOR_Z_BOTTOM, ANCHOR_Z_TOP] {
            scene.spheres.push(Sphere {
                center: Vec3::new(x, 0.0, z),
                radius: ANCHOR_RADIUS,
                color: COLOR_ANCHOR,
            });
        }
    }
}

/// Thin translucent mirror sheet, thick light-blue mirror line and frame.
fn add_mirror(scene: &mut Scene3D) {
    scene.unlit_polygons.push(Polygon {
        corners: rect_corners(0.0, MIRROR_HALF_THICKNESS, MIRROR_Z_MIN, MIRROR_Z_MAX),
        color: COLOR_MIRROR_FILL,
    });
    scene.lines.push(Line {
        from: Vec3::new(0.0, 0.0, MIRROR_Z_MIN),
        to: Vec3::new(0.0, 0.0, MIRROR_Z_MAX),
        color: COLOR_MIRROR_LINE,
        width: MIRROR_LINE_WIDTH,
        dashed: false,
    });
    let corners = [
        (-FRAME_HALF_WIDTH, FRAME_Z_MIN),
        (FRAME_HALF_WIDTH, FRAME_Z_MIN),
        (FRAME_HALF_WIDTH, FRAME_Z_MAX),
        (-FRAME_HALF_WIDTH, FRAME_Z_MAX),
    ];
    for index in 0..corners.len() {
        let (x0, z0) = corners[index];
        let (x1, z1) = corners[(index + 1) % corners.len()];
        scene.lines.push(Line {
            from: Vec3::new(x0, 0.0, z0),
            to: Vec3::new(x1, 0.0, z1),
            color: COLOR_FRAME,
            width: FRAME_WIDTH,
            dashed: false,
        });
    }
}

/// Small candle in front of the mirror and its translucent mirror image.
fn add_candles(scene: &mut Scene3D, d: f32) {
    let cx = -d;
    let body = rect_corners(cx, CANDLE_HALF_WIDTH, 0.0, CANDLE_HEIGHT);
    let rim = ellipse_corners(
        cx,
        CANDLE_HEIGHT,
        CANDLE_HALF_WIDTH,
        CANDLE_RIM_HEIGHT,
        CANDLE_RIM_SEGMENTS,
    );
    let outer = flame_corners(cx, FLAME_BASE_Z, FLAME_HEIGHT, FLAME_HALF_WIDTH);
    let inner = flame_corners(
        cx,
        FLAME_BASE_Z + 0.04,
        0.62 * FLAME_HEIGHT,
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
    scene.unlit_polygons.push(Polygon {
        corners: outer.clone(),
        color: COLOR_FLAME_OUTER,
    });
    scene.unlit_polygons.push(Polygon {
        corners: inner.clone(),
        color: COLOR_FLAME_INNER,
    });

    scene.unlit_polygons.push(Polygon {
        corners: mirror_x(&body),
        color: COLOR_IMAGE_BODY,
    });
    scene.unlit_polygons.push(Polygon {
        corners: mirror_x(&rim),
        color: COLOR_IMAGE_RIM,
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
        at: Vec3::new(-d, 0.0, CANDLE_LABEL_Z),
        text: "物体",
        color: COLOR_TEXT,
        size: 10.0,
    });
    scene.labels.push(Label {
        at: Vec3::new(d, 0.0, CANDLE_LABEL_Z),
        text: "虚像",
        color: COLOR_IMAGE_LABEL,
        size: 10.0,
    });
}

/// Horizontal dashed line through the mirror, equal-distance ticks and the
/// object/image distance labels.
fn add_measurement(scene: &mut Scene3D, d: f32) {
    scene.lines.push(Line {
        from: Vec3::new(-d, 0.0, SYMMETRY_Z),
        to: Vec3::new(d, 0.0, SYMMETRY_Z),
        color: COLOR_DASH,
        width: DASH_WIDTH,
        dashed: true,
    });
    for x in [-d, 0.0, d] {
        scene.lines.push(Line {
            from: Vec3::new(x, 0.0, SYMMETRY_Z - TICK_HALF_HEIGHT),
            to: Vec3::new(x, 0.0, SYMMETRY_Z + TICK_HALF_HEIGHT),
            color: COLOR_DASH,
            width: DASH_WIDTH,
            dashed: false,
        });
    }
    scene.labels.push(Label {
        at: Vec3::new(-d * 0.5, 0.0, DISTANCE_LABEL_Z),
        text: intern_label(format!("物距 = {d:.1}")),
        color: COLOR_TEXT,
        size: 10.0,
    });
    scene.labels.push(Label {
        at: Vec3::new(d * 0.5, 0.0, DISTANCE_LABEL_Z),
        text: intern_label(format!("像距 = {d:.1}")),
        color: COLOR_TEXT,
        size: 10.0,
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plane_mirror::{DISTANCE_DEFAULT, DISTANCE_MAX, DISTANCE_MIN};

    fn approx(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    fn has_label(scene: &Scene3D, text: &str) -> bool {
        scene.labels.iter().any(|label| label.text == text)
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

    fn assert_inset_finite(scene: &Scene3D) {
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
    }

    #[test]
    fn inset_title_caption_and_mirror_frame_match_the_spec() {
        let inset = build_inset(4.0);
        assert_eq!(inset.title, "平面镜成像特点 (imaging rule)");
        assert_eq!(
            inset.caption,
            "像与物到镜面的距离相等、大小相等，关于镜面对称（虚像不能承接在光屏上）"
        );
        let scene = &inset.scene;
        let fill = scene
            .unlit_polygons
            .iter()
            .find(|poly| poly.color == COLOR_MIRROR_FILL)
            .expect("inset mirror sheet");
        for corner in &fill.corners {
            assert!(corner.x.abs() <= MIRROR_HALF_THICKNESS + 1e-4);
            assert!(corner.y.abs() < 1e-6);
        }
        let (min_x, max_x, min_z, max_z) = bounds(fill);
        assert!(approx(min_x, -MIRROR_HALF_THICKNESS) && approx(max_x, MIRROR_HALF_THICKNESS));
        assert!(approx(min_z, MIRROR_Z_MIN) && approx(max_z, MIRROR_Z_MAX));

        let mirror_line = scene
            .lines
            .iter()
            .find(|line| line.color == COLOR_MIRROR_LINE)
            .expect("thick mirror line");
        assert!(mirror_line.from.x.abs() < 1e-6 && mirror_line.to.x.abs() < 1e-6);
        assert!((mirror_line.width - MIRROR_LINE_WIDTH).abs() < 1e-6);
        assert!(!mirror_line.dashed);
        assert_eq!(COLOR_MIRROR_LINE, Rgba::rgb(125, 211, 252));

        let frame: Vec<&Line> = scene
            .lines
            .iter()
            .filter(|line| line.color == COLOR_FRAME && line.width == FRAME_WIDTH)
            .collect();
        assert_eq!(frame.len(), 4, "frame has four sides");
        for text in ["镜面", "物体", "虚像", "物距 = 4.0", "像距 = 4.0"] {
            assert!(has_label(scene, text), "missing inset label {text}");
        }
        assert!(
            scene
                .polygons
                .iter()
                .any(|poly| poly.color == COLOR_CANDLE_BODY)
        );
        assert!(
            scene
                .labels
                .iter()
                .any(|label| label.text == "物体" && label.at.x < 0.0)
        );
        assert!(
            scene
                .labels
                .iter()
                .any(|label| label.text == "虚像" && label.at.x > 0.0)
        );
    }

    #[test]
    fn inset_anchors_are_stable_and_cover_content_for_every_distance() {
        for step in 0..=10 {
            let d = 2.0 + 0.5 * step as f64;
            let inset = build_inset(d);
            let scene = &inset.scene;
            let d32 = d as f32;
            let anchors: Vec<&Sphere> = scene
                .spheres
                .iter()
                .filter(|sphere| sphere.color == COLOR_ANCHOR)
                .collect();
            assert_eq!(anchors.len(), 4);
            for sphere in &anchors {
                assert_eq!(sphere.radius, ANCHOR_RADIUS);
                assert_eq!(sphere.color.a, 0);
                assert!(sphere.center.y.abs() < 1e-6);
                assert!(
                    approx(sphere.center.x.abs(), d32 + ANCHOR_MARGIN_X),
                    "anchor x {} must track d + margin at d={d}",
                    sphere.center.x
                );
                assert!(
                    approx(sphere.center.z, ANCHOR_Z_BOTTOM)
                        || approx(sphere.center.z, ANCHOR_Z_TOP)
                );
            }
            let far = d32 + ANCHOR_MARGIN_X;
            let check = |point: Vec3| {
                assert!(
                    point.x >= -far - 1e-3 && point.x <= far + 1e-3,
                    "x {} outside anchors at d={d}",
                    point.x
                );
                assert!(
                    point.z >= ANCHOR_Z_BOTTOM - 1e-3 && point.z <= ANCHOR_Z_TOP + 1e-3,
                    "z {} outside anchors at d={d}",
                    point.z
                );
                assert!(point.y.abs() < 1e-6);
            };
            for line in &scene.lines {
                check(line.from);
                check(line.to);
            }
            for poly in scene.polygons.iter().chain(scene.unlit_polygons.iter()) {
                for corner in &poly.corners {
                    check(*corner);
                }
            }
            for label in &scene.labels {
                check(label.at);
            }
            for sphere in &scene.spheres {
                check(sphere.center);
            }
            assert_inset_finite(scene);
        }
    }

    #[test]
    fn inset_image_is_mirror_symmetric_and_translucent_for_every_distance() {
        for step in 0..=10 {
            let d = 2.0 + 0.5 * step as f64;
            let inset = build_inset(d);
            let scene = &inset.scene;
            let d32 = d as f32;

            let body = scene
                .polygons
                .iter()
                .find(|poly| poly.color == COLOR_CANDLE_BODY)
                .expect("inset candle body");
            let image = scene
                .unlit_polygons
                .iter()
                .find(|poly| poly.color == COLOR_IMAGE_BODY)
                .expect("inset image body");
            assert_eq!(body.corners.len(), image.corners.len());
            let (min_x, _, _, _) = bounds(body);
            assert!(approx(min_x, -d32 - CANDLE_HALF_WIDTH));
            for (obj, img) in body.corners.iter().zip(&image.corners) {
                assert!(
                    (img.x + obj.x).abs() < 1e-4,
                    "inset image must mirror the object at d={d}"
                );
                assert!((img.z - obj.z).abs() < 1e-4);
            }
            let (imin_x, imax_x, imin_z, imax_z) = bounds(image);
            assert!(approx(imin_x, d32 - CANDLE_HALF_WIDTH));
            assert!(approx(imax_x, d32 + CANDLE_HALF_WIDTH));
            assert!(image.color.a < body.color.a && (90..=110).contains(&image.color.a));

            let outer = scene
                .unlit_polygons
                .iter()
                .find(|poly| poly.color == COLOR_FLAME_OUTER)
                .expect("inset flame");
            let image_outer = scene
                .unlit_polygons
                .iter()
                .find(|poly| poly.color == COLOR_IMAGE_FLAME_OUTER)
                .expect("inset image flame");
            for (obj, img) in outer.corners.iter().zip(&image_outer.corners) {
                assert!((img.x + obj.x).abs() < 1e-4);
                assert!((img.z - obj.z).abs() < 1e-4);
            }
            assert!(
                image_outer.color.a < outer.color.a && (90..=110).contains(&image_outer.color.a)
            );
            let tip_z = outer
                .corners
                .iter()
                .map(|c| c.z)
                .fold(f32::NEG_INFINITY, f32::max);
            assert!((tip_z - 2.4).abs() < 1e-4, "inset flame tip {tip_z}");
            assert!(imin_z.is_finite() && imax_z.is_finite());

            // Dashed measurement line crosses the mirror and joins the candles.
            let dashed = scene
                .lines
                .iter()
                .find(|line| line.color == COLOR_DASH && line.dashed)
                .expect("inset measurement dash");
            let lo = dashed.from.x.min(dashed.to.x);
            let hi = dashed.from.x.max(dashed.to.x);
            assert!(approx(lo, -d32) && approx(hi, d32));
            assert!(approx(dashed.from.z, SYMMETRY_Z) && approx(dashed.to.z, SYMMETRY_Z));
            assert!((dashed.width - DASH_WIDTH).abs() < 1e-6);
            let ticks: Vec<&Line> = scene
                .lines
                .iter()
                .filter(|line| line.color == COLOR_DASH && !line.dashed)
                .collect();
            assert_eq!(ticks.len(), 3, "ticks at -d, 0 and +d");
            for x in [-d32, 0.0, d32] {
                assert!(
                    ticks.iter().any(|tick| {
                        approx(tick.from.x, x)
                            && approx(tick.to.x, x)
                            && (tick.from.z - tick.to.z).abs() > 0.1
                    }),
                    "missing tick at x={x} for d={d}"
                );
            }
            assert!(has_label(scene, &format!("物距 = {d:.1}")));
            assert!(has_label(scene, &format!("像距 = {d:.1}")));
        }
    }

    #[test]
    fn inset_is_finite_and_handles_bad_distances() {
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -5.0, 50.0] {
            let inset = build_inset(bad);
            assert_inset_finite(&inset.scene);
            let expected = if bad.is_finite() {
                bad.clamp(DISTANCE_MIN, DISTANCE_MAX)
            } else {
                DISTANCE_DEFAULT
            };
            let far_x = inset
                .scene
                .spheres
                .iter()
                .map(|sphere| sphere.center.x.abs())
                .fold(0.0_f32, f32::max);
            assert!(
                (far_x - (expected as f32 + ANCHOR_MARGIN_X)).abs() < 1e-4,
                "bad distance {bad} must normalise to {expected}"
            );
        }
        assert_eq!(build_inset(f64::NAN), build_inset(DISTANCE_DEFAULT));
        assert_eq!(build_inset(f64::INFINITY), build_inset(DISTANCE_DEFAULT));
        assert_eq!(build_inset(-5.0), build_inset(DISTANCE_MIN));
        assert_eq!(build_inset(50.0), build_inset(DISTANCE_MAX));
        assert_eq!(build_inset(3.0), build_inset(3.0), "inset is deterministic");
    }
}
