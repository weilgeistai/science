//! Inset close-up of the cell structure simulation.
//!
//! With nothing selected the inset shows the whole-cell overview (the same
//! scene as the main canvas); with an organelle selected it shows a 2.2×
//! close-up of that organelle at the origin, pulsing with the selection
//! highlight, plus its name label at the top. Transparent anchor spheres pin
//! the framing bounds so the pulsing close-up never wobbles the camera.

use crate::biology::cell_structure::scene::{
    COLOR_LABEL, INSET_SCALE, add_cell_scene, highlight_pulse, inset_anchor, push_organelle,
};
use crate::biology::cell_structure::{CellStructureSim, find_organelle};
use sci_core::{InsetScene, Label, Rgba, Scene3D, Sphere, Vec3};

/// 未选中时的特写小窗标题（钉死文案）。
pub(crate) const INSET_TITLE_OVERVIEW: &str = "整细胞全景 (whole cell overview)";
/// 未选中时的特写小窗说明（钉死文案）。
pub(crate) const INSET_CAPTION_OVERVIEW: &str = "点左侧的细胞器按钮，右上角放大看它的结构";
/// 选中细胞器时的特写小窗标题（钉死文案）。
pub(crate) const INSET_TITLE_CLOSEUP: &str = "细胞器特写 (organelle close-up)";

/// 透明锚点球的半径与颜色。
const ANCHOR_RADIUS: f32 = 0.01;
const ANCHOR_COLOR: Rgba = Rgba::with_alpha(0, 0, 0, 0);
/// 选中细胞器名称标签的字号。
const CLOSEUP_LABEL_SIZE: f32 = 12.0;

