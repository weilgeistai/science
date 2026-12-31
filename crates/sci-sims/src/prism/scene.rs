//! Main xz-plane scene of the prism: white light source, glass prism, screen,
//! split spectrum rays with rainbow bands, and the seven-colour mixing mode.

use sci_core::{Label, Line, Polygon, Rgba, Scene3D, Vec3};

use super::{
    Mode, PRISM_A, PRISM_B, PRISM_C, PrismSim, RAY_START, SCREEN_X, SPECTRUM, SpectrumTrace,
    trace_spectrum,
};

// ---- Screen ----
const SCREEN_HALF_WIDTH: f32 = 0.3;
const SCREEN_Z_MIN: f32 = -2.0;
const SCREEN_Z_MAX: f32 = 15.0;
const SCREEN_EDGE_WIDTH: f32 = 0.16;
/// x extent of the rainbow bands pasted onto the front of the screen.
const BAND_X_MIN: f32 = 16.65;
const BAND_X_MAX: f32 = 17.15;

// ---- Prism and beams ----
const PRISM_LINE_WIDTH: f32 = 0.18;
const BEAM_WIDTH: f32 = 0.35;
const RAY_WIDTH: f32 = 0.16;
const RAY_INSIDE_ALPHA: u8 = 150;
/// Dispersion above which the seven colours are drawn separately.
const DISPERSION_EPS: f64 = 0.001;
const RAINBOW_LABEL_OFFSET_Z: f32 = 1.5;
const RED_VIOLET_LABEL_X: f32 = 18.4;
const RED_VIOLET_LABEL_SIZE: f32 = 9.5;

// ---- Source and screen spot ----
const SOURCE_RADIUS: f32 = 1.1;
const SOURCE_HALO_RADIUS: f32 = 1.75;
const SOURCE_LABEL_OFFSET_Z: f32 = 0.7;
const CIRCLE_SEGMENTS: usize = 12;
const SPOT_CENTER_X: f32 = 16.9;
const SPOT_RADIUS_X: f32 = 0.38;
const SPOT_RADIUS_Z: f32 = 0.75;
const SPOT_SEGMENTS: usize = 16;
const SPOT_LABEL_OFFSET_Z: f32 = 1.6;

// ---- Mix mode ----
const MIX_START_X: f32 = -15.5;
const MIX_START_Z_BASE: f32 = 3.0;
const MIX_START_Z_STEP: f32 = 1.6;
const MIX_RAY_WIDTH: f32 = 0.18;
const LENS_X: f32 = 0.0;
const LENS_Z: f32 = 8.0;
const LENS_RADIUS: f32 = 1.1;
const LENS_SEGMENTS: usize = 16;
const LENS_EDGE_WIDTH: f32 = 0.16;
const LENS_LABEL_OFFSET_Z: f32 = 0.8;

// ---- Styling ----
const COLOR_PRISM_FILL: Rgba = Rgba::with_alpha(191, 219, 254, 90);
const COLOR_PRISM_LINE: Rgba = Rgba::rgb(191, 219, 254);
const COLOR_SCREEN: Rgba = Rgba::rgb(30, 41, 59);
const COLOR_SCREEN_EDGE: Rgba = Rgba::rgb(100, 116, 139);
const COLOR_SOURCE_CORE: Rgba = Rgba::rgb(254, 249, 195);
const COLOR_SOURCE_HALO: Rgba = Rgba::with_alpha(253, 224, 71, 70);
const COLOR_BEAM: Rgba = Rgba::rgb(255, 251, 235);
const COLOR_SPOT: Rgba = Rgba::rgb(255, 255, 255);
const COLOR_LENS: Rgba = Rgba::rgb(219, 234, 254);
const COLOR_LENS_EDGE: Rgba = Rgba::rgb(147, 197, 253);
const COLOR_TEXT: Rgba = Rgba::rgb(226, 232, 240);

/// Source, screen, and either the split prisms rays or the mixing beams.
pub(crate) fn add_scene(sim: &PrismSim, scene: &mut Scene3D) {
    add_source(scene);
    add_screen(scene);
    match sim.mode() {
        Mode::Split => add_split(scene, sim.dispersion()),
        Mode::Mix => add_mix(scene),
    }
}

