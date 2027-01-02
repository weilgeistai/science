//! Main 3D scene of the cell structure simulation.
//!
//! [`add_cell_scene`] is a pure function of the model state: it draws the
//! semi-transparent cell membrane (and, for plant cells, the rigid cell-wall
//! wireframe), the available organelles via [`push_organelle`] and a pinned
//! name label next to each organelle. The selected organelle is passed a
//! pulsing highlight (radius/line width × `1 + 0.10 sin(7 t)`, colour mixed 30 %
//! toward white); everything else is static.

use crate::biology::cell_structure::{CellStructureSim, CellType, available_organelles};
use sci_core::{Label, Line, Polygon, Rgba, Scene3D, Sphere, Vec3};

// ---- 配色 ----
/// 细胞膜（半透明浅蓝）。
pub(crate) const COLOR_MEMBRANE: Rgba = Rgba::with_alpha(125, 211, 252, 55);
/// 细胞膜经纬环线。
pub(crate) const COLOR_MEMBRANE_RING: Rgba = Rgba::with_alpha(125, 211, 252, 110);
/// 植物细胞壁（线框）。
pub(crate) const COLOR_CELL_WALL: Rgba = Rgba::rgb(74, 222, 128);
/// 细胞核（紫）。
pub(crate) const COLOR_NUCLEUS: Rgba = Rgba::rgb(147, 51, 234);
/// 核仁（粉）。
pub(crate) const COLOR_NUCLEOLUS: Rgba = Rgba::rgb(244, 114, 182);
/// 线粒体（橙）。
pub(crate) const COLOR_MITOCHONDRION: Rgba = Rgba::rgb(249, 115, 22);
/// 线粒体嵴（深橙）。
pub(crate) const COLOR_MITOCHONDRION_CRISTAE: Rgba = Rgba::rgb(154, 52, 18);
/// 内质网（青）。
pub(crate) const COLOR_ER: Rgba = Rgba::rgb(34, 211, 238);
/// 核糖体（小紫球）。
pub(crate) const COLOR_RIBOSOME: Rgba = Rgba::rgb(192, 132, 252);
/// 高尔基体叠片（黄）。
pub(crate) const COLOR_GOLGI: Rgba = Rgba::rgb(250, 204, 21);
/// 高尔基体小囊泡（浅黄）。
pub(crate) const COLOR_GOLGI_VESICLE: Rgba = Rgba::rgb(253, 224, 71);
/// 溶酶体（珊瑚红）。
pub(crate) const COLOR_LYSOSOME: Rgba = Rgba::rgb(251, 113, 133);
/// 中心体短棒（石板灰蓝）。
pub(crate) const COLOR_CENTROSOME: Rgba = Rgba::rgb(100, 116, 139);
/// 中心体中心小球。
pub(crate) const COLOR_CENTROSOME_CENTER: Rgba = Rgba::rgb(148, 163, 184);
/// 大液泡（半透明浅蓝）。
pub(crate) const COLOR_VACUOLE: Rgba = Rgba::with_alpha(125, 211, 252, 70);
/// 叶绿体（绿）。
pub(crate) const COLOR_CHLOROPLAST: Rgba = Rgba::rgb(34, 197, 94);
/// 叶绿体基粒（深绿）。
pub(crate) const COLOR_CHLOROPLAST_GRANA: Rgba = Rgba::rgb(21, 128, 61);
/// 名称标签（浅色，深色画布上可读）。
pub(crate) const COLOR_LABEL: Rgba = Rgba::rgb(241, 245, 249);

// ---- 钉死尺寸 ----
/// 动物细胞膜半径。
pub(crate) const MEMBRANE_RADIUS_ANIMAL: f32 = 7.2;
/// 植物细胞内层细胞膜半径。
pub(crate) const MEMBRANE_RADIUS_PLANT: f32 = 6.5;
/// 植物细胞壁线框半尺寸（x, y, z）。
pub(crate) const CELL_WALL_HALF: Vec3 = Vec3::new(8.8, 6.4, 7.0);
/// 细胞壁线宽。
pub(crate) const CELL_WALL_LINE_WIDTH: f32 = 0.4;
/// 细胞膜环线线宽。
const MEMBRANE_RING_WIDTH: f32 = 0.08;
/// 每条环线的线段数。
const MEMBRANE_RING_SEGMENTS: usize = 36;
/// 主场景细胞器名称标签字号。
const MAIN_LABEL_SIZE: f32 = 8.0;
/// 选中细胞器的脉冲频率（rad/s）。
pub(crate) const PULSE_RATE: f64 = 7.0;
/// 选中细胞器的脉冲幅度。
pub(crate) const PULSE_AMPLITUDE: f32 = 0.10;
/// 特写小窗的放大倍数。
pub(crate) const INSET_SCALE: f32 = 2.2;
/// 植物细胞里叶绿体的缩放（散在外周）。
const CHLOROPLAST_SCALE: f32 = 0.8;

