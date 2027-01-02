//! Main 3D scene of the tone-vs-noise simulation.
//!
//! A 3D oscilloscope and a 3D spectrum analyser in one tilted view:
//! - the waveform trace runs along x (time 0–10 ms, `x` from -9 to 9), with the
//!   amplitude mapped to z (±2) at y = 0; its color is cool cyan for a musical
//!   tone and hot orange for noise. The displayed slice scrolls slowly so
//!   periodic tones visibly repeat and noise stays jagged;
//! - behind it (y = 5.25–5.95) stand 16 3D boxes: the 0–4000 Hz spectrum bars
//!   (front / top / right faces so they read as solid 3D columns);
//! - static labels give the example name, the big 乐音 / 非乐音 classification,
//!   the one-line rule and axis hints. All label texts are `&'static str`.
//!
//! The scene is a pure function of the model state (time and selected example).

use sci_core::{Label, Line, Polygon, Rgba, Scene3D, Vec3};

use crate::tone_vs_noise::ToneVsNoiseSim;
use crate::tone_vs_noise::signal::{SPECTRUM_BINS, WINDOW_MS};

/// Left end of the waveform trace (time 0 ms).
pub(crate) const WAVE_X_LEFT: f32 = -9.0;
/// Right end of the waveform trace (time 10 ms).
pub(crate) const WAVE_X_RIGHT: f32 = 9.0;
/// Waveform amplitude scale: sample ±1 maps to z ±2.
pub(crate) const WAVE_HALF_HEIGHT: f32 = 2.0;
/// Number of waveform segments along the trace.
pub(crate) const WAVE_SEGMENTS: usize = 200;
/// Waveform stroke width in world units.
pub(crate) const WAVE_LINE_WIDTH: f32 = 0.12;

/// Spectrum bar layout: 16 bars spread from [`BAR_X_LEFT`] to [`BAR_X_RIGHT`].
pub(crate) const BAR_X_LEFT: f32 = -8.5;
/// Right edge of the spectrum bar row.
pub(crate) const BAR_X_RIGHT: f32 = 8.5;
/// z of the bar base plane.
pub(crate) const BAR_BASE_Z: f32 = -2.8;
/// z height of a full (spectrum value 1.0) bar.
pub(crate) const BAR_MAX_HEIGHT: f32 = 3.4;
/// Minimum visible bar height (keeps all 16 bars present even at zero).
pub(crate) const BAR_MIN_HEIGHT: f32 = 0.06;
/// Half width of one bar along x.
pub(crate) const BAR_HALF_WIDTH: f32 = 0.36;
/// Front face depth (closer to the camera).
pub(crate) const BAR_Y_FRONT: f32 = 5.25;
/// Back face depth.
pub(crate) const BAR_Y_BACK: f32 = 5.95;
/// Number of spectrum bars.
pub(crate) const BAR_COUNT: usize = SPECTRUM_BINS;
/// Center x of the spectrum row.
const BAR_CENTER_X: f32 = (BAR_X_LEFT + BAR_X_RIGHT) * 0.5;

const AXIS_COLOR: Rgba = Rgba::with_alpha(148, 163, 184, 150);
const AXIS_LINE_WIDTH: f32 = 0.05;
const COLOR_LABEL: Rgba = Rgba::rgb(241, 245, 249);
const COLOR_SUBLABEL: Rgba = Rgba::rgb(203, 213, 225);

const TITLE_SIZE: f32 = 11.5;
const KIND_SIZE: f32 = 13.0;
const PROPERTY_SIZE: f32 = 8.8;
const AXIS_LABEL_SIZE: f32 = 8.2;
const TICK_SIZE: f32 = 7.5;

