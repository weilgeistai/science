//! Main xz-plane scene of static electricity: table, rod, cloth, electron
//! transfer animation, charge signs, and paper scraps attracted to the rod.

use sci_core::{Label, Line, Polygon, Rgba, Scene3D, Shadow, Sphere, Vec3};

use super::{ELECTRONS_PER_RUB, RUB_SECS, StaticElectricitySim};

// ---- Table ----
const TABLE_X_MIN: f32 = -14.0;
const TABLE_X_MAX: f32 = 14.0;
const TABLE_LINE_WIDTH: f32 = 0.12;

// ---- Rod ----
const ROD_CX: f32 = -2.0;
const ROD_CZ: f32 = 8.0;
const ROD_HALF_LEN: f32 = 5.0;
const ROD_HALF_H: f32 = 0.45;
const ROD_CORNER: f32 = 0.18;
const ROD_LABEL_Z: f32 = 10.1;

// ---- Cloth ----
const CLOTH_REST_X: f32 = 1.6;
const CLOTH_REST_Z: f32 = 7.2;
const CLOTH_HALF_W: f32 = 1.3;
const CLOTH_HALF_H: f32 = 0.65;
const CLOTH_CORNER: f32 = 0.18;
const CLOTH_SWING_AMP: f32 = 3.4;
const CLOTH_SWING_CYCLES: f32 = 2.0;
const CLOTH_LABEL_Z: f32 = 5.8;

// ---- Charge signs ----
const SIGN_RADIUS: f32 = 0.32;
const SIGN_SEGMENTS: usize = 12;
const ROD_SIGN_Z: f32 = 9.0;
const CLOTH_SIGN_Z: f32 = 7.8;
const ROD_SIGN_X_MIN: f32 = -5.5;
const ROD_SIGN_X_MAX: f32 = 1.5;
const CLOTH_SIGN_SPACING: f32 = 0.42;

// ---- Electrons ----
const ELECTRON_RADIUS: f32 = 0.28;
const ELECTRON_SPREAD_X: f32 = 1.0;
const ELECTRON_CLOTH_SPREAD_X: f32 = 0.4;
const ELECTRON_ARC_LIFT: f32 = 1.2;
const ELECTRON_LABEL_SIZE: f32 = 9.0;

// ---- Paper scraps ----
const PAPER_HALF_W: f32 = 0.38;
const PAPER_HALF_H: f32 = 0.26;
const PAPER_EDGE_WIDTH: f32 = 0.06;
const PAPER_STUCK_X_MIN: f32 = 1.2;
const PAPER_STUCK_X_MAX: f32 = 2.8;
const PAPER_STUCK_Z: f32 = 7.2;
const PAPER_STUCK_Z_STEP: f32 = 0.08;
const PAPER_LABEL_AT: (f32, f32) = (7.7, 1.35);
const PAPER_ROTATIONS: [f32; 6] = [0.35, -0.55, 0.85, -0.25, 0.65, -0.75];

// ---- Styling ----
const COLOR_GROUND: Rgba = Rgba::rgb(100, 116, 139);
const COLOR_GLASS_ROD: Rgba = Rgba::with_alpha(186, 230, 253, 200);
const COLOR_RUBBER_ROD: Rgba = Rgba::rgb(55, 65, 81);
const COLOR_SILK: Rgba = Rgba::rgb(244, 194, 194);
const COLOR_FUR: Rgba = Rgba::rgb(146, 64, 14);
const COLOR_POSITIVE: Rgba = Rgba::rgb(239, 68, 68);
const COLOR_NEGATIVE: Rgba = Rgba::rgb(59, 130, 246);
const COLOR_ELECTRON: Rgba = Rgba::rgb(59, 130, 246);
const COLOR_PAPER_FILL: Rgba = Rgba::rgb(250, 245, 225);
const COLOR_PAPER_EDGE: Rgba = Rgba::rgb(180, 160, 120);
const COLOR_TEXT: Rgba = Rgba::rgb(226, 232, 240);
const COLOR_WHITE: Rgba = Rgba::rgb(255, 255, 255);

