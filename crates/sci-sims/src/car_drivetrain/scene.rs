//! Main 3D scene of the car drivetrain simulation.
//!
//! The car is laid out along x (front = +x, rear = −x), lateral y (left = +y,
//! right = −y) and vertical z (z = 0 is the road). A schematic cutaway shows:
//! - the front engine block at (+4.2, 0, 1.4) with a rotating crank and a
//!   bobbing piston;
//! - the gearbox at x = 2.0 with two meshing spur gears, 16 teeth (input,
//!   18 rad/s) and 32 teeth (output, −9 rad/s, opposite direction);
//! - the front differential at x = +3.4: 20-tooth ring gear, 8-tooth bevel
//!   pinion, two side gears and two spider gears on the axle (y axis);
//! - in AWD the transfer case at x = 1.15 with two equal 10-tooth gears (1:1,
//!   opposite directions);
//! - in RWD/AWD a driveshaft along the centreline to the rear differential at
//!   x = −3.4 and the rear half shafts;
//! - four spoked wheels at axles ±3.4 and track ±2.6: driven wheels bright
//!   cyan, passive wheels (FWD rear / RWD front) dim grey.
//!
//! Everything is a pure function of the model state (`time`, `layout`,
//! `turning`).

use crate::car_drivetrain::gear::{self, Gear, PLANE_AXIS_X, PLANE_AXIS_Y, WheelSide};
use crate::car_drivetrain::{CarDrivetrainSim, Layout};
use sci_core::{Label, Line, Polygon, Rgba, Scene3D, Shadow, Sphere, Vec3};

// ---- 位置（钉死尺寸） ----
/// Front axle x coordinate.
pub(crate) const FRONT_AXLE_X: f32 = 3.4;
/// Rear axle x coordinate.
pub(crate) const REAR_AXLE_X: f32 = -3.4;
/// Half track: wheel centres sit at y = ±2.6.
pub(crate) const TRACK_HALF: f32 = 2.6;
/// Wheel radius (wheel centres at z = `AXLE_Z`, so tyres touch z = 0).
pub(crate) const WHEEL_RADIUS: f32 = 1.0;
/// Height of the axles, wheel centres and driveshaft centreline.
pub(crate) const AXLE_Z: f32 = 1.0;
/// Engine block centre (`near (+4.2, 0, 1.2)` — just ahead of the front axle).
pub(crate) const ENGINE_CENTER: Vec3 = Vec3::new(4.4, 0.0, 1.35);
/// Gearbox x coordinate.
pub(crate) const GEARBOX_X: f32 = 2.0;
/// Gearbox output (32T) gear height: on the main shaft / axle height.
pub(crate) const GEARBOX_OUTPUT_Z: f32 = AXLE_Z;
/// Gearbox input (16T) gear height: above the output gear so the two mesh.
pub(crate) const GEARBOX_INPUT_Z: f32 = 1.74;
/// Gearbox input (16T) gear outer radius.
pub(crate) const GEARBOX_INPUT_RADIUS: f32 = 0.27;
/// Gearbox output (32T) gear outer radius (2× the input, as 32:16).
pub(crate) const GEARBOX_OUTPUT_RADIUS: f32 = 0.54;
/// Transfer case x coordinate (AWD only).
pub(crate) const TRANSFER_X: f32 = 1.15;
/// Transfer case input gear lateral offset (+y, far side) so the output gear
/// sits on the driveshaft centreline.
pub(crate) const TRANSFER_INPUT_Y: f32 = 0.56;
/// Transfer case gear outer radius (both 10-tooth gears, 1:1).
pub(crate) const TRANSFER_GEAR_RADIUS: f32 = 0.30;
/// Final-drive ring gear outer radius (20 teeth).
pub(crate) const RING_GEAR_RADIUS: f32 = 0.42;
/// Final-drive pinion outer radius (8 teeth).
pub(crate) const PINION_RADIUS: f32 = 0.18;
/// Pinion offset behind/in front of the ring gear centre.
pub(crate) const PINION_OFFSET: f32 = 0.44;
/// Front differential pinion x coordinate.
pub(crate) const FRONT_PINION_X: f32 = FRONT_AXLE_X - PINION_OFFSET;
/// Rear differential pinion x coordinate.
pub(crate) const REAR_PINION_X: f32 = REAR_AXLE_X + PINION_OFFSET;
/// Differential side gear radius (8 teeth, on the axle).
const SIDE_GEAR_RADIUS: f32 = 0.24;
/// Differential side gear lateral offset from the axle centre.
const SIDE_GEAR_OFFSET: f32 = 0.24;
/// Differential spider gear radius (8 teeth, carried around the axle).
const SPIDER_GEAR_RADIUS: f32 = 0.22;
/// Radial distance of the spider gear centres from the axle.
const SPIDER_ORBIT_RADIUS: f32 = 0.24;

/// Distance from a wheel centre to the rotating valve mark sphere.
pub(crate) const VALVE_RADIUS: f32 = 0.80;
/// Angular lead of the valve mark ahead of the spoke pattern.
pub(crate) const VALVE_ANGLE_OFFSET: f32 = 0.5;
/// Radius of the highlight ring around driven wheels while turning.
const TURN_RING_RADIUS: f32 = 1.20;

// ---- 配色 ----
/// Label text (light, readable on the dark canvas).
pub(crate) const COLOR_LABEL: Rgba = Rgba::rgb(241, 245, 249);
/// Engine block (warm orange).
pub(crate) const COLOR_ENGINE: Rgba = Rgba::rgb(249, 115, 22);
/// Darker engine accents: oil pan, crank hub, connecting rod.
pub(crate) const COLOR_ENGINE_DARK: Rgba = Rgba::rgb(194, 65, 12);
/// Bright engine accents: crank arm, crank pin, piston.
pub(crate) const COLOR_ENGINE_CRANK: Rgba = Rgba::rgb(253, 186, 116);
/// Gearbox casing wireframe.
pub(crate) const COLOR_GEARBOX_CASE: Rgba = Rgba::with_alpha(250, 204, 21, 120);
/// Gearbox input gear, 16 teeth (light yellow).
pub(crate) const COLOR_GEAR_INPUT: Rgba = Rgba::rgb(253, 224, 71);
/// Gearbox output gear, 32 teeth (amber).
pub(crate) const COLOR_GEAR_OUTPUT: Rgba = Rgba::rgb(245, 158, 11);
/// Transfer case casing wireframe.
pub(crate) const COLOR_TRANSFER_CASE: Rgba = Rgba::with_alpha(192, 132, 252, 130);
/// Transfer case input gear (violet).
pub(crate) const COLOR_TRANSFER_INPUT: Rgba = Rgba::rgb(192, 132, 252);
/// Transfer case output gear (light violet).
pub(crate) const COLOR_TRANSFER_OUTPUT: Rgba = Rgba::rgb(216, 180, 254);
/// Short link from the gearbox output into the transfer case.
pub(crate) const COLOR_TRANSFER_SHAFT: Rgba = Rgba::rgb(233, 213, 255);
/// Driveshaft main bar (green).
pub(crate) const COLOR_DRIVESHAFT: Rgba = Rgba::rgb(74, 222, 128);
/// Driveshaft rotating stripes.
pub(crate) const COLOR_DRIVESHAFT_STRIPE: Rgba = Rgba::rgb(187, 247, 208);
/// Driveshaft couplings.
pub(crate) const COLOR_DRIVESHAFT_COUPLING: Rgba = Rgba::rgb(134, 239, 172);
/// Differential housing (translucent cyan ball).
pub(crate) const COLOR_DIFF_HOUSING: Rgba = Rgba::with_alpha(34, 211, 238, 50);
/// Final-drive ring gear (cyan).
pub(crate) const COLOR_RING_GEAR: Rgba = Rgba::rgb(34, 211, 238);
/// Final-drive bevel pinion (pale cyan).
pub(crate) const COLOR_PINION: Rgba = Rgba::rgb(165, 243, 252);
/// Differential side gears (sky blue).
pub(crate) const COLOR_SIDE_GEAR: Rgba = Rgba::rgb(56, 189, 248);
/// Differential spider (planet) gears (yellow).
pub(crate) const COLOR_SPIDER_GEAR: Rgba = Rgba::rgb(250, 204, 21);
/// Half shafts (deep sky blue, distinct from the side gears and driven wheels).
pub(crate) const COLOR_HALF_SHAFT: Rgba = Rgba::rgb(14, 165, 233);
/// Half shaft rotating stripes / coupling spheres.
pub(crate) const COLOR_HALF_SHAFT_STRIPE: Rgba = Rgba::rgb(224, 242, 254);
/// Driven wheel tyre ring (bright cyan).
pub(crate) const COLOR_WHEEL_DRIVEN: Rgba = Rgba::rgb(56, 189, 248);
/// Driven wheel rim and hub.
pub(crate) const COLOR_WHEEL_DRIVEN_RIM: Rgba = Rgba::rgb(125, 211, 252);
/// Driven wheel spokes and valve mark.
pub(crate) const COLOR_WHEEL_DRIVEN_SPOKE: Rgba = Rgba::rgb(240, 249, 255);
/// Passive wheel tyre ring (dim slate grey).
pub(crate) const COLOR_WHEEL_PASSIVE: Rgba = Rgba::rgb(100, 116, 139);
/// Passive wheel rim and hub.
pub(crate) const COLOR_WHEEL_PASSIVE_RIM: Rgba = Rgba::rgb(148, 163, 184);
/// Passive wheel spokes and valve mark.
pub(crate) const COLOR_WHEEL_PASSIVE_SPOKE: Rgba = Rgba::rgb(203, 213, 225);
/// Chassis rails.
pub(crate) const COLOR_CHASSIS: Rgba = Rgba::with_alpha(148, 163, 184, 110);
/// Outer (right) driven wheel highlight while turning (pink).
pub(crate) const COLOR_TURN_OUTER: Rgba = Rgba::rgb(251, 113, 133);
/// Inner (left) driven wheel highlight while turning (blue).
pub(crate) const COLOR_TURN_INNER: Rgba = Rgba::rgb(96, 165, 250);

