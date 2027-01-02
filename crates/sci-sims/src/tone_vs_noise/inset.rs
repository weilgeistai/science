//! Inset comparison window for the tone-vs-noise simulation.
//!
//! Always shows both kinds stacked in one view so the difference is visible no
//! matter which example is selected:
//! - top (z = +2, cyan): a neat 400 Hz reference periodic wave (4 exact cycles
//!   in the 10 ms window — it repeats itself every 2.5 ms);
//! - bottom (z = -2, orange): an irregular fixed-seed reference random wave.
//!
//! The selected example is highlighted: its kind's label stays bright and
//! large, the other dims, a small indicator sphere takes the kind's color and a
//! static "当前例子：…" label names the selected example. Six transparent
//! anchor spheres pin the framing cube so switching examples never wobbles the
//! inset camera.

use sci_core::{InsetScene, Label, Line, Rgba, Scene3D, SimRng, Sphere, Vec3};

use crate::tone_vs_noise::signal::{SEED_INSET_NOISE, WINDOW_SECONDS};
use crate::tone_vs_noise::{COLOR_NOISE, COLOR_TONE, Kind, ToneVsNoiseSim};

/// Inset title (pinned copy).
pub(crate) const INSET_TITLE: &str = "乐音 vs 非乐音 (tone vs noise)";
/// Inset caption (pinned copy): the three ways to tell them apart.
pub(crate) const INSET_CAPTION: &str = "区分三步：1) 看波形是否周期性重复 (periodic) 2) 看有没有确定音高 3) 看频谱是分立谐波还是连续宽带。上：乐音有规律地重复；下：非乐音杂乱无规律 (irregular)";
/// Bottom hint label inside the inset.
pub(crate) const HOW_TO_LABEL: &str = "区分三步：看波形 · 听音高 · 看频谱";
/// z of the how-to hint label.
pub(crate) const HOW_TO_LABEL_Z: f32 = -3.9;

/// Top reference tone label.
pub(crate) const TONE_LABEL: &str = "乐音：有规律 (periodic)";
/// Bottom reference noise label.
pub(crate) const NOISE_LABEL: &str = "非乐音：无规律 (irregular)";

/// Reference periodic frequency: 400 Hz = exactly 4 cycles in 10 ms.
pub(crate) const REFERENCE_HZ: f64 = 400.0;
/// Left end of the inset traces.
pub(crate) const INSET_X_LEFT: f32 = -7.5;
/// Right end of the inset traces.
pub(crate) const INSET_X_RIGHT: f32 = 7.5;
/// Number of segments in each inset trace.
pub(crate) const INSET_SEGMENTS: usize = 120;
/// z center of the periodic (top) trace.
pub(crate) const INSET_TONE_Z: f32 = 2.0;
/// z center of the irregular (bottom) trace.
pub(crate) const INSET_NOISE_Z: f32 = -2.0;
/// Reference trace half height.
pub(crate) const INSET_AMPLITUDE: f32 = 1.0;
/// Reference trace stroke width.
pub(crate) const INSET_LINE_WIDTH: f32 = 0.10;
/// Peak normalized amplitude of the inset's reference noise trace.
pub(crate) const INSET_NOISE_PEAK: f64 = 0.95;

/// Transparent anchor cube half extents (pins the inset framing).
pub(crate) const INSET_HALF_X: f32 = 8.6;
/// Anchor cube half depth.
pub(crate) const INSET_HALF_Z: f32 = 5.1;
/// Anchor y poles.
pub(crate) const ANCHOR_Y: f32 = 1.4;
/// Transparent anchor sphere radius / color.
pub(crate) const ANCHOR_RADIUS: f32 = 0.01;
/// Transparent anchor color.
pub(crate) const ANCHOR_COLOR: Rgba = Rgba::with_alpha(0, 0, 0, 0);

/// Indicator sphere for the selected kind.
pub(crate) const INDICATOR_CENTER: Vec3 = Vec3::new(-8.0, 0.0, 0.0);
/// Indicator sphere radius.
pub(crate) const INDICATOR_RADIUS: f32 = 0.30;

const TONE_LABEL_Z: f32 = 4.4;
const NOISE_LABEL_Z: f32 = -4.4;
const CURRENT_LABEL_Z: f32 = 0.0;
const SELECTED_LABEL_SIZE: f32 = 10.5;
const UNSELECTED_LABEL_SIZE: f32 = 9.0;
const CURRENT_LABEL_SIZE: f32 = 9.0;
const COLOR_LABEL: Rgba = Rgba::rgb(241, 245, 249);
const COLOR_TONE_DIM: Rgba = Rgba::rgb(125, 160, 178);
const COLOR_NOISE_DIM: Rgba = Rgba::rgb(178, 140, 118);
const COLOR_AXIS: Rgba = Rgba::with_alpha(148, 163, 184, 110);
const AXIS_WIDTH: f32 = 0.04;

