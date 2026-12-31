//! Close-up inset "what the eye sees": a fixed 12-sided frame shows the yellow
//! star when light reaches the eye, and a red cross when the light is blocked.

use sci_core::{InsetScene, Label, Line, Rgba, Scene3D, Sphere, Vec3};

use super::scene::{COLOR_OBJECT, push_star, ring_points};

const INSET_TITLE: &str = "眼睛看到的画面 (eye view)";
const CAPTION_VISIBLE: &str = "光到达眼睛：看到物体了！";
const CAPTION_BLOCKED: &str = "光没到眼睛：什么也看不到";
const LABEL_VISIBLE: &str = "看到了！";
const LABEL_BLOCKED: &str = "看不到";

const INSET_STAR_RADIUS: f32 = 1.4;
const INSET_RING_RADIUS: f32 = 2.0;
const INSET_RING_SEGMENTS: usize = 12;
const INSET_ANCHOR_X: f32 = 3.2;
const INSET_ANCHOR_Z: f32 = 2.2;
const INSET_CROSS_HALF: f32 = 1.1;
const PULSE_PERIOD_SECS: f64 = 2.4;
const PULSE_AMPLITUDE: f32 = 0.04;
const LABEL_Z: f32 = 1.8;

const COLOR_FRAME: Rgba = Rgba::rgb(148, 163, 184);
const COLOR_CROSS: Rgba = Rgba::rgb(239, 68, 68);
const COLOR_ANCHOR: Rgba = Rgba::with_alpha(0, 0, 0, 0);
const COLOR_TEXT_VISIBLE: Rgba = COLOR_OBJECT;
const COLOR_TEXT_BLOCKED: Rgba = Rgba::rgb(248, 113, 113);

/// Builds the eye-view inset for the given simulation time and visibility.
pub(crate) fn build_inset(time: f64, reaches_eye: bool) -> InsetScene {
    let mut scene = Scene3D::default();
    // Transparent anchors keep the inset framing identical in both states.
    for x in [-INSET_ANCHOR_X, INSET_ANCHOR_X] {
        for z in [-INSET_ANCHOR_Z, INSET_ANCHOR_Z] {
            scene.spheres.push(Sphere {
                center: Vec3::new(x, 0.0, z),
                radius: 0.01,
                color: COLOR_ANCHOR,
            });
        }
    }
    push_frame(&mut scene);

    let time = if time.is_finite() { time } else { 0.0 };
    if reaches_eye {
        let pulse = (time / PULSE_PERIOD_SECS * std::f64::consts::TAU).sin() as f32;
        let radius = INSET_STAR_RADIUS * (1.0 + PULSE_AMPLITUDE * pulse);
        push_star(&mut scene, Vec3::ZERO, radius, COLOR_OBJECT);
        scene.labels.push(Label {
            at: Vec3::new(0.0, 0.0, LABEL_Z),
            text: LABEL_VISIBLE,
            color: COLOR_TEXT_VISIBLE,
            size: 10.0,
        });
        InsetScene {
            title: INSET_TITLE.to_owned(),
            caption: CAPTION_VISIBLE.to_owned(),
            scene,
        }
    } else {
        let half = INSET_CROSS_HALF;
        scene.lines.push(Line {
            from: Vec3::new(-half, 0.0, -half),
            to: Vec3::new(half, 0.0, half),
            color: COLOR_CROSS,
            width: 0.24,
            dashed: false,
        });
        scene.lines.push(Line {
            from: Vec3::new(-half, 0.0, half),
            to: Vec3::new(half, 0.0, -half),
            color: COLOR_CROSS,
            width: 0.24,
            dashed: false,
        });
        scene.labels.push(Label {
            at: Vec3::new(0.0, 0.0, LABEL_Z),
            text: LABEL_BLOCKED,
            color: COLOR_TEXT_BLOCKED,
            size: 10.0,
        });
        InsetScene {
            title: INSET_TITLE.to_owned(),
            caption: CAPTION_BLOCKED.to_owned(),
            scene,
        }
    }
}