// ---- 标签文案（钉死） ----
pub(crate) const TITLE_TEXT: &str = "汽车传动系统 (car drivetrain)";
pub(crate) const LABEL_ENGINE: &str = "发动机 (engine)";
pub(crate) const LABEL_GEARBOX: &str = "变速箱 (gearbox)";
pub(crate) const LABEL_FRONT_DIFF: &str = "前差速器 (front differential)";
pub(crate) const LABEL_REAR_DIFF: &str = "后差速器 (rear differential)";
pub(crate) const LABEL_TRANSFER: &str = "分动箱 (transfer case)";
pub(crate) const LABEL_DRIVESHAFT: &str = "传动轴 (driveshaft)";
pub(crate) const LABEL_FRONT_WHEELS: &str = "前轮 (front wheels)";
pub(crate) const LABEL_REAR_WHEELS: &str = "后轮 (rear wheels)";
pub(crate) const LABEL_PASSIVE: &str = "从动轮 (passive)";
pub(crate) const LABEL_TURN_OUTER: &str = "外侧轮 360 rpm (outer)";
pub(crate) const LABEL_TURN_INNER: &str = "内侧轮 240 rpm (inner)";

/// Title font size.
const TITLE_SIZE: f32 = 12.0;
/// Component label font size.
const LABEL_SIZE: f32 = 8.0;

// ---- 标签锚点 ----
// Tuned for the default view (yaw 0.66, pitch 0.52, distance 38) so the labels
// ring the car without overlapping each other or the main parts.
const ANCHOR_TITLE: Vec3 = Vec3::new(0.0, 0.0, 5.9);
const ANCHOR_ENGINE: Vec3 = Vec3::new(6.31, 0.98, 1.1);
const ANCHOR_GEARBOX: Vec3 = Vec3::new(3.63, 3.03, 4.74);
const ANCHOR_FRONT_DIFF: Vec3 = Vec3::new(4.67, 2.7, 4.14);
const ANCHOR_REAR_DIFF: Vec3 = Vec3::new(-4.35, -0.21, 3.42);
const ANCHOR_TRANSFER: Vec3 = Vec3::new(1.15, -6.5, -1.5);
const ANCHOR_DRIVESHAFT: Vec3 = Vec3::new(-0.6, -7.0, -1.0);
const ANCHOR_FRONT_WHEELS: Vec3 = Vec3::new(6.73, -1.33, 0.34);
const ANCHOR_REAR_WHEELS: Vec3 = Vec3::new(-3.74, -2.23, 3.32);
/// Near-side slot shared by "从动轮 (passive)" (RWD) and "外侧轮" (front turn).
const ANCHOR_FRONT_NEAR: Vec3 = Vec3::new(4.3, -4.09, 0.22);
/// Near-side slot shared by "从动轮 (passive)" (FWD) and "外侧轮" (rear turn).
const ANCHOR_REAR_NEAR: Vec3 = Vec3::new(-2.5, -3.92, 0.02);
const ANCHOR_TURN_INNER_FRONT: Vec3 = Vec3::new(6.25, 4.82, 2.34);
const ANCHOR_TURN_INNER_REAR: Vec3 = Vec3::new(-1.63, 4.96, 2.94);

/// Centre of the wheel at `axle_x` on `side`.
pub(crate) fn wheel_center(axle_x: f32, side: WheelSide) -> Vec3 {
    Vec3::new(axle_x, side.sign() * TRACK_HALF, AXLE_Z)
}

/// Point on a wheel circle: `radius` from `center` at rotation `angle`
/// (top at angle 0, moving toward +x as the angle grows — forward rolling).
fn wheel_point(center: Vec3, angle: f32, radius: f32) -> Vec3 {
    center + Vec3::new(radius * angle.sin(), 0.0, radius * angle.cos())
}

fn push_line(scene: &mut Scene3D, from: Vec3, to: Vec3, color: Rgba, width: f32) {
    scene.lines.push(Line {
        from,
        to,
        color,
        width,
        dashed: false,
    });
}

fn push_sphere(scene: &mut Scene3D, center: Vec3, radius: f32, color: Rgba) {
    scene.spheres.push(Sphere {
        center,
        radius,
        color,
    });
}

fn push_label(scene: &mut Scene3D, at: Vec3, text: &'static str, size: f32) {
    scene.labels.push(Label {
        at,
        text,
        color: COLOR_LABEL,
        size,
    });
}

/// Wireframe box (12 edges) used for the gearbox and transfer case casings.
fn push_wire_box(scene: &mut Scene3D, center: Vec3, half: Vec3, color: Rgba, width: f32) {
    for sy in [-1.0_f32, 1.0] {
        for sz in [-1.0_f32, 1.0] {
            push_line(
                scene,
                center + Vec3::new(-half.x, sy * half.y, sz * half.z),
                center + Vec3::new(half.x, sy * half.y, sz * half.z),
                color,
                width,
            );
        }
    }
    for sx in [-1.0_f32, 1.0] {
        for sz in [-1.0_f32, 1.0] {
            push_line(
                scene,
                center + Vec3::new(sx * half.x, -half.y, sz * half.z),
                center + Vec3::new(sx * half.x, half.y, sz * half.z),
                color,
                width,
            );
        }
    }
    for sx in [-1.0_f32, 1.0] {
        for sy in [-1.0_f32, 1.0] {
            push_line(
                scene,
                center + Vec3::new(sx * half.x, sy * half.y, -half.z),
                center + Vec3::new(sx * half.x, sy * half.y, half.z),
                color,
                width,
            );
        }
    }
}

/// Circle in the wheel plane (xz) centred at `center`.
fn push_wheel_ring(
    scene: &mut Scene3D,
    center: Vec3,
    radius: f32,
    segments: usize,
    color: Rgba,
    width: f32,
) {
    let mut previous: Option<Vec3> = None;
    for i in 0..=segments {
        let angle = std::f32::consts::TAU * i as f32 / segments as f32;
        let point = wheel_point(center, angle, radius);
        if let Some(from) = previous {
            push_line(scene, from, point, color, width);
        }
        previous = Some(point);
    }
}

/// Chassis rails (two long rails + four cross members) for context.
fn push_chassis(scene: &mut Scene3D) {
    let half_width = 1.45;
    let rail_z = 0.62;
    for y in [-half_width, half_width] {
        push_line(
            scene,
            Vec3::new(-4.3, y, rail_z),
            Vec3::new(4.3, y, rail_z),
            COLOR_CHASSIS,
            0.07,
        );
    }
    for x in [-4.3_f32, -1.3, 1.3, 4.3] {
        push_line(
            scene,
            Vec3::new(x, -half_width, rail_z),
            Vec3::new(x, half_width, rail_z),
            COLOR_CHASSIS,
            0.07,
        );
    }
}