/// Axes: waveform centerline, amplitude axis at the left and spectrum baseline.
fn push_axes(scene: &mut Scene3D) {
    scene.lines.push(Line {
        from: Vec3::new(WAVE_X_LEFT - 0.3, 0.0, 0.0),
        to: Vec3::new(WAVE_X_RIGHT + 0.3, 0.0, 0.0),
        color: AXIS_COLOR,
        width: AXIS_LINE_WIDTH,
        dashed: true,
    });
    scene.lines.push(Line {
        from: Vec3::new(WAVE_X_LEFT - 0.35, 0.0, -WAVE_HALF_HEIGHT - 0.1),
        to: Vec3::new(WAVE_X_LEFT - 0.35, 0.0, WAVE_HALF_HEIGHT + 0.1),
        color: AXIS_COLOR,
        width: AXIS_LINE_WIDTH,
        dashed: false,
    });
    scene.lines.push(Line {
        from: Vec3::new(BAR_X_LEFT - 0.15, BAR_Y_FRONT, BAR_BASE_Z),
        to: Vec3::new(BAR_X_RIGHT + 0.15, BAR_Y_FRONT, BAR_BASE_Z),
        color: AXIS_COLOR,
        width: AXIS_LINE_WIDTH,
        dashed: false,
    });
}

/// Traveling 3D waveform trace: x = time, z = amplitude, y = 0.
fn push_wave(sim: &ToneVsNoiseSim, scene: &mut Scene3D, color: Rgba) {
    let mut previous: Option<Vec3> = None;
    for i in 0..=WAVE_SEGMENTS {
        let u = i as f32 / WAVE_SEGMENTS as f32;
        let x = WAVE_X_LEFT + (WAVE_X_RIGHT - WAVE_X_LEFT) * u;
        let t_seconds = WINDOW_MS * f64::from(u) / 1000.0;
        let amp = sim.display_sample(t_seconds);
        let z = if amp.is_finite() {
            ((amp as f32) * WAVE_HALF_HEIGHT).clamp(-WAVE_HALF_HEIGHT, WAVE_HALF_HEIGHT)
        } else {
            0.0
        };
        let point = Vec3::new(x, 0.0, z);
        if let Some(from) = previous {
            scene.lines.push(Line {
                from,
                to: point,
                color,
                width: WAVE_LINE_WIDTH,
                dashed: false,
            });
        }
        previous = Some(point);
    }
}

/// 16 3D spectrum bars behind the waveform, each a small front / top / side box.
fn push_bars(sim: &ToneVsNoiseSim, scene: &mut Scene3D) {
    let spectrum = sim.signals().spectrum(sim.example());
    let kind = sim.example().info().kind;
    let step = (BAR_X_RIGHT - BAR_X_LEFT) / BAR_COUNT as f32;
    for (b, &raw) in spectrum.iter().enumerate() {
        let value = if raw.is_finite() {
            raw.clamp(0.0, 1.0) as f32
        } else {
            0.0
        };
        let center = BAR_X_LEFT + (b as f32 + 0.5) * step;
        let x0 = center - BAR_HALF_WIDTH;
        let x1 = center + BAR_HALF_WIDTH;
        let z0 = BAR_BASE_Z;
        let z1 = z0 + (value * BAR_MAX_HEIGHT).max(BAR_MIN_HEIGHT);
        let (y0, y1) = (BAR_Y_FRONT, BAR_Y_BACK);

        // Front face (towards -y, the camera side).
        scene.polygons.push(Polygon {
            corners: vec![
                Vec3::new(x0, y0, z0),
                Vec3::new(x1, y0, z0),
                Vec3::new(x1, y0, z1),
                Vec3::new(x0, y0, z1),
            ],
            color: kind.color(),
        });
        // Top face.
        scene.polygons.push(Polygon {
            corners: vec![
                Vec3::new(x0, y0, z1),
                Vec3::new(x1, y0, z1),
                Vec3::new(x1, y1, z1),
                Vec3::new(x0, y1, z1),
            ],
            color: kind.light_color(),
        });
        // Right (+x) side face, visible from the initial camera yaw.
        scene.polygons.push(Polygon {
            corners: vec![
                Vec3::new(x1, y0, z0),
                Vec3::new(x1, y1, z0),
                Vec3::new(x1, y1, z1),
                Vec3::new(x1, y0, z1),
            ],
            color: kind.dark_color(),
        });
    }
}