/// Six transparent anchors: four xz corners + two y poles.
fn push_anchors(scene: &mut Scene3D) {
    for &x in &[-INSET_HALF_X, INSET_HALF_X] {
        for &z in &[-INSET_HALF_Z, INSET_HALF_Z] {
            scene.spheres.push(Sphere {
                center: Vec3::new(x, 0.0, z),
                radius: ANCHOR_RADIUS,
                color: ANCHOR_COLOR,
            });
        }
    }
    for &y in &[-ANCHOR_Y, ANCHOR_Y] {
        scene.spheres.push(Sphere {
            center: Vec3::new(0.0, y, 0.0),
            radius: ANCHOR_RADIUS,
            color: ANCHOR_COLOR,
        });
    }
}

fn push_segment(scene: &mut Scene3D, from: Vec3, to: Vec3, color: Rgba, width: f32) {
    scene.lines.push(Line {
        from,
        to,
        color,
        width,
        dashed: false,
    });
}

/// Top reference trace: a smooth 400 Hz sine (exactly periodic).
fn push_tone_trace(scene: &mut Scene3D) {
    let mut previous: Option<Vec3> = None;
    for i in 0..=INSET_SEGMENTS {
        let u = i as f32 / INSET_SEGMENTS as f32;
        let x = INSET_X_LEFT + (INSET_X_RIGHT - INSET_X_LEFT) * u;
        let t = f64::from(u) * WINDOW_SECONDS;
        let value = (std::f64::consts::TAU * REFERENCE_HZ * t).sin() as f32;
        let z = INSET_TONE_Z + value * INSET_AMPLITUDE;
        let point = Vec3::new(x, 0.0, z);
        if let Some(from) = previous {
            push_segment(scene, from, point, COLOR_TONE, INSET_LINE_WIDTH);
        }
        previous = Some(point);
    }
}

/// Bottom reference trace: a fixed-seed irregular random wave.
fn push_noise_trace(scene: &mut Scene3D) {
    let mut rng = SimRng::from_seed(SEED_INSET_NOISE);
    let raw: Vec<f64> = (0..=INSET_SEGMENTS)
        .map(|_| rng.unit() * 2.0 - 1.0)
        .collect();
    let peak = raw.iter().fold(0.0_f64, |m, &v| m.max(v.abs())).max(1e-9);
    let mut previous: Option<Vec3> = None;
    for (i, &sample) in raw.iter().enumerate() {
        let u = i as f32 / INSET_SEGMENTS as f32;
        let x = INSET_X_LEFT + (INSET_X_RIGHT - INSET_X_LEFT) * u;
        let value = (sample / peak * INSET_NOISE_PEAK) as f32;
        let z = INSET_NOISE_Z + value * INSET_AMPLITUDE;
        let point = Vec3::new(x, 0.0, z);
        if let Some(from) = previous {
            push_segment(scene, from, point, COLOR_NOISE, INSET_LINE_WIDTH);
        }
        previous = Some(point);
    }
}

