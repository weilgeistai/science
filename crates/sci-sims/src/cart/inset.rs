//! Close-up inset for the CO₂ cart: the bottle mouth cross-section, a CO₂
//! molecule shooting out to the left, the opposing action/reaction force
//! arrows, and a looping micro-reaction (citric acid hands an acidic H+ to
//! baking soda -> CO₂ is born -> it rushes out of the mouth).

use sci_core::{InsetScene, Label, Line, Rgba, Scene3D, Sphere, Vec3};

use crate::reaction::molecules::{
    COLOR_SODIUM, RADIUS_H, RADIUS_NA, acid_hydrogen_position, push_citric_acid, push_co2,
    push_sodium_bicarbonate,
};

const INSET_TITLE: &str = "喷气反冲特写 (action–reaction close-up)";
const INSET_CAPTION: &str = "喷气向左、小车向右：作用力与反作用力大小相等、方向相反";
/// One full micro-reaction + jet loop (seconds).
pub(crate) const INSET_CYCLE_SECS: f64 = 2.4;

const INSET_SCALE: f32 = 0.9;
/// Tight asymmetric framing anchors: the gas jet shoots to the left, while
/// the right side only holds the small reaction molecules, so squeezing the
/// right edge removes the empty white margin inside the inset.
const ANCHOR_X_MIN: f32 = -8.5;
const ANCHOR_X_MAX: f32 = 3.5;
const ANCHOR_Z: f32 = 3.7;
const COLOR_FORCE_LEFT: Rgba = Rgba::rgb(249, 115, 22);
const COLOR_FORCE_RIGHT: Rgba = Rgba::rgb(56, 189, 248);
const COLOR_H_ION: Rgba = Rgba::rgb(251, 191, 36);
const COLOR_TEXT: Rgba = Rgba::rgb(241, 245, 249);
const COLOR_MOUTH: Rgba = Rgba::rgb(148, 197, 231);
const COLOR_ANCHOR: Rgba = Rgba::with_alpha(0, 0, 0, 0);

const ACID_ANCHOR: Vec3 = Vec3::new(-1.4, 0.0, 0.3);
const SODA_ANCHOR: Vec3 = Vec3::new(1.5, 0.0, -0.3);
/// Where the CO₂ is born (inside the converted baking-soda molecule).
const BIRTH_POS: Vec3 = Vec3::new(1.5, 0.0, -0.3);
/// Mouth cross-section centre (left side of the inset).
const MOUTH_CENTER: Vec3 = Vec3::new(-4.6, 0.0, 0.0);
const MOUTH_RADIUS: f32 = 1.3;
const MOUTH_SEGMENTS: usize = 12;

