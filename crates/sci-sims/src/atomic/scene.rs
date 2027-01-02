//! Main 3D scene of the hydrogen atom simulation.
//!
//! Two models sit side by side on the x axis:
//! - left (`x = -6.5`): Rutherford planetary model — a proton, a tilted 3D
//!   circular orbit ring, the orbiting electron and its fading trail; when the
//!   classical collapse demo is on the electron spirals into the nucleus and a
//!   red flash replaces it at the end.
//! - right (`x = +6.5`): quantum model — a tiny proton at the centre of the
//!   sampled electron cloud `|ψ|²` for the selected orbital.
//!
//! The scene is a pure function of the model state (time, orbital, collapse).

use crate::atomic::HydrogenAtomSim;
use crate::atomic::cloud::push_cloud;
use sci_core::{Label, Line, Rgba, Scene3D, Sphere, Vec3};

// ---- 位置 ----
/// 卢瑟福模型中心（左侧）。
pub(crate) const RUTHERFORD_CENTER: Vec3 = Vec3::new(-6.5, 0.0, 0.0);
/// 量子力学模型中心（右侧）。
pub(crate) const QUANTUM_CENTER: Vec3 = Vec3::new(6.5, 0.0, 0.0);

// ---- 配色 ----
/// 原子核（质子，红橙色）。
pub(crate) const COLOR_PROTON: Rgba = Rgba::rgb(248, 113, 113);
/// 原子核淡光晕。
pub(crate) const COLOR_PROTON_GLOW: Rgba = Rgba::with_alpha(248, 113, 113, 70);
/// 卢瑟福电子（亮青蓝）。
pub(crate) const COLOR_ELECTRON: Rgba = Rgba::rgb(56, 189, 248);
/// 卢瑟福圆形轨道线（浅蓝）。
pub(crate) const COLOR_ORBIT: Rgba = Rgba::with_alpha(125, 211, 252, 160);
/// 标签文字（浅色）。
pub(crate) const COLOR_LABEL: Rgba = Rgba::rgb(241, 245, 249);
/// 卢瑟福模型下方的红叉（表示经典行星轨道模型不对）。
pub(crate) const COLOR_WRONG_X: Rgba = Rgba::rgb(239, 68, 68);
/// 动态采样电子的亮核（近白色暖光）。
pub(crate) const COLOR_SAMPLED_CORE: Rgba = Rgba::rgb(255, 250, 200);
/// 动态采样电子的光晕（亮黄色）。
pub(crate) const COLOR_SAMPLED_GLOW: Rgba = Rgba::rgb(253, 224, 71);
/// 动态采样电子亮核半径（主场景尺度）：小一点的电子亮点。
pub(crate) const SAMPLED_CORE_RADIUS: f32 = 0.15;
/// 动态采样电子光晕半径（主场景尺度）。
pub(crate) const SAMPLED_GLOW_RADIUS: f32 = 0.34;

// ---- 钉死尺寸 ----
/// 卢瑟福原子核半径。
pub(crate) const NUCLEUS_RADIUS_RUTHERFORD: f32 = 0.55;
/// 卢瑟福原子核光晕半径。
const NUCLEUS_GLOW_RADIUS: f32 = 0.9;
/// 量子模型里示意用的原子核半径（画大了，真实约 1/100000）。
pub(crate) const NUCLEUS_RADIUS_QUANTUM: f32 = 0.30;
/// 卢瑟福圆形轨道半径。
pub(crate) const ORBIT_RADIUS: f32 = 3.0;
/// 轨道线宽。
const ORBIT_LINE_WIDTH: f32 = 0.07;
/// 轨道分段数。
const ORBIT_SEGMENTS: usize = 36;
/// 电子半径。
pub(crate) const ELECTRON_RADIUS: f32 = 0.32;
/// 拖尾球数量。
const TRAIL_POINTS: usize = 6;
/// 拖尾相邻角间隔（弧度）。
const TRAIL_STEP: f32 = 0.06;
/// 电子公转角速度（rad/s，已放慢）。
const ORBIT_ANGULAR_SPEED: f64 = 1.5;
/// 坍缩时额外增加的角速度系数（× p²）。
const COLLAPSE_SWIRL: f32 = 18.0;
/// 坍缩完成时核处闪球半径。
const FLASH_RADIUS: f32 = 0.85;
/// 红叉中心（卢瑟福模型正下方）。
const WRONG_X_CENTER_Z: f32 = -5.4;
/// 红叉半臂长。
const WRONG_X_HALF: f32 = 0.62;
/// 红叉线宽。
const WRONG_X_WIDTH: f32 = 0.2;

/// 主标题字号。
const TITLE_SIZE: f32 = 11.0;
/// 副标题字号。
const SUBTITLE_SIZE: f32 = 8.5;
/// 器官/轨道小标签字号。
const SMALL_LABEL_SIZE: f32 = 8.0;
/// 轨道名称字号。
const ORBITAL_LABEL_SIZE: f32 = 9.0;

