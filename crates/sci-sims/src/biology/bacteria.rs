//! Bacterial structure and the mechanisms of major antibiotics / phage therapy.
//!
//! The model shows a rod-shaped bacterium with a peptidoglycan cell wall (outer
//! teal shell), a phospholipid cell membrane (inner coral shell), cytoplasm,
//! ribosomes, nucleoid DNA and a flagellum. Buttons trigger four mechanisms:
//!
//! - Penicillin (beta-lactam): blocks cell-wall cross-linking, so the wall
//!   weakens, water enters osmotically, the cell swells and finally bursts.
//! - Polymyxin (membrane-active): makes pores in the cell membrane; content
//!   leaks out and the membrane dissolves while the wall stays.
//! - Bacteriophage: attaches, injects DNA, replicates/assembles and lyses the
//!   bacterium, releasing new phages.
//! - Prontosil (first-generation sulfonamide dye): inhibits folate synthesis;
//!   the bacterium stops growing/div-iding but does NOT burst.

use std::collections::VecDeque;

use sci_core::{
    ActionSpec, CameraPreset, Chart, Label, Line, ParamSet, Readout, Rgba, Scene3D, Series,
    SimError, SimMetadata, SimOutput, SimRng, Simulation, Sphere, Subject, Vec3,
};

use super::basepair::{COLOR_BACKBONE, base_color, bond_count, complement_letter};

pub(crate) const METADATA: SimMetadata = SimMetadata {
    id: "bacteria",
    title: "细菌结构与抗生素机制 (Bacteria & Antibiotics)",
    subject: Subject::Biology,
    branch: "微生物与药物 (Microbes & Medicine)",
    tags: &[
        "细菌结构 (bacterial structure)",
        "抗生素 (antibiotics)",
        "噬菌体 (bacteriophage)",
    ],
    summary: "看看一个细菌 (bacterium) 的结构，再试试青霉素 (penicillin)、多黏菌素 (polymyxin)、噬菌体 (bacteriophage) 和第一代磺胺染料 (sulfonamide dye) 分别怎样对付它。",
    hint: "点左边按钮切换机制：青霉素 (penicillin) 阻断细胞壁 (cell wall) 合成，细菌 (bacterium) 吸水膨胀直到胀破（溶菌 lysis）；多黏菌素 (polymyxin) 溶解细胞膜 (cell membrane)，内容物漏出；噬菌体 (bacteriophage) 吸附 (attachment)、注入 (injection) DNA、复制组装后裂解 (lysis) 细菌；百浪多息 (Prontosil)（第一代磺胺染料）进入细菌后像一把红色大锁和链条一样锁住叶酸 (folic acid) 合成酶 (folate enzyme)、让细菌停止繁殖，不会把它撑破。拖拽旋转视角、滚轮缩放、双击复位。",
    note: "小知识：细菌 (bacterium) 基本结构包括细胞壁 (cell wall)（肽聚糖网 peptidoglycan）、细胞膜 (cell membrane)（磷脂双分子层 phospholipid bilayer）、细胞质 (cytoplasm)、核糖体 (ribosome) 和核区 DNA（拟核 nucleoid），有些还有荚膜 (capsule) 和鞭毛 (flagellum)。青霉素 (penicillin) 等 β-内酰胺类 (beta-lactams) 抑制细胞壁肽聚糖交联，细菌在低渗环境中吸水膨胀、最终胀破（溶菌 lysis）。多黏菌素 (polymyxin)/达托霉素等作用于细胞膜，使膜出现孔洞、内容物外漏。噬菌体 (bacteriophage) 吸附 (attachment) 细菌后注入 DNA，利用细菌复制组装新噬菌体并裂解 (lysis) 释放。第一代磺胺药百浪多息（Prontosil）其实是一种红色偶氮染料，在体内分解出磺胺 (sulfonamide)；磺胺的结构和细菌合成叶酸 (folic acid) 的原料对氨基苯甲酸 (PABA) 很像，像一把「假钥匙」插进叶酸合成酶 (folate enzyme) 的活性位点并卡住它（竞争性抑制 competitive inhibition），酶被「锁住」没法工作，细菌就停止繁殖（抑菌 bacteriostatic）而不会把细菌胀破——模拟中用红色大锁 + 红色分子链条的「锁住」画面来表现。真正「撑破」细菌的是抑制细胞壁的抗生素 (antibiotics)。教学简化：结构、分子与时间均做了示意放大，不模拟具体生化通路细节；实际用药需遵医嘱。",
    canvas_hint: "Shift/右键拖拽旋转视角 · 滚轮缩放 · 双击复位",
};

const ACTION_PENICILLIN: &str = "penicillin";
const ACTION_POLYMYXIN: &str = "polymyxin";
const ACTION_PHAGE: &str = "bacteriophage";
const ACTION_SULFA: &str = "prontosil";

const ACTIONS: [ActionSpec; 4] = [
    ActionSpec {
        id: ACTION_PENICILLIN,
        label: "青霉素 (penicillin)（细胞壁 cell wall）",
        description: "抑制细胞壁 (cell wall) 肽聚糖 (peptidoglycan) 交联：细胞壁变薄，细菌 (bacterium) 吸水膨胀直到胀破（溶菌 lysis）",
    },
    ActionSpec {
        id: ACTION_POLYMYXIN,
        label: "多黏菌素 (polymyxin)（细胞膜 cell membrane）",
        description: "破坏细胞膜 (cell membrane)：膜上出现孔洞，内容物漏出，细菌 (bacterium) 死亡",
    },
    ActionSpec {
        id: ACTION_PHAGE,
        label: "噬菌体 (bacteriophage)",
        description: "吸附 (attachment) 细菌 (bacterium)、注入 DNA、利用细菌复制新噬菌体 (bacteriophage)，最后裂解 (lysis) 细菌",
    },
    ActionSpec {
        id: ACTION_SULFA,
        label: "百浪多息 (Prontosil)（磺胺染料 sulfonamide dye）",
        description: "第一代磺胺染料 (sulfonamide dye)：进入细菌后像锁链一样锁住叶酸 (folic acid) 合成酶 (folate enzyme)，停止繁殖但不胀破（抑菌 bacteriostatic）",
    },
];

/// Capsule cross-section (in the vertical x–z plane) drawn as two clean bead
/// rings: outer cell wall and inner cell membrane.  The interior is left open
/// so DNA, ribosomes and cytoplasm are easy to see.
const WALL_HALF_LEN: f32 = 5.5;
const WALL_RADIUS: f32 = 5.0;
const MEMBRANE_HALF_LEN: f32 = 4.9;
const MEMBRANE_RADIUS: f32 = 4.3;
/// Bead spacing along the wall / membrane lattices (Å); smaller spheres packed
/// tightly in regular latitude rings so the two layers read as two crisp lines.
const WALL_SPACING: f32 = 0.46;
const MEMBRANE_SPACING: f32 = 0.40;
const WALL_BEAD_RADIUS: f32 = 0.24;
const MEMBRANE_BEAD_RADIUS: f32 = 0.21;
const CYTOPLASM_POINTS: usize = 28;
const RIBOSOME_POINTS: usize = 20;
const DNA_POINTS: usize = 56;
/// Nucleoid DNA is drawn smaller relative to the cell, following the detailed
/// base-pair style of the DNA base-pairing simulation (slate backbone beads,
/// coloured base spheres with A/T/C/G letters and dashed hydrogen bonds).
const DNA_LOOP_SCALE: f32 = 0.75;
const DNA_STRAND_SEPARATION: f32 = 0.46;
const DNA_HELIX_TURNS: f32 = 5.0;
const DNA_RUNG_STRIDE: usize = 4;
const DNA_BACKBONE_RADIUS: f32 = 0.11;
const DNA_BASE_RADIUS: f32 = 0.16;
const DNA_LETTER_SIZE: f32 = 4.0;
/// Template-strand bases along the loop (one base per visible pair).
const DNA_TEMPLATE: [&str; 14] = [
    "A", "T", "G", "C", "A", "T", "G", "C", "A", "T", "G", "C", "A", "T",
];
const COLOR_DNA_LETTER: Rgba = Rgba::rgb(15, 23, 42);
const COLOR_DNA_HBOND: Rgba = Rgba::with_alpha(241, 245, 249, 220);

