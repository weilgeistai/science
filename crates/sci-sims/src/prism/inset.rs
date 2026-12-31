//! Close-up inset "white light is 7 colours": seven coloured beams converge
//! into one white beam that enters a white block.

use sci_core::{InsetScene, Label, Line, Polygon, Rgba, Scene3D, Sphere, Vec3};

use super::SPECTRUM;

const INSET_TITLE: &str = "白光 = 七色光混合 (white light is 7 colors)";
const INSET_CAPTION: &str = "白光不是一种颜色：它由红橙黄绿蓝靛紫七种颜色的光混合而成；棱镜把不同颜色的光折射得不一样多，就分开了";

const ANCHOR_X: f32 = 4.0;
const ANCHOR_Z: f32 = 2.5;
const ANCHOR_RADIUS: f32 = 0.01;

const RAY_START_X: f32 = -3.2;
const RAY_START_Z_BASE: f32 = -1.8;
const RAY_START_Z_STEP: f32 = 0.6;
const RAY_WIDTH: f32 = 0.16;

const BEAM_WIDTH: f32 = 0.30;
const BEAM_PULSE: f32 = 0.04;
const PULSE_PERIOD_SECS: f64 = 2.4;

const WHITE_X_MIN: f32 = 1.2;
const WHITE_X_MAX: f32 = 3.2;
const WHITE_Z_HALF: f32 = 0.9;

const DOT_START_X: f32 = -1.8;
const DOT_SPACING: f32 = 0.6;
const DOT_Z: f32 = -2.1;
const DOT_RADIUS: f32 = 0.15;

const WHITE_LABEL_OFFSET_Z: f32 = 0.65;
const COLORS_LABEL_OFFSET_Z: f32 = 0.3;

const COLOR_ANCHOR: Rgba = Rgba::with_alpha(0, 0, 0, 0);
const COLOR_WHITE: Rgba = Rgba::rgb(255, 255, 255);
const COLOR_TEXT: Rgba = Rgba::rgb(226, 232, 240);