/// Points of an axis-aligned rectangle in the xz plane.
fn rect_points(x0: f32, x1: f32, z0: f32, z1: f32) -> Vec<Vec3> {
    vec![
        Vec3::new(x0, 0.0, z0),
        Vec3::new(x1, 0.0, z0),
        Vec3::new(x1, 0.0, z1),
        Vec3::new(x0, 0.0, z1),
    ]
}

/// Points of an ellipse in the xz plane.
fn ellipse_points(cx: f32, cz: f32, rx: f32, rz: f32, segments: usize) -> Vec<Vec3> {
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

/// Glowing pale-yellow light source at `RAY_START`.
fn add_source(scene: &mut Scene3D) {
    let cx = RAY_START.0 as f32;
    let cz = RAY_START.1 as f32;
    scene.polygons.push(Polygon {
        corners: ellipse_points(
            cx,
            cz,
            SOURCE_HALO_RADIUS,
            SOURCE_HALO_RADIUS,
            CIRCLE_SEGMENTS,
        ),
        color: COLOR_SOURCE_HALO,
    });
    scene.polygons.push(Polygon {
        corners: ellipse_points(cx, cz, SOURCE_RADIUS, SOURCE_RADIUS, CIRCLE_SEGMENTS),
        color: COLOR_SOURCE_CORE,
    });
    scene.labels.push(Label {
        at: Vec3::new(cx, 0.0, cz + SOURCE_HALO_RADIUS + SOURCE_LABEL_OFFSET_Z),
        text: "光源 (light source)",
        color: COLOR_TEXT,
        size: 10.0,
    });
}

/// Vertical dark screen panel at `SCREEN_X`.
fn add_screen(scene: &mut Scene3D) {
    let x0 = SCREEN_X as f32 - SCREEN_HALF_WIDTH;
    let x1 = SCREEN_X as f32 + SCREEN_HALF_WIDTH;
    scene.polygons.push(Polygon {
        corners: rect_points(x0, x1, SCREEN_Z_MIN, SCREEN_Z_MAX),
        color: COLOR_SCREEN,
    });
    let edges = [
        (x0, SCREEN_Z_MIN, x1, SCREEN_Z_MIN),
        (x1, SCREEN_Z_MIN, x1, SCREEN_Z_MAX),
        (x1, SCREEN_Z_MAX, x0, SCREEN_Z_MAX),
        (x0, SCREEN_Z_MAX, x0, SCREEN_Z_MIN),
    ];
    for (ax, az, bx, bz) in edges {
        scene.lines.push(Line {
            from: Vec3::new(ax, 0.0, az),
            to: Vec3::new(bx, 0.0, bz),
            color: COLOR_SCREEN_EDGE,
            width: SCREEN_EDGE_WIDTH,
            dashed: false,
        });
    }
    scene.labels.push(Label {
        at: Vec3::new(SCREEN_X as f32, 0.0, SCREEN_Z_MAX + 1.1),
        text: "屏幕 (screen)",
        color: COLOR_TEXT,
        size: 10.0,
    });
}

/// Translucent prism triangle with an outline and label.
fn add_prism(scene: &mut Scene3D) {
    let a = Vec3::new(PRISM_A.0 as f32, 0.0, PRISM_A.1 as f32);
    let b = Vec3::new(PRISM_B.0 as f32, 0.0, PRISM_B.1 as f32);
    let c = Vec3::new(PRISM_C.0 as f32, 0.0, PRISM_C.1 as f32);
    scene.polygons.push(Polygon {
        corners: vec![a, b, c],
        color: COLOR_PRISM_FILL,
    });
    for (from, to) in [(a, b), (b, c), (c, a)] {
        scene.lines.push(Line {
            from,
            to,
            color: COLOR_PRISM_LINE,
            width: PRISM_LINE_WIDTH,
            dashed: false,
        });
    }
    scene.labels.push(Label {
        at: Vec3::new(-4.6, 0.0, 16.2),
        text: "棱镜 (prism)",
        color: COLOR_TEXT,
        size: 10.0,
    });
}

/// Split mode: incident white beam, prism, seven colour rays or white spot.
fn add_split(scene: &mut Scene3D, dispersion: f64) {
    let trace = trace_spectrum(dispersion);
    add_prism(scene);
    let Some(first) = trace.rays.first() else {
        return;
    };
    scene.lines.push(Line {
        from: Vec3::new(RAY_START.0 as f32, 0.0, RAY_START.1 as f32),
        to: first.entry,
        color: COLOR_BEAM,
        width: BEAM_WIDTH,
        dashed: false,
    });
    if trace.dispersion > DISPERSION_EPS {
        add_dispersion(scene, &trace);
    } else {
        add_white_ray(scene, &trace);
    }
}

/// Seven coloured rays through the prism plus the rainbow bands on the screen.
fn add_dispersion(scene: &mut Scene3D, trace: &SpectrumTrace) {
    for ray in &trace.rays {
        let inside = Rgba::with_alpha(ray.color.r, ray.color.g, ray.color.b, RAY_INSIDE_ALPHA);
        scene.lines.push(Line {
            from: ray.entry,
            to: ray.exit,
            color: inside,
            width: RAY_WIDTH,
            dashed: false,
        });
        scene.lines.push(Line {
            from: ray.exit,
            to: ray.screen_hit,
            color: ray.color,
            width: RAY_WIDTH,
            dashed: false,
        });
    }
    let (Some(z_min), Some(z_max)) = (
        trace.screen_z.iter().copied().reduce(f32::min),
        trace.screen_z.iter().copied().reduce(f32::max),
    ) else {
        return;
    };
    let span = z_max - z_min;
    if !span.is_finite() || span <= 1e-6 {
        return;
    }
    // Red lands highest (largest z), violet lowest: fill the span with seven
    // equal bands ordered red -> violet from top to bottom.
    let band_height = span / SPECTRUM.len() as f32;
    for (index, (color, _)) in SPECTRUM.iter().enumerate() {
        let top = z_max - index as f32 * band_height;
        let bottom = top - band_height;
        scene.polygons.push(Polygon {
            corners: rect_points(BAND_X_MIN, BAND_X_MAX, bottom, top),
            color: *color,
        });
    }
    let screen_x = SCREEN_X as f32;
    scene.labels.push(Label {
        at: Vec3::new(screen_x, 0.0, z_max + RAINBOW_LABEL_OFFSET_Z),
        text: "七色彩带 (rainbow)",
        color: COLOR_TEXT,
        size: 10.0,
    });
    scene.labels.push(Label {
        at: Vec3::new(RED_VIOLET_LABEL_X, 0.0, z_max),
        text: SPECTRUM[0].1,
        color: SPECTRUM[0].0,
        size: RED_VIOLET_LABEL_SIZE,
    });
    scene.labels.push(Label {
        at: Vec3::new(RED_VIOLET_LABEL_X, 0.0, z_min),
        text: SPECTRUM[SPECTRUM.len() - 1].1,
        color: SPECTRUM[SPECTRUM.len() - 1].0,
        size: RED_VIOLET_LABEL_SIZE,
    });
}

/// Dispersion ≈ 0: all colours follow the same white polyline and leave a
/// white spot on the screen.
fn add_white_ray(scene: &mut Scene3D, trace: &SpectrumTrace) {
    let Some(ray) = trace.rays.first() else {
        return;
    };
    for (from, to) in [(ray.entry, ray.exit), (ray.exit, ray.screen_hit)] {
        scene.lines.push(Line {
            from,
            to,
            color: COLOR_BEAM,
            width: BEAM_WIDTH,
            dashed: false,
        });
    }
    push_spot(scene, ray.screen_hit.z);
    scene.labels.push(Label {
        at: Vec3::new(SCREEN_X as f32, 0.0, ray.screen_hit.z + SPOT_LABEL_OFFSET_Z),
        text: "白色光斑 (white spot)",
        color: COLOR_TEXT,
        size: 10.0,
    });
}

/// White elliptical light spot pasted on the front of the screen.
fn push_spot(scene: &mut Scene3D, cz: f32) {
    scene.polygons.push(Polygon {
        corners: ellipse_points(
            SPOT_CENTER_X,
            cz,
            SPOT_RADIUS_X,
            SPOT_RADIUS_Z,
            SPOT_SEGMENTS,
        ),
        color: COLOR_SPOT,
    });
}

/// Mix mode: seven coloured beams through a lens recombine into white light.
fn add_mix(scene: &mut Scene3D) {
    let lens = Vec3::new(LENS_X, 0.0, LENS_Z);
    for (index, (color, _)) in SPECTRUM.iter().enumerate() {
        let from = Vec3::new(
            MIX_START_X,
            0.0,
            MIX_START_Z_BASE + index as f32 * MIX_START_Z_STEP,
        );
        scene.lines.push(Line {
            from,
            to: lens,
            color: *color,
            width: MIX_RAY_WIDTH,
            dashed: false,
        });
    }
    let ring = ellipse_points(LENS_X, LENS_Z, LENS_RADIUS, LENS_RADIUS, LENS_SEGMENTS);
    for k in 0..ring.len() {
        scene.lines.push(Line {
            from: ring[k],
            to: ring[(k + 1) % ring.len()],
            color: COLOR_LENS_EDGE,
            width: LENS_EDGE_WIDTH,
            dashed: false,
        });
    }
    scene.polygons.push(Polygon {
        corners: ring,
        color: COLOR_LENS,
    });
    scene.labels.push(Label {
        at: Vec3::new(LENS_X, 0.0, LENS_Z + LENS_RADIUS + LENS_LABEL_OFFSET_Z),
        text: "透镜 (lens)",
        color: COLOR_TEXT,
        size: 10.0,
    });
    let screen_hit = Vec3::new(SCREEN_X as f32, 0.0, LENS_Z);
    scene.lines.push(Line {
        from: lens,
        to: screen_hit,
        color: COLOR_BEAM,
        width: BEAM_WIDTH,
        dashed: false,
    });
    push_spot(scene, LENS_Z);
    scene.labels.push(Label {
        at: Vec3::new(SCREEN_X as f32, 0.0, LENS_Z + SPOT_LABEL_OFFSET_Z),
        text: "白光 = 七色光混合",
        color: COLOR_TEXT,
        size: 10.0,
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prism::{RAY_START, SCREEN_X, trace_spectrum};
    use sci_core::Simulation;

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

    fn is_spectrum_color(color: Rgba) -> bool {
        SPECTRUM.iter().any(|(c, _)| *c == color)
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
    fn split_mode_draws_prism_white_beam_seven_rays_and_rainbow() {
        let sim = PrismSim::new();
        let scene = sim.output().scene;
        for text in [
            "光源 (light source)",
            "棱镜 (prism)",
            "屏幕 (screen)",
            "七色彩带 (rainbow)",
            "红 (red)",
            "紫 (violet)",
        ] {
            assert!(has_label(&scene, text), "missing label {text}");
        }
        assert!(!has_label(&scene, "白色光斑 (white spot)"));

        // Translucent prism triangle A/B/C.
        let prism = scene
            .polygons
            .iter()
            .find(|poly| poly.color == COLOR_PRISM_FILL)
            .expect("prism fill polygon");
        assert_eq!(prism.corners.len(), 3);
        assert!(approx(prism.corners[0].x, 0.0) && approx(prism.corners[0].z, 15.0));
        assert!(approx(prism.corners[1].x, -5.5) && approx(prism.corners[1].z, 5.5));
        assert!(approx(prism.corners[2].x, 5.5) && approx(prism.corners[2].z, 5.5));

        let trace = trace_spectrum(1.0);
        // Bright incident white beam from RAY_START to the entry point.
        let beam = scene
            .lines
            .iter()
            .find(|line| line.color == COLOR_BEAM && line.width == BEAM_WIDTH)
            .expect("white incident beam");
        assert!(approx(beam.from.x, RAY_START.0 as f32));
        assert!(approx(beam.from.z, RAY_START.1 as f32));
        assert!(approx(beam.to.x, trace.rays[0].entry.x));
        assert!(approx(beam.to.z, trace.rays[0].entry.z));

        // Seven coloured exterior rays exit -> screen, one per colour.
        for (index, ray) in trace.rays.iter().enumerate() {
            let color = SPECTRUM[index].0;
            let rays: Vec<&Line> = scene
                .lines
                .iter()
                .filter(|line| line.color == color && line.width == RAY_WIDTH)
                .collect();
            assert_eq!(rays.len(), 1, "one exterior ray for colour {index}");
            let line = rays[0];
            assert!(approx(line.from.x, ray.exit.x) && approx(line.from.z, ray.exit.z));
            assert!(approx(line.to.x, ray.screen_hit.x) && approx(line.to.z, ray.screen_hit.z));
        }

        // Seven rainbow bands on the screen, red at the top (high z).
        let bands: Vec<&Polygon> = scene
            .polygons
            .iter()
            .filter(|poly| is_spectrum_color(poly.color))
            .collect();
        assert_eq!(bands.len(), 7, "seven rainbow band polygons");
        let z_max = trace
            .screen_z
            .iter()
            .copied()
            .fold(f32::NEG_INFINITY, f32::max);
        let z_min = trace.screen_z.iter().copied().fold(f32::INFINITY, f32::min);
        let span = z_max - z_min;
        assert!(span >= 1.5, "rainbow span {span}");
        let band_height = span / 7.0;
        for (index, (color, _)) in SPECTRUM.iter().enumerate() {
            let band = bands
                .iter()
                .find(|poly| poly.color == *color)
                .expect("missing rainbow band colour");
            let (min_x, max_x, min_z, max_z) = bounds(band);
            assert!(approx(min_x, 16.65) && approx(max_x, 17.15));
            let expected_top = z_max - index as f32 * band_height;
            let expected_bottom = expected_top - band_height;
            assert!((max_z - expected_top).abs() < 1e-3);
            assert!((min_z - expected_bottom).abs() < 1e-3);
        }
        let red_band = bands
            .iter()
            .find(|poly| poly.color == SPECTRUM[0].0)
            .expect("red band");
        let violet_band = bands
            .iter()
            .find(|poly| poly.color == SPECTRUM[6].0)
            .expect("violet band");
        assert!(bounds(red_band).3 > bounds(violet_band).3);
    }

    #[test]
    fn zero_dispersion_scene_shows_white_spot_instead_of_rainbow() {
        let mut sim = PrismSim::new();
        sim.param_set_mut().set("dispersion", 0.0).unwrap();
        let scene = sim.output().scene;
        assert!(has_label(&scene, "白色光斑 (white spot)"));
        assert!(!has_label(&scene, "七色彩带 (rainbow)"));
        assert!(!has_label(&scene, "红 (red)"));
        assert!(!has_label(&scene, "紫 (violet)"));
        assert!(has_label(&scene, "棱镜 (prism)"));
        assert!(has_label(&scene, "光源 (light source)"));
        assert!(has_label(&scene, "屏幕 (screen)"));

        // No spectrum-coloured rays or colour bands at zero dispersion.
        assert!(
            scene
                .lines
                .iter()
                .all(|line| !is_spectrum_color(line.color))
        );
        assert!(
            scene
                .polygons
                .iter()
                .all(|poly| !is_spectrum_color(poly.color))
        );
        assert!(
            scene
                .polygons
                .iter()
                .any(|poly| poly.color == COLOR_PRISM_FILL)
        );

        // White polyline: source -> entry -> exit -> screen.
        let trace = trace_spectrum(0.0);
        let ray = &trace.rays[0];
        let white: Vec<&Line> = scene
            .lines
            .iter()
            .filter(|line| line.color == COLOR_BEAM && line.width == BEAM_WIDTH)
            .collect();
        assert_eq!(white.len(), 3, "incident + inside + exiting white beam");
        let ends = [
            (RAY_START.0 as f32, RAY_START.1 as f32),
            (ray.entry.x, ray.entry.z),
            (ray.exit.x, ray.exit.z),
            (ray.screen_hit.x, ray.screen_hit.z),
        ];
        for pair in ends.windows(2) {
            assert!(
                white.iter().any(|line| approx(line.from.x, pair[0].0)
                    && approx(line.from.z, pair[0].1)
                    && approx(line.to.x, pair[1].0)
                    && approx(line.to.z, pair[1].1)),
                "missing white segment {:?} -> {:?}",
                pair[0],
                pair[1]
            );
        }

        // White spot ellipse on the screen at the common landing point.
        let spot = scene
            .polygons
            .iter()
            .find(|poly| poly.color == COLOR_SPOT)
            .expect("white spot polygon");
        assert!(spot.corners.len() >= 8);
        let (min_x, max_x, min_z, max_z) = bounds(spot);
        assert!(approx((min_x + max_x) * 0.5, 16.9));
        assert!(((min_z + max_z) * 0.5 - ray.screen_hit.z).abs() < 0.05);
        assert!(max_x < SCREEN_X as f32 + 0.3 + 1e-4);
    }

    #[test]
    fn mix_mode_converges_seven_colors_to_white_beam() {
        let mut sim = PrismSim::new();
        sim.trigger_action("toggle_mode").unwrap();
        let scene = sim.output().scene;
        assert!(has_label(&scene, "透镜 (lens)"));
        assert!(has_label(&scene, "白光 = 七色光混合"));
        assert!(has_label(&scene, "光源 (light source)"));
        assert!(has_label(&scene, "屏幕 (screen)"));
        assert!(!has_label(&scene, "棱镜 (prism)"));
        assert!(!has_label(&scene, "七色彩带 (rainbow)"));
        assert!(!has_label(&scene, "白色光斑 (white spot)"));
        assert!(
            scene
                .polygons
                .iter()
                .all(|poly| poly.color != COLOR_PRISM_FILL)
        );

        // Seven coloured beams from the left converge on the lens at (0, 8).
        for (index, (color, _)) in SPECTRUM.iter().enumerate() {
            let rays: Vec<&Line> = scene
                .lines
                .iter()
                .filter(|line| line.color == *color && line.width == MIX_RAY_WIDTH)
                .collect();
            assert_eq!(rays.len(), 1, "one mix beam for colour {index}");
            let line = rays[0];
            assert!(approx(line.from.x, -15.5));
            assert!(approx(line.from.z, 3.0 + index as f32 * 1.6));
            assert!(approx(line.to.x, 0.0));
            assert!(approx(line.to.z, 8.0));
        }
        // No coloured ray continues past the lens.
        assert!(
            scene
                .lines
                .iter()
                .filter(|line| is_spectrum_color(line.color))
                .all(|line| line.to.x <= 1e-4)
        );

        // Lens disk of radius 1.1 centred at (0, 8).
        let lens = scene
            .polygons
            .iter()
            .find(|poly| poly.color == COLOR_LENS)
            .expect("lens disk");
        assert!(lens.corners.len() >= 12);
        for corner in &lens.corners {
            let r = (corner.x.powi(2) + (corner.z - 8.0).powi(2)).sqrt();
            assert!((r - 1.1).abs() < 1e-3, "lens corner radius {r}");
        }

        // Thick white beam from the lens to the screen centre.
        let beam = scene
            .lines
            .iter()
            .find(|line| line.color == COLOR_BEAM && line.width == BEAM_WIDTH)
            .expect("white beam");
        assert!(approx(beam.from.x, 0.0) && approx(beam.from.z, 8.0));
        assert!(approx(beam.to.x, 17.0) && approx(beam.to.z, 8.0));

        // White spot at the screen centre.
        let spot = scene
            .polygons
            .iter()
            .find(|poly| poly.color == COLOR_SPOT)
            .expect("white spot");
        let (min_x, max_x, min_z, max_z) = bounds(spot);
        assert!(approx((min_x + max_x) * 0.5, 16.9));
        assert!(approx((min_z + max_z) * 0.5, 8.0));
    }

    #[test]
    fn all_scene_primitives_are_finite_across_modes_and_dispersions() {
        for dispersion in [0.0, 0.3, 1.0, 2.0] {
            for mix in [false, true] {
                let mut sim = PrismSim::new();
                sim.param_set_mut().set("dispersion", dispersion).unwrap();
                if mix {
                    sim.trigger_action("toggle_mode").unwrap();
                }
                let out = sim.output();
                assert!(!out.scene.lines.is_empty());
                assert!(!out.scene.polygons.is_empty());
                assert!(!out.scene.labels.is_empty());
                assert_scene_finite(&out.scene);
                let inset = out.inset.expect("inset present");
                assert_scene_finite(&inset.scene);
            }
        }
    }
}
