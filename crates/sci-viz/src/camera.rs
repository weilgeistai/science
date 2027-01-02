//! Orbit camera with perspective projection from world space onto a viewport.

use egui::{Pos2, Rect};
use sci_core::{CameraPreset, Scene3D, Vec3};

/// Maximum absolute pitch in radians (80°), keeping the view basis well-defined.
const MAX_PITCH: f32 = 1.396_263_4;
/// Points closer than this to the camera plane are not projected.
const NEAR_PLANE: f32 = 0.05;
/// Orbit sensitivity in radians per pixel of drag.
const ORBIT_SENSITIVITY: f32 = 0.008;
/// Zoom sensitivity per scroll point.
const ZOOM_SENSITIVITY: f32 = 0.0015;
/// Default camera distance (the framing used when a simulation declares no
/// preferred `initial_view`).
const DEFAULT_DISTANCE: f32 = 116.0;
/// Maximum zoom-in magnification relative to the default view: the closest
/// zoom (minimum distance) is `default_distance / MAX_ZOOM_IN`, i.e. 2×.
pub const MAX_ZOOM_IN: f32 = 2.0;
/// Historical framing clamp applied to a simulation's preset distance before
/// computing its zoom range (keeps every simulation's default view identical
/// to what learners are used to).
const PRESET_MIN_DISTANCE: f32 = 40.0;
/// Farthest zoom-out distance (unchanged from the original default camera).
const PRESET_MAX_DISTANCE: f32 = 320.0;

/// A point projected onto the screen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Projected {
    /// Screen position in egui points.
    pub pos: Pos2,
    /// Distance along the camera's forward axis (larger is farther).
    pub depth: f32,
    /// Screen points per world unit at this depth.
    pub pixels_per_world: f32,
}

/// Orbit camera looking at `target` from `distance` away.
#[derive(Debug, Clone, PartialEq)]
pub struct Camera3D {
    /// Point the camera looks at (world space).
    pub target: Vec3,
    /// Horizontal orbit angle in radians.
    pub yaw: f32,
    /// Vertical orbit angle in radians, clamped to ±80°.
    pub pitch: f32,
    /// Distance from the camera to the target.
    pub distance: f32,
    /// Vertical field of view in radians.
    pub fov_y: f32,
    /// Minimum zoom distance (closest zoom-in; default allows 2× magnification
    /// of the default view).
    pub min_distance: f32,
    /// Maximum zoom distance.
    pub max_distance: f32,
}

impl Default for Camera3D {
    fn default() -> Self {
        Self {
            target: Vec3::new(0.0, 0.0, 31.0),
            yaw: 0.6,
            pitch: 0.22,
            distance: DEFAULT_DISTANCE,
            fov_y: 45.0_f32.to_radians(),
            min_distance: DEFAULT_DISTANCE / MAX_ZOOM_IN,
            max_distance: PRESET_MAX_DISTANCE,
        }
    }
}

/// Tight bounding sphere of a scene: `(centre, radius)` covering every finite
/// sphere and line endpoint. Returns `None` for an empty or fully invalid scene.
pub fn scene_bounds(scene: &Scene3D) -> Option<(Vec3, f32)> {
    let mut min = Vec3::new(f32::INFINITY, f32::INFINITY, f32::INFINITY);
    let mut max = Vec3::new(f32::NEG_INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY);
    let mut any = false;
    let mut include = |point: Vec3, pad: f32| {
        if point.is_finite() && pad.is_finite() && pad >= 0.0 {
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
            any = true;
        }
    };
    for sphere in &scene.spheres {
        include(sphere.center, sphere.radius.max(0.0));
    }
    for line in &scene.lines {
        include(line.from, 0.0);
        include(line.to, 0.0);
    }
    for image in &scene.images {
        for corner in image.corners {
            include(corner, 0.0);
        }
    }
    if !any {
        return None;
    }
    let center = (min + max) * 0.5;
    // Tight radius: farthest primitive extent from the box centre (the box
    // diagonal would leave a lot of empty margin in the viewport).
    let mut radius = 0.5_f32;
    for sphere in &scene.spheres {
        if sphere.center.is_finite() && sphere.radius.is_finite() {
            let reach = (sphere.center - center).length() + sphere.radius.max(0.0);
            if reach.is_finite() {
                radius = radius.max(reach);
            }
        }
    }
    for line in &scene.lines {
        for point in [line.from, line.to] {
            if point.is_finite() {
                let reach = (point - center).length();
                if reach.is_finite() {
                    radius = radius.max(reach);
                }
            }
        }
    }
    Some((center, radius))
}

