//! Main 3D scene of the water molecule simulation.
//!
//! A single H₂O molecule sits in the centre: orange oxygen nucleus at the
//! origin, two slate hydrogen nuclei at the 104.5° V angle, two O–H bond
//! sticks and a bond-angle arc. Three translucent bubbles (classic water
//! molecule proportions: one big blue bubble around O and two smaller white
//! bubbles around the H atoms) wrap the atoms like the water phase-change
//! simulation's big-ball-plus-two-small-balls model. Ten colored dynamic
//! electrons appear inside their own probability regions (plus fading
//! afterimages), and a color legend card sits on the right side of the canvas.

use crate::water_molecule::WaterMoleculeSim;
use crate::water_molecule::cloud::{
    BOND_LENGTH, COLOR_ELECTRON_BLUE, COLOR_ELECTRON_BOND, COLOR_ELECTRON_GRAY,
    COLOR_ELECTRON_GREEN, COLOR_ELECTRON_H, COLOR_ELECTRON_INNER, COLOR_ELECTRON_INNER_CYAN,
    COLOR_ELECTRON_PURPLE, HOH_ANGLE_DEG, h_positions_at,
};
use sci_core::{Label, Line, Rgba, Scene3D, Sphere, Vec3};

// ---- 配色 ----
/// 氧原子核（橙色）。
pub(crate) const COLOR_O_NUCLEUS: Rgba = Rgba::rgb(249, 115, 22);
/// 氧核淡光晕。
pub(crate) const COLOR_O_GLOW: Rgba = Rgba::with_alpha(249, 115, 22, 60);
/// 氢原子核（灰蓝）。
pub(crate) const COLOR_H_NUCLEUS: Rgba = Rgba::rgb(100, 116, 139);
/// O–H 键线。
pub(crate) const COLOR_BOND: Rgba = Rgba::with_alpha(148, 163, 184, 210);
/// 键角圆弧。
pub(crate) const COLOR_ARC: Rgba = Rgba::with_alpha(226, 232, 240, 190);
/// 标签文字。
pub(crate) const COLOR_LABEL: Rgba = Rgba::rgb(241, 245, 249);
/// 透明氧泡泡：沿用水的三态经典水分子配色（蓝），低透明度。
pub(crate) const COLOR_O_BUBBLE: Rgba = Rgba::with_alpha(96, 165, 250, 38);
/// 透明氢泡泡：沿用水的三态经典水分子配色（白），低透明度。
pub(crate) const COLOR_H_BUBBLE: Rgba = Rgba::with_alpha(241, 245, 249, 30);

// ---- 尺寸 ----
/// 氧核半径（在 0.45 的基础上再缩小为现在的 1/3）。
pub(crate) const O_RADIUS: f32 = 0.45 / 3.0;
/// 氧核光晕半径（在 0.64 的基础上再缩小为 1/3）。
const O_GLOW_RADIUS: f32 = 0.64 / 3.0;
/// 氢核半径（在 0.28 的基础上再缩小为 1/3）。
pub(crate) const H_RADIUS: f32 = 0.28 / 3.0;
/// O–H 键线宽。
const BOND_WIDTH: f32 = 0.16;
/// 键角圆弧半径。
const ARC_RADIUS: f32 = 1.2;
/// 键角圆弧分段数。
const ARC_SEGMENTS: usize = 18;
/// 键角圆弧线宽。
const ARC_WIDTH: f32 = 0.05;
/// 动态电子亮核半径（在氢原子动态电子 0.16 的基础上缩小为 1/3）。
pub(crate) const ELECTRON_CORE_RADIUS: f32 = 0.16 / 3.0;
/// 动态电子光晕半径（在 0.36 的基础上缩小为 1/3）。
pub(crate) const ELECTRON_GLOW_RADIUS: f32 = 0.36 / 3.0;
/// 静态电子云图单个点的半径（大于动态电子亮核，便于看出概率云）。
pub(crate) const STATIC_CLOUD_POINT_RADIUS: f32 = 0.07;
/// 静态电子云图每个点的透明度（颜色 RGB 与动态电子完全一致）。
pub(crate) const STATIC_CLOUD_ALPHA: u8 = 120;
/// 透明氧泡泡半径：按水的三态经典水分子比例（O 球 0.60 / O–H 键长 0.9584）
/// 缩放到本模拟的键长 3.4。
pub(crate) const O_BUBBLE_RADIUS: f32 = BOND_LENGTH * 0.60 / 0.9584;
/// 透明氢泡泡半径：按经典水分子比例（H 球 0.35 / O–H 键长 0.9584）缩放。
pub(crate) const H_BUBBLE_RADIUS: f32 = BOND_LENGTH * 0.35 / 0.9584;

