//! Electron probability regions of the water molecule and their colors.
//!
//! Each of the 10 electrons samples one of seven deterministic point clouds:
//! - two H clouds (white electron along each O–H bond, nearer the H end),
//! - two O–H bond clouds (red electron sharing each bond, nearer O),
//! - one compact O inner-shell cloud (the two yellow 1s² electrons),
//! - two lone-pair lobes (blue + green on lobe 1, gray + purple on lobe 2).
//!
//! The clouds are a visual probability-region sample, not electron paths.

use sci_core::{Rgba, SimRng, Vec3};

/// Number of sampled points in each probability region.
pub(crate) const REGION_POINTS: usize = 200;
/// Fixed seed for the region shapes (deterministic across instances).
const REGION_SEED: u64 = 2027_0201;

/// O–H bond length in world units.
pub(crate) const BOND_LENGTH: f32 = 3.4;
/// H–O–H bond angle (degrees), pinned to the real water molecule.
pub(crate) const HOH_ANGLE_DEG: f32 = 104.5;
/// Distance of each lone-pair lobe centre from the oxygen nucleus.
pub(crate) const LONE_PAIR_ORBIT: f32 = 2.7;
/// Maximum display radius of the compact O inner-shell cloud.
pub(crate) const INNER_CLOUD_RADIUS: f32 = 1.15;

/// Hydrogen dynamic electron: white (user-pinned).
pub(crate) const COLOR_ELECTRON_H: Rgba = Rgba::rgb(255, 255, 255);
/// Oxygen inner-shell (non-free) electron #1: yellow (user-pinned).
pub(crate) const COLOR_ELECTRON_INNER: Rgba = Rgba::rgb(250, 204, 21);
/// Oxygen inner-shell (non-free) electron #2: cyan, to tell the two inner
/// electrons apart (2027-01-02 user request).
pub(crate) const COLOR_ELECTRON_INNER_CYAN: Rgba = Rgba::rgb(34, 211, 238);
/// Oxygen bonding electrons: red (user-pinned).
pub(crate) const COLOR_ELECTRON_BOND: Rgba = Rgba::rgb(239, 68, 68);
/// Lone-pair electron 1: blue (user-pinned).
pub(crate) const COLOR_ELECTRON_BLUE: Rgba = Rgba::rgb(59, 130, 246);
/// Lone-pair electron 2: green (user-pinned).
pub(crate) const COLOR_ELECTRON_GREEN: Rgba = Rgba::rgb(34, 197, 94);
/// Lone-pair electron 3: gray (user-pinned).
pub(crate) const COLOR_ELECTRON_GRAY: Rgba = Rgba::rgb(156, 163, 175);
/// Lone-pair electron 4: purple (user-pinned).
pub(crate) const COLOR_ELECTRON_PURPLE: Rgba = Rgba::rgb(168, 85, 247);

/// Region-cloud index each of the 10 electrons samples.
/// Order: H1 white, H2 white, O–H1 bond red, O–H2 bond red,
/// inner yellow, inner cyan, lone-pair blue, green, gray, purple.
pub(crate) const ELECTRON_CLOUD: [usize; 10] = [0, 1, 2, 3, 4, 4, 5, 5, 6, 6];

/// Colors of the 10 electrons, in the same order as [`ELECTRON_CLOUD`].
pub(crate) fn electron_colors() -> [Rgba; 10] {
    [
        COLOR_ELECTRON_H,
        COLOR_ELECTRON_H,
        COLOR_ELECTRON_BOND,
        COLOR_ELECTRON_BOND,
        COLOR_ELECTRON_INNER,
        COLOR_ELECTRON_INNER_CYAN,
        COLOR_ELECTRON_BLUE,
        COLOR_ELECTRON_GREEN,
        COLOR_ELECTRON_GRAY,
        COLOR_ELECTRON_PURPLE,
    ]
}

/// The two hydrogen positions around the oxygen at the origin.
pub(crate) fn h_positions() -> [Vec3; 2] {
    let half = (HOH_ANGLE_DEG * 0.5).to_radians();
    let x = BOND_LENGTH * half.sin();
    let z = BOND_LENGTH * half.cos();
    [Vec3::new(x, 0.0, z), Vec3::new(-x, 0.0, z)]
}

