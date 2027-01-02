//! Inset window of the water filter simulation.
//!
//! With nothing selected the inset shows the whole filter overview (the same
//! scene as the main canvas); with a layer selected it shows a 2× close-up of
//! that layer's packed media and its trapped contaminants at the origin,
//! pulsing with the selection highlight, plus a label at the top. Six
//! transparent anchor spheres pin the framing cube so the pulsing close-up
//! never wobbles the inset camera.

use crate::water_filter::batch::{cycle_time, layer_center_z, layout};
use crate::water_filter::scene::{
    HIGHLIGHT_LIGHTEN, INSET_SCALE, LayerView, add_filter_scene, highlight_pulse, lighten,
    push_contaminant, push_layer_media,
};
use crate::water_filter::{Layer, WaterFilterSim};
use sci_core::{InsetScene, Label, Rgba, Scene3D, Sphere, Vec3};

/// 未选中过滤层时的特写小窗标题（钉死文案）。
pub(crate) const INSET_TITLE_OVERVIEW: &str = "滤水器全景 (filter overview)";
/// 未选中过滤层时的特写小窗说明（钉死文案）。
pub(crate) const INSET_CAPTION_OVERVIEW: &str = "点左侧的过滤层按钮，放大看这一层挡住了什么";
/// 选中过滤层时的特写小窗标题（钉死文案）。
pub(crate) const INSET_TITLE_CLOSEUP: &str = "过滤层特写 (filter layer close-up)";

/// 透明锚点球的半径与颜色。
const ANCHOR_RADIUS: f32 = 0.01;
const ANCHOR_COLOR: Rgba = Rgba::with_alpha(0, 0, 0, 0);
/// 选中过滤层名称标签的字号。
const CLOSEUP_LABEL_SIZE: f32 = 12.0;

/// 每层特写的透明锚点半边长：覆盖该层介质与污染物在最大脉冲（×1.1）下
/// 的包围半径，使取景包围盒恒为 ±(`anchor` + 锚点半径)。
pub(crate) const fn inset_anchor(layer: Layer) -> f32 {
    match layer {
        Layer::Gravel => 8.8,
        Layer::Sand => 7.8,
        Layer::Carbon => 7.8,
        Layer::Membrane => 7.2,
    }
}

/// 透明锚点：xz 四角 + y 两极点。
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

