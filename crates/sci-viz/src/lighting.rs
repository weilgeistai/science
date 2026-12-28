//! Pure lighting math for the visualization layer.
//!
//! Everything here is a pure function of its inputs, so it can be unit tested
//! without a canvas: Newell face normals, two-sided Lambert diffuse, a
//! Blinn-Phong highlight and a view dependent rim term. Every brightening step
//! preserves the hue of the base color so teaching palettes (CPK element
//! colors) stay readable.

// egui 0.38 re-exports ecolor's `Hsva` under `egui::ecolor` (there is no
// `egui::Hsva` at the crate root).
use egui::ecolor::Hsva;
use sci_core::{Rgba, Vec3};

/// Saturation below which the hue of a color is considered ill-defined.
const LOW_SAT: f32 = 0.2;
/// Upper bound for the saturation growth relative to the base color.
const MAX_SAT_GAIN: f32 = 1.15;
/// Length below which a face normal counts as degenerate.
const MIN_NORMAL_LEN: f32 = 1e-6;

/// Converts a contract [`Rgba`] into an egui [`Hsva`] (linear space HSV).
fn to_hsva(color: Rgba) -> Hsva {
    Hsva::from_srgba_unmultiplied([color.r, color.g, color.b, color.a])
}

/// Linear space RGB of a contract [`Rgba`], each channel in `0..=1`.
fn linear_rgb(color: Rgba) -> [f32; 3] {
    let rgb = to_hsva(color).to_rgba_unmultiplied();
    [rgb[0], rgb[1], rgb[2]]
}

/// Builds a contract [`Rgba`] from linear space RGB.
fn from_linear(alpha: u8, rgb: [f32; 3]) -> Rgba {
    let [r, g, b, _] =
        Hsva::from_rgba_unmultiplied(rgb[0], rgb[1], rgb[2], 1.0).to_srgba_unmultiplied();
    Rgba { r, g, b, a: alpha }
}

/// World space direction of the key light (upper left, in front); normalized.
pub(crate) const LIGHT_DIR: Vec3 = Vec3::new(-0.4511, -0.5513, 0.7017);
/// Ambient fill ratio.
pub(crate) const AMBIENT: f32 = 0.35;
/// Upper bound of the key light diffuse contribution.
pub(crate) const DIFFUSE: f32 = 0.85;
/// Specular highlight strength.
pub(crate) const SPECULAR: f32 = 0.35;
/// Specular exponent.
pub(crate) const SHININESS: f32 = 24.0;
/// Rim light strength.
pub(crate) const RIM: f32 = 0.25;
/// Rim light falloff exponent.
pub(crate) const RIM_POWER: f32 = 2.0;

/// World space normal of a polygon, computed with Newell's method over all
/// corners. Degenerate polygons (zero area, e.g. a cap built from coincident
/// points) have no normal and return `None`.
pub(crate) fn face_normal(corners: &[Vec3]) -> Option<Vec3> {
    if corners.len() < 3 {
        return None;
    }
    let mut acc = Vec3::ZERO;
    for i in 0..corners.len() {
        acc = acc + corners[i].cross(corners[(i + 1) % corners.len()]);
    }
    let len = acc.length();
    if !len.is_finite() || len < MIN_NORMAL_LEN {
        return None;
    }
    Some(acc * (1.0 / len))
}

/// Scales the brightness of `base` by `factor` while keeping its hue.
///
/// Saturated colors keep hue and saturation and only move the value channel;
/// near-gray colors (saturation below `LOW_SAT`, where the hue is ill-defined)
/// are scaled proportionally instead, so their channels stay in proportion.
pub(crate) fn adjust_value(base: Rgba, factor: f32) -> Rgba {
    let factor = if factor.is_finite() {
        factor.max(0.0)
    } else {
        0.0
    };
    let hsv = to_hsva(base);
    if hsv.s < LOW_SAT {
        let lin = linear_rgb(base);
        return from_linear(base.a, [lin[0] * factor, lin[1] * factor, lin[2] * factor]);
    }
    let value = (hsv.v * factor).clamp(0.0, 1.0);
    let [r, g, b, _] = Hsva::new(hsv.h, hsv.s, value, 1.0).to_srgba_unmultiplied();
    Rgba { r, g, b, a: base.a }
}