const PENICILLIN_BURST_S: f32 = 2.6;
const POLYMYXIN_LYSIS_S: f32 = 2.0;
const PHAGE_ATTACH_S: f32 = 0.8;
const PHAGE_INJECT_S: f32 = 1.6;
const PHAGE_REPLICATE_S: f32 = 3.0;
const SULFA_ENTER_S: f32 = 1.6;
/// 百浪多息锁链：环绕大锁的红色染料分子数、链条椭圆半径与中心。
const SULFA_CHAIN_BEADS: usize = 20;
const SULFA_CHAIN_RX: f32 = 2.45;
const SULFA_CHAIN_RZ: f32 = 2.1;
const SULFA_CHAIN_CENTER_Z: f32 = -0.15;
/// 大锁（锁体 x ±1.35、z -1.65..0.15，锁梁半径 0.82）。
const SULFA_LOCK_HALF_W: f32 = 1.35;
const SULFA_LOCK_TOP: f32 = 0.15;
const SULFA_LOCK_BOTTOM: f32 = -1.65;
const SULFA_LOCK_SHACKLE_R: f32 = 0.82;
const COLOR_LOCK_KEY: Rgba = Rgba::rgb(253, 224, 71);
const COLOR_LOCK_BRIGHT: Rgba = Rgba::rgb(255, 110, 110);

const HISTORY_SAMPLE_DT: f64 = 0.1;
const HISTORY_MAX_POINTS: usize = 600;

const COLOR_WALL: Rgba = Rgba::rgb(45, 212, 191);
const COLOR_WALL_WEAK: Rgba = Rgba::with_alpha(186, 230, 253, 120);
const COLOR_MEMBRANE: Rgba = Rgba::rgb(248, 113, 113);
const COLOR_CYTOPLASM: Rgba = Rgba::with_alpha(125, 211, 252, 150);
const COLOR_RIBOSOME: Rgba = Rgba::rgb(192, 132, 252);
const COLOR_DNA: Rgba = Rgba::rgb(253, 224, 71);
const COLOR_FLAGELLUM: Rgba = Rgba::with_alpha(226, 232, 240, 220);
const COLOR_PHAGE: Rgba = Rgba::rgb(249, 115, 22);
const COLOR_PHAGE_DNA: Rgba = Rgba::rgb(244, 114, 182);
const COLOR_DYE: Rgba = Rgba::rgb(239, 68, 68);
const COLOR_ANTIBIOTIC: Rgba = Rgba::rgb(56, 189, 248);
const COLOR_LABEL: Rgba = Rgba::rgb(241, 245, 249);
const COLOR_CHART_WALL: Rgba = Rgba::rgb(45, 212, 191);
const COLOR_CHART_MEMBRANE: Rgba = Rgba::rgb(248, 113, 113);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Intact,
    Penicillin,
    Polymyxin,
    Phage,
    Sulfa,
}

/// One visible DNA base pair: two coloured bases on the two backbones plus
/// the number of hydrogen bonds joining them (A–T 2, C–G 3).
#[derive(Debug, Clone, PartialEq)]
struct DnaPair {
    base_a: Vec3,
    base_b: Vec3,
    letter_a: &'static str,
    letter_b: &'static str,
    bonds: usize,
}

#[derive(Debug, Clone, PartialEq)]
struct Templates {
    wall_points: Vec<Vec3>,
    membrane_points: Vec<Vec3>,
    cytoplasm_points: Vec<Vec3>,
    ribosome_points: Vec<Vec3>,
    dna_points: Vec<Vec3>,
    /// Second DNA strand paired with `dna_points` (the first strand).
    dna_partner: Vec<Vec3>,
    /// Base pairs joining the two DNA strands.
    dna_pairs: Vec<DnaPair>,
    flagellum: Vec<Vec3>,
    pili: Vec<(Vec3, Vec3)>,
    phage_anchor: Vec3,
}

/// Samples a capsule outline in the x–z plane (straight middle + rounded
/// caps) uniformly along its perimeter: beads sit side-by-side in one clean
/// ring.  The capsule has total length `2*(half_len + radius)` along x and
/// height `2*radius` along z.
fn capsule_ring(half_len: f32, radius: f32, spacing: f32) -> Vec<Vec3> {
    let perimeter = 4.0 * half_len + 2.0 * std::f32::consts::PI * radius;
    let count = (perimeter / spacing).round().max(8.0) as usize;
    let mut points = Vec::with_capacity(count);
    for i in 0..count {
        let s = perimeter * i as f32 / count as f32;
        let point = if s < 2.0 * half_len {
            // Top straight: left -> right (length 2 * half_len).
            Vec3::new(-half_len + s, 0.0, radius)
        } else if s < 2.0 * half_len + std::f32::consts::PI * radius {
            // Right cap: top -> bottom.
            let t = (s - 2.0 * half_len) / radius;
            let theta = std::f32::consts::FRAC_PI_2 - t;
            Vec3::new(half_len + radius * theta.cos(), 0.0, radius * theta.sin())
        } else if s < 4.0 * half_len + std::f32::consts::PI * radius {
            // Bottom straight: right -> left (length 2 * half_len).
            let t = s - 2.0 * half_len - std::f32::consts::PI * radius;
            Vec3::new(half_len - t, 0.0, -radius)
        } else {
            // Left cap: bottom -> top.
            let t = s - 4.0 * half_len - std::f32::consts::PI * radius;
            let theta = -std::f32::consts::FRAC_PI_2 - t / radius;
            Vec3::new(-half_len + radius * theta.cos(), 0.0, radius * theta.sin())
        };
        points.push(point);
    }
    points
}

#[cfg(test)]
fn capsule_boundary_value(point: Vec3, half_len: f32, radius: f32) -> f32 {
    let dx = (point.x.abs() - half_len).max(0.0);
    (dx * dx + point.z * point.z).sqrt() - radius
}

fn capsule_anchor(half_len: f32, radius: f32, angle_deg: f32) -> Vec3 {
    let theta = angle_deg.to_radians();
    Vec3::new(half_len + radius * theta.cos(), 0.0, radius * theta.sin())
}

fn build_templates() -> Templates {
    let wall_points = capsule_ring(WALL_HALF_LEN, WALL_RADIUS, WALL_SPACING);
    let membrane_points = capsule_ring(MEMBRANE_HALF_LEN, MEMBRANE_RADIUS, MEMBRANE_SPACING);
    let golden = 2.399_963_2_f32;
    let cytoplasm_points: Vec<Vec3> = (0..CYTOPLASM_POINTS)
        .map(|i| {
            let k = (i as f32 + 0.5) / CYTOPLASM_POINTS as f32;
            let r = k.sqrt();
            let angle = i as f32 * golden;
            Vec3::new(
                (MEMBRANE_HALF_LEN + 0.8) * r * angle.cos() * 0.86,
                0.35 * (i as f32 * 1.7).sin(),
                (MEMBRANE_RADIUS - 0.4) * r * angle.sin() * 0.84,
            )
        })
        .collect();
    let ribosome_points: Vec<Vec3> = (0..RIBOSOME_POINTS)
        .map(|i| {
            let k = (i as f32 + 0.5) / RIBOSOME_POINTS as f32;
            let r = (0.35 + 0.55 * k).sqrt();
            let angle = i as f32 * golden + 0.7;
            Vec3::new(
                (MEMBRANE_HALF_LEN + 0.6) * r * angle.cos() * 0.88,
                0.35 * (i as f32 * 2.1 + 0.4).sin(),
                (MEMBRANE_RADIUS - 0.3) * r * angle.sin() * 0.82,
            )
        })
        .collect();
    let mut dna_centers = Vec::with_capacity(DNA_POINTS);
    for k in 0..DNA_POINTS {
        let t = k as f32 / DNA_POINTS as f32 * std::f32::consts::TAU;
        dna_centers.push(
            DNA_LOOP_SCALE
                * Vec3::new(
                    3.4 * t.cos() + 0.9 * (3.0 * t).cos(),
                    0.0,
                    1.7 * (2.0 * t).sin() + 0.55 * t.sin(),
                ),
        );
    }
    // Wind two strands around the nucleoid centre line so the closed loop
    // reads as a double helix: one strand on each side of the axis, crossing
    // over as the twist advances, with base-pair rungs in between.
    let n_dna = dna_centers.len();
    let mut dna_points = Vec::with_capacity(n_dna);
    let mut dna_partner = Vec::with_capacity(n_dna);
    for k in 0..n_dna {
        let prev = dna_centers[(k + n_dna - 1) % n_dna];
        let next = dna_centers[(k + 1) % n_dna];
        let tangent = (next - prev).normalized_or(Vec3::new(1.0, 0.0, 0.0));
        let perp = Vec3::new(-tangent.z, 0.0, tangent.x);
        let theta = k as f32 / n_dna as f32 * std::f32::consts::TAU * DNA_HELIX_TURNS;
        let offset = perp * (DNA_STRAND_SEPARATION * theta.cos())
            + Vec3::new(0.0, DNA_STRAND_SEPARATION * theta.sin(), 0.0);
        dna_points.push(dna_centers[k] + offset);
        dna_partner.push(dna_centers[k] - offset);
    }
    let dna_pairs: Vec<DnaPair> = (0..n_dna)
        .step_by(DNA_RUNG_STRIDE)
        .enumerate()
        .map(|(pair_index, k)| {
            let a = dna_points[k];
            let b = dna_partner[k];
            let span = (b - a).length();
            let dir = (b - a).normalized_or(Vec3::new(0.0, 0.0, 1.0));
            let letter_a = DNA_TEMPLATE[pair_index % DNA_TEMPLATE.len()];
            DnaPair {
                base_a: a + dir * (span * 0.25),
                base_b: b - dir * (span * 0.25),
                letter_a,
                letter_b: complement_letter(letter_a),
                bonds: bond_count(letter_a),
            }
        })
        .collect();
    let mut flagellum = Vec::with_capacity(26);
    for k in 0..=24 {
        let f = k as f32 / 24.0;
        flagellum.push(Vec3::new(
            -(WALL_HALF_LEN + WALL_RADIUS) - 7.2 * f,
            0.0,
            1.4 * f * (f * 9.0).sin(),
        ));
    }
    let mut pili = Vec::new();
    let stride = (wall_points.len() / 8).max(1);
    for &base in wall_points.iter().step_by(stride).take(8) {
        let dir = base.normalized_or(Vec3::new(0.0, 0.0, 1.0));
        pili.push((base, base + dir * 1.4));
    }
    Templates {
        wall_points,
        membrane_points,
        cytoplasm_points,
        ribosome_points,
        dna_points,
        dna_partner,
        dna_pairs,
        flagellum,
        pili,
        phage_anchor: capsule_anchor(WALL_HALF_LEN, WALL_RADIUS, 50.0),
    }
}

