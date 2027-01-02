//! Drivetrain ratios, wheel speeds and the shared gear-drawing helper.
//!
//! The illustrative numbers are:
//! - engine 1500 rpm, gearbox 16:32 = 2:1, transfer case 1:1,
//!   final drive 8:20 = 2.5:1 → overall 5:1 → wheel 300 rpm (torque ×5);
//! - cornering: outer (right) wheel 1.2× = 360 rpm, inner (left) wheel
//!   0.8× = 240 rpm, so the average stays 300 rpm.
//!
//! Visually the engine spins at 18 rad/s (much slower than real life so the
//! gears and wheels can be followed); every other spinning part is derived
//! from that speed through the ratios above. All angles are wrapped and
//! non-finite times fall back to 0 so the geometry stays finite.

use crate::car_drivetrain::Layout;
use sci_core::{Line, Rgba, Scene3D, Sphere, Vec3};

/// Visual engine angular speed in rad/s (slowed for visibility).
pub(crate) const ENGINE_VISUAL_OMEGA: f64 = 18.0;
/// Illustrative engine speed in rpm.
pub(crate) const ENGINE_RPM: f64 = 1500.0;
/// Gearbox driving gear teeth (engine input).
pub(crate) const GEARBOX_DRIVE_TEETH: u32 = 16;
/// Gearbox driven gear teeth (gearbox output).
pub(crate) const GEARBOX_DRIVEN_TEETH: u32 = 32;
/// Gearbox reduction ratio: 32 ÷ 16 = 2:1.
pub(crate) const GEARBOX_RATIO: f64 = 2.0;
/// Transfer case ratio: two equal gears, 1:1.
pub(crate) const TRANSFER_RATIO: f64 = 1.0;
/// Final-drive pinion teeth (driving bevel gear).
pub(crate) const FINAL_DRIVE_PINION_TEETH: u32 = 8;
/// Final-drive ring gear teeth (driven bevel gear).
pub(crate) const FINAL_DRIVE_RING_TEETH: u32 = 20;
/// Final-drive reduction ratio: 20 ÷ 8 = 2.5:1.
pub(crate) const FINAL_DRIVE_RATIO: f64 = 2.5;
/// Overall reduction: gearbox × transfer case × final drive = 5:1.
pub(crate) const TOTAL_RATIO: f64 = GEARBOX_RATIO * TRANSFER_RATIO * FINAL_DRIVE_RATIO;
/// Wheel speed in rpm for a 1500 rpm engine.
pub(crate) const WHEEL_RPM: f64 = ENGINE_RPM / TOTAL_RATIO;
/// Torque multiplication of the ideal gear train (equal to the ratio).
pub(crate) const TORQUE_MULTIPLIER: f64 = TOTAL_RATIO;
/// Outer (right) wheel speed factor while turning.
pub(crate) const TURN_OUTER_FACTOR: f64 = 1.2;
/// Inner (left) wheel speed factor while turning.
pub(crate) const TURN_INNER_FACTOR: f64 = 0.8;
/// Outer (right) wheel speed in rpm while turning (360 rpm).
pub(crate) const TURN_OUTER_RPM: f64 = WHEEL_RPM * TURN_OUTER_FACTOR;
/// Inner (left) wheel speed in rpm while turning (240 rpm).
pub(crate) const TURN_INNER_RPM: f64 = WHEEL_RPM * TURN_INNER_FACTOR;
/// Visual wheel angular speed in rad/s (engine visual speed ÷ overall ratio).
pub(crate) const WHEEL_VISUAL_OMEGA: f64 = ENGINE_VISUAL_OMEGA / TOTAL_RATIO;

/// Lateral plane basis for gears rotating about the longitudinal x axis:
/// `(u, v) = (+y, +z)`.
pub(crate) const PLANE_AXIS_X: (Vec3, Vec3) = (Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
/// Plane basis for gears and wheels rotating about the lateral y axis:
/// `(u, v) = (+z, +x)`, so a positive angle moves the top toward the front (+x)
/// — the forward-rolling direction.
pub(crate) const PLANE_AXIS_Y: (Vec3, Vec3) = (Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0));

/// Side of the car looking along the forward (+x) axis: left is +y, right is
/// −y. While turning left, the right side is the outer wheel and spins faster.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum WheelSide {
    /// +y side (inner wheel while turning).
    Left,
    /// −y side (outer wheel while turning).
    Right,
}

