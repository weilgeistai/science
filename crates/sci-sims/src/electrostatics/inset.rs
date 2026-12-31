//! Close-up inset "how charges interact": like charges repel (two red +
//! discs pushed apart) and opposite charges attract (red + and blue − drawn
//! together), looping on a fixed cycle.

use sci_core::{InsetScene, Label, Line, Polygon, Rgba, Scene3D, Sphere, Vec3};

use super::INSET_CYCLE_SECS;

const INSET_TITLE: &str = "电荷的相互作用 (how charges interact)";
const INSET_CAPTION: &str = "同种电荷相斥，异种电荷相吸；摩擦后两个物体带等量异种电荷";
const LABEL_REPEL: &str = "同种电荷相斥 (like charges repel)";
const LABEL_ATTRACT: &str = "异种电荷相吸 (opposite charges attract)";
const SIGN_PLUS: &str = "+";
const SIGN_MINUS: &str = "−";

const ANCHOR_X: f32 = 3.2;
const ANCHOR_Z: f32 = 2.2;
const ANCHOR_RADIUS: f32 = 0.01;

const DISC_RADIUS: f32 = 0.55;
const DISC_SEGMENTS: usize = 16;
const DISC_LABEL_SIZE: f32 = 11.0;

/// Closest and farthest centre spacing of the two charges.
const SEP_MIN: f32 = 1.3;
const SEP_MAX: f32 = 2.8;

const ARROW_GAP: f32 = 0.15;
const ARROW_LEN: f32 = 0.85;
const ARROW_WIDTH: f32 = 0.14;
const ARROW_HEAD_LEN: f32 = 0.30;
const ARROW_HEAD_HALF_W: f32 = 0.16;

const PHASE_LABEL_Z: f32 = -1.55;
/// Quantises the loop phase so `t` and `t + cycle` give identical geometry.
const PHASE_SNAP: f64 = 1_000_000.0;

const COLOR_ANCHOR: Rgba = Rgba::with_alpha(0, 0, 0, 0);
const COLOR_POSITIVE: Rgba = Rgba::rgb(239, 68, 68);
const COLOR_NEGATIVE: Rgba = Rgba::rgb(59, 130, 246);
const COLOR_ARROW: Rgba = Rgba::rgb(251, 191, 36);
const COLOR_TEXT: Rgba = Rgba::rgb(226, 232, 240);
const COLOR_WHITE: Rgba = Rgba::rgb(255, 255, 255);

/// Builds the "how charges interact" inset for the given simulation time.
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
    let phase = if time.is_finite() {
        let raw = (time / INSET_CYCLE_SECS).rem_euclid(1.0);
        (raw * PHASE_SNAP).round() / PHASE_SNAP
    } else {
        0.0
    };
    if phase < 0.5 {
        let q = (phase / 0.5) as f32;
        let separation = SEP_MIN + (SEP_MAX - SEP_MIN) * q;
        let half = separation * 0.5;
        push_disc(
            &mut scene,
            Vec3::new(-half, 0.0, 0.0),
            COLOR_POSITIVE,
            SIGN_PLUS,
        );
        push_disc(
            &mut scene,
            Vec3::new(half, 0.0, 0.0),
            COLOR_POSITIVE,
            SIGN_PLUS,
        );
        // Two outward arrows: like charges push each other apart.
        let reach = half + DISC_RADIUS + ARROW_GAP;
        push_arrow(
            &mut scene,
            Vec3::new(-reach, 0.0, 0.0),
            Vec3::new(-reach - ARROW_LEN, 0.0, 0.0),
        );
        push_arrow(
            &mut scene,
            Vec3::new(reach, 0.0, 0.0),
            Vec3::new(reach + ARROW_LEN, 0.0, 0.0),
        );
        scene.labels.push(Label {
            at: Vec3::new(0.0, 0.0, PHASE_LABEL_Z),
            text: LABEL_REPEL,
            color: COLOR_TEXT,
            size: 10.0,
        });
    } else {
        let q = ((phase - 0.5) / 0.5).clamp(0.0, 1.0) as f32;
        let separation = SEP_MAX - (SEP_MAX - SEP_MIN) * q;
        let half = separation * 0.5;
        push_disc(
            &mut scene,
            Vec3::new(-half, 0.0, 0.0),
            COLOR_POSITIVE,
            SIGN_PLUS,
        );
        push_disc(
            &mut scene,
            Vec3::new(half, 0.0, 0.0),
            COLOR_NEGATIVE,
            SIGN_MINUS,
        );
        // Two inward arrows: opposite charges pull each other together.
        let reach = half + DISC_RADIUS + ARROW_GAP;
        push_arrow(
            &mut scene,
            Vec3::new(-reach - ARROW_LEN, 0.0, 0.0),
            Vec3::new(-reach, 0.0, 0.0),
        );
        push_arrow(
            &mut scene,
            Vec3::new(reach + ARROW_LEN, 0.0, 0.0),
            Vec3::new(reach, 0.0, 0.0),
        );
        scene.labels.push(Label {
            at: Vec3::new(0.0, 0.0, PHASE_LABEL_Z),
            text: LABEL_ATTRACT,
            color: COLOR_TEXT,
            size: 10.0,
        });
    }
    InsetScene {
        title: INSET_TITLE.to_owned(),
        caption: INSET_CAPTION.to_owned(),
        scene,
    }
}

