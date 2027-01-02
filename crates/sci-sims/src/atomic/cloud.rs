//! Electron-cloud sampling and drawing for the quantum hydrogen model.
//!
//! The cloud is a deterministic Monte Carlo sample of the hydrogen
//! probability density |ψ|² for the 1s, 2s and 2p orbitals:
//!
//! - 1s: radial PDF ∝ x² e^{-2x}, isotropic (x = r / a0).
//! - 2s: radial PDF ∝ x² (2 − x)² e^{-x}, isotropic (radial node at x = 2).
//! - 2p: radial PDF ∝ x⁴ e^{-x}, angular weight ∝ cos²θ around the z axis
//!   (two lobes along z, i.e. vertical on screen).
//!
//! Sampled radii are rescaled per orbital to a similar on-screen size; the
//! points are a visual sample of probability density, not an electron path.

use crate::atomic::Orbital;
use sci_core::{Rgba, Scene3D, SimRng, Sphere, Vec3};

/// Number of glowing points in each sampled electron cloud.
pub(crate) const CLOUD_POINTS: usize = 560;
/// Maximum display radius of a sampled cloud (world units).
pub(crate) const CLOUD_MAX_RADIUS: f32 = 4.7;
/// Radius of one cloud point in world units.
pub(crate) const CLOUD_POINT_RADIUS: f32 = 0.09;
/// Inner (high probability density) cloud colour.
pub(crate) const COLOR_CLOUD_INNER: Rgba = Rgba::rgb(186, 230, 253);
/// Outer (low probability density) cloud colour.
pub(crate) const COLOR_CLOUD_OUTER: Rgba = Rgba::rgb(59, 130, 246);

/// Alpha at the dense inner core.
const INNER_ALPHA: f32 = 170.0;
/// Alpha at the diffuse outer edge.
const OUTER_ALPHA: f32 = 70.0;
/// Maximum rejection-sampling tries per point before falling back to r = 0.
const SAMPLE_ATTEMPTS: usize = 4096;
/// Fixed seed so every instance shows the same cloud shapes.
const CLOUD_SEED: u64 = 2027_0102;

const CUTOFF_1S: f64 = 5.5;
const CUTOFF_2S: f64 = 14.0;
const CUTOFF_2P: f64 = 10.0;
const DISPLAY_RADIUS_1S: f32 = 4.4;
const DISPLAY_RADIUS_2S: f32 = 4.6;
const DISPLAY_RADIUS_2P: f32 = 4.5;

/// Sample one orbital's probability cloud (deterministic for a given orbital).
pub(crate) fn sample_cloud(orbital: Orbital) -> Vec<Vec3> {
    let mut rng = SimRng::from_seed(CLOUD_SEED + orbital.index() as u64);
    let mut points = Vec::with_capacity(CLOUD_POINTS);
    for _ in 0..CLOUD_POINTS {
        points.push(sample_point(&mut rng, orbital));
    }
    points
}

fn sample_point(rng: &mut SimRng, orbital: Orbital) -> Vec3 {
    match orbital {
        Orbital::OneS => {
            let x = sample_radial(rng, CUTOFF_1S, 0.1354, |x| x * x * (-2.0 * x).exp());
            let scale = DISPLAY_RADIUS_1S / CUTOFF_1S as f32;
            rng.unit_vec3() * (x as f32 * scale)
        }
        Orbital::TwoS => {
            let x = sample_radial(rng, CUTOFF_2S, 1.53, |x| {
                x * x * (2.0 - x) * (2.0 - x) * (-x).exp()
            });
            let scale = DISPLAY_RADIUS_2S / CUTOFF_2S as f32;
            rng.unit_vec3() * (x as f32 * scale)
        }
        Orbital::TwoP => {
            let x = sample_radial(rng, CUTOFF_2P, 4.7, |x| x.powi(4) * (-x).exp());
            let cos_theta = (2.0 * rng.unit() - 1.0).cbrt() as f32;
            let phi = (rng.unit() * std::f64::consts::TAU) as f32;
            let sin_theta = (1.0 - cos_theta * cos_theta).max(0.0).sqrt();
            let direction = Vec3::new(sin_theta * phi.cos(), sin_theta * phi.sin(), cos_theta);
            let scale = DISPLAY_RADIUS_2P / CUTOFF_2P as f32;
            direction * (x as f32 * scale)
        }
    }
}