// ---- 植物细胞叶绿体位置（外周，5 个）----
const CHLOROPLAST_POSITIONS: [Vec3; 5] = [
    Vec3::new(-2.0, 0.0, 5.3),
    Vec3::new(1.8, 0.0, 5.4),
    Vec3::new(5.5, 0.0, -1.2),
    Vec3::new(-1.2, 0.0, -5.3),
    Vec3::new(-5.4, 0.0, -0.6),
];

/// 叶绿体的名称标签放在最下方那个叶绿体附近。
const CHLOROPLAST_LABEL: Vec3 = Vec3::new(-1.4, 0.0, -6.4);

/// 一种细胞器在主场景中的摆放：中心、缩放与名称标签锚点。
#[derive(Clone, Copy)]
struct Placement {
    center: Vec3,
    scale: f32,
    label: Vec3,
}

const ANIMAL_PLACEMENTS: [(&str, Placement); 7] = [
    (
        "nucleus",
        Placement {
            center: Vec3::new(-2.6, 0.0, 1.5),
            scale: 1.0,
            label: Vec3::new(-2.6, 0.0, 4.6),
        },
    ),
    (
        "er",
        Placement {
            center: Vec3::new(-2.6, 0.0, 1.5),
            scale: 1.0,
            label: Vec3::new(-2.6, 0.0, -1.9),
        },
    ),
    (
        "mitochondrion",
        Placement {
            center: Vec3::new(2.6, 0.0, 2.6),
            scale: 1.0,
            label: Vec3::new(2.6, 0.0, 3.9),
        },
    ),
    (
        "ribosome",
        Placement {
            center: Vec3::new(0.4, 0.0, 4.7),
            scale: 1.0,
            label: Vec3::new(0.4, 0.0, 6.3),
        },
    ),
    (
        "golgi",
        Placement {
            center: Vec3::new(2.8, 0.0, -2.4),
            scale: 1.0,
            label: Vec3::new(2.8, 0.0, -3.9),
        },
    ),
    (
        "lysosome",
        Placement {
            center: Vec3::new(4.8, 0.0, 0.4),
            scale: 1.0,
            label: Vec3::new(5.2, 0.0, 1.9),
        },
    ),
    (
        "centrosome",
        Placement {
            center: Vec3::new(-4.6, 0.0, -3.2),
            scale: 1.0,
            label: Vec3::new(-4.6, 0.0, -4.5),
        },
    ),
];

const PLANT_PLACEMENTS: [(&str, Placement); 9] = [
    (
        "nucleus",
        Placement {
            center: Vec3::new(-4.0, 0.0, 2.6),
            scale: 0.8,
            label: Vec3::new(-4.0, 0.0, 5.0),
        },
    ),
    (
        "er",
        Placement {
            center: Vec3::new(-4.0, 0.0, 2.6),
            scale: 0.72,
            label: Vec3::new(-4.0, 0.0, 0.1),
        },
    ),
    (
        "mitochondrion",
        Placement {
            center: Vec3::new(3.4, 0.0, 3.1),
            scale: 0.75,
            label: Vec3::new(3.4, 0.0, 4.2),
        },
    ),
    (
        "ribosome",
        Placement {
            center: Vec3::new(0.0, 0.0, 4.9),
            scale: 0.75,
            label: Vec3::new(0.0, 0.0, 6.2),
        },
    ),
    (
        "golgi",
        Placement {
            center: Vec3::new(3.8, 0.0, -2.8),
            scale: 0.75,
            label: Vec3::new(3.8, 0.0, -4.3),
        },
    ),
    (
        "lysosome",
        Placement {
            center: Vec3::new(4.6, 0.0, 0.6),
            scale: 0.75,
            label: Vec3::new(5.2, 0.0, 2.0),
        },
    ),
    (
        "centrosome",
        Placement {
            center: Vec3::new(-4.2, 0.0, -2.2),
            scale: 0.8,
            label: Vec3::new(-4.2, 0.0, -3.4),
        },
    ),
    (
        "cell_wall",
        Placement {
            center: Vec3::ZERO,
            scale: 1.0,
            label: Vec3::new(-6.8, 0.0, 7.6),
        },
    ),
    (
        "vacuole",
        Placement {
            center: Vec3::ZERO,
            scale: 1.0,
            label: Vec3::new(0.3, 0.0, 3.5),
        },
    ),
];

fn animal_placement(id: &str) -> Option<Placement> {
    ANIMAL_PLACEMENTS
        .iter()
        .find(|(organelle_id, _)| *organelle_id == id)
        .map(|(_, placement)| *placement)
}