/// Unit directions of the two lone-pair lobes (tetrahedral, opposite the H's,
/// one tilted towards +y and the other towards -y).
pub(crate) fn lone_pair_directions() -> [Vec3; 2] {
    let half = (HOH_ANGLE_DEG * 0.5).to_radians();
    let b = half.cos();
    let d = (1.0 / (3.0 * b)).clamp(0.0, 1.0);
    let c = (1.0 - d * d).max(0.0).sqrt();
    [Vec3::new(0.0, c, -d), Vec3::new(0.0, -c, -d)]
}

/// Centers of the two lone-pair lobes.
pub(crate) fn lone_pair_centers() -> [Vec3; 2] {
    let dirs = lone_pair_directions();
    [dirs[0] * LONE_PAIR_ORBIT, dirs[1] * LONE_PAIR_ORBIT]
}

/// Builds the seven deterministic region clouds in the fixed order:
/// H white 1/2, O red 1/2, O inner yellow, lone-pair lobe 1/2.
pub(crate) fn build_region_clouds() -> [Vec<Vec3>; 7] {
    let [h1, h2] = h_positions();
    let h_dirs = [
        (h1 - Vec3::ZERO).normalized_or(Vec3::new(1.0, 0.0, 0.0)),
        (h2 - Vec3::ZERO).normalized_or(Vec3::new(-1.0, 0.0, 0.0)),
    ];
    let lp_dirs = lone_pair_directions();
    let lp_centers = lone_pair_centers();
    [
        ellipsoid_cloud(
            REGION_SEED,
            h_dirs[0] * (BOND_LENGTH * 0.68),
            h_dirs[0],
            0.92,
            0.55,
        ),
        ellipsoid_cloud(
            REGION_SEED + 1,
            h_dirs[1] * (BOND_LENGTH * 0.68),
            h_dirs[1],
            0.92,
            0.55,
        ),
        ellipsoid_cloud(
            REGION_SEED + 2,
            h_dirs[0] * (BOND_LENGTH * 0.45),
            h_dirs[0],
            0.82,
            0.50,
        ),
        ellipsoid_cloud(
            REGION_SEED + 3,
            h_dirs[1] * (BOND_LENGTH * 0.45),
            h_dirs[1],
            0.82,
            0.50,
        ),
        inner_shell_cloud(REGION_SEED + 4),
        ellipsoid_cloud(REGION_SEED + 5, lp_centers[0], lp_dirs[0], 1.15, 0.65),
        ellipsoid_cloud(REGION_SEED + 6, lp_centers[1], lp_dirs[1], 1.15, 0.65),
    ]
}

/// Uniform-volume sample inside an ellipsoid elongated along `axis`.
fn ellipsoid_cloud(
    seed: u64,
    center: Vec3,
    axis: Vec3,
    half_along: f32,
    half_perp: f32,
) -> Vec<Vec3> {
    let axis = axis.normalized_or(Vec3::new(0.0, 0.0, 1.0));
    let helper = if axis.z.abs() < 0.9 {
        Vec3::new(0.0, 0.0, 1.0)
    } else {
        Vec3::new(1.0, 0.0, 0.0)
    };
    let u = helper.cross(axis).normalized_or(Vec3::new(1.0, 0.0, 0.0));
    let v = axis.cross(u).normalized_or(Vec3::new(0.0, 1.0, 0.0));
    let mut rng = SimRng::from_seed(seed);
    let mut points = Vec::with_capacity(REGION_POINTS);
    for _ in 0..REGION_POINTS {
        let dir = rng.unit_vec3();
        let radius = rng.unit().cbrt() as f32;
        let along = dir.dot(axis) * radius * half_along;
        let pu = dir.dot(u) * radius * half_perp;
        let pv = dir.dot(v) * radius * half_perp;
        points.push(center + axis * along + u * pu + v * pv);
    }
    points
}