/// Engine block with a rotating crank, connecting rod and bobbing piston.
/// The crank turns about the longitudinal x axis — the same axis as the
/// gearbox gears — and is drawn as a cutaway on the near side of the block.
fn push_engine(scene: &mut Scene3D, time: f64) {
    push_sphere(scene, ENGINE_CENTER, 0.42, COLOR_ENGINE);
    push_sphere(scene, Vec3::new(4.72, 0.0, 1.35), 0.32, COLOR_ENGINE);
    push_sphere(scene, Vec3::new(4.18, 0.0, 1.38), 0.24, COLOR_ENGINE);
    push_sphere(scene, Vec3::new(4.4, 0.0, 1.03), 0.28, COLOR_ENGINE_DARK);

    // Cutaway crank on the near side: hub at (4.4, −0.86, 1.35), arm in the
    // yz plane, piston sliding vertically above it.
    let theta = gear::engine_angle(time);
    let hub = Vec3::new(4.4, -0.86, 1.35);
    let pin = hub + Vec3::new(0.0, 0.22 * theta.cos(), 0.22 * theta.sin());
    let piston = Vec3::new(4.4, -0.86, 2.02 + 0.12 * theta.sin());
    push_line(
        scene,
        Vec3::new(4.4, -0.38, 1.35),
        hub,
        COLOR_ENGINE_DARK,
        0.10,
    );
    push_sphere(scene, hub, 0.12, COLOR_ENGINE_DARK);
    push_line(scene, hub, pin, COLOR_ENGINE_CRANK, 0.10);
    push_sphere(scene, pin, 0.09, COLOR_ENGINE_CRANK);
    push_line(scene, pin, piston, COLOR_ENGINE_DARK, 0.07);
    push_sphere(scene, piston, 0.13, COLOR_ENGINE_CRANK);
}

/// Gearbox: casing, crankshaft link and the meshing 16T / 32T spur gears.
fn push_gearbox(scene: &mut Scene3D, time: f64) {
    push_wire_box(
        scene,
        Vec3::new(GEARBOX_X, 0.0, 1.37),
        Vec3::new(0.50, 0.78, 0.90),
        COLOR_GEARBOX_CASE,
        0.07,
    );
    // Crankshaft link from the top of the engine to the 16T input gear.
    push_line(
        scene,
        Vec3::new(4.3, 0.0, GEARBOX_INPUT_Z),
        Vec3::new(GEARBOX_X, 0.0, GEARBOX_INPUT_Z),
        COLOR_ENGINE_CRANK,
        0.12,
    );
    // Input gear, 16 teeth: phase +π/16 aligns a bottom tooth tip with the
    // top valley of the 32T output gear.
    gear::push_gear(
        scene,
        Gear {
            center: Vec3::new(GEARBOX_X, 0.0, GEARBOX_INPUT_Z),
            u: PLANE_AXIS_X.0,
            v: PLANE_AXIS_X.1,
            radius: GEARBOX_INPUT_RADIUS,
            teeth: gear::GEARBOX_DRIVE_TEETH as usize,
            tooth_depth: 0.065,
            angle: gear::gearbox_input_angle(time) + (std::f32::consts::PI / 16.0),
            color: COLOR_GEAR_INPUT,
            width: 0.06,
            spokes: 3,
        },
    );
    // Output gear, 32 teeth: half speed, opposite direction.
    gear::push_gear(
        scene,
        Gear {
            center: Vec3::new(GEARBOX_X, 0.0, GEARBOX_OUTPUT_Z),
            u: PLANE_AXIS_X.0,
            v: PLANE_AXIS_X.1,
            radius: GEARBOX_OUTPUT_RADIUS,
            teeth: gear::GEARBOX_DRIVEN_TEETH as usize,
            tooth_depth: 0.09,
            angle: gear::gearbox_output_angle(time),
            color: COLOR_GEAR_OUTPUT,
            width: 0.075,
            spokes: 4,
        },
    );
}

/// Transfer case (AWD only): two equal 10-tooth gears, 1:1, opposite rotation,
/// plus the link from the gearbox output.
fn push_transfer_case(scene: &mut Scene3D, time: f64) {
    push_wire_box(
        scene,
        Vec3::new(TRANSFER_X, 0.28, AXLE_Z),
        Vec3::new(0.30, 0.62, 0.52),
        COLOR_TRANSFER_CASE,
        0.065,
    );
    // Link from the gearbox output gear into the transfer case input gear.
    push_line(
        scene,
        Vec3::new(GEARBOX_X, 0.0, AXLE_Z),
        Vec3::new(TRANSFER_X, TRANSFER_INPUT_Y, AXLE_Z),
        COLOR_TRANSFER_SHAFT,
        0.10,
    );
    // Input gear (violet) on the far side; phase +π/10 meshes with the output.
    gear::push_gear(
        scene,
        Gear {
            center: Vec3::new(TRANSFER_X, TRANSFER_INPUT_Y, AXLE_Z),
            u: PLANE_AXIS_X.0,
            v: PLANE_AXIS_X.1,
            radius: TRANSFER_GEAR_RADIUS,
            teeth: 10,
            tooth_depth: 0.06,
            angle: gear::transfer_input_angle(time) + (std::f32::consts::PI / 10.0),
            color: COLOR_TRANSFER_INPUT,
            width: 0.06,
            spokes: 3,
        },
    );
    // Output gear (light violet) on the driveshaft centreline.
    gear::push_gear(
        scene,
        Gear {
            center: Vec3::new(TRANSFER_X, 0.0, AXLE_Z),
            u: PLANE_AXIS_X.0,
            v: PLANE_AXIS_X.1,
            radius: TRANSFER_GEAR_RADIUS,
            teeth: 10,
            tooth_depth: 0.06,
            angle: gear::transfer_output_angle(time),
            color: COLOR_TRANSFER_OUTPUT,
            width: 0.06,
            spokes: 3,
        },
    );
}

/// Rotating half shaft along y at `(x, *, z)`, from `y_from` to `y_to`, with a
/// coupling near the differential, rotating stripes and a hub flange at the
/// wheel end.
pub(crate) fn push_half_shaft(
    scene: &mut Scene3D,
    x: f32,
    z: f32,
    y_from: f32,
    y_to: f32,
    angle: f32,
) {
    let sign = if y_to >= y_from { 1.0_f32 } else { -1.0_f32 };
    push_line(
        scene,
        Vec3::new(x, y_from, z),
        Vec3::new(x, y_to, z),
        COLOR_HALF_SHAFT,
        0.13,
    );
    let offset = gear::rotate_about(Vec3::new(0.085, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0), angle);
    let stripe_from = y_from + 0.10 * sign;
    let stripe_to = y_to - 0.12 * sign;
    for direction in [1.0_f32, -1.0] {
        let shift = offset * direction;
        push_line(
            scene,
            Vec3::new(x + shift.x, stripe_from, z + shift.z),
            Vec3::new(x + shift.x, stripe_to, z + shift.z),
            COLOR_HALF_SHAFT_STRIPE,
            0.055,
        );
    }
    push_sphere(
        scene,
        Vec3::new(x, y_from + 0.27 * sign, z),
        0.13,
        COLOR_HALF_SHAFT_STRIPE,
    );
    push_sphere(scene, Vec3::new(x, y_to, z), 0.14, COLOR_HALF_SHAFT_STRIPE);
}

/// Rotating driveshaft along the centreline (x axis) between `from_x` and
/// `to_x`, with rotating stripes and two couplings.
fn push_driveshaft(scene: &mut Scene3D, from_x: f32, to_x: f32, angle: f32) {
    let from = Vec3::new(from_x, 0.0, AXLE_Z);
    let to = Vec3::new(to_x, 0.0, AXLE_Z);
    push_line(scene, from, to, COLOR_DRIVESHAFT, 0.16);
    let offset = gear::rotate_about(Vec3::new(0.0, 0.11, 0.0), Vec3::new(1.0, 0.0, 0.0), angle);
    for direction in [1.0_f32, -1.0] {
        let shift = offset * direction;
        push_line(
            scene,
            from + shift,
            to + shift,
            COLOR_DRIVESHAFT_STRIPE,
            0.06,
        );
    }
    for fraction in [0.18_f32, 0.82] {
        push_sphere(
            scene,
            from + (to - from) * fraction,
            0.15,
            COLOR_DRIVESHAFT_COUPLING,
        );
    }
}