impl WheelSide {
    /// Both sides, left then right.
    pub(crate) const ALL: [WheelSide; 2] = [WheelSide::Left, WheelSide::Right];

    /// Lateral sign of this side (+1 left, −1 right).
    pub(crate) const fn sign(self) -> f32 {
        match self {
            WheelSide::Left => 1.0,
            WheelSide::Right => -1.0,
        }
    }

    /// Speed factor relative to straight-line rolling: 1.2 for the outer
    /// (right) wheel and 0.8 for the inner (left) wheel while turning.
    pub(crate) const fn factor(self, turning: bool) -> f64 {
        match (self, turning) {
            (WheelSide::Right, true) => TURN_OUTER_FACTOR,
            (WheelSide::Left, true) => TURN_INNER_FACTOR,
            _ => 1.0,
        }
    }
}

/// Non-finite times fall back to 0.
pub(crate) fn safe_time(time: f64) -> f64 {
    if time.is_finite() { time } else { 0.0 }
}

/// Angle advanced by `omega` for `time`, wrapped into `0..TAU`. A product that
/// overflows (huge finite time) falls back to 0.
fn angle_at(omega: f64, time: f64) -> f32 {
    let product = omega * safe_time(time);
    if !product.is_finite() {
        return 0.0;
    }
    (product.rem_euclid(std::f64::consts::TAU)) as f32
}

/// Engine crank angle (rad, visual).
pub(crate) fn engine_angle(time: f64) -> f32 {
    angle_at(ENGINE_VISUAL_OMEGA, time)
}

/// Gearbox input gear (16 teeth) angle about the longitudinal axis.
pub(crate) fn gearbox_input_angle(time: f64) -> f32 {
    angle_at(ENGINE_VISUAL_OMEGA, time)
}

/// Gearbox output gear (32 teeth): half the input speed, opposite direction.
pub(crate) fn gearbox_output_angle(time: f64) -> f32 {
    angle_at(-ENGINE_VISUAL_OMEGA / GEARBOX_RATIO, time)
}

/// Transfer case input gear (on the gearbox output shaft).
pub(crate) fn transfer_input_angle(time: f64) -> f32 {
    gearbox_output_angle(time)
}

/// Transfer case output gear: 1:1 with the input, opposite direction.
pub(crate) fn transfer_output_angle(time: f64) -> f32 {
    angle_at(ENGINE_VISUAL_OMEGA / GEARBOX_RATIO * TRANSFER_RATIO, time)
}

/// Front differential pinion: turns with the gearbox output / main shaft.
pub(crate) fn front_pinion_angle(time: f64) -> f32 {
    gearbox_output_angle(time)
}

/// Rear differential pinion: driven by the transfer case output in AWD, or
/// directly by the gearbox output (through the driveshaft) in RWD.
pub(crate) fn rear_pinion_angle(time: f64, layout: Layout) -> f32 {
    if layout.has_transfer_case() {
        transfer_output_angle(time)
    } else {
        gearbox_output_angle(time)
    }
}

/// Driveshaft angle about the longitudinal axis (only drawn when connected).
pub(crate) fn driveshaft_angle(time: f64, layout: Layout) -> f32 {
    rear_pinion_angle(time, layout)
}

/// Differential carrier / ring gear angle: the average wheel speed (300 rpm),
/// unchanged by turning.
pub(crate) fn carrier_angle(time: f64) -> f32 {
    angle_at(WHEEL_VISUAL_OMEGA, time)
}

/// Wheel angle for one side; while turning the right (outer) wheel advances
/// 1.2× and the left (inner) wheel 0.8× as fast as the straight-line wheel.
pub(crate) fn wheel_angle(time: f64, turning: bool, side: WheelSide) -> f32 {
    angle_at(WHEEL_VISUAL_OMEGA * side.factor(turning), time)
}

/// Differential side-gear angle: locked to the wheel on the same side.
pub(crate) fn side_gear_angle(time: f64, turning: bool, side: WheelSide) -> f32 {
    wheel_angle(time, turning, side)
}

/// Spider (planet) gear spin relative to the carrier: zero while going
/// straight, half the left/right speed difference while turning (equal side
/// and spider gear teeth). For 360/240 rpm this is 0.2 × the base wheel speed.
pub(crate) fn spider_spin_angle(time: f64, turning: bool) -> f32 {
    if turning {
        angle_at(
            WHEEL_VISUAL_OMEGA * (TURN_OUTER_FACTOR - TURN_INNER_FACTOR) * 0.5,
            time,
        )
    } else {
        0.0
    }
}

