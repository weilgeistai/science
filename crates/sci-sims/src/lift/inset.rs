//! Close-up inset for the CO₂ balloon lift: a pink balloon above a small
//! basket, a cyan upward buoyancy arrow and a red downward weight arrow whose
//! lengths follow the current forces, plus the leak/plug indicator and a
//! dynamic caption explaining how the lift works.

use sci_core::{InsetScene, Label, Line, Polygon, Rgba, Scene3D, Sphere, Vec3};

const INSET_TITLE: &str = "提篮原理 (how the lift works)";
const CAPTION_PLUGGED: &str = "漏孔堵住了：副产物留在篮里，篮子太重升不起来";
const CAPTION_LIFT: &str = "浮力大于总重：副产物漏出去变轻，篮子升起来了！";
const CAPTION_LOW: &str = "副产物从漏孔漏出去，篮子变轻，浮力慢慢变大";

const ANCHOR_X: f32 = 4.0;
const ANCHOR_Z: f32 = 3.0;
const BALLOON_CENTER: Vec3 = Vec3::new(0.0, 0.0, 1.45);
const BALLOON_RADIUS: f32 = 1.0;
const BASKET_CENTER_Z: f32 = -1.3;
const BASKET_HALF_WIDTH: f32 = 0.6;
const BASKET_HALF_HEIGHT: f32 = 0.28;
const BASKET_HANDLE_TOP_Z: f32 = -0.62;
const BASKET_HANDLE_HALF_GAP: f32 = 0.36;
const ARROW_X_UP: f32 = -1.8;
const ARROW_X_DOWN: f32 = 1.8;
const UP_ARROW_START_Z: f32 = -0.2;
const DOWN_ARROW_START_Z: f32 = 0.2;
const ARROW_MIN_LEN: f32 = 0.8;
const ARROW_SCALE: f32 = 20.0;
const ARROW_MAX_LEN: f32 = 2.6;
const ARROW_WIDTH: f32 = 0.2;
const ARROW_HEAD_LEN: f32 = 0.55;
const ARROW_HEAD_SPREAD: f32 = 0.28;
const LABEL_GAP: f32 = 0.45;
const LABEL_SIZE: f32 = 8.0;
const LIFT_LABEL_Z: f32 = 2.75;
const LIFT_LABEL_SIZE: f32 = 9.0;
const PLUG_X_Z: f32 = -2.1;
const PLUG_X_HALF: f32 = 0.22;
const PLUG_X_WIDTH: f32 = 0.16;
const DROP_COUNT: usize = 3;
const DROP_RADIUS: f32 = 0.13;
const DROP_X_SPACING: f32 = 0.45;
const DROP_Z_START: f32 = -1.95;
const DROP_Z_STEP: f32 = 0.28;
const BOTTOM_LABEL_Z: f32 = -2.75;

const COLOR_ANCHOR: Rgba = Rgba::with_alpha(0, 0, 0, 0);
const COLOR_BALLOON: Rgba = Rgba::with_alpha(252, 165, 165, 200);
const COLOR_BASKET: Rgba = Rgba::rgb(180, 138, 90);
const COLOR_ROPE: Rgba = Rgba::rgb(148, 163, 184);
const COLOR_UP: Rgba = Rgba::rgb(56, 189, 248);
const COLOR_DOWN: Rgba = Rgba::rgb(239, 68, 68);
const COLOR_DROP: Rgba = Rgba::with_alpha(125, 211, 252, 200);
const COLOR_TEXT: Rgba = Rgba::rgb(241, 245, 249);
const COLOR_LIFT: Rgba = Rgba::rgb(253, 224, 71);

/// Arrow length for a force value: `0.8 + value / 20`, clamped to 2.6.
fn arrow_length(value: f64) -> f32 {
    let value = if value.is_finite() { value } else { 0.0 };
    (ARROW_MIN_LEN as f64 + value / ARROW_SCALE as f64).clamp(0.0, ARROW_MAX_LEN as f64) as f32
}