/// Builds the inset scene (pure read of the selected example).
pub(crate) fn build_inset(sim: &ToneVsNoiseSim) -> InsetScene {
    let info = sim.example().info();
    let selected = info.kind;
    let mut scene = Scene3D::default();
    push_anchors(&mut scene);

    // Baselines for both reference traces.
    for &z in &[INSET_TONE_Z, INSET_NOISE_Z] {
        push_segment(
            &mut scene,
            Vec3::new(INSET_X_LEFT, 0.0, z),
            Vec3::new(INSET_X_RIGHT, 0.0, z),
            COLOR_AXIS,
            AXIS_WIDTH,
        );
    }
    push_tone_trace(&mut scene);
    push_noise_trace(&mut scene);

    // Indicator sphere in the selected kind's color.
    scene.spheres.push(Sphere {
        center: INDICATOR_CENTER,
        radius: INDICATOR_RADIUS,
        color: selected.color(),
    });

    // Labels: highlight the selected kind, dim the other; name the example.
    let tone_selected = selected == Kind::Tone;
    scene.labels.push(Label {
        at: Vec3::new(0.0, 0.0, TONE_LABEL_Z),
        text: TONE_LABEL,
        color: if tone_selected {
            COLOR_TONE
        } else {
            COLOR_TONE_DIM
        },
        size: if tone_selected {
            SELECTED_LABEL_SIZE
        } else {
            UNSELECTED_LABEL_SIZE
        },
    });
    scene.labels.push(Label {
        at: Vec3::new(0.0, 0.0, NOISE_LABEL_Z),
        text: NOISE_LABEL,
        color: if tone_selected {
            COLOR_NOISE_DIM
        } else {
            COLOR_NOISE
        },
        size: if tone_selected {
            UNSELECTED_LABEL_SIZE
        } else {
            SELECTED_LABEL_SIZE
        },
    });
    scene.labels.push(Label {
        at: Vec3::new(0.0, 0.0, CURRENT_LABEL_Z),
        text: info.inset_label,
        color: COLOR_LABEL,
        size: CURRENT_LABEL_SIZE,
    });
    scene.labels.push(Label {
        at: Vec3::new(0.0, 0.0, HOW_TO_LABEL_Z),
        text: HOW_TO_LABEL,
        color: COLOR_LABEL,
        size: 8.2,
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
    use crate::tone_vs_noise::Example;
    use sci_core::Simulation;

    fn sim_of(example: Example) -> ToneVsNoiseSim {
        let mut sim = ToneVsNoiseSim::new();
        sim.reset(4);
        sim.trigger_action(example.action_id()).expect("select");
        sim
    }

    fn anchor_centers(scene: &Scene3D) -> Vec<Vec3> {
        scene
            .spheres
            .iter()
            .filter(|s| s.color == ANCHOR_COLOR && (s.radius - ANCHOR_RADIUS).abs() < 1e-9)
            .map(|s| s.center)
            .collect()
    }

    fn trace_lines(scene: &Scene3D, color: Rgba) -> Vec<&Line> {
        scene
            .lines
            .iter()
            .filter(|l| l.color == color && (l.width - INSET_LINE_WIDTH).abs() < 1e-9)
            .collect()
    }

    fn assert_scene_finite(scene: &Scene3D, context: &str) {
        for sphere in &scene.spheres {
            assert!(sphere.center.is_finite(), "{context}: non-finite sphere");
            assert!(
                sphere.radius.is_finite() && sphere.radius >= 0.0,
                "{context}: bad radius"
            );
        }
        for line in &scene.lines {
            assert!(
                line.from.is_finite() && line.to.is_finite(),
                "{context}: non-finite line"
            );
            assert!(line.width.is_finite() && line.width > 0.0);
        }
        for label in &scene.labels {
            assert!(label.at.is_finite(), "{context}: non-finite label");
            assert!(label.size.is_finite() && label.size > 0.0);
        }
    }

    /// Same bounds convention as `sci-viz::scene_bounds` (spheres + line ends).
    fn bounds(scene: &Scene3D) -> ([f32; 6], f32) {
        let mut min = Vec3::new(f32::INFINITY, f32::INFINITY, f32::INFINITY);
        let mut max = Vec3::new(f32::NEG_INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY);
        let mut extend = |point: Vec3, pad: f32| {
            min = Vec3::new(
                min.x.min(point.x - pad),
                min.y.min(point.y - pad),
                min.z.min(point.z - pad),
            );
            max = Vec3::new(
                max.x.max(point.x + pad),
                max.y.max(point.y + pad),
                max.z.max(point.z + pad),
            );
        };
        for sphere in &scene.spheres {
            extend(sphere.center, sphere.radius.max(0.0));
        }
        for line in &scene.lines {
            extend(line.from, 0.0);
            extend(line.to, 0.0);
        }
        let center = (min + max) * 0.5;
        let mut radius = 0.5_f32;
        for sphere in &scene.spheres {
            radius = radius.max((sphere.center - center).length() + sphere.radius.max(0.0));
        }
        for line in &scene.lines {
            for point in [line.from, line.to] {
                radius = radius.max((point - center).length());
            }
        }
        ([min.x, min.y, min.z, max.x, max.y, max.z], radius)
    }

    #[test]
    fn inset_shows_periodic_and_irregular_reference_traces_with_pinned_copy() {
        for example in [Example::TuningFork, Example::WhiteNoise] {
            let sim = sim_of(example);
            let inset = build_inset(&sim);
            assert_eq!(inset.title, INSET_TITLE);
            assert_eq!(inset.caption, INSET_CAPTION);
            assert_eq!(sim.output().inset, Some(inset.clone()));
            assert!(inset.caption.contains("periodic"));
            assert!(inset.caption.contains("irregular"));

            // 6 anchors + 1 indicator sphere.
            assert_eq!(anchor_centers(&inset.scene).len(), 6);
            assert_eq!(inset.scene.spheres.len(), 7);
            let indicator = inset
                .scene
                .spheres
                .iter()
                .find(|s| s.color != ANCHOR_COLOR)
                .expect("indicator sphere");
            assert_eq!(indicator.center, INDICATOR_CENTER);
            assert!((indicator.radius - INDICATOR_RADIUS).abs() < 1e-9);
            assert_eq!(indicator.color, example.info().kind.color());

            // 2 baselines + 2 traces × INSET_SEGMENTS.
            assert_eq!(inset.scene.lines.len(), 2 + 2 * INSET_SEGMENTS);
            let tone = trace_lines(&inset.scene, COLOR_TONE);
            let noise = trace_lines(&inset.scene, COLOR_NOISE);
            assert_eq!(tone.len(), INSET_SEGMENTS);
            assert_eq!(noise.len(), INSET_SEGMENTS);
            assert!(!tone[0].dashed && !noise[0].dashed);

            // Top trace is periodic (400 Hz, 4 cycles = repeats every 2.5 ms).
            let tone_z: Vec<f32> = (0..=INSET_SEGMENTS)
                .map(|i| {
                    if i == INSET_SEGMENTS {
                        tone[INSET_SEGMENTS - 1].to.z
                    } else {
                        tone[i].from.z
                    }
                })
                .collect();
            let noise_z: Vec<f32> = (0..=INSET_SEGMENTS)
                .map(|i| {
                    if i == INSET_SEGMENTS {
                        noise[INSET_SEGMENTS - 1].to.z
                    } else {
                        noise[i].from.z
                    }
                })
                .collect();
            for i in 0..=INSET_SEGMENTS {
                assert!(
                    tone_z[i] >= INSET_TONE_Z - INSET_AMPLITUDE - 1e-5
                        && tone_z[i] <= INSET_TONE_Z + INSET_AMPLITUDE + 1e-5,
                    "tone z out of bounds: {}",
                    tone_z[i]
                );
                assert!(
                    noise_z[i] >= INSET_NOISE_Z - INSET_NOISE_PEAK as f32 - 1e-5
                        && noise_z[i] <= INSET_NOISE_Z + INSET_NOISE_PEAK as f32 + 1e-5,
                    "noise z out of bounds: {}",
                    noise_z[i]
                );
                assert!(
                    tone_z[i] > noise_z[i],
                    "top tone trace must stay above the bottom noise trace"
                );
            }
            // 2.5 ms later = 30 segments: the periodic tone matches, noise does not.
            let offset = INSET_SEGMENTS / 4;
            let tone_diff = (0..=INSET_SEGMENTS - offset)
                .map(|i| (tone_z[i] - tone_z[i + offset]).abs())
                .fold(0.0_f32, f32::max);
            assert!(tone_diff < 1e-4, "reference tone must repeat: {tone_diff}");
            let noise_diff = (0..=INSET_SEGMENTS - offset)
                .map(|i| (noise_z[i] - noise_z[i + offset]).abs())
                .fold(0.0_f32, f32::max);
            assert!(
                noise_diff > 0.5,
                "reference noise must not repeat: {noise_diff}"
            );

            // Labels: both comparison labels, example name and how-to hint.
            let texts: Vec<&str> = inset.scene.labels.iter().map(|l| l.text).collect();
            assert_eq!(texts.len(), 4);
            assert!(texts.contains(&TONE_LABEL));
            assert!(texts.contains(&NOISE_LABEL));
            assert_eq!(texts.iter().filter(|t| **t == TONE_LABEL).count(), 1);
            assert_eq!(texts.iter().filter(|t| **t == NOISE_LABEL).count(), 1);
            assert!(texts.contains(&example.info().inset_label));
            assert!(texts.contains(&HOW_TO_LABEL));
            assert_scene_finite(&inset.scene, "inset");
        }
    }

    #[test]
    fn switching_examples_highlights_selected_kind_and_updates_current_label() {
        let tone_inset = build_inset(&sim_of(Example::TuningFork));
        let noise_inset = build_inset(&sim_of(Example::WhiteNoise));
        assert_ne!(tone_inset, noise_inset);

        let tone_label = |inset: &InsetScene, text: &str| {
            inset
                .scene
                .labels
                .iter()
                .find(|l| l.text == text)
                .copied()
                .expect("label")
        };
        // Tone selected: tone label bright + large, noise label dimmed + small.
        let tl = tone_label(&tone_inset, TONE_LABEL);
        let nl = tone_label(&tone_inset, NOISE_LABEL);
        assert_eq!(tl.color, COLOR_TONE);
        assert_eq!(tl.size, SELECTED_LABEL_SIZE);
        assert_eq!(nl.color, COLOR_NOISE_DIM);
        assert_eq!(nl.size, UNSELECTED_LABEL_SIZE);
        assert!(tl.at.z > 0.0 && nl.at.z < 0.0);

        // Noise selected: reversed highlight.
        let tl2 = tone_label(&noise_inset, TONE_LABEL);
        let nl2 = tone_label(&noise_inset, NOISE_LABEL);
        assert_eq!(tl2.color, COLOR_TONE_DIM);
        assert_eq!(tl2.size, UNSELECTED_LABEL_SIZE);
        assert_eq!(nl2.color, COLOR_NOISE);
        assert_eq!(nl2.size, SELECTED_LABEL_SIZE);

        let indicator = |inset: &InsetScene| {
            inset
                .scene
                .spheres
                .iter()
                .find(|s| s.color != ANCHOR_COLOR)
                .map(|s| s.color)
                .expect("indicator")
        };
        assert_eq!(indicator(&tone_inset), COLOR_TONE);
        assert_eq!(indicator(&noise_inset), COLOR_NOISE);

        // Selected example label changes for every example; all scenes distinct.
        let mut insets = Vec::new();
        for example in Example::ALL {
            let inset = build_inset(&sim_of(example));
            let current = inset
                .scene
                .labels
                .iter()
                .find(|l| l.text == example.info().inset_label)
                .copied()
                .expect("current example label");
            assert_eq!(current.at.z, CURRENT_LABEL_Z);
            assert!(!insets.contains(&inset), "{example:?} inset collides");
            insets.push(inset);
        }
        // Deterministic across instances.
        assert_eq!(
            build_inset(&sim_of(Example::Violin)),
            build_inset(&sim_of(Example::Violin))
        );
    }

    #[test]
    fn inset_framing_is_anchored_and_time_independent() {
        let mut reference = None;
        for example in Example::ALL {
            let mut sim = sim_of(example);
            for time in [0.0, 0.4, 1.7, 3.3, -2.0] {
                sim.time = time;
                let inset = build_inset(&sim);
                let current = bounds(&inset.scene);
                match reference {
                    None => reference = Some(current),
                    Some(expected) => {
                        assert_eq!(current, expected, "{example:?} t={time} framing drift");
                    }
                }
                assert_scene_finite(&inset.scene, "framing");
            }
            // Non-finite internal time does not change the inset.
            let normal = build_inset(&sim);
            sim.time = f64::NAN;
            assert_eq!(build_inset(&sim), normal);
            sim.time = f64::INFINITY;
            assert_eq!(build_inset(&sim), normal);
        }
        let ([min_x, min_y, min_z, max_x, max_y, max_z], radius) = reference.expect("bounds");
        assert!((min_x + INSET_HALF_X + ANCHOR_RADIUS).abs() < 1e-4);
        assert!((max_x - INSET_HALF_X - ANCHOR_RADIUS).abs() < 1e-4);
        assert!((min_z + INSET_HALF_Z + ANCHOR_RADIUS).abs() < 1e-4);
        assert!((max_z - INSET_HALF_Z - ANCHOR_RADIUS).abs() < 1e-4);
        assert!((min_y + ANCHOR_Y + ANCHOR_RADIUS).abs() < 1e-4);
        assert!((max_y - ANCHOR_Y - ANCHOR_RADIUS).abs() < 1e-4);
        assert!(radius.is_finite() && radius > INSET_HALF_Z);

        // The six anchors are the xz corners plus the two y poles.
        let anchors = anchor_centers(&build_inset(&sim_of(Example::Chalk)).scene);
        for &x in &[-INSET_HALF_X, INSET_HALF_X] {
            for &z in &[-INSET_HALF_Z, INSET_HALF_Z] {
                assert!(
                    anchors
                        .iter()
                        .any(|a| (*a - Vec3::new(x, 0.0, z)).length() < 1e-5),
                    "missing anchor ({x}, 0, {z})"
                );
            }
        }
        for &y in &[-ANCHOR_Y, ANCHOR_Y] {
            assert!(
                anchors
                    .iter()
                    .any(|a| (*a - Vec3::new(0.0, y, 0.0)).length() < 1e-5),
                "missing anchor (0, {y}, 0)"
            );
        }
    }
}