/// Differential at `axle_x`: translucent housing, 20-tooth ring gear (carrier
/// speed), 8-tooth bevel pinion at `pinion_x`, two side gears on the axle and
/// two spider gears orbiting with the carrier.
fn push_differential(
    scene: &mut Scene3D,
    axle_x: f32,
    pinion_x: f32,
    pinion_angle: f32,
    time: f64,
    turning: bool,
) {
    let center = Vec3::new(axle_x, 0.0, AXLE_Z);
    push_sphere(scene, center, 0.52, COLOR_DIFF_HOUSING);
    // Ring gear (20 teeth) in the xz plane, turning about the axle at the
    // carrier (average wheel) speed.
    gear::push_gear(
        scene,
        Gear {
            center,
            u: PLANE_AXIS_Y.0,
            v: PLANE_AXIS_Y.1,
            radius: RING_GEAR_RADIUS,
            teeth: gear::FINAL_DRIVE_RING_TEETH as usize,
            tooth_depth: 0.07,
            angle: gear::carrier_angle(time),
            color: COLOR_RING_GEAR,
            width: 0.07,
            spokes: 4,
        },
    );
    // Bevel pinion (8 teeth) perpendicular to the ring gear.
    gear::push_gear(
        scene,
        Gear {
            center: Vec3::new(pinion_x, 0.0, AXLE_Z),
            u: PLANE_AXIS_X.0,
            v: PLANE_AXIS_X.1,
            radius: PINION_RADIUS,
            teeth: gear::FINAL_DRIVE_PINION_TEETH as usize,
            tooth_depth: 0.05,
            angle: pinion_angle,
            color: COLOR_PINION,
            width: 0.05,
            spokes: 0,
        },
    );
    // Side gears follow the left and right wheels.
    for side in WheelSide::ALL {
        gear::push_gear(
            scene,
            Gear {
                center: Vec3::new(axle_x, side.sign() * SIDE_GEAR_OFFSET, AXLE_Z),
                u: PLANE_AXIS_Y.0,
                v: PLANE_AXIS_Y.1,
                radius: SIDE_GEAR_RADIUS,
                teeth: 8,
                tooth_depth: 0.045,
                angle: gear::side_gear_angle(time, turning, side),
                color: COLOR_SIDE_GEAR,
                width: 0.045,
                spokes: 0,
            },
        );
    }
    // Two spider gears orbit with the carrier; they only spin relative to the
    // carrier while turning (half the left/right speed difference).
    let carrier = gear::carrier_angle(time);
    let spin = gear::spider_spin_angle(time, turning);
    for (index, phase) in [0.0_f32, std::f32::consts::PI].into_iter().enumerate() {
        let direction = carrier + phase;
        let radial = Vec3::new(direction.sin(), 0.0, direction.cos());
        let tangent = Vec3::new(direction.cos(), 0.0, -direction.sin());
        let gear_phase = if index == 0 {
            0.0
        } else {
            std::f32::consts::FRAC_PI_8
        };
        gear::push_gear(
            scene,
            Gear {
                center: center + radial * SPIDER_ORBIT_RADIUS,
                u: Vec3::new(0.0, 1.0, 0.0),
                v: tangent,
                radius: SPIDER_GEAR_RADIUS,
                teeth: 8,
                tooth_depth: 0.04,
                angle: spin + gear_phase,
                color: COLOR_SPIDER_GEAR,
                width: 0.045,
                spokes: 0,
            },
        );
    }
}

/// Front drive path (FWD/AWD): short shaft from the gearbox output to the
/// front pinion, front differential and both front half shafts.
fn push_front_drive(scene: &mut Scene3D, time: f64, turning: bool) {
    // Shaft from the gearbox output gear (x = 2.0) to the front pinion
    // (same pale-cyan colour as the pinion so COLOR_HALF_SHAFT is reserved for
    // the two lateral half shafts at the axle).
    push_line(
        scene,
        Vec3::new(GEARBOX_X, 0.0, AXLE_Z),
        Vec3::new(FRONT_PINION_X, 0.0, AXLE_Z),
        COLOR_PINION,
        0.13,
    );
    push_differential(
        scene,
        FRONT_AXLE_X,
        FRONT_PINION_X,
        gear::front_pinion_angle(time),
        time,
        turning,
    );
    for side in WheelSide::ALL {
        push_half_shaft(
            scene,
            FRONT_AXLE_X,
            AXLE_Z,
            side.sign() * 0.42,
            side.sign() * (TRACK_HALF - 0.08),
            gear::wheel_angle(time, turning, side),
        );
    }
}

/// Rear drive path (RWD/AWD): driveshaft, rear differential and both rear half
/// shafts.
fn push_rear_drive(scene: &mut Scene3D, time: f64, turning: bool, layout: Layout) {
    let shaft_start = if layout.has_transfer_case() {
        TRANSFER_X
    } else {
        GEARBOX_X
    };
    push_driveshaft(
        scene,
        shaft_start,
        REAR_PINION_X,
        gear::driveshaft_angle(time, layout),
    );
    push_differential(
        scene,
        REAR_AXLE_X,
        REAR_PINION_X,
        gear::rear_pinion_angle(time, layout),
        time,
        turning,
    );
    for side in WheelSide::ALL {
        push_half_shaft(
            scene,
            REAR_AXLE_X,
            AXLE_Z,
            side.sign() * 0.42,
            side.sign() * (TRACK_HALF - 0.08),
            gear::wheel_angle(time, turning, side),
        );
    }
}

/// One spoked wheel. Driven wheels are bright cyan; passive wheels are dim
/// grey. While turning, driven wheels get an outer (pink) or inner (blue)
/// highlight ring with an arrow at the top pointing in the rolling direction.
fn push_wheel(
    scene: &mut Scene3D,
    axle_x: f32,
    side: WheelSide,
    driven: bool,
    angle: f32,
    turning: bool,
) {
    let center = wheel_center(axle_x, side);
    let (tire, rim, spoke) = if driven {
        (
            COLOR_WHEEL_DRIVEN,
            COLOR_WHEEL_DRIVEN_RIM,
            COLOR_WHEEL_DRIVEN_SPOKE,
        )
    } else {
        (
            COLOR_WHEEL_PASSIVE,
            COLOR_WHEEL_PASSIVE_RIM,
            COLOR_WHEEL_PASSIVE_SPOKE,
        )
    };
    // Tyre and rim rings.
    push_wheel_ring(
        scene,
        center,
        WHEEL_RADIUS,
        20,
        tire,
        if driven { 0.11 } else { 0.075 },
    );
    push_wheel_ring(scene, center, WHEEL_RADIUS * 0.62, 20, rim, 0.055);
    // Tread marks across the tyre width: make the rotation obvious.
    for k in 0..8 {
        let a = angle + std::f32::consts::TAU * k as f32 / 8.0;
        let p = wheel_point(center, a, WHEEL_RADIUS);
        push_line(
            scene,
            p + Vec3::new(0.0, -0.18, 0.0),
            p + Vec3::new(0.0, 0.18, 0.0),
            tire,
            0.075,
        );
    }
    // Three spoke diameters.
    for k in 0..3 {
        let a = angle + std::f32::consts::TAU * k as f32 / 3.0;
        let from = wheel_point(center, a + std::f32::consts::PI, WHEEL_RADIUS * 0.60);
        let to = wheel_point(center, a, WHEEL_RADIUS * 0.60);
        push_line(scene, from, to, spoke, 0.065);
    }
    // Hub and a valve-mark sphere that makes the wheel angle measurable.
    push_sphere(scene, center, 0.19, rim);
    push_sphere(
        scene,
        wheel_point(center, angle + VALVE_ANGLE_OFFSET, VALVE_RADIUS),
        0.085,
        spoke,
    );
    // Cornering highlight ring around driven wheels.
    if turning && driven {
        let highlight = if side == WheelSide::Right {
            COLOR_TURN_OUTER
        } else {
            COLOR_TURN_INNER
        };
        push_wheel_ring(scene, center, TURN_RING_RADIUS, 20, highlight, 0.075);
        let y = center.y;
        scene.polygons.push(Polygon {
            corners: vec![
                Vec3::new(center.x, y, center.z + 1.36),
                Vec3::new(center.x, y, center.z + 1.04),
                Vec3::new(center.x + 0.36, y, center.z + 1.20),
            ],
            color: highlight,
        });
    }
}