/// Points of a circle in the xz plane.
fn circle_points(center: Vec3, radius: f32, segments: usize) -> Vec<Vec3> {
    if segments == 0 {
        return Vec::new();
    }
    (0..segments)
        .map(|k| {
            let angle = k as f32 / segments as f32 * std::f32::consts::TAU;
            Vec3::new(
                center.x + radius * angle.cos(),
                center.y,
                center.z + radius * angle.sin(),
            )
        })
        .collect()
}

/// Charge disc with a white "+" or "−" label at its centre.
fn push_disc(scene: &mut Scene3D, center: Vec3, color: Rgba, sign: &'static str) {
    scene.polygons.push(Polygon {
        corners: circle_points(center, DISC_RADIUS, DISC_SEGMENTS),
        color,
    });
    scene.labels.push(Label {
        at: center,
        text: sign,
        color: COLOR_WHITE,
        size: DISC_LABEL_SIZE,
    });
}

/// Arrow from `tail` to `tip`: amber shaft plus a triangular head at the tip.
fn push_arrow(scene: &mut Scene3D, tail: Vec3, tip: Vec3) {
    scene.lines.push(Line {
        from: tail,
        to: tip,
        color: COLOR_ARROW,
        width: ARROW_WIDTH,
        dashed: false,
    });
    let dx = tip.x - tail.x;
    let dz = tip.z - tail.z;
    let len = (dx * dx + dz * dz).sqrt();
    if len <= 1e-6 {
        return;
    }
    let ux = dx / len;
    let uz = dz / len;
    let base = Vec3::new(
        tip.x - ux * ARROW_HEAD_LEN,
        0.0,
        tip.z - uz * ARROW_HEAD_LEN,
    );
    let px = -uz * ARROW_HEAD_HALF_W;
    let pz = ux * ARROW_HEAD_HALF_W;
    scene.polygons.push(Polygon {
        corners: vec![
            tip,
            Vec3::new(base.x + px, 0.0, base.z + pz),
            Vec3::new(base.x - px, 0.0, base.z - pz),
        ],
        color: COLOR_ARROW,
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use sci_core::{Label, Line, Polygon};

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

    fn center(poly: &Polygon) -> (f32, f32) {
        let (min_x, max_x, min_z, max_z) = bounds(poly);
        ((min_x + max_x) * 0.5, (min_z + max_z) * 0.5)
    }

    fn discs(scene: &Scene3D, color: Rgba) -> Vec<&Polygon> {
        scene
            .polygons
            .iter()
            .filter(|poly| poly.color == color && poly.corners.len() == DISC_SEGMENTS)
            .collect()
    }

    fn arrows(scene: &Scene3D) -> Vec<&Line> {
        scene
            .lines
            .iter()
            .filter(|line| line.color == COLOR_ARROW && line.width == ARROW_WIDTH)
            .collect()
    }

    fn arrow_heads(scene: &Scene3D) -> Vec<&Polygon> {
        scene
            .polygons
            .iter()
            .filter(|poly| poly.color == COLOR_ARROW)
            .collect()
    }

    fn has_center_label(scene: &Scene3D, poly: &Polygon, text: &str) -> bool {
        let (cx, cz) = center(poly);
        scene.labels.iter().any(|label| {
            label.text == text
                && label.color == COLOR_WHITE
                && (label.at.x - cx).abs() < 1e-4
                && (label.at.z - cz).abs() < 1e-4
        })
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

    fn repel_separation(scene: &Scene3D) -> f32 {
        let reds = discs(scene, COLOR_POSITIVE);
        let mut xs: Vec<f32> = reds.iter().map(|p| center(p).0).collect();
        xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
        xs[xs.len() - 1] - xs[0]
    }

    fn attract_separation(scene: &Scene3D) -> f32 {
        let red = center(discs(scene, COLOR_POSITIVE)[0]).0;
        let blue = center(discs(scene, COLOR_NEGATIVE)[0]).0;
        (blue - red).abs()
    }

    #[test]
    fn inset_cycles_repel_and_attract_deterministically() {
        // p = 0.3 / 4.8 < 0.5: like charges repel.
        let repel = build_inset(0.3);
        assert_eq!(repel.title, "电荷的相互作用 (how charges interact)");
        assert_eq!(
            repel.caption,
            "同种电荷相斥，异种电荷相吸；摩擦后两个物体带等量异种电荷"
        );
        let mut anchors: Vec<(f32, f32)> = repel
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
            vec![(-3.2, -2.2), (-3.2, 2.2), (3.2, -2.2), (3.2, 2.2)]
        );
        assert!(has_label(&repel.scene, "同种电荷相斥 (like charges repel)"));
        assert!(!has_label(
            &repel.scene,
            "异种电荷相吸 (opposite charges attract)"
        ));
        let reds = discs(&repel.scene, COLOR_POSITIVE);
        assert_eq!(reds.len(), 2);
        assert!(discs(&repel.scene, COLOR_NEGATIVE).is_empty());
        for poly in &reds {
            assert!(has_center_label(&repel.scene, poly, "+"));
            for corner in &poly.corners {
                let (cx, cz) = center(poly);
                let r = ((corner.x - cx).powi(2) + (corner.z - cz).powi(2)).sqrt();
                assert!((r - DISC_RADIUS).abs() < 1e-4, "inset disc radius {r}");
            }
        }
        let repel_arrows = arrows(&repel.scene);
        assert_eq!(repel_arrows.len(), 2);
        assert_eq!(arrow_heads(&repel.scene).len(), 2);
        for arrow in &repel_arrows {
            let mid = (arrow.from.x + arrow.to.x) * 0.5;
            if mid < 0.0 {
                assert!(arrow.to.x < arrow.from.x, "left repel arrow points outward");
            } else {
                assert!(
                    arrow.to.x > arrow.from.x,
                    "right repel arrow points outward"
                );
            }
        }

        // p = 3.0 / 4.8 >= 0.5: opposite charges attract.
        let attract = build_inset(3.0);
        assert!(has_label(
            &attract.scene,
            "异种电荷相吸 (opposite charges attract)"
        ));
        assert!(!has_label(
            &attract.scene,
            "同种电荷相斥 (like charges repel)"
        ));
        let reds = discs(&attract.scene, COLOR_POSITIVE);
        let blues = discs(&attract.scene, COLOR_NEGATIVE);
        assert_eq!(reds.len(), 1);
        assert_eq!(blues.len(), 1);
        assert!(center(reds[0]).0 < 0.0, "red + is on the left");
        assert!(center(blues[0]).0 > 0.0, "blue − is on the right");
        assert!(has_center_label(&attract.scene, reds[0], "+"));
        assert!(has_center_label(&attract.scene, blues[0], "−"));
        let attract_arrows = arrows(&attract.scene);
        assert_eq!(attract_arrows.len(), 2);
        assert_eq!(arrow_heads(&attract.scene).len(), 2);
        for arrow in &attract_arrows {
            let mid = (arrow.from.x + arrow.to.x) * 0.5;
            if mid < 0.0 {
                assert!(
                    arrow.to.x > arrow.from.x,
                    "left attract arrow points inward"
                );
            } else {
                assert!(
                    arrow.to.x < arrow.from.x,
                    "right attract arrow points inward"
                );
            }
        }

        // Repelling charges separate over the phase; attracting ones close in.
        let repel_near = repel_separation(&build_inset(0.0).scene);
        let repel_far = repel_separation(&build_inset(2.0).scene);
        assert!(repel_far > repel_near + 0.5, "repel gap widens");
        let attract_far = attract_separation(&build_inset(2.5).scene);
        let attract_near = attract_separation(&build_inset(4.5).scene);
        assert!(attract_near < attract_far - 0.5, "attract gap narrows");

        // Deterministic per time and periodic with the fixed cycle.
        assert_eq!(build_inset(0.3), build_inset(0.3));
        assert_eq!(build_inset(0.3), build_inset(0.3 + INSET_CYCLE_SECS));
        assert_eq!(build_inset(3.0), build_inset(3.0 + INSET_CYCLE_SECS));
        assert_ne!(build_inset(0.3), build_inset(3.0));
        assert_eq!(build_inset(f64::NAN), build_inset(0.0));

        // Everything stays finite and inside the anchor frame in both phases.
        for time in [0.0, 0.4, 1.2, 2.0, 2.4, 3.0, 3.6, 4.4] {
            let inset = build_inset(time);
            assert_inset_finite(&inset.scene);
            assert_eq!(
                inset
                    .scene
                    .spheres
                    .iter()
                    .filter(|sphere| sphere.color == COLOR_ANCHOR)
                    .count(),
                4
            );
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
