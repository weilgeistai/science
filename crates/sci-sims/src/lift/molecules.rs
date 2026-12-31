//! Compact ball-and-stick molecule drawings for the small bottle inside the
//! CO₂ balloon-lift basket.
//!
//! The shared `reaction::molecules` helpers keep the atom positions fixed
//! (only atom radii and bond widths scale), which is fine in the big balloon
//! bottle but far too large for the tiny bottle in the lift basket. These
//! copies scale the whole molecule — atom positions, atom radii and bonds —
//! so a citric-acid molecule fits inside the small bottle while keeping the
//! same CPK colours and structure.

use sci_core::{Line, Rgba, Scene3D, Sphere, Vec3};

use crate::reaction::molecules::{
    BOND_WIDTH, COLOR_BOND, COLOR_CARBON, COLOR_HYDROGEN, COLOR_OXYGEN, COLOR_SODIUM,
    DOUBLE_BOND_GAP, RADIUS_C, RADIUS_H, RADIUS_NA, RADIUS_O,
};

type Local = (f32, f32);

/// Scale factor for atom/bond sizes relative to the position scale (atoms
/// stay legible even when the molecule itself is shrunk to fit the bottle).
const RADIUS_GAIN: f32 = 2.0;

fn world(anchor: Vec3, local: Local, scale: f32) -> Vec3 {
    Vec3::new(
        anchor.x + local.0 * scale,
        anchor.y,
        anchor.z + local.1 * scale,
    )
}

fn push_atom(
    scene: &mut Scene3D,
    anchor: Vec3,
    local: Local,
    radius: f32,
    color: Rgba,
    scale: f32,
) {
    scene.spheres.push(Sphere {
        center: world(anchor, local, scale),
        radius: radius * scale * RADIUS_GAIN,
        color,
    });
}

fn push_bond(scene: &mut Scene3D, anchor: Vec3, from: Local, to: Local, scale: f32, dashed: bool) {
    scene.lines.push(Line {
        from: world(anchor, from, scale),
        to: world(anchor, to, scale),
        color: COLOR_BOND,
        width: BOND_WIDTH * scale * RADIUS_GAIN,
        dashed,
    });
}

fn push_double_bond(scene: &mut Scene3D, anchor: Vec3, from: Local, to: Local, scale: f32) {
    let a = world(anchor, from, scale);
    let b = world(anchor, to, scale);
    let axis = (b - a).normalized_or(Vec3::new(1.0, 0.0, 0.0));
    let perpendicular = Vec3::new(-axis.z, 0.0, axis.x);
    for sign in [-1.0_f32, 1.0] {
        let offset = perpendicular * (DOUBLE_BOND_GAP * scale * RADIUS_GAIN * sign);
        scene.lines.push(Line {
            from: a + offset,
            to: b + offset,
            color: COLOR_BOND,
            width: BOND_WIDTH * scale * RADIUS_GAIN,
            dashed: false,
        });
    }
}

/// Baking soda (NaHCO₃), scaled to fit the small bottle.
pub(crate) fn push_bicarbonate(scene: &mut Scene3D, anchor: Vec3, scale: f32) {
    const C: Local = (0.0, 0.0);
    const O_TOP: Local = (0.0, 0.42);
    const O_LEFT: Local = (-0.42, -0.24);
    const H_LEFT: Local = (-0.75, 0.01);
    const O_RIGHT: Local = (0.42, -0.24);
    const NA: Local = (0.86, -0.20);

    push_atom(scene, anchor, C, RADIUS_C, COLOR_CARBON, scale);
    push_atom(scene, anchor, O_TOP, RADIUS_O, COLOR_OXYGEN, scale);
    push_atom(scene, anchor, O_LEFT, RADIUS_O, COLOR_OXYGEN, scale);
    push_atom(scene, anchor, H_LEFT, RADIUS_H, COLOR_HYDROGEN, scale);
    push_atom(scene, anchor, O_RIGHT, RADIUS_O, COLOR_OXYGEN, scale);
    push_atom(scene, anchor, NA, RADIUS_NA, COLOR_SODIUM, scale);

    push_double_bond(scene, anchor, C, O_TOP, scale);
    push_bond(scene, anchor, C, O_LEFT, scale, false);
    push_bond(scene, anchor, O_LEFT, H_LEFT, scale, false);
    push_bond(scene, anchor, C, O_RIGHT, scale, false);
    push_bond(scene, anchor, O_RIGHT, NA, scale, true);
}