impl Camera3D {
    /// Restores the default 3/4 view.
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// Builds a camera from a simulation's preferred [`CameraPreset`], falling
    /// back to safe defaults for any non-finite field.
    pub fn from_preset(preset: CameraPreset) -> Self {
        let mut camera = Self::default();
        if preset.target.is_finite() {
            camera.target = preset.target;
        }
        if preset.yaw.is_finite() {
            camera.yaw = preset.yaw;
        }
        if preset.pitch.is_finite() {
            camera.pitch = preset.pitch.clamp(-MAX_PITCH, MAX_PITCH);
        }
        // Keep the historical default framing clamp so presets below 40 still
        // open at the familiar on-screen size, then scale the closest zoom-in
        // distance to half of the shown default: at most 2× magnification.
        if preset.distance.is_finite() && preset.distance > 0.0 {
            camera.distance = preset
                .distance
                .clamp(PRESET_MIN_DISTANCE, PRESET_MAX_DISTANCE);
        }
        camera.min_distance = (camera.distance / MAX_ZOOM_IN).max(1.0);
        camera.max_distance = PRESET_MAX_DISTANCE.max(camera.min_distance);
        camera
    }

    /// Builds a camera aimed at the centre of `scene`'s bounding box and zoomed
    /// so its bounding sphere fits comfortably in the viewport.
    pub fn framing_scene(scene: &Scene3D) -> Self {
        let mut camera = Self {
            min_distance: 0.5,
            max_distance: 5000.0,
            ..Self::default()
        };
        let Some((center, radius)) = scene_bounds(scene) else {
            return camera;
        };
        camera.target = center;
        let distance = radius / (camera.fov_y * 0.5).sin() * 1.04;
        if distance.is_finite() {
            camera.distance = distance.clamp(camera.min_distance, camera.max_distance);
        }
        camera
    }

    /// Rotates the camera around the target; non-finite input is ignored.
    pub fn orbit(&mut self, dx: f32, dy: f32) {
        if !dx.is_finite() || !dy.is_finite() {
            return;
        }
        self.yaw = (self.yaw + dx * ORBIT_SENSITIVITY).rem_euclid(std::f32::consts::TAU);
        self.pitch = (self.pitch + dy * ORBIT_SENSITIVITY).clamp(-MAX_PITCH, MAX_PITCH);
    }

    /// Zooms in (positive scroll) or out (negative scroll); non-finite input is ignored.
    pub fn zoom(&mut self, scroll: f32) {
        if !scroll.is_finite() || scroll == 0.0 {
            return;
        }
        let (min_d, max_d) = self.distance_bounds();
        let exponent = (-scroll * ZOOM_SENSITIVITY).clamp(-50.0, 50.0);
        let factor = exponent.exp();
        if factor.is_finite() {
            self.distance = (self.distance * factor).clamp(min_d, max_d);
        }
    }

    fn distance_bounds(&self) -> (f32, f32) {
        let min_d = if self.min_distance.is_finite() {
            self.min_distance.max(1.0)
        } else {
            1.0
        };
        let max_d = if self.max_distance.is_finite() {
            self.max_distance.max(min_d)
        } else {
            min_d.max(1000.0)
        };
        (min_d, max_d)
    }