fn plant_placement(id: &str) -> Option<Placement> {
    PLANT_PLACEMENTS
        .iter()
        .find(|(organelle_id, _)| *organelle_id == id)
        .map(|(_, placement)| *placement)
}

/// 把颜色向白色提亮 `amount`（0..=1），alpha 不变。
pub(crate) fn lighten(color: Rgba, amount: f32) -> Rgba {
    let amount = if amount.is_finite() {
        amount.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let mix = |channel: u8| -> u8 {
        let c = f32::from(channel);
        (c + (255.0 - c) * amount).round().clamp(0.0, 255.0) as u8
    };
    Rgba::with_alpha(mix(color.r), mix(color.g), mix(color.b), color.a)
}

/// 选中脉冲：`1 + 0.10 sin(7 t)`（非有限时间按 0 处理）。
pub(crate) fn highlight_pulse(time: f64) -> f32 {
    let time = if time.is_finite() { time } else { 0.0 };
    1.0 + PULSE_AMPLITUDE * (time * PULSE_RATE).sin() as f32
}

/// 每种细胞器在 scale = 1 时的保守包围半径（特写锚点取景用）。
pub(crate) fn organelle_extent(id: &str) -> f32 {
    match id {
        "nucleus" => 1.65,
        "mitochondrion" => 1.2,
        "er" => 2.6,
        "ribosome" => 1.5,
        "golgi" => 1.6,
        "lysosome" => 1.35,
        "centrosome" => 0.75,
        "cell_wall" => 13.2,
        "vacuole" => 3.0,
        "chloroplast" => 0.8,
        _ => 1.0,
    }
}

/// 特写小窗的透明锚点半边长：覆盖选中细胞器的最大脉冲尺寸。
pub(crate) fn inset_anchor(id: &str) -> f32 {
    let max_extent = organelle_extent(id) * INSET_SCALE * (1.0 + PULSE_AMPLITUDE);
    max_extent.max(4.0)
}

fn push_sphere(scene: &mut Scene3D, center: Vec3, radius: f32, color: Rgba) {
    scene.spheres.push(Sphere {
        center,
        radius,
        color,
    });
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

fn push_polyline(scene: &mut Scene3D, points: &[Vec3], color: Rgba, width: f32) {
    for pair in points.windows(2) {
        push_line(scene, pair[0], pair[1], color, width);
    }
}

fn push_name_label(scene: &mut Scene3D, at: Vec3, text: &'static str) {
    scene.labels.push(Label {
        at,
        text,
        color: COLOR_LABEL,
        size: MAIN_LABEL_SIZE,
    });
}

/// 半透明细胞膜大球；`rings` 为真时再加 3 条经纬环线（动物细胞）。
fn push_membrane(scene: &mut Scene3D, radius: f32, rings: bool) {
    push_sphere(scene, Vec3::ZERO, radius, COLOR_MEMBRANE);
    if !rings {
        return;
    }
    for ring in 0..3 {
        let mut prev: Option<Vec3> = None;
        for i in 0..=MEMBRANE_RING_SEGMENTS {
            let angle = std::f32::consts::TAU * i as f32 / MEMBRANE_RING_SEGMENTS as f32;
            let point = match ring {
                0 => Vec3::new(radius * angle.cos(), 0.0, radius * angle.sin()),
                1 => Vec3::new(radius * angle.cos(), radius * angle.sin(), 0.0),
                _ => Vec3::new(0.0, radius * angle.cos(), radius * angle.sin()),
            };
            if let Some(from) = prev {
                push_line(scene, from, point, COLOR_MEMBRANE_RING, MEMBRANE_RING_WIDTH);
            }
            prev = Some(point);
        }
    }
}

/// 长方体线框（12 条棱）。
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

/// 画一种细胞器的几何（不含名称标签；主场景与特写小窗共用）。
///
/// `scale` 是整体缩放；`highlight` 为选中脉冲系数（未选中传 1.0）：
/// 半径/线宽乘以 `highlight`，颜色按脉冲幅度向白色提亮（峰值 30%，未选中 0%）。
pub(crate) fn push_organelle(
    scene: &mut Scene3D,
    organelle_id: &str,
    center: Vec3,
    scale: f32,
    highlight: f32,
    _time: f64,
) {
    let scale = if scale.is_finite() {
        scale.max(0.01)
    } else {
        1.0
    };
    let highlight = if highlight.is_finite() {
        highlight.clamp(0.5, 2.0)
    } else {
        1.0
    };
    let hs = scale * highlight;
    let highlight_mix = ((highlight - 1.0).abs() / PULSE_AMPLITUDE).clamp(0.0, 1.0);
    let shade = |color: Rgba| lighten(color, 0.30 * highlight_mix);
    match organelle_id {
        "nucleus" => {
            // 紫色大球 + 朝向镜头的粉色核仁小球。
            push_sphere(scene, center, 1.6 * hs, shade(COLOR_NUCLEUS));
            push_sphere(
                scene,
                center + Vec3::new(0.35, -0.9, 0.35) * hs,
                0.6 * hs,
                shade(COLOR_NUCLEOLUS),
            );
        }
        "mitochondrion" => {
            // 3 个重叠橙球组成椭球 + 3 条折线状嵴。
            const MITO_SPHERES: [(Vec3, f32); 3] = [
                (Vec3::new(-0.6, 0.0, 0.0), 0.55),
                (Vec3::new(0.0, 0.0, 0.0), 0.75),
                (Vec3::new(0.6, 0.0, 0.0), 0.55),
            ];
            for (offset, radius) in MITO_SPHERES {
                push_sphere(
                    scene,
                    center + offset * hs,
                    radius * hs,
                    shade(COLOR_MITOCHONDRION),
                );
            }
            for i in 0..3 {
                let x = -0.45 + i as f32 * 0.45;
                let crista = [
                    Vec3::new(x - 0.12, -0.66, 0.42),
                    Vec3::new(x + 0.12, -0.66, 0.14),
                    Vec3::new(x - 0.12, -0.66, -0.14),
                    Vec3::new(x + 0.12, -0.66, -0.42),
                ]
                .map(|point| center + point * hs);
                push_polyline(
                    scene,
                    &crista,
                    shade(COLOR_MITOCHONDRION_CRISTAE),
                    0.09 * hs,
                );
            }
        }
        "er" => {
            // 3 圈轻微起伏的青色折线环（核周膜状通道网络）。
            const RINGS: [(f32, f32); 3] = [(1.8, 0.0), (2.15, 1.1), (2.5, 2.2)];
            const SEGMENTS: usize = 16;
            for (base_radius, phase) in RINGS {
                let mut points = Vec::with_capacity(SEGMENTS + 1);
                for j in 0..=SEGMENTS {
                    let angle = std::f32::consts::TAU * j as f32 / SEGMENTS as f32 + phase;
                    let radius = (base_radius + 0.09 * (3.0 * angle).sin()) * hs;
                    points
                        .push(center + Vec3::new(radius * angle.cos(), 0.0, radius * angle.sin()));
                }
                push_polyline(scene, &points, shade(COLOR_ER), 0.09 * hs);
            }
        }
        "ribosome" => {
            // 10 个散布的小紫球。
            const OFFSETS: [Vec3; 10] = [
                Vec3::new(-1.15, 0.0, 0.35),
                Vec3::new(-0.65, 0.25, -0.55),
                Vec3::new(-0.15, -0.2, 0.75),
                Vec3::new(0.35, 0.15, -0.25),
                Vec3::new(0.85, -0.15, 0.5),
                Vec3::new(-0.8, -0.1, -0.85),
                Vec3::new(0.1, 0.1, -1.0),
                Vec3::new(0.8, 0.0, -0.85),
                Vec3::new(-0.35, -0.25, 1.1),
                Vec3::new(1.15, 0.2, -0.1),
            ];
            for offset in OFFSETS {
                push_sphere(
                    scene,
                    center + offset * hs,
                    0.18 * hs,
                    shade(COLOR_RIBOSOME),
                );
            }
        }
        "golgi" => {
            // 4 层弯曲的黄色叠片多边形 + 小囊泡球。
            const LAYERS: usize = 4;
            const LAYER_XS: [f32; 5] = [-0.95, -0.5, 0.0, 0.5, 0.95];
            const CURVE: f32 = 0.20;
            const THICKNESS: f32 = 0.065;
            for layer in 0..LAYERS {
                let z0 = -0.48 + layer as f32 * 0.32;
                let mut corners = Vec::with_capacity(LAYER_XS.len() * 2);
                for &x in &LAYER_XS {
                    corners.push(center + Vec3::new(x, -0.1, z0 + CURVE * x * x + THICKNESS) * hs);
                }
                for &x in LAYER_XS.iter().rev() {
                    corners.push(center + Vec3::new(x, -0.1, z0 + CURVE * x * x - THICKNESS) * hs);
                }
                scene.polygons.push(Polygon {
                    corners,
                    color: shade(COLOR_GOLGI),
                });
            }
            const VESICLES: [Vec3; 4] = [
                Vec3::new(-1.25, -0.1, 0.65),
                Vec3::new(1.25, -0.1, 0.65),
                Vec3::new(-1.1, -0.1, -0.65),
                Vec3::new(1.1, -0.1, -0.65),
            ];
            for offset in VESICLES {
                push_sphere(
                    scene,
                    center + offset * hs,
                    0.16 * hs,
                    shade(COLOR_GOLGI_VESICLE),
                );
            }
        }
        "lysosome" => {
            // 3 个珊瑚红小球。
            const OFFSETS: [Vec3; 3] = [
                Vec3::new(-0.7, 0.0, -0.2),
                Vec3::new(0.35, 0.0, 0.4),
                Vec3::new(0.75, 0.0, -0.45),
            ];
            for offset in OFFSETS {
                push_sphere(
                    scene,
                    center + offset * hs,
                    0.45 * hs,
                    shade(COLOR_LYSOSOME),
                );
            }
        }
        "centrosome" => {
            // 2 根互相垂直的粗短棒 + 中心小球。
            push_line(
                scene,
                center + Vec3::new(-0.6, 0.0, 0.0) * hs,
                center + Vec3::new(0.6, 0.0, 0.0) * hs,
                shade(COLOR_CENTROSOME),
                0.24 * hs,
            );
            push_line(
                scene,
                center + Vec3::new(0.0, 0.0, -0.6) * hs,
                center + Vec3::new(0.0, 0.0, 0.6) * hs,
                shade(COLOR_CENTROSOME),
                0.24 * hs,
            );
            push_sphere(scene, center, 0.22 * hs, shade(COLOR_CENTROSOME_CENTER));
        }
        "cell_wall" => {
            // 最外层的绿色线框长方体。
            push_wire_box(
                scene,
                center,
                CELL_WALL_HALF * hs,
                shade(COLOR_CELL_WALL),
                CELL_WALL_LINE_WIDTH * hs,
            );
        }
        "vacuole" => {
            // 中央半透明浅蓝大球。
            push_sphere(scene, center, 3.0 * hs, shade(COLOR_VACUOLE));
        }
        "chloroplast" => {
            // 3 个重叠绿球组成的椭球 + 2 条深绿基粒线。
            const CHLOROPLAST_SPHERES: [(Vec3, f32); 3] = [
                (Vec3::new(-0.32, 0.0, 0.0), 0.42),
                (Vec3::new(0.0, 0.0, 0.0), 0.55),
                (Vec3::new(0.32, 0.0, 0.0), 0.42),
            ];
            for (offset, radius) in CHLOROPLAST_SPHERES {
                push_sphere(
                    scene,
                    center + offset * hs,
                    radius * hs,
                    shade(COLOR_CHLOROPLAST),
                );
            }
            for x in [-0.18_f32, 0.18] {
                push_line(
                    scene,
                    center + Vec3::new(x, -0.5, 0.22) * hs,
                    center + Vec3::new(x, -0.5, -0.22) * hs,
                    shade(COLOR_CHLOROPLAST_GRANA),
                    0.07 * hs,
                );
            }
        }
        _ => {}
    }
}

fn organelle_highlight(sim: &CellStructureSim, id: &str, pulse: f32) -> f32 {
    if sim.selected == Some(id) { pulse } else { 1.0 }
}

fn push_animal_cell(sim: &CellStructureSim, scene: &mut Scene3D, pulse: f32) {
    push_membrane(scene, MEMBRANE_RADIUS_ANIMAL, true);
    for organelle in available_organelles(CellType::Animal) {
        let Some(placement) = animal_placement(organelle.id) else {
            continue;
        };
        let highlight = organelle_highlight(sim, organelle.id, pulse);
        push_organelle(
            scene,
            organelle.id,
            placement.center,
            placement.scale,
            highlight,
            sim.time,
        );
        push_name_label(scene, placement.label, organelle.name);
    }
}

fn push_plant_cell(sim: &CellStructureSim, scene: &mut Scene3D, pulse: f32) {
    push_membrane(scene, MEMBRANE_RADIUS_PLANT, false);
    for organelle in available_organelles(CellType::Plant) {
        let highlight = organelle_highlight(sim, organelle.id, pulse);
        if organelle.id == "chloroplast" {
            for position in CHLOROPLAST_POSITIONS {
                push_organelle(
                    scene,
                    organelle.id,
                    position,
                    CHLOROPLAST_SCALE,
                    highlight,
                    sim.time,
                );
            }
            push_name_label(scene, CHLOROPLAST_LABEL, organelle.name);
            continue;
        }
        let Some(placement) = plant_placement(organelle.id) else {
            continue;
        };
        push_organelle(
            scene,
            organelle.id,
            placement.center,
            placement.scale,
            highlight,
            sim.time,
        );
        push_name_label(scene, placement.label, organelle.name);
    }
}

/// 填充细胞结构的主 3D 场景（纯读 `sim`，不修改模型状态）。
pub(crate) fn add_cell_scene(sim: &CellStructureSim, scene: &mut Scene3D) {
    let pulse = highlight_pulse(sim.time);
    match sim.cell_type {
        CellType::Animal => push_animal_cell(sim, scene, pulse),
        CellType::Plant => push_plant_cell(sim, scene, pulse),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::biology::cell_structure::{ORGANELLES, Organelle, SHARED_ORGANELLES};
    use sci_core::Simulation;

    const TIME_PEAK: f64 = std::f64::consts::FRAC_PI_2 / PULSE_RATE;
    const TIME_TROUGH: f64 = 3.0 * std::f64::consts::FRAC_PI_2 / PULSE_RATE;

    fn sim_of(cell_type: CellType) -> CellStructureSim {
        let mut sim = CellStructureSim::new();
        sim.reset(1);
        if cell_type == CellType::Plant {
            sim.trigger_action("plant_cell").expect("switch to plant");
        }
        sim
    }

    fn scene_of(sim: &CellStructureSim) -> Scene3D {
        let mut scene = Scene3D::default();
        add_cell_scene(sim, &mut scene);
        scene
    }

    fn sorted_names(organelles: &[Organelle]) -> Vec<&'static str> {
        let mut names: Vec<&'static str> = organelles.iter().map(|o| o.name).collect();
        names.sort_unstable();
        names
    }

    fn label_texts(scene: &Scene3D) -> Vec<&'static str> {
        let mut texts: Vec<&'static str> = scene.labels.iter().map(|l| l.text).collect();
        texts.sort_unstable();
        texts
    }

    /// 场景里是否出现某种颜色的球/线/多边形（原色或高亮提亮后的颜色）。
    fn has_color(scene: &Scene3D, base: Rgba) -> bool {
        let lit = lighten(base, 0.30);
        scene
            .spheres
            .iter()
            .any(|s| s.color == base || s.color == lit)
            || scene
                .lines
                .iter()
                .any(|l| l.color == base || l.color == lit)
            || scene
                .polygons
                .iter()
                .any(|p| p.color == base || p.color == lit)
    }

    fn find_by_color(scene: &Scene3D, base: Rgba) -> &Sphere {
        let lit = lighten(base, 0.30);
        scene
            .spheres
            .iter()
            .find(|s| s.color == base || s.color == lit)
            .expect("organelle sphere")
    }

    #[test]
    fn animal_scene_has_seven_labels_and_no_plant_only_geometry() {
        let sim = sim_of(CellType::Animal);
        let scene = scene_of(&sim);
        assert_eq!(label_texts(&scene), sorted_names(SHARED_ORGANELLES));
        for plant_only in [
            "细胞壁 (cell wall)",
            "大液泡 (large vacuole)",
            "叶绿体 (chloroplast)",
        ] {
            assert!(
                !scene.labels.iter().any(|label| label.text == plant_only),
                "动物细胞不应有 {plant_only} 标签"
            );
        }
        // 半透明细胞膜大球 r7.2 + 经纬环线
        assert!(
            scene.spheres.iter().any(|s| s.color == COLOR_MEMBRANE
                && (s.radius - MEMBRANE_RADIUS_ANIMAL).abs() < 1e-6
                && s.center == Vec3::ZERO),
            "动物细胞膜球 r7.2"
        );
        assert!(
            scene.lines.iter().any(|l| l.color == COLOR_MEMBRANE_RING),
            "细胞膜经纬环线"
        );
        assert!(
            !scene
                .spheres
                .iter()
                .any(|s| s.color == COLOR_MEMBRANE
                    && (s.radius - MEMBRANE_RADIUS_PLANT).abs() < 1e-6),
            "动物细胞没有植物膜 r6.5"
        );
        // 动物场景不含植物专属几何
        assert!(!has_color(&scene, COLOR_CELL_WALL), "不应有细胞壁线框");
        assert!(!has_color(&scene, COLOR_VACUOLE), "不应有大液泡");
        assert!(!has_color(&scene, COLOR_CHLOROPLAST), "不应有叶绿体");
        // 7 种共享细胞器的几何都在
        for color in [
            COLOR_NUCLEUS,
            COLOR_NUCLEOLUS,
            COLOR_MITOCHONDRION,
            COLOR_ER,
            COLOR_RIBOSOME,
            COLOR_GOLGI,
            COLOR_LYSOSOME,
            COLOR_CENTROSOME,
        ] {
            assert!(has_color(&scene, color), "缺少颜色 {color:?} 的几何");
        }
        assert!(!scene.polygons.is_empty(), "高尔基体叠片多边形");
    }

    #[test]
    fn plant_scene_adds_wall_vacuole_and_chloroplasts() {
        let sim = sim_of(CellType::Plant);
        let scene = scene_of(&sim);
        assert_eq!(label_texts(&scene), sorted_names(ORGANELLES));
        // 细胞壁：12 条绿色棱、宽 0.4、半尺寸 8.8×6.4×7.0
        let wall: Vec<&Line> = scene
            .lines
            .iter()
            .filter(|l| l.color == COLOR_CELL_WALL)
            .collect();
        assert_eq!(wall.len(), 12, "细胞壁 12 条棱");
        let mut along = [0usize; 3];
        for line in &wall {
            assert!((line.width - CELL_WALL_LINE_WIDTH).abs() < 1e-6);
            assert!(!line.dashed);
            let delta = line.to - line.from;
            let axes = [delta.x.abs(), delta.y.abs(), delta.z.abs()];
            let major = axes
                .iter()
                .position(|v| *v > 1e-4)
                .expect("细胞壁棱沿坐标轴");
            assert_eq!(axes.iter().filter(|v| **v > 1e-4).count(), 1);
            along[major] += 1;
            let half = [CELL_WALL_HALF.x, CELL_WALL_HALF.y, CELL_WALL_HALF.z];
            assert!((axes[major] - 2.0 * half[major]).abs() < 1e-4);
            let mid = (line.from + line.to) * 0.5;
            let mid_axes = [mid.x, mid.y, mid.z];
            for axis in 0..3 {
                if axis != major {
                    assert!((mid_axes[axis].abs() - half[axis]).abs() < 1e-4);
                }
            }
        }
        assert_eq!(along, [4, 4, 4], "每个方向 4 条棱");
        // 内层细胞膜 r6.5；大液泡中央半透明大球 r3.0
        assert!(
            scene
                .spheres
                .iter()
                .any(|s| s.color == COLOR_MEMBRANE
                    && (s.radius - MEMBRANE_RADIUS_PLANT).abs() < 1e-6),
            "植物内层细胞膜 r6.5"
        );
        assert!(
            !scene
                .spheres
                .iter()
                .any(|s| s.color == COLOR_MEMBRANE
                    && (s.radius - MEMBRANE_RADIUS_ANIMAL).abs() < 1e-6),
            "植物细胞不画动物膜 r7.2"
        );
        assert!(
            scene.spheres.iter().any(|s| s.color == COLOR_VACUOLE
                && s.center == Vec3::ZERO
                && (s.radius - 3.0).abs() < 1e-6),
            "大液泡中央球 r3.0"
        );
        // 5 个叶绿体散在外周：每个 3 个重叠绿球
        let chloro: Vec<&Sphere> = scene
            .spheres
            .iter()
            .filter(|s| s.color == COLOR_CHLOROPLAST)
            .collect();
        assert_eq!(chloro.len(), CHLOROPLAST_POSITIONS.len() * 3);
        for position in CHLOROPLAST_POSITIONS {
            assert!(
                chloro.iter().any(|s| (s.center - position).length() < 1e-4),
                "缺少位置 {position:?} 的叶绿体"
            );
            assert!(
                position.x.hypot(position.z) > 4.0,
                "叶绿体应散在外周：{position:?}"
            );
        }
        // 植物保留全部 7 种共享细胞器
        for color in [
            COLOR_NUCLEUS,
            COLOR_MITOCHONDRION,
            COLOR_ER,
            COLOR_RIBOSOME,
            COLOR_GOLGI,
            COLOR_LYSOSOME,
            COLOR_CENTROSOME,
        ] {
            assert!(has_color(&scene, color), "植物缺少颜色 {color:?} 的几何");
        }
    }

    #[test]
    fn switching_back_to_animal_removes_plant_only_geometry() {
        let mut sim = sim_of(CellType::Plant);
        sim.time = TIME_PEAK;
        sim.trigger_action("cell_wall").expect("select cell wall");
        let plant = scene_of(&sim);
        assert!(has_color(&plant, COLOR_CELL_WALL));
        assert!(has_color(&plant, COLOR_VACUOLE));
        assert!(has_color(&plant, COLOR_CHLOROPLAST));
        // 选中的细胞壁线宽随脉冲缩放
        let wall_line = plant
            .lines
            .iter()
            .find(|l| l.color == lighten(COLOR_CELL_WALL, 0.30))
            .expect("highlighted cell wall line");
        assert!((wall_line.width - CELL_WALL_LINE_WIDTH * 1.1).abs() < 1e-4);

        sim.trigger_action("animal_cell").expect("switch to animal");
        assert_eq!(sim.selected, None);
        let animal = scene_of(&sim);
        assert!(!has_color(&animal, COLOR_CELL_WALL));
        assert!(!has_color(&animal, COLOR_VACUOLE));
        assert!(!has_color(&animal, COLOR_CHLOROPLAST));
        assert!(
            !animal
                .lines
                .iter()
                .any(|l| l.color == COLOR_CELL_WALL || l.color == lighten(COLOR_CELL_WALL, 0.30))
        );
        assert_eq!(label_texts(&animal), sorted_names(SHARED_ORGANELLES));
        assert!(
            animal
                .spheres
                .iter()
                .any(|s| s.color == COLOR_MEMBRANE
                    && (s.radius - MEMBRANE_RADIUS_ANIMAL).abs() < 1e-6),
            "切回动物恢复 r7.2 细胞膜"
        );
        assert!(
            !animal
                .spheres
                .iter()
                .any(|s| s.color == COLOR_MEMBRANE
                    && (s.radius - MEMBRANE_RADIUS_PLANT).abs() < 1e-6),
            "切回动物不残留植物膜 r6.5"
        );
    }

    #[test]
    fn selected_organelle_pulses_and_unselected_scene_is_static() {
        // 未选中：时间变化不影响场景
        let mut idle = sim_of(CellType::Animal);
        idle.time = TIME_PEAK;
        let peak_idle = scene_of(&idle);
        idle.time = TIME_TROUGH;
        let trough_idle = scene_of(&idle);
        assert_eq!(peak_idle, trough_idle, "未选中时场景不随时间变化");
        let nucleus_idle = find_by_color(&peak_idle, COLOR_NUCLEUS);
        assert!((nucleus_idle.radius - 1.6).abs() < 1e-5);
        assert_eq!(nucleus_idle.color, COLOR_NUCLEUS);
        let mito_center = Vec3::new(2.6, 0.0, 2.6);
        let mito_idle = peak_idle
            .spheres
            .iter()
            .find(|s| s.center == mito_center)
            .expect("线粒体中心球");
        assert!((mito_idle.radius - 0.75).abs() < 1e-5);

        // 选中细胞核：峰值（sin = 1 -> highlight 1.1）与谷值（sin = -1 -> 0.9）
        let mut sim = sim_of(CellType::Animal);
        sim.trigger_action("nucleus").expect("select nucleus");
        sim.time = TIME_PEAK;
        let peak = scene_of(&sim);
        sim.time = TIME_TROUGH;
        let trough = scene_of(&sim);
        let nucleus_peak = find_by_color(&peak, COLOR_NUCLEUS);
        let nucleus_trough = find_by_color(&trough, COLOR_NUCLEUS);
        assert!(
            (nucleus_peak.radius - 1.6 * 1.1).abs() < 1e-4,
            "峰值半径 {}",
            nucleus_peak.radius
        );
        assert!(
            (nucleus_trough.radius - 1.6 * 0.9).abs() < 1e-4,
            "谷值半径 {}",
            nucleus_trough.radius
        );
        assert!(nucleus_peak.radius > nucleus_trough.radius);
        let lit_nucleus = lighten(COLOR_NUCLEUS, 0.30);
        assert_eq!(nucleus_peak.color, lit_nucleus);
        assert_eq!(nucleus_trough.color, lit_nucleus);
        assert_ne!(nucleus_peak.color, COLOR_NUCLEUS);
        // 核仁跟随脉冲
        let nucleolus_peak = find_by_color(&peak, COLOR_NUCLEOLUS);
        assert!((nucleolus_peak.radius - 0.6 * 1.1).abs() < 1e-4);
        assert_eq!(nucleolus_peak.color, lighten(COLOR_NUCLEOLUS, 0.30));
        // 未选中的线粒体不变
        let mito_peak = peak
            .spheres
            .iter()
            .find(|s| s.center == mito_center)
            .expect("线粒体");
        let mito_trough = trough
            .spheres
            .iter()
            .find(|s| s.center == mito_center)
            .expect("线粒体");
        assert_eq!(mito_peak.color, COLOR_MITOCHONDRION);
        assert_eq!(mito_peak.radius, mito_trough.radius);
        assert!((mito_peak.radius - 0.75).abs() < 1e-5);

        // 改选线粒体：高亮转移，细胞核恢复
        sim.trigger_action("mitochondrion")
            .expect("select mitochondrion");
        sim.time = TIME_PEAK;
        let moved = scene_of(&sim);
        let nucleus_moved = find_by_color(&moved, COLOR_NUCLEUS);
        assert_eq!(nucleus_moved.color, COLOR_NUCLEUS);
        assert!((nucleus_moved.radius - 1.6).abs() < 1e-5);
        let mito_moved = moved
            .spheres
            .iter()
            .find(|s| s.center == mito_center)
            .expect("线粒体");
        assert!((mito_moved.radius - 0.75 * 1.1).abs() < 1e-4);
        assert_eq!(mito_moved.color, lighten(COLOR_MITOCHONDRION, 0.30));

        // 线型细胞器（中心体）选中时线宽也随脉冲缩放并提亮
        let mut line_sim = sim_of(CellType::Animal);
        line_sim
            .trigger_action("centrosome")
            .expect("select centrosome");
        line_sim.time = TIME_PEAK;
        let line_peak = scene_of(&line_sim);
        let rod_peak = line_peak
            .lines
            .iter()
            .find(|l| l.color == lighten(COLOR_CENTROSOME, 0.30))
            .expect("高亮中心体短棒");
        assert!((rod_peak.width - 0.24 * 1.1).abs() < 1e-4);
    }
}