/// Builds the "white light = 7 colours" inset for the given simulation time.
pub(crate) fn build_inset(time: f64) -> InsetScene {
    let mut scene = Scene3D::default();
    // Transparent anchors keep the inset framing fixed.
    for x in [-ANCHOR_X, ANCHOR_X] {
        for z in [-ANCHOR_Z, ANCHOR_Z] {
            scene.spheres.push(Sphere {
                center: Vec3::new(x, 0.0, z),
                radius: ANCHOR_RADIUS,
                color: COLOR_ANCHOR,
            });
        }
    }
    // Seven coloured beams converge from the left onto the origin.
    for (index, (color, _)) in SPECTRUM.iter().enumerate() {
        let z = RAY_START_Z_BASE + index as f32 * RAY_START_Z_STEP;
        scene.lines.push(Line {
            from: Vec3::new(RAY_START_X, 0.0, z),
            to: Vec3::new(0.0, 0.0, 0.0),
            color: *color,
            width: RAY_WIDTH,
            dashed: false,
        });
    }
    // Seven colour dots in a row beneath the beams.
    for (index, (color, _)) in SPECTRUM.iter().enumerate() {
        let x = DOT_START_X + index as f32 * DOT_SPACING;
        scene.spheres.push(Sphere {
            center: Vec3::new(x, 0.0, DOT_Z),
            radius: DOT_RADIUS,
            color: *color,
        });
    }
    // White beam from the meeting point into the white block; its width
    // pulses gently with time.
    let pulse = if time.is_finite() {
        (time / PULSE_PERIOD_SECS * std::f64::consts::TAU).sin() as f32
    } else {
        0.0
    };
    scene.lines.push(Line {
        from: Vec3::new(0.0, 0.0, 0.0),
        to: Vec3::new(WHITE_X_MIN, 0.0, 0.0),
        color: COLOR_WHITE,
        width: BEAM_WIDTH + BEAM_PULSE * pulse,
        dashed: false,
    });
    scene.polygons.push(Polygon {
        corners: vec![
            Vec3::new(WHITE_X_MIN, 0.0, -WHITE_Z_HALF),
            Vec3::new(WHITE_X_MAX, 0.0, -WHITE_Z_HALF),
            Vec3::new(WHITE_X_MAX, 0.0, WHITE_Z_HALF),
            Vec3::new(WHITE_X_MIN, 0.0, WHITE_Z_HALF),
        ],
        color: COLOR_WHITE,
    });
    scene.labels.push(Label {
        at: Vec3::new(
            (WHITE_X_MIN + WHITE_X_MAX) * 0.5,
            0.0,
            WHITE_Z_HALF + WHITE_LABEL_OFFSET_Z,
        ),
        text: "白光 (white light)",
        color: COLOR_TEXT,
        size: 10.0,
    });
    scene.labels.push(Label {
        at: Vec3::new(0.0, 0.0, DOT_Z - COLORS_LABEL_OFFSET_Z),
        text: "红橙黄绿蓝靛紫",
        color: COLOR_TEXT,
        size: 10.0,
    });
    InsetScene {
        title: INSET_TITLE.to_owned(),
        caption: INSET_CAPTION.to_owned(),
        scene,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sci_core::Label;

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

    fn approx(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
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
        for poly in &scene.polygons {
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
    fn inset_shows_seven_colors_mixing_to_white() {
        let inset = build_inset(0.0);
        assert_eq!(inset.title, "白光 = 七色光混合 (white light is 7 colors)");
        assert_eq!(
            inset.caption,
            "白光不是一种颜色：它由红橙黄绿蓝靛紫七种颜色的光混合而成；棱镜把不同颜色的光折射得不一样多，就分开了"
        );

        // Transparent framing anchors at (±4.0, ±2.5).
        let mut anchors: Vec<(f32, f32)> = inset
            .scene
            .spheres
            .iter()
            .filter(|sphere| sphere.color == COLOR_ANCHOR)
            .map(|sphere| (sphere.center.x, sphere.center.z))
            .collect();
        anchors.sort_by(|a, b| {
            a.0.partial_cmp(&b.0)
                .unwrap()
                .then(a.1.partial_cmp(&b.1).unwrap())
        });
        assert_eq!(
            anchors,
            vec![(-4.0, -2.5), (-4.0, 2.5), (4.0, -2.5), (4.0, 2.5)]
        );

        // Seven coloured beams (−3.2, −1.8 + i*0.6) -> origin, plus seven
        // coloured dots in a row at z = −2.1.
        for (index, (color, _)) in SPECTRUM.iter().enumerate() {
            let line = inset
                .scene
                .lines
                .iter()
                .find(|line| line.color == *color)
                .expect("coloured converging line");
            assert!(approx(line.from.x, -3.2));
            assert!(approx(line.from.z, -1.8 + index as f32 * 0.6));
            assert!(approx(line.to.x, 0.0) && approx(line.to.z, 0.0));

            let dot = inset
                .scene
                .spheres
                .iter()
                .find(|sphere| sphere.color == *color)
                .expect("coloured dot");
            assert!(approx(dot.center.x, -1.8 + index as f32 * 0.6));
            assert!(approx(dot.center.z, -2.1));
            assert!(approx(dot.center.y, 0.0));
        }

        // White block on the right x in [1.2, 3.2], z in [−0.9, 0.9].
        let square = inset
            .scene
            .polygons
            .iter()
            .find(|poly| poly.color == COLOR_WHITE)
            .expect("white block");
        let (min_x, max_x, min_z, max_z) = bounds(square);
        assert!(approx(min_x, 1.2) && approx(max_x, 3.2));
        assert!(approx(min_z, -0.9) && approx(max_z, 0.9));

        // White beam from the origin into the white block.
        let beam = inset
            .scene
            .lines
            .iter()
            .find(|line| line.color == COLOR_WHITE)
            .expect("white beam");
        assert!(approx(beam.from.x, 0.0) && approx(beam.from.z, 0.0));
        assert!(approx(beam.to.x, 1.2) && approx(beam.to.z, 0.0));

        // Labels: white-light above the block, colour list below the dots.
        assert!(has_label(&inset.scene, "白光 (white light)"));
        assert!(has_label(&inset.scene, "红橙黄绿蓝靛紫"));
        let white_label = inset
            .scene
            .labels
            .iter()
            .find(|label| label.text == "白光 (white light)")
            .expect("white light label");
        assert!(white_label.at.z > 0.9);
        let colors_label = inset
            .scene
            .labels
            .iter()
            .find(|label| label.text == "红橙黄绿蓝靛紫")
            .expect("colour list label");
        assert!(colors_label.at.z < -2.1);

        // Everything stays finite and inside the anchor frame.
        for time in [0.0, 0.6, 1.2, 1.8] {
            let inset = build_inset(time);
            assert_scene_finite(&inset.scene);
            for sphere in &inset.scene.spheres {
                assert!(sphere.center.x.abs() <= 4.0 + 1e-4);
                assert!(sphere.center.z.abs() <= 2.5 + 1e-4);
            }
            for line in &inset.scene.lines {
                for p in [line.from, line.to] {
                    assert!(p.x.abs() <= 4.0 + 1e-4);
                    assert!(p.z.abs() <= 2.5 + 1e-4);
                }
            }
            for poly in &inset.scene.polygons {
                for corner in &poly.corners {
                    assert!(corner.x.abs() <= 4.0 + 1e-4);
                    assert!(corner.z.abs() <= 2.5 + 1e-4);
                }
            }
            for Label { at, .. } in &inset.scene.labels {
                assert!(at.x.abs() <= 4.0 + 1e-4);
                assert!(at.z.abs() <= 2.5 + 1e-4);
            }
            let beam = inset
                .scene
                .lines
                .iter()
                .find(|line| line.color == COLOR_WHITE)
                .expect("white beam");
            assert!(
                (0.25..=0.35).contains(&beam.width),
                "beam width {}",
                beam.width
            );
        }

        // Deterministic per time; the white beam pulses with time; non-finite
        // time falls back to t = 0.
        assert_eq!(build_inset(0.3), build_inset(0.3));
        assert_ne!(build_inset(0.0), build_inset(0.6));
        assert_eq!(build_inset(f64::NAN), build_inset(0.0));
    }
}