const LABEL_GLASS_ROD: &str = "玻璃棒 (glass rod)";
const LABEL_RUBBER_ROD: &str = "橡胶棒 (rubber rod)";
const LABEL_SILK: &str = "丝绸 (silk)";
const LABEL_FUR: &str = "毛皮 (fur)";
const LABEL_PAPER: &str = "纸屑 (paper scraps)";
const SIGN_PLUS: &str = "+";
const SIGN_MINUS: &str = "−";

/// Adds the table, rod, cloth, charge signs, electrons and paper scraps.
pub(crate) fn add_scene(sim: &StaticElectricitySim, scene: &mut Scene3D) {
    add_table(scene);
    add_rod(sim, scene);
    let cloth_x = cloth_x(sim);
    add_cloth(sim, cloth_x, scene);
    add_charge_signs(sim, cloth_x, scene);
    add_electrons(sim, cloth_x, scene);
    add_paper(sim, scene);
}

/// Points of a chamfered rectangle (rounded corners) in the xz plane.
fn rounded_rect_points(cx: f32, cz: f32, half_w: f32, half_h: f32, corner: f32) -> Vec<Vec3> {
    let c = corner.min(half_w).min(half_h);
    vec![
        Vec3::new(cx - half_w + c, 0.0, cz - half_h),
        Vec3::new(cx + half_w - c, 0.0, cz - half_h),
        Vec3::new(cx + half_w, 0.0, cz - half_h + c),
        Vec3::new(cx + half_w, 0.0, cz + half_h - c),
        Vec3::new(cx + half_w - c, 0.0, cz + half_h),
        Vec3::new(cx - half_w + c, 0.0, cz + half_h),
        Vec3::new(cx - half_w, 0.0, cz + half_h - c),
        Vec3::new(cx - half_w, 0.0, cz - half_h + c),
    ]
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

/// Points of a rotated rectangle in the xz plane.
fn rotated_rect_points(cx: f32, cz: f32, half_w: f32, half_h: f32, angle: f32) -> Vec<Vec3> {
    let (sin_a, cos_a) = angle.sin_cos();
    [
        (-half_w, -half_h),
        (half_w, -half_h),
        (half_w, half_h),
        (-half_w, half_h),
    ]
    .into_iter()
    .map(|(dx, dz)| {
        Vec3::new(
            cx + dx * cos_a - dz * sin_a,
            0.0,
            cz + dx * sin_a + dz * cos_a,
        )
    })
    .collect()
}

/// Horizontal x of the cloth: resting on the right, or sliding during a rub.
fn cloth_x(sim: &StaticElectricitySim) -> f32 {
    if sim.rub_timer > 0.0 {
        let frac = (1.0 - sim.rub_timer / RUB_SECS).clamp(0.0, 1.0) as f32;
        ROD_CX + CLOTH_SWING_AMP * (frac * CLOTH_SWING_CYCLES * std::f32::consts::TAU).sin()
    } else {
        CLOTH_REST_X
    }
}

/// Point along the electron flight arc (quadratic Bézier).
fn quadratic(a: Vec3, control: Vec3, b: Vec3, u: f32) -> Vec3 {
    let one = 1.0 - u;
    Vec3::new(
        one * one * a.x + 2.0 * one * u * control.x + u * u * b.x,
        0.0,
        one * one * a.z + 2.0 * one * u * control.z + u * u * b.z,
    )
}

/// Evenly spreads `count` positions across `[x_min, x_max]`.
fn spread(x_min: f32, x_max: f32, index: usize, count: usize) -> f32 {
    if count <= 1 {
        (x_min + x_max) * 0.5
    } else {
        x_min + (x_max - x_min) * index as f32 / (count - 1) as f32
    }
}

/// Table line along z = 0.
fn add_table(scene: &mut Scene3D) {
    scene.lines.push(Line {
        from: Vec3::new(TABLE_X_MIN, 0.0, 0.0),
        to: Vec3::new(TABLE_X_MAX, 0.0, 0.0),
        color: COLOR_GROUND,
        width: TABLE_LINE_WIDTH,
        dashed: false,
    });
}

/// Horizontal rod with its material colour and label.
fn add_rod(sim: &StaticElectricitySim, scene: &mut Scene3D) {
    let (color, label) = if sim.rod_positive() {
        (COLOR_GLASS_ROD, LABEL_GLASS_ROD)
    } else {
        (COLOR_RUBBER_ROD, LABEL_RUBBER_ROD)
    };
    scene.polygons.push(Polygon {
        corners: rounded_rect_points(ROD_CX, ROD_CZ, ROD_HALF_LEN, ROD_HALF_H, ROD_CORNER),
        color,
    });
    // Soft shadow on the table below the floating rod (fades with height).
    scene.shadows.push(Shadow {
        center: Vec3::new(ROD_CX, 0.0, ROD_CZ),
        radius_x: ROD_HALF_LEN + 0.3,
        radius_y: ROD_HALF_H + 0.2,
        alpha: 90,
    });
    scene.labels.push(Label {
        at: Vec3::new(ROD_CX, 0.0, ROD_LABEL_Z),
        text: label,
        color: COLOR_TEXT,
        size: 10.0,
    });
}

/// Cloth of the current material, sliding along the rod while rubbing.
fn add_cloth(sim: &StaticElectricitySim, cloth_x: f32, scene: &mut Scene3D) {
    let (color, label) = if sim.rod_positive() {
        (COLOR_SILK, LABEL_SILK)
    } else {
        (COLOR_FUR, LABEL_FUR)
    };
    scene.polygons.push(Polygon {
        corners: rounded_rect_points(
            cloth_x,
            CLOTH_REST_Z,
            CLOTH_HALF_W,
            CLOTH_HALF_H,
            CLOTH_CORNER,
        ),
        color,
    });
    // Soft shadow on the table below the floating cloth (fades with height).
    scene.shadows.push(Shadow {
        center: Vec3::new(cloth_x, 0.0, CLOTH_REST_Z),
        radius_x: CLOTH_HALF_W + 0.25,
        radius_y: CLOTH_HALF_H + 0.2,
        alpha: 90,
    });
    scene.labels.push(Label {
        at: Vec3::new(cloth_x, 0.0, CLOTH_LABEL_Z),
        text: label,
        color: COLOR_TEXT,
        size: 10.0,
    });
}

/// Pushes one charge disc with its "+" or "−" label.
fn push_charge_sign(scene: &mut Scene3D, center: Vec3, color: Rgba, positive: bool) {
    scene.polygons.push(Polygon {
        corners: circle_points(center, SIGN_RADIUS, SIGN_SEGMENTS),
        color,
    });
    scene.labels.push(Label {
        at: center,
        text: if positive { SIGN_PLUS } else { SIGN_MINUS },
        color: COLOR_WHITE,
        size: 11.0,
    });
}

/// Charge signs: a row above the rod and a row on the cloth.
fn add_charge_signs(sim: &StaticElectricitySim, cloth_x: f32, scene: &mut Scene3D) {
    let count = (sim.charge_units() / 2) as usize;
    if count == 0 {
        return;
    }
    let rod_sign = sim.rod_sign();
    let rod_color = if rod_sign > 0 {
        COLOR_POSITIVE
    } else {
        COLOR_NEGATIVE
    };
    for index in 0..count {
        let x = spread(ROD_SIGN_X_MIN, ROD_SIGN_X_MAX, index, count);
        push_charge_sign(
            scene,
            Vec3::new(x, 0.0, ROD_SIGN_Z),
            rod_color,
            rod_sign > 0,
        );
    }
    let cloth_sign = sim.cloth_sign();
    let cloth_color = if cloth_sign > 0 {
        COLOR_POSITIVE
    } else {
        COLOR_NEGATIVE
    };
    let offset = (count as f32 - 1.0) * 0.5;
    for index in 0..count {
        let x = cloth_x + (index as f32 - offset) * CLOTH_SIGN_SPACING;
        push_charge_sign(
            scene,
            Vec3::new(x, 0.0, CLOTH_SIGN_Z),
            cloth_color,
            cloth_sign > 0,
        );
    }
}

/// Four blue electrons flying from the donor to the acceptor during a rub.
fn add_electrons(sim: &StaticElectricitySim, cloth_x: f32, scene: &mut Scene3D) {
    if sim.rub_timer <= 0.0 {
        return;
    }
    let count = ELECTRONS_PER_RUB as usize;
    let progress = (1.0 - sim.rub_timer / RUB_SECS).clamp(0.0, 1.0);
    let rod_to_cloth = sim.electron_flow_rod_to_cloth();
    let mid = (count as f32 - 1.0) * 0.5;
    for index in 0..count {
        let rod_point = Vec3::new(
            ROD_CX + (index as f32 - mid) * ELECTRON_SPREAD_X,
            0.0,
            ROD_CZ,
        );
        let cloth_point = Vec3::new(
            cloth_x + (index as f32 - mid) * ELECTRON_CLOTH_SPREAD_X,
            0.0,
            CLOTH_REST_Z,
        );
        let (start, end) = if rod_to_cloth {
            (rod_point, cloth_point)
        } else {
            (cloth_point, rod_point)
        };
        let control = Vec3::new(
            (start.x + end.x) * 0.5,
            0.0,
            (start.z + end.z) * 0.5 + ELECTRON_ARC_LIFT,
        );
        let u = (progress * 1.2 - index as f64 * 0.08).clamp(0.0, 1.0) as f32;
        let center = quadratic(start, control, end, u);
        scene.spheres.push(Sphere {
            center,
            radius: ELECTRON_RADIUS,
            color: COLOR_ELECTRON,
        });
        scene.labels.push(Label {
            at: center,
            text: SIGN_MINUS,
            color: COLOR_WHITE,
            size: ELECTRON_LABEL_SIZE,
        });
    }
}

/// Adsorption point of a paper scrap near the right end of the rod.
fn stuck_point(index: usize, count: usize) -> Vec3 {
    let x = spread(PAPER_STUCK_X_MIN, PAPER_STUCK_X_MAX, index, count);
    let offset = index as f32 - (count as f32 - 1.0) * 0.5;
    Vec3::new(x, 0.0, PAPER_STUCK_Z + offset * PAPER_STUCK_Z_STEP)
}

/// Six paper scraps resting on the table, lifted to the rod when charged.
fn add_paper(sim: &StaticElectricitySim, scene: &mut Scene3D) {
    let count = sim.paper_rest.len();
    let lift = sim.paper_lift.clamp(0.0, 1.0);
    for (index, rest) in sim.paper_rest.iter().enumerate() {
        let stuck = stuck_point(index, count);
        let cx = rest.x + (stuck.x - rest.x) * lift;
        let cz = rest.z + (stuck.z - rest.z) * lift;
        let angle = PAPER_ROTATIONS[index % PAPER_ROTATIONS.len()];
        let corners = rotated_rect_points(cx, cz, PAPER_HALF_W, PAPER_HALF_H, angle);
        for k in 0..corners.len() {
            scene.lines.push(Line {
                from: corners[k],
                to: corners[(k + 1) % corners.len()],
                color: COLOR_PAPER_EDGE,
                width: PAPER_EDGE_WIDTH,
                dashed: false,
            });
        }
        scene.polygons.push(Polygon {
            corners,
            color: COLOR_PAPER_FILL,
        });
        // Contact shadow on the table under each scrap; when the charged rod
        // lifts a scrap the shadow fades and shrinks with its height.
        scene.shadows.push(Shadow {
            center: Vec3::new(cx, 0.0, cz),
            radius_x: PAPER_HALF_W * 1.25,
            radius_y: PAPER_HALF_H * 1.1,
            alpha: 90,
        });
    }
    scene.labels.push(Label {
        at: Vec3::new(PAPER_LABEL_AT.0, 0.0, PAPER_LABEL_AT.1),
        text: LABEL_PAPER,
        color: COLOR_TEXT,
        size: 10.0,
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::electrostatics::Pair;
    use sci_core::{Polygon, Simulation};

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

    fn advance(sim: &mut StaticElectricitySim, secs: f64) {
        let steps = (secs / 0.01).round() as usize;
        for _ in 0..steps {
            sim.step(0.01);
        }
    }

    fn electron_spheres(scene: &Scene3D) -> Vec<&Sphere> {
        scene
            .spheres
            .iter()
            .filter(|s| s.color == COLOR_ELECTRON && (s.radius - ELECTRON_RADIUS).abs() < 1e-6)
            .collect()
    }

    fn discs(scene: &Scene3D, color: Rgba) -> Vec<&Polygon> {
        scene
            .polygons
            .iter()
            .filter(|poly| poly.color == color && poly.corners.len() == SIGN_SEGMENTS)
            .collect()
    }

    fn paper_centers(scene: &Scene3D) -> Vec<(f32, f32)> {
        scene
            .polygons
            .iter()
            .filter(|poly| poly.color == COLOR_PAPER_FILL)
            .map(center)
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
    }

    #[test]
    fn scene_shows_rod_cloth_and_material_labels() {
        let mut sim = StaticElectricitySim::new();
        let scene = sim.output().scene;
        for text in [LABEL_GLASS_ROD, LABEL_SILK, LABEL_PAPER] {
            assert!(has_label(&scene, text), "missing label {text}");
        }
        assert!(!has_label(&scene, LABEL_RUBBER_ROD));
        assert!(!has_label(&scene, LABEL_FUR));

        // Glass rod: horizontal, centred at (-2, 8), 10 long, 0.9 high.
        let glass_rod = scene
            .polygons
            .iter()
            .find(|poly| poly.color == COLOR_GLASS_ROD)
            .expect("glass rod polygon");
        let (min_x, max_x, min_z, max_z) = bounds(glass_rod);
        assert!(((min_x + max_x) * 0.5 + 2.0).abs() < 1e-4);
        assert!(((min_z + max_z) * 0.5 - 8.0).abs() < 1e-4);
        assert!(((max_x - min_x) - 10.0).abs() < 1e-4);
        assert!(((max_z - min_z) - 0.9).abs() < 1e-4);
        assert!(glass_rod.corners.len() >= 4);
        let rod_label = scene
            .labels
            .iter()
            .find(|label| label.text == LABEL_GLASS_ROD)
            .expect("rod label");
        assert!(rod_label.at.z > max_z + 0.5, "rod label sits above the rod");

        // Silk: 2.6 x 1.3, resting at (1.6, 7.2).
        let silk = scene
            .polygons
            .iter()
            .find(|poly| poly.color == COLOR_SILK)
            .expect("silk polygon");
        let (min_x, max_x, min_z, max_z) = bounds(silk);
        assert!(((min_x + max_x) * 0.5 - CLOTH_REST_X).abs() < 1e-4);
        assert!(((min_z + max_z) * 0.5 - CLOTH_REST_Z).abs() < 1e-4);
        assert!(((max_x - min_x) - 2.6).abs() < 1e-4);
        assert!(((max_z - min_z) - 1.3).abs() < 1e-4);

        // Table line at z = 0 from x = -14 to 14.
        let table = scene
            .lines
            .iter()
            .find(|line| line.color == COLOR_GROUND)
            .expect("table line");
        assert!((table.from.x.min(table.to.x) + 14.0).abs() < 1e-4);
        assert!((table.from.x.max(table.to.x) - 14.0).abs() < 1e-4);
        assert_eq!(table.from.z, 0.0);
        assert_eq!(table.to.z, 0.0);

        // Six paper scraps rest on the table at the stored rest positions.
        let scraps: Vec<&Polygon> = scene
            .polygons
            .iter()
            .filter(|poly| poly.color == COLOR_PAPER_FILL)
            .collect();
        assert_eq!(scraps.len(), sim.paper_rest.len());
        assert_eq!(scraps.len(), 6);
        for (poly, rest) in scraps.iter().zip(&sim.paper_rest) {
            let (cx, cz) = center(poly);
            assert!((cx - rest.x).abs() < 1e-4);
            assert!((cz - rest.z).abs() < 1e-4);
            assert!((cz - 0.35).abs() <= 0.06);
        }
        let outlines = scene
            .lines
            .iter()
            .filter(|line| line.color == COLOR_PAPER_EDGE)
            .count();
        assert_eq!(outlines, scraps.len() * 4);

        // Switching materials swaps labels and colours.
        sim.trigger_action("swap_pair").unwrap();
        let scene = sim.output().scene;
        for text in [LABEL_RUBBER_ROD, LABEL_FUR, LABEL_PAPER] {
            assert!(has_label(&scene, text), "missing label {text}");
        }
        assert!(!has_label(&scene, LABEL_GLASS_ROD));
        assert!(!has_label(&scene, LABEL_SILK));
        assert!(!scene.polygons.iter().any(|p| p.color == COLOR_GLASS_ROD));
        assert!(!scene.polygons.iter().any(|p| p.color == COLOR_SILK));
        let rubber_rod = scene
            .polygons
            .iter()
            .find(|poly| poly.color == COLOR_RUBBER_ROD)
            .expect("rubber rod polygon");
        let (cx, cz) = center(rubber_rod);
        assert!((cx + 2.0).abs() < 1e-4 && (cz - 8.0).abs() < 1e-4);
        let fur = scene
            .polygons
            .iter()
            .find(|poly| poly.color == COLOR_FUR)
            .expect("fur polygon");
        let (cx, cz) = center(fur);
        assert!((cx - CLOTH_REST_X).abs() < 1e-4 && (cz - CLOTH_REST_Z).abs() < 1e-4);
    }

    #[test]
    fn electrons_fly_during_rub_and_disappear_after() {
        let mut sim = StaticElectricitySim::new();
        assert!(electron_spheres(&sim.output().scene).is_empty());

        sim.trigger_action("rub").unwrap();
        let scene = sim.output().scene;
        let electrons = electron_spheres(&scene);
        assert_eq!(electrons.len(), ELECTRONS_PER_RUB as usize);
        for electron in &electrons {
            assert!((electron.radius - 0.28).abs() < 1e-6);
            assert!(electron.center.is_finite());
            assert!(
                scene.labels.iter().any(|label| {
                    label.text == SIGN_MINUS
                        && label.color == COLOR_WHITE
                        && (label.at.x - electron.center.x).abs() < 1e-4
                        && (label.at.z - electron.center.z).abs() < 1e-4
                }),
                "each electron carries a white − label"
            );
        }

        // Glass + silk: electrons leave the rod on the left near z ≈ 8.
        advance(&mut sim, 0.1);
        let glass = sim.output().scene;
        let glass_positions: Vec<Vec3> =
            electron_spheres(&glass).iter().map(|s| s.center).collect();
        assert_eq!(glass_positions.len(), 4);
        let avg_x = glass_positions.iter().map(|p| p.x).sum::<f32>() / 4.0;
        let avg_z = glass_positions.iter().map(|p| p.z).sum::<f32>() / 4.0;
        assert!(
            avg_x < 0.0,
            "glass + silk electrons start at the rod: {avg_x}"
        );
        assert!(
            avg_z > 7.6,
            "glass + silk electrons start at the rod: {avg_z}"
        );

        // Rubber + fur: electrons leave the fur on the right near z ≈ 7.2.
        let mut rubber = StaticElectricitySim::new();
        rubber.trigger_action("swap_pair").unwrap();
        rubber.trigger_action("rub").unwrap();
        advance(&mut rubber, 0.1);
        let rubber_scene = rubber.output().scene;
        let rubber_positions: Vec<Vec3> = electron_spheres(&rubber_scene)
            .iter()
            .map(|s| s.center)
            .collect();
        assert_eq!(rubber_positions.len(), 4);
        let avg_x = rubber_positions.iter().map(|p| p.x).sum::<f32>() / 4.0;
        let avg_z = rubber_positions.iter().map(|p| p.z).sum::<f32>() / 4.0;
        assert!(
            avg_x > 0.5,
            "rubber + fur electrons start at the fur: {avg_x}"
        );
        assert!(
            avg_z < 7.6,
            "rubber + fur electrons start at the fur: {avg_z}"
        );
        assert_ne!(glass_positions, rubber_positions);

        // After the rub animation finishes the electrons disappear.
        advance(&mut sim, 1.0);
        assert!(electron_spheres(&sim.output().scene).is_empty());
        advance(&mut rubber, 1.0);
        assert!(electron_spheres(&rubber.output().scene).is_empty());
    }

    #[test]
    fn charge_signs_accumulate_with_rubs_and_flip_with_material() {
        let mut sim = StaticElectricitySim::new();
        let scene = sim.output().scene;
        assert!(discs(&scene, COLOR_POSITIVE).is_empty());
        assert!(discs(&scene, COLOR_NEGATIVE).is_empty());

        for rubs in 1..=3u32 {
            sim.trigger_action("rub").unwrap();
            let scene = sim.output().scene;
            let positive = discs(&scene, COLOR_POSITIVE);
            let negative = discs(&scene, COLOR_NEGATIVE);
            let count = (sim.charge_units() / 2) as usize;
            assert_eq!(count, (rubs * 2) as usize);
            assert_eq!(positive.len(), count);
            assert_eq!(negative.len(), count);
            for poly in &positive {
                let (_, cz) = center(poly);
                assert!(cz > 8.5, "glass + silk positive signs sit on the rod: {cz}");
                assert!(has_center_label(&scene, poly, SIGN_PLUS));
                for corner in &poly.corners {
                    assert!(corner.is_finite());
                }
            }
            for poly in &negative {
                let (cx, cz) = center(poly);
                assert!(
                    (6.5..8.4).contains(&cz),
                    "glass + silk negative signs sit on the cloth: {cz}"
                );
                assert!(has_center_label(&scene, poly, SIGN_MINUS));
                for corner in &poly.corners {
                    let r = ((corner.x - cx).powi(2) + (corner.z - cz).powi(2)).sqrt();
                    assert!((r - SIGN_RADIUS).abs() < 1e-4, "charge disc radius {r}");
                }
            }
        }

        // Swap materials: charge clears, then the signs flip sides.
        sim.trigger_action("swap_pair").unwrap();
        let scene = sim.output().scene;
        assert!(discs(&scene, COLOR_POSITIVE).is_empty());
        assert!(discs(&scene, COLOR_NEGATIVE).is_empty());
        sim.trigger_action("rub").unwrap();
        let scene = sim.output().scene;
        let positive = discs(&scene, COLOR_POSITIVE);
        let negative = discs(&scene, COLOR_NEGATIVE);
        assert_eq!(positive.len(), 2);
        assert_eq!(negative.len(), 2);
        for poly in &positive {
            let (_, cz) = center(poly);
            assert!(cz < 8.5, "rubber + fur positive signs sit on the fur: {cz}");
        }
        for poly in &negative {
            let (_, cz) = center(poly);
            assert!(cz > 8.5, "rubber + fur negative signs sit on the rod: {cz}");
        }
    }

    #[test]
    fn paper_scraps_fly_to_the_rod_only_when_charged() {
        let mut sim = StaticElectricitySim::new();
        let starts = paper_centers(&sim.output().scene);
        assert_eq!(starts.len(), 6);

        // Testing paper while uncharged leaves the scraps on the table.
        sim.trigger_action("test_paper").unwrap();
        advance(&mut sim, 1.0);
        assert_eq!(sim.paper_lift, 0.0);
        let still = paper_centers(&sim.output().scene);
        for (start, after) in starts.iter().zip(&still) {
            assert!((start.0 - after.0).abs() < 1e-4);
            assert!((start.1 - after.1).abs() < 1e-4);
        }

        // Once charged, the scraps fly to the right end of the rod.
        sim.trigger_action("rub").unwrap();
        advance(&mut sim, 1.0);
        assert_eq!(sim.paper_lift, 1.0);
        let lifted = paper_centers(&sim.output().scene);
        for (index, (x, z)) in lifted.iter().enumerate() {
            assert!(
                (PAPER_STUCK_X_MIN - 1e-3..=PAPER_STUCK_X_MAX + 1e-3).contains(x),
                "lifted scrap {index} x={x}"
            );
            assert!(
                (PAPER_STUCK_Z - 0.4..=PAPER_STUCK_Z + 0.4).contains(z),
                "lifted scrap {index} z={z}"
            );
            assert!(*z > starts[index].1 + 6.0);
        }

        // Moving the rod away drops the scraps back to the table.
        sim.trigger_action("test_paper").unwrap();
        advance(&mut sim, 1.0);
        assert_eq!(sim.paper_lift, 0.0);
        let fallen = paper_centers(&sim.output().scene);
        for (start, after) in starts.iter().zip(&fallen) {
            assert!((start.0 - after.0).abs() < 1e-4);
            assert!((start.1 - after.1).abs() < 1e-4);
        }
    }

    #[test]
    fn all_scene_primitives_are_finite_across_states() {
        for pair in [Pair::GlassSilk, Pair::RubberFur] {
            let mut sim = StaticElectricitySim::new();
            if pair == Pair::RubberFur {
                sim.trigger_action("swap_pair").unwrap();
            }
            for _ in 0..=3 {
                for testing in [false, true] {
                    if sim.test_paper != testing {
                        sim.trigger_action("test_paper").unwrap();
                    }
                    let out = sim.output();
                    assert_scene_finite(&out.scene);
                    let inset = out.inset.expect("inset present");
                    assert_scene_finite(&inset.scene);
                    for _ in 0..6 {
                        sim.step(0.05);
                        let out = sim.output();
                        assert_scene_finite(&out.scene);
                        let inset = out.inset.expect("inset present");
                        assert_scene_finite(&inset.scene);
                    }
                }
                sim.trigger_action("rub").unwrap();
            }
        }
    }

    #[test]
    fn rod_cloth_and_paper_scraps_cast_table_shadows() {
        let mut sim = StaticElectricitySim::new();
        let scene = sim.output().scene;
        // One rod shadow + one cloth shadow + six paper scraps.
        assert_eq!(scene.shadows.len(), 1 + 1 + sim.paper_rest.len());
        assert!(
            scene
                .shadows
                .iter()
                .any(|shadow| (shadow.center.x - ROD_CX).abs() < 1e-4
                    && (shadow.center.z - ROD_CZ).abs() < 1e-4)
        );
        assert!(scene.shadows.iter().all(|shadow| shadow.center.z >= 0.0));
        assert!(scene.shadows.iter().all(|shadow| shadow.alpha == 90));

        // Charging and testing the paper lifts the scraps: their shadows stay
        // on the ground plane (z = 0) and rise with the scraps.
        let max_paper_shadow_z = |scene: &Scene3D| {
            scene
                .shadows
                .iter()
                .filter(|shadow| shadow.radius_x < 1.0 && shadow.radius_y < 0.5)
                .map(|shadow| shadow.center.z)
                .fold(0.0_f32, f32::max)
        };
        let max_paper_shadow_z_before = max_paper_shadow_z(&scene);
        sim.trigger_action("rub").unwrap();
        advance(&mut sim, 1.0);
        sim.trigger_action("test_paper").unwrap();
        advance(&mut sim, 1.0);
        let lifted = sim.output().scene;
        let max_paper_shadow_z_after = max_paper_shadow_z(&lifted);
        assert!(
            max_paper_shadow_z_after > max_paper_shadow_z_before + 1.0,
            "paper shadows follow the lifted scraps: {max_paper_shadow_z_before} -> {max_paper_shadow_z_after}"
        );
        // Shadow geometry stays on the ground plane because the renderer
        // projects every ellipse onto z = 0 using center.z only as height.
        assert!(
            lifted
                .shadows
                .iter()
                .all(|shadow| shadow.center.is_finite())
        );
    }
}