// ---- 标签文案 ----
/// 主标题。
pub(crate) const TITLE: &str = "水分子 H₂O (water molecule)";
/// 副标题。
pub(crate) const SUBTITLE: &str = "10 个电子按概率在各自区域随机闪现 (dynamic electrons)";
/// 氧原子标签。
pub(crate) const LABEL_O: &str = "O 氧 (oxygen)";
/// 氢原子标签。
pub(crate) const LABEL_H: &str = "H 氢 (hydrogen)";
/// 键角标签。
pub(crate) const LABEL_ANGLE: &str = "键角 104.5°";
/// 图例标题。
pub(crate) const LEGEND_TITLE: &str = "图例：电子颜色 (legend)";
/// 图例五行说明。
pub(crate) const LEGEND_ROWS: [&str; 5] = [
    "白 = 氢电子 ×2",
    "黄 / 青 = 氧内层 ×2（非自由）",
    "红 = 氧成键 ×2（共用）",
    "蓝 / 绿 = 孤对 1 ×2",
    "灰 / 紫 = 孤对 2 ×2",
];

const TITLE_POS: Vec3 = Vec3::new(0.0, 0.0, 6.0);
const SUBTITLE_POS: Vec3 = Vec3::new(0.0, 0.0, 5.1);
const ANGLE_LABEL_POS: Vec3 = Vec3::new(0.0, 0.0, 3.1);
const O_LABEL_POS: Vec3 = Vec3::new(-1.7, 0.0, -0.35);

pub(crate) const TITLE_SIZE: f32 = 11.0;
pub(crate) const SUBTITLE_SIZE: f32 = 8.5;
pub(crate) const ATOM_LABEL_SIZE: f32 = 9.0;
pub(crate) const ANGLE_LABEL_SIZE: f32 = 8.5;

// ---- 图例 ----
/// 图例色球起点 x（分子右侧；给结合过程中远处的 H 留出空隙）。
pub(crate) const LEGEND_SWATCH_X: f32 = 8.9;
/// 图例色球行内间距。
pub(crate) const LEGEND_SWATCH_GAP: f32 = 0.8;
/// 图例色球半径。
pub(crate) const LEGEND_SWATCH_RADIUS: f32 = 0.22;
/// 图例文字中心 x。
pub(crate) const LEGEND_LABEL_X: f32 = 14.3;
/// 图例标题 + 5 行的 z 坐标。
pub(crate) const LEGEND_ZS: [f32; 6] = [4.4, 3.4, 2.4, 1.4, 0.4, -0.6];
/// 图例标题字号。
pub(crate) const LEGEND_TITLE_SIZE: f32 = 10.0;
/// 图例行字号。
pub(crate) const LEGEND_LABEL_SIZE: f32 = 8.5;
/// 图例色球：`(行, 列, 颜色)`（第 0 行是标题）。
pub(crate) const LEGEND_SWATCHES: [(usize, usize, Rgba); 8] = [
    (1, 0, COLOR_ELECTRON_H),
    (2, 0, COLOR_ELECTRON_INNER),
    (2, 1, COLOR_ELECTRON_INNER_CYAN),
    (3, 0, COLOR_ELECTRON_BOND),
    (4, 0, COLOR_ELECTRON_BLUE),
    (4, 1, COLOR_ELECTRON_GREEN),
    (5, 0, COLOR_ELECTRON_GRAY),
    (5, 1, COLOR_ELECTRON_PURPLE),
];

fn push_sphere(scene: &mut Scene3D, center: Vec3, radius: f32, color: Rgba) {
    scene.spheres.push(Sphere {
        center,
        radius,
        color,
    });
}

fn push_label(scene: &mut Scene3D, at: Vec3, text: &'static str, color: Rgba, size: f32) {
    scene.labels.push(Label {
        at,
        text,
        color,
        size,
    });
}

/// Draws one dynamic electron as a soft glow plus a bright core. `envelope`
/// (0..=1) scales alpha and size so electrons fade smoothly. Shared for the
/// current appearance and the fading afterimages.
pub(crate) fn push_electron(
    scene: &mut Scene3D,
    center: Vec3,
    local: Vec3,
    color: Rgba,
    envelope: f32,
) {
    let envelope = if envelope.is_finite() {
        envelope.clamp(0.0, 1.0)
    } else {
        0.0
    };
    if envelope <= 0.005 || !local.is_finite() || !center.is_finite() {
        return;
    }
    let position = center + local;
    let grow = 0.75 + 0.25 * envelope;
    let glow_alpha = (110.0 * envelope).round().clamp(0.0, 255.0) as u8;
    let core_alpha = (255.0 * envelope).round().clamp(0.0, 255.0) as u8;
    push_sphere(
        scene,
        position,
        ELECTRON_GLOW_RADIUS * grow,
        Rgba::with_alpha(color.r, color.g, color.b, glow_alpha),
    );
    push_sphere(
        scene,
        position,
        ELECTRON_CORE_RADIUS * grow,
        Rgba::with_alpha(color.r, color.g, color.b, core_alpha),
    );
}