/// Fixed 12-sided framing ring in light grey.
fn push_frame(scene: &mut Scene3D) {
    let ring = ring_points(Vec3::ZERO, INSET_RING_RADIUS, INSET_RING_SEGMENTS, 0.0);
    for k in 0..ring.len() {
        scene.lines.push(Line {
            from: ring[k],
            to: ring[(k + 1) % ring.len()],
            color: COLOR_FRAME,
            width: 0.12,
            dashed: false,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::optics::scene::COLOR_OBJECT;
    use sci_core::{Label, Line, Polygon, Sphere};

    fn yellow_polygons(scene: &Scene3D) -> Vec<&Polygon> {
        scene
            .polygons
            .iter()
            .filter(|poly| poly.color == COLOR_OBJECT)
            .collect()
    }

    fn cross_lines(scene: &Scene3D) -> Vec<&Line> {
        scene
            .lines
            .iter()
            .filter(|line| line.color == COLOR_CROSS)
            .collect()
    }

    fn has_label(scene: &Scene3D, text: &str) -> bool {
        scene.labels.iter().any(|label| label.text == text)
    }

    fn anchors(scene: &Scene3D) -> Vec<&Sphere> {
        scene
            .spheres
            .iter()
            .filter(|sphere| sphere.color == COLOR_ANCHOR)
            .collect()
    }

    fn ring_lines(scene: &Scene3D) -> Vec<&Line> {
        scene
            .lines
            .iter()
            .filter(|line| line.color == COLOR_FRAME)
            .collect()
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
        for poly in &scene.polygons {
            assert!(!poly.corners.is_empty());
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
    fn inset_shows_star_when_visible_and_cross_when_blocked() {
        let visible = build_inset(0.0, true);
        assert_eq!(visible.title, "眼睛看到的画面 (eye view)");
        assert_eq!(visible.caption, "光到达眼睛：看到物体了！");
        assert!(visible.caption.contains("看到"));
        let star = yellow_polygons(&visible.scene);
        assert_eq!(star.len(), 9, "8 spikes + centre disk");
        let mut max_r = 0.0_f32;
        for poly in &star {
            for corner in &poly.corners {
                let r = (corner.x.powi(2) + corner.z.powi(2)).sqrt();
                assert!(r <= 1.5, "star corner escapes the inset: {r}");
                max_r = max_r.max(r);
            }
        }
        assert!(
            (max_r - 1.4).abs() < 0.1,
            "star radius should be about 1.4, got {max_r}"
        );
        assert!(has_label(&visible.scene, "看到了！"));
        assert!(!has_label(&visible.scene, "看不到"));
        assert!(cross_lines(&visible.scene).is_empty());

        let blocked = build_inset(0.0, false);
        assert_eq!(blocked.title, "眼睛看到的画面 (eye view)");
        assert_eq!(blocked.caption, "光没到眼睛：什么也看不到");
        assert!(blocked.caption.contains("看不到"));
        assert!(yellow_polygons(&blocked.scene).is_empty());
        let cross = cross_lines(&blocked.scene);
        assert_eq!(cross.len(), 2, "red cross has two strokes");
        for line in &cross {
            assert!((line.width - 0.24).abs() < 1e-6);
        }
        assert!(has_label(&blocked.scene, "看不到"));
        assert!(!has_label(&blocked.scene, "看到了！"));

        // Both states keep the framing anchors and the 12-sided ring.
        for inset in [&visible, &blocked] {
            let anchors = anchors(&inset.scene);
            assert_eq!(anchors.len(), 4);
            let mut corners: Vec<(f32, f32)> = anchors
                .iter()
                .map(|sphere| (sphere.center.x, sphere.center.z))
                .collect();
            corners.sort_by(|a, b| {
                a.0.partial_cmp(&b.0)
                    .unwrap()
                    .then(a.1.partial_cmp(&b.1).unwrap())
            });
            assert_eq!(
                corners,
                vec![(-3.2, -2.2), (-3.2, 2.2), (3.2, -2.2), (3.2, 2.2)]
            );
            assert_eq!(ring_lines(&inset.scene).len(), 12);
        }
    }

    #[test]
    fn inset_pulses_deterministically_and_stays_bounded() {
        // Same inputs give identical output; visible star pulses with time.
        assert_eq!(build_inset(0.3, true), build_inset(0.3, true));
        assert_eq!(build_inset(0.3, false), build_inset(0.3, false));
        assert_ne!(build_inset(0.0, true), build_inset(0.6, true));
        assert_eq!(build_inset(0.3, false), build_inset(1.1, false));

        for time in [0.0, 0.6, 1.2, 1.8, 2.4] {
            for visible in [false, true] {
                let inset = build_inset(time, visible);
                assert_inset_finite(&inset.scene);
                for sphere in &inset.scene.spheres {
                    assert!(sphere.center.x.abs() <= 3.2 + 1e-4);
                    assert!(sphere.center.z.abs() <= 2.2 + 1e-4);
                }
                for line in &inset.scene.lines {
                    for p in [line.from, line.to] {
                        assert!(p.x.abs() <= 3.2 + 1e-4);
                        assert!(p.z.abs() <= 2.2 + 1e-4);
                    }
                }
                for poly in &inset.scene.polygons {
                    for corner in &poly.corners {
                        assert!(corner.x.abs() <= 3.2 + 1e-4);
                        assert!(corner.z.abs() <= 2.2 + 1e-4);
                    }
                }
                for Label { at, .. } in &inset.scene.labels {
                    assert!(at.x.abs() <= 3.2 + 1e-4);
                    assert!(at.z.abs() <= 2.2 + 1e-4);
                }
            }
        }
    }
}