fn push_labels(sim: &CarDrivetrainSim, scene: &mut Scene3D) {
    let layout = sim.layout;
    push_label(scene, ANCHOR_TITLE, TITLE_TEXT, TITLE_SIZE);
    push_label(scene, ANCHOR_ENGINE, LABEL_ENGINE, LABEL_SIZE);
    push_label(scene, ANCHOR_GEARBOX, LABEL_GEARBOX, LABEL_SIZE);
    push_label(scene, ANCHOR_FRONT_WHEELS, LABEL_FRONT_WHEELS, LABEL_SIZE);
    push_label(scene, ANCHOR_REAR_WHEELS, LABEL_REAR_WHEELS, LABEL_SIZE);
    if layout.is_front_driven() {
        push_label(scene, ANCHOR_FRONT_DIFF, LABEL_FRONT_DIFF, LABEL_SIZE);
    }
    if layout.is_rear_driven() {
        push_label(scene, ANCHOR_REAR_DIFF, LABEL_REAR_DIFF, LABEL_SIZE);
    }
    if layout.has_transfer_case() {
        push_label(scene, ANCHOR_TRANSFER, LABEL_TRANSFER, LABEL_SIZE);
    }
    if layout.has_driveshaft() {
        push_label(scene, ANCHOR_DRIVESHAFT, LABEL_DRIVESHAFT, LABEL_SIZE);
    }
    match layout {
        Layout::Fwd => push_label(scene, ANCHOR_REAR_NEAR, LABEL_PASSIVE, LABEL_SIZE),
        Layout::Rwd => push_label(scene, ANCHOR_FRONT_NEAR, LABEL_PASSIVE, LABEL_SIZE),
        Layout::Awd => {}
    }
    if sim.turning {
        let (outer, inner) = if layout.is_front_driven() {
            (ANCHOR_FRONT_NEAR, ANCHOR_TURN_INNER_FRONT)
        } else {
            (ANCHOR_REAR_NEAR, ANCHOR_TURN_INNER_REAR)
        };
        push_label(scene, outer, LABEL_TURN_OUTER, LABEL_SIZE);
        push_label(scene, inner, LABEL_TURN_INNER, LABEL_SIZE);
    }
}