/// Compact 1s-like spherical cloud around the oxygen nucleus.
fn inner_shell_cloud(seed: u64) -> Vec<Vec3> {
    const CUTOFF: f64 = 5.5;
    const PDF_MAX: f64 = 0.1354;
    let scale = INNER_CLOUD_RADIUS / CUTOFF as f32;
    let mut rng = SimRng::from_seed(seed);
    let mut points = Vec::with_capacity(REGION_POINTS);
    for _ in 0..REGION_POINTS {
        let mut sampled = 0.0_f64;
        for _ in 0..4096 {
            let x = rng.range(0.0, CUTOFF);
            let pdf = x * x * (-2.0_f64 * x).exp();
            if rng.unit() * PDF_MAX <= pdf {
                sampled = x;
                break;
            }
        }
        let dir = rng.unit_vec3();
        points.push(dir * (sampled as f32 * scale));
    }
    points
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn geometry_pins_bond_length_and_104_5_degree_angle() {
        let [h1, h2] = h_positions();
        assert!((h1.length() - BOND_LENGTH).abs() < 1e-4);
        assert!((h2.length() - BOND_LENGTH).abs() < 1e-4);
        let cos_angle = h1
            .normalized_or(Vec3::ZERO)
            .dot(h2.normalized_or(Vec3::ZERO));
        let angle = cos_angle.clamp(-1.0, 1.0).acos().to_degrees();
        assert!((angle - HOH_ANGLE_DEG).abs() < 1e-3, "H–O–H angle {angle}");
        assert!(h1.x > 0.0 && h2.x < 0.0);
        assert!(h1.z > 0.0 && h2.z > 0.0);
    }

    #[test]
    fn lone_pairs_point_below_oxygen_and_out_of_plane() {
        let dirs = lone_pair_directions();
        assert!((dirs[0].length() - 1.0).abs() < 1e-4);
        assert!((dirs[1].length() - 1.0).abs() < 1e-4);
        assert!(dirs[0].z < 0.0 && dirs[1].z < 0.0);
        assert!(dirs[0].y > 0.0 && dirs[1].y < 0.0);
        let centers = lone_pair_centers();
        assert!((centers[0].length() - LONE_PAIR_ORBIT).abs() < 1e-4);
        assert!((centers[1].length() - LONE_PAIR_ORBIT).abs() < 1e-4);
        // Tetrahedral: about 109.5° from each O–H bond direction.
        let [h1, _] = h_positions();
        let h_dir = h1.normalized_or(Vec3::ZERO);
        let angle = dirs[0].dot(h_dir).clamp(-1.0, 1.0).acos().to_degrees();
        assert!((angle - 109.47).abs() < 0.1, "lone-pair angle {angle}");
    }

    #[test]
    fn electron_colors_match_the_pinned_palette() {
        let colors = electron_colors();
        assert_eq!(
            colors,
            [
                COLOR_ELECTRON_H,
                COLOR_ELECTRON_H,
                COLOR_ELECTRON_BOND,
                COLOR_ELECTRON_BOND,
                COLOR_ELECTRON_INNER,
                COLOR_ELECTRON_INNER_CYAN,
                COLOR_ELECTRON_BLUE,
                COLOR_ELECTRON_GREEN,
                COLOR_ELECTRON_GRAY,
                COLOR_ELECTRON_PURPLE,
            ]
        );
        assert_eq!(COLOR_ELECTRON_H, Rgba::rgb(255, 255, 255));
        assert_eq!(COLOR_ELECTRON_INNER, Rgba::rgb(250, 204, 21));
        assert_eq!(COLOR_ELECTRON_INNER_CYAN, Rgba::rgb(34, 211, 238));
        assert_ne!(COLOR_ELECTRON_INNER, COLOR_ELECTRON_INNER_CYAN);
        assert_eq!(COLOR_ELECTRON_BOND, Rgba::rgb(239, 68, 68));
        assert_eq!(COLOR_ELECTRON_BLUE, Rgba::rgb(59, 130, 246));
        assert_eq!(COLOR_ELECTRON_GREEN, Rgba::rgb(34, 197, 94));
        assert_eq!(COLOR_ELECTRON_GRAY, Rgba::rgb(156, 163, 175));
        assert_eq!(COLOR_ELECTRON_PURPLE, Rgba::rgb(168, 85, 247));
        assert_eq!(ELECTRON_CLOUD, [0, 1, 2, 3, 4, 4, 5, 5, 6, 6]);
        assert_eq!(colors.len(), 10);
    }

    #[test]
    fn seven_region_clouds_are_deterministic_finite_and_in_bounds() {
        let clouds = build_region_clouds();
        assert_eq!(clouds.len(), 7);
        for (index, points) in clouds.iter().enumerate() {
            assert_eq!(points.len(), REGION_POINTS, "cloud {index}");
            assert!(points.iter().all(|p| p.is_finite()), "cloud {index}");
        }
        // Same build → identical clouds.
        let again = build_region_clouds();
        assert_eq!(clouds, again);

        let [h1, h2] = h_positions();
        let h_dirs = [h1.normalized_or(Vec3::ZERO), h2.normalized_or(Vec3::ZERO)];
        // Inner shell: compact sphere around the oxygen at the origin.
        for p in &clouds[4] {
            assert!(
                p.length() <= INNER_CLOUD_RADIUS + 1e-3,
                "inner cloud point out of bounds: {p:?}"
            );
        }
        let inner_mean = clouds[4].iter().map(|p| p.length()).sum::<f32>() / REGION_POINTS as f32;
        assert!(
            inner_mean > 0.3 && inner_mean < 0.95,
            "inner mean {inner_mean}"
        );

        // The two H white clouds hug their own O–H bond and sit nearer H than
        // the red bonding cloud on the same bond.
        for bond in 0..2 {
            let dir = h_dirs[bond];
            let white = &clouds[bond];
            let red = &clouds[2 + bond];
            let white_along: Vec<f32> = white.iter().map(|p| p.dot(dir)).collect();
            let red_along: Vec<f32> = red.iter().map(|p| p.dot(dir)).collect();
            let white_mean = white_along.iter().sum::<f32>() / REGION_POINTS as f32;
            let red_mean = red_along.iter().sum::<f32>() / REGION_POINTS as f32;
            assert!(
                (white_mean - BOND_LENGTH * 0.68).abs() < 0.05,
                "white bond {bond} mean {white_mean}"
            );
            assert!(
                (red_mean - BOND_LENGTH * 0.45).abs() < 0.05,
                "red bond {bond} mean {red_mean}"
            );
            assert!(white_mean > red_mean);
            // Both stay close to their bond axis (y = 0).
            assert!(white.iter().all(|p| p.y.abs() <= 0.56));
            assert!(red.iter().all(|p| p.y.abs() <= 0.51));
        }

        // Lone-pair lobes: blue/green cloud sits below O towards +y; gray/purple
        // cloud sits below O towards -y.
        let centers = lone_pair_centers();
        let dirs = lone_pair_directions();
        for (cloud, center, dir) in [(5, centers[0], dirs[0]), (6, centers[1], dirs[1])] {
            let mean =
                clouds[cloud].iter().fold(Vec3::ZERO, |a, p| a + *p) * (1.0 / REGION_POINTS as f32);
            let expected = center;
            assert!(
                (mean - expected).length() < 0.15,
                "lobe {cloud} mean {mean:?}"
            );
            for p in &clouds[cloud] {
                let local = *p - center;
                let along = local.dot(dir);
                let perp = (local - dir * along).length();
                assert!(along.abs() <= 1.16, "lobe along out of bounds {along}");
                assert!(perp <= 0.66, "lobe perp out of bounds {perp}");
            }
        }
        let lobe1_z = clouds[5].iter().map(|p| p.z).sum::<f32>() / REGION_POINTS as f32;
        let lobe2_z = clouds[6].iter().map(|p| p.z).sum::<f32>() / REGION_POINTS as f32;
        assert!(lobe1_z < -0.5 && lobe2_z < -0.5);
    }
}