/// Citric acid (C₆H₈O₇), with `protons_left` acidic hydrogens still attached.
pub(crate) fn push_citric(scene: &mut Scene3D, anchor: Vec3, protons_left: u8, scale: f32) {
    const C1: Local = (-1.01, -0.12);
    const C2: Local = (-0.59, 0.07);
    const C3: Local = (0.00, -0.16);
    const C4: Local = (0.59, 0.07);
    const C5: Local = (1.01, -0.12);
    const C6: Local = (0.00, -0.63);
    const O1A: Local = (-1.20, 0.21);
    const O1B: Local = (-1.29, -0.45);
    const H1B: Local = (-1.70, -0.36);
    const O5A: Local = (1.20, 0.21);
    const O5B: Local = (1.29, -0.45);
    const H5B: Local = (1.70, -0.36);
    const O3: Local = (0.00, 0.26);
    const H3: Local = (0.00, 0.68);
    const O6A: Local = (-0.35, -0.87);
    const O6B: Local = (0.35, -0.87);
    const H6B: Local = (0.35, -1.29);
    const H2A: Local = (-0.54, 0.49);
    const H2B: Local = (-0.56, -0.35);
    const H4A: Local = (0.54, 0.49);
    const H4B: Local = (0.56, -0.35);

    let threshold = 3usize.saturating_sub(protons_left.min(3) as usize);
    let acidic_visible = |slot: usize| slot >= threshold;

    for local in [C1, C2, C3, C4, C5, C6] {
        push_atom(scene, anchor, local, RADIUS_C, COLOR_CARBON, scale);
    }
    for local in [O1A, O1B, O5A, O5B, O3, O6A, O6B] {
        push_atom(scene, anchor, local, RADIUS_O, COLOR_OXYGEN, scale);
    }
    for local in [H3, H2A, H2B, H4A, H4B] {
        push_atom(scene, anchor, local, RADIUS_H, COLOR_HYDROGEN, scale);
    }
    if acidic_visible(0) {
        push_atom(scene, anchor, H1B, RADIUS_H, COLOR_HYDROGEN, scale);
    }
    if acidic_visible(1) {
        push_atom(scene, anchor, H5B, RADIUS_H, COLOR_HYDROGEN, scale);
    }
    if acidic_visible(2) {
        push_atom(scene, anchor, H6B, RADIUS_H, COLOR_HYDROGEN, scale);
    }

    push_bond(scene, anchor, C1, C2, scale, false);
    push_bond(scene, anchor, C2, C3, scale, false);
    push_bond(scene, anchor, C3, C4, scale, false);
    push_bond(scene, anchor, C4, C5, scale, false);
    push_bond(scene, anchor, C3, C6, scale, false);
    push_double_bond(scene, anchor, C1, O1A, scale);
    push_bond(scene, anchor, C1, O1B, scale, false);
    push_double_bond(scene, anchor, C5, O5A, scale);
    push_bond(scene, anchor, C5, O5B, scale, false);
    push_bond(scene, anchor, C3, O3, scale, false);
    push_bond(scene, anchor, O3, H3, scale, false);
    push_double_bond(scene, anchor, C6, O6A, scale);
    push_bond(scene, anchor, C6, O6B, scale, false);
    push_bond(scene, anchor, C2, H2A, scale, false);
    push_bond(scene, anchor, C2, H2B, scale, false);
    push_bond(scene, anchor, C4, H4A, scale, false);
    push_bond(scene, anchor, C4, H4B, scale, false);
    if acidic_visible(0) {
        push_bond(scene, anchor, O1B, H1B, scale, false);
    }
    if acidic_visible(1) {
        push_bond(scene, anchor, O5B, H5B, scale, false);
    }
    if acidic_visible(2) {
        push_bond(scene, anchor, O6B, H6B, scale, false);
    }
}

/// Linear CO₂ (O=C=O) for the molecules travelling up the pipe.
pub(crate) fn push_co2(scene: &mut Scene3D, anchor: Vec3, scale: f32) {
    const O_LEFT: Local = (-0.42, 0.0);
    const C: Local = (0.0, 0.0);
    const O_RIGHT: Local = (0.42, 0.0);
    push_atom(scene, anchor, O_LEFT, RADIUS_O, COLOR_OXYGEN, scale);
    push_atom(scene, anchor, C, RADIUS_C, COLOR_CARBON, scale);
    push_atom(scene, anchor, O_RIGHT, RADIUS_O, COLOR_OXYGEN, scale);
    push_double_bond(scene, anchor, C, O_LEFT, scale);
    push_double_bond(scene, anchor, C, O_RIGHT, scale);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scaled_molecules_keep_cpk_atoms_and_bonds() {
        let mut scene = Scene3D::default();
        let anchor = Vec3::new(0.0, 0.0, 1.0);
        push_bicarbonate(&mut scene, anchor, 0.28);
        assert_eq!(scene.spheres.len(), 6);
        assert_eq!(
            scene
                .spheres
                .iter()
                .filter(|s| s.color == COLOR_OXYGEN)
                .count(),
            3
        );
        assert_eq!(
            scene
                .spheres
                .iter()
                .filter(|s| s.color == COLOR_SODIUM)
                .count(),
            1
        );
        assert!(scene.lines.iter().any(|l| l.dashed), "ionic Na bond dashed");

        let mut acid = Scene3D::default();
        push_citric(&mut acid, anchor, 3, 0.28);
        let full_h = acid
            .spheres
            .iter()
            .filter(|s| s.color == COLOR_HYDROGEN)
            .count();
        let mut acid2 = Scene3D::default();
        push_citric(&mut acid2, anchor, 1, 0.28);
        let less_h = acid2
            .spheres
            .iter()
            .filter(|s| s.color == COLOR_HYDROGEN)
            .count();
        assert_eq!(full_h - less_h, 2, "two acidic H handed over");
        // All atoms fit within the small bottle width around the anchor.
        for sphere in &acid.spheres {
            assert!(sphere.center.x.abs() <= 1.7 * 0.28 + 1e-3);
        }

        let mut co2 = Scene3D::default();
        push_co2(&mut co2, anchor, 0.28);
        assert_eq!(co2.spheres.len(), 3);
        assert_eq!(
            co2.spheres
                .iter()
                .filter(|s| s.color == COLOR_OXYGEN)
                .count(),
            2
        );
    }
}