fn lerp(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    a + (b - a) * t
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Pushes one arrow (shaft + two head strokes) in the XZ plane.
fn push_arrow(scene: &mut Scene3D, from: Vec3, to: Vec3, color: Rgba, width: f32) {
    scene.lines.push(Line {
        from,
        to,
        color,
        width,
        dashed: false,
    });
    let dir = (to - from).normalized_or(Vec3::new(1.0, 0.0, 0.0));
    let perp = Vec3::new(-dir.z, 0.0, dir.x);
    for sign in [-1.0_f32, 1.0] {
        scene.lines.push(Line {
            from: to,
            to: to - dir * 0.62 + perp * (0.32 * sign),
            color,
            width,
            dashed: false,
        });
    }
}

/// Draws the always-present opposing force arrows and their labels.
fn push_force_arrows(scene: &mut Scene3D) {
    // Action: the bottle pushes the gas to the left.
    push_arrow(
        scene,
        Vec3::new(2.6, 0.0, 2.0),
        Vec3::new(-2.6, 0.0, 2.0),
        COLOR_FORCE_LEFT,
        0.28,
    );
    scene.labels.push(Label {
        at: Vec3::new(-2.4, 0.0, 2.85),
        text: "作用力：瓶推气",
        color: COLOR_FORCE_LEFT,
        size: 11.0,
    });
    // Reaction: the gas pushes the bottle/cart to the right.
    push_arrow(
        scene,
        Vec3::new(-2.6, 0.0, -2.0),
        Vec3::new(2.6, 0.0, -2.0),
        COLOR_FORCE_RIGHT,
        0.28,
    );
    scene.labels.push(Label {
        at: Vec3::new(1.7, 0.0, -2.85),
        text: "反作用力：气推车",
        color: COLOR_FORCE_RIGHT,
        size: 11.0,
    });
    scene.labels.push(Label {
        at: Vec3::new(0.0, 0.0, -3.5),
        text: "作用力与反作用力：大小相等、方向相反",
        color: COLOR_TEXT,
        size: 9.0,
    });
}

/// Draws the bottle mouth seen head-on as a ring on the left of the inset.
fn push_mouth_ring(scene: &mut Scene3D) {
    let ring: Vec<Vec3> = (0..MOUTH_SEGMENTS)
        .map(|k| {
            let angle = k as f32 / MOUTH_SEGMENTS as f32 * std::f32::consts::TAU;
            Vec3::new(
                MOUTH_CENTER.x,
                0.0,
                MOUTH_CENTER.z + MOUTH_RADIUS * angle.sin(),
            ) + Vec3::new(0.0, MOUTH_RADIUS * angle.cos(), 0.0)
        })
        .collect();
    for k in 0..ring.len() {
        let from = ring[k];
        let to = ring[(k + 1) % ring.len()];
        scene.lines.push(Line {
            from,
            to,
            color: COLOR_MOUTH,
            width: 0.18,
            dashed: false,
        });
    }
}

/// Builds the gas-jet close-up scene for the given simulation time.
pub(crate) fn build_inset(time: f64, acid_present: bool) -> InsetScene {
    let mut scene = Scene3D::default();
    // Transparent anchors keep the inset framing identical in every phase.
    for x in [ANCHOR_X_MIN, ANCHOR_X_MAX] {
        for z in [-ANCHOR_Z, ANCHOR_Z] {
            scene.spheres.push(Sphere {
                center: Vec3::new(x, 0.0, z),
                radius: 0.01,
                color: COLOR_ANCHOR,
            });
        }
    }
    push_mouth_ring(&mut scene);
    push_force_arrows(&mut scene);

    let scale = INSET_SCALE;
    if !acid_present {
        push_citric_acid(&mut scene, ACID_ANCHOR, 3, scale);
        push_sodium_bicarbonate(&mut scene, SODA_ANCHOR, scale);
        return InsetScene {
            title: INSET_TITLE.to_owned(),
            caption: INSET_CAPTION.to_owned(),
            scene,
        };
    }

    let phase = time.rem_euclid(INSET_CYCLE_SECS);
    let p = (phase / INSET_CYCLE_SECS) as f32;
    let h_target = Vec3::new(SODA_ANCHOR.x - 0.42, 0.0, SODA_ANCHOR.z - 0.24);

    if p < 0.22 {
        // Acidic H+ leaves the citric acid toward the baking soda.
        let t = p / 0.22;
        push_citric_acid(&mut scene, ACID_ANCHOR, 3, scale);
        push_sodium_bicarbonate(&mut scene, SODA_ANCHOR, scale);
        let from = acid_hydrogen_position(ACID_ANCHOR, 0);
        let pos = lerp(from, h_target, ease(t));
        scene.spheres.push(Sphere {
            center: pos,
            radius: RADIUS_H * scale,
            color: COLOR_H_ION,
        });
        scene.lines.push(Line {
            from,
            to: pos,
            color: COLOR_H_ION,
            width: 0.08,
            dashed: true,
        });
    } else if p < 0.45 {
        // Baking soda turns into CO₂ (it appears with a small birth pulse);
        // the Na+ stays behind.
        let q = (p - 0.22) / 0.23;
        push_citric_acid(&mut scene, ACID_ANCHOR, 2, scale);
        let grow = 0.55 + 0.55 * ease(q);
        push_co2(&mut scene, BIRTH_POS, scale * grow);
        scene.spheres.push(Sphere {
            center: SODA_ANCHOR + Vec3::new(0.95, 0.0, -0.55),
            radius: RADIUS_NA * scale,
            color: COLOR_SODIUM,
        });
    } else if p < 0.85 {
        // CO₂ flies left and shoots out through the bottle mouth.
        let u = (p - 0.45) / 0.40;
        push_citric_acid(&mut scene, ACID_ANCHOR, 2, scale);
        let exit = Vec3::new(MOUTH_CENTER.x - 1.8, 0.0, 0.15);
        let pos = lerp(BIRTH_POS, exit, ease(u));
        push_co2(&mut scene, pos, scale);
        scene.spheres.push(Sphere {
            center: SODA_ANCHOR + Vec3::new(0.95, 0.0, -0.55),
            radius: RADIUS_NA * scale,
            color: COLOR_SODIUM,
        });
    } else {
        // The ejected CO₂ shrinks away before the loop restarts.
        let u = (p - 0.85) / 0.15;
        push_citric_acid(&mut scene, ACID_ANCHOR, 2, scale);
        let exit = Vec3::new(MOUTH_CENTER.x - 1.8, 0.0, 0.15);
        let far = Vec3::new(MOUTH_CENTER.x - 3.2, 0.0, 0.3);
        let pos = lerp(exit, far, ease(u));
        push_co2(&mut scene, pos, scale * (1.0 - 0.6 * u).max(0.05));
        scene.spheres.push(Sphere {
            center: SODA_ANCHOR + Vec3::new(0.95, 0.0, -0.55),
            radius: RADIUS_NA * scale,
            color: COLOR_SODIUM,
        });
    }

    InsetScene {
        title: INSET_TITLE.to_owned(),
        caption: INSET_CAPTION.to_owned(),
        scene,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reaction::molecules::COLOR_OXYGEN;

    #[test]
    fn inset_has_opposing_force_arrows_with_labels() {
        for acid in [false, true] {
            let inset = build_inset(0.3, acid);
            let left = inset
                .scene
                .lines
                .iter()
                .any(|l| l.color == COLOR_FORCE_LEFT && l.to.x < l.from.x);
            let right = inset
                .scene
                .lines
                .iter()
                .any(|l| l.color == COLOR_FORCE_RIGHT && l.to.x > l.from.x);
            assert!(left, "left-pointing action arrow missing (acid={acid})");
            assert!(right, "right-pointing reaction arrow missing (acid={acid})");
            assert!(
                inset
                    .scene
                    .labels
                    .iter()
                    .any(|l| l.text == "作用力：瓶推气")
            );
            assert!(
                inset
                    .scene
                    .labels
                    .iter()
                    .any(|l| l.text == "反作用力：气推车")
            );
            assert_eq!(inset.title, "喷气反冲特写 (action–reaction close-up)");
            assert_eq!(
                inset.caption,
                "喷气向左、小车向右：作用力与反作用力大小相等、方向相反"
            );
        }
    }

    #[test]
    fn inset_cycles_every_2_4_seconds_deterministically() {
        for t in [0.1, 0.7, 1.3, 2.0] {
            assert_eq!(build_inset(t, true), build_inset(t + 2.4, true));
            assert_eq!(
                build_inset(t, false),
                build_inset(t + INSET_CYCLE_SECS, false)
            );
        }
        assert_ne!(build_inset(0.1, true), build_inset(1.5, true));
        // While the CO₂ flies left, the oxygen atoms are further left than at birth.
        let oxy_min_x = |t: f64| -> f32 {
            build_inset(t, true)
                .scene
                .spheres
                .iter()
                .filter(|s| s.color == COLOR_OXYGEN)
                .map(|s| s.center.x)
                .fold(f32::MAX, f32::min)
        };
        assert!(oxy_min_x(0.45 * INSET_CYCLE_SECS) > oxy_min_x(0.70 * INSET_CYCLE_SECS));
    }

    #[test]
    fn inset_bounds_are_stable_across_phases() {
        for t in [0.1, 0.6, 1.2, 1.8, 2.3] {
            for acid in [false, true] {
                let inset = build_inset(t, acid);
                for sphere in &inset.scene.spheres {
                    assert!(sphere.center.is_finite() && sphere.radius.is_finite());
                    assert!(
                        (ANCHOR_X_MIN..=ANCHOR_X_MAX).contains(&sphere.center.x)
                            && sphere.center.z.abs() <= ANCHOR_Z,
                        "inset sphere escapes framing at t={t}: {:?}",
                        sphere.center
                    );
                }
                for line in &inset.scene.lines {
                    assert!(line.from.is_finite() && line.to.is_finite());
                    assert!(line.width.is_finite());
                }
                let anchor_count = inset
                    .scene
                    .spheres
                    .iter()
                    .filter(|s| s.color == COLOR_ANCHOR)
                    .count();
                assert_eq!(anchor_count, 4, "framing anchors must be present");
            }
        }
    }

    #[test]
    fn inset_shows_reaction_before_jet() {
        // p≈0.1: baking soda (purple Na) is still intact and nothing is far left.
        let early = build_inset(0.24, true);
        assert!(early.scene.spheres.iter().any(|s| s.color == COLOR_SODIUM));
        assert!(
            !early
                .scene
                .spheres
                .iter()
                .any(|s| s.color == COLOR_OXYGEN && s.center.x < MOUTH_CENTER.x)
        );
        // p≈0.7: CO₂ is underway to the left of its birth position.
        let flying = build_inset(0.7 * INSET_CYCLE_SECS, true);
        let min_o = flying
            .scene
            .spheres
            .iter()
            .filter(|s| s.color == COLOR_OXYGEN)
            .map(|s| s.center.x)
            .fold(f32::MAX, f32::min);
        assert!(
            min_o < BIRTH_POS.x - 0.5,
            "CO₂ should be flying left: min O x {min_o}"
        );
    }
}
