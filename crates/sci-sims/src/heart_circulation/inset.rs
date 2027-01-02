//! Inset close-up of the heart circulation simulation: four chambers, valves
//! and flow arrows.
//!
//! The heart is enlarged 1.7× around the origin: the four chambers
//! (right atrium/ventricle on the viewer's left, left atrium/ventricle on the
//! viewer's right), the four valves opening/closing in the same phase as the
//! main scene, four flow arrows (atrium → ventricle → artery) and the chamber
//! name labels. Six transparent anchor spheres pin the framing bounds so the
//! pulsing chambers never wobble the inset camera.

use crate::heart_circulation::scene::{
    CHAMBERS, COLOR_LABEL, HEART_CENTER, push_chambers, push_valves,
};
use crate::heart_circulation::{HeartCirculationSim, phase_sentence};
use sci_core::{InsetScene, Label, Line, Polygon, Rgba, Scene3D, Sphere, Vec3};

/// 特写小窗标题（钉死文案）。
pub(crate) const INSET_TITLE: &str = "心脏特写：四腔与瓣膜 (heart close-up)";
/// 特写小窗基础说明（钉死文案；末尾随相位追加收缩/舒张句）。
pub(crate) const INSET_CAPTION_BASE: &str =
    "右心 → 肺（肺循环）；左心 → 全身（体循环）；瓣膜保证血液单向流动";

/// 特写小窗的放大倍数（1.6–1.8×）。
pub(crate) const INSET_SCALE: f32 = 1.7;
/// 透明锚点半边长：覆盖放大后的四腔（含脉动）与瓣膜。
pub(crate) const INSET_ANCHOR: f32 = 4.6;

/// 透明锚点球的半径与颜色。
const ANCHOR_RADIUS: f32 = 0.01;
const ANCHOR_COLOR: Rgba = Rgba::with_alpha(0, 0, 0, 0);
/// 特写腔室标签字号。
const INSET_LABEL_SIZE: f32 = 12.0;
/// 血流方向箭头（浅色）。
pub(crate) const COLOR_ARROW: Rgba = Rgba::rgb(226, 232, 240);
/// 箭头杆线宽。
const ARROW_WIDTH: f32 = 0.20;
/// 箭头三角头长度。
const ARROW_HEAD_LENGTH: f32 = 0.36;
/// 箭头三角头半宽。
const ARROW_HEAD_HALF: f32 = 0.18;

/// 四个腔室的名称标签锚点（心脏局部放大坐标，顺序同 `CHAMBERS`）。
const INSET_LABEL_AT: [Vec3; 4] = [
    Vec3::new(-1.85, -1.5, 3.15),
    Vec3::new(-1.85, -1.5, -3.55),
    Vec3::new(1.85, -1.5, 3.15),
    Vec3::new(1.85, -1.5, -3.55),
];

/// 四条血流方向箭头：右心房→右心室、左心房→左心室、右心室→肺动脉、
/// 左心室→主动脉（局部放大坐标，位于心室前方）。
const ARROWS: [(Vec3, Vec3); 4] = [
    (Vec3::new(-1.60, -1.35, 0.95), Vec3::new(-1.52, -1.35, 0.30)),
    (Vec3::new(1.60, -1.35, 0.95), Vec3::new(1.52, -1.35, 0.30)),
    (
        Vec3::new(-2.40, -1.35, -0.90),
        Vec3::new(-3.00, -1.35, -0.15),
    ),
    (Vec3::new(2.40, -1.35, -0.90), Vec3::new(3.00, -1.35, -0.15)),
];

/// 透明锚点：xz 四角 + y 两极点。所有特写几何都落在以原点为中心、
/// 半边长 [`INSET_ANCHOR`] 的范围内，因此包围盒不随脉动或瓣膜开合变化。
fn push_anchors(scene: &mut Scene3D) {
    let half = INSET_ANCHOR;
    for &x in &[-half, half] {
        for &z in &[-half, half] {
            scene.spheres.push(Sphere {
                center: Vec3::new(x, 0.0, z),
                radius: ANCHOR_RADIUS,
                color: ANCHOR_COLOR,
            });
        }
    }
    for &y in &[-half, half] {
        scene.spheres.push(Sphere {
            center: Vec3::new(0.0, y, 0.0),
            radius: ANCHOR_RADIUS,
            color: ANCHOR_COLOR,
        });
    }
}