/// Guide title shown below the waveform/spectrum.
pub(crate) const GUIDE_TITLE: &str = "怎样区分乐音和非乐音？(how to tell)";
/// Three-step guide lines (pinned copy, also mirrored in the readout).
pub(crate) const GUIDE_LINES: [&str; 3] = [
    "1) 波形：周期性重复 = 乐音；杂乱不重复 = 非乐音",
    "2) 音高：有确定音高 = 乐音；没有确定音高 = 非乐音",
    "3) 频谱：分立谐波柱 = 乐音；连续宽带 = 非乐音",
];
/// z positions of the guide title and its three lines.
pub(crate) const GUIDE_ZS: [f32; 4] = [-4.9, -5.8, -6.6, -7.4];

/// Static labels: example name, classification, rule, axis hints, ticks and
/// the always-visible three-step how-to-tell guide below the waveform.
fn push_labels(sim: &ToneVsNoiseSim, scene: &mut Scene3D) {
    let info = sim.example().info();
    let kind = info.kind;
    let mut push = |at: Vec3, text: &'static str, color: Rgba, size: f32| {
        scene.labels.push(Label {
            at,
            text,
            color,
            size,
        });
    };
    // Header block above the waveform.
    push(Vec3::new(0.0, 0.0, 5.4), info.name, COLOR_LABEL, TITLE_SIZE);
    push(
        Vec3::new(0.0, 0.0, 4.25),
        kind.label(),
        kind.color(),
        KIND_SIZE,
    );
    push(
        Vec3::new(0.0, 0.0, 3.35),
        kind.property(),
        COLOR_SUBLABEL,
        PROPERTY_SIZE,
    );
    // Waveform axis hints.
    push(
        Vec3::new(-7.6, 0.0, 2.75),
        "振幅 (amplitude)",
        COLOR_SUBLABEL,
        AXIS_LABEL_SIZE,
    );
    push(
        Vec3::new(0.0, 0.0, -3.55),
        "时间 (time) → 10 ms",
        COLOR_SUBLABEL,
        AXIS_LABEL_SIZE,
    );
    push(
        Vec3::new(WAVE_X_LEFT, 0.0, -2.35),
        "0 ms",
        COLOR_SUBLABEL,
        TICK_SIZE,
    );
    push(
        Vec3::new(WAVE_X_RIGHT, 0.0, -2.35),
        "10 ms",
        COLOR_SUBLABEL,
        TICK_SIZE,
    );
    // Spectrum hint above the 3D bars.
    push(
        Vec3::new(BAR_CENTER_X, BAR_Y_FRONT, 1.35),
        "频谱：0 → 4000 Hz (spectrum)",
        COLOR_SUBLABEL,
        AXIS_LABEL_SIZE,
    );
    // Three-step guide below the waveform and spectrum.
    push(
        Vec3::new(0.0, 0.0, GUIDE_ZS[0]),
        GUIDE_TITLE,
        COLOR_LABEL,
        10.0,
    );
    for (line, z) in GUIDE_LINES.into_iter().zip(GUIDE_ZS[1..].iter()) {
        push(Vec3::new(0.0, 0.0, *z), line, COLOR_SUBLABEL, 8.4);
    }
}