/// Rotates `offset` around the unit vector `axis` by `angle` (Rodrigues).
pub(crate) fn rotate_about(offset: Vec3, axis: Vec3, angle: f32) -> Vec3 {
    let axis = axis.normalized_or(Vec3::new(1.0, 0.0, 0.0));
    let (sin, cos) = angle.sin_cos();
    offset * cos + axis.cross(offset) * sin + axis * (axis.dot(offset) * (1.0 - cos))
}

/// Parameters of one schematic gear drawn by [`push_gear`].
#[derive(Debug, Clone, Copy)]
pub(crate) struct Gear {
    /// Gear centre.
    pub center: Vec3,
    /// First in-plane unit axis (a tooth tip sits at `angle + (k + 0.5) · step`).
    pub u: Vec3,
    /// Second in-plane unit axis (rotating from `u` toward `v`).
    pub v: Vec3,
    /// Outer (tooth-tip) radius.
    pub radius: f32,
    /// Number of teeth.
    pub teeth: usize,
    /// Tooth depth (root radius = `radius - tooth_depth`).
    pub tooth_depth: f32,
    /// Rotation angle within the plane.
    pub angle: f32,
    /// Outline colour.
    pub color: Rgba,
    /// Outline stroke width.
    pub width: f32,
    /// Number of spoke bars (0 for small gears).
    pub spokes: usize,
}