/// O–H bond sticks between the oxygen and the current hydrogen positions,
/// fading in as the formation story progresses (`mix` = 0..1).
fn push_bonds(scene: &mut Scene3D, mix: f32) {
    if !mix.is_finite() || mix <= 0.02 {
        return;
    }
    let width = if mix >= 0.999 {
        BOND_WIDTH
    } else {
        BOND_WIDTH * mix
    };
    let color = if mix >= 0.999 {
        COLOR_BOND
    } else {
        Rgba::with_alpha(148, 163, 184, (210.0 * mix).round().clamp(0.0, 255.0) as u8)
    };
    for h in h_positions_at(mix) {
        scene.lines.push(Line {
            from: Vec3::ZERO,
            to: h,
            color,
            width,
            dashed: false,
        });
    }
}

fn push_angle_arc(scene: &mut Scene3D) {
    let half = (HOH_ANGLE_DEG * 0.5).to_radians();
    let mut previous: Option<Vec3> = None;
    for i in 0..=ARC_SEGMENTS {
        let t = i as f32 / ARC_SEGMENTS as f32;
        let angle = -half + 2.0 * half * t;
        let point = Vec3::new(ARC_RADIUS * angle.sin(), 0.0, ARC_RADIUS * angle.cos());
        if let Some(from) = previous {
            scene.lines.push(Line {
                from,
                to: point,
                color: COLOR_ARC,
                width: ARC_WIDTH,
                dashed: false,
            });
        }
        previous = Some(point);
    }
}

fn push_static_molecule(scene: &mut Scene3D, mix: f32) {
    // Oxygen nucleus + faint glow.
    push_sphere(scene, Vec3::ZERO, O_RADIUS, COLOR_O_NUCLEUS);
    push_sphere(scene, Vec3::ZERO, O_GLOW_RADIUS, COLOR_O_GLOW);
    // Hydrogen nuclei (move in during the formation story).
    for h in h_positions_at(mix) {
        push_sphere(scene, h, H_RADIUS, COLOR_H_NUCLEUS);
    }
    push_bonds(scene, mix);
    push_angle_arc(scene);
}

/// Three translucent bubbles (classic big-ball + two-small-balls water model)
/// wrapping the oxygen atom and each hydrogen atom.
fn push_atom_bubbles(scene: &mut Scene3D, mix: f32) {
    push_sphere(scene, Vec3::ZERO, O_BUBBLE_RADIUS, COLOR_O_BUBBLE);
    for h in h_positions_at(mix) {
        push_sphere(scene, h, H_BUBBLE_RADIUS, COLOR_H_BUBBLE);
    }
}

fn push_labels(scene: &mut Scene3D, mix: f32) {
    push_label(scene, TITLE_POS, TITLE, COLOR_LABEL, TITLE_SIZE);
    push_label(scene, SUBTITLE_POS, SUBTITLE, COLOR_LABEL, SUBTITLE_SIZE);
    push_label(
        scene,
        ANGLE_LABEL_POS,
        LABEL_ANGLE,
        COLOR_LABEL,
        ANGLE_LABEL_SIZE,
    );
    push_label(scene, O_LABEL_POS, LABEL_O, COLOR_LABEL, ATOM_LABEL_SIZE);
    for h in h_positions_at(mix) {
        let outward = h.normalized_or(Vec3::new(0.0, 0.0, 1.0));
        let at = h + outward * (BOND_LENGTH * 0.19);
        push_label(scene, at, LABEL_H, COLOR_LABEL, ATOM_LABEL_SIZE);
    }
}

fn push_legend_swatches(scene: &mut Scene3D) {
    for &(row, column, color) in &LEGEND_SWATCHES {
        let x = LEGEND_SWATCH_X + LEGEND_SWATCH_GAP * column as f32;
        push_sphere(
            scene,
            Vec3::new(x, 0.0, LEGEND_ZS[row]),
            LEGEND_SWATCH_RADIUS,
            color,
        );
    }
}

fn push_legend_labels(scene: &mut Scene3D) {
    push_label(
        scene,
        Vec3::new(LEGEND_LABEL_X, 0.0, LEGEND_ZS[0]),
        LEGEND_TITLE,
        COLOR_LABEL,
        LEGEND_TITLE_SIZE,
    );
    for (index, text) in LEGEND_ROWS.into_iter().enumerate() {
        push_label(
            scene,
            Vec3::new(LEGEND_LABEL_X, 0.0, LEGEND_ZS[index + 1]),
            text,
            COLOR_LABEL,
            LEGEND_LABEL_SIZE,
        );
    }
}

/// Static probability-cloud dots (shown only when the user toggles the
/// static-cloud button); their RGB colors match the dynamic electrons.
fn push_static_clouds(sim: &WaterMoleculeSim, scene: &mut Scene3D) {
    for (point, color) in sim.static_cloud_visuals() {
        push_sphere(
            scene,
            point,
            STATIC_CLOUD_POINT_RADIUS,
            Rgba::with_alpha(color.r, color.g, color.b, STATIC_CLOUD_ALPHA),
        );
    }
}