    fn is_valid(&self) -> bool {
        self.target.is_finite()
            && self.yaw.is_finite()
            && self.pitch.is_finite()
            && self.distance.is_finite()
            && self.distance > 0.0
            && self.fov_y.is_finite()
            && self.fov_y > 0.01
            && self.fov_y < std::f32::consts::PI - 0.01
    }

    /// Camera eye position, right vector, up vector and forward vector.
    pub(crate) fn basis(&self) -> (Vec3, Vec3, Vec3, Vec3) {
        let (sin_yaw, cos_yaw) = self.yaw.sin_cos();
        let (sin_pitch, cos_pitch) = self.pitch.sin_cos();
        // Direction from target to the camera.
        let back = Vec3::new(cos_pitch * sin_yaw, -cos_pitch * cos_yaw, sin_pitch);
        let eye = self.target + back * self.distance;
        let forward = -back;
        let right = forward
            .cross(Vec3::new(0.0, 0.0, 1.0))
            .normalized_or(Vec3::new(1.0, 0.0, 0.0));
        let up = right.cross(forward).normalized_or(Vec3::new(0.0, 0.0, 1.0));
        (eye, right, up, forward)
    }

    /// Camera basis vectors in world space: `(right, up, forward)`.
    ///
    /// Falls back to a fixed right-handed basis if the camera is in a degenerate state.
    pub fn axes(&self) -> (Vec3, Vec3, Vec3) {
        if !self.is_valid() {
            return (
                Vec3::new(1.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(0.0, 1.0, 0.0),
            );
        }
        let (_, right, up, forward) = self.basis();
        (right, up, forward)
    }

    /// Projects a world point into `viewport`, or returns `None` if it is behind
    /// the camera, non-finite, or the inputs are degenerate.
    pub fn project(&self, point: Vec3, viewport: Rect) -> Option<Projected> {
        if !self.is_valid() || !point.is_finite() {
            return None;
        }
        if !viewport.width().is_finite()
            || !viewport.height().is_finite()
            || viewport.width() <= 0.0
            || viewport.height() <= 0.0
        {
            return None;
        }
        let (eye, right, up, forward) = self.basis();
        let relative = point - eye;
        let depth = relative.dot(forward);
        if !depth.is_finite() || depth <= NEAR_PLANE {
            return None;
        }
        let focal = (viewport.height() * 0.5) / (self.fov_y * 0.5).tan();
        if !focal.is_finite() || focal <= 0.0 {
            return None;
        }
        let center = viewport.center();
        let pos = Pos2::new(
            center.x + focal * relative.dot(right) / depth,
            center.y - focal * relative.dot(up) / depth,
        );
        let pixels_per_world = focal / depth;
        if !pos.x.is_finite() || !pos.y.is_finite() || !pixels_per_world.is_finite() {
            return None;
        }
        Some(Projected {
            pos,
            depth,
            pixels_per_world,
        })
    }

    /// Builds a world-space ray through screen position `pos` inside `viewport`.
    ///
    /// Returns `(origin, direction)` with `origin` at the camera eye and a unit
    /// `direction` pointing into the scene. It is the inverse of
    /// [`Self::project`] for points in front of the camera. Returns `None` if
    /// the camera or viewport is degenerate or `pos` is outside `viewport`
    /// (edges included).
    pub fn ray(&self, pos: Pos2, viewport: Rect) -> Option<(Vec3, Vec3)> {
        if !self.is_valid() || !pos.is_finite() {
            return None;
        }
        if !viewport.is_finite()
            || viewport.width() <= 0.0
            || viewport.height() <= 0.0
            || !viewport.contains(pos)
        {
            return None;
        }
        let (eye, right, up, forward) = self.basis();
        let focal = (viewport.height() * 0.5) / (self.fov_y * 0.5).tan();
        if !focal.is_finite() || focal <= 0.0 {
            return None;
        }
        let center = viewport.center();
        let dir = (forward * focal + right * (pos.x - center.x) - up * (pos.y - center.y))
            .normalized_or(Vec3::ZERO);
        if !eye.is_finite() || !dir.is_finite() || dir.length() < 0.5 {
            return None;
        }
        Some((eye, dir))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{pos2, vec2};

    fn viewport() -> Rect {
        Rect::from_min_size(Pos2::ZERO, vec2(800.0, 600.0))
    }

    fn approx(a: f32, b: f32, eps: f32) -> bool {
        (a - b).abs() <= eps
    }

    #[test]
    fn axes_are_orthonormal_and_safe_on_degenerate_camera() {
        let camera = Camera3D::default();
        let (right, up, forward) = camera.axes();
        for axis in [right, up, forward] {
            assert!((axis.length() - 1.0).abs() < 1e-4);
        }
        assert!(right.dot(up).abs() < 1e-4);
        assert!(up.dot(forward).abs() < 1e-4);
        assert!(right.dot(forward).abs() < 1e-4);

        let broken = Camera3D {
            distance: 0.0,
            ..Camera3D::default()
        };
        let (right, up, forward) = broken.axes();
        assert!(right.is_finite() && up.is_finite() && forward.is_finite());
    }

    #[test]
    fn framing_scene_tightly_fits_the_bounding_sphere() {
        let scene = Scene3D {
            spheres: vec![sci_core::Sphere {
                center: Vec3::new(2.0, -1.0, 0.5),
                radius: 1.0,
                color: sci_core::Rgba::rgb(255, 0, 0),
            }],
            ..Scene3D::default()
        };
        let camera = Camera3D::framing_scene(&scene);
        assert_eq!(camera.target, Vec3::new(2.0, -1.0, 0.5));
        // Distance is derived from radius / sin(fov/2) with a small 4% margin.
        let expected = 1.0 / (camera.fov_y * 0.5).sin() * 1.04;
        assert!((camera.distance - expected).abs() < 1e-3);

        let viewport = Rect::from_min_size(Pos2::ZERO, vec2(300.0, 200.0));
        let center = camera.project(camera.target, viewport).expect("visible");
        let edge = camera
            .project(camera.target + Vec3::new(1.0, 0.0, 0.0), viewport)
            .expect("visible");
        let radius_px = (edge.pos - center.pos).length();
        assert!(
            radius_px > 70.0,
            "structure should fill the inset: {radius_px}"
        );
        assert!(
            radius_px < 100.0,
            "structure must fit inside the inset: {radius_px}"
        );

        let empty = Camera3D::framing_scene(&Scene3D::default());
        assert!(empty.distance.is_finite() && empty.distance > 0.0);
    }

    #[test]
    fn preset_builds_front_view_and_rejects_non_finite_fields() {
        let front = Camera3D::from_preset(CameraPreset {
            yaw: 0.0,
            pitch: 0.0,
            distance: 80.0,
            target: Vec3::new(0.0, 0.0, 34.5),
        });
        assert_eq!(front.yaw, 0.0);
        assert_eq!(front.pitch, 0.0);
        assert_eq!(front.distance, 80.0);
        assert_eq!(front.target, Vec3::new(0.0, 0.0, 34.5));
        let (right, up, forward) = front.axes();
        assert!(forward.y > 0.999 && right.x > 0.999 && up.z > 0.999);

        let broken = Camera3D::from_preset(CameraPreset {
            yaw: f32::NAN,
            pitch: 100.0,
            distance: -5.0,
            target: Vec3::new(f32::NAN, 0.0, 0.0),
        });
        assert!(broken.yaw.is_finite() && broken.pitch.abs() <= MAX_PITCH + 1e-6);
        assert!(broken.distance.is_finite() && broken.distance > 0.0);
        assert!(broken.target.is_finite());
    }

    #[test]
    fn target_projects_to_viewport_center() {
        let camera = Camera3D::default();
        let projected = camera
            .project(camera.target, viewport())
            .expect("visible target");
        let center = viewport().center();
        assert!(approx(projected.pos.x, center.x, 1e-3));
        assert!(approx(projected.pos.y, center.y, 1e-3));
        assert!(approx(projected.depth, camera.distance, 1e-3));
        assert!(projected.pixels_per_world > 0.0);
    }

    #[test]
    fn nearer_points_are_larger() {
        let camera = Camera3D::default();
        let (_, _, _, forward) = camera.basis();
        let near = camera.target - forward * 20.0;
        let far = camera.target + forward * 20.0;
        let p_near = camera.project(near, viewport()).expect("near");
        let p_far = camera.project(far, viewport()).expect("far");
        assert!(p_near.pixels_per_world > p_far.pixels_per_world);
        assert!(p_near.depth < p_far.depth);
    }

    #[test]
    fn points_behind_camera_are_rejected() {
        let camera = Camera3D::default();
        let (eye, _, _, forward) = camera.basis();
        assert!(camera.project(eye, viewport()).is_none());
        assert!(camera.project(eye - forward * 10.0, viewport()).is_none());
        assert!(
            camera
                .project(Vec3::new(f32::NAN, 0.0, 0.0), viewport())
                .is_none()
        );
    }

    #[test]
    fn degenerate_viewports_and_parameters_return_none() {
        let camera = Camera3D::default();
        let zero = Rect::from_min_size(Pos2::ZERO, vec2(0.0, 0.0));
        assert!(camera.project(camera.target, zero).is_none());
        let broken = Camera3D {
            distance: 0.0,
            ..Camera3D::default()
        };
        assert!(broken.project(broken.target, viewport()).is_none());
        let broken = Camera3D {
            fov_y: f32::NAN,
            ..Camera3D::default()
        };
        assert!(broken.project(broken.target, viewport()).is_none());
    }

    #[test]
    fn camera_ray_is_inverse_of_project() {
        let rect = viewport();
        let cameras = [
            Camera3D::default(),
            Camera3D {
                yaw: 0.0,
                pitch: 0.0,
                ..Camera3D::default()
            },
            Camera3D {
                yaw: -1.3,
                pitch: 0.7,
                ..Camera3D::default()
            },
            Camera3D {
                yaw: 2.4,
                pitch: -1.1,
                ..Camera3D::default()
            },
        ];
        let points = [
            rect.center(),
            rect.min,
            rect.max,
            Pos2::new(rect.min.x + 10.0, rect.min.y + 10.0),
            Pos2::new(rect.max.x - 33.0, rect.min.y + 77.0),
            Pos2::new(rect.center().x + 120.0, rect.center().y - 90.0),
        ];
        for camera in cameras {
            let (eye, _, _, _) = camera.basis();
            for screen in points {
                let (origin, dir) = camera.ray(screen, rect).expect("ray through viewport");
                assert!(
                    (origin - eye).length() < 1e-4,
                    "ray origin must be the camera eye"
                );
                assert!(
                    (dir.length() - 1.0).abs() < 1e-4,
                    "ray direction must be a unit vector"
                );
                let hit = origin + dir * 73.5;
                let projected = camera.project(hit, rect).expect("hit projects back");
                let error = (projected.pos - screen).length();
                assert!(
                    error < 1e-3,
                    "project(ray(screen)) drifted by {error} px at {screen:?}"
                );
            }
        }
    }

    #[test]
    fn camera_ray_rejects_degenerate_input() {
        let camera = Camera3D::default();
        let rect = viewport();
        let center = rect.center();

        assert!(
            camera
                .ray(center, Rect::from_min_size(Pos2::ZERO, vec2(0.0, 600.0)))
                .is_none()
        );
        assert!(
            camera
                .ray(center, Rect::from_min_size(Pos2::ZERO, vec2(800.0, 0.0)))
                .is_none()
        );
        assert!(
            camera
                .ray(
                    center,
                    Rect::from_min_max(Pos2::ZERO, pos2(f32::INFINITY, 600.0))
                )
                .is_none()
        );
        assert!(
            camera
                .ray(
                    center,
                    Rect::from_min_max(Pos2::ZERO, pos2(f32::NAN, 600.0))
                )
                .is_none()
        );

        for broken in [
            Camera3D {
                distance: 0.0,
                ..Camera3D::default()
            },
            Camera3D {
                fov_y: f32::NAN,
                ..Camera3D::default()
            },
            Camera3D {
                fov_y: 0.0,
                ..Camera3D::default()
            },
            Camera3D {
                target: Vec3::new(f32::NAN, 0.0, 0.0),
                ..Camera3D::default()
            },
            Camera3D {
                yaw: f32::INFINITY,
                ..Camera3D::default()
            },
            Camera3D {
                pitch: f32::NAN,
                ..Camera3D::default()
            },
            Camera3D {
                distance: f32::INFINITY,
                ..Camera3D::default()
            },
        ] {
            assert!(
                broken.ray(center, rect).is_none(),
                "invalid camera must be rejected"
            );
        }

        assert!(camera.ray(pos2(-0.5, 300.0), rect).is_none());
        assert!(camera.ray(pos2(800.5, 300.0), rect).is_none());
        assert!(camera.ray(pos2(400.0, -0.5), rect).is_none());
        assert!(camera.ray(pos2(400.0, 600.5), rect).is_none());
        assert!(camera.ray(pos2(f32::NAN, 300.0), rect).is_none());
        for edge in [
            rect.min,
            rect.max,
            pos2(rect.min.x, rect.max.y),
            pos2(rect.max.x, rect.min.y),
        ] {
            assert!(
                camera.ray(edge, rect).is_some(),
                "viewport edges are included"
            );
        }
    }

    #[test]
    fn orbit_and_zoom_are_clamped_and_ignore_nan() {
        let mut camera = Camera3D::default();
        camera.orbit(0.0, 100_000.0);
        assert!(camera.pitch <= MAX_PITCH + 1e-6);
        camera.orbit(0.0, -100_000.0);
        assert!(camera.pitch >= -MAX_PITCH - 1e-6);
        let yaw_before = camera.yaw;
        camera.orbit(f32::NAN, 1.0);
        assert_eq!(camera.yaw, yaw_before);

        camera.zoom(1e9);
        assert!(approx(camera.distance, camera.min_distance, 1e-3));
        camera.zoom(-1e9);
        assert!(approx(camera.distance, camera.max_distance, 1e-3));
        let d = camera.distance;
        camera.zoom(f32::NAN);
        assert_eq!(camera.distance, d);

        camera.reset();
        assert_eq!(camera, Camera3D::default());
    }

    #[test]
    fn default_camera_zooms_in_to_twice_the_default_view() {
        let mut camera = Camera3D::default();
        let base = camera.distance;
        camera.zoom(1e9);
        assert!(approx(camera.distance, base / 2.0, 1e-4));
        assert!(approx(base / camera.distance, 2.0, 1e-4));
        // Zooming out keeps the historical farthest distance.
        camera.zoom(-1e9);
        assert!(approx(camera.distance, 320.0, 1e-4));
    }

    #[test]
    fn preset_camera_keeps_default_framing_and_zooms_in_twice() {
        for preset_distance in [30.0_f32, 36.0, 40.0, 42.0, 46.0, 58.0, 230.0] {
            let mut camera = Camera3D::from_preset(CameraPreset {
                yaw: 0.0,
                pitch: 0.3,
                distance: preset_distance,
                target: Vec3::ZERO,
            });
            // Default framing is unchanged: presets below 40 still clamp to 40,
            // presets within range keep their distance exactly.
            let shown = preset_distance.clamp(PRESET_MIN_DISTANCE, PRESET_MAX_DISTANCE);
            assert!(
                approx(camera.distance, shown, 1e-4),
                "preset {preset_distance} must open at {shown}"
            );
            camera.zoom(1e9);
            assert!(
                approx(camera.distance, shown / 2.0, 1e-4),
                "preset {preset_distance} must zoom in to half of its default distance"
            );
            assert!(approx(shown / camera.distance, 2.0, 1e-4));
            camera.zoom(-1e9);
            assert!(approx(camera.distance, PRESET_MAX_DISTANCE, 1e-4));
        }
    }
}