/// Pushes a schematic gear: a flat-topped toothed outline, an inner ring with
/// spoke bars (for gears with `radius >= 0.26`) and a hub sphere. Everything
/// is a pure function of `gear`; invalid input draws nothing.
pub(crate) fn push_gear(scene: &mut Scene3D, gear: Gear) {
    let valid = gear.teeth >= 3
        && gear.center.is_finite()
        && gear.u.is_finite()
        && gear.v.is_finite()
        && gear.radius.is_finite()
        && gear.radius > 0.0
        && gear.tooth_depth.is_finite()
        && gear.angle.is_finite()
        && gear.width.is_finite()
        && gear.width > 0.0;
    if !valid {
        return;
    }
    let root_radius = (gear.radius - gear.tooth_depth).max(gear.radius * 0.4);
    let step = std::f32::consts::TAU / gear.teeth as f32;
    let point = |a: f32, r: f32| gear.center + gear.u * (r * a.cos()) + gear.v * (r * a.sin());
    let mut previous: Option<Vec3> = None;
    for tooth in 0..gear.teeth {
        let base = gear.angle + step * tooth as f32;
        let corners = [
            (base + step * 0.15, root_radius),
            (base + step * 0.30, gear.radius),
            (base + step * 0.70, gear.radius),
            (base + step * 0.85, root_radius),
        ];
        for (a, r) in corners {
            let p = point(a, r);
            if let Some(from) = previous {
                scene.lines.push(Line {
                    from,
                    to: p,
                    color: gear.color,
                    width: gear.width,
                    dashed: false,
                });
            }
            previous = Some(p);
        }
    }
    let first = point(gear.angle + step * 0.15, root_radius);
    if let Some(last) = previous {
        scene.lines.push(Line {
            from: last,
            to: first,
            color: gear.color,
            width: gear.width,
            dashed: false,
        });
    }
    let hub_radius = (gear.radius * 0.22).max(0.02);
    if gear.radius >= 0.26 {
        let inner_radius = (gear.radius - gear.tooth_depth * 2.4).max(hub_radius * 1.8);
        let inner_width = gear.width * 0.7;
        let segments = 12usize;
        let mut ring_prev: Option<Vec3> = None;
        for i in 0..=segments {
            let a = gear.angle + std::f32::consts::TAU * i as f32 / segments as f32;
            let p = point(a, inner_radius);
            if let Some(from) = ring_prev {
                scene.lines.push(Line {
                    from,
                    to: p,
                    color: gear.color,
                    width: inner_width,
                    dashed: false,
                });
            }
            ring_prev = Some(p);
        }
        for k in 0..gear.spokes {
            let a = gear.angle + std::f32::consts::TAU * k as f32 / gear.spokes as f32;
            let from = point(a + std::f32::consts::PI, inner_radius);
            let to = point(a, inner_radius);
            scene.lines.push(Line {
                from,
                to,
                color: gear.color,
                width: inner_width,
                dashed: false,
            });
        }
    }
    scene.spheres.push(Sphere {
        center: gear.center,
        radius: hub_radius,
        color: gear.color,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Signed angular step between two wrapped angles.
    fn step_between(from: f32, to: f32) -> f32 {
        let mut delta = to - from;
        while delta > std::f32::consts::PI {
            delta -= std::f32::consts::TAU;
        }
        while delta < -std::f32::consts::PI {
            delta += std::f32::consts::TAU;
        }
        delta
    }

    #[test]
    fn gear_ratios_and_speeds_match_the_lesson_numbers() {
        assert_eq!(GEARBOX_DRIVEN_TEETH, 32);
        assert_eq!(GEARBOX_DRIVE_TEETH, 16);
        assert_eq!(
            f64::from(GEARBOX_DRIVEN_TEETH) / f64::from(GEARBOX_DRIVE_TEETH),
            GEARBOX_RATIO
        );
        assert_eq!(GEARBOX_RATIO, 2.0);
        assert_eq!(TRANSFER_RATIO, 1.0);
        assert_eq!(FINAL_DRIVE_RING_TEETH, 20);
        assert_eq!(FINAL_DRIVE_PINION_TEETH, 8);
        assert_eq!(
            f64::from(FINAL_DRIVE_RING_TEETH) / f64::from(FINAL_DRIVE_PINION_TEETH),
            FINAL_DRIVE_RATIO
        );
        assert_eq!(FINAL_DRIVE_RATIO, 2.5);
        assert_eq!(TOTAL_RATIO, 5.0);
        assert_eq!(ENGINE_RPM, 1500.0);
        assert_eq!(WHEEL_RPM, 300.0);
        assert_eq!(TORQUE_MULTIPLIER, 5.0);
        assert_eq!(TURN_OUTER_RPM, 360.0);
        assert_eq!(TURN_INNER_RPM, 240.0);
        assert_eq!((TURN_OUTER_RPM + TURN_INNER_RPM) * 0.5, WHEEL_RPM);
        assert_eq!(WHEEL_VISUAL_OMEGA, ENGINE_VISUAL_OMEGA / 5.0);
        assert_eq!(WHEEL_VISUAL_OMEGA, 3.6);
    }

    #[test]
    fn wheel_speeds_differ_by_side_only_while_turning() {
        let rpm = |turning: bool, side: WheelSide| WHEEL_RPM * side.factor(turning);
        for side in WheelSide::ALL {
            assert_eq!(side.factor(false), 1.0);
            assert_eq!(rpm(false, side), 300.0);
        }
        assert_eq!(WheelSide::Right.factor(true), 1.2);
        assert_eq!(WheelSide::Left.factor(true), 0.8);
        assert_eq!(rpm(true, WheelSide::Right), TURN_OUTER_RPM);
        assert_eq!(rpm(true, WheelSide::Left), TURN_INNER_RPM);
        assert_eq!(rpm(true, WheelSide::Right), 360.0);
        assert_eq!(rpm(true, WheelSide::Left), 240.0);
        assert_eq!(WheelSide::Left.sign(), 1.0);
        assert_eq!(WheelSide::Right.sign(), -1.0);
        // The two turning wheel speeds differ by 1.5× and average 300 rpm.
        let ratio = rpm(true, WheelSide::Right) / rpm(true, WheelSide::Left);
        assert!((ratio - 1.5).abs() < 1e-12);
        let mean = 0.5 * (rpm(true, WheelSide::Right) + rpm(true, WheelSide::Left));
        assert!((mean - WHEEL_RPM).abs() < 1e-12);
    }

    #[test]
    fn meshing_gears_turn_opposite_at_the_tooth_ratio() {
        let t0 = 0.0_f64;
        let t1 = 0.01_f64;
        let input_step = step_between(gearbox_input_angle(t0), gearbox_input_angle(t1));
        let output_step = step_between(gearbox_output_angle(t0), gearbox_output_angle(t1));
        // 18 rad/s vs −9 rad/s.
        assert!((input_step - 0.18).abs() < 1e-4, "input step {input_step}");
        assert!(
            (output_step + 0.09).abs() < 1e-4,
            "output step {output_step}"
        );
        assert!(
            input_step > 0.0 && output_step < 0.0,
            "meshing gears reverse"
        );
        assert!((input_step / -output_step - 2.0).abs() < 1e-3);
        // Transfer case: 1:1 and opposite.
        let transfer_in = step_between(transfer_input_angle(t0), transfer_input_angle(t0 + 0.01));
        let transfer_out =
            step_between(transfer_output_angle(t0), transfer_output_angle(t0 + 0.01));
        assert!((transfer_in + 0.09).abs() < 1e-4);
        assert!((transfer_out - 0.09).abs() < 1e-4);
        assert!(transfer_in * transfer_out < 0.0, "1:1 gears reverse");
        // The front pinion rides on the gearbox output.
        assert_eq!(
            front_pinion_angle(t1),
            gearbox_output_angle(t1),
            "front pinion = gearbox output"
        );
        // The wheel (carrier) turns at exactly engine / 5.
        let wheel_step = step_between(carrier_angle(t0), carrier_angle(t0 + 0.01));
        assert!((wheel_step - 0.036).abs() < 1e-4, "wheel step {wheel_step}");
        assert!((input_step / wheel_step - 5.0).abs() < 1e-3);
    }

    #[test]
    fn driveshaft_and_rear_pinion_follow_the_layout_path() {
        let t0 = 0.0_f64;
        let t1 = 0.01_f64;
        let rwd_rear = step_between(
            rear_pinion_angle(t0, Layout::Rwd),
            rear_pinion_angle(t1, Layout::Rwd),
        );
        let awd_rear = step_between(
            rear_pinion_angle(t0, Layout::Awd),
            rear_pinion_angle(t1, Layout::Awd),
        );
        assert!((rwd_rear + 0.09).abs() < 1e-4, "RWD rear pinion {rwd_rear}");
        assert!((awd_rear - 0.09).abs() < 1e-4, "AWD rear pinion {awd_rear}");
        // Driveshaft rides with the rear pinion in both driven layouts.
        for layout in [Layout::Rwd, Layout::Awd] {
            assert_eq!(driveshaft_angle(t1, layout), rear_pinion_angle(t1, layout));
            let shaft_step =
                step_between(driveshaft_angle(t0, layout), driveshaft_angle(t1, layout));
            // 9 rad/s is half the engine's 18 rad/s (gearbox 2:1).
            assert!((shaft_step.abs() - 0.09).abs() < 1e-4);
        }
    }

    #[test]
    fn turning_angles_show_the_differential_speed_split() {
        let t = 0.5_f64;
        let base = carrier_angle(t);
        let right = wheel_angle(t, true, WheelSide::Right);
        let left = wheel_angle(t, true, WheelSide::Left);
        assert!((right - base * 1.2).abs() < 1e-4, "outer {right} vs {base}");
        assert!((left - base * 0.8).abs() < 1e-4, "inner {left} vs {base}");
        assert!(right > base && base > left);
        // Straight: both sides and the carrier advance together.
        for side in WheelSide::ALL {
            assert!((wheel_angle(t, false, side) - base).abs() < 1e-5);
            assert_eq!(side_gear_angle(t, false, side), wheel_angle(t, false, side));
        }
        assert_eq!(side_gear_angle(t, true, WheelSide::Right), right);
        assert_eq!(side_gear_angle(t, true, WheelSide::Left), left);
        // Spider gears are stationary relative to the carrier when straight
        // and spin at half the left/right difference when turning.
        assert_eq!(spider_spin_angle(t, false), 0.0);
        let spin = spider_spin_angle(0.5, true);
        let expected = 0.5 * 0.5 * (1.2 - 0.8) * WHEEL_VISUAL_OMEGA as f32;
        assert!((spin - expected).abs() < 1e-4, "spider spin {spin}");
        assert!(spin > 0.0);
    }

    #[test]
    fn angles_stay_finite_for_non_finite_and_huge_time() {
        for time in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, f64::MAX] {
            assert_eq!(safe_time(time), if time.is_finite() { time } else { 0.0 });
            for layout in [Layout::Fwd, Layout::Rwd, Layout::Awd] {
                for angle in [
                    engine_angle(time),
                    gearbox_input_angle(time),
                    gearbox_output_angle(time),
                    transfer_input_angle(time),
                    transfer_output_angle(time),
                    front_pinion_angle(time),
                    rear_pinion_angle(time, layout),
                    driveshaft_angle(time, layout),
                    carrier_angle(time),
                    wheel_angle(time, true, WheelSide::Left),
                    wheel_angle(time, true, WheelSide::Right),
                    spider_spin_angle(time, true),
                ] {
                    assert!(angle.is_finite(), "non-finite angle for t={time}");
                    assert!((0.0..std::f32::consts::TAU + 1e-4).contains(&angle));
                }
            }
        }
        // Non-finite time falls back to t = 0 (all angles 0).
        assert_eq!(gearbox_input_angle(f64::NAN), 0.0);
        assert_eq!(wheel_angle(f64::INFINITY, true, WheelSide::Right), 0.0);
        // Huge finite time still gives a finite wrapped angle; an overflowing
        // product (18 × f64::MAX = inf) falls back to 0.
        assert!(gearbox_input_angle(1e300).is_finite());
        assert_eq!(gearbox_input_angle(f64::MAX), 0.0);
    }

    #[test]
    fn rotate_about_spins_offsets_and_push_gear_rotates() {
        // A top point rotating about +y moves toward the front (+x).
        let top = Vec3::new(0.0, 0.0, 1.0);
        let quarter = rotate_about(top, Vec3::new(0.0, 1.0, 0.0), std::f32::consts::FRAC_PI_2);
        assert!((quarter - Vec3::new(1.0, 0.0, 0.0)).length() < 1e-5);
        // About +x, +y moves toward +z.
        let side = rotate_about(
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            std::f32::consts::FRAC_PI_2,
        );
        assert!((side - Vec3::new(0.0, 0.0, 1.0)).length() < 1e-5);
        // Degenerate axis falls back to +x.
        let fallback = rotate_about(
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::ZERO,
            std::f32::consts::FRAC_PI_2,
        );
        assert!((fallback - Vec3::new(0.0, 0.0, 1.0)).length() < 1e-5);

        let gear_scene = |angle: f32| {
            let mut scene = Scene3D::default();
            push_gear(
                &mut scene,
                Gear {
                    center: Vec3::new(1.0, 2.0, 3.0),
                    u: PLANE_AXIS_X.0,
                    v: PLANE_AXIS_X.1,
                    radius: 0.5,
                    teeth: 16,
                    tooth_depth: 0.08,
                    angle,
                    color: Rgba::rgb(250, 204, 21),
                    width: 0.07,
                    spokes: 3,
                },
            );
            scene
        };
        let at_zero = gear_scene(0.0);
        let at_quarter = gear_scene(std::f32::consts::FRAC_PI_2);
        assert_ne!(at_zero.lines, at_quarter.lines);
        // Outline = 4 lines per tooth, plus 12 inner-ring segments + 3 spoke
        // bars; one hub sphere.
        assert_eq!(at_zero.lines.len(), 16 * 4 + 12 + 3);
        assert_eq!(at_zero.spheres.len(), 1);
        assert_eq!(at_zero.spheres[0].center, Vec3::new(1.0, 2.0, 3.0));
        for line in &at_zero.lines {
            assert!(line.from.is_finite() && line.to.is_finite());
            let reach = (line.from - Vec3::new(1.0, 2.0, 3.0)).length();
            assert!(reach <= 0.5 + 1e-4, "tooth tip exceeds radius: {reach}");
        }
        // Small gears keep only the outline and hub.
        let mut small = Scene3D::default();
        push_gear(
            &mut small,
            Gear {
                center: Vec3::ZERO,
                u: PLANE_AXIS_X.0,
                v: PLANE_AXIS_X.1,
                radius: 0.18,
                teeth: 8,
                tooth_depth: 0.05,
                angle: 0.0,
                color: Rgba::rgb(165, 243, 252),
                width: 0.05,
                spokes: 2,
            },
        );
        assert_eq!(small.lines.len(), 8 * 4);
        assert_eq!(small.spheres.len(), 1);
        // Invalid input draws nothing.
        let mut invalid = Scene3D::default();
        push_gear(
            &mut invalid,
            Gear {
                center: Vec3::new(f32::NAN, 0.0, 0.0),
                u: PLANE_AXIS_X.0,
                v: PLANE_AXIS_X.1,
                radius: 0.5,
                teeth: 16,
                tooth_depth: 0.08,
                angle: 0.0,
                color: Rgba::rgb(0, 0, 0),
                width: 0.05,
                spokes: 0,
            },
        );
        assert!(invalid.lines.is_empty() && invalid.spheres.is_empty());
    }
}