/// 构建特写小窗场景（纯函数，读 `sim` 的选中层与时间）。
pub(crate) fn build_inset(sim: &WaterFilterSim) -> InsetScene {
    let Some(layer) = sim.selected else {
        let mut scene = Scene3D::default();
        add_filter_scene(sim, &mut scene);
        return InsetScene {
            title: INSET_TITLE_OVERVIEW.to_owned(),
            caption: INSET_CAPTION_OVERVIEW.to_owned(),
            scene,
        };
    };
    let layout = layout();
    let anchor = inset_anchor(layer);
    let t = cycle_time(sim.time);
    let pulse = highlight_pulse(sim.time);
    let mut scene = Scene3D::default();
    push_anchors(&mut scene, anchor);
    let view = LayerView {
        origin: Vec3::ZERO,
        center: Vec3::new(0.0, 0.0, layer_center_z(layer)),
        position_scale: INSET_SCALE,
        size_scale: INSET_SCALE * pulse,
        lighten: HIGHLIGHT_LIGHTEN,
    };
    push_layer_media(&mut scene, layer, layout, view);
    for contaminant in layout.contaminants_of(layer) {
        if t >= contaminant.capture_time {
            push_contaminant(&mut scene, contaminant, contaminant.capture, view);
        }
    }
    scene.labels.push(Label {
        at: Vec3::new(0.0, 0.0, anchor + 0.5),
        text: layer.name(),
        color: lighten(layer.color(), 0.25),
        size: CLOSEUP_LABEL_SIZE,
    });
    InsetScene {
        title: INSET_TITLE_CLOSEUP.to_owned(),
        caption: format!(
            "{}：{}（{} {}/{}）",
            layer.name(),
            layer.removes_short(),
            layer.verb(),
            layout.captured_count(layer, t),
            layer.total()
        ),
        scene,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::water_filter::batch::{
        ADSORBATE_COLORS, CARBON_COLORS, CARBON_MEDIA_COUNT, DEBRIS_COLORS, GERM_COLORS,
        GRAVEL_COLORS, GRAVEL_MEDIA_COUNT, MEMBRANE_BEAD_COLORS, MEMBRANE_BEAD_COUNT,
        MEMBRANE_RADIUS, SAND_COLORS, SAND_MEDIA_COUNT, SILT_COLORS, layout,
    };
    use crate::water_filter::scene::{
        COLOR_BEAKER_GLASS, COLOR_CLEAN_DROPLET, COLOR_MEMBRANE_BOTTOM, COLOR_MEMBRANE_FIBER,
        COLOR_MEMBRANE_RING, COLOR_MEMBRANE_TOP, COLOR_SHELL_BAND, COLOR_SHELL_LINE,
        COLOR_SHELL_RING, HIGHLIGHT_LIGHTEN, INSET_SCALE, PULSE_RATE, add_filter_scene,
        highlight_pulse, lighten,
    };
    use crate::water_filter::{Layer, WaterFilterSim};
    use sci_core::Simulation;

    const TIME_PEAK: f64 = std::f64::consts::FRAC_PI_2 / PULSE_RATE;
    const TIME_TROUGH: f64 = 3.0 * std::f64::consts::FRAC_PI_2 / PULSE_RATE;

    const MEDIA_PALETTES: [&[Rgba]; 4] = [
        &GRAVEL_COLORS,
        &SAND_COLORS,
        &CARBON_COLORS,
        &MEMBRANE_BEAD_COLORS,
    ];

    fn sim_of(selected: Option<Layer>, time: f64) -> WaterFilterSim {
        let mut sim = WaterFilterSim::new();
        sim.reset(3);
        if let Some(layer) = selected {
            sim.trigger_action(layer.action_id()).expect("select layer");
        }
        sim.time = time;
        sim
    }

    const fn media_count(layer: Layer) -> usize {
        match layer {
            Layer::Gravel => GRAVEL_MEDIA_COUNT,
            Layer::Sand => SAND_MEDIA_COUNT,
            Layer::Carbon => CARBON_MEDIA_COUNT,
            Layer::Membrane => MEMBRANE_BEAD_COUNT,
        }
    }

    fn anchor_centers(scene: &Scene3D) -> Vec<Vec3> {
        scene
            .spheres
            .iter()
            .filter(|s| s.color == ANCHOR_COLOR && (s.radius - ANCHOR_RADIUS).abs() < 1e-6)
            .map(|s| s.center)
            .collect()
    }

    fn content_spheres(scene: &Scene3D) -> Vec<&Sphere> {
        scene
            .spheres
            .iter()
            .filter(|s| s.color != ANCHOR_COLOR)
            .collect()
    }

    fn content_lines(scene: &Scene3D) -> Vec<&sci_core::Line> {
        scene.lines.iter().collect()
    }

    fn mapped(layer: Layer, point: Vec3) -> Vec3 {
        (point - Vec3::new(0.0, 0.0, layer_center_z(layer))) * INSET_SCALE
    }

    fn sphere_at(scene: &Scene3D, center: Vec3) -> Option<&Sphere> {
        content_spheres(scene)
            .into_iter()
            .find(|s| (s.center - center).length() < 1e-3)
    }

    /// 与 `sci-viz::scene_bounds` 同口径（球 + 线端点），验证取景稳定。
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

    fn assert_inside_anchor(scene: &Scene3D, anchor: f32, context: &str) {
        for sphere in content_spheres(scene) {
            let reach = sphere.center.length() + sphere.radius;
            assert!(
                reach <= anchor + 1e-3,
                "{context}: 球 {:?} r={} 超出锚点 {anchor}",
                sphere.center,
                sphere.radius
            );
        }
        for line in &scene.lines {
            for point in [line.from, line.to] {
                assert!(
                    point.length() <= anchor + 1e-3,
                    "{context}: 线端点 {point:?} 超出锚点 {anchor}"
                );
            }
        }
        for polygon in &scene.polygons {
            for corner in &polygon.corners {
                assert!(
                    corner.length() <= anchor + 1e-3,
                    "{context}: 多边形顶点 {corner:?} 超出锚点 {anchor}"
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
                "{context}: 线端点非有限"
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

    fn expected_caption(layer: Layer, captured: usize) -> String {
        format!(
            "{}：{}（{} {}/{}）",
            layer.name(),
            layer.removes_short(),
            layer.verb(),
            captured,
            layer.total()
        )
    }

    #[test]
    fn unselected_inset_shows_filter_overview() {
        for time in [0.0, 3.4, 12.0, 23.9] {
            let sim = sim_of(None, time);
            let mut expected_scene = Scene3D::default();
            add_filter_scene(&sim, &mut expected_scene);
            let inset = build_inset(&sim);
            assert_eq!(inset.title, INSET_TITLE_OVERVIEW);
            assert_eq!(inset.title, "滤水器全景 (filter overview)");
            assert_eq!(inset.caption, INSET_CAPTION_OVERVIEW);
            assert_eq!(inset.caption, "点左侧的过滤层按钮，放大看这一层挡住了什么");
            assert_eq!(inset.scene, expected_scene, "未选中时特写即滤水器主场景");
            assert!(anchor_centers(&inset.scene).is_empty(), "全景没有透明锚点");
            let output = sim.output();
            assert_eq!(output.scene, expected_scene);
            assert_eq!(output.inset, Some(inset));
        }
        // 按钮选中再取消：回到全景。
        let mut sim = sim_of(None, 5.0);
        sim.trigger_action("sand").expect("select sand");
        assert_eq!(build_inset(&sim).title, INSET_TITLE_CLOSEUP);
        sim.trigger_action("sand").expect("toggle sand off");
        let overview = build_inset(&sim);
        assert_eq!(overview.title, INSET_TITLE_OVERVIEW);
        assert_eq!(overview.caption, INSET_CAPTION_OVERVIEW);
        assert!(anchor_centers(&overview.scene).is_empty());
    }

    #[test]
    fn selected_inset_shows_scaled_closeup_with_caption_and_only_that_layer() {
        for layer in Layer::ALL {
            let anchor = inset_anchor(layer);
            // t=0：没有污染物被截留，标题 / 说明 / 标签钉死。
            let fresh = build_inset(&sim_of(Some(layer), 0.0));
            assert_eq!(fresh.title, INSET_TITLE_CLOSEUP);
            assert_eq!(fresh.title, "过滤层特写 (filter layer close-up)");
            assert_eq!(fresh.caption, expected_caption(layer, 0));
            assert_eq!(fresh.scene.labels.len(), 1);
            let label = fresh.scene.labels[0];
            assert_eq!(label.text, layer.name());
            assert_eq!(label.at, Vec3::new(0.0, 0.0, anchor + 0.5));
            assert_eq!(label.color, lighten(layer.color(), 0.25));
            assert_eq!(label.size, CLOSEUP_LABEL_SIZE);
            assert_eq!(content_spheres(&fresh.scene).len(), media_count(layer));
            // 透明锚点：xz 四角 + y 两极点。
            let anchors = anchor_centers(&fresh.scene);
            assert_eq!(anchors.len(), 6);
            for x in [-anchor, anchor] {
                for z in [-anchor, anchor] {
                    assert!(
                        anchors
                            .iter()
                            .any(|a| (*a - Vec3::new(x, 0.0, z)).length() < 1e-5),
                        "{:?} 缺少锚点 ({x}, 0, {z})",
                        layer
                    );
                }
            }
            for y in [-anchor, anchor] {
                assert!(
                    anchors
                        .iter()
                        .any(|a| (*a - Vec3::new(0.0, y, 0.0)).length() < 1e-5),
                    "{:?} 缺少锚点 (0, {y}, 0)",
                    layer
                );
            }
            assert_scene_finite(&fresh.scene, layer.name());

            // t=12：全部截留后的说明与污染物几何。
            let full_sim = sim_of(Some(layer), 12.0);
            let full = build_inset(&full_sim);
            assert_eq!(full.title, INSET_TITLE_CLOSEUP);
            assert_eq!(full.caption, expected_caption(layer, layer.total()));
            let output = full_sim.output();
            assert_eq!(output.inset, Some(full.clone()));
            assert_eq!(output.readouts.len(), 5);
        }
    }

    #[test]
    fn selected_inset_media_is_scaled_and_isolated() {
        for layer in Layer::ALL {
            let anchor = inset_anchor(layer);
            let sim = sim_of(Some(layer), TIME_PEAK);
            let inset = build_inset(&sim);
            let scene = &inset.scene;
            let data = layout();
            let peak = highlight_pulse(TIME_PEAK);
            assert!((peak - 1.1).abs() < 1e-5);
            let center = Vec3::new(0.0, 0.0, layer_center_z(layer));

            // 每颗介质球：位置放大 2×，半径放大 2×1.1，颜色提亮 30%。
            for particle in data.media(layer) {
                let expected_center = (particle.center - center) * INSET_SCALE;
                let s = sphere_at(scene, expected_center).unwrap_or_else(|| {
                    panic!("{} 缺少放大后的介质球 {expected_center:?}", layer.name())
                });
                assert_eq!(s.color, lighten(particle.color, HIGHLIGHT_LIGHTEN));
                let expected_radius = particle.radius * INSET_SCALE * peak;
                assert!(
                    (s.radius - expected_radius).abs() < 1e-3,
                    "{} 介质半径 {} 应为 {expected_radius}",
                    layer.name(),
                    s.radius
                );
                // 坐标确实放大了：离层中心的距离是原来的 2 倍。
                let local = particle.center - center;
                let mapped_len = (s.center - Vec3::new(0.0, 0.0, local.z * INSET_SCALE)).length();
                let expected_xy = local.x.hypot(local.y) * INSET_SCALE;
                assert!(
                    (mapped_len - expected_xy).abs() < 1e-2 || local.x.hypot(local.y) < 1e-3,
                    "{} 放大比例不对: mapped={mapped_len} expected={expected_xy}",
                    layer.name()
                );
            }

            // 特写里没有别的层的介质（原色或提亮色都没有）。
            for (other_index, palette) in MEDIA_PALETTES.iter().enumerate() {
                if Layer::ALL[other_index] == layer {
                    continue;
                }
                for color in palette.iter() {
                    assert!(
                        !scene.spheres.iter().any(|s| s.color == *color),
                        "{:?} 特写不应含 {:?} 的原色介质",
                        layer,
                        Layer::ALL[other_index]
                    );
                    assert!(
                        !scene
                            .spheres
                            .iter()
                            .any(|s| s.color == lighten(*color, HIGHLIGHT_LIGHTEN)),
                        "{:?} 特写不应含 {:?} 的提亮介质",
                        layer,
                        Layer::ALL[other_index]
                    );
                }
            }
            // 没有滤柱壳、烧杯玻璃、净水、净水滴等主场景元素。
            for line in &scene.lines {
                for banned in [
                    COLOR_SHELL_RING,
                    COLOR_SHELL_BAND,
                    COLOR_SHELL_LINE,
                    COLOR_BEAKER_GLASS,
                ] {
                    assert_ne!(line.color, banned, "{:?} 特写不应有主场景线", layer);
                }
            }
            for polygon in &scene.polygons {
                if layer == Layer::Membrane {
                    assert!(
                        polygon.color == lighten(COLOR_MEMBRANE_TOP, HIGHLIGHT_LIGHTEN)
                            || polygon.color == lighten(COLOR_MEMBRANE_BOTTOM, HIGHLIGHT_LIGHTEN),
                        "膜层特写只应有膜片多边形"
                    );
                } else {
                    panic!("{:?} 特写不应有多边形", layer);
                }
            }
            assert!(!scene.spheres.iter().any(|s| s.color == COLOR_CLEAN_DROPLET));

            match layer {
                Layer::Membrane => {
                    // 两片半透明膜片 + 边缘环 + 8 条纤维线 + 12 颗纤维珠。
                    assert_eq!(scene.polygons.len(), 2);
                    let top = scene
                        .polygons
                        .iter()
                        .find(|p| p.color == lighten(COLOR_MEMBRANE_TOP, HIGHLIGHT_LIGHTEN))
                        .expect("膜片上表面");
                    let bottom = scene
                        .polygons
                        .iter()
                        .find(|p| p.color == lighten(COLOR_MEMBRANE_BOTTOM, HIGHLIGHT_LIGHTEN))
                        .expect("膜片下表面");
                    assert_eq!(top.corners.len(), 20);
                    let expected_radius = MEMBRANE_RADIUS * INSET_SCALE * peak;
                    for corner in &top.corners {
                        assert!(
                            (corner.x.hypot(corner.y) - expected_radius).abs() < 1e-3,
                            "特写膜片半径 {} 应为 {expected_radius}",
                            corner.x.hypot(corner.y)
                        );
                    }
                    let top_z = top.corners[0].z;
                    let bottom_z = bottom.corners[0].z;
                    assert!(top_z > bottom_z);
                    assert!((top_z - bottom_z - 0.24 * 2.0 * peak).abs() < 1e-3);
                    let fibers = scene
                        .lines
                        .iter()
                        .filter(|l| l.color == lighten(COLOR_MEMBRANE_FIBER, HIGHLIGHT_LIGHTEN))
                        .count();
                    assert_eq!(fibers, 8);
                    let ring = scene
                        .lines
                        .iter()
                        .filter(|l| l.color == lighten(COLOR_MEMBRANE_RING, HIGHLIGHT_LIGHTEN))
                        .count();
                    assert_eq!(ring, 24);
                    assert_eq!(content_spheres(scene).len(), MEMBRANE_BEAD_COUNT);
                    assert_eq!(content_lines(scene).len(), 8 + 24);
                }
                Layer::Gravel => {
                    assert!(scene.lines.is_empty(), "尚未截留时砾石特写没有线");
                    assert!(scene.polygons.is_empty());
                    assert_eq!(content_spheres(scene).len(), GRAVEL_MEDIA_COUNT);
                }
                Layer::Sand => {
                    assert!(scene.lines.is_empty());
                    assert!(scene.polygons.is_empty());
                    assert_eq!(content_spheres(scene).len(), SAND_MEDIA_COUNT);
                }
                Layer::Carbon => {
                    assert!(scene.lines.is_empty());
                    assert!(scene.polygons.is_empty());
                    assert_eq!(content_spheres(scene).len(), CARBON_MEDIA_COUNT);
                }
            }
            assert_inside_anchor(scene, anchor, layer.name());
            assert_scene_finite(scene, layer.name());
            // 提亮后的介质半径随脉冲：谷值更小，但颜色仍然提亮。
            let trough = build_inset(&sim_of(Some(layer), TIME_TROUGH));
            let particle = data.media(layer)[0];
            let mapped_center = (particle.center - center) * INSET_SCALE;
            let peak_sphere = sphere_at(scene, mapped_center).expect("peak media");
            let trough_sphere = sphere_at(&trough.scene, mapped_center).expect("trough media");
            assert!((peak_sphere.radius - particle.radius * INSET_SCALE * 1.1).abs() < 1e-3);
            assert!((trough_sphere.radius - particle.radius * INSET_SCALE * 0.9).abs() < 1e-3);
            assert_eq!(
                peak_sphere.color,
                lighten(particle.color, HIGHLIGHT_LIGHTEN)
            );
            assert_eq!(
                trough_sphere.color,
                lighten(particle.color, HIGHLIGHT_LIGHTEN)
            );
            assert!(peak_sphere.radius > trough_sphere.radius);
        }
    }

    #[test]
    fn selected_inset_shows_only_trapped_contaminants_progressively() {
        let data = layout();
        let debris_palette = DEBRIS_COLORS;
        let silt_palette = SILT_COLORS;
        let dot_palette = ADSORBATE_COLORS;
        let germ_palette = GERM_COLORS;

        // 砾石层：t=1.0 只截留了第 1 件（树叶），第 2 件 t=2.0 仍在落、不显示。
        let gravel_one = sim_of(Some(Layer::Gravel), 1.0);
        let inset = build_inset(&gravel_one);
        assert_eq!(inset.caption, expected_caption(Layer::Gravel, 1));
        assert!(inset.caption.contains("已拦截 1/3"));
        let center = Vec3::new(0.0, 0.0, layer_center_z(Layer::Gravel));
        let pulse = highlight_pulse(1.0);
        let leaf = data.contaminants_of(Layer::Gravel).next().expect("leaf");
        assert_eq!(
            leaf.shape,
            crate::water_filter::batch::ContaminantShape::Leaf
        );
        let leaf_pos = (leaf.capture - center) * INSET_SCALE;
        let leaf_sphere = sphere_at(&inset.scene, leaf_pos).expect("树叶");
        assert_eq!(leaf_sphere.color, lighten(leaf.color, HIGHLIGHT_LIGHTEN));
        assert!((leaf_sphere.radius - leaf.radius * INSET_SCALE * pulse).abs() < 1e-3);
        assert_eq!(
            inset
                .scene
                .spheres
                .iter()
                .filter(|s| debris_palette.contains(&s.color)
                    || debris_palette
                        .iter()
                        .any(|c| s.color == lighten(*c, HIGHLIGHT_LIGHTEN)))
                .count(),
            1,
            "只应显示已截留的第 1 件"
        );
        assert_eq!(inset.scene.lines.len(), 1, "树叶带 1 条茎线");
        // t=2.0：第 2 件（树枝）已截留、第 3 件还在下落（2.15 s 才截留）。
        let gravel_two = build_inset(&sim_of(Some(Layer::Gravel), 2.0));
        assert_eq!(gravel_two.caption, expected_caption(Layer::Gravel, 2));
        let debris_spheres = gravel_two
            .scene
            .spheres
            .iter()
            .filter(|s| {
                debris_palette
                    .iter()
                    .any(|c| s.color == lighten(*c, HIGHLIGHT_LIGHTEN))
            })
            .count();
        assert_eq!(debris_spheres, 2, "下落的第 3 件不进入特写");
        assert_eq!(gravel_two.scene.lines.len(), 2, "树叶茎 + 树枝");
        assert!(
            !gravel_two
                .scene
                .spheres
                .iter()
                .any(|s| s.color == lighten(debris_palette[2], HIGHLIGHT_LIGHTEN))
        );
        // t=12：3 件全部显示。
        let gravel_full = build_inset(&sim_of(Some(Layer::Gravel), 12.0));
        assert_eq!(gravel_full.caption, expected_caption(Layer::Gravel, 3));
        assert_eq!(
            content_spheres(&gravel_full.scene).len(),
            GRAVEL_MEDIA_COUNT + 3
        );
        assert_eq!(gravel_full.scene.lines.len(), 2);

        // 石英砂层：t=3.0 → 2/8；t=12 → 8/8。
        let sand_two = build_inset(&sim_of(Some(Layer::Sand), 3.0));
        assert_eq!(sand_two.caption, expected_caption(Layer::Sand, 2));
        assert!(sand_two.scene.lines.is_empty());
        assert_eq!(content_spheres(&sand_two.scene).len(), SAND_MEDIA_COUNT + 2);
        let sand_full = build_inset(&sim_of(Some(Layer::Sand), 12.0));
        assert_eq!(sand_full.caption, expected_caption(Layer::Sand, 8));
        assert_eq!(
            content_spheres(&sand_full.scene).len(),
            SAND_MEDIA_COUNT + 8
        );
        let silt_colors_present = silt_palette
            .iter()
            .filter(|c| {
                sand_full
                    .scene
                    .spheres
                    .iter()
                    .any(|s| s.color == lighten(**c, HIGHLIGHT_LIGHTEN))
            })
            .count();
        assert_eq!(silt_colors_present, 8);

        // 活性炭层：t=6.0 → 4/6（吸附）；t=12 → 6/6。
        let carbon_four = build_inset(&sim_of(Some(Layer::Carbon), 6.0));
        assert_eq!(carbon_four.caption, expected_caption(Layer::Carbon, 4));
        assert!(carbon_four.caption.contains("已吸附 4/6"));
        assert_eq!(
            content_spheres(&carbon_four.scene).len(),
            CARBON_MEDIA_COUNT + 4
        );
        let carbon_full = build_inset(&sim_of(Some(Layer::Carbon), 12.0));
        assert_eq!(carbon_full.caption, expected_caption(Layer::Carbon, 6));
        assert_eq!(
            content_spheres(&carbon_full.scene).len(),
            CARBON_MEDIA_COUNT + 6
        );
        for (dot, color) in data
            .contaminants_of(Layer::Carbon)
            .zip(dot_palette.iter().cycle())
        {
            assert_eq!(dot.color, *color);
            let mapped_pos = mapped(Layer::Carbon, dot.capture);
            let s = sphere_at(&carbon_full.scene, mapped_pos).expect("吸附点");
            assert_eq!(s.color, lighten(*color, HIGHLIGHT_LIGHTEN));
        }

        // 超滤膜层：t=7.0 → 2/4（每个细菌 2 球）；t=12 → 4/4。
        let membrane_two = build_inset(&sim_of(Some(Layer::Membrane), 7.0));
        assert_eq!(membrane_two.caption, expected_caption(Layer::Membrane, 2));
        assert_eq!(
            content_spheres(&membrane_two.scene).len(),
            MEMBRANE_BEAD_COUNT + 4
        );
        let membrane_full = build_inset(&sim_of(Some(Layer::Membrane), 12.0));
        assert_eq!(membrane_full.caption, expected_caption(Layer::Membrane, 4));
        assert_eq!(
            content_spheres(&membrane_full.scene).len(),
            MEMBRANE_BEAD_COUNT + 8
        );
        let pulse12 = highlight_pulse(12.0);
        for (i, germ) in data.contaminants_of(Layer::Membrane).enumerate() {
            let color = lighten(germ.color, HIGHLIGHT_LIGHTEN);
            let mapped_pos = mapped(Layer::Membrane, germ.capture);
            let near: Vec<&Sphere> = membrane_full
                .scene
                .spheres
                .iter()
                .filter(|s| s.color == color && (s.center - mapped_pos).length() < 0.7)
                .collect();
            assert_eq!(near.len(), 2, "细菌 {i} 应有 2 个球");
            for s in near {
                assert!(
                    (s.radius - germ.radius * INSET_SCALE * pulse12).abs() < 1e-3,
                    "特写细菌半径 {}",
                    s.radius
                );
            }
            assert_eq!(germ.color, germ_palette[i]);
        }

        // t=0 与 t=24（回绕）：各层都没有截留物。
        for layer in Layer::ALL {
            for time in [0.0, 24.0] {
                let inset = build_inset(&sim_of(Some(layer), time));
                assert_eq!(
                    inset.caption,
                    expected_caption(layer, 0),
                    "{:?} t={time}",
                    layer
                );
                assert_eq!(
                    content_spheres(&inset.scene).len(),
                    media_count(layer),
                    "{:?} t={time} 不应有截留物",
                    layer
                );
            }
        }
    }

    #[test]
    fn inset_anchor_framing_is_stable_across_pulse_and_time() {
        assert_eq!(inset_anchor(Layer::Gravel), 8.8);
        assert_eq!(inset_anchor(Layer::Sand), 7.8);
        assert_eq!(inset_anchor(Layer::Carbon), 7.8);
        assert_eq!(inset_anchor(Layer::Membrane), 7.2);
        let data = layout();
        for layer in Layer::ALL {
            let anchor = inset_anchor(layer);
            let mut reference: Option<([f32; 6], f32)> = None;
            for time in [0.0, 0.11, TIME_PEAK, TIME_TROUGH, 3.4, 6.5, 12.0] {
                let inset = build_inset(&sim_of(Some(layer), time));
                let context = format!("{:?} t={time}", layer);
                assert_eq!(anchor_centers(&inset.scene).len(), 6, "{context}");
                assert_inside_anchor(&inset.scene, anchor, &context);
                assert_scene_finite(&inset.scene, &context);
                let current = bounds(&inset.scene);
                match reference {
                    None => reference = Some(current),
                    Some(expected) => {
                        assert_eq!(current, expected, "{context} 特写包围盒漂移");
                    }
                }
            }
            let ([x0, y0, z0, x1, y1, z1], radius) = reference.expect("bounds");
            let pin = anchor + ANCHOR_RADIUS;
            assert!((x0 + pin).abs() < 1e-4, "{:?} min x {x0}", layer);
            assert!((y0 + pin).abs() < 1e-4, "{:?} min y {y0}", layer);
            assert!((z0 + pin).abs() < 1e-4, "{:?} min z {z0}", layer);
            assert!((x1 - pin).abs() < 1e-4, "{:?} max x {x1}", layer);
            assert!((y1 - pin).abs() < 1e-4, "{:?} max y {y1}", layer);
            assert!((z1 - pin).abs() < 1e-4, "{:?} max z {z1}", layer);
            assert!(
                radius.is_finite() && radius > anchor,
                "{:?} r={radius}",
                layer
            );
            // 取景中心就是原点（层中心被平移到原点）。
            let first = data.media(layer)[0];
            let mapped_center = mapped(layer, first.center);
            let peak = build_inset(&sim_of(Some(layer), TIME_PEAK));
            let trough = build_inset(&sim_of(Some(layer), TIME_TROUGH));
            let s_peak = sphere_at(&peak.scene, mapped_center).expect("peak media");
            let s_trough = sphere_at(&trough.scene, mapped_center).expect("trough media");
            assert!(
                (s_peak.radius - first.radius * INSET_SCALE * 1.1).abs() < 1e-3,
                "{:?} 峰值半径 {}",
                layer,
                s_peak.radius
            );
            assert!(
                (s_trough.radius - first.radius * INSET_SCALE * 0.9).abs() < 1e-3,
                "{:?} 谷值半径 {}",
                layer,
                s_trough.radius
            );
            assert!(s_peak.radius > s_trough.radius);
        }
    }

    #[test]
    fn inset_is_finite_across_layers_times_and_non_finite_time() {
        let times = [
            0.0, 0.05, 0.37, 1.2, 3.4, 6.5, 7.0, 9.5, 12.0, 20.0, 23.9, 24.0,
        ];
        for time in times {
            let sim = sim_of(None, time);
            let output = sim.output();
            let inset = output.inset.expect("恒带 inset");
            assert_eq!(inset.title, INSET_TITLE_OVERVIEW);
            assert_scene_finite(&inset.scene, &format!("overview t={time}"));
            assert_eq!(inset, build_inset(&sim));
        }
        for layer in Layer::ALL {
            for time in times {
                let sim = sim_of(Some(layer), time);
                let output = sim.output();
                let inset = output.inset.expect("恒带 inset");
                assert_eq!(inset.title, INSET_TITLE_CLOSEUP);
                assert_scene_finite(&inset.scene, &format!("{:?} t={time}", layer));
                assert_eq!(inset, build_inset(&sim));
                assert_eq!(inset.scene.labels.len(), 1);
                assert_eq!(inset.scene.labels[0].text, layer.name());
            }
            for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                let sim = sim_of(Some(layer), bad);
                let output = sim.output();
                let inset = output.inset.expect("恒带 inset");
                assert_scene_finite(&inset.scene, &format!("{:?} bad={bad}", layer));
                assert_inside_anchor(
                    &inset.scene,
                    inset_anchor(layer),
                    &format!("{:?} bad={bad}", layer),
                );
                assert_eq!(inset.caption, expected_caption(layer, 0));
            }
        }
        // 主场景在非有限时间下也正常。
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let output = sim_of(None, bad).output();
            assert_eq!(output.inset.expect("inset").title, INSET_TITLE_OVERVIEW);
            assert!(output.scene.spheres.iter().all(|s| s.center.is_finite()));
        }
    }
}