fn lerp_vec3(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    a + (b - a) * t
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// 百浪多息锁链第 `i` 个红色染料分子在环绕大锁的链条椭圆上的目标位置。
fn sulfa_chain_target(i: usize) -> Vec3 {
    let angle =
        i as f32 / SULFA_CHAIN_BEADS as f32 * std::f32::consts::TAU + std::f32::consts::FRAC_PI_2;
    Vec3::new(
        SULFA_CHAIN_RX * angle.cos(),
        -0.2,
        SULFA_CHAIN_CENTER_Z + SULFA_CHAIN_RZ * angle.sin(),
    )
}

/// 画出「锁住」的红色大锁：锁体、锁梁（从打开到「咔哒」合上）、钥匙孔。
fn emit_sulfa_lock(scene: &mut Scene3D, alpha: f32, elapsed: f32) {
    let a = alpha.clamp(0.0, 1.0);
    let y_body = -0.30;
    let y_front = -0.52;
    let line_color = Rgba::with_alpha(
        COLOR_LOCK_BRIGHT.r,
        COLOR_LOCK_BRIGHT.g,
        COLOR_LOCK_BRIGHT.b,
        (235.0 * a) as u8,
    );
    // 锁体（半透明红色矩形，能隐约看到后面的 DNA 和细胞质）。
    scene.polygons.push(sci_core::Polygon {
        corners: vec![
            Vec3::new(-SULFA_LOCK_HALF_W, y_body, SULFA_LOCK_BOTTOM),
            Vec3::new(SULFA_LOCK_HALF_W, y_body, SULFA_LOCK_BOTTOM),
            Vec3::new(SULFA_LOCK_HALF_W, y_body, SULFA_LOCK_TOP),
            Vec3::new(-SULFA_LOCK_HALF_W, y_body, SULFA_LOCK_TOP),
        ],
        color: Rgba::with_alpha(COLOR_DYE.r, COLOR_DYE.g, COLOR_DYE.b, (105.0 * a) as u8),
    });
    // 锁体粗描边。
    let corners = [
        Vec3::new(-SULFA_LOCK_HALF_W, y_front, SULFA_LOCK_BOTTOM),
        Vec3::new(SULFA_LOCK_HALF_W, y_front, SULFA_LOCK_BOTTOM),
        Vec3::new(SULFA_LOCK_HALF_W, y_front, SULFA_LOCK_TOP),
        Vec3::new(-SULFA_LOCK_HALF_W, y_front, SULFA_LOCK_TOP),
    ];
    for i in 0..4 {
        scene.lines.push(Line {
            from: corners[i],
            to: corners[(i + 1) % 4],
            color: line_color,
            width: 0.28,
            dashed: false,
        });
    }
    // 锁梁：进入快结束时从「打开」转到「咔哒」合上。
    let close = ease(((elapsed - (SULFA_ENTER_S - 0.45)) / 0.45).clamp(0.0, 1.0));
    let open_angle = 2.15_f32;
    let end_angle = open_angle * (1.0 - close);
    let shackle_center = Vec3::new(0.0, y_front, SULFA_LOCK_TOP);
    let segments = 14usize;
    let mut previous = None;
    for i in 0..=segments {
        let angle =
            std::f32::consts::PI + (end_angle - std::f32::consts::PI) * i as f32 / segments as f32;
        let point = Vec3::new(
            shackle_center.x + SULFA_LOCK_SHACKLE_R * angle.cos(),
            y_front,
            shackle_center.z + SULFA_LOCK_SHACKLE_R * angle.sin(),
        );
        if let Some(prev) = previous {
            scene.lines.push(Line {
                from: prev,
                to: point,
                color: line_color,
                width: 0.26,
                dashed: false,
            });
        }
        previous = Some(point);
    }
    // 钥匙孔（黄色圆点 + 下方一道槽）。
    let key_color = Rgba::with_alpha(
        COLOR_LOCK_KEY.r,
        COLOR_LOCK_KEY.g,
        COLOR_LOCK_KEY.b,
        (240.0 * a) as u8,
    );
    scene.spheres.push(Sphere {
        center: Vec3::new(0.0, y_front - 0.03, -0.70),
        radius: 0.20,
        color: key_color,
    });
    scene.lines.push(Line {
        from: Vec3::new(0.0, y_front - 0.03, -0.78),
        to: Vec3::new(0.0, y_front - 0.03, -1.15),
        color: key_color,
        width: 0.20,
        dashed: false,
    });
}

/// Line-art bacteriophage standing on `base` (tail down, head above).
fn emit_phage(scene: &mut Scene3D, base: Vec3, scale: f32, color: Rgba, alpha: f32) {
    let alpha = if alpha.is_finite() {
        alpha.clamp(0.0, 1.0)
    } else {
        1.0
    };
    let color = Rgba::with_alpha(color.r, color.g, color.b, (alpha * 240.0) as u8);
    let head_center = base + Vec3::new(0.0, 0.0, 2.05 * scale);
    let head_radius = 0.82 * scale;
    let segments = 6;
    let mut previous: Option<Vec3> = None;
    for i in 0..=segments {
        let angle = i as f32 / segments as f32 * std::f32::consts::TAU;
        let point =
            head_center + Vec3::new(angle.cos() * head_radius, 0.0, angle.sin() * head_radius);
        if let Some(prev) = previous {
            scene.lines.push(Line {
                from: prev,
                to: point,
                color,
                width: 0.24,
                dashed: false,
            });
        }
        previous = Some(point);
    }
    let neck = head_center + Vec3::new(0.0, 0.0, -head_radius * 0.85);
    let plate = base + Vec3::new(0.0, 0.0, 0.45 * scale);
    scene.lines.push(Line {
        from: neck,
        to: plate,
        color,
        width: 0.24,
        dashed: false,
    });
    scene.lines.push(Line {
        from: plate + Vec3::new(-0.55 * scale, 0.0, 0.0),
        to: plate + Vec3::new(0.55 * scale, 0.0, 0.0),
        color,
        width: 0.24,
        dashed: false,
    });
    for sign in [-1.0_f32, 1.0] {
        scene.lines.push(Line {
            from: plate + Vec3::new(sign * 0.4 * scale, 0.0, 0.0),
            to: base + Vec3::new(sign * 0.95 * scale, 0.0, 0.0),
            color,
            width: 0.20,
            dashed: false,
        });
    }
    scene.spheres.push(Sphere {
        center: head_center,
        radius: 0.46 * scale,
        color: Rgba::with_alpha(color.r, color.g, color.b, (alpha * 190.0) as u8),
    });
}

/// Bacterium structure + antibiotic mechanism simulation.
pub struct BacteriaSim {
    params: ParamSet,
    rng: SimRng,
    time: f64,
    sample_timer: f64,
    mode: Mode,
    action_time: f64,
    wall: f32,
    membrane: f32,
    swelling: f32,
    templates: Templates,
    history: VecDeque<[f64; 3]>,
}

impl Default for BacteriaSim {
    fn default() -> Self {
        Self::new()
    }
}

impl BacteriaSim {
    /// Creates the simulation in its intact initial state.
    pub fn new() -> Self {
        let mut sim = Self {
            params: ParamSet::new(Vec::new()).unwrap_or_default(),
            rng: SimRng::from_seed(0),
            time: 0.0,
            sample_timer: 0.0,
            mode: Mode::Intact,
            action_time: 0.0,
            wall: 1.0,
            membrane: 1.0,
            swelling: 0.0,
            templates: build_templates(),
            history: VecDeque::new(),
        };
        sim.reset(0);
        sim
    }

    fn elapsed(&self) -> f32 {
        (self.time - self.action_time).max(0.0) as f32
    }

    fn mechanism_label(&self) -> &'static str {
        match self.mode {
            Mode::Intact => "未加药（结构完整）",
            Mode::Penicillin => "青霉素 (penicillin)：抑制细胞壁 (cell wall) 合成",
            Mode::Polymyxin => "多黏菌素 (polymyxin)：破坏细胞膜 (cell membrane)",
            Mode::Phage => "噬菌体 (bacteriophage)：注入 DNA 后裂解 (lysis)",
            Mode::Sulfa => {
                "百浪多息 (Prontosil)（磺胺染料 sulfonamide dye）：像锁一样锁住叶酸合成酶 (folate enzyme)"
            }
        }
    }

    fn target_label(&self) -> &'static str {
        match self.mode {
            Mode::Intact => "—",
            Mode::Penicillin => "细胞壁 (cell wall)（肽聚糖交联 peptidoglycan cross-linking）",
            Mode::Polymyxin => "细胞膜 (cell membrane)（磷脂双分子层 phospholipid bilayer）",
            Mode::Phage => "遗传物质 (genetic material) DNA（复制机器）",
            Mode::Sulfa => {
                "叶酸 (folic acid) 合成酶（被百浪多息锁住，抑菌 bacteriostatic，不裂解）"
            }
        }
    }

    fn status_label(&self) -> &'static str {
        let elapsed = self.elapsed();
        match self.mode {
            Mode::Intact => "结构完整",
            Mode::Penicillin => {
                if self.wall <= 0.0 {
                    "细菌胀破（溶菌 lysis）"
                } else {
                    "细胞壁 (cell wall) 变薄，吸水膨胀"
                }
            }
            Mode::Polymyxin => {
                if self.membrane <= 0.0 {
                    "细胞膜 (cell membrane) 溶解（细菌死亡）"
                } else {
                    "细胞膜 (cell membrane) 出现孔洞，内容物漏出"
                }
            }
            Mode::Phage => {
                if elapsed < PHAGE_ATTACH_S {
                    "噬菌体 (bacteriophage) 吸附 (attachment) 到细胞壁 (cell wall)"
                } else if elapsed < PHAGE_INJECT_S {
                    "注入 (injection) 遗传物质 DNA"
                } else if elapsed < PHAGE_REPLICATE_S {
                    "利用细菌 (bacterium) 复制、组装新噬菌体 (bacteriophage)"
                } else {
                    "细菌 (bacterium) 裂解 (lysis)，释放新噬菌体 (bacteriophage)"
                }
            }
            Mode::Sulfa => {
                if elapsed < SULFA_ENTER_S {
                    "红色染料分子进入细菌 (bacterium)"
                } else {
                    "叶酸 (folic acid) 合成酶被锁住：停止繁殖（不胀破）"
                }
            }
        }
    }

    fn record_history(&mut self, dt: f64) {
        self.sample_timer += dt;
        while self.sample_timer >= HISTORY_SAMPLE_DT {
            self.sample_timer -= HISTORY_SAMPLE_DT;
            self.history.push_back([
                self.time,
                f64::from(self.wall) * 100.0,
                f64::from(self.membrane) * 100.0,
            ]);
            while self.history.len() > HISTORY_MAX_POINTS {
                self.history.pop_front();
            }
        }
    }

    fn burst_progress(&self) -> f32 {
        match self.mode {
            Mode::Penicillin => ((self.elapsed() - PENICILLIN_BURST_S) / 1.5).clamp(0.0, 1.0),
            Mode::Phage => ((self.elapsed() - PHAGE_REPLICATE_S) / 1.5).clamp(0.0, 1.0),
            _ => 0.0,
        }
    }

    fn emit_bacterium(&self, scene: &mut Scene3D) {
        let swell_scale = 1.0 + 0.38 * self.swelling;
        let burst = self.burst_progress();
        let burst_ease = ease(burst);
        let lysis_mode = matches!(self.mode, Mode::Penicillin | Mode::Phage) && burst > 0.0;
        // Cell wall (outer teal shell of small beads): weakens and disappears
        // with penicillin; fragments fly outward on lysis.
        let wall_count = self.templates.wall_points.len();
        for (index, pos) in self.templates.wall_points.iter().enumerate() {
            let keep = ((index * 131) % wall_count.max(1)) as f32 / wall_count.max(1) as f32;
            let visible = if self.mode == Mode::Penicillin {
                if lysis_mode {
                    // The wall was already eaten away before the cell burst:
                    // do not draw a fresh grey-blue layer of wall beads.
                    self.wall > 0.02
                } else {
                    keep <= self.wall.max(0.02)
                }
            } else {
                true
            };
            if !visible {
                continue;
            }
            let dir = pos.normalized_or(Vec3::new(1.0, 0.0, 0.0));
            let base = *pos * (1.0 + 0.06 * self.swelling);
            let center = if lysis_mode {
                base + dir * (burst_ease * 6.5) + Vec3::new(0.0, 0.0, -burst_ease * 1.2)
            } else {
                base
            };
            let color = if self.mode == Mode::Penicillin {
                lerp_color(COLOR_WALL, COLOR_WALL_WEAK, 1.0 - self.wall)
            } else {
                COLOR_WALL
            };
            let alpha = if lysis_mode {
                (225.0 * (1.0 - 0.65 * burst_ease)).max(45.0) as u8
            } else {
                (235.0 * (0.5 + 0.5 * self.wall)).clamp(70.0, 235.0) as u8
            };
            scene.spheres.push(Sphere {
                center,
                radius: WALL_BEAD_RADIUS,
                color: Rgba::with_alpha(color.r, color.g, color.b, alpha),
            });
        }
        // Cell membrane (inner coral shell of small beads): dissolves with
        // polymyxin, stretches under penicillin swelling, scatters on lysis.
        let membrane_visible = self.mode != Mode::Polymyxin || self.membrane > 0.0;
        if membrane_visible {
            let membrane_count = self.templates.membrane_points.len();
            for (index, pos) in self.templates.membrane_points.iter().enumerate() {
                let keep =
                    ((index * 173) % membrane_count.max(1)) as f32 / membrane_count.max(1) as f32;
                if self.mode == Mode::Polymyxin && keep > self.membrane {
                    continue;
                }
                let dir = pos.normalized_or(Vec3::new(1.0, 0.0, 0.0));
                let base = *pos * swell_scale;
                let center = if lysis_mode {
                    base + dir * (burst_ease * 7.0) + Vec3::new(0.0, 0.0, -burst_ease * 1.0)
                } else {
                    base
                };
                let alpha = if lysis_mode {
                    (230.0 * (1.0 - 0.6 * burst_ease)).max(45.0) as u8
                } else {
                    230
                };
                scene.spheres.push(Sphere {
                    center,
                    radius: MEMBRANE_BEAD_RADIUS,
                    color: Rgba::with_alpha(
                        COLOR_MEMBRANE.r,
                        COLOR_MEMBRANE.g,
                        COLOR_MEMBRANE.b,
                        alpha,
                    ),
                });
            }
        }
        // Cytoplasm dots: leak out through membrane pores under polymyxin, and
        // stay inside otherwise (suspended in the cell).
        let leak = if self.mode == Mode::Polymyxin {
            1.0 - self.membrane
        } else {
            0.0
        };
        let content_scale = if lysis_mode { 1.0 } else { swell_scale };
        for (index, pos) in self.templates.cytoplasm_points.iter().enumerate() {
            let dir = pos.normalized_or(Vec3::new(0.0, 0.0, 1.0));
            let base = *pos * content_scale;
            let center = if lysis_mode {
                base + dir * (burst_ease * (5.0 + 3.0 * (index % 3) as f32) / 3.0)
            } else if leak > 0.0 && index % 3 == 0 {
                *pos + dir * (leak * (3.0 + (index % 4) as f32))
            } else {
                base
            };
            let alpha = if lysis_mode {
                (150.0 * (1.0 - 0.5 * burst_ease)).max(35.0) as u8
            } else {
                165
            };
            scene.spheres.push(Sphere {
                center,
                radius: 0.20,
                color: Rgba::with_alpha(
                    COLOR_CYTOPLASM.r,
                    COLOR_CYTOPLASM.g,
                    COLOR_CYTOPLASM.b,
                    alpha,
                ),
            });
        }
        // Ribosomes.
        for pos in &self.templates.ribosome_points {
            let dir = pos.normalized_or(Vec3::new(0.0, 0.0, 1.0));
            let base = *pos * content_scale;
            let center = if lysis_mode {
                base + dir * (burst_ease * 5.5)
            } else {
                base
            };
            scene.spheres.push(Sphere {
                center,
                radius: 0.34,
                color: COLOR_RIBOSOME,
            });
        }
        // Nucleoid DNA: double-stranded helix (two strands + base-pair rungs).
        let dna_len = self.templates.dna_points.len();
        let scale = if self.mode == Mode::Phage && self.elapsed() >= PHAGE_REPLICATE_S {
            0.2
        } else {
            content_scale
        };
        let lift = if lysis_mode {
            Vec3::new(0.0, 0.0, 1.5 * burst_ease)
        } else {
            Vec3::ZERO
        };
        // Two backbones: slate bead-and-stick chains (same style as DNA basepair).
        for strand in [&self.templates.dna_points, &self.templates.dna_partner] {
            for i in 0..dna_len {
                let a = strand[i] * scale + lift;
                let b = strand[(i + 1) % dna_len] * scale + lift;
                scene.lines.push(Line {
                    from: a,
                    to: b,
                    color: COLOR_BACKBONE,
                    width: 0.14,
                    dashed: false,
                });
                scene.spheres.push(Sphere {
                    center: a,
                    radius: DNA_BACKBONE_RADIUS,
                    color: COLOR_BACKBONE,
                });
            }
        }
        // Coloured base spheres with A/T/C/G letters and dashed hydrogen bonds.
        for pair in &self.templates.dna_pairs {
            let a = pair.base_a * scale + lift;
            let b = pair.base_b * scale + lift;
            let dir = (b - a).normalized_or(Vec3::new(0.0, 0.0, 1.0));
            let perp = Vec3::new(-dir.z, 0.0, dir.x);
            let inner_a = a + dir * (DNA_BASE_RADIUS * 0.85);
            let inner_b = b - dir * (DNA_BASE_RADIUS * 0.85);
            for j in 0..pair.bonds {
                let offset = perp * ((j as f32 - (pair.bonds as f32 - 1.0) * 0.5) * 0.055);
                scene.lines.push(Line {
                    from: inner_a + offset,
                    to: inner_b + offset,
                    color: COLOR_DNA_HBOND,
                    width: 0.035,
                    dashed: true,
                });
            }
            for (base, letter) in [(a, pair.letter_a), (b, pair.letter_b)] {
                scene.spheres.push(Sphere {
                    center: base,
                    radius: DNA_BASE_RADIUS,
                    color: base_color(letter),
                });
                scene.labels.push(Label {
                    at: base,
                    text: letter,
                    color: COLOR_DNA_LETTER,
                    size: DNA_LETTER_SIZE,
                });
            }
        }
        // Flagellum.
        for pair in self.templates.flagellum.windows(2) {
            scene.lines.push(Line {
                from: pair[0],
                to: pair[1],
                color: COLOR_FLAGELLUM,
                width: 0.28,
                dashed: false,
            });
        }
        // Pili.
        for &(base, tip) in &self.templates.pili {
            scene.lines.push(Line {
                from: base,
                to: tip,
                color: Rgba::with_alpha(45, 212, 191, 150),
                width: 0.16,
                dashed: false,
            });
        }
    }

    fn emit_molecules(&self, scene: &mut Scene3D) {
        let elapsed = self.elapsed();
        match self.mode {
            Mode::Penicillin => {
                // Penicillin molecules cluster around the weakening wall.
                let t = (elapsed / PENICILLIN_BURST_S).clamp(0.0, 1.0);
                let wall = &self.templates.wall_points;
                let factor = 1.42 - 0.36 * ease(t);
                for i in 0..14 {
                    let base = wall[(i * wall.len() / 14) % wall.len()];
                    scene.spheres.push(Sphere {
                        center: base * factor,
                        radius: 0.20,
                        color: COLOR_ANTIBIOTIC,
                    });
                }
            }
            Mode::Polymyxin => {
                let t = (elapsed / POLYMYXIN_LYSIS_S).clamp(0.0, 1.0);
                let membrane = &self.templates.membrane_points;
                let factor = 1.10 + 0.18 * (1.0 - ease(t));
                for i in 0..16 {
                    let base = membrane[(i * membrane.len() / 16) % membrane.len()];
                    scene.spheres.push(Sphere {
                        center: base * factor,
                        radius: 0.21,
                        color: COLOR_ANTIBIOTIC,
                    });
                }
            }
            Mode::Sulfa => {
                let raw = (elapsed / SULFA_ENTER_S).clamp(0.0, 1.0);
                let t = ease(raw);
                let membrane = &self.templates.membrane_points;
                let n = SULFA_CHAIN_BEADS;
                // 红色染料分子从细胞膜外飞进来，最后手拉手排成一圈链条，把大锁围住。
                for i in 0..n {
                    let base = membrane[(i * membrane.len() / n) % membrane.len()];
                    let start = base * 1.9;
                    let target = sulfa_chain_target(i);
                    let pos = lerp_vec3(start, target, t);
                    scene.spheres.push(Sphere {
                        center: pos,
                        radius: 0.22,
                        color: COLOR_DYE,
                    });
                }
                // 链条连线：分子到齐时逐渐显现，像锁链一样连起来。
                let chain_alpha = ((raw - 0.35) / 0.65).clamp(0.0, 1.0);
                if chain_alpha > 0.0 {
                    let chain_color = Rgba::with_alpha(
                        COLOR_DYE.r,
                        COLOR_DYE.g,
                        COLOR_DYE.b,
                        (210.0 * chain_alpha) as u8,
                    );
                    for i in 0..n {
                        let a = sulfa_chain_target(i);
                        let b = sulfa_chain_target((i + 1) % n);
                        scene.lines.push(Line {
                            from: a,
                            to: b,
                            color: chain_color,
                            width: 0.16,
                            dashed: false,
                        });
                    }
                }
                // 中央的大锁：跟着分子进入逐渐显现，进入完成时「咔哒」锁上。
                emit_sulfa_lock(scene, 0.35 + 0.65 * t, elapsed);
            }
            _ => {}
        }
        if self.mode == Mode::Phage {
            self.emit_phages(scene, elapsed);
        }
    }

    fn emit_phages(&self, scene: &mut Scene3D, elapsed: f32) {
        let anchor = self.templates.phage_anchor;
        let start = Vec3::new(13.5, 0.0, 12.0);
        let approach = ease((elapsed / PHAGE_ATTACH_S).clamp(0.0, 1.0));
        let base = if elapsed >= PHAGE_REPLICATE_S {
            anchor
        } else {
            lerp_vec3(start, anchor, approach)
        };
        emit_phage(scene, base, 1.0, COLOR_PHAGE, 1.0);
        if (PHAGE_INJECT_S..PHAGE_REPLICATE_S).contains(&elapsed) {
            // Injected viral DNA: a short double-stranded ladder entering the
            // cytoplasm (two pink strands + base-pair rungs).
            let entry = anchor + Vec3::new(0.0, 0.0, 1.4);
            let inside = Vec3::new(2.0, 0.0, 1.6);
            let dir = (inside - entry).normalized_or(Vec3::new(1.0, 0.0, 0.0));
            let perp = Vec3::new(-dir.z, 0.0, dir.x) * 0.16;
            for side in [-1.0_f32, 1.0] {
                scene.lines.push(Line {
                    from: entry + perp * side,
                    to: inside + perp * side,
                    color: COLOR_PHAGE_DNA,
                    width: 0.18,
                    dashed: false,
                });
            }
            for k in 1..4 {
                let t = k as f32 / 4.0;
                let center = lerp_vec3(entry, inside, t);
                scene.lines.push(Line {
                    from: center - perp,
                    to: center + perp,
                    color: COLOR_PHAGE_DNA,
                    width: 0.10,
                    dashed: false,
                });
            }
            scene.spheres.push(Sphere {
                center: inside,
                radius: 0.16,
                color: COLOR_PHAGE_DNA,
            });
        }
        if (PHAGE_INJECT_S..PHAGE_REPLICATE_S).contains(&elapsed) {
            // Replicating/assembling phages inside the cell.
            for i in 0..4 {
                let angle = i as f32 * 1.57 + 0.4;
                let inside =
                    Vec3::new(2.8 * angle.cos(), 0.9 * angle.sin(), 0.8 * (i as f32 - 1.5));
                emit_phage(
                    scene,
                    inside - Vec3::new(0.0, 0.0, 0.9),
                    0.42,
                    COLOR_PHAGE,
                    0.75,
                );
            }
        }
        if elapsed >= PHAGE_REPLICATE_S {
            let progress = ease(((elapsed - PHAGE_REPLICATE_S) / 1.5).clamp(0.0, 1.0));
            const RELEASE_ANGLES: [f32; 5] = [0.25, 1.05, 1.9, 3.3, 4.7];
            for angle in RELEASE_ANGLES {
                let outward = Vec3::new(angle.cos(), 0.0, angle.sin());
                let pos = outward * (3.0 + 8.0 * progress) + Vec3::new(0.0, 0.0, 1.6);
                emit_phage(scene, pos, 0.9, COLOR_PHAGE, 1.0);
            }
        }
    }
}