/// Fills the main 3D scene (pure read of `sim`, never mutates it).
pub(crate) fn add_scene(sim: &ToneVsNoiseSim, scene: &mut Scene3D) {
    let kind = sim.example().info().kind;
    push_axes(scene);
    push_wave(sim, scene, kind.color());
    push_bars(sim, scene);
    push_labels(sim, scene);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tone_vs_noise::{Example, Kind};
    use sci_core::Simulation;

    /// Polygons per bar (front, top, right side).
    const BAR_POLYGONS: usize = 3;

    fn sim_of(example: Example) -> ToneVsNoiseSim {
        let mut sim = ToneVsNoiseSim::new();
        sim.reset(5);
        sim.trigger_action(example.action_id()).expect("select");
        sim
    }

    fn scene_of(sim: &ToneVsNoiseSim) -> Scene3D {
        let mut scene = Scene3D::default();
        add_scene(sim, &mut scene);
        scene
    }

    fn wave_lines(scene: &Scene3D, kind: Kind) -> Vec<&Line> {
        scene
            .lines
            .iter()
            .filter(|l| l.color == kind.color() && (l.width - WAVE_LINE_WIDTH).abs() < 1e-6)
            .collect()
    }

    /// Top z of each spectrum bar, indexed by bin (polygons are 3 per bar in order).
    fn bar_tops(scene: &Scene3D) -> Vec<f32> {
        (0..BAR_COUNT)
            .map(|b| {
                let group = &scene.polygons[b * BAR_POLYGONS..(b + 1) * BAR_POLYGONS];
                group
                    .iter()
                    .flat_map(|p| p.corners.iter())
                    .map(|c| c.z)
                    .fold(f32::NEG_INFINITY, f32::max)
            })
            .collect()
    }

    fn bar_centers(scene: &Scene3D) -> Vec<f32> {
        let step = (BAR_X_RIGHT - BAR_X_LEFT) / BAR_COUNT as f32;
        (0..BAR_COUNT)
            .map(|b| {
                let group = &scene.polygons[b * BAR_POLYGONS..(b + 1) * BAR_POLYGONS];
                let mut min_x = f32::INFINITY;
                let mut max_x = f32::NEG_INFINITY;
                for p in group {
                    for c in &p.corners {
                        min_x = min_x.min(c.x);
                        max_x = max_x.max(c.x);
                    }
                }
                let expected = BAR_X_LEFT + (b as f32 + 0.5) * step;
                assert!(
                    ((min_x + max_x) * 0.5 - expected).abs() < 1e-4,
                    "bar {b} center mismatch"
                );
                (min_x + max_x) * 0.5
            })
            .collect()
    }

    fn label_texts(scene: &Scene3D) -> Vec<&'static str> {
        scene.labels.iter().map(|l| l.text).collect()
    }

    fn assert_scene_finite(scene: &Scene3D, context: &str) {
        for line in &scene.lines {
            assert!(
                line.from.is_finite() && line.to.is_finite(),
                "{context}: non-finite line {:?} -> {:?}",
                line.from,
                line.to
            );
            assert!(
                line.width.is_finite() && line.width > 0.0,
                "{context}: bad width {}",
                line.width
            );
        }
        for polygon in &scene.polygons {
            assert!(polygon.corners.len() >= 3, "{context}: degenerate polygon");
            assert!(
                polygon.corners.iter().all(|c| c.is_finite()),
                "{context}: non-finite polygon {polygon:?}"
            );
        }
        for label in &scene.labels {
            assert!(
                label.at.is_finite(),
                "{context}: non-finite label {}",
                label.text
            );
            assert!(
                label.size.is_finite() && label.size > 0.0,
                "{context}: bad label size {}",
                label.size
            );
        }
    }

    #[test]
    fn scene_shows_3d_wave_bars_and_static_labels_for_every_example() {
        for example in Example::ALL {
            let sim = sim_of(example);
            let scene = scene_of(&sim);
            let info = example.info();
            let kind = info.kind;

            // Axes (3) + waveform segments (200).
            assert_eq!(scene.lines.len(), 3 + WAVE_SEGMENTS, "{example:?}");
            let wave = wave_lines(&scene, kind);
            assert_eq!(wave.len(), WAVE_SEGMENTS, "{example:?}");
            // The trace is a continuous 3D ribbon: x = time, y = 0, z = amplitude.
            let mut head = wave[0].from;
            for line in &wave {
                assert_eq!(line.from, head, "{example:?} trace is not connected");
                assert!(!line.dashed);
                assert_eq!(line.from.y, 0.0);
                assert_eq!(line.to.y, 0.0);
                assert!(
                    line.from.z.abs() <= WAVE_HALF_HEIGHT + 1e-6
                        && line.to.z.abs() <= WAVE_HALF_HEIGHT + 1e-6,
                    "{example:?} amplitude out of bounds"
                );
                head = line.to;
            }
            assert!((wave[0].from.x - WAVE_X_LEFT).abs() < 1e-6);
            assert!((wave[WAVE_SEGMENTS - 1].to.x - WAVE_X_RIGHT).abs() < 1e-6);
            let peak_z = wave
                .iter()
                .flat_map(|l| [l.from.z.abs(), l.to.z.abs()])
                .fold(0.0_f32, f32::max);
            assert!(
                peak_z > 1.0 && peak_z <= WAVE_HALF_HEIGHT + 1e-6,
                "{example:?} peak z {peak_z}"
            );

            // 16 3D bars, 3 faces each, in depth behind the waveform.
            assert_eq!(
                scene.polygons.len(),
                BAR_COUNT * BAR_POLYGONS,
                "{example:?}"
            );
            assert!(scene.spheres.is_empty());
            let centers = bar_centers(&scene);
            assert_eq!(centers.len(), BAR_COUNT);
            for (b, polygon) in scene.polygons.iter().enumerate() {
                let color = polygon.color;
                let allowed = [kind.color(), kind.light_color(), kind.dark_color()];
                assert!(allowed.contains(&color), "{example:?} bar face color");
                for corner in &polygon.corners {
                    assert!(
                        corner.y >= BAR_Y_FRONT - 1e-6 && corner.y <= BAR_Y_BACK + 1e-6,
                        "{example:?} bar {} outside depth: {:?}",
                        b / BAR_POLYGONS,
                        corner
                    );
                    assert!(corner.z >= BAR_BASE_Z - 1e-6);
                    assert!(corner.z <= BAR_BASE_Z + BAR_MAX_HEIGHT + 1e-6);
                }
            }
            let tops = bar_tops(&scene);
            let spectrum = sim.signals().spectrum(example);
            let tallest = tops
                .iter()
                .enumerate()
                .max_by(|a, b| a.1.total_cmp(b.1))
                .map(|(i, _)| i)
                .expect("bars");
            let expected_tallest = spectrum
                .iter()
                .enumerate()
                .max_by(|a, b| a.1.total_cmp(b.1))
                .map(|(i, _)| i)
                .expect("spectrum");
            assert_eq!(tallest, expected_tallest, "{example:?} tallest bar bin");
            assert!(
                tops.iter()
                    .all(|t| *t >= BAR_BASE_Z + BAR_MIN_HEIGHT - 1e-6),
                "{example:?} bars must be visible"
            );

            // Labels: example name, big classification, property, axis hints.
            let texts = label_texts(&scene);
            assert!(texts.contains(&info.name), "{example:?} missing name");
            assert!(texts.contains(&kind.label()));
            assert!(texts.contains(&kind.property()));
            assert!(texts.contains(&"振幅 (amplitude)"));
            assert!(texts.contains(&"时间 (time) → 10 ms"));
            assert!(texts.contains(&"频谱：0 → 4000 Hz (spectrum)"));
            assert!(texts.contains(&"0 ms"));
            assert!(texts.contains(&"10 ms"));
            assert!(texts.contains(&GUIDE_TITLE));
            for line in GUIDE_LINES {
                assert!(texts.contains(&line), "missing guide line {line}");
            }
            assert_eq!(texts.len(), 12);
            let kind_label = scene
                .labels
                .iter()
                .find(|l| l.text == kind.label())
                .expect("kind label");
            assert_eq!(kind_label.color, kind.color());
            assert_eq!(kind_label.size, KIND_SIZE);
            assert!(kind_label.at.z > 4.0 && kind_label.at.z < 5.0);
        }
    }

    #[test]
    fn scene_is_finite_across_examples_times_and_non_finite_time() {
        for example in Example::ALL {
            let mut sim = sim_of(example);
            for time in [0.0, 0.05, 0.37, 1.2, 2.4, 4.2, 17.5] {
                sim.time = time;
                let scene = scene_of(&sim);
                assert_scene_finite(&scene, &format!("{example:?} t={time}"));
                for line in wave_lines(&scene, example.info().kind) {
                    assert!(line.from.z.abs() <= WAVE_HALF_HEIGHT + 1e-6);
                    assert!(line.to.z.abs() <= WAVE_HALF_HEIGHT + 1e-6);
                }
            }
            // Non-finite internal time must not leak into geometry.
            sim.time = 0.0;
            let zero = scene_of(&sim);
            for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                sim.time = bad;
                let scene = scene_of(&sim);
                assert_scene_finite(&scene, &format!("{example:?} t={bad}"));
                assert_eq!(scene, zero, "{example:?} {bad} should read as t=0");
            }
            sim.time = f64::MAX;
            let scene = scene_of(&sim);
            assert_scene_finite(&scene, &format!("{example:?} t=MAX"));
            for line in wave_lines(&scene, example.info().kind) {
                assert!(line.from.z.abs() <= WAVE_HALF_HEIGHT + 1e-6);
                assert!(line.to.z.abs() <= WAVE_HALF_HEIGHT + 1e-6);
            }
        }
    }

    #[test]
    fn wave_travels_over_time_and_tones_gather_bars_while_noise_spreads_them() {
        // The displayed slice scrolls: scenes at different times differ.
        for example in [Example::TuningFork, Example::WhiteNoise] {
            let mut sim = sim_of(example);
            let start = wave_lines(&scene_of(&sim), example.info().kind)
                .iter()
                .map(|l| l.to.z)
                .collect::<Vec<_>>();
            sim.time = 0.6;
            let later = wave_lines(&scene_of(&sim), example.info().kind)
                .iter()
                .map(|l| l.to.z)
                .collect::<Vec<_>>();
            assert_eq!(start.len(), later.len());
            let changed = start
                .iter()
                .zip(later.iter())
                .filter(|(a, b)| (**a - **b).abs() > 1e-4)
                .count();
            assert!(
                changed > 20,
                "{example:?}: only {changed} wave points moved"
            );

            // Periodic tone: the waveform at t and t + period match.
            if let Some(f0) = crate::tone_vs_noise::signal::fundamental_hz(example) {
                let scene = scene_of(&sim);
                let wave = wave_lines(&scene, example.info().kind);
                let period = 1.0 / f0;
                let mut checked = 0;
                for line in &wave {
                    let u = (line.from.x - WAVE_X_LEFT) / (WAVE_X_RIGHT - WAVE_X_LEFT);
                    let t = f64::from(u) * 0.010;
                    if t + period <= 0.010 + 1e-6 {
                        let expected = (sim.display_sample(t + period) as f32) * WAVE_HALF_HEIGHT;
                        assert!(
                            (line.from.z - expected).abs() < 1e-4,
                            "tuning fork periodicity at t={t}"
                        );
                        checked += 1;
                    }
                }
                assert!(checked > 50);
            }
        }

        // Tuning fork: a single tall bar (440 Hz) and 15 stubs.
        let fork = scene_of(&sim_of(Example::TuningFork));
        let fork_tops = bar_tops(&fork);
        let fork_raised: Vec<usize> = fork_tops
            .iter()
            .enumerate()
            .filter(|&(_, &top)| top > BAR_BASE_Z + 0.5)
            .map(|(i, _)| i)
            .collect();
        assert_eq!(fork_raised, vec![1], "440 Hz falls in bin 1 (250–500 Hz)");
        assert!(
            (fork_tops[1] - (BAR_BASE_Z + BAR_MAX_HEIGHT)).abs() < 1e-4,
            "tuning fork bar should be full height"
        );

        // White noise: bars spread across many bins.
        let white = scene_of(&sim_of(Example::WhiteNoise));
        let white_tops = bar_tops(&white);
        let white_raised = white_tops
            .iter()
            .filter(|&&top| top > BAR_BASE_Z + 0.4)
            .count();
        assert!(white_raised >= 8, "white noise raised bars: {white_raised}");

        // Thunder leans low; chalk leans high.
        let thunder = bar_tops(&scene_of(&sim_of(Example::Thunder)));
        let chalk = bar_tops(&scene_of(&sim_of(Example::Chalk)));
        let low_avg = |tops: &[f32]| tops[..4].iter().sum::<f32>() / 4.0;
        let high_avg = |tops: &[f32]| tops[12..].iter().sum::<f32>() / 4.0;
        assert!(
            low_avg(&thunder) > high_avg(&thunder),
            "thunder should lean low"
        );
        assert!(high_avg(&chalk) > low_avg(&chalk), "chalk should lean high");

        // Glass: sparse irregular wave with both quiet gaps and tall peaks.
        let glass_scene = scene_of(&sim_of(Example::Glass));
        let glass_wave = wave_lines(&glass_scene, Kind::Noise);
        let quiet = glass_wave
            .iter()
            .filter(|l| l.from.z.abs() < 0.15 && l.to.z.abs() < 0.15)
            .count();
        let loud = glass_wave
            .iter()
            .filter(|l| l.from.z.abs() > 0.5 || l.to.z.abs() > 0.5)
            .count();
        assert!(quiet > 20 && loud > 5, "glass quiet={quiet} loud={loud}");
    }

    #[test]
    fn switching_kind_changes_scene_color_labels_and_bars() {
        let tone = scene_of(&sim_of(Example::Violin));
        let noise = scene_of(&sim_of(Example::WhiteNoise));
        assert_ne!(tone, noise);
        assert!(tone.labels.iter().any(|l| l.text == "乐音 (musical tone)"));
        assert!(
            tone.labels
                .iter()
                .any(|l| l.text == "有规则振动 · 有确定音高")
        );
        assert!(tone.labels.iter().any(|l| l.text == "小提琴 (violin)"));
        assert!(noise.labels.iter().any(|l| l.text == "非乐音 (noise)"));
        assert!(
            noise
                .labels
                .iter()
                .any(|l| l.text == "不规则振动 · 没有确定音高")
        );
        assert!(
            noise
                .labels
                .iter()
                .any(|l| l.text == "白噪声/沙沙声 (white noise)")
        );
        assert!(!noise.labels.iter().any(|l| l.text == "乐音 (musical tone)"));
        assert_eq!(wave_lines(&tone, Kind::Tone).len(), WAVE_SEGMENTS);
        assert!(wave_lines(&tone, Kind::Noise).is_empty());
        assert_eq!(wave_lines(&noise, Kind::Noise).len(), WAVE_SEGMENTS);
        assert!(wave_lines(&noise, Kind::Tone).is_empty());
        // Same kind, different example: still different scenes (wave + name).
        let flute = scene_of(&sim_of(Example::Flute));
        assert_ne!(tone, flute);
        assert!(flute.labels.iter().any(|l| l.text == "长笛 (flute)"));
    }

    #[test]
    fn scene_is_deterministic_for_equal_state() {
        let a = sim_of(Example::Voice);
        let b = sim_of(Example::Voice);
        assert_eq!(scene_of(&a), scene_of(&b));
        let mut a = a;
        let mut b = b;
        for _ in 0..26 {
            a.step(0.05);
            b.step(0.05);
        }
        assert_eq!(scene_of(&a), scene_of(&b));
        // Each example produces a distinct scene (wave shape / name / color).
        let scenes: Vec<Scene3D> = Example::ALL.iter().map(|&e| scene_of(&sim_of(e))).collect();
        for i in 0..scenes.len() {
            for j in i + 1..scenes.len() {
                assert_ne!(scenes[i], scenes[j], "{i} vs {j}");
            }
        }
    }
}