/// 透明锚点：xz 四角 + y 两极点。所有细胞器几何都落在以原点为中心、
/// 半边长 `half` 的立方体内，因此包围盒恒为 ±(`half` + 锚点半径)，
/// 脉冲缩放不会改变取景。
fn push_anchors(scene: &mut Scene3D, half: f32) {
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

/// 构建特写小窗场景（纯函数，读 `sim` 的细胞类型 / 选中 / 时间）。
pub(crate) fn build_inset(sim: &CellStructureSim) -> InsetScene {
    let Some(organelle) = sim.selected.and_then(find_organelle) else {
        let mut scene = Scene3D::default();
        add_cell_scene(sim, &mut scene);
        return InsetScene {
            title: INSET_TITLE_OVERVIEW.to_owned(),
            caption: INSET_CAPTION_OVERVIEW.to_owned(),
            scene,
        };
    };
    let anchor = inset_anchor(organelle.id);
    let mut scene = Scene3D::default();
    push_anchors(&mut scene, anchor);
    push_organelle(
        &mut scene,
        organelle.id,
        Vec3::ZERO,
        INSET_SCALE,
        highlight_pulse(sim.time),
        sim.time,
    );
    scene.labels.push(Label {
        at: Vec3::new(0.0, 0.0, anchor + 0.5),
        text: organelle.name,
        color: COLOR_LABEL,
        size: CLOSEUP_LABEL_SIZE,
    });
    InsetScene {
        title: INSET_TITLE_CLOSEUP.to_owned(),
        caption: format!("{}：{}", organelle.name, organelle.function),
        scene,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::biology::cell_structure::scene::{
        CELL_WALL_HALF, COLOR_CELL_WALL, COLOR_MITOCHONDRION, COLOR_NUCLEOLUS, COLOR_NUCLEUS,
        PULSE_RATE, add_cell_scene, highlight_pulse, lighten,
    };
    use crate::biology::cell_structure::{CellType, available_organelles};
    use sci_core::{Rgba, Scene3D, Simulation};

    const TIME_PEAK: f64 = std::f64::consts::FRAC_PI_2 / PULSE_RATE;
    const TIME_TROUGH: f64 = 3.0 * std::f64::consts::FRAC_PI_2 / PULSE_RATE;

    fn sim_of(cell_type: CellType) -> CellStructureSim {
        let mut sim = CellStructureSim::new();
        sim.reset(3);
        if cell_type == CellType::Plant {
            sim.trigger_action("plant_cell").expect("switch to plant");
        }
        sim
    }

    /// 透明锚点球的位置（颜色 alpha 0、半径 0.01）。
    fn anchor_centers(scene: &Scene3D) -> Vec<Vec3> {
        scene
            .spheres
            .iter()
            .filter(|s| s.color == Rgba::with_alpha(0, 0, 0, 0) && (s.radius - 0.01).abs() < 1e-6)
            .map(|s| s.center)
            .collect()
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

    /// 选中细胞器的几何全部落在以原点为中心、半径 `anchor` 的球内。
    fn assert_inside_anchor(scene: &Scene3D, anchor: f32) {
        for sphere in &scene.spheres {
            if sphere.color == Rgba::with_alpha(0, 0, 0, 0) {
                continue;
            }
            let reach = sphere.center.length() + sphere.radius;
            assert!(
                reach <= anchor + 1e-3,
                "球 {:?} r={} 超出锚点 {anchor}",
                sphere.center,
                sphere.radius
            );
        }
        for line in &scene.lines {
            for point in [line.from, line.to] {
                assert!(
                    point.length() <= anchor + 1e-3,
                    "线端点 {point:?} 超出锚点 {anchor}"
                );
            }
        }
        for polygon in &scene.polygons {
            for corner in &polygon.corners {
                assert!(
                    corner.length() <= anchor + 1e-3,
                    "多边形顶点 {corner:?} 超出锚点 {anchor}"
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

    #[test]
    fn unselected_inset_shows_whole_cell_overview() {
        for cell_type in [CellType::Animal, CellType::Plant] {
            let mut sim = sim_of(cell_type);
            let mut expected_scene = Scene3D::default();
            add_cell_scene(&sim, &mut expected_scene);
            let inset = build_inset(&sim);
            assert_eq!(inset.title, INSET_TITLE_OVERVIEW);
            assert_eq!(inset.caption, INSET_CAPTION_OVERVIEW);
            assert_eq!(inset.scene, expected_scene, "未选中时特写即整细胞主场景");
            assert!(anchor_centers(&inset.scene).is_empty());
            // output() 恒带 inset，且与 build_inset 一致
            let output = sim.output();
            assert_eq!(output.inset, Some(inset));
            // 时间推进后仍是同一张全景（未选中无脉冲）
            sim.time = 1.3;
            let later = build_inset(&sim);
            assert_eq!(later.title, INSET_TITLE_OVERVIEW);
            assert_eq!(later.caption, INSET_CAPTION_OVERVIEW);
            assert_eq!(later.scene, expected_scene);
        }
    }

    #[test]
    fn selected_inset_shows_scaled_closeup_with_title_and_caption() {
        let mut sim = sim_of(CellType::Animal);
        sim.trigger_action("nucleus").expect("select nucleus");
        sim.time = TIME_PEAK;
        let inset = build_inset(&sim);
        assert_eq!(inset.title, INSET_TITLE_CLOSEUP);
        assert_eq!(
            inset.caption,
            "细胞核 (nucleus)：细胞的「控制中心」：储存遗传物质 DNA，指挥细胞的活动"
        );
        // 顶部名称标签
        assert_eq!(inset.scene.labels.len(), 1);
        let label = inset.scene.labels[0];
        assert_eq!(label.text, "细胞核 (nucleus)");
        assert_eq!(label.at.x, 0.0);
        assert_eq!(label.at.y, 0.0);
        assert!(label.at.z > 0.0);

        // 2.2 倍放大 + 脉冲（峰值 1.1），颜色提亮 30%
        let lit_nucleus = lighten(COLOR_NUCLEUS, 0.30);
        let nucleus_sphere = inset
            .scene
            .spheres
            .iter()
            .find(|s| s.color == lit_nucleus)
            .expect("高亮细胞核球");
        assert_eq!(nucleus_sphere.center, Vec3::ZERO);
        let expected_radius = 1.6 * INSET_SCALE * 1.1;
        assert!(
            (nucleus_sphere.radius - expected_radius).abs() < 1e-3,
            "特写半径 {}",
            nucleus_sphere.radius
        );
        let lit_nucleolus = lighten(COLOR_NUCLEOLUS, 0.30);
        let nucleolus = inset
            .scene
            .spheres
            .iter()
            .find(|s| s.color == lit_nucleolus)
            .expect("高亮核仁球");
        assert!((nucleolus.radius - 0.6 * INSET_SCALE * 1.1).abs() < 1e-3);

        // 特写里只有选中细胞器 + 透明锚点，没有细胞膜和其它细胞器
        assert!(!inset.scene.spheres.iter().any(|s| s.color == COLOR_NUCLEUS));
        assert!(
            !inset
                .scene
                .spheres
                .iter()
                .any(|s| s.radius > 7.0 && s.color.a > 0),
            "特写里不应有细胞膜"
        );
        assert!(!inset.scene.lines.iter().any(|l| l.color == COLOR_CELL_WALL));
        assert!(
            !inset
                .scene
                .spheres
                .iter()
                .any(|s| s.color == lighten(COLOR_MITOCHONDRION, 0.30))
        );
        assert_eq!(inset.scene.spheres.len(), 8, "6 个锚点 + 细胞核 + 核仁");
        assert!(inset.scene.lines.is_empty());
        assert!(inset.scene.polygons.is_empty());

        // 透明锚点：xz 四角 + y 两极点，保证脉冲期间包围盒稳定
        let anchor = inset_anchor("nucleus");
        assert!((anchor - 4.0).abs() < 1e-6, "细胞核锚点 ±4：{anchor}");
        let points = anchor_centers(&inset.scene);
        assert_eq!(points.len(), 6);
        for x in [-anchor, anchor] {
            for z in [-anchor, anchor] {
                assert!(
                    points
                        .iter()
                        .any(|p| (*p - Vec3::new(x, 0.0, z)).length() < 1e-5),
                    "缺少锚点 ({x}, 0, {z})"
                );
            }
        }
        for y in [-anchor, anchor] {
            assert!(
                points
                    .iter()
                    .any(|p| (*p - Vec3::new(0.0, y, 0.0)).length() < 1e-5),
                "缺少锚点 (0, {y}, 0)"
            );
        }
        assert_inside_anchor(&inset.scene, anchor);
        let peak_bounds = bounds(&inset.scene);

        // 谷值时刻：半径变小、颜色仍提亮；包围盒（取景）不变
        sim.time = TIME_TROUGH;
        let trough = build_inset(&sim);
        assert_eq!(trough.title, INSET_TITLE_CLOSEUP);
        let trough_nucleus = trough
            .scene
            .spheres
            .iter()
            .find(|s| s.color == lit_nucleus)
            .expect("谷值细胞核");
        assert!(
            (trough_nucleus.radius - 1.6 * INSET_SCALE * 0.9).abs() < 1e-3,
            "谷值半径 {}",
            trough_nucleus.radius
        );
        assert!(trough_nucleus.radius < nucleus_sphere.radius);
        assert_eq!(bounds(&trough.scene), peak_bounds, "脉冲期间取景包围盒不变");
    }

    #[test]
    fn every_organelle_has_a_finite_stable_closeup() {
        for cell_type in [CellType::Animal, CellType::Plant] {
            let mut sim = sim_of(cell_type);
            for organelle in available_organelles(cell_type) {
                sim.trigger_action(organelle.id).expect("select organelle");
                let anchor = inset_anchor(organelle.id);
                let mut reference_bounds = None;
                for time in [0.0, 0.11, TIME_PEAK, TIME_TROUGH, 1.7] {
                    sim.time = time;
                    let inset = build_inset(&sim);
                    assert_eq!(inset.title, INSET_TITLE_CLOSEUP, "{}", organelle.id);
                    assert_eq!(
                        inset.caption,
                        format!("{}：{}", organelle.name, organelle.function),
                        "{}",
                        organelle.id
                    );
                    assert_eq!(inset.scene.labels.len(), 1, "{}", organelle.id);
                    assert_eq!(inset.scene.labels[0].text, organelle.name);
                    assert_scene_finite(&inset.scene, organelle.id);
                    assert_eq!(
                        anchor_centers(&inset.scene).len(),
                        6,
                        "{} 应有 6 个透明锚点",
                        organelle.id
                    );
                    assert_inside_anchor(&inset.scene, anchor);
                    let current = bounds(&inset.scene);
                    match reference_bounds {
                        None => reference_bounds = Some(current),
                        Some(reference) => assert_eq!(
                            current, reference,
                            "{} t={time} 特写包围盒漂移",
                            organelle.id
                        ),
                    }
                }
                sim.trigger_action(organelle.id).expect("toggle off");
            }
        }
    }

    #[test]
    fn all_primitives_are_finite_across_states_and_times() {
        let times = [0.0, 0.05, 0.37, TIME_PEAK, TIME_TROUGH, 4.2];
        for cell_type in [CellType::Animal, CellType::Plant] {
            let mut sim = sim_of(cell_type);
            for time in times {
                sim.time = time;
                let output = sim.output();
                assert_scene_finite(&output.scene, "主场景未选中");
                let inset = output.inset.expect("恒带 inset");
                assert_eq!(inset.title, INSET_TITLE_OVERVIEW);
                assert_scene_finite(&inset.scene, "全景 inset");
            }
            for organelle in available_organelles(cell_type) {
                sim.trigger_action(organelle.id).expect("select organelle");
                for time in times {
                    sim.time = time;
                    let output = sim.output();
                    assert_scene_finite(&output.scene, organelle.id);
                    let inset = output.inset.expect("恒带 inset");
                    assert_eq!(inset.title, INSET_TITLE_CLOSEUP);
                    assert_scene_finite(&inset.scene, organelle.id);
                }
                sim.trigger_action(organelle.id).expect("toggle off");
            }
        }
        // 非有限时间也不能产生非有限图元
        let mut sim = sim_of(CellType::Plant);
        sim.trigger_action("nucleus").expect("select nucleus");
        sim.time = f64::NAN;
        let output = sim.output();
        assert_scene_finite(&output.scene, "NaN time 主场景");
        let inset = output.inset.expect("恒带 inset");
        assert_scene_finite(&inset.scene, "NaN time inset");
        // 脉冲系数本身对非有限时间有兜底
        assert_eq!(highlight_pulse(f64::NAN), 1.0);
    }

    // 让测试能直接看到主场景的细胞壁半尺寸常量，确保锚点覆盖它。
    #[test]
    fn wall_anchor_covers_the_wireframe_box() {
        let half = CELL_WALL_HALF;
        let corner = Vec3::new(half.x, half.y, half.z).length();
        let max_reach = corner * INSET_SCALE * (1.0 + 0.10);
        let anchor = inset_anchor("cell_wall");
        assert!(
            max_reach <= anchor + 1e-3,
            "细胞壁角点 {max_reach} 超出锚点 {anchor}"
        );
        let mut sim = sim_of(CellType::Plant);
        sim.trigger_action("cell_wall").expect("select cell wall");
        sim.time = TIME_PEAK;
        let inset = build_inset(&sim);
        assert_inside_anchor(&inset.scene, anchor);
        assert_eq!(inset.scene.lines.len(), 12, "特写细胞壁 12 条棱");
    }
}