/// 轨道平面的正交基 `(u, v, normal)`；平面法线倾斜，让圆形轨道在 3D 中可见。
pub(crate) fn orbit_basis() -> (Vec3, Vec3, Vec3) {
    let normal = Vec3::new(0.35, -0.45, 0.82).normalized_or(Vec3::new(0.0, 0.0, 1.0));
    let seed = Vec3::new(0.0, 1.0, 0.0);
    let u = seed.cross(normal).normalized_or(Vec3::new(1.0, 0.0, 0.0));
    let v = normal.cross(u).normalized_or(Vec3::new(0.0, 1.0, 0.0));
    (u, v, normal)
}

fn push_sphere(scene: &mut Scene3D, center: Vec3, radius: f32, color: Rgba) {
    scene.spheres.push(Sphere {
        center,
        radius,
        color,
    });
}

/// Draws the dynamic (probabilistically sampled) electron as a soft glow plus a
/// bright core. `envelope` (0..=1) smoothly scales alpha and size so the
/// electron fades in and out without harsh flicker. Shared with the inset.
pub(crate) fn push_sampled_electron(
    scene: &mut Scene3D,
    center: Vec3,
    local: Vec3,
    envelope: f32,
    scale: f32,
) {
    let envelope = if envelope.is_finite() {
        envelope.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let scale = if scale.is_finite() && scale > 0.0 {
        scale
    } else {
        1.0
    };
    if envelope <= 0.005 || !local.is_finite() || !center.is_finite() {
        return;
    }
    let position = center + local * scale;
    let grow = 0.75 + 0.25 * envelope;
    let glow_alpha = (110.0 * envelope).round().clamp(0.0, 255.0) as u8;
    let core_alpha = (255.0 * envelope).round().clamp(0.0, 255.0) as u8;
    push_sphere(
        scene,
        position,
        SAMPLED_GLOW_RADIUS * scale * grow,
        Rgba::with_alpha(
            COLOR_SAMPLED_GLOW.r,
            COLOR_SAMPLED_GLOW.g,
            COLOR_SAMPLED_GLOW.b,
            glow_alpha,
        ),
    );
    push_sphere(
        scene,
        position,
        SAMPLED_CORE_RADIUS * scale * grow,
        Rgba::with_alpha(
            COLOR_SAMPLED_CORE.r,
            COLOR_SAMPLED_CORE.g,
            COLOR_SAMPLED_CORE.b,
            core_alpha,
        ),
    );
}

fn push_label(scene: &mut Scene3D, at: Vec3, text: &'static str, color: Rgba, size: f32) {
    scene.labels.push(Label {
        at,
        text,
        color,
        size,
    });
}

/// 圆周上角度 `theta`、半径 `radius` 的点（绕 `center`）。
fn orbit_point(center: Vec3, u: Vec3, v: Vec3, theta: f32, radius: f32) -> Vec3 {
    center + (u * theta.cos() + v * theta.sin()) * radius
}

/// 卢瑟福电子（正常/坍缩中）的当前位置与半径；坍缩完成返回 `None`。
pub(crate) fn rutherford_electron(sim: &HydrogenAtomSim) -> Option<(Vec3, f32)> {
    let progress = sim.collapse_progress();
    if progress >= 1.0 {
        return None;
    }
    let time = if sim.time.is_finite() { sim.time } else { 0.0 };
    let theta = (time * ORBIT_ANGULAR_SPEED) as f32 + COLLAPSE_SWIRL * progress * progress;
    let radius = ORBIT_RADIUS * (1.0 - progress).powf(1.5);
    let (u, v, _) = orbit_basis();
    Some((
        orbit_point(RUTHERFORD_CENTER, u, v, theta, radius),
        ELECTRON_RADIUS * (1.0 - progress).max(0.0).sqrt(),
    ))
}

fn push_orbit_ring(scene: &mut Scene3D, u: Vec3, v: Vec3) {
    let mut previous: Option<Vec3> = None;
    for i in 0..=ORBIT_SEGMENTS {
        let angle = std::f32::consts::TAU * i as f32 / ORBIT_SEGMENTS as f32;
        let point = orbit_point(RUTHERFORD_CENTER, u, v, angle, ORBIT_RADIUS);
        if let Some(from) = previous {
            scene.lines.push(Line {
                from,
                to: point,
                color: COLOR_ORBIT,
                width: ORBIT_LINE_WIDTH,
                dashed: false,
            });
        }
        previous = Some(point);
    }
}

/// 卢瑟福模型下方的红叉（两条交叉红线），提示经典行星轨道模型不对。
fn push_wrong_x(scene: &mut Scene3D) {
    let center = Vec3::new(RUTHERFORD_CENTER.x, 0.0, WRONG_X_CENTER_Z);
    let arm = Vec3::new(WRONG_X_HALF, 0.0, WRONG_X_HALF);
    for (from, to) in [
        (center - arm, center + arm),
        (
            center + Vec3::new(-WRONG_X_HALF, 0.0, WRONG_X_HALF),
            center + Vec3::new(WRONG_X_HALF, 0.0, -WRONG_X_HALF),
        ),
    ] {
        scene.lines.push(Line {
            from,
            to,
            color: COLOR_WRONG_X,
            width: WRONG_X_WIDTH,
            dashed: false,
        });
    }
}

fn push_rutherford(sim: &HydrogenAtomSim, scene: &mut Scene3D, time: f64) {
    // 卢瑟福模型下方恒有一个红叉，表示行星轨道模型不对。
    push_wrong_x(scene);
    let progress = sim.collapse_progress();
    let theta = (time * ORBIT_ANGULAR_SPEED) as f32 + COLLAPSE_SWIRL * progress * progress;
    let (u, v, _) = orbit_basis();

    // 原子核 + 淡光晕
    push_sphere(
        scene,
        RUTHERFORD_CENTER,
        NUCLEUS_RADIUS_RUTHERFORD,
        COLOR_PROTON,
    );
    push_sphere(
        scene,
        RUTHERFORD_CENTER,
        NUCLEUS_GLOW_RADIUS,
        COLOR_PROTON_GLOW,
    );

    // 确定的圆形轨道（3D 倾斜平面）
    push_orbit_ring(scene, u, v);

    if progress >= 1.0 {
        // 坍缩完成：电子消失，核处红色闪光脉动。
        let pulse = 0.5 + 0.5 * (time * 8.0).sin() as f32;
        let alpha = (90.0 + 80.0 * pulse).round().clamp(0.0, 255.0) as u8;
        push_sphere(
            scene,
            RUTHERFORD_CENTER,
            FLASH_RADIUS,
            Rgba::with_alpha(248, 113, 113, alpha),
        );
        return;
    }

    // 拖尾：身后 6 个渐小渐淡的球。
    for k in 1..=TRAIL_POINTS {
        let kf = k as f32;
        // 坍缩时拖尾沿更早的（更大的）轨道半径，形成向内的螺旋。
        let trail_progress = if progress > 0.0 {
            (progress - 0.025 * kf).max(0.0)
        } else {
            0.0
        };
        let trail_radius = ORBIT_RADIUS * (1.0 - trail_progress).powf(1.5);
        let trail_angle = theta - TRAIL_STEP * kf;
        let center = orbit_point(RUTHERFORD_CENTER, u, v, trail_angle, trail_radius);
        let radius = ELECTRON_RADIUS * (1.0 - 0.1 * kf).max(0.2);
        let alpha = (140.0 - 20.0 * kf).round().clamp(0.0, 255.0) as u8;
        push_sphere(scene, center, radius, Rgba::with_alpha(56, 189, 248, alpha));
    }

    // 电子
    if let Some((center, radius)) = rutherford_electron(sim)
        && radius > 0.03
    {
        push_sphere(scene, center, radius, COLOR_ELECTRON);
    }
}

fn push_quantum(sim: &HydrogenAtomSim, scene: &mut Scene3D) {
    push_sphere(scene, QUANTUM_CENTER, NUCLEUS_RADIUS_QUANTUM, COLOR_PROTON);
    // In dynamic-electron mode the static probability cloud is hidden: only
    // the small sampled electron (plus fading afterimages at high speeds)
    // shows where the electron appears.
    if !sim.sample_electron {
        push_cloud(scene, QUANTUM_CENTER, sim.cloud_points(), 1.0);
    }
    if let Some((local, envelope)) = sim.sampled_electron_visual() {
        push_sampled_electron(scene, QUANTUM_CENTER, local, envelope, 1.0);
    }
    for (local, envelope) in sim.sample_afterimages() {
        push_sampled_electron(scene, QUANTUM_CENTER, local, envelope, 1.0);
    }
}

fn push_labels(sim: &HydrogenAtomSim, scene: &mut Scene3D) {
    // 左侧：卢瑟福行星模型
    push_label(
        scene,
        Vec3::new(RUTHERFORD_CENTER.x, 0.0, 6.2),
        "卢瑟福模型 (Rutherford model)",
        COLOR_LABEL,
        TITLE_SIZE,
    );
    push_label(
        scene,
        Vec3::new(RUTHERFORD_CENTER.x, 0.0, 5.2),
        "电子在确定的轨道上绕核运动",
        COLOR_LABEL,
        SUBTITLE_SIZE,
    );
    push_label(
        scene,
        RUTHERFORD_CENTER + Vec3::new(0.0, 0.0, 1.15),
        "原子核 (nucleus)",
        COLOR_LABEL,
        SMALL_LABEL_SIZE,
    );
    if let Some((electron, radius)) = rutherford_electron(sim)
        && radius > 0.03
    {
        push_label(
            scene,
            electron + Vec3::new(0.0, 0.0, 0.75),
            "电子 (electron)",
            COLOR_LABEL,
            SMALL_LABEL_SIZE,
        );
    }

    // 右侧：量子力学电子云
    push_label(
        scene,
        Vec3::new(QUANTUM_CENTER.x, 0.0, 6.2),
        "量子力学模型 (quantum model)",
        COLOR_LABEL,
        TITLE_SIZE,
    );
    push_label(
        scene,
        Vec3::new(QUANTUM_CENTER.x, 0.0, 5.2),
        "电子云：亮度 = 电子出现的概率 (electron cloud |ψ|²)",
        COLOR_LABEL,
        SUBTITLE_SIZE,
    );
    push_label(
        scene,
        Vec3::new(QUANTUM_CENTER.x, 0.0, -5.6),
        sim.orbital.short_label(),
        COLOR_LABEL,
        ORBITAL_LABEL_SIZE,
    );
    push_label(
        scene,
        Vec3::new(QUANTUM_CENTER.x - 1.4, 0.0, 0.95),
        "原子核 (nucleus)",
        COLOR_LABEL,
        SMALL_LABEL_SIZE,
    );
}

/// 填充氢原子主 3D 场景（纯读 `sim`，不修改模型状态）。
pub(crate) fn add_atom_scene(sim: &HydrogenAtomSim, scene: &mut Scene3D) {
    let time = if sim.time.is_finite() { sim.time } else { 0.0 };
    push_rutherford(sim, scene, time);
    push_quantum(sim, scene);
    push_labels(sim, scene);
}

/// 当前轨道在场景里的云点（不计入量子原子核与动态电子），供测试使用。
#[cfg(test)]
fn cloud_spheres(scene: &Scene3D) -> Vec<&Sphere> {
    scene
        .spheres
        .iter()
        .filter(|s| {
            s.color != COLOR_PROTON
                && s.color != COLOR_PROTON_GLOW
                && !(s.color.r == COLOR_SAMPLED_CORE.r
                    && s.color.g == COLOR_SAMPLED_CORE.g
                    && s.color.b == COLOR_SAMPLED_CORE.b)
                && !(s.color.r == COLOR_SAMPLED_GLOW.r
                    && s.color.g == COLOR_SAMPLED_GLOW.g
                    && s.color.b == COLOR_SAMPLED_GLOW.b)
                && (s.center - QUANTUM_CENTER).length() <= 4.8
                && s.radius < 0.2
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::atomic::cloud::{CLOUD_MAX_RADIUS, CLOUD_POINTS};
    use crate::atomic::{COLLAPSE_SECS, Orbital};
    use sci_core::Simulation;

    fn sim_of(orbital: Orbital) -> HydrogenAtomSim {
        let mut sim = HydrogenAtomSim::new();
        sim.reset(1);
        match orbital {
            Orbital::OneS => {}
            Orbital::TwoS => sim.trigger_action("orbital_2s").expect("2s"),
            Orbital::TwoP => sim.trigger_action("orbital_2p").expect("2p"),
        }
        sim
    }

    fn scene_of(sim: &HydrogenAtomSim) -> Scene3D {
        let mut scene = Scene3D::default();
        add_atom_scene(sim, &mut scene);
        scene
    }

    fn electron_sphere(scene: &Scene3D) -> Option<&Sphere> {
        scene.spheres.iter().find(|s| s.color == COLOR_ELECTRON)
    }

    fn move_sim(sim: &mut HydrogenAtomSim, seconds: f64) {
        let mut left = seconds;
        while left > 1e-12 {
            let dt = left.min(0.05);
            sim.step(dt);
            left -= dt;
        }
    }

    #[test]
    fn default_scene_shows_both_models_with_pinned_geometry_and_labels() {
        let sim = sim_of(Orbital::OneS);
        let scene = scene_of(&sim);
        // 卢瑟福：核 + 光晕 + 6 拖尾 + 电子 = 9；量子：核 + 560 云 = 561。
        assert_eq!(scene.spheres.len(), 9 + 1 + CLOUD_POINTS);
        assert_eq!(scene.lines.len(), ORBIT_SEGMENTS + 2);
        assert!(scene.polygons.is_empty());
        assert_eq!(scene.labels.len(), 8);

        // 左侧原子核
        assert!(scene.spheres.iter().any(|s| s.center == RUTHERFORD_CENTER
            && (s.radius - NUCLEUS_RADIUS_RUTHERFORD).abs() < 1e-6
            && s.color == COLOR_PROTON));
        assert!(scene.spheres.iter().any(|s| s.center == RUTHERFORD_CENTER
            && (s.radius - NUCLEUS_GLOW_RADIUS).abs() < 1e-6
            && s.color == COLOR_PROTON_GLOW));
        // 右侧原子核
        assert!(scene.spheres.iter().any(|s| s.center == QUANTUM_CENTER
            && (s.radius - NUCLEUS_RADIUS_QUANTUM).abs() < 1e-6
            && s.color == COLOR_PROTON));

        // 轨道：36 段浅蓝线，闭合、半径 3、共面
        let (_, _, normal) = orbit_basis();
        let orbit: Vec<&Line> = scene
            .lines
            .iter()
            .filter(|l| l.color == COLOR_ORBIT)
            .collect();
        assert_eq!(orbit.len(), ORBIT_SEGMENTS);
        for line in &orbit {
            assert!((line.width - ORBIT_LINE_WIDTH).abs() < 1e-6);
            assert!(!line.dashed);
            for point in [line.from, line.to] {
                assert!(((point - RUTHERFORD_CENTER).length() - ORBIT_RADIUS).abs() < 1e-4);
                assert!((point - RUTHERFORD_CENTER).dot(normal).abs() < 1e-4);
            }
        }
        // 3D 倾斜：轨道点同时有 y、z 变化（不是平面圆）
        let ys: Vec<f32> = orbit.iter().map(|l| l.from.y).collect();
        let zs: Vec<f32> = orbit.iter().map(|l| l.from.z).collect();
        assert!(ys.iter().any(|v| v.abs() > 1.0), "轨道应有 y 方向 3D 延伸");
        assert!(zs.iter().any(|v| v.abs() > 1.0), "轨道应有 z 方向 3D 延伸");
        assert!(normal.x.abs() > 0.1 && normal.y.abs() > 0.1 && normal.z.abs() > 0.1);

        // 电子在轨道上
        let electron = electron_sphere(&scene).expect("electron sphere");
        let (u, _, _) = orbit_basis();
        let expected = RUTHERFORD_CENTER + u * ORBIT_RADIUS;
        assert!((electron.center - expected).length() < 1e-4);
        assert!((electron.radius - ELECTRON_RADIUS).abs() < 1e-5);

        // 拖尾 6 个，渐小渐淡
        let trail: Vec<&Sphere> = scene
            .spheres
            .iter()
            .filter(|s| s.color.r == 56 && s.color.g == 189 && s.color.b == 248 && s.color.a < 255)
            .collect();
        assert_eq!(trail.len(), TRAIL_POINTS);
        for k in 1..=TRAIL_POINTS {
            let expected_alpha = (140 - 20 * k) as u8;
            let expected_radius = ELECTRON_RADIUS * (1.0 - 0.1 * k as f32);
            assert!(
                trail
                    .iter()
                    .any(|s| s.color.a == expected_alpha
                        && (s.radius - expected_radius).abs() < 1e-5),
                "缺少拖尾 k={k}"
            );
        }

        // 量子云点
        let cloud = cloud_spheres(&scene);
        assert_eq!(cloud.len(), CLOUD_POINTS);
        for point in &cloud {
            assert!(point.center.is_finite());
            assert!(
                (point.center - QUANTUM_CENTER).length() <= CLOUD_MAX_RADIUS + 1e-3,
                "云点越界 {:?}",
                point.center
            );
            assert!(point.color.a >= 70 && point.color.a <= 170);
        }

        // 标签
        let texts: Vec<&str> = scene.labels.iter().map(|l| l.text).collect();
        for expected in [
            "卢瑟福模型 (Rutherford model)",
            "电子在确定的轨道上绕核运动",
            "量子力学模型 (quantum model)",
            "电子云：亮度 = 电子出现的概率 (electron cloud |ψ|²)",
            "1s 基态 (ground state)",
            "电子 (electron)",
        ] {
            assert!(texts.contains(&expected), "缺少标签 {expected}");
        }
        assert_eq!(
            texts.iter().filter(|t| **t == "原子核 (nucleus)").count(),
            2
        );
        // 标题在两侧上方
        for title in [
            "卢瑟福模型 (Rutherford model)",
            "量子力学模型 (quantum model)",
        ] {
            let label = scene
                .labels
                .iter()
                .find(|l| l.text == title)
                .expect("title label");
            assert_eq!(label.size, TITLE_SIZE);
            assert!((label.at.z - 6.2).abs() < 1e-6);
        }
        let left_title = scene
            .labels
            .iter()
            .find(|l| l.text == "卢瑟福模型 (Rutherford model)")
            .expect("left title");
        let right_title = scene
            .labels
            .iter()
            .find(|l| l.text == "量子力学模型 (quantum model)")
            .expect("right title");
        assert!(left_title.at.x < 0.0 && right_title.at.x > 0.0);
    }

    #[test]
    fn electron_orbits_in_3d_and_moves_with_time() {
        let mut sim = sim_of(Orbital::OneS);
        let (u, v, normal) = orbit_basis();
        let start = electron_sphere(&scene_of(&sim))
            .expect("electron at t=0")
            .center;
        move_sim(&mut sim, 0.5);
        let scene = scene_of(&sim);
        let moved = electron_sphere(&scene).expect("electron at t=0.5").center;
        assert!(
            (moved - start).length() > 1.5,
            "电子应随时间公转: {start:?} -> {moved:?}"
        );
        assert!(((moved - RUTHERFORD_CENTER).length() - ORBIT_RADIUS).abs() < 1e-4);
        assert!((moved - RUTHERFORD_CENTER).dot(normal).abs() < 1e-4);
        // 电子标签跟随电子
        let label = scene
            .labels
            .iter()
            .find(|l| l.text == "电子 (electron)")
            .expect("electron label");
        assert!((label.at - (moved + Vec3::new(0.0, 0.0, 0.75))).length() < 1e-4);
        // 轨道点覆盖 3D（与 u/v 基一致）
        let theta = 0.5 * ORBIT_ANGULAR_SPEED as f32;
        let expected = RUTHERFORD_CENTER + (u * theta.cos() + v * theta.sin()) * ORBIT_RADIUS;
        assert!((moved - expected).length() < 1e-3);
    }

    #[test]
    fn classical_collapse_spirals_electron_in_and_flashes() {
        let mut sim = sim_of(Orbital::OneS);
        sim.trigger_action("collapse").expect("collapse on");
        move_sim(&mut sim, 1.2);
        assert!((sim.collapse_progress() - 0.5).abs() < 1e-4);
        let scene = scene_of(&sim);
        let electron = electron_sphere(&scene).expect("electron mid-collapse");
        let distance = (electron.center - RUTHERFORD_CENTER).length();
        let expected_distance = ORBIT_RADIUS * 0.5_f32.powf(1.5);
        assert!(
            (distance - expected_distance).abs() < 1e-3,
            "halfway distance {distance} vs {expected_distance}"
        );
        assert!(distance < ORBIT_RADIUS);
        let expected_radius = ELECTRON_RADIUS * 0.5_f32.sqrt();
        assert!((electron.radius - expected_radius).abs() < 1e-4);
        // 轨道线仍可见
        assert_eq!(
            scene
                .lines
                .iter()
                .filter(|l| l.color == COLOR_ORBIT)
                .count(),
            ORBIT_SEGMENTS
        );
        // 标签仍在
        assert!(scene.labels.iter().any(|l| l.text == "电子 (electron)"));

        // 完成：电子消失，核处出现红色闪球，电子标签消失
        move_sim(&mut sim, 1.2);
        assert_eq!(sim.collapse_progress(), 1.0);
        let collapsed = scene_of(&sim);
        assert!(electron_sphere(&collapsed).is_none());
        assert!(!collapsed.labels.iter().any(|l| l.text == "电子 (electron)"));
        let flash = collapsed
            .spheres
            .iter()
            .find(|s| {
                s.center == RUTHERFORD_CENTER
                    && s.color.r == 248
                    && s.color.g == 113
                    && s.color.b == 113
                    && s.color.a < 255
                    && (s.radius - FLASH_RADIUS).abs() < 1e-6
            })
            .expect("red flash at nucleus");
        assert!(flash.color.a >= 90);
        // 拖尾也消失了（坍缩完成只剩核、光晕、闪球、量子侧）
        let trail_count = collapsed
            .spheres
            .iter()
            .filter(|s| s.color.a < 255 && s.center.x < 0.0)
            .count();
        assert_eq!(trail_count, 2, "核光晕 + 闪球");

        // 恢复稳定轨道
        sim.trigger_action("collapse").expect("restore");
        let restored = scene_of(&sim);
        let electron = electron_sphere(&restored).expect("restored electron");
        assert!(((electron.center - RUTHERFORD_CENTER).length() - ORBIT_RADIUS).abs() < 1e-4);
        assert!((electron.radius - ELECTRON_RADIUS).abs() < 1e-5);
        assert!(restored.labels.iter().any(|l| l.text == "电子 (electron)"));
        assert!(
            !restored
                .spheres
                .iter()
                .any(|s| s.center == RUTHERFORD_CENTER
                    && s.color.a < 255
                    && (s.radius - FLASH_RADIUS).abs() < 1e-6)
        );
    }

    #[test]
    fn orbital_buttons_swap_the_cloud_shape_and_label() {
        let expected_labels = [
            (Orbital::OneS, "1s 基态 (ground state)"),
            (Orbital::TwoS, "2s 激发态 (excited state)"),
            (Orbital::TwoP, "2p 哑铃形 (p orbital)"),
        ];
        let mut point_sets: Vec<Vec<Vec3>> = Vec::new();
        for (orbital, label) in expected_labels {
            let sim = sim_of(orbital);
            let scene = scene_of(&sim);
            let cloud = cloud_spheres(&scene);
            assert_eq!(cloud.len(), CLOUD_POINTS, "{orbital:?}");
            assert!(
                scene.labels.iter().any(|l| l.text == label),
                "缺少轨道标签 {label}"
            );
            let points: Vec<Vec3> = cloud.iter().map(|s| s.center - QUANTUM_CENTER).collect();
            match orbital {
                Orbital::OneS => {
                    let max = points.iter().map(|p| p.length()).fold(0.0_f32, f32::max);
                    assert!(max <= 4.4 + 1e-3, "1s max radius {max}");
                }
                Orbital::TwoS => {
                    let inner = points.iter().filter(|p| p.length() < 0.65).count();
                    let outer = points.iter().filter(|p| p.length() > 1.4).count();
                    assert!(inner > 10 && outer > 350, "2s inner {inner} outer {outer}");
                    let max = points.iter().map(|p| p.length()).fold(0.0_f32, f32::max);
                    assert!(max <= 4.6 + 1e-3 && max > 3.5, "2s max radius {max}");
                }
                Orbital::TwoP => {
                    let upper = points.iter().filter(|p| p.z > 1.0).count();
                    let lower = points.iter().filter(|p| p.z < -1.0).count();
                    assert!(upper > 100 && lower > 100, "2p lobes {upper}/{lower}");
                    let side = points.iter().filter(|p| p.x.abs() > 2.5).count();
                    assert!(side < 30, "2p should not spread sideways: {side}");
                }
            }
            point_sets.push(points);
        }
        assert_ne!(point_sets[0], point_sets[1]);
        assert_ne!(point_sets[0], point_sets[2]);
        assert_ne!(point_sets[1], point_sets[2]);

        // 真正的 trigger_action 切换后场景同步变化
        let mut sim = sim_of(Orbital::OneS);
        let before = scene_of(&sim);
        sim.trigger_action("orbital_2p").expect("switch to 2p");
        let after = scene_of(&sim);
        assert_ne!(before, after);
        assert!(
            after
                .labels
                .iter()
                .any(|l| l.text == "2p 哑铃形 (p orbital)")
        );
        assert!(
            !after
                .labels
                .iter()
                .any(|l| l.text == "1s 基态 (ground state)")
        );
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
                "{context}: 线端点非有限"
            );
            assert!(line.width.is_finite() && line.width >= 0.0);
        }
        for label in &scene.labels {
            assert!(
                label.at.is_finite(),
                "{context}: 标签锚点非有限 {:?}",
                label.at
            );
            assert!(label.size.is_finite() && label.size > 0.0);
        }
    }

    #[test]
    fn dynamic_sampled_electron_appears_fades_and_sits_on_the_cloud() {
        let mut sim = sim_of(Orbital::OneS);
        sim.trigger_action("sample_electron").expect("sampling on");
        // Advance into the hold window (default period 1.25 s).
        move_sim(&mut sim, 0.4);
        let scene = scene_of(&sim);
        let sampled: Vec<&Sphere> = scene
            .spheres
            .iter()
            .filter(|s| {
                (s.color.r == 255 && s.color.g == 250 && s.color.b == 200)
                    || (s.color.r == 253 && s.color.g == 224 && s.color.b == 71 && s.color.a < 255)
            })
            .collect();
        assert_eq!(sampled.len(), 2, "core + glow when fully visible");
        let local = sim.sampled_cloud_point().expect("sampled point");
        let expected = QUANTUM_CENTER + local;
        for sphere in &sampled {
            assert!(
                (sphere.center - expected).length() < 1e-4,
                "sampled electron should sit on a |ψ|² cloud point"
            );
        }
        let core = scene
            .spheres
            .iter()
            .find(|s| s.color.r == 255 && s.color.g == 250 && s.color.b == 200)
            .expect("core");
        assert_eq!(core.color.a, 255);
        assert!((core.radius - SAMPLED_CORE_RADIUS).abs() < 1e-4);
        assert_eq!(
            cloud_spheres(&scene).len(),
            0,
            "dynamic-electron mode hides the static probability cloud"
        );

        // Early fade-in is translucent and smaller; near the period end it fades out.
        sim.sample_time = 0.08;
        let early = scene_of(&sim);
        let early_core = early
            .spheres
            .iter()
            .find(|s| s.color.r == 255 && s.color.g == 250 && s.color.b == 200)
            .expect("early core");
        assert!(early_core.color.a > 0 && early_core.color.a < 255);
        assert!(early_core.radius < SAMPLED_CORE_RADIUS);
        sim.sample_time = 1.24;
        let gone = scene_of(&sim);
        assert!(
            !gone
                .spheres
                .iter()
                .any(|s| s.color.r == 255 && s.color.g == 250 && s.color.b == 200)
        );

        // Moving into the next period picks a new random cloud point.
        sim.sample_time = 1.20;
        move_sim(&mut sim, 0.4);
        assert_ne!(sim.sample_index, 0);
        assert!(
            sim.cloud_points()
                .contains(&sim.sampled_cloud_point().expect("point"))
        );

        // Sampling off removes the dynamic electron and restores the cloud.
        sim.trigger_action("sample_electron").expect("sampling off");
        let off = scene_of(&sim);
        assert!(
            !off.spheres
                .iter()
                .any(|s| s.color.r == 255 && s.color.g == 250 && s.color.b == 200)
        );
        assert_eq!(cloud_spheres(&off).len(), CLOUD_POINTS);
    }

    #[test]
    fn fast_dynamic_electron_afterimages_form_a_cloud_without_static_cloud() {
        let mut sim = sim_of(Orbital::OneS);
        sim.trigger_action("sample_electron").expect("sampling on");
        sim.param_set_mut()
            .set(
                crate::atomic::PARAM_APPEAR_RATE,
                crate::atomic::APPEAR_RATE_MAX,
            )
            .expect("max rate");
        move_sim(&mut sim, 0.5);
        let scene = scene_of(&sim);
        assert_eq!(
            cloud_spheres(&scene).len(),
            0,
            "static probability cloud stays hidden"
        );
        let cores = scene
            .spheres
            .iter()
            .filter(|s| s.color.r == 255 && s.color.g == 250 && s.color.b == 200)
            .collect::<Vec<_>>();
        let glows = scene
            .spheres
            .iter()
            .filter(|s| s.color.r == 253 && s.color.g == 224 && s.color.b == 71 && s.color.a < 255)
            .collect::<Vec<_>>();
        assert!(
            cores.len() > 30,
            "rapid appearances should accumulate into a cloud: {} dots",
            cores.len()
        );
        assert_eq!(cores.len(), glows.len());
        for core in &cores {
            assert!(core.radius <= SAMPLED_CORE_RADIUS + 1e-4);
            let local = core.center - QUANTUM_CENTER;
            assert!(
                sim.cloud_points()
                    .iter()
                    .any(|p| (*p - local).length() < 1e-4),
                "every dynamic-electron dot must sit on a |ψ|² cloud point"
            );
        }
        assert_scene_finite(&scene, "fast dynamic electron");
    }

    #[test]
    fn all_primitives_are_finite_across_states_and_non_finite_time() {
        for orbital in [Orbital::OneS, Orbital::TwoS, Orbital::TwoP] {
            for collapse in [false, true] {
                let mut sim = sim_of(orbital);
                if collapse {
                    sim.trigger_action("collapse").expect("collapse on");
                }
                for time in [0.0, 0.05, 0.37, 1.2, 2.4, 4.2] {
                    sim.time = time;
                    sim.collapse_time = if collapse { time } else { 0.0 };
                    assert_scene_finite(&scene_of(&sim), "normal");
                }
                // Non-finite state must not leak into geometry.
                sim.time = f64::NAN;
                sim.collapse_time = f64::NAN;
                assert_scene_finite(&scene_of(&sim), "NaN time");
                sim.time = f64::INFINITY;
                sim.collapse_time = f64::INFINITY;
                assert_scene_finite(&scene_of(&sim), "inf time");
            }
        }
        let _ = COLLAPSE_SECS;
    }

    #[test]
    fn red_cross_marks_the_rutherford_model_as_wrong_below_it() {
        for collapse in [false, true] {
            let mut sim = sim_of(Orbital::OneS);
            if collapse {
                sim.trigger_action("collapse").expect("collapse on");
                move_sim(&mut sim, COLLAPSE_SECS + 0.2);
            }
            let scene = scene_of(&sim);
            let cross: Vec<&Line> = scene
                .lines
                .iter()
                .filter(|l| l.color == COLOR_WRONG_X)
                .collect();
            assert_eq!(cross.len(), 2, "two red strokes form the cross");
            for line in &cross {
                assert!(!line.dashed);
                assert!((line.width - WRONG_X_WIDTH).abs() < 1e-6);
                assert_eq!(line.color.r, 239);
                assert_eq!(line.color.a, 255);
                for point in [line.from, line.to] {
                    // Directly below the Rutherford model, in the xz plane.
                    assert!((point.x - RUTHERFORD_CENTER.x).abs() <= WRONG_X_HALF + 1e-5);
                    assert!(point.y.abs() < 1e-6);
                    assert!(point.z < -4.0, "cross must sit below the atom: {point:?}");
                }
            }
            // The two strokes cross at the same centre point.
            let mid = |l: &Line| (l.from + l.to) * 0.5;
            assert!((mid(cross[0]) - mid(cross[1])).length() < 1e-5);
            let centre = mid(cross[0]);
            assert_eq!(centre.x, RUTHERFORD_CENTER.x);
            assert!((centre.z - WRONG_X_CENTER_Z).abs() < 1e-5);
            // Strokes are diagonal (an X, not a plus).
            for line in &cross {
                let delta = line.to - line.from;
                assert!((delta.x.abs() - delta.z.abs()).abs() < 1e-5);
                assert!(delta.x.abs() > 0.0 && delta.z.abs() > 0.0);
            }
        }
    }
}