fn lerp_color(a: Rgba, b: Rgba, t: f32) -> Rgba {
    let t = if t.is_finite() {
        t.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let mix = |x: u8, y: u8| -> u8 {
        (f32::from(x) + (f32::from(y) - f32::from(x)) * t)
            .round()
            .clamp(0.0, 255.0) as u8
    };
    Rgba {
        r: mix(a.r, b.r),
        g: mix(a.g, b.g),
        b: mix(a.b, b.b),
        a: mix(a.a, b.a),
    }
}

impl Simulation for BacteriaSim {
    fn metadata(&self) -> SimMetadata {
        METADATA
    }

    fn initial_view(&self) -> Option<CameraPreset> {
        Some(CameraPreset {
            yaw: 0.25,
            pitch: 0.18,
            distance: 33.0,
            target: Vec3::new(-4.0, 0.0, 0.0),
        })
    }

    fn param_set(&self) -> &ParamSet {
        &self.params
    }

    fn param_set_mut(&mut self) -> &mut ParamSet {
        &mut self.params
    }

    fn actions(&self) -> &[ActionSpec] {
        &ACTIONS
    }

    fn trigger_action(&mut self, id: &str) -> Result<(), SimError> {
        let mode = match id {
            ACTION_PENICILLIN => Mode::Penicillin,
            ACTION_POLYMYXIN => Mode::Polymyxin,
            ACTION_PHAGE => Mode::Phage,
            ACTION_SULFA => Mode::Sulfa,
            other => return Err(SimError::UnknownAction(other.to_owned())),
        };
        self.mode = mode;
        self.action_time = self.time;
        self.wall = 1.0;
        self.membrane = 1.0;
        self.swelling = 0.0;
        Ok(())
    }

    fn reset(&mut self, seed: u64) {
        self.rng = SimRng::from_seed(seed);
        self.time = 0.0;
        self.sample_timer = 0.0;
        self.mode = Mode::Intact;
        self.action_time = 0.0;
        self.wall = 1.0;
        self.membrane = 1.0;
        self.swelling = 0.0;
        self.history.clear();
        self.history.push_back([0.0, 100.0, 100.0]);
    }

    fn step(&mut self, dt: f64) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        let dt = dt.min(0.05);
        self.time += dt;
        if !self.time.is_finite() {
            self.time = 0.0;
        }
        let elapsed = self.elapsed();
        match self.mode {
            Mode::Intact => {
                self.wall = 1.0;
                self.membrane = 1.0;
                self.swelling = 0.0;
            }
            Mode::Penicillin => {
                let t = (elapsed / PENICILLIN_BURST_S).clamp(0.0, 1.0);
                if t >= 1.0 {
                    self.wall = 0.0;
                    self.membrane = 0.0;
                    self.swelling = 1.0;
                } else {
                    self.wall = 1.0 - t;
                    self.membrane = 1.0;
                    self.swelling = (t * t).clamp(0.0, 0.92);
                }
            }
            Mode::Polymyxin => {
                let t = (elapsed / POLYMYXIN_LYSIS_S).clamp(0.0, 1.0);
                self.wall = 1.0;
                self.membrane = 1.0 - t;
                self.swelling = 0.0;
            }
            Mode::Phage => {
                let lysed = elapsed >= PHAGE_REPLICATE_S;
                self.wall = if lysed { 0.0 } else { 1.0 };
                self.membrane = if lysed { 0.0 } else { 1.0 };
                self.swelling = 0.0;
            }
            Mode::Sulfa => {
                self.wall = 1.0;
                self.membrane = 1.0;
                self.swelling = 0.0;
            }
        }
        self.record_history(dt);
    }

    fn output(&self) -> SimOutput {
        let mut scene = Scene3D::default();
        self.emit_bacterium(&mut scene);
        self.emit_molecules(&mut scene);
        scene.labels.push(Label {
            at: Vec3::new(0.0, 0.0, 6.5),
            text: "细胞壁 (cell wall)（肽聚糖 peptidoglycan）",
            color: COLOR_LABEL,
            size: 11.0,
        });
        scene.labels.push(Label {
            at: Vec3::new(8.6, 0.0, 6.1),
            text: "细胞膜 (cell membrane)（磷脂双层 phospholipid bilayer）",
            color: COLOR_MEMBRANE,
            size: 11.0,
        });
        scene.labels.push(Label {
            at: Vec3::new(-5.8, 0.0, 2.5),
            text: "细胞质 (cytoplasm)",
            color: COLOR_CYTOPLASM,
            size: 10.0,
        });
        scene.labels.push(Label {
            at: Vec3::new(0.0, 0.0, -3.35),
            text: "核区 DNA (nucleoid)",
            color: COLOR_DNA,
            size: 10.5,
        });
        scene.labels.push(Label {
            at: Vec3::new(6.9, 0.0, -6.4),
            text: "核糖体 (ribosome)",
            color: COLOR_RIBOSOME,
            size: 10.0,
        });
        scene.labels.push(Label {
            at: Vec3::new(-14.0, 0.0, 2.2),
            text: "鞭毛 (flagellum)",
            color: COLOR_FLAGELLUM,
            size: 10.0,
        });
        if self.mode == Mode::Sulfa && self.elapsed() >= SULFA_ENTER_S {
            scene.labels.push(Label {
                at: Vec3::new(0.6, -0.5, 2.55),
                text: "锁住了！(locked)",
                color: COLOR_LOCK_BRIGHT,
                size: 12.0,
            });
        }

        let chart = Chart {
            title: "细胞壁 / 细胞膜完整度 (cell wall / cell membrane integrity)".to_owned(),
            x_label: "时间 (s)".to_owned(),
            y_label: "完整度 (%)".to_owned(),
            series: vec![
                Series {
                    name: "细胞壁 (cell wall)".to_owned(),
                    color: COLOR_CHART_WALL,
                    points: self.history.iter().map(|s| [s[0], s[1]]).collect(),
                    dashed: false,
                },
                Series {
                    name: "细胞膜 (cell membrane)".to_owned(),
                    color: COLOR_CHART_MEMBRANE,
                    points: self.history.iter().map(|s| [s[0], s[2]]).collect(),
                    dashed: false,
                },
            ],
            reference_lines: Vec::new(),
            y_range: Some((0.0, 110.0)),
        };
        let readouts = vec![
            Readout {
                label: "作用机制 (mechanism of action)".to_owned(),
                value: self.mechanism_label().to_owned(),
            },
            Readout {
                label: "状态 (status)".to_owned(),
                value: self.status_label().to_owned(),
            },
            Readout {
                label: "细胞壁完整度 (cell wall integrity)".to_owned(),
                value: format!("{:.0}%", self.wall * 100.0),
            },
            Readout {
                label: "细胞膜完整度 (cell membrane integrity)".to_owned(),
                value: format!("{:.0}%", self.membrane * 100.0),
            },
            Readout {
                label: "作用靶点 (drug target)".to_owned(),
                value: self.target_label().to_owned(),
            },
        ];
        SimOutput {
            scene,
            inset: None,
            chart: Some(chart),
            histogram: None,
            panels: Vec::new(),
            readouts,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_sim(seed: u64) -> BacteriaSim {
        let mut sim = BacteriaSim::new();
        sim.reset(seed);
        sim
    }

    fn run(sim: &mut BacteriaSim, seconds: f64) {
        let steps = (seconds / 0.05).ceil() as usize;
        for _ in 0..steps {
            sim.step(0.05);
        }
    }

    fn readout<'a>(output: &'a SimOutput, label: &str) -> &'a str {
        output
            .readouts
            .iter()
            .find(|r| r.label == label)
            .map(|r| r.value.as_str())
            .unwrap_or("<missing>")
    }

    #[test]
    fn initial_state_shows_intact_bacterium_structure() {
        let sim = make_sim(42);
        assert_eq!(sim.metadata().subject, Subject::Biology);
        assert_eq!(sim.metadata().id, "bacteria");
        assert_eq!(sim.metadata().branch, "微生物与药物 (Microbes & Medicine)");
        assert_eq!(sim.actions().len(), 4);
        let output = sim.output();
        assert_eq!(output.readouts.len(), 5);
        assert_eq!(
            readout(&output, "作用机制 (mechanism of action)"),
            "未加药（结构完整）"
        );
        assert_eq!(readout(&output, "状态 (status)"), "结构完整");
        assert_eq!(
            readout(&output, "细胞壁完整度 (cell wall integrity)"),
            "100%"
        );
        assert_eq!(
            readout(&output, "细胞膜完整度 (cell membrane integrity)"),
            "100%"
        );
        assert_eq!(readout(&output, "作用靶点 (drug target)"), "—");
        assert_eq!(
            output.scene.labels.len(),
            6 + 2 * sim.templates.dna_pairs.len(),
            "6 structure labels + one letter per DNA base"
        );
        let chart = output.chart.as_ref().expect("chart");
        assert_eq!(chart.series.len(), 2);
        assert_eq!(chart.y_range, Some((0.0, 110.0)));
        // Two tight capsule bead rings (wall outside, membrane inside) with an
        // open cut-away interior showing DNA, ribosomes and cytoplasm.
        assert!(sim.templates.wall_points.len() > 100);
        assert!(sim.templates.membrane_points.len() > 90);
        assert!(
            output.scene.spheres.len()
                > sim.templates.wall_points.len() + sim.templates.membrane_points.len()
        );
        for point in &sim.templates.wall_points {
            assert!(
                capsule_boundary_value(*point, WALL_HALF_LEN, WALL_RADIUS).abs() < 0.02,
                "wall point off ring: {point:?}"
            );
            assert!(
                point.y.abs() < 1e-6,
                "wall ring should lie in the x–z cut plane"
            );
        }
        for point in &sim.templates.membrane_points {
            assert!(
                capsule_boundary_value(*point, MEMBRANE_HALF_LEN, MEMBRANE_RADIUS).abs() < 0.02,
                "membrane point off ring: {point:?}"
            );
            assert!(point.y.abs() < 1e-6);
        }
        // Membrane ring lies strictly inside the wall ring (two boundary lines).
        const { assert!(MEMBRANE_RADIUS < WALL_RADIUS - 0.5) };
        const { assert!(MEMBRANE_HALF_LEN + MEMBRANE_RADIUS < WALL_HALF_LEN + WALL_RADIUS - 0.5) };
    }

    #[test]
    fn penicillin_weakens_wall_swells_and_bursts() {
        let mut sim = make_sim(7);
        sim.trigger_action(ACTION_PENICILLIN).expect("penicillin");
        run(&mut sim, 1.3);
        let midway = sim.output();
        let wall: f32 = readout(&midway, "细胞壁完整度 (cell wall integrity)")
            .trim_end_matches('%')
            .parse()
            .unwrap_or(100.0);
        assert!(wall < 70.0 && wall > 20.0, "wall midway {wall}");
        assert_eq!(
            readout(&midway, "细胞膜完整度 (cell membrane integrity)"),
            "100%"
        );
        assert_eq!(
            readout(&midway, "状态 (status)"),
            "细胞壁 (cell wall) 变薄，吸水膨胀"
        );
        assert!(sim.swelling > 0.0);
        run(&mut sim, 2.0);
        let burst = sim.output();
        assert_eq!(readout(&burst, "状态 (status)"), "细菌胀破（溶菌 lysis）");
        assert_eq!(readout(&burst, "细胞壁完整度 (cell wall integrity)"), "0%");
        assert_eq!(
            readout(&burst, "细胞膜完整度 (cell membrane integrity)"),
            "0%"
        );
        assert!(readout(&burst, "作用靶点 (drug target)").contains("肽聚糖"));
    }

    #[test]
    fn polymyxin_dissolves_membrane_but_keeps_wall() {
        let mut sim = make_sim(8);
        sim.trigger_action(ACTION_POLYMYXIN).expect("polymyxin");
        run(&mut sim, 1.0);
        let mid = sim.output();
        assert_eq!(readout(&mid, "细胞壁完整度 (cell wall integrity)"), "100%");
        assert!(
            readout(&mid, "细胞膜完整度 (cell membrane integrity)") != "100%"
                && readout(&mid, "细胞膜完整度 (cell membrane integrity)") != "0%"
        );
        assert_eq!(
            readout(&mid, "状态 (status)"),
            "细胞膜 (cell membrane) 出现孔洞，内容物漏出"
        );
        run(&mut sim, 1.5);
        let end = sim.output();
        assert_eq!(
            readout(&end, "状态 (status)"),
            "细胞膜 (cell membrane) 溶解（细菌死亡）"
        );
        assert_eq!(readout(&end, "细胞壁完整度 (cell wall integrity)"), "100%");
        assert_eq!(
            readout(&end, "细胞膜完整度 (cell membrane integrity)"),
            "0%"
        );
        assert!(readout(&end, "作用靶点 (drug target)").contains("磷脂"));
    }

    #[test]
    fn phage_attaches_injects_replicates_and_lyses() {
        let mut sim = make_sim(9);
        sim.trigger_action(ACTION_PHAGE).expect("phage");
        run(&mut sim, 0.4);
        assert_eq!(
            readout(&sim.output(), "状态 (status)"),
            "噬菌体 (bacteriophage) 吸附 (attachment) 到细胞壁 (cell wall)"
        );
        run(&mut sim, 0.7);
        assert_eq!(
            readout(&sim.output(), "状态 (status)"),
            "注入 (injection) 遗传物质 DNA"
        );
        run(&mut sim, 0.8);
        assert_eq!(
            readout(&sim.output(), "状态 (status)"),
            "利用细菌 (bacterium) 复制、组装新噬菌体 (bacteriophage)"
        );
        run(&mut sim, 1.5);
        let lysed = sim.output();
        assert_eq!(
            readout(&lysed, "状态 (status)"),
            "细菌 (bacterium) 裂解 (lysis)，释放新噬菌体 (bacteriophage)"
        );
        assert_eq!(readout(&lysed, "细胞壁完整度 (cell wall integrity)"), "0%");
        assert_eq!(
            readout(&lysed, "细胞膜完整度 (cell membrane integrity)"),
            "0%"
        );
        // Phage line art draws hexagon heads and tail lines.
        let phage_lines = lysed
            .scene
            .lines
            .iter()
            .filter(|l| l.color.r == COLOR_PHAGE.r && l.color.g == COLOR_PHAGE.g)
            .count();
        assert!(phage_lines > 20, "phage line art: {phage_lines}");
    }

    #[test]
    fn prontosil_dye_is_bacteriostatic_and_does_not_burst() {
        let mut sim = make_sim(10);
        sim.trigger_action(ACTION_SULFA).expect("sulfa");
        run(&mut sim, 0.8);
        assert_eq!(
            readout(&sim.output(), "状态 (status)"),
            "红色染料分子进入细菌 (bacterium)"
        );
        run(&mut sim, 2.0);
        let end = sim.output();
        assert_eq!(
            readout(&end, "状态 (status)"),
            "叶酸 (folic acid) 合成酶被锁住：停止繁殖（不胀破）"
        );
        assert_eq!(readout(&end, "细胞壁完整度 (cell wall integrity)"), "100%");
        assert_eq!(
            readout(&end, "细胞膜完整度 (cell membrane integrity)"),
            "100%"
        );
        assert!(readout(&end, "作用靶点 (drug target)").contains("叶酸"));
        // Red dye spheres are visible inside/around the bacterium, linked into a chain.
        let dye = end
            .scene
            .spheres
            .iter()
            .filter(|s| s.color == COLOR_DYE)
            .count();
        assert_eq!(dye, SULFA_CHAIN_BEADS, "dye molecules: {dye}");
        // 锁链 + 大锁：连成链条的红色分子连线和锁体/锁梁/钥匙孔的线条都在。
        let chain_lines = end
            .scene
            .lines
            .iter()
            .filter(|l| l.color.r == COLOR_DYE.r && l.color.g == COLOR_DYE.g)
            .count();
        assert!(
            chain_lines >= SULFA_CHAIN_BEADS,
            "chain lines: {chain_lines}"
        );
        let lock_lines = end
            .scene
            .lines
            .iter()
            .filter(|l| l.color.r == COLOR_LOCK_BRIGHT.r && l.color.g == COLOR_LOCK_BRIGHT.g)
            .count();
        assert!(lock_lines >= 4 + 10, "lock lines: {lock_lines}");
        assert_eq!(end.scene.polygons.len(), 1, "padlock body fill");
        assert!(end.scene.labels.iter().any(|l| l.text.contains("锁住了")));
        // 进入过程中（未到 1.6 s）还没有「锁住了」标签，锁梁仍开着。
        let mut entering = make_sim(10);
        entering.trigger_action(ACTION_SULFA).expect("sulfa");
        run(&mut entering, 0.8);
        assert!(
            !entering
                .output()
                .scene
                .labels
                .iter()
                .any(|l| l.text.contains("锁住了"))
        );
    }

    #[test]
    fn reset_unknown_action_and_long_run_are_safe() {
        let mut sim = make_sim(11);
        assert!(sim.trigger_action("bleach").is_err());
        sim.trigger_action(ACTION_PENICILLIN).expect("penicillin");
        run(&mut sim, 5.0);
        assert_eq!(
            readout(&sim.output(), "状态 (status)"),
            "细菌胀破（溶菌 lysis）"
        );
        sim.reset(11);
        assert_eq!(readout(&sim.output(), "状态 (status)"), "结构完整");
        let fresh = make_sim(11);
        assert_eq!(sim.output(), fresh.output());
        for _ in 0..2000 {
            sim.step(0.05);
        }
        assert!(sim.time.is_finite());
        assert!(
            sim.output()
                .scene
                .spheres
                .iter()
                .all(|s| s.center.is_finite())
        );
    }

    #[test]
    fn nucleoid_dna_is_detailed_double_strand_with_colored_base_pairs() {
        let sim = make_sim(42);
        let out = sim.output();
        let n = sim.templates.dna_points.len();
        assert_eq!(sim.templates.dna_partner.len(), n);
        // Backbones: two slate bead-and-stick chains (a sphere + a link per step).
        assert_eq!(
            out.scene
                .spheres
                .iter()
                .filter(
                    |s| s.color == COLOR_BACKBONE && (s.radius - DNA_BACKBONE_RADIUS).abs() < 1e-5
                )
                .count(),
            2 * n,
            "two backbone bead chains"
        );
        assert_eq!(
            out.scene
                .lines
                .iter()
                .filter(|l| l.color == COLOR_BACKBONE && !l.dashed)
                .count(),
            2 * n,
            "two backbone strand links"
        );
        // Base pairs: 14 pairs of coloured base spheres (A/T/C/G) with letters.
        let expected_pairs = n.div_ceil(DNA_RUNG_STRIDE);
        assert_eq!(sim.templates.dna_pairs.len(), expected_pairs);
        let base_spheres: Vec<&Sphere> = out
            .scene
            .spheres
            .iter()
            .filter(|s| (s.radius - DNA_BASE_RADIUS).abs() < 1e-5)
            .collect();
        assert_eq!(base_spheres.len(), 2 * expected_pairs);
        for letter in ["A", "T", "C", "G"] {
            let expected = sim
                .templates
                .dna_pairs
                .iter()
                .flat_map(|p| [p.letter_a, p.letter_b])
                .filter(|l| *l == letter)
                .count();
            assert!(expected > 0, "letter {letter} present");
            let drawn = base_spheres
                .iter()
                .filter(|s| s.color == base_color(letter))
                .count();
            assert_eq!(drawn, expected, "base colour counts for {letter}");
        }
        // Letters: one label per base, at 4 px.
        let letters: Vec<&Label> = out
            .scene
            .labels
            .iter()
            .filter(|l| (l.size - DNA_LETTER_SIZE).abs() < 1e-4)
            .collect();
        assert_eq!(letters.len(), 2 * expected_pairs);
        assert!(
            letters
                .iter()
                .all(|l| ["A", "T", "C", "G"].contains(&l.text))
        );
        // Complementary bases pair (A–T, G–C) with dashed hydrogen bonds.
        for pair in &sim.templates.dna_pairs {
            assert_eq!(pair.letter_b, complement_letter(pair.letter_a));
            assert_eq!(pair.bonds, bond_count(pair.letter_a));
        }
        let expected_bonds: usize = sim.templates.dna_pairs.iter().map(|p| p.bonds).sum();
        assert_eq!(expected_bonds, 34, "14 pairs: 4 AT×2 + … pattern");
        let hbonds = out.scene.lines.iter().filter(|l| l.dashed).count();
        assert_eq!(hbonds, expected_bonds, "dashed hydrogen bonds");
        // DNA loop is scaled down relative to the cell (smaller than before).
        let max_dna_x = sim
            .templates
            .dna_points
            .iter()
            .chain(&sim.templates.dna_partner)
            .map(|p| p.x.abs())
            .fold(0.0_f32, f32::max);
        assert!(
            max_dna_x < 4.0,
            "nucleoid fits inside the cell: {max_dna_x}"
        );
    }

    #[test]
    fn bacteriophage_is_orange_and_injects_a_double_stranded_dna() {
        let mut sim = make_sim(9);
        sim.trigger_action(ACTION_PHAGE).expect("phage");
        run(&mut sim, 2.0); // inside the injection/replication phase (1.6..3.0 s)
        let out = sim.output();
        let orange = out
            .scene
            .lines
            .iter()
            .filter(|l| {
                l.color.r == COLOR_PHAGE.r
                    && l.color.g == COLOR_PHAGE.g
                    && l.color.b == COLOR_PHAGE.b
            })
            .count();
        assert!(orange > 20, "orange phage line art: {orange}");
        // Orange: high red, mid green, low blue (checked at runtime on the scene).
        let orange_color = out
            .scene
            .lines
            .iter()
            .map(|l| l.color)
            .find(|c| c.r == COLOR_PHAGE.r && c.g == COLOR_PHAGE.g && c.b == COLOR_PHAGE.b)
            .expect("orange phage lines");
        assert!(
            orange_color.r > 220
                && orange_color.g > 80
                && orange_color.g < 160
                && orange_color.b < 80,
            "phage colour must be orange: {orange_color:?}"
        );
        // Injected viral DNA is drawn as two parallel strands plus rungs.
        let pink = out
            .scene
            .lines
            .iter()
            .filter(|l| {
                l.color.r == COLOR_PHAGE_DNA.r
                    && l.color.g == COLOR_PHAGE_DNA.g
                    && l.color.b == COLOR_PHAGE_DNA.b
            })
            .count();
        assert!(pink >= 5, "double-stranded injected DNA lines: {pink}");
    }

    #[test]
    fn penicillin_lysis_has_no_extra_grey_blue_wall_layer() {
        let mut sim = make_sim(7);
        sim.trigger_action(ACTION_PENICILLIN).expect("penicillin");
        run(&mut sim, 3.2); // wall eaten (2.6 s) + burst underway
        let out = sim.output();
        assert_eq!(sim.wall, 0.0);
        assert!(sim.burst_progress() > 0.0);
        let grey_blue_wall = out.scene.spheres.iter().filter(|s| {
            s.color.r == COLOR_WALL_WEAK.r
                && s.color.g == COLOR_WALL_WEAK.g
                && s.color.b == COLOR_WALL_WEAK.b
        });
        assert_eq!(
            grey_blue_wall.count(),
            0,
            "no pale grey-blue wall beads should appear after the wall was eaten"
        );
        let wall_beads = out
            .scene
            .spheres
            .iter()
            .filter(|s| {
                s.color.r == COLOR_WALL.r && s.color.g == COLOR_WALL.g && s.color.b == COLOR_WALL.b
            })
            .count();
        assert_eq!(wall_beads, 0, "no teal wall beads during penicillin lysis");
    }
}