/// Pushes one vertical arrow (shaft + two head strokes) in the xz plane.
fn push_vertical_arrow(scene: &mut Scene3D, x: f32, from_z: f32, to_z: f32, color: Rgba) {
    let from = Vec3::new(x, 0.0, from_z);
    let to = Vec3::new(x, 0.0, to_z);
    scene.lines.push(Line {
        from,
        to,
        color,
        width: ARROW_WIDTH,
        dashed: false,
    });
    let dir = (to - from).normalized_or(Vec3::new(0.0, 0.0, 1.0));
    let perp = Vec3::new(-dir.z, 0.0, dir.x);
    for sign in [-1.0_f32, 1.0] {
        scene.lines.push(Line {
            from: to,
            to: to - dir * ARROW_HEAD_LEN + perp * (ARROW_HEAD_SPREAD * sign),
            color,
            width: ARROW_WIDTH,
            dashed: false,
        });
    }
}

fn caption_for(buoyancy: f64, weight: f64, plug_closed: bool) -> &'static str {
    if plug_closed {
        CAPTION_PLUGGED
    } else if buoyancy > weight {
        CAPTION_LIFT
    } else {
        CAPTION_LOW
    }
}

/// Builds the close-up inset for the given current buoyancy, weight and
/// leak/plug state.
pub(crate) fn build_inset(
    buoyancy: f64,
    weight: f64,
    plug_closed: bool,
    leaking: bool,
) -> InsetScene {
    let buoyancy = if buoyancy.is_finite() { buoyancy } else { 0.0 };
    let weight = if weight.is_finite() { weight } else { 0.0 };
    let mut scene = Scene3D::default();
    // Transparent anchors keep the inset framing identical in every state.
    for x in [-ANCHOR_X, ANCHOR_X] {
        for z in [-ANCHOR_Z, ANCHOR_Z] {
            scene.spheres.push(Sphere {
                center: Vec3::new(x, 0.0, z),
                radius: 0.01,
                color: COLOR_ANCHOR,
            });
        }
    }

    // Balloon above.
    scene.spheres.push(Sphere {
        center: BALLOON_CENTER,
        radius: BALLOON_RADIUS,
        color: COLOR_BALLOON,
    });

    // Small basket below: rectangle body plus a V-shaped handle.
    let basket_bottom = BASKET_CENTER_Z - BASKET_HALF_HEIGHT;
    let basket_top = BASKET_CENTER_Z + BASKET_HALF_HEIGHT;
    scene.polygons.push(Polygon {
        corners: vec![
            Vec3::new(-BASKET_HALF_WIDTH, 0.0, basket_bottom),
            Vec3::new(BASKET_HALF_WIDTH, 0.0, basket_bottom),
            Vec3::new(BASKET_HALF_WIDTH, 0.0, basket_top),
            Vec3::new(-BASKET_HALF_WIDTH, 0.0, basket_top),
        ],
        color: COLOR_BASKET,
    });
    for sign in [-1.0_f32, 1.0] {
        scene.lines.push(Line {
            from: Vec3::new(sign * BASKET_HANDLE_HALF_GAP, 0.0, basket_top),
            to: Vec3::new(0.0, 0.0, BASKET_HANDLE_TOP_Z),
            color: COLOR_ROPE,
            width: 0.1,
            dashed: false,
        });
    }

    // Buoyancy arrow pointing up (cyan) and weight arrow pointing down (red).
    let up_len = arrow_length(buoyancy);
    push_vertical_arrow(
        &mut scene,
        ARROW_X_UP,
        UP_ARROW_START_Z,
        UP_ARROW_START_Z + up_len,
        COLOR_UP,
    );
    scene.labels.push(Label {
        at: Vec3::new(ARROW_X_UP, 0.0, UP_ARROW_START_Z + up_len + LABEL_GAP),
        text: "浮力 (buoyancy)",
        color: COLOR_UP,
        size: LABEL_SIZE,
    });
    let down_len = arrow_length(weight);
    push_vertical_arrow(
        &mut scene,
        ARROW_X_DOWN,
        DOWN_ARROW_START_Z,
        DOWN_ARROW_START_Z - down_len,
        COLOR_DOWN,
    );
    scene.labels.push(Label {
        at: Vec3::new(ARROW_X_DOWN, 0.0, DOWN_ARROW_START_Z - down_len - LABEL_GAP),
        text: "总重 (weight)",
        color: COLOR_DOWN,
        size: LABEL_SIZE,
    });

    // Plug cross or leaking droplets below the basket.
    if plug_closed {
        let cross = [
            (
                Vec3::new(-PLUG_X_HALF, 0.0, PLUG_X_Z - PLUG_X_HALF),
                Vec3::new(PLUG_X_HALF, 0.0, PLUG_X_Z + PLUG_X_HALF),
            ),
            (
                Vec3::new(-PLUG_X_HALF, 0.0, PLUG_X_Z + PLUG_X_HALF),
                Vec3::new(PLUG_X_HALF, 0.0, PLUG_X_Z - PLUG_X_HALF),
            ),
        ];
        for (from, to) in cross {
            scene.lines.push(Line {
                from,
                to,
                color: COLOR_DOWN,
                width: PLUG_X_WIDTH,
                dashed: false,
            });
        }
        scene.labels.push(Label {
            at: Vec3::new(0.0, 0.0, BOTTOM_LABEL_Z),
            text: "堵住了 (plugged)",
            color: COLOR_DOWN,
            size: LABEL_SIZE,
        });
    } else if leaking {
        for i in 0..DROP_COUNT {
            let x = (i as f32 - (DROP_COUNT as f32 - 1.0) * 0.5) * DROP_X_SPACING;
            let z = DROP_Z_START - i as f32 * DROP_Z_STEP;
            scene.spheres.push(Sphere {
                center: Vec3::new(x, 0.0, z),
                radius: DROP_RADIUS,
                color: COLOR_DROP,
            });
        }
        scene.labels.push(Label {
            at: Vec3::new(0.0, 0.0, BOTTOM_LABEL_Z),
            text: "副产物漏出 (leak)",
            color: COLOR_TEXT,
            size: LABEL_SIZE,
        });
    }

    if buoyancy > weight {
        scene.labels.push(Label {
            at: Vec3::new(0.0, 0.0, LIFT_LABEL_Z),
            text: "升起来！(lift off)",
            color: COLOR_LIFT,
            size: LIFT_LABEL_SIZE,
        });
    }

    InsetScene {
        title: INSET_TITLE.to_owned(),
        caption: caption_for(buoyancy, weight, plug_closed).to_owned(),
        scene,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn has_label(inset: &InsetScene, text: &str) -> bool {
        inset.scene.labels.iter().any(|label| label.text == text)
    }

    fn up_arrow_length(inset: &InsetScene) -> f32 {
        let shaft = inset
            .scene
            .lines
            .iter()
            .find(|line| {
                line.color == COLOR_UP
                    && (line.from.x - line.to.x).abs() < 1e-6
                    && line.to.z > line.from.z
            })
            .expect("upward cyan shaft");
        (shaft.to.z - shaft.from.z).abs()
    }

    fn down_arrow_length(inset: &InsetScene) -> f32 {
        let shaft = inset
            .scene
            .lines
            .iter()
            .find(|line| {
                line.color == COLOR_DOWN
                    && (line.from.x - line.to.x).abs() < 1e-6
                    && line.to.z < line.from.z
            })
            .expect("downward red shaft");
        (shaft.from.z - shaft.to.z).abs()
    }

    #[test]
    fn inset_shows_forces_leak_and_dynamic_caption() {
        let low = build_inset(10.0, 60.0, false, true);
        assert_eq!(low.title, "提篮原理 (how the lift works)");
        assert!(
            low.caption.contains("副产物") && low.caption.contains("漏"),
            "caption: {}",
            low.caption
        );
        assert!(!low.caption.contains("升起来"));
        assert_eq!(low.caption, "副产物从漏孔漏出去，篮子变轻，浮力慢慢变大");
        assert!(has_label(&low, "浮力 (buoyancy)"));
        assert!(has_label(&low, "总重 (weight)"));
        assert!(has_label(&low, "副产物漏出 (leak)"));
        assert!(!has_label(&low, "堵住了 (plugged)"));
        assert!(!has_label(&low, "升起来！(lift off)"));
        let drops = low
            .scene
            .spheres
            .iter()
            .filter(|sphere| sphere.color == COLOR_DROP)
            .count();
        assert_eq!(drops, 3);
        assert!(low.scene.spheres.iter().any(|sphere| {
            sphere.color == COLOR_BALLOON && (sphere.radius - BALLOON_RADIUS).abs() < 1e-5
        }));
        assert!(
            low.scene
                .polygons
                .iter()
                .any(|polygon| polygon.color == COLOR_BASKET)
        );
        // Arrows point the right way and follow the pinned length formula.
        let up_len = up_arrow_length(&low);
        let down_len = down_arrow_length(&low);
        assert!((up_len - (0.8 + 10.0 / 20.0)).abs() < 1e-4, "up {up_len}");
        assert!((down_len - 2.6).abs() < 1e-4, "down is clamped: {down_len}");

        // Buoyancy > weight: caption and lift-off label switch over.
        let lift = build_inset(39.6, 27.0, false, true);
        assert!(lift.caption.contains("升起来"));
        assert_eq!(
            lift.caption,
            "浮力大于总重：副产物漏出去变轻，篮子升起来了！"
        );
        assert!(has_label(&lift, "升起来！(lift off)"));
        let lift_up = up_arrow_length(&lift);
        assert!(
            lift_up > up_len,
            "longer buoyancy arrow: {up_len} -> {lift_up}"
        );
        assert!((lift_up - 2.6).abs() < 1e-4);
        let lift_down = down_arrow_length(&lift);
        assert!(
            lift_down < down_len,
            "lighter weight arrow: {down_len} -> {lift_down}"
        );
        assert!((lift_down - (0.8 + 27.0 / 20.0)).abs() < 1e-4);

        // Plugged: no droplets, a red cross, plugged caption + label.
        let plugged = build_inset(10.0, 60.0, true, false);
        assert!(plugged.caption.contains("堵住"));
        assert_eq!(
            plugged.caption,
            "漏孔堵住了：副产物留在篮里，篮子太重升不起来"
        );
        assert!(has_label(&plugged, "堵住了 (plugged)"));
        assert!(!has_label(&plugged, "副产物漏出 (leak)"));
        assert!(!has_label(&plugged, "升起来！(lift off)"));
        assert_eq!(
            plugged
                .scene
                .spheres
                .iter()
                .filter(|sphere| sphere.color == COLOR_DROP)
                .count(),
            0
        );
        let cross = plugged
            .scene
            .lines
            .iter()
            .filter(|line| line.color == COLOR_DOWN && line.width == PLUG_X_WIDTH)
            .count();
        assert_eq!(cross, 2);

        // Framing anchors, determinism and finite vertices.
        for inset in [&low, &lift, &plugged] {
            for sphere in &inset.scene.spheres {
                assert!(sphere.center.is_finite() && sphere.radius.is_finite());
                assert!(
                    sphere.center.x.abs() <= ANCHOR_X + 1e-4
                        && sphere.center.z.abs() <= ANCHOR_Z + 1e-4,
                    "inset sphere escapes framing: {:?}",
                    sphere.center
                );
            }
            for line in &inset.scene.lines {
                assert!(line.from.is_finite() && line.to.is_finite() && line.width.is_finite());
            }
            for polygon in &inset.scene.polygons {
                assert!(polygon.corners.len() >= 3);
                assert!(polygon.corners.iter().all(|corner| corner.is_finite()));
            }
            for label in &inset.scene.labels {
                assert!(label.at.is_finite() && label.size.is_finite());
            }
            let anchors: Vec<&Sphere> = inset
                .scene
                .spheres
                .iter()
                .filter(|sphere| sphere.color == COLOR_ANCHOR)
                .collect();
            assert_eq!(anchors.len(), 4, "framing anchors");
            for x in [-ANCHOR_X, ANCHOR_X] {
                for z in [-ANCHOR_Z, ANCHOR_Z] {
                    assert!(
                        anchors.iter().any(|sphere| {
                            (sphere.center.x - x).abs() < 1e-5 && (sphere.center.z - z).abs() < 1e-5
                        }),
                        "missing anchor ({x}, {z})"
                    );
                }
            }
        }
        assert_eq!(
            build_inset(39.6, 27.0, false, true),
            build_inset(39.6, 27.0, false, true)
        );
        assert_eq!(
            build_inset(10.0, 60.0, false, true),
            build_inset(10.0, 60.0, false, true)
        );
    }
}