/// 一条带三角箭头的血流方向线。
fn push_arrow(scene: &mut Scene3D, from: Vec3, to: Vec3) {
    let delta = to - from;
    let dir = delta.normalized_or(Vec3::new(0.0, 0.0, 1.0));
    let perp = Vec3::new(dir.z, 0.0, -dir.x).normalized_or(Vec3::new(1.0, 0.0, 0.0));
    let base = to - dir * ARROW_HEAD_LENGTH;
    scene.polygons.push(Polygon {
        corners: vec![
            to,
            base + perp * ARROW_HEAD_HALF,
            base - perp * ARROW_HEAD_HALF,
        ],
        color: COLOR_ARROW,
    });
    scene.lines.push(Line {
        from,
        to: to - dir * (ARROW_HEAD_LENGTH * 0.7),
        color: COLOR_ARROW,
        width: ARROW_WIDTH,
        dashed: false,
    });
}

/// 构建心脏特写小窗场景（纯函数，读 `sim` 的心跳相位）。
pub(crate) fn build_inset(sim: &HeartCirculationSim) -> InsetScene {
    let beat = sim.beat();
    let mut scene = Scene3D::default();
    push_anchors(&mut scene);
    push_chambers(&mut scene, beat, INSET_SCALE, HEART_CENTER);
    push_valves(&mut scene, beat, INSET_SCALE, HEART_CENTER);
    for (from, to) in ARROWS {
        push_arrow(&mut scene, from, to);
    }
    for (chamber, at) in CHAMBERS.iter().zip(INSET_LABEL_AT) {
        scene.labels.push(Label {
            at,
            text: chamber.name,
            color: COLOR_LABEL,
            size: INSET_LABEL_SIZE,
        });
    }
    InsetScene {
        title: INSET_TITLE.to_owned(),
        caption: format!("{}；{}", INSET_CAPTION_BASE, phase_sentence(beat)),
        scene,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::heart_circulation::scene::{
        COLOR_BODY_GREEN, COLOR_LEFT_ATRIUM, COLOR_LEFT_VENTRICLE, COLOR_LUNG, COLOR_MYOCARDIUM,
        COLOR_RIGHT_ATRIUM, COLOR_RIGHT_VENTRICLE, COLOR_VALVE, VALVE_LINE_WIDTH, VALVES,
        add_heart_scene, transform,
    };
    use crate::heart_circulation::{
        BLOOD_PARTICLE_RADIUS, HeartCirculationSim, PHASE_DIASTOLE_SENTENCE,
        PHASE_SYSTOLE_SENTENCE, Simulation, atrium_scale, ventricle_scale,
    };
    use sci_core::{Rgba, Scene3D};

    fn make_sim() -> HeartCirculationSim {
        let mut sim = HeartCirculationSim::new();
        sim.reset(9);
        sim
    }

    fn set_beat(sim: &mut HeartCirculationSim, beat: f64) {
        sim.flow_time = beat * 60.0 / sim.heart_rate();
    }

    fn main_scene_of(sim: &HeartCirculationSim) -> Scene3D {
        let mut scene = Scene3D::default();
        add_heart_scene(sim, &mut scene);
        scene
    }

    fn anchor_centers(scene: &Scene3D) -> Vec<Vec3> {
        scene
            .spheres
            .iter()
            .filter(|s| s.color == Rgba::with_alpha(0, 0, 0, 0) && (s.radius - 0.01).abs() < 1e-6)
            .map(|s| s.center)
            .collect()
    }

    fn is_anchor(sphere: &Sphere) -> bool {
        sphere.color == Rgba::with_alpha(0, 0, 0, 0)
    }

    /// 与 `sci-viz` 的 `scene_bounds` 同口径（球 + 线端点），验证取景稳定。
    fn bounds(scene: &Scene3D) -> ([f32; 6], f32) {
        let mut min = Vec3::new(f32::INFINITY, f32::INFINITY, f32::INFINITY);
        let mut max = Vec3::new(f32::NEG_INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY);
        let mut extend = |point: Vec3, pad: f32| {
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
        };
        for sphere in &scene.spheres {
            extend(sphere.center, sphere.radius.max(0.0));
        }
        for line in &scene.lines {
            extend(line.from, 0.0);
            extend(line.to, 0.0);
        }
        let center = (min + max) * 0.5;
        let mut radius = 0.5_f32;
        for sphere in &scene.spheres {
            radius = radius.max((sphere.center - center).length() + sphere.radius.max(0.0));
        }
        for line in &scene.lines {
            for point in [line.from, line.to] {
                radius = radius.max((point - center).length());
            }
        }
        ([min.x, min.y, min.z, max.x, max.y, max.z], radius)
    }

    fn assert_inside_anchor(scene: &Scene3D) {
        for sphere in &scene.spheres {
            if is_anchor(sphere) {
                continue;
            }
            let reach = sphere.center.length() + sphere.radius;
            assert!(
                reach <= INSET_ANCHOR + 1e-3,
                "球 {:?} r={} 超出锚点 {INSET_ANCHOR}",
                sphere.center,
                sphere.radius
            );
        }
        for line in &scene.lines {
            for point in [line.from, line.to] {
                assert!(
                    point.length() <= INSET_ANCHOR + 1e-3,
                    "线端点 {point:?} 超出锚点 {INSET_ANCHOR}"
                );
            }
        }
        for polygon in &scene.polygons {
            for corner in &polygon.corners {
                assert!(
                    corner.length() <= INSET_ANCHOR + 1e-3,
                    "多边形顶点 {corner:?} 超出锚点 {INSET_ANCHOR}"
                );
            }
        }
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
            assert!(polygon.corners.len() >= 3, "{context}: 多边形少于 3 个顶点");
            for corner in &polygon.corners {
                assert!(corner.is_finite(), "{context}: 多边形顶点非有限 {corner:?}");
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

    fn chamber_sphere(scene: &Scene3D, color: Rgba) -> &Sphere {
        scene
            .spheres
            .iter()
            .find(|s| s.color == color)
            .expect("chamber sphere")
    }

    /// 场景里的 8 根瓣叶线，按 `VALVES` 顺序每 2 根一组。
    fn valve_leaflet_pairs(scene: &Scene3D) -> Vec<Vec<&Line>> {
        let lines: Vec<&Line> = scene
            .lines
            .iter()
            .filter(|l| l.color == COLOR_VALVE)
            .collect();
        lines.chunks(2).map(|chunk| chunk.to_vec()).collect()
    }

    fn nearest_valve_endpoint(scene: &Scene3D, valve_index: usize) -> f32 {
        let pairs = valve_leaflet_pairs(scene);
        let center = transform(VALVES[valve_index].center, HEART_CENTER, INSET_SCALE);
        let leaflet = pairs.get(valve_index).expect("valve leaflets");
        assert_eq!(leaflet.len(), 2, "每扇瓣膜 2 片瓣叶");
        leaflet
            .iter()
            .flat_map(|l| [l.from, l.to])
            .map(|point| (point - center).length())
            .fold(f32::INFINITY, f32::min)
    }

    #[test]
    fn inset_title_caption_and_phase_sentence_follow_the_beat() {
        let mut sim = make_sim();
        assert_eq!(INSET_TITLE, "心脏特写：四腔与瓣膜 (heart close-up)");
        assert_eq!(
            INSET_CAPTION_BASE,
            "右心 → 肺（肺循环）；左心 → 全身（体循环）；瓣膜保证血液单向流动"
        );

        set_beat(&mut sim, 0.2);
        let systole = build_inset(&sim);
        assert_eq!(systole.title, INSET_TITLE);
        assert_eq!(
            systole.caption,
            format!("{}；{}", INSET_CAPTION_BASE, PHASE_SYSTOLE_SENTENCE)
        );
        assert!(systole.caption.starts_with(INSET_CAPTION_BASE));
        assert!(systole.caption.contains("当前收缩期"));
        assert_eq!(sim.output().inset, Some(systole.clone()));

        set_beat(&mut sim, 0.7);
        let diastole = build_inset(&sim);
        assert_eq!(diastole.title, INSET_TITLE);
        assert_eq!(
            diastole.caption,
            format!("{}；{}", INSET_CAPTION_BASE, PHASE_DIASTOLE_SENTENCE)
        );
        assert!(diastole.caption.contains("当前舒张期"));
        assert_ne!(systole.caption, diastole.caption);
        assert_ne!(systole.scene, diastole.scene);

        // 切换路径高亮模式不改变特写标题/说明
        for mode_id in ["cycle_all", "pulmonary", "systemic"] {
            sim.trigger_action(mode_id).expect("mode");
            let inset = build_inset(&sim);
            assert_eq!(inset.title, diastole.title);
            assert_eq!(inset.caption, diastole.caption);
            assert_eq!(inset.scene, diastole.scene, "特写不随模式变化");
        }
    }

    #[test]
    fn inset_shows_scaled_chambers_labels_arrows_and_six_anchors() {
        let mut sim = make_sim();
        set_beat(&mut sim, 0.2);
        let beat = sim.beat();
        let inset = build_inset(&sim);
        let scene = &inset.scene;
        assert_scene_finite(scene, "inset");

        // 四腔放大 1.7 倍，右心在画面左侧、左心在画面右侧
        let ra = chamber_sphere(scene, COLOR_RIGHT_ATRIUM);
        let rv = chamber_sphere(scene, COLOR_RIGHT_VENTRICLE);
        let la = chamber_sphere(scene, COLOR_LEFT_ATRIUM);
        let lv = chamber_sphere(scene, COLOR_LEFT_VENTRICLE);
        assert!(ra.center.x < 0.0 && rv.center.x < 0.0);
        assert!(la.center.x > 0.0 && lv.center.x > 0.0);
        assert!(ra.center.z > rv.center.z && la.center.z > lv.center.z);
        assert!((ra.radius - 0.9 * INSET_SCALE * atrium_scale(beat)).abs() < 1e-4);
        assert!((rv.radius - 1.3 * INSET_SCALE * ventricle_scale(beat)).abs() < 1e-4);
        assert!((la.radius - 0.9 * INSET_SCALE * atrium_scale(beat)).abs() < 1e-4);
        assert!((lv.radius - 1.35 * INSET_SCALE * ventricle_scale(beat)).abs() < 1e-4);
        // 位置是主场景心脏中心相对坐标的 1.7 倍
        let ra_main = CHAMBERS
            .iter()
            .find(|c| c.name == "右心房 (right atrium)")
            .expect("RA");
        let expected = transform(ra_main.center, HEART_CENTER, INSET_SCALE);
        assert!((ra.center - expected).length() < 1e-5);

        // 四个腔室名称标签
        let mut labels: Vec<&str> = scene.labels.iter().map(|l| l.text).collect();
        labels.sort_unstable();
        let mut expected_labels = vec![
            "右心房 (right atrium)",
            "右心室 (right ventricle)",
            "左心房 (left atrium)",
            "左心室 (left ventricle)",
        ];
        expected_labels.sort_unstable();
        assert_eq!(labels, expected_labels);
        assert_eq!(scene.labels.len(), 4);

        // 四条流动方向箭头（每条 1 个三角多边形 + 1 根杆线）与四扇瓣膜（8 根黄线）
        assert_eq!(scene.polygons.len(), 4);
        for polygon in &scene.polygons {
            assert_eq!(polygon.corners.len(), 3);
            assert_eq!(polygon.color, COLOR_ARROW);
        }
        assert_eq!(
            scene
                .lines
                .iter()
                .filter(|l| l.color == COLOR_ARROW)
                .count(),
            4
        );
        assert_eq!(
            scene
                .lines
                .iter()
                .filter(|l| l.color == COLOR_VALVE)
                .count(),
            8
        );
        for line in scene.lines.iter().filter(|l| l.color == COLOR_VALVE) {
            assert!((line.width - VALVE_LINE_WIDTH * INSET_SCALE).abs() < 1e-4);
        }
        // 6 个透明锚点，且所有几何都落在锚点范围内
        let anchors = anchor_centers(scene);
        assert_eq!(anchors.len(), 6);
        for x in [-INSET_ANCHOR, INSET_ANCHOR] {
            for z in [-INSET_ANCHOR, INSET_ANCHOR] {
                assert!(
                    anchors
                        .iter()
                        .any(|p| (*p - Vec3::new(x, 0.0, z)).length() < 1e-5)
                );
            }
        }
        for y in [-INSET_ANCHOR, INSET_ANCHOR] {
            assert!(
                anchors
                    .iter()
                    .any(|p| (*p - Vec3::new(0.0, y, 0.0)).length() < 1e-5)
            );
        }
        assert_inside_anchor(scene);
        // 特写里只有心脏（4 腔 + 瓣膜 + 箭头 + 锚点），没有肺/组织/血细胞
        assert_eq!(scene.spheres.len(), 6 + 4);
        assert!(
            !scene
                .spheres
                .iter()
                .any(|s| s.color == COLOR_LUNG || s.color == COLOR_BODY_GREEN)
        );
        assert!(
            !scene
                .spheres
                .iter()
                .any(|s| (s.radius - BLOOD_PARTICLE_RADIUS).abs() < 1e-5)
        );
        assert!(!scene.lines.iter().any(|l| l.color == COLOR_MYOCARDIUM));
    }

    #[test]
    fn inset_valves_match_main_scene_phase() {
        let mut sim = make_sim();
        for (beat, systole) in [(0.2, true), (0.7, false)] {
            set_beat(&mut sim, beat);
            let inset = build_inset(&sim);
            let main = main_scene_of(&sim);
            assert_eq!(
                inset
                    .scene
                    .lines
                    .iter()
                    .filter(|l| l.color == COLOR_VALVE)
                    .count(),
                8
            );
            let main_pairs = valve_leaflet_pairs(&main);
            assert_eq!(main_pairs.len(), 4, "主场景四扇瓣膜");
            for (index, valve) in VALVES.iter().enumerate() {
                let inset_nearest = nearest_valve_endpoint(&inset.scene, index);
                let main_center = valve.center;
                let main_leaflet = main_pairs.get(index).expect("主场景瓣叶");
                assert_eq!(main_leaflet.len(), 2, "主场景每扇瓣膜 2 片瓣叶");
                let main_nearest = main_leaflet
                    .iter()
                    .flat_map(|l| [l.from, l.to])
                    .map(|point| (point - main_center).length())
                    .fold(f32::INFINITY, f32::min);
                // 瓣膜开合与主场景同相位：房室瓣舒张期开、动脉瓣收缩期开
                let should_open = if valve.av { !systole } else { systole };
                if should_open {
                    assert!(
                        inset_nearest > 0.5,
                        "beat {beat} 瓣膜应打开（inset nearest {inset_nearest}）"
                    );
                    assert!(main_nearest > 0.3, "beat {beat} 主场景瓣膜应打开");
                } else {
                    assert!(
                        inset_nearest < 1e-4,
                        "beat {beat} 瓣膜应关闭（inset nearest {inset_nearest}）"
                    );
                    assert!(main_nearest < 1e-4, "beat {beat} 主场景瓣膜应关闭");
                }
                // 主场景与特写的开关判定一致
                assert_eq!(inset_nearest > 0.5, main_nearest > 0.3);
            }
        }
    }

    #[test]
    fn inset_chambers_pulse_with_the_same_phase() {
        let mut sim = make_sim();
        set_beat(&mut sim, 0.2);
        let systole = build_inset(&sim);
        set_beat(&mut sim, 0.7);
        let diastole = build_inset(&sim);
        for color in [COLOR_RIGHT_VENTRICLE, COLOR_LEFT_VENTRICLE] {
            let v_sys = chamber_sphere(&systole.scene, color).radius;
            let v_dia = chamber_sphere(&diastole.scene, color).radius;
            assert!(v_dia > v_sys, "舒张期心室恢复变大");
        }
        for color in [COLOR_RIGHT_ATRIUM, COLOR_LEFT_ATRIUM] {
            let a_sys = chamber_sphere(&systole.scene, color).radius;
            let a_dia = chamber_sphere(&diastole.scene, color).radius;
            assert!(a_sys > a_dia, "收缩期心房充盈变大（与心室反相）");
        }
        // 与心室/心房缩放函数完全一致
        let rv = chamber_sphere(&systole.scene, COLOR_RIGHT_VENTRICLE);
        assert!((rv.radius - 1.3 * INSET_SCALE * ventricle_scale(0.2)).abs() < 1e-4);
        let la = chamber_sphere(&diastole.scene, COLOR_LEFT_ATRIUM);
        assert!((la.radius - 0.9 * INSET_SCALE * atrium_scale(0.7)).abs() < 1e-4);
    }

    #[test]
    fn inset_anchors_and_bounds_are_stable_across_modes_phases_and_times() {
        let mut sim = make_sim();
        let reference_anchors = anchor_centers(&build_inset(&sim).scene);
        let reference_bounds = bounds(&build_inset(&sim).scene);
        assert_eq!(reference_anchors.len(), 6);
        assert_eq!(
            reference_anchors,
            anchor_centers(&build_inset(&sim).scene),
            "相同状态锚点一致"
        );

        for mode_id in ["cycle_all", "pulmonary", "systemic"] {
            sim.trigger_action(mode_id).expect("mode");
            for time in [0.0, 0.05, 0.16, 0.3, 0.56, 0.8, 1.3, 7.7] {
                sim.flow_time = time;
                let inset = build_inset(&sim);
                assert_eq!(inset.title, INSET_TITLE);
                assert_scene_finite(&inset.scene, &format!("{mode_id} t={time}"));
                assert_eq!(anchor_centers(&inset.scene), reference_anchors);
                assert_eq!(bounds(&inset.scene), reference_bounds, "取景包围盒不漂移");
                assert_inside_anchor(&inset.scene);
            }
        }

        // 非有限时间安全且等同于 0 相位
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            sim.flow_time = bad;
            let inset = build_inset(&sim);
            assert_scene_finite(&inset.scene, "non-finite flow_time");
            assert_eq!(anchor_centers(&inset.scene), reference_anchors);
            assert_eq!(bounds(&inset.scene), reference_bounds);
            assert_eq!(
                inset.caption,
                format!("{}；{}", INSET_CAPTION_BASE, PHASE_SYSTOLE_SENTENCE)
            );
            assert_eq!(inset.scene, build_inset(&make_sim()).scene);
        }
    }
}
