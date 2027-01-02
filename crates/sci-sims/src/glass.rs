//! Shared translucent glassware kit.
//!
//! Beakers and bottles used to be drawn as bare wireframe rings and vertical
//! lines, which read as a metal cage instead of glass. The helpers here add
//! the missing translucent glass walls and bottom disc on the **unlit**
//! polygon channel (alpha blending only, no lighting), so the wireframe
//! outline plus a faint tinted surface reads as a glass vessel. Existing
//! outlines are left untouched.

use sci_core::{Polygon, Rgba, Scene3D, Vec3};

/// A vertical glass cylinder around the axis `(center_x, center_y)` from
/// `z_bottom` up to `z_top`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct GlassCylinder {
    /// Axis x position (scene units).
    pub center_x: f32,
    /// Axis y position (scene units).
    pub center_y: f32,
    /// Outer radius.
    pub radius: f32,
    /// Bottom height.
    pub z_bottom: f32,
    /// Top height.
    pub z_top: f32,
    /// Number of quads forming the side wall.
    pub sides: usize,
}

impl GlassCylinder {
    /// Rejects non-finite or degenerate parameters before emitting geometry.
    fn is_valid(&self) -> bool {
        self.radius.is_finite()
            && self.radius > 0.0
            && self.center_x.is_finite()
            && self.center_y.is_finite()
            && self.z_bottom.is_finite()
            && self.z_top.is_finite()
            && self.z_top > self.z_bottom
            && self.sides >= 3
    }
}

/// A slanted glass collar between two stacked rings, e.g. the shoulder of a
/// bottle narrowing into its neck.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct GlassFrustum {
    /// Axis x position (scene units).
    pub center_x: f32,
    /// Axis y position (scene units).
    pub center_y: f32,
    /// Bottom ring radius.
    pub r_bottom: f32,
    /// Bottom height.
    pub z_bottom: f32,
    /// Top ring radius.
    pub r_top: f32,
    /// Top height.
    pub z_top: f32,
    /// Number of quads forming the collar.
    pub sides: usize,
}

impl GlassFrustum {
    fn is_valid(&self) -> bool {
        self.r_bottom.is_finite()
            && self.r_top.is_finite()
            && self.r_bottom >= 0.0
            && self.r_top >= 0.0
            && self.center_x.is_finite()
            && self.center_y.is_finite()
            && self.z_bottom.is_finite()
            && self.z_top.is_finite()
            && self.z_top > self.z_bottom
            && self.sides >= 3
    }
}

/// Adds the translucent side wall of `cylinder` as `sides` unlit quads.
///
/// `transform` maps local vessel space to world space (pass the identity
/// closure `|p| p` for upright vessels; tilted vessels pass their rotation so
/// the glass turns with the outline).
pub(crate) fn push_glass_wall(
    scene: &mut Scene3D,
    transform: &impl Fn(Vec3) -> Vec3,
    cylinder: &GlassCylinder,
    color: Rgba,
) {
    if !cylinder.is_valid() {
        return;
    }
    let GlassCylinder {
        center_x,
        center_y,
        radius,
        z_bottom,
        z_top,
        sides,
    } = *cylinder;
    for i in 0..sides {
        let a0 = i as f32 / sides as f32 * std::f32::consts::TAU;
        let a1 = (i + 1) as f32 / sides as f32 * std::f32::consts::TAU;
        let (s0, c0) = a0.sin_cos();
        let (s1, c1) = a1.sin_cos();
        scene.unlit_polygons.push(Polygon {
            corners: vec![
                transform(Vec3::new(
                    center_x + radius * c0,
                    center_y + radius * s0,
                    z_bottom,
                )),
                transform(Vec3::new(
                    center_x + radius * c1,
                    center_y + radius * s1,
                    z_bottom,
                )),
                transform(Vec3::new(
                    center_x + radius * c1,
                    center_y + radius * s1,
                    z_top,
                )),
                transform(Vec3::new(
                    center_x + radius * c0,
                    center_y + radius * s0,
                    z_top,
                )),
            ],
            color,
        });
    }
}