/// Rejection sampling of a radial PDF on `[0, cutoff]` bounded by `max`.
fn sample_radial(rng: &mut SimRng, cutoff: f64, max: f64, pdf: impl Fn(f64) -> f64) -> f64 {
    for _ in 0..SAMPLE_ATTEMPTS {
        let x = rng.range(0.0, cutoff);
        if rng.unit() * max <= pdf(x) {
            return x;
        }
    }
    0.0
}

/// Blend the inner and outer cloud colours by normalized radius `t` (0..=1),
/// including the fading alpha (170 → 70).
pub(crate) fn cloud_color(t: f32) -> Rgba {
    let t = if t.is_finite() {
        t.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let mix = |a: u8, b: u8| -> u8 {
        let a = f32::from(a);
        let b = f32::from(b);
        (a + (b - a) * t).round().clamp(0.0, 255.0) as u8
    };
    let alpha = (INNER_ALPHA + (OUTER_ALPHA - INNER_ALPHA) * t)
        .round()
        .clamp(0.0, 255.0) as u8;
    Rgba::with_alpha(
        mix(COLOR_CLOUD_INNER.r, COLOR_CLOUD_OUTER.r),
        mix(COLOR_CLOUD_INNER.g, COLOR_CLOUD_OUTER.g),
        mix(COLOR_CLOUD_INNER.b, COLOR_CLOUD_OUTER.b),
        alpha,
    )
}

/// Draw one electron cloud centred at `center`, scaled by `scale` (points and
/// point radii both scale). Non-finite points and scales are skipped/fixed.
pub(crate) fn push_cloud(scene: &mut Scene3D, center: Vec3, points: &[Vec3], scale: f32) {
    let scale = if scale.is_finite() && scale > 0.0 {
        scale
    } else {
        1.0
    };
    let center = if center.is_finite() {
        center
    } else {
        Vec3::ZERO
    };
    for &point in points {
        if !point.is_finite() {
            continue;
        }
        let normalized = (point.length() / CLOUD_MAX_RADIUS).clamp(0.0, 1.0);
        scene.spheres.push(Sphere {
            center: center + point * scale,
            radius: CLOUD_POINT_RADIUS * scale,
            color: cloud_color(normalized),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn max_radius(points: &[Vec3]) -> f32 {
        points.iter().map(|p| p.length()).fold(0.0_f32, f32::max)
    }

    #[test]
    fn every_orbital_has_560_finite_points_within_bounds() {
        for orbital in [Orbital::OneS, Orbital::TwoS, Orbital::TwoP] {
            let points = sample_cloud(orbital);
            assert_eq!(points.len(), CLOUD_POINTS);
            assert!(
                points.iter().all(|p| p.is_finite()),
                "{orbital:?} has non-finite point"
            );
            let max = max_radius(&points);
            assert!(
                max > 1.0,
                "{orbital:?} cloud collapsed to origin: max {max}"
            );
            assert!(
                max <= CLOUD_MAX_RADIUS + 1e-3,
                "{orbital:?} max radius {max} exceeds {CLOUD_MAX_RADIUS}"
            );
            assert!(
                points.iter().all(|p| p.length() > 0.0),
                "{orbital:?} zero point"
            );
        }
    }

    #[test]
    fn sampling_is_deterministic_per_orbital() {
        for orbital in [Orbital::OneS, Orbital::TwoS, Orbital::TwoP] {
            assert_eq!(sample_cloud(orbital), sample_cloud(orbital));
        }
        assert_ne!(sample_cloud(Orbital::OneS), sample_cloud(Orbital::TwoS));
    }

    #[test]
    fn one_s_cloud_is_isotropic_and_centrally_dense() {
        let points = sample_cloud(Orbital::OneS);
        let centroid =
            points.iter().fold(Vec3::ZERO, |acc, p| acc + *p) * (1.0 / points.len() as f32);
        assert!(
            centroid.length() < 0.35,
            "1s centroid off-centre: {centroid:?}"
        );
        // Mostly concentrated in the inner half, with a sparse outer halo.
        let inner = points.iter().filter(|p| p.length() < 1.6).count();
        let outer = points.iter().filter(|p| p.length() > 3.2).count();
        assert!(inner > 300, "1s inner points {inner}");
        assert!(outer > 5 && outer < 100, "1s outer halo {outer}");
        // Spherical symmetry: all three axes have points on both sides.
        for axis in 0..3 {
            let comp = |p: &Vec3| match axis {
                0 => p.x,
                1 => p.y,
                _ => p.z,
            };
            assert!(points.iter().any(|p| comp(p) > 1.0));
            assert!(points.iter().any(|p| comp(p) < -1.0));
        }
    }

    #[test]
    fn two_s_cloud_has_inner_core_node_gap_and_outer_shell() {
        let points = sample_cloud(Orbital::TwoS);
        // Display node sits at x = 2 → r = 2 * 4.6 / 14 ≈ 0.657.
        let inner_core = points.iter().filter(|p| p.length() < 0.55).count();
        let outer_shell = points.iter().filter(|p| p.length() > 1.4).count();
        // Near the node (0.55..0.75) almost no points should appear.
        let gap = points
            .iter()
            .filter(|p| (0.55..0.75).contains(&p.length()))
            .count();
        assert!(inner_core > 10, "2s inner core points {inner_core}");
        assert!(outer_shell > 350, "2s outer shell points {outer_shell}");
        assert!(
            outer_shell > inner_core * 3,
            "2s outer {outer_shell} vs inner {inner_core}"
        );
        assert!(gap < 3, "2s node gap should be empty, got {gap}");
        let centroid =
            points.iter().fold(Vec3::ZERO, |acc, p| acc + *p) * (1.0 / points.len() as f32);
        assert!(
            centroid.length() < 0.35,
            "2s centroid off-centre: {centroid:?}"
        );
    }

    #[test]
    fn two_p_cloud_forms_two_lobes_along_z() {
        let points = sample_cloud(Orbital::TwoP);
        let upper = points.iter().filter(|p| p.z > 1.0).count();
        let lower = points.iter().filter(|p| p.z < -1.0).count();
        assert!(upper > 100, "2p upper lobe {upper}");
        assert!(lower > 100, "2p lower lobe {lower}");
        assert!(
            (upper as i32 - lower as i32).abs() < 60,
            "2p lobes should be balanced: {upper} vs {lower}"
        );
        // Near the equatorial plane (|cosθ| < 0.35) cos² weighting is small.
        let equatorial = points
            .iter()
            .filter(|p| p.length() > 0.5 && p.z.abs() / p.length() < 0.35)
            .count();
        assert!(
            equatorial < 35,
            "2p should avoid the equatorial plane, got {equatorial}"
        );
        // Dumbbell extent along z, not along x/y.
        let max_z = points.iter().map(|p| p.z.abs()).fold(0.0_f32, f32::max);
        let max_x = points.iter().map(|p| p.x.abs()).fold(0.0_f32, f32::max);
        assert!(max_z > 2.8, "2p lobe reach along z: {max_z}");
        assert!(
            max_z > max_x,
            "2p lobes must extend along z: z {max_z} x {max_x}"
        );
    }

    #[test]
    fn cloud_color_fades_from_bright_core_to_blue_edge() {
        let inner = cloud_color(0.0);
        let outer = cloud_color(1.0);
        assert_eq!(inner, Rgba::with_alpha(186, 230, 253, 170));
        assert_eq!(outer, Rgba::with_alpha(59, 130, 246, 70));
        let mid = cloud_color(0.5);
        assert!(mid.a < inner.a && mid.a > outer.a);
        assert_eq!(cloud_color(f32::NAN), inner);
        assert_eq!(cloud_color(-1.0), inner);
        assert_eq!(cloud_color(2.0), outer);
    }

    #[test]
    fn push_cloud_scales_and_skips_non_finite_points() {
        let mut scene = Scene3D::default();
        let points = [
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(f32::NAN, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 10.0),
        ];
        push_cloud(&mut scene, Vec3::new(6.5, 0.0, 0.0), &points, 1.35);
        assert_eq!(scene.spheres.len(), 2);
        let first = scene.spheres[0];
        assert!((first.center.x - (6.5 + 1.35)).abs() < 1e-5);
        assert!((first.radius - CLOUD_POINT_RADIUS * 1.35).abs() < 1e-5);
        let far = scene.spheres[1];
        assert!(
            far.color.a <= 80,
            "far point should be faint, alpha {}",
            far.color.a
        );
        // Bad scale falls back to 1.0; bad centre falls back to the origin.
        let mut fallback = Scene3D::default();
        push_cloud(
            &mut fallback,
            Vec3::new(f32::NAN, 0.0, 0.0),
            &[Vec3::new(1.0, 0.0, 0.0)],
            f32::NAN,
        );
        assert_eq!(fallback.spheres.len(), 1);
        assert_eq!(fallback.spheres[0].center, Vec3::new(1.0, 0.0, 0.0));
        assert!((fallback.spheres[0].radius - CLOUD_POINT_RADIUS).abs() < 1e-6);
    }
}