/// Fills the water molecule main 3D scene (reads `sim`, never mutates it).
pub(crate) fn add_molecule_scene(sim: &WaterMoleculeSim, scene: &mut Scene3D) {
    let mix = sim.morph();
    push_static_molecule(scene, mix);
    if sim.show_bubbles {
        push_atom_bubbles(scene, mix);
    }
    push_static_clouds(sim, scene);
    for (local, envelope, color) in sim.sampled_visuals() {
        push_electron(scene, Vec3::ZERO, local, color, envelope);
    }
    for (local, envelope, color) in sim.afterimages() {
        push_electron(scene, Vec3::ZERO, local, color, envelope);
    }
    push_labels(scene, mix);
    push_legend_swatches(scene);
    push_legend_labels(scene);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::water_molecule::cloud::{
        ELECTRON_CLOUD, electron_colors, h_positions, lone_pair_centers,
    };
    use crate::water_molecule::{
        APPEAR_RATE_MAX, FORMATION_SECS, GHOST_INTENSITY, WaterMoleculeSim, ghost_lifetime,
    };
    use sci_core::Simulation;

    fn sim() -> WaterMoleculeSim {
        let mut sim = WaterMoleculeSim::new();
        sim.reset(7);
        sim
    }

    fn scene_of(sim: &WaterMoleculeSim) -> Scene3D {
        sim.output().scene
    }

    /// Dynamic-electron core spheres of a given color (excludes nuclei, glows
    /// and the larger right-hand legend swatches).
    fn electron_cores(scene: &Scene3D, color: Rgba) -> Vec<&Sphere> {
        scene
            .spheres
            .iter()
            .filter(|s| {
                s.color.r == color.r
                    && s.color.g == color.g
                    && s.color.b == color.b
                    && s.color.a > 0
                    && s.radius <= ELECTRON_CORE_RADIUS + 1e-4
                    && s.center.x < 6.0
            })
            .collect()
    }

    fn assert_scene_finite(scene: &Scene3D, context: &str) {
        for sphere in &scene.spheres {
            assert!(sphere.center.is_finite(), "{context}: sphere center");
            assert!(
                sphere.radius.is_finite() && sphere.radius >= 0.0,
                "{context}: sphere radius"
            );
        }
        for line in &scene.lines {
            assert!(
                line.from.is_finite() && line.to.is_finite(),
                "{context}: line"
            );
            assert!(line.width.is_finite() && line.width >= 0.0);
        }
        for label in &scene.labels {
            assert!(label.at.is_finite(), "{context}: label anchor");
            assert!(label.size.is_finite() && label.size > 0.0);
        }
    }

    #[test]
    fn molecule_geometry_atoms_bonds_arc_and_labels_are_pinned() {
        let scene = scene_of(&sim());
        // Oxygen nucleus + glow at the origin.
        assert!(scene.spheres.iter().any(|s| s.center == Vec3::ZERO
            && (s.radius - O_RADIUS).abs() < 1e-6
            && s.color == COLOR_O_NUCLEUS));
        assert!(scene.spheres.iter().any(|s| s.center == Vec3::ZERO
            && (s.radius - O_GLOW_RADIUS).abs() < 1e-6
            && s.color == COLOR_O_GLOW));
        // Two hydrogen nuclei exactly at the pinned positions.
        let hs = h_positions();
        for h in hs {
            assert!(scene.spheres.iter().any(|s| (s.center - h).length() < 1e-4
                && (s.radius - H_RADIUS).abs() < 1e-6
                && s.color == COLOR_H_NUCLEUS));
        }
        // Bond length and 104.5° angle hold in the scene geometry.
        assert!((hs[0].length() - BOND_LENGTH).abs() < 1e-4);
        let angle = (hs[0]
            .normalized_or(Vec3::ZERO)
            .dot(hs[1].normalized_or(Vec3::ZERO)))
        .clamp(-1.0, 1.0)
        .acos()
        .to_degrees();
        assert!((angle - HOH_ANGLE_DEG).abs() < 1e-3);

        // Exactly two O–H bond lines from the origin.
        let bonds: Vec<&Line> = scene
            .lines
            .iter()
            .filter(|l| l.color == COLOR_BOND)
            .collect();
        assert_eq!(bonds.len(), 2);
        for line in &bonds {
            assert!((line.width - BOND_WIDTH).abs() < 1e-6);
            assert!(!line.dashed);
            assert!(line.from == Vec3::ZERO || line.to == Vec3::ZERO);
            let other = if line.from == Vec3::ZERO {
                line.to
            } else {
                line.from
            };
            assert!(hs.iter().any(|h| (*h - other).length() < 1e-4));
        }
        // Bond-angle arc: ARC_SEGMENTS segments on radius ARC_RADIUS in the xz plane.
        let arc: Vec<&Line> = scene
            .lines
            .iter()
            .filter(|l| l.color == COLOR_ARC)
            .collect();
        assert_eq!(arc.len(), ARC_SEGMENTS);
        for line in &arc {
            for point in [line.from, line.to] {
                assert!((point.length() - ARC_RADIUS).abs() < 1e-4);
                assert!(point.y.abs() < 1e-6);
            }
        }

        // Labels: title, subtitle, angle, O once, H twice, legend title + 5 rows.
        let texts: Vec<&str> = scene.labels.iter().map(|l| l.text).collect();
        assert!(texts.contains(&TITLE));
        assert!(texts.contains(&SUBTITLE));
        assert!(texts.contains(&LABEL_O));
        assert!(texts.contains(&LABEL_ANGLE));
        assert_eq!(texts.iter().filter(|t| **t == LABEL_H).count(), 2);
        assert!(texts.contains(&LEGEND_TITLE));
        for row in LEGEND_ROWS {
            assert!(texts.contains(&row), "missing legend row {row}");
        }
        let title = scene
            .labels
            .iter()
            .find(|l| l.text == TITLE)
            .expect("title");
        assert_eq!(title.size, TITLE_SIZE);
        assert!((title.at.z - 6.0).abs() < 1e-6);
        let angle_label = scene
            .labels
            .iter()
            .find(|l| l.text == LABEL_ANGLE)
            .expect("angle label");
        assert!(angle_label.text.contains("104.5°"));
        assert!((angle_label.at.z - 3.1).abs() < 1e-6);
        assert_eq!(scene.labels.len(), 1 + 1 + 1 + 1 + 2 + 1 + 5);
    }

    #[test]
    fn legend_swatches_match_the_pinned_electron_colors() {
        let scene = scene_of(&sim());
        let swatches: Vec<&Sphere> = scene
            .spheres
            .iter()
            .filter(|s| s.center.x >= 6.0 && (s.radius - LEGEND_SWATCH_RADIUS).abs() < 1e-6)
            .collect();
        assert_eq!(swatches.len(), 8);
        for color in [
            COLOR_ELECTRON_H,
            COLOR_ELECTRON_INNER,
            COLOR_ELECTRON_INNER_CYAN,
            COLOR_ELECTRON_BOND,
            COLOR_ELECTRON_BLUE,
            COLOR_ELECTRON_GREEN,
            COLOR_ELECTRON_GRAY,
            COLOR_ELECTRON_PURPLE,
        ] {
            assert!(
                swatches.iter().any(|s| s.color == color),
                "legend missing color {color:?}"
            );
        }
        for swatch in &swatches {
            assert_eq!(swatch.color.a, 255);
            // Each swatch row matches the label row's z coordinate.
            assert!(
                LEGEND_ZS[1..]
                    .iter()
                    .any(|z| (swatch.center.z - *z).abs() < 1e-6)
            );
            assert!(swatch.center.x >= LEGEND_SWATCH_X - 1e-6);
        }
    }

    #[test]
    fn all_eight_electron_colors_are_visible_over_a_cycle() {
        let mut sim = sim();
        let palette = electron_colors();
        let mut seen = [false; 8];
        let unique: [Rgba; 8] = [
            COLOR_ELECTRON_H,
            COLOR_ELECTRON_INNER,
            COLOR_ELECTRON_INNER_CYAN,
            COLOR_ELECTRON_BOND,
            COLOR_ELECTRON_BLUE,
            COLOR_ELECTRON_GREEN,
            COLOR_ELECTRON_GRAY,
            COLOR_ELECTRON_PURPLE,
        ];
        for _ in 0..30 {
            sim.step(0.05);
            let scene = scene_of(&sim);
            for (i, color) in unique.iter().enumerate() {
                if !electron_cores(&scene, *color).is_empty() {
                    seen[i] = true;
                }
            }
        }
        assert!(seen.iter().all(|v| *v), "not all colors seen: {seen:?}");
        assert_eq!(palette.len(), 10);
        // Every dynamic-electron core sits inside a region cloud of an
        // electron with that color.
        let scene = scene_of(&sim);
        for electron in &sim.electrons {
            let clouds: Vec<&[Vec3]> = (0..sim.electrons.len())
                .filter(|index| sim.electrons[*index].color == electron.color)
                .map(|index| sim.electron_cloud_points(index))
                .collect();
            for core in electron_cores(&scene, electron.color) {
                assert!(
                    clouds
                        .iter()
                        .any(|cloud| cloud.iter().any(|p| (*p - core.center).length() < 1e-4)),
                    "electron dot outside its region clouds: {:?}",
                    core.center
                );
            }
        }
    }

    #[test]
    fn fast_speed_afterimages_form_colored_clouds_in_each_region() {
        let mut sim = sim();
        sim.param_set_mut()
            .set("appear_rate", APPEAR_RATE_MAX)
            .expect("max rate");
        for _ in 0..60 {
            sim.step(0.05);
        }
        let scene = scene_of(&sim);
        let per_color = [
            COLOR_ELECTRON_H,
            COLOR_ELECTRON_INNER,
            COLOR_ELECTRON_INNER_CYAN,
            COLOR_ELECTRON_BOND,
            COLOR_ELECTRON_BLUE,
            COLOR_ELECTRON_GREEN,
            COLOR_ELECTRON_GRAY,
            COLOR_ELECTRON_PURPLE,
        ];
        for color in per_color {
            let cores = electron_cores(&scene, color);
            assert!(
                cores.len() > 30,
                "fast rate should build a cloud of {color:?} dots: {}",
                cores.len()
            );
            // Ghost dots are translucent (envelope × 0.55), never brighter than
            // the peak ghost opacity unless they are the current appearance.
            let max_alpha = cores.iter().map(|s| s.color.a).max().unwrap_or(0);
            assert!(max_alpha > 0);
            let ghost_alpha = (255.0 * GHOST_INTENSITY).round() as u8;
            assert!(cores.iter().any(|s| s.color.a <= ghost_alpha));
        }
        // Total electron dots stay within the 10 × 48 afterimage budget plus
        // the 10 current electrons.
        let total: usize = per_color
            .iter()
            .map(|c| electron_cores(&scene, *c).len())
            .sum();
        assert!(total <= 10 * (crate::water_molecule::GHOST_MAX_COUNT + 1));
        assert!(sim.afterimages().len() <= 480);
        assert!((sim.ghost_lifetime() - 0.4).abs() < 1e-9);
        assert!((ghost_lifetime(APPEAR_RATE_MAX) - 0.4).abs() < 1e-9);
        assert_eq!(ELECTRON_CLOUD.len(), 10);
        assert_eq!(lone_pair_centers().len(), 2);

        // Every color's dots come from the matching electrons' region clouds.
        for electron in &sim.electrons {
            let clouds: Vec<&[Vec3]> = (0..sim.electrons.len())
                .filter(|index| sim.electrons[*index].color == electron.color)
                .map(|index| sim.electron_cloud_points(index))
                .collect();
            for core in electron_cores(&scene, electron.color) {
                assert!(
                    clouds
                        .iter()
                        .any(|cloud| cloud.iter().any(|p| (*p - core.center).length() < 1e-4))
                );
            }
        }
        assert_scene_finite(&scene, "fast water molecule");
    }

    #[test]
    fn paused_scene_freezes_and_restart_removes_all_afterimages() {
        let mut sim = sim();
        sim.param_set_mut()
            .set("appear_rate", APPEAR_RATE_MAX)
            .expect("max rate");
        for _ in 0..40 {
            sim.step(0.05);
        }
        let before = scene_of(&sim);
        let before_cores = electron_cores(&before, COLOR_ELECTRON_H).len();
        assert!(before_cores > 40, "white cloud dots {before_cores}");

        sim.trigger_action("pause").expect("pause");
        for _ in 0..10 {
            sim.step(0.05);
        }
        assert_eq!(scene_of(&sim), before, "paused frame must stay frozen");

        sim.trigger_action("restart").expect("restart");
        let after = scene_of(&sim);
        // At most the 10 current electrons remain (no afterimages).
        let total: usize = [
            COLOR_ELECTRON_H,
            COLOR_ELECTRON_INNER,
            COLOR_ELECTRON_INNER_CYAN,
            COLOR_ELECTRON_BOND,
            COLOR_ELECTRON_BLUE,
            COLOR_ELECTRON_GREEN,
            COLOR_ELECTRON_GRAY,
            COLOR_ELECTRON_PURPLE,
        ]
        .iter()
        .map(|c| electron_cores(&after, *c).len())
        .sum();
        assert!(total <= 10, "restart must clear afterimages, left {total}");
        assert!(sim.afterimages().is_empty());
    }

    #[test]
    fn scene_is_finite_across_speeds_pause_and_corrupt_timers() {
        let mut sim = sim();
        for rate in [0.4, 0.8, 30.0, APPEAR_RATE_MAX] {
            sim.param_set_mut()
                .set("appear_rate", rate)
                .expect("valid rate");
            for _ in 0..10 {
                sim.step(0.05);
                assert_scene_finite(&scene_of(&sim), "normal");
            }
        }
        sim.trigger_action("pause").expect("pause");
        assert_scene_finite(&scene_of(&sim), "paused");
        sim.trigger_action("restart").expect("restart");
        for _ in 0..10 {
            sim.step(0.05);
        }
        sim.sample_clock = f64::NAN;
        sim.electrons[0].sample_time = f64::NAN;
        sim.electrons[1].born_at = f64::INFINITY;
        assert_scene_finite(&scene_of(&sim), "NaN state");
        sim.step(0.05);
        assert_scene_finite(&scene_of(&sim), "after NaN step");
    }

    /// Static-cloud dots of a given color (translucent, radius = cloud point radius).
    fn static_cloud_dots(scene: &Scene3D, color: Rgba) -> Vec<&Sphere> {
        scene
            .spheres
            .iter()
            .filter(|s| {
                s.color.r == color.r
                    && s.color.g == color.g
                    && s.color.b == color.b
                    && s.color.a == STATIC_CLOUD_ALPHA
                    && (s.radius - STATIC_CLOUD_POINT_RADIUS).abs() < 1e-6
                    && s.center.x < 6.0
            })
            .collect()
    }

    #[test]
    fn static_cloud_toggle_draws_matching_colors_and_clears_on_reset() {
        let mut sim = sim();
        let off = scene_of(&sim);
        assert!(
            off.spheres
                .iter()
                .all(|s| (s.radius - STATIC_CLOUD_POINT_RADIUS).abs() > 1e-6
                    || s.color.a != STATIC_CLOUD_ALPHA),
            "static cloud must start hidden"
        );
        assert!(sim.static_cloud_visuals().is_empty());

        sim.trigger_action("toggle_cloud")
            .expect("show static cloud");
        assert!(sim.show_static_cloud);
        assert_eq!(sim.active_actions(), vec!["toggle_cloud"]);
        assert_eq!(sim.actions()[2].label, "隐藏静态电子云 (hide static cloud)");
        let dots = sim.static_cloud_visuals();
        assert_eq!(dots.len(), 1400);
        let on = scene_of(&sim);
        let expected_counts = [
            (COLOR_ELECTRON_H, 400),
            (COLOR_ELECTRON_INNER, 100),
            (COLOR_ELECTRON_INNER_CYAN, 100),
            (COLOR_ELECTRON_BOND, 400),
            (COLOR_ELECTRON_BLUE, 100),
            (COLOR_ELECTRON_GREEN, 100),
            (COLOR_ELECTRON_GRAY, 100),
            (COLOR_ELECTRON_PURPLE, 100),
        ];
        for (color, count) in expected_counts {
            let found = static_cloud_dots(&on, color);
            assert_eq!(found.len(), count, "static cloud dots for {color:?}");
            // Every static dot comes from a region cloud of the matching color.
            let matching_clouds: Vec<&[Vec3]> = (0..sim.electrons.len())
                .filter(|index| sim.electrons[*index].color == color)
                .map(|index| sim.electron_cloud_points(index))
                .collect();
            for dot in found {
                assert!(
                    matching_clouds
                        .iter()
                        .any(|cloud| cloud.iter().any(|p| (*p - dot.center).length() < 1e-4)),
                    "static dot outside matching region cloud: {:?}",
                    dot.center
                );
            }
        }
        // Dynamic electrons are still rendered alongside the static cloud.
        for _ in 0..20 {
            sim.step(0.05);
        }
        let mixed = scene_of(&sim);
        assert!(!electron_cores(&mixed, COLOR_ELECTRON_H).is_empty());

        // Pause + static cloud both active → both actions highlighted.
        sim.trigger_action("pause").expect("pause");
        assert_eq!(sim.active_actions(), vec!["pause", "toggle_cloud"]);
        assert_eq!(sim.actions()[2].label, "隐藏静态电子云 (hide static cloud)");
        // Restart keeps the static-cloud display setting.
        sim.trigger_action("restart").expect("restart");
        assert!(sim.show_static_cloud);
        assert!(!sim.paused);
        // Toggling again hides the static cloud.
        sim.trigger_action("toggle_cloud")
            .expect("hide static cloud");
        assert!(!sim.show_static_cloud);
        let hidden = scene_of(&sim);
        assert!(static_cloud_dots(&hidden, COLOR_ELECTRON_H).is_empty());
        // Reset restores the default hidden state too.
        sim.trigger_action("toggle_cloud").expect("show again");
        sim.reset(3);
        assert!(!sim.show_static_cloud);
    }

    #[test]
    fn three_translucent_atom_bubbles_wrap_oxygen_and_hydrogens() {
        let mut sim = sim();
        // Bubbles are hidden by default (user request).
        let hidden = scene_of(&sim);
        assert!(
            !hidden
                .spheres
                .iter()
                .any(|s| s.color == COLOR_O_BUBBLE || s.color == COLOR_H_BUBBLE),
            "atom bubbles must be hidden by default"
        );
        assert!(!sim.show_bubbles);
        sim.trigger_action("toggle_bubbles").expect("show bubbles");
        assert!(sim.show_bubbles);
        assert_eq!(sim.active_actions(), vec!["toggle_bubbles"]);
        assert_eq!(sim.actions()[3].label, "隐藏原子泡泡 (hide bubbles)");
        let scene = scene_of(&sim);
        let bubbles: Vec<&Sphere> = scene
            .spheres
            .iter()
            .filter(|s| s.color == COLOR_O_BUBBLE || s.color == COLOR_H_BUBBLE)
            .collect();
        assert_eq!(bubbles.len(), 3, "one O bubble + two H bubbles");
        // Oxygen bubble: classic big blue translucent ball at the origin.
        let o_bubble = bubbles
            .iter()
            .find(|s| s.color == COLOR_O_BUBBLE)
            .expect("O bubble");
        assert_eq!(o_bubble.center, Vec3::ZERO);
        assert!((o_bubble.radius - O_BUBBLE_RADIUS).abs() < 1e-5);
        assert!(o_bubble.color.a < 255 && o_bubble.color.a > 0);
        // Two hydrogen bubbles at the H nuclei, white translucent, smaller.
        let hs = h_positions();
        for h in hs {
            let hb = bubbles
                .iter()
                .find(|s| s.color == COLOR_H_BUBBLE && (s.center - h).length() < 1e-4)
                .expect("H bubble at each hydrogen");
            assert!((hb.radius - H_BUBBLE_RADIUS).abs() < 1e-5);
            assert!(hb.color.a < 255 && hb.color.a > 0);
            assert!(hb.radius < O_BUBBLE_RADIUS);
        }
        // Proportions follow the classic water model (0.60 / 0.35 radii for
        // bond 0.9584): O bigger, H smaller, the two bubbles nearly touch.
        assert!((O_BUBBLE_RADIUS / H_BUBBLE_RADIUS - 0.60 / 0.35).abs() < 1e-4);
        assert!(
            (O_BUBBLE_RADIUS + H_BUBBLE_RADIUS - BOND_LENGTH).abs() < 0.05,
            "classic bubbles nearly touch at bond length"
        );
        // The bubbles do not replace or hide the nuclei or electron cores.
        assert!(scene.spheres.iter().any(|s| s.center == Vec3::ZERO
            && (s.radius - O_RADIUS).abs() < 1e-6
            && s.color == COLOR_O_NUCLEUS));
        // Toggling again hides them; reset restores the default hidden state.
        sim.trigger_action("toggle_bubbles").expect("hide bubbles");
        assert!(!sim.show_bubbles);
        let hidden = scene_of(&sim);
        assert!(
            !hidden
                .spheres
                .iter()
                .any(|s| s.color == COLOR_O_BUBBLE || s.color == COLOR_H_BUBBLE)
        );
        sim.trigger_action("toggle_bubbles").expect("show again");
        sim.reset(5);
        assert!(!sim.show_bubbles);
    }

    #[test]
    fn formation_story_moves_hydrogens_and_grows_bonds_toward_the_molecule() {
        let mut sim = sim();
        sim.trigger_action("formation").expect("start formation");
        let start_scene = scene_of(&sim);
        let start_h = h_positions_at(0.0);
        for h in start_h {
            assert!(
                start_scene
                    .spheres
                    .iter()
                    .any(|s| (s.center - h).length() < 1e-4 && s.color == COLOR_H_NUCLEUS),
                "H nucleus must start at the far isolated-atom position {h:?}"
            );
            assert!((h.length() - 6.0).abs() < 1e-4);
        }
        assert!(
            start_scene
                .lines
                .iter()
                .all(|l| l.color != COLOR_BOND && l.color != Rgba::with_alpha(148, 163, 184, 105)),
            "no O–H bond sticks before the atoms approach"
        );
        assert_scene_finite(&start_scene, "formation start");

        // Bubbles (if shown) follow the far hydrogen nuclei.
        sim.trigger_action("toggle_bubbles").expect("bubbles");
        let with_bubbles = scene_of(&sim);
        for h in start_h {
            assert!(
                with_bubbles
                    .spheres
                    .iter()
                    .any(|s| s.color == COLOR_H_BUBBLE && (s.center - h).length() < 1e-4)
            );
        }

        // Halfway: hydrogens are halfway in, bonds fade in at half width.
        sim.formation_time = FORMATION_SECS * 0.5;
        let mid_scene = scene_of(&sim);
        let mid_h = h_positions_at(0.5);
        for h in mid_h {
            assert!(
                mid_scene
                    .spheres
                    .iter()
                    .any(|s| (s.center - h).length() < 1e-4 && s.color == COLOR_H_NUCLEUS)
            );
            let d = h.length();
            assert!(d > BOND_LENGTH && d < 6.0);
        }
        let mid_bonds: Vec<&Line> = mid_scene
            .lines
            .iter()
            .filter(|l| l.color.r == 148 && l.color.g == 163 && l.color.b == 184)
            .collect();
        assert_eq!(mid_bonds.len(), 2, "bonds fade in while approaching");
        for line in &mid_bonds {
            assert!((line.width - BOND_WIDTH * 0.5).abs() < 1e-4);
            assert!(
                (line.to.length() - mid_h[0].length()).abs() < 1e-4
                    || (line.to.length() - mid_h[1].length()).abs() < 1e-4
            );
        }
        assert_scene_finite(&mid_scene, "formation mid");

        // Completed: exact final molecule geometry and pinned bond sticks.
        sim.formation_time = FORMATION_SECS;
        let end_scene = scene_of(&sim);
        for h in h_positions() {
            assert!(
                end_scene
                    .spheres
                    .iter()
                    .any(|s| (s.center - h).length() < 1e-4 && s.color == COLOR_H_NUCLEUS)
            );
        }
        let end_bonds: Vec<&Line> = end_scene
            .lines
            .iter()
            .filter(|l| l.color == COLOR_BOND)
            .collect();
        assert_eq!(end_bonds.len(), 2);
        for line in &end_bonds {
            assert!((line.width - BOND_WIDTH).abs() < 1e-6);
        }
        assert_scene_finite(&end_scene, "formation end");

        // Restart replays the formation story from progress 0.
        sim.trigger_action("restart").expect("replay formation");
        assert_eq!(sim.formation_time, 0.0);
        assert!(sim.formation_active);
        assert_eq!(sim.formation_progress(), 0.0);
    }
}