/// Adds a translucent bottom disc (unlit polygon) at the cylinder's bottom.
pub(crate) fn push_glass_bottom(
    scene: &mut Scene3D,
    transform: &impl Fn(Vec3) -> Vec3,
    cylinder: &GlassCylinder,
    segments: usize,
    color: Rgba,
) {
    if !cylinder.is_valid() || segments < 3 {
        return;
    }
    let GlassCylinder {
        center_x,
        center_y,
        radius,
        z_bottom,
        ..
    } = *cylinder;
    let corners = (0..segments)
        .map(|i| {
            let angle = i as f32 / segments as f32 * std::f32::consts::TAU;
            transform(Vec3::new(
                center_x + radius * angle.cos(),
                center_y + radius * angle.sin(),
                z_bottom,
            ))
        })
        .collect();
    scene.unlit_polygons.push(Polygon { corners, color });
}

/// Adds a slanted translucent glass collar (`frustum`) as `sides` unlit quads.
pub(crate) fn push_glass_frustum(
    scene: &mut Scene3D,
    transform: &impl Fn(Vec3) -> Vec3,
    frustum: &GlassFrustum,
    color: Rgba,
) {
    if !frustum.is_valid() {
        return;
    }
    let GlassFrustum {
        center_x,
        center_y,
        r_bottom,
        z_bottom,
        r_top,
        z_top,
        sides,
    } = *frustum;
    for i in 0..sides {
        let a0 = i as f32 / sides as f32 * std::f32::consts::TAU;
        let a1 = (i + 1) as f32 / sides as f32 * std::f32::consts::TAU;
        let (s0, c0) = a0.sin_cos();
        let (s1, c1) = a1.sin_cos();
        scene.unlit_polygons.push(Polygon {
            corners: vec![
                transform(Vec3::new(
                    center_x + r_bottom * c0,
                    center_y + r_bottom * s0,
                    z_bottom,
                )),
                transform(Vec3::new(
                    center_x + r_bottom * c1,
                    center_y + r_bottom * s1,
                    z_bottom,
                )),
                transform(Vec3::new(
                    center_x + r_top * c1,
                    center_y + r_top * s1,
                    z_top,
                )),
                transform(Vec3::new(
                    center_x + r_top * c0,
                    center_y + r_top * s0,
                    z_top,
                )),
            ],
            color,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn identity(p: Vec3) -> Vec3 {
        p
    }

    fn cylinder(
        center_x: f32,
        center_y: f32,
        radius: f32,
        z_bottom: f32,
        z_top: f32,
        sides: usize,
    ) -> GlassCylinder {
        GlassCylinder {
            center_x,
            center_y,
            radius,
            z_bottom,
            z_top,
            sides,
        }
    }

    fn frustum(r_bottom: f32, z_bottom: f32, r_top: f32, z_top: f32, sides: usize) -> GlassFrustum {
        GlassFrustum {
            center_x: 0.0,
            center_y: 0.0,
            r_bottom,
            z_bottom,
            r_top,
            z_top,
            sides,
        }
    }

    #[test]
    fn cylinder_wall_emits_sides_quads_and_bottom_disc() {
        let mut scene = Scene3D::default();
        let wall = Rgba::with_alpha(148, 197, 255, 24);
        let bottom = Rgba::with_alpha(148, 197, 255, 40);
        let cyl = cylinder(1.0, 2.0, 3.0, 0.0, 10.0, 12);
        push_glass_wall(&mut scene, &identity, &cyl, wall);
        push_glass_bottom(&mut scene, &identity, &cyl, 12, bottom);
        assert_eq!(scene.unlit_polygons.len(), 13);
        assert!(scene.polygons.is_empty());
        for poly in &scene.unlit_polygons[..12] {
            assert_eq!(poly.corners.len(), 4);
            assert_eq!(poly.color, wall);
        }
        let disc = &scene.unlit_polygons[12];
        assert_eq!(disc.corners.len(), 12);
        assert_eq!(disc.color, bottom);
        for corner in &disc.corners {
            assert!((corner.z - 0.0).abs() < 1e-6);
            let dx = corner.x - 1.0;
            let dy = corner.y - 2.0;
            assert!((dx * dx + dy * dy).sqrt() - 3.0 < 1e-4);
        }
    }

    #[test]
    fn transform_moves_and_rotates_the_glass() {
        let mut scene = Scene3D::default();
        let swap = |p: Vec3| Vec3::new(p.y, p.x, p.z + 5.0);
        let cyl = cylinder(0.0, 0.0, 2.0, 0.0, 4.0, 6);
        push_glass_wall(&mut scene, &swap, &cyl, Rgba::rgb(1, 2, 3));
        for poly in &scene.unlit_polygons {
            for corner in &poly.corners {
                assert!(corner.z >= 5.0 - 1e-5);
                let r = (corner.x * corner.x + corner.y * corner.y).sqrt();
                assert!((r - 2.0).abs() < 1e-4);
            }
        }
    }

    #[test]
    fn frustum_connects_two_rings() {
        let mut scene = Scene3D::default();
        let color = Rgba::with_alpha(148, 197, 231, 18);
        push_glass_frustum(
            &mut scene,
            &identity,
            &frustum(8.0, 13.0, 2.0, 17.0, 8),
            color,
        );
        assert_eq!(scene.unlit_polygons.len(), 8);
        for poly in &scene.unlit_polygons {
            assert_eq!(poly.corners.len(), 4);
            let low: Vec<&Vec3> = poly.corners.iter().filter(|p| p.z == 13.0).collect();
            let high: Vec<&Vec3> = poly.corners.iter().filter(|p| p.z == 17.0).collect();
            assert_eq!(low.len(), 2);
            assert_eq!(high.len(), 2);
            for p in low {
                assert!(((p.x * p.x + p.y * p.y).sqrt() - 8.0).abs() < 1e-4);
            }
            for p in high {
                assert!(((p.x * p.x + p.y * p.y).sqrt() - 2.0).abs() < 1e-4);
            }
        }
        assert_eq!(scene.unlit_polygons[0].color, color);
    }

    #[test]
    fn degenerate_parameters_emit_nothing() {
        let mut scene = Scene3D::default();
        let c = Rgba::rgb(1, 2, 3);
        push_glass_wall(
            &mut scene,
            &identity,
            &cylinder(0.0, 0.0, 0.0, 0.0, 1.0, 8),
            c,
        );
        push_glass_wall(
            &mut scene,
            &identity,
            &cylinder(0.0, 0.0, 1.0, 2.0, 2.0, 8),
            c,
        );
        push_glass_wall(
            &mut scene,
            &identity,
            &cylinder(0.0, 0.0, f32::NAN, 0.0, 1.0, 8),
            c,
        );
        push_glass_wall(
            &mut scene,
            &identity,
            &cylinder(0.0, 0.0, 1.0, 0.0, 1.0, 2),
            c,
        );
        push_glass_wall(
            &mut scene,
            &identity,
            &cylinder(f32::INFINITY, 0.0, 1.0, 0.0, 1.0, 8),
            c,
        );
        push_glass_bottom(
            &mut scene,
            &identity,
            &cylinder(0.0, 0.0, -1.0, 0.0, 1.0, 8),
            8,
            c,
        );
        push_glass_bottom(
            &mut scene,
            &identity,
            &cylinder(0.0, 0.0, 1.0, 0.0, 1.0, 8),
            2,
            c,
        );
        push_glass_frustum(
            &mut scene,
            &identity,
            &frustum(1.0, 0.0, 1.0, f32::INFINITY, 8),
            c,
        );
        push_glass_frustum(&mut scene, &identity, &frustum(-1.0, 0.0, 1.0, 1.0, 8), c);
        push_glass_frustum(&mut scene, &identity, &frustum(1.0, 0.0, 1.0, 1.0, 2), c);
        assert!(scene.unlit_polygons.is_empty());
    }
}