/// Shades `base` for a surface with the given world space `normal` and the
/// `view` direction (point to camera).
///
/// The diffuse term is two sided (`|n·l|`) so back faces are not black, the
/// specular term flips the normal towards the viewer, and the rim term is
/// view dependent. Every brightening step preserves the hue of `base`.
pub(crate) fn shade(base: Rgba, normal: Vec3, view: Vec3) -> Rgba {
    let n = normal.normalized_or(Vec3::ZERO);
    let l = LIGHT_DIR.normalized_or(Vec3::new(0.0, 0.0, 1.0));
    let v = view.normalized_or(Vec3::new(0.0, 0.0, 1.0));

    let diffuse = AMBIENT + DIFFUSE * n.dot(l).abs();
    let facing = n.dot(v);
    let lit_normal = if facing < 0.0 { -n } else { n };
    let half = (l + v).normalized_or(l);
    let specular = SPECULAR * lit_normal.dot(half).max(0.0).powf(SHININESS);
    let rim = RIM
        * (1.0 - lit_normal.dot(v).abs())
            .clamp(0.0, 1.0)
            .powf(RIM_POWER);
    let white = (specular + rim).clamp(0.0, 1.0);

    let base_hsv = to_hsva(base);
    let shaded = linear_rgb(adjust_value(base, diffuse));
    // "Add white": mix the shaded color towards white.
    let lit = [
        shaded[0] * (1.0 - white) + white,
        shaded[1] * (1.0 - white) + white,
        shaded[2] * (1.0 - white) + white,
    ];
    let lit_hsv = Hsva::from_rgba_unmultiplied(lit[0], lit[1], lit[2], 1.0);
    let peak = lit_hsv.v;

    if base_hsv.s < LOW_SAT {
        // Hue is ill-defined for near-gray colors: keep the channel ratios of
        // the base color and only move its brightness.
        let lin = linear_rgb(base);
        let gain = if base_hsv.v > MIN_NORMAL_LEN {
            peak / base_hsv.v
        } else {
            1.0
        };
        return from_linear(base.a, [lin[0] * gain, lin[1] * gain, lin[2] * gain]);
    }

    // Hue preserving highlight: restore the hue of the base color and clamp
    // the saturation to the pinned upper bound.
    let saturation = lit_hsv.s.min(MAX_SAT_GAIN * base_hsv.s);
    let [r, g, b, _] = Hsva::new(base_hsv.h, saturation, peak, 1.0).to_srgba_unmultiplied();
    Rgba { r, g, b, a: base.a }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hue(c: Rgba) -> f32 {
        to_hsva(c).h * 360.0
    }

    fn sat(c: Rgba) -> f32 {
        to_hsva(c).s
    }

    fn val(c: Rgba) -> f32 {
        to_hsva(c).v
    }

    fn hue_delta(a: Rgba, b: Rgba) -> f32 {
        let d = (hue(a) - hue(b)).abs();
        d.min(360.0 - d)
    }

    fn luminance(c: Rgba) -> f32 {
        let lin = linear_rgb(c);
        0.2126 * lin[0] + 0.7152 * lin[1] + 0.0722 * lin[2]
    }

    /// Largest per channel distance between `out` and the best proportional
    /// scaling of `base` that explains it.
    fn proportional_residual(base: Rgba, out: Rgba) -> f32 {
        let b = [base.r as f32, base.g as f32, base.b as f32];
        let o = [out.r as f32, out.g as f32, out.b as f32];
        let num: f32 = b.iter().zip(o.iter()).map(|(x, y)| x * y).sum();
        let den: f32 = b.iter().map(|x| x * x).sum();
        let f = num / den;
        b.iter()
            .zip(o.iter())
            .map(|(x, y)| (y - f * x).abs())
            .fold(0.0, f32::max)
    }

    #[test]
    fn face_normal_is_independent_of_winding() {
        let corners = [
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(1.0, 1.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
        ];
        let forward = face_normal(&corners).expect("planar quad has a normal");
        let mut reversed = corners;
        reversed.reverse();
        let backward = face_normal(&reversed).expect("planar quad has a normal");

        assert!(
            (forward.dot(backward) + 1.0).abs() < 1e-5,
            "winding flips the normal"
        );
        assert!((forward.length() - backward.length()).abs() < 1e-6);
        assert!((forward.length() - 1.0).abs() < 1e-5);
    }

    #[test]
    fn face_normal_of_degenerate_polygon_is_none() {
        let coincident = [Vec3::new(1.0, 2.0, 3.0); 5];
        assert!(face_normal(&coincident).is_none());

        let collinear = [
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(2.0, 0.0, 0.0),
        ];
        assert!(face_normal(&collinear).is_none());
    }

    #[test]
    fn face_normal_of_non_planar_quad_is_finite_and_normalized() {
        let corners = [
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(1.0, 1.0, 1.0),
            Vec3::new(0.0, 1.0, 0.0),
        ];
        let normal = face_normal(&corners).expect("non-planar quad still has a normal");
        assert!(normal.is_finite());
        assert!((normal.length() - 1.0).abs() < 1e-5);
    }

    #[test]
    fn shading_preserves_hue_for_saturated_colors() {
        let bases = [
            Rgba::rgb(200, 30, 30),
            Rgba::rgb(30, 180, 60),
            Rgba::rgb(60, 60, 220),
            Rgba::rgb(230, 180, 40),
        ];
        for base in bases {
            assert!(sat(base) >= 0.2, "test color must be saturated");
            let shaded = shade(base, Vec3::new(0.0, 0.0, 1.0), Vec3::new(0.0, 0.0, 1.0));
            assert!(
                hue_delta(shaded, base) <= 2.0,
                "hue moved by {} deg",
                hue_delta(shaded, base)
            );
        }
    }

    #[test]
    fn shading_preserves_rgb_for_near_gray() {
        let bases = [Rgba::rgb(96, 92, 88), Rgba::rgb(60, 60, 60)];
        for base in bases {
            assert!(sat(base) < 0.2, "test color must be near gray");
            let shaded = shade(base, Vec3::new(0.0, 0.0, 1.0), Vec3::new(0.0, 0.0, 1.0));
            let residual = proportional_residual(base, shaded);
            assert!(
                residual <= 6.0,
                "near gray drifted {}/255 away from a proportional scaling",
                residual
            );
        }
    }

    #[test]
    fn specular_is_hue_preserving_and_brightens() {
        let base = Rgba::rgb(220, 60, 40);
        let lit = shade(base, LIGHT_DIR, LIGHT_DIR);
        let side = shade(
            base,
            Vec3::new(-0.7740, 0.6332, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        );

        assert!(val(lit) > val(side), "the lit side must be brighter");
        assert!(
            val(lit) > val(base),
            "the highlight must brighten the base color"
        );
        assert!(
            hue_delta(lit, base) <= 2.0,
            "hue moved by {} deg",
            hue_delta(lit, base)
        );
    }

    #[test]
    fn backface_is_not_black() {
        let base = Rgba::rgb(200, 30, 30);
        // A normal perpendicular to the key light leaves only the ambient term.
        let shaded = shade(
            base,
            Vec3::new(-0.7740, 0.6332, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        );
        assert!(
            luminance(shaded) >= AMBIENT * luminance(base) * 0.999,
            "backface luminance {} below ambient {}",
            luminance(shaded),
            AMBIENT * luminance(base)
        );
    }

    #[test]
    fn flipped_winding_gives_same_diffuse() {
        let base = Rgba::rgb(200, 30, 30);
        let normal = Vec3::new(0.3, 0.5, 0.8);
        let front = shade(base, normal, Vec3::new(0.0, 0.0, 1.0));
        let back = shade(base, -normal, Vec3::new(0.0, 0.0, 1.0));
        assert_eq!(front, back, "two sided lighting must ignore the winding");
    }

    #[test]
    fn adjust_value_never_changes_hue_or_saturation_direction() {
        let base = Rgba::rgb(200, 30, 30);
        let brighter = adjust_value(base, 1.4);
        let darker = adjust_value(base, 0.6);

        assert!(hue_delta(brighter, base) <= 2.0);
        assert!(hue_delta(darker, base) <= 2.0);
        assert!(
            sat(brighter) >= sat(base) - 0.02,
            "brightening must not desaturate"
        );
        assert!(
            sat(darker) >= sat(base) - 0.02,
            "darkening must not desaturate"
        );
        assert!(val(brighter) > val(base));
        assert!(val(darker) < val(base));
    }
}