/// Fills the main 3D drivetrain scene (pure read of `sim`).
pub(crate) fn add_drivetrain_scene(sim: &CarDrivetrainSim, scene: &mut Scene3D) {
    let time = gear::safe_time(sim.time);
    let layout = sim.layout;
    let turning = sim.turning;
    // Contact shadows where the four tyres touch the road (z = 0).
    for axle_x in [FRONT_AXLE_X, REAR_AXLE_X] {
        for side in WheelSide::ALL {
            scene.shadows.push(Shadow {
                center: Vec3::new(axle_x, side.sign() * TRACK_HALF, 0.0),
                radius_x: 0.8,
                radius_y: 0.55,
                alpha: 90,
            });
        }
    }
    push_chassis(scene);
    push_engine(scene, time);
    push_gearbox(scene, time);
    if layout.has_transfer_case() {
        push_transfer_case(scene, time);
    }
    if layout.is_front_driven() {
        push_front_drive(scene, time, turning);
    }
    if layout.has_driveshaft() {
        push_rear_drive(scene, time, turning, layout);
    }
    for side in WheelSide::ALL {
        let angle = gear::wheel_angle(time, turning, side);
        push_wheel(
            scene,
            FRONT_AXLE_X,
            side,
            layout.is_front_driven(),
            angle,
            turning,
        );
        push_wheel(
            scene,
            REAR_AXLE_X,
            side,
            layout.is_rear_driven(),
            angle,
            turning,
        );
    }
    push_labels(sim, scene);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::car_drivetrain::CarDrivetrainSim;
    use crate::car_drivetrain::gear::{TURN_INNER_FACTOR, TURN_OUTER_FACTOR, WHEEL_VISUAL_OMEGA};
    use sci_core::Simulation;

    fn sim_for(layout: Layout, turning: bool) -> CarDrivetrainSim {
        let mut sim = CarDrivetrainSim::new();
        sim.reset(1);
        sim.layout = layout;
        sim.turning = turning;
        sim
    }

    fn scene_of(sim: &CarDrivetrainSim) -> Scene3D {
        let mut scene = Scene3D::default();
        add_drivetrain_scene(sim, &mut scene);
        scene
    }

    fn label_texts(scene: &Scene3D) -> Vec<&'static str> {
        scene.labels.iter().map(|l| l.text).collect()
    }

    fn count_color(scene: &Scene3D, color: Rgba) -> usize {
        scene.lines.iter().filter(|l| l.color == color).count()
            + scene.spheres.iter().filter(|s| s.color == color).count()
    }

    /// Valve spheres of the four wheels (coloured with the wheel's spoke
    /// colour), keyed by (axle_x, side).
    fn valve_sphere(scene: &Scene3D, axle_x: f32, side: WheelSide) -> Vec3 {
        let center = wheel_center(axle_x, side);
        let colors = [COLOR_WHEEL_DRIVEN_SPOKE, COLOR_WHEEL_PASSIVE_SPOKE];
        scene
            .spheres
            .iter()
            .filter(|s| colors.contains(&s.color) && (s.radius - 0.085).abs() < 1e-6)
            .map(|s| s.center)
            .min_by(|a, b| {
                (*a - center)
                    .length()
                    .partial_cmp(&(*b - center).length())
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .unwrap_or(Vec3::new(f32::NAN, f32::NAN, f32::NAN))
    }

    fn assert_scene_finite(scene: &Scene3D, context: &str) {
        for sphere in &scene.spheres {
            assert!(
                sphere.center.is_finite(),
                "{context}: 球心非有限 {:?}",
                sphere.center
            );
            assert!(
                sphere.radius.is_finite() && sphere.radius >= 0.0,
                "{context}: 球半径非有限 {}",
                sphere.radius
            );
        }
        for line in &scene.lines {
            assert!(
                line.from.is_finite() && line.to.is_finite(),
                "{context}: 线端点非有限 {:?} -> {:?}",
                line.from,
                line.to
            );
            assert!(
                line.width.is_finite() && line.width >= 0.0,
                "{context}: 线宽非有限 {}",
                line.width
            );
        }
        for polygon in &scene.polygons {
            assert!(polygon.corners.len() >= 3, "{context}: 多边形顶点不足");
            for corner in &polygon.corners {
                assert!(corner.is_finite(), "{context}: 多边形顶点非有限");
            }
        }
        for label in &scene.labels {
            assert!(
                label.at.is_finite(),
                "{context}: 标签锚点非有限 {:?}",
                label.at
            );
            assert!(
                label.size.is_finite() && label.size > 0.0,
                "{context}: 标签字号非有限 {}",
                label.size
            );
            assert!(!label.text.is_empty(), "{context}: 空标签");
        }
    }

    #[test]
    fn awd_scene_has_all_parts_labels_and_reasonable_primitive_count() {
        let sim = sim_for(Layout::Awd, false);
        let scene = scene_of(&sim);
        assert_scene_finite(&scene, "AWD default");
        // Four wheels, engine, gearbox, transfer case and both differentials.
        assert!(
            scene.spheres.len() < 500,
            "sphere count {}",
            scene.spheres.len()
        );
        assert!(scene.lines.len() < 1600, "line count {}", scene.lines.len());
        assert!(scene.spheres.len() > 30, "spheres {}", scene.spheres.len());

        // Engine block: warm spheres near (4.2, 0, ~1.2–1.4).
        let engine_spheres: Vec<&Sphere> = scene
            .spheres
            .iter()
            .filter(|s| s.color == COLOR_ENGINE)
            .collect();
        assert_eq!(engine_spheres.len(), 3);
        for sphere in &engine_spheres {
            assert!(
                (4.0..=4.8).contains(&sphere.center.x),
                "engine x {}",
                sphere.center.x
            );
            assert!(sphere.center.y.abs() < 0.01);
            assert!(
                (1.0..=1.5).contains(&sphere.center.z),
                "engine z {}",
                sphere.center.z
            );
        }
        // The block sits near (+4.2, 0, 1.2).
        assert!(
            engine_spheres
                .iter()
                .any(|s| (s.center - Vec3::new(4.2, 0.0, 1.2)).length() < 0.5)
        );
        assert!(scene.spheres.iter().any(|s| s.color == COLOR_ENGINE_DARK));
        assert!(scene.lines.iter().any(|l| l.color == COLOR_ENGINE_CRANK));

        // Gearbox: both gears present with the 2:1 radius ratio.
        assert!(scene.lines.iter().any(|l| l.color == COLOR_GEAR_INPUT));
        assert!(scene.lines.iter().any(|l| l.color == COLOR_GEAR_OUTPUT));
        assert!((GEARBOX_OUTPUT_RADIUS / GEARBOX_INPUT_RADIUS - 2.0).abs() < 1e-6);
        assert!((GEARBOX_INPUT_Z - GEARBOX_OUTPUT_Z - 0.74).abs() < 1e-6);

        // Transfer case: both 10-tooth gears, casing and link.
        assert!(count_color(&scene, COLOR_TRANSFER_INPUT) > 0);
        assert!(count_color(&scene, COLOR_TRANSFER_OUTPUT) > 0);
        assert!(count_color(&scene, COLOR_TRANSFER_SHAFT) > 0);
        assert!(count_color(&scene, COLOR_TRANSFER_CASE) > 0);

        // Driveshaft along x from the transfer case to the rear pinion.
        let shaft_lines: Vec<&Line> = scene
            .lines
            .iter()
            .filter(|l| l.color == COLOR_DRIVESHAFT)
            .collect();
        assert_eq!(shaft_lines.len(), 1);
        let shaft = shaft_lines[0];
        assert!((shaft.from.x - TRANSFER_X).abs() < 1e-6);
        assert!((shaft.to.x - REAR_PINION_X).abs() < 1e-6);
        assert!(shaft.from.y.abs() < 1e-6 && shaft.to.y.abs() < 1e-6);
        assert!((shaft.from.z - AXLE_Z).abs() < 1e-6);
        assert!(count_color(&scene, COLOR_DRIVESHAFT_STRIPE) > 0);
        assert!(count_color(&scene, COLOR_DRIVESHAFT_COUPLING) > 0);

        // Two ring gears (front x > 0 and rear x < 0) and two pinions.
        let ring_lines: Vec<&Line> = scene
            .lines
            .iter()
            .filter(|l| l.color == COLOR_RING_GEAR)
            .collect();
        assert!(ring_lines.iter().any(|l| l.from.x > 0.0 && l.to.x > 0.0));
        assert!(ring_lines.iter().any(|l| l.from.x < 0.0 && l.to.x < 0.0));
        let pinion_lines: Vec<&Line> = scene
            .lines
            .iter()
            .filter(|l| l.color == COLOR_PINION)
            .collect();
        assert!(pinion_lines.iter().any(|l| l.from.x > 0.0));
        assert!(pinion_lines.iter().any(|l| l.from.x < 0.0));
        // Front and rear half shafts at the two axle x coordinates.
        let half_shafts: Vec<&Line> = scene
            .lines
            .iter()
            .filter(|l| l.color == COLOR_HALF_SHAFT)
            .collect();
        assert!(
            half_shafts
                .iter()
                .any(|l| (l.from.x - FRONT_AXLE_X).abs() < 1e-3 && l.from.y > 0.0)
        );
        assert!(
            half_shafts
                .iter()
                .any(|l| (l.from.x - FRONT_AXLE_X).abs() < 1e-3 && l.from.y < 0.0)
        );
        assert!(
            half_shafts
                .iter()
                .any(|l| (l.from.x - REAR_AXLE_X).abs() < 1e-3 && l.from.y > 0.0)
        );
        assert!(
            half_shafts
                .iter()
                .any(|l| (l.from.x - REAR_AXLE_X).abs() < 1e-3 && l.from.y < 0.0)
        );
        // Side and spider gears in both differentials.
        assert!(count_color(&scene, COLOR_SIDE_GEAR) > 0);
        assert!(count_color(&scene, COLOR_SPIDER_GEAR) > 0);
        assert!(count_color(&scene, COLOR_DIFF_HOUSING) > 0);

        // All four wheels are driven in AWD: bright colours, no passive grey.
        assert!(count_color(&scene, COLOR_WHEEL_DRIVEN) > 0);
        assert_eq!(count_color(&scene, COLOR_WHEEL_PASSIVE), 0);
        assert_eq!(count_color(&scene, COLOR_WHEEL_PASSIVE_RIM), 0);
        assert_eq!(count_color(&scene, COLOR_WHEEL_PASSIVE_SPOKE), 0);

        // Labels.
        let texts = label_texts(&scene);
        for expected in [
            "汽车传动系统 (car drivetrain)",
            "发动机 (engine)",
            "变速箱 (gearbox)",
            "前差速器 (front differential)",
            "后差速器 (rear differential)",
            "分动箱 (transfer case)",
            "传动轴 (driveshaft)",
            "前轮 (front wheels)",
            "后轮 (rear wheels)",
        ] {
            assert!(texts.contains(&expected), "AWD missing label {expected}");
        }
        assert!(!texts.contains(&"从动轮 (passive)"));
        assert!(!texts.contains(&"外侧轮 360 rpm (outer)"));
        assert!(!texts.contains(&"内侧轮 240 rpm (inner)"));
        assert_eq!(texts.len(), 9);
        let title = scene
            .labels
            .iter()
            .find(|l| l.text == TITLE_TEXT)
            .expect("title");
        assert_eq!(title.size, TITLE_SIZE);
        assert_eq!(title.color, COLOR_LABEL);
        assert!(title.at.z > 4.0);
    }

    #[test]
    fn layouts_include_only_their_drive_components() {
        // FWD: no transfer case, driveshaft or rear differential.
        let fwd = scene_of(&sim_for(Layout::Fwd, false));
        assert_eq!(count_color(&fwd, COLOR_DRIVESHAFT), 0);
        assert_eq!(count_color(&fwd, COLOR_TRANSFER_INPUT), 0);
        assert_eq!(count_color(&fwd, COLOR_TRANSFER_OUTPUT), 0);
        assert_eq!(count_color(&fwd, COLOR_TRANSFER_SHAFT), 0);
        assert!(
            fwd.lines
                .iter()
                .filter(|l| l.color == COLOR_RING_GEAR)
                .all(|l| l.from.x > 0.0 && l.to.x > 0.0)
        );
        assert!(
            fwd.lines
                .iter()
                .filter(|l| l.color == COLOR_PINION)
                .all(|l| l.from.x > 0.0 && l.to.x > 0.0)
        );
        assert!(
            fwd.lines
                .iter()
                .filter(|l| l.color == COLOR_HALF_SHAFT)
                .all(|l| (l.from.x - FRONT_AXLE_X).abs() < 1e-3)
        );
        let fwd_labels = label_texts(&fwd);
        assert!(fwd_labels.contains(&"前差速器 (front differential)"));
        assert!(fwd_labels.contains(&"从动轮 (passive)"));
        assert!(!fwd_labels.contains(&"分动箱 (transfer case)"));
        assert!(!fwd_labels.contains(&"传动轴 (driveshaft)"));
        assert!(!fwd_labels.contains(&"后差速器 (rear differential)"));
        // Rear wheels passive, front wheels driven.
        let near_lines = |scene: &Scene3D, axle_x: f32, color: Rgba| -> usize {
            scene
                .lines
                .iter()
                .filter(|l| {
                    l.color == color
                        && (l.from.x - axle_x).abs() < 1.3
                        && (l.to.x - axle_x).abs() < 1.3
                })
                .count()
        };
        assert!(near_lines(&fwd, FRONT_AXLE_X, COLOR_WHEEL_DRIVEN) > 0);
        assert_eq!(near_lines(&fwd, REAR_AXLE_X, COLOR_WHEEL_DRIVEN), 0);
        assert!(near_lines(&fwd, REAR_AXLE_X, COLOR_WHEEL_PASSIVE) > 0);
        assert_eq!(near_lines(&fwd, FRONT_AXLE_X, COLOR_WHEEL_PASSIVE), 0);

        // RWD: driveshaft + rear differential, no front differential.
        let rwd = scene_of(&sim_for(Layout::Rwd, false));
        assert!(count_color(&rwd, COLOR_DRIVESHAFT) > 0);
        assert_eq!(count_color(&rwd, COLOR_TRANSFER_INPUT), 0);
        assert_eq!(count_color(&rwd, COLOR_TRANSFER_OUTPUT), 0);
        assert!(
            rwd.lines
                .iter()
                .filter(|l| l.color == COLOR_RING_GEAR)
                .all(|l| l.from.x < 0.0 && l.to.x < 0.0)
        );
        assert!(
            rwd.lines
                .iter()
                .filter(|l| l.color == COLOR_PINION)
                .all(|l| l.from.x < 0.0 && l.to.x < 0.0)
        );
        assert!(
            rwd.lines
                .iter()
                .filter(|l| l.color == COLOR_HALF_SHAFT)
                .all(|l| (l.from.x - REAR_AXLE_X).abs() < 1e-3)
        );
        // RWD driveshaft starts at the gearbox output.
        let rwd_shaft = rwd
            .lines
            .iter()
            .find(|l| l.color == COLOR_DRIVESHAFT)
            .expect("RWD driveshaft");
        assert!((rwd_shaft.from.x - GEARBOX_X).abs() < 1e-6);
        assert!((rwd_shaft.to.x - REAR_PINION_X).abs() < 1e-6);
        let rwd_labels = label_texts(&rwd);
        assert!(rwd_labels.contains(&"后差速器 (rear differential)"));
        assert!(rwd_labels.contains(&"传动轴 (driveshaft)"));
        assert!(rwd_labels.contains(&"从动轮 (passive)"));
        assert!(!rwd_labels.contains(&"前差速器 (front differential)"));
        assert!(!rwd_labels.contains(&"分动箱 (transfer case)"));
        assert!(near_lines(&rwd, REAR_AXLE_X, COLOR_WHEEL_DRIVEN) > 0);
        assert_eq!(near_lines(&rwd, FRONT_AXLE_X, COLOR_WHEEL_DRIVEN), 0);
        assert!(near_lines(&rwd, FRONT_AXLE_X, COLOR_WHEEL_PASSIVE) > 0);
        assert_eq!(near_lines(&rwd, REAR_AXLE_X, COLOR_WHEEL_PASSIVE), 0);

        // Scenes of the three layouts are all distinct.
        let awd = scene_of(&sim_for(Layout::Awd, false));
        assert_ne!(awd, fwd);
        assert_ne!(awd, rwd);
        assert_ne!(fwd, rwd);
    }

    #[test]
    fn wheels_sit_at_pinned_positions_and_rotate_with_time() {
        let mut sim = sim_for(Layout::Awd, false);
        let at_zero = scene_of(&sim);
        // Wheel centres: axles ±3.4, track ±2.6, height 1.0.
        assert_eq!(
            wheel_center(FRONT_AXLE_X, WheelSide::Left),
            Vec3::new(3.4, 2.6, 1.0)
        );
        assert_eq!(
            wheel_center(FRONT_AXLE_X, WheelSide::Right),
            Vec3::new(3.4, -2.6, 1.0)
        );
        assert_eq!(
            wheel_center(REAR_AXLE_X, WheelSide::Left),
            Vec3::new(-3.4, 2.6, 1.0)
        );
        assert_eq!(
            wheel_center(REAR_AXLE_X, WheelSide::Right),
            Vec3::new(-3.4, -2.6, 1.0)
        );
        // Tyre rings lie at radius 1.0 around each centre in the xz plane.
        for axle_x in [FRONT_AXLE_X, REAR_AXLE_X] {
            for side in WheelSide::ALL {
                let center = wheel_center(axle_x, side);
                let tyre: Vec<&Line> = at_zero
                    .lines
                    .iter()
                    .filter(|l| {
                        l.color == COLOR_WHEEL_DRIVEN
                            && (l.from - center).length() < WHEEL_RADIUS + 1e-3
                            && (l.to - center).length() < WHEEL_RADIUS + 1e-3
                            && ((l.from - center).length() - WHEEL_RADIUS).abs() < 1e-3
                    })
                    .collect();
                assert!(!tyre.is_empty(), "tyre ring at {center:?}");
            }
        }
        // At t = 0 the valve mark sits at the top (+z) plus the fixed offset.
        let valve0 = valve_sphere(&at_zero, FRONT_AXLE_X, WheelSide::Right);
        let expected0 = wheel_point(
            wheel_center(FRONT_AXLE_X, WheelSide::Right),
            VALVE_ANGLE_OFFSET,
            VALVE_RADIUS,
        );
        assert!(
            (valve0 - expected0).length() < 1e-4,
            "valve at t=0: {valve0:?}"
        );

        // Advance 0.25 s: wheel angle = 3.6 × 0.25 = 0.9 rad.
        sim.time = 0.25;
        let later = scene_of(&sim);
        let angle = (WHEEL_VISUAL_OMEGA * 0.25) as f32;
        for axle_x in [FRONT_AXLE_X, REAR_AXLE_X] {
            for side in WheelSide::ALL {
                let valve = valve_sphere(&later, axle_x, side);
                let expected = wheel_point(
                    wheel_center(axle_x, side),
                    angle + VALVE_ANGLE_OFFSET,
                    VALVE_RADIUS,
                );
                assert!(
                    (valve - expected).length() < 1e-4,
                    "wheel {axle_x}/{side:?} angle mismatch: {valve:?} vs {expected:?}"
                );
                let valve_before = valve_sphere(&at_zero, axle_x, side);
                assert!(
                    (valve - valve_before).length() > 0.5,
                    "wheel should visibly rotate"
                );
            }
        }
        // The tyre ring / spokes change too (not only the valve marker).
        assert_ne!(at_zero.lines, later.lines);
    }

    #[test]
    fn driving_gears_and_driveshaft_rotate_with_time() {
        let mut sim = sim_for(Layout::Awd, false);
        let t0 = scene_of(&sim);
        sim.time = 0.1;
        let t1 = scene_of(&sim);
        assert_ne!(t0.lines, t1.lines);

        // Driveshaft stripes rotate around the x axis.
        let stripes0: Vec<&Line> = t0
            .lines
            .iter()
            .filter(|l| l.color == COLOR_DRIVESHAFT_STRIPE)
            .collect();
        let stripes1: Vec<&Line> = t1
            .lines
            .iter()
            .filter(|l| l.color == COLOR_DRIVESHAFT_STRIPE)
            .collect();
        assert_eq!(stripes0.len(), 2);
        assert_eq!(stripes0.len(), stripes1.len());
        for (a, b) in stripes0.iter().zip(stripes1.iter()) {
            assert!(
                (a.from - b.from).length() > 1e-4,
                "driveshaft stripe should rotate"
            );
            // The stripe stays parallel to the shaft (constant y/z offset).
            assert!((a.from.y - a.to.y).abs() < 1e-6);
            assert!((a.from.z - a.to.z).abs() < 1e-6);
        }
        // Gearbox 16T input and 32T output outlines both change.
        let input_changed = t0
            .lines
            .iter()
            .filter(|l| l.color == COLOR_GEAR_INPUT)
            .zip(t1.lines.iter().filter(|l| l.color == COLOR_GEAR_INPUT))
            .any(|(a, b)| a != b);
        let output_changed = t0
            .lines
            .iter()
            .filter(|l| l.color == COLOR_GEAR_OUTPUT)
            .zip(t1.lines.iter().filter(|l| l.color == COLOR_GEAR_OUTPUT))
            .any(|(a, b)| a != b);
        assert!(input_changed && output_changed, "gearbox gears should turn");
        // Ring gears and pinions turn as well.
        let ring_changed = t0
            .lines
            .iter()
            .filter(|l| l.color == COLOR_RING_GEAR)
            .zip(t1.lines.iter().filter(|l| l.color == COLOR_RING_GEAR))
            .any(|(a, b)| a != b);
        assert!(ring_changed, "ring gears should turn");

        // FWD has no driveshaft at all, so no driveshaft stripes exist; in RWD
        // and AWD they rotate.
        let mut fwd = sim_for(Layout::Fwd, false);
        let f0 = scene_of(&fwd);
        assert_eq!(count_color(&f0, COLOR_DRIVESHAFT), 0);
        assert_eq!(count_color(&f0, COLOR_DRIVESHAFT_STRIPE), 0);
        fwd.time = 0.1;
        let f1 = scene_of(&fwd);
        assert_eq!(count_color(&f1, COLOR_DRIVESHAFT), 0);
        assert_eq!(count_color(&f1, COLOR_DRIVESHAFT_STRIPE), 0);
        let mut rwd = sim_for(Layout::Rwd, false);
        let r0 = scene_of(&rwd);
        rwd.time = 0.1;
        let r1 = scene_of(&rwd);
        let r_stripes0: Vec<&Line> = r0
            .lines
            .iter()
            .filter(|l| l.color == COLOR_DRIVESHAFT_STRIPE)
            .collect();
        let r_stripes1: Vec<&Line> = r1
            .lines
            .iter()
            .filter(|l| l.color == COLOR_DRIVESHAFT_STRIPE)
            .collect();
        assert_eq!(r_stripes0.len(), 2);
        assert!(
            r_stripes0
                .iter()
                .zip(r_stripes1.iter())
                .any(|(a, b)| (a.from - b.from).length() > 1e-4)
        );
    }

    #[test]
    fn turning_makes_outer_and_inner_wheels_differ_and_spiders_spin() {
        let time = 0.4_f64;
        let straight = {
            let mut sim = sim_for(Layout::Awd, false);
            sim.time = time;
            scene_of(&sim)
        };
        let turning = {
            let mut sim = sim_for(Layout::Awd, true);
            sim.time = time;
            scene_of(&sim)
        };
        // Wheel angles: base = 3.6 × t; outer (right) × 1.2, inner (left) × 0.8.
        let base = (WHEEL_VISUAL_OMEGA * time) as f32;
        for axle_x in [FRONT_AXLE_X, REAR_AXLE_X] {
            for side in WheelSide::ALL {
                let center = wheel_center(axle_x, side);
                let factor = if side == WheelSide::Right {
                    TURN_OUTER_FACTOR as f32
                } else {
                    TURN_INNER_FACTOR as f32
                };
                let expected =
                    wheel_point(center, base * factor + VALVE_ANGLE_OFFSET, VALVE_RADIUS);
                let valve = valve_sphere(&turning, axle_x, side);
                assert!(
                    (valve - expected).length() < 1e-4,
                    "turn wheel {axle_x}/{side:?}: {valve:?} vs {expected:?}"
                );
                // Straight wheels use the base angle on both sides.
                let expected_straight =
                    wheel_point(center, base + VALVE_ANGLE_OFFSET, VALVE_RADIUS);
                let valve_straight = valve_sphere(&straight, axle_x, side);
                assert!((valve_straight - expected_straight).length() < 1e-4);
            }
        }
        // Outer wheel advances 1.2× the base angle, inner 0.8× → 1.5× ratio.
        let base_angle = base;
        let outer_angle = base_angle * TURN_OUTER_FACTOR as f32;
        let inner_angle = base_angle * TURN_INNER_FACTOR as f32;
        assert!((outer_angle / inner_angle - 1.5).abs() < 1e-4);
        assert!(((outer_angle + inner_angle) * 0.5 - base_angle).abs() < 1e-4);

        // Highlight rings and arrowheads appear around the four driven wheels.
        assert_eq!(turning.polygons.len(), 4);
        for polygon in &turning.polygons {
            assert!(polygon.color == COLOR_TURN_OUTER || polygon.color == COLOR_TURN_INNER);
        }
        assert!(straight.polygons.is_empty());
        // Right (outer, y < 0) wheels get pink rings; left get blue rings.
        let outer_ring_y: Vec<f32> = turning
            .polygons
            .iter()
            .filter(|p| p.color == COLOR_TURN_OUTER)
            .map(|p| p.corners[0].y)
            .collect();
        let inner_ring_y: Vec<f32> = turning
            .polygons
            .iter()
            .filter(|p| p.color == COLOR_TURN_INNER)
            .map(|p| p.corners[0].y)
            .collect();
        assert_eq!(outer_ring_y.len(), 2);
        assert_eq!(inner_ring_y.len(), 2);
        assert!(outer_ring_y.iter().all(|y| *y < 0.0));
        assert!(inner_ring_y.iter().all(|y| *y > 0.0));
        // Labels for outer and inner wheel speeds are shown only while turning.
        let texts = label_texts(&turning);
        assert!(texts.contains(&"外侧轮 360 rpm (outer)"));
        assert!(texts.contains(&"内侧轮 240 rpm (inner)"));
        assert!(!label_texts(&straight).contains(&"外侧轮 360 rpm (outer)"));
        // Spider gears (yellow) spin relative to the carrier only while turning.
        let spider_lines = |scene: &Scene3D| -> Vec<Line> {
            scene
                .lines
                .iter()
                .filter(|l| l.color == COLOR_SPIDER_GEAR)
                .copied()
                .collect()
        };
        assert!(!spider_lines(&straight).is_empty());
        assert_eq!(spider_lines(&straight).len(), spider_lines(&turning).len());
        assert_ne!(spider_lines(&straight), spider_lines(&turning));
        // Side gears follow the wheels (differ from straight).
        let side_lines = |scene: &Scene3D| -> Vec<Line> {
            scene
                .lines
                .iter()
                .filter(|l| l.color == COLOR_SIDE_GEAR)
                .copied()
                .collect()
        };
        assert_ne!(side_lines(&straight), side_lines(&turning));
        // Turning changes the scene; passive wheels in FWD still roll.
        assert_ne!(straight, turning);
        let mut fwd = sim_for(Layout::Fwd, true);
        fwd.time = time;
        let fwd_turn = scene_of(&fwd);
        let expected_rear = wheel_point(
            wheel_center(REAR_AXLE_X, WheelSide::Right),
            base * TURN_OUTER_FACTOR as f32 + VALVE_ANGLE_OFFSET,
            VALVE_RADIUS,
        );
        let rear_valve = valve_sphere(&fwd_turn, REAR_AXLE_X, WheelSide::Right);
        assert!(
            (rear_valve - expected_rear).length() < 1e-4,
            "passive rear wheel still rolls at the outer speed"
        );
        // Only the two driven (front) wheels get highlight rings in FWD.
        assert_eq!(fwd_turn.polygons.len(), 2);
        assert!(fwd_turn.polygons.iter().all(|p| p.corners[0].x > 0.0));
    }

    #[test]
    fn all_primitives_are_finite_across_states_and_non_finite_time() {
        for layout in [Layout::Fwd, Layout::Rwd, Layout::Awd] {
            for turning in [false, true] {
                let mut sim = sim_for(layout, turning);
                for time in [0.0, 0.05, 0.37, 1.2, 4.2, 123.4] {
                    sim.time = time;
                    assert_scene_finite(
                        &scene_of(&sim),
                        &format!("{layout:?} turning={turning} t={time}"),
                    );
                }
                sim.time = f64::NAN;
                assert_scene_finite(&scene_of(&sim), "NaN time");
                sim.time = f64::INFINITY;
                assert_scene_finite(&scene_of(&sim), "inf time");
                sim.time = f64::NEG_INFINITY;
                assert_scene_finite(&scene_of(&sim), "-inf time");
                sim.time = 1e300;
                assert_scene_finite(&scene_of(&sim), "huge time");
                sim.time = f64::MAX;
                assert_scene_finite(&scene_of(&sim), "max time");
            }
        }
    }

    #[test]
    fn scene_is_deterministic_and_time_zero_is_stable() {
        let mut a = sim_for(Layout::Fwd, true);
        let b = sim_for(Layout::Fwd, true);
        assert_eq!(scene_of(&a), scene_of(&b));
        a.time = 2.5;
        let first = scene_of(&a);
        assert_eq!(first, scene_of(&a));
        // Non-finite time draws the same as t = 0.
        a.time = f64::NAN;
        let mut zero = sim_for(Layout::Fwd, true);
        zero.time = 0.0;
        assert_eq!(scene_of(&a), scene_of(&zero));
    }

    #[test]
    fn each_tyre_has_a_ground_contact_shadow() {
        for layout in [Layout::Fwd, Layout::Rwd, Layout::Awd] {
            let scene = scene_of(&sim_for(layout, false));
            assert_eq!(scene.shadows.len(), 4, "{layout:?}");
            let mut spots: Vec<(f32, f32)> = scene
                .shadows
                .iter()
                .map(|shadow| (shadow.center.x, shadow.center.y))
                .collect();
            spots.sort_by(|a, b| a.partial_cmp(b).expect("finite shadow centers"));
            assert_eq!(
                spots,
                vec![
                    (REAR_AXLE_X, -TRACK_HALF),
                    (REAR_AXLE_X, TRACK_HALF),
                    (FRONT_AXLE_X, -TRACK_HALF),
                    (FRONT_AXLE_X, TRACK_HALF),
                ]
            );
            for shadow in &scene.shadows {
                assert_eq!(shadow.center.z, 0.0);
                assert_eq!(shadow.alpha, 90);
                assert!(shadow.radius_x > 0.0 && shadow.radius_y > 0.0);
            }
        }
    }
}
