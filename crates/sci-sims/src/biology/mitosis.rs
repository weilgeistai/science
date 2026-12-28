//! Mitosis: one cell divides synchronously through eight rounds to 256 cells.
//!
//! Every round shows the classic stages on every cell at once: interphase
//! (DNA replication), prophase (chromosomes condense, spindle appears),
//! metaphase (chromosomes line up on the equatorial plate), anaphase (sister
//! chromatids are pulled to the poles), and telophase/cytokinesis (the cell
//! pinches into two daughters). Cells are laid out on a centred grid that
//! alternates splitting along x (columns) and z (rows), so 1 -> 2 -> 4 -> …
//! -> 256 fills a fixed field; cell radius shrinks as the colony grows.

use std::collections::VecDeque;

use sci_core::{
    CameraPreset, Chart, InsetScene, Label, Line, ParamSet, Readout, ReferenceLine, Rgba, Scene3D,
    Series, SimMetadata, SimOutput, SimRng, Simulation, Sphere, Subject, Vec3,
};

use super::basepair::{
    BACKBONE_RADIUS, BASE_INNER_Z, BASE_RADIUS, COLOR_BACKBONE, HELIX_BASE_RADIUS, HELIX_RADIUS,
    OLD_SLIDE, TWIST, base_color, bond_count, complement_letter, draw_hydrogen_bonds, push_base,
};

pub(crate) const METADATA: SimMetadata = SimMetadata {
    id: "mitosis",
    title: "有丝分裂 (Mitosis)",
    subject: Subject::Biology,
    branch: "细胞分裂 (Cell Division)",
    tags: &[
        "有丝分裂 (mitosis)",
        "细胞周期 (cell cycle)",
        "染色体 (chromosome)",
    ],
    summary: "一个细胞 (cell) 经过 8 轮有丝分裂 (mitosis) 变成 256 个细胞：看染色体 (chromosome) 复制、排列、分开和细胞质分裂 (cytokinesis)。",
    hint: "这是细胞分裂 (cell division) 的慢动作示意：一个细胞 (cell) 依次经过间期 (interphase)（DNA 复制）、前期 (prophase)（染色体 (chromosome) 变成 X 形、纺锤体 (spindle) 出现）、中期 (metaphase)（染色体排在赤道板 (metaphase plate)）、后期 (anaphase)（姐妹染色单体 (sister chromatid) 被拉向两极）、末期 (telophase) 和胞质分裂 (cytokinesis)（缢裂成两个）。每完成一轮细胞数翻倍，8 轮后达到 256 个；可用底部倍速加快观看。",
    note: "小知识：有丝分裂 (mitosis) 保证每个子细胞 (daughter cell) 得到与母细胞 (mother cell) 完全相同的一套染色体 (chromosome)。间期 (interphase) DNA 复制后每条染色体含两条姐妹染色单体 (sister chromatid)，由着丝点 (centromere) 相连；前期 (prophase) 染色质 (chromatin) 螺旋缩短成染色体、核膜 (nuclear envelope) 解体、纺锤体 (spindle) 形成；中期 (metaphase) 着丝点排列在赤道板 (metaphase plate) 上；后期 (anaphase) 着丝点分裂，姐妹染色单体分别被纺锤丝 (spindle fiber) 拉向细胞 (cell) 两极；末期 (telophase) 核膜重建、染色体解螺旋，胞质分裂 (cytokinesis) 形成两个子细胞。1、2、4、8、16、32、64、128、256（每轮翻倍）一共 8 轮，每轮时间在模拟中做了压缩（实际人体细胞周期 (cell cycle) 约 24 小时）。教学简化：只画 4 条示意染色体（真实人体细胞 46 条），细胞按 2 的幂同步分裂并排成整齐网格，用于展示过程而非真实细胞形态与周期调控。",
    canvas_hint: "Shift/右键拖拽旋转视角 · 滚轮缩放 · 双击复位",
};

const MAX_ROUNDS: usize = 8;
const TARGET_CELLS: usize = 1 << MAX_ROUNDS;
/// 分裂期（中期 → 后期 → 末期）时长：每轮在复制期结束后的 3.2 s 内完成分裂。
const DIVISION_SECONDS: f64 = 3.2;
/// 一轮细胞周期总时长：复制期（`INSET_STORY_SECONDS`，10 s，子窗口完整演一遍 DNA 复制）
/// + 分裂期（3.2 s）。主画面要等复制故事演完才进入中期并拉开姐妹染色单体。
const ROUND_SECONDS: f64 = INSET_STORY_SECONDS + DIVISION_SECONDS;
/// Span (Å) used to lay out the grid; final 16×16 cells fit inside this.
const FIELD_SPAN: f32 = 48.0;
const HISTORY_SAMPLE_DT: f64 = 0.1;
const HISTORY_MAX_POINTS: usize = 600;

const CHROMOSOME_COLORS: [Rgba; 4] = [
    Rgba::rgb(248, 113, 113),
    Rgba::rgb(96, 165, 250),
    Rgba::rgb(251, 146, 60),
    Rgba::rgb(74, 222, 128),
];
const COLOR_CELL_OUTLINE: Rgba = Rgba::with_alpha(125, 211, 252, 235);
const COLOR_CELL_FILL: Rgba = Rgba::with_alpha(56, 189, 248, 34);
const COLOR_NUCLEUS_FILL: Rgba = Rgba::with_alpha(192, 132, 252, 42);
const COLOR_NUCLEUS_RING: Rgba = Rgba::with_alpha(216, 180, 254, 210);
const COLOR_SPINDLE: Rgba = Rgba::with_alpha(226, 232, 240, 130);
const COLOR_POLE: Rgba = Rgba::rgb(250, 204, 21);
const COLOR_CHART: Rgba = Rgba::rgb(45, 212, 191);
const COLOR_TARGET_LINE: Rgba = Rgba::with_alpha(251, 191, 36, 160);

// ---- 间期特写小窗：DNA 半保留复制 ----

/// 五段故事走一遍的时长（秒），也是每轮复制期的时长。
///
/// 复制期内子窗口每轮从 q=0 完整演到 q=1（不循环、不跨轮累积）；
/// 故事恰好在复制期结束、主画面相位 p=0.5（中期开始）时演完。
const INSET_STORY_SECONDS: f64 = 10.0;
/// 特写里的碱基对数。
///
/// 小窗只有 180–230 px 宽，对数太多的话一对碱基的两个字母会糊成一个球；
/// 6 对（3 个 A–T + 3 个 C–G）刚好排得开，氢键化学仍然等比例。
const REPL_PAIRS: usize = 6;
/// 固定的模板链：6 个碱基 → 3 个 A–T 对 + 3 个 C–G 对（一条子分子满配 15 条氢键）。
const REPL_TEMPLATE: [&str; REPL_PAIRS] = ["A", "T", "G", "C", "A", "C"];
/// 特写里的四条链：0 = 老链 T、1 = 新链 N1（子分子 1）；2 = 老链 O、3 = 新链 N2（子分子 2）。
///
/// 复制前那条双螺旋 = 两条老链（0 与 2）；复制后两个子分子 = (老链 0, 新链 N1) 与 (老链 O, 新链 N2)。
const REPL_STRAND_T: usize = 0;
const REPL_STRAND_N1: usize = 1;
const REPL_STRAND_O: usize = 2;
const REPL_STRAND_N2: usize = 3;
/// 第二个子分子（老链 O + 新链 N2）整体下移的距离。
///
/// 从上一版的 −14 Å 收紧到 −11.4 Å：阶段标签挂到分子上方后需要给
/// 180×120 小窗腾出垂直空间，收紧两条子分子的间距才能不牺牲字母像素间距；
/// 两条子分子的碱基行仍然在 z=−10 两侧（氢键归属检查不变）。
const REPL_DUP2_SHIFT: f32 = -11.4;
/// 特写里骨架行的 z 偏移（basepair 用 5.4 Å，特写用自己的 3.6 Å）。
///
/// 小窗里骨架行与碱基球（±1.32 Å）靠得近一点仍留 0.91 Å 表面间隙；
/// 与收紧后的子分子间距一起把配对段竖向跨度从 25.64 Å 降到 19.44 Å，
/// 补偿上方标签占掉的取景高度。
const REPL_ROW_Z: f32 = 3.6;
/// 特写里碱基对的槽间距。
///
/// 特写小窗只有 180–230 px 宽，6 对碱基用 basepair 的 3.6 Å 太宽会把相机
/// 拉远、字母又叠在一起；2.4 Å 让碱基球（直径 1.9 Å）刚好留出一点空隙。
const REPL_SLOT_SPACING: f32 = 2.4;
/// X 形剪影里同一个染色单体的两条链横向错开的距离（两条链不能画在同一个点上）。
const REPL_X_STRAND_OFFSET: f32 = 1.6;
/// 阶段文字标签的字号（像素）。
const REPL_PHASE_LABEL_SIZE: f32 = 8.0;
/// 配对 / 分链 / X 段的阶段标签中心在内容上沿之上多少（Å）。
///
/// 标签不参与 `scene_bounds`，所以放在内容上方时由取景锚点把它框进画面。
/// 斜俯视相机下上方比下方更靠近相机，透视能省下不少垂直空间。
const REPL_PHASE_LABEL_LIFT: f32 = 4.5;
/// 配对 / 分链 / X 段的取景上锚点在内容上沿之上多少（Å）：给标签留出画面余量。
const REPL_PHASE_LABEL_TOP: f32 = 6.8;
/// 配对 / 分链 / X 段上下锚点各再外扩多少（Å）。
///
/// 配对段刚开始时第二条子分子的骨架行还没画出来；把上下锚点对称外扩一点，
/// 让取景从 q=0.4 起就由锚点决定、包围半径恒定，避免第一颗 N2 骨架球出现时
/// （q≈0.457）相机往里/往外跳一下。对称外扩不改变取景中心，标签位置也不变。
const REPL_PHASE_LABEL_ANCHOR_PAD: f32 = 1.35;
/// 双螺旋段：顶部骨架斜对相机，上方余量更大，标签与上锚点可以更贴近内容。
const REPL_PHASE_LABEL_HELIX_LIFT: f32 = 2.0;
const REPL_PHASE_LABEL_HELIX_TOP: f32 = 1.6;
/// 摊平段：内容正在从螺旋摊开，上沿仍比完全摊平后更高。
const REPL_PHASE_LABEL_FLAT_LIFT: f32 = 2.5;
const REPL_PHASE_LABEL_FLAT_TOP: f32 = 4.0;
/// 游离碱基等待行的 x 坐标。
const REPL_POOL_X: f32 = 0.0;
/// 游离碱基等待行的 z 坐标：两条子分子骨架行的正中间，不把取景拉大。
const REPL_POOL_Z: f32 = REPL_DUP2_SHIFT * 0.5;
/// X 形染色体剪影的半臂长。
const REPL_X_ARM: f32 = 9.0;
/// 双螺旋段转过的圈数与起始角。
///
/// 6 个槽位按 72° 扭转，转满一圈总有一对碱基正好侧对镜头、两个字母叠在
/// 一起；只转 0.2 圈（72°）并避开正对镜头的起始角，双螺旋段全程都看得清。
const REPL_HELIX_SPIN_START: f32 = std::f32::consts::PI / 15.0;
const REPL_HELIX_SPIN_TURN: f32 = 0.2;
/// 特写窗口很小，字母用渲染器允许的最小字号（4 px）。
const REPL_LETTER_SIZE: f32 = 4.0;
/// 特写循环里五个阶段的分界（q 进度）。
const REPL_Q_HELIX_END: f32 = 0.2;
const REPL_Q_FLAT_END: f32 = 0.4;
const REPL_Q_PAIR_END: f32 = 0.8;
const REPL_Q_SPLIT_END: f32 = 0.9;
/// 每格配对时间里，飞行的比例（剩下的时间用来「坐稳」生成氢键）。
const REPL_SEAT_FRAC: f32 = 0.7;

/// 特写里第 i 个碱基对的 x 坐标。
fn repl_slot_x(i: usize) -> f32 {
    (i as f32 - (REPL_PAIRS as f32 - 1.0) * 0.5) * REPL_SLOT_SPACING
}

/// 链 `s` 在第 `i` 位的碱基字母（老链是模板，新链是互补链）。
fn repl_letter(s: usize, i: usize) -> &'static str {
    let template = REPL_TEMPLATE[i];
    match s {
        REPL_STRAND_T | REPL_STRAND_N2 => template,
        _ => complement_letter(template),
    }
}

/// 摊平之后链 `s` 的骨架行 z 与碱基球 z。
fn repl_row_z(s: usize) -> (f32, f32) {
    match s {
        REPL_STRAND_T => (REPL_ROW_Z, BASE_INNER_Z),
        REPL_STRAND_N1 => (-REPL_ROW_Z, -BASE_INNER_Z),
        REPL_STRAND_O => (REPL_ROW_Z + REPL_DUP2_SHIFT, BASE_INNER_Z + REPL_DUP2_SHIFT),
        _ => (
            -REPL_ROW_Z + REPL_DUP2_SHIFT,
            -BASE_INNER_Z + REPL_DUP2_SHIFT,
        ),
    }
}

/// 双螺旋状态下第 `i` 位、老链 `strand` 的（骨架球, 碱基球）。
///
/// 两条老链分居螺旋的两个相对角位置（相差 π），不会画在同一个点上。
fn repl_helix(i: usize, strand: usize, spin: f32) -> (Vec3, Vec3) {
    let x = repl_slot_x(i);
    let offset = if strand == REPL_STRAND_O {
        std::f32::consts::PI
    } else {
        0.0
    };
    let phase = i as f32 * TWIST + spin + offset;
    (
        Vec3::new(x, HELIX_RADIUS * phase.sin(), HELIX_RADIUS * phase.cos()),
        Vec3::new(
            x,
            HELIX_BASE_RADIUS * phase.sin(),
            HELIX_BASE_RADIUS * phase.cos(),
        ),
    )
}

/// X 形染色体剪影里，子分子 `d` 的链 `s` 第 `i` 位落在哪里。
///
/// 同一个子分子的两条链横向错开一点，读起来才是一条双链的染色单体。
fn repl_x_target(d: usize, s: usize, i: usize) -> Vec3 {
    let (tip_a, tip_b) = if d == 0 {
        (
            Vec3::new(-REPL_X_ARM, 0.0, REPL_X_ARM),
            Vec3::new(REPL_X_ARM, 0.0, -REPL_X_ARM),
        )
    } else {
        (
            Vec3::new(-REPL_X_ARM, 0.0, -REPL_X_ARM),
            Vec3::new(REPL_X_ARM, 0.0, REPL_X_ARM),
        )
    };
    let half = REPL_PAIRS / 2;
    let tip = if i < half { tip_a } else { tip_b };
    let param = (i % half) as f32 / half as f32 + 1.0 / half as f32;
    let p = tip * param;
    // 横向错开：同一子分子的两条链并排，不重合（老的在上面，新的在下面）。
    let dir = (tip_b - tip_a).normalized_or(Vec3::new(1.0, 0.0, 0.0));
    let perp = Vec3::new(-dir.z, 0.0, dir.x);
    let side = if s.is_multiple_of(2) { 1.0 } else { -1.0 };
    let p = p + perp * (side * REPL_X_STRAND_OFFSET);
    // 轻微的上下摆动：盘起来的双螺旋缩短后的样子。
    Vec3::new(p.x, 0.5 * (param * std::f32::consts::PI * 3.0).sin(), p.z)
}

/// 链 `s` 第 `i` 位的（骨架球, 碱基球）坐标；`q` 是特写故事进度（0..1）。
fn repl_point(s: usize, i: usize, q: f32) -> (Vec3, Vec3) {
    let d = s / 2;
    let x = repl_slot_x(i);
    let (bb_z, base_z) = repl_row_z(s);
    let flat_bb = Vec3::new(x, 0.0, bb_z);
    let flat_base = Vec3::new(x, 0.0, base_z);
    let (mut bb, mut base) = if s.is_multiple_of(2) {
        // 老链：先是双螺旋，解开时摊平成一行。
        let spin = REPL_HELIX_SPIN_START
            + (q / REPL_Q_HELIX_END).min(1.0) * std::f32::consts::TAU * REPL_HELIX_SPIN_TURN;
        let (helix_bb, helix_base) = repl_helix(i, s, spin);
        if q < REPL_Q_HELIX_END {
            (helix_bb, helix_base)
        } else {
            let u = ((q - REPL_Q_HELIX_END) / (REPL_Q_FLAT_END - REPL_Q_HELIX_END)).clamp(0.0, 1.0);
            let e = ease(u);
            (
                helix_bb + (flat_bb - helix_bb) * e,
                helix_base + (flat_base - helix_base) * e,
            )
        }
    } else {
        // 新链：配对阶段才出现，直接落在摊平后的槽位上。
        (flat_bb, flat_base)
    };
    if q >= REPL_Q_PAIR_END {
        // 两条新链分开：老链各自带着一条新链往两边走。
        let e =
            ease(((q - REPL_Q_PAIR_END) / (REPL_Q_SPLIT_END - REPL_Q_PAIR_END)).clamp(0.0, 1.0));
        let offset = if d == 0 {
            Vec3::new(-OLD_SLIDE, 0.0, OLD_SLIDE)
        } else {
            Vec3::new(OLD_SLIDE, 0.0, -OLD_SLIDE)
        };
        bb = bb + offset * e;
        base = base + offset * e;
    }
    if q >= REPL_Q_SPLIT_END {
        // 盘回双螺旋并缩短成 X 形染色体剪影。
        let e = ease(((q - REPL_Q_SPLIT_END) / (1.0 - REPL_Q_SPLIT_END)).clamp(0.0, 1.0));
        let target = repl_x_target(d, s, i);
        let side = if s.is_multiple_of(2) { 0.3 } else { -0.3 };
        bb = bb + (target - bb) * e;
        base = base + (target + Vec3::new(0.0, side, 0.0) - base) * e;
    }
    (bb, base)
}

/// 特写故事在进度 `q` 上该显示哪一段说明。
fn repl_phase_text(q: f32) -> &'static str {
    if q < REPL_Q_HELIX_END {
        "双螺旋 (double helix)"
    } else if q < REPL_Q_FLAT_END {
        "解旋 (unzipping)"
    } else if q < REPL_Q_PAIR_END {
        "配对中 (pairing)"
    } else if q < REPL_Q_SPLIT_END {
        "一条变两条 (one becomes two)"
    } else {
        "X 形染色体 (chromosome)"
    }
}

/// 配对阶段的进度：两个子分子各配好了多少对，以及正在飞行的碱基
/// `(子分子, 位置, 飞行进度)`。
fn repl_pairing(q: f32) -> (usize, usize, Option<(usize, usize, f32)>) {
    let events = REPL_PAIRS * 2;
    let t = ((q - REPL_Q_FLAT_END) / (REPL_Q_PAIR_END - REPL_Q_FLAT_END)).clamp(0.0, 1.0);
    let raw = t * events as f32;
    let done = (raw.floor() as usize).min(events);
    let frac = raw - done as f32;
    let seated = done + usize::from(frac >= REPL_SEAT_FRAC);
    let mut counts = [0usize; 2];
    for e in 0..seated.min(events) {
        counts[e % 2] += 1;
    }
    // 只有配对阶段才有碱基在飞。
    let flying = if !(REPL_Q_FLAT_END..REPL_Q_PAIR_END).contains(&q)
        || seated >= events
        || frac >= REPL_SEAT_FRAC
    {
        None
    } else {
        Some((done % 2, done / 2, ease(frac / REPL_SEAT_FRAC)))
    };
    (counts[0], counts[1], flying)
}

/// 特写这一相位的取景与阶段标签位置：`(z_min, z_top, y_half, label_z)`。
///
/// `z_min` 是内容下沿（锚点再向下 0.01），`z_top` 是上锚点（把上方标签框进画面，
/// 标签自己不算进 `scene_bounds`）。双螺旋 / 摊平 / 配对用稳定包络，避免逐碱基
/// 坐稳时取景抖动；分链 / X 段所有链都已画满、位置连续变化，直接按实际内容的
/// z 范围取景（`content_z`），所以 q=0.9 的 X 起点与分链末端连续。
fn repl_frame_envelope(q: f32, content_z: Option<(f32, f32)>) -> (f32, f32, Option<f32>, f32) {
    let helix_ext = HELIX_RADIUS + BACKBONE_RADIUS;
    if q < REPL_Q_HELIX_END {
        (
            -helix_ext,
            helix_ext + REPL_PHASE_LABEL_HELIX_TOP,
            Some(helix_ext),
            helix_ext + REPL_PHASE_LABEL_HELIX_LIFT,
        )
    } else if q < REPL_Q_FLAT_END {
        let z_min = (-helix_ext)
            .min(BASE_INNER_Z + REPL_DUP2_SHIFT - BASE_RADIUS)
            .min(REPL_ROW_Z + REPL_DUP2_SHIFT - BACKBONE_RADIUS);
        let z_max = helix_ext.max(REPL_ROW_Z + BACKBONE_RADIUS);
        (
            z_min,
            z_max + REPL_PHASE_LABEL_FLAT_TOP,
            Some(helix_ext),
            z_max + REPL_PHASE_LABEL_FLAT_LIFT,
        )
    } else if q < REPL_Q_PAIR_END {
        let z_min = -REPL_ROW_Z + REPL_DUP2_SHIFT - BACKBONE_RADIUS;
        let z_max = REPL_ROW_Z + BACKBONE_RADIUS;
        (
            z_min - REPL_PHASE_LABEL_ANCHOR_PAD,
            z_max + REPL_PHASE_LABEL_TOP + REPL_PHASE_LABEL_ANCHOR_PAD,
            None,
            z_max + REPL_PHASE_LABEL_LIFT,
        )
    } else {
        let (z_min, z_max) = content_z.unwrap_or((0.0, 0.0));
        (
            z_min - REPL_PHASE_LABEL_ANCHOR_PAD,
            z_max + REPL_PHASE_LABEL_TOP + REPL_PHASE_LABEL_ANCHOR_PAD,
            None,
            z_max + REPL_PHASE_LABEL_LIFT,
        )
    }
}

/// 当前已画内容（不含取景锚点）的 z 范围，给分链 / X 段的动态取景用。
fn repl_content_z_bounds(scene: &Scene3D) -> (f32, f32) {
    let mut z_min = f32::INFINITY;
    let mut z_max = f32::NEG_INFINITY;
    for sphere in &scene.spheres {
        if sphere.radius <= 0.02 || sphere.color.a == 0 {
            continue; // 透明取景锚点不算内容
        }
        if sphere.center.is_finite() && sphere.radius.is_finite() {
            z_min = z_min.min(sphere.center.z - sphere.radius);
            z_max = z_max.max(sphere.center.z + sphere.radius);
        }
    }
    for line in &scene.lines {
        for point in [line.from, line.to] {
            if point.is_finite() {
                z_min = z_min.min(point.z);
                z_max = z_max.max(point.z);
            }
        }
    }
    if z_min.is_finite() && z_max.is_finite() {
        (z_min, z_max)
    } else {
        (0.0, 0.0)
    }
}

/// 特写取景锚点（透明球）：框住内容范围并把上方的阶段标签一起纳入画面。
///
/// 锚点放在坐标轴上而不是包围盒四角，这样包围球半径仍由内容自己决定，
/// 不会凭空多出一圈空白。返回阶段标签的 z 坐标。
fn push_repl_anchors(scene: &mut Scene3D, q: f32, content_z: Option<(f32, f32)>) -> f32 {
    let eps = 0.01;
    let (z_min, z_top, y_half, label_z) = repl_frame_envelope(q, content_z);
    let mut points = vec![Vec3::new(0.0, 0.0, z_min - eps), Vec3::new(0.0, 0.0, z_top)];
    if let Some(h) = y_half {
        points.push(Vec3::new(0.0, h + eps, 0.0));
        points.push(Vec3::new(0.0, -h - eps, 0.0));
    }
    for center in points {
        scene.spheres.push(Sphere {
            center,
            radius: 0.01,
            color: Rgba::with_alpha(0, 0, 0, 0),
        });
    }
    label_z
}

fn grid_dims(round: usize) -> (usize, usize) {
    let cols = 1usize << round.div_ceil(2);
    let rows = 1usize << (round / 2);
    (cols, rows)
}

fn grid_spacing(round: usize) -> (f32, f32) {
    let (cols, rows) = grid_dims(round);
    (FIELD_SPAN / cols as f32, FIELD_SPAN / rows as f32)
}

fn cell_radius(round: usize) -> f32 {
    let (sx, sz) = grid_spacing(round);
    (0.44 * sx.min(sz)).min(9.0)
}

fn cell_center(round: usize, ix: usize, iz: usize) -> (f32, f32) {
    let (cols, rows) = grid_dims(round);
    let (sx, sz) = grid_spacing(round);
    (
        (ix as f32 - (cols as f32 - 1.0) * 0.5) * sx,
        (iz as f32 - (rows as f32 - 1.0) * 0.5) * sz,
    )
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn ring_points(cx: f32, cz: f32, radius: f32, segments: usize) -> Vec<Vec3> {
    (0..segments)
        .map(|i| {
            let angle = i as f32 / segments as f32 * std::f32::consts::TAU;
            Vec3::new(cx + radius * angle.cos(), 0.0, cz + radius * angle.sin())
        })
        .collect()
}

fn push_ring(
    scene: &mut Scene3D,
    cx: f32,
    cz: f32,
    radius: f32,
    color: Rgba,
    width: f32,
    segments: usize,
) {
    let points = ring_points(cx, cz, radius, segments);
    for i in 0..points.len() {
        scene.lines.push(Line {
            from: points[i],
            to: points[(i + 1) % points.len()],
            color,
            width,
            dashed: false,
        });
    }
}

/// Shape (length scale) of chromosome `index` (0..4): two longer, two shorter.
fn chromosome_length(index: usize) -> f32 {
    match index {
        0 => 0.34,
        1 => 0.26,
        2 => 0.30,
        _ => 0.22,
    }
}

/// Mitosis simulation.
pub struct MitosisSim {
    params: ParamSet,
    rng: SimRng,
    time: f64,
    sample_timer: f64,
    cycle_time: f64,
    round: usize,
    history: VecDeque<[f64; 2]>,
}

impl Default for MitosisSim {
    fn default() -> Self {
        Self::new()
    }
}

impl MitosisSim {
    /// Creates the simulation in the single-cell interphase start state.
    pub fn new() -> Self {
        let mut sim = Self {
            params: ParamSet::new(Vec::new()).unwrap_or_default(),
            rng: SimRng::from_seed(0),
            time: 0.0,
            sample_timer: 0.0,
            cycle_time: 0.0,
            round: 0,
            history: VecDeque::new(),
        };
        sim.reset(0);
        sim
    }

    fn cells(&self) -> usize {
        1usize << self.round
    }

    /// Phase fraction within the current round (0..1).
    ///
    /// 复制期 10 s 线性走完 p 0→0.5（间期→前期），分裂期 3.2 s 线性走完
    /// p 0.5→1.0（中期→后期→末期）；故事恰好在 p=0.5 演完。
    fn phase_progress(&self) -> f32 {
        let p = if self.cycle_time < INSET_STORY_SECONDS {
            0.5 * (self.cycle_time / INSET_STORY_SECONDS)
        } else {
            0.5 + 0.5 * ((self.cycle_time - INSET_STORY_SECONDS) / DIVISION_SECONDS)
        };
        p.clamp(0.0, 1.0) as f32
    }

    /// 当前是否在复制期（每轮前 `INSET_STORY_SECONDS` 秒）：子窗口只在此时出现。
    ///
    /// 全部轮次完成后不再有复制期（`cycle_time` 归零也不算）。
    fn in_replication_stage(&self) -> bool {
        self.round < MAX_ROUNDS && self.cycle_time < INSET_STORY_SECONDS
    }

    fn stage_label(&self) -> &'static str {
        if self.round >= MAX_ROUNDS {
            return "分裂完成（256 个细胞）";
        }
        let p = self.phase_progress();
        if p < 0.35 {
            "间期 (interphase)：DNA 复制、细胞 (cell) 准备分裂"
        } else if p < 0.50 {
            "前期 (prophase)：染色体 (chromosome) 螺旋化，纺锤体 (spindle) 出现"
        } else if p < 0.62 {
            "中期 (metaphase)：染色体排列在赤道板 (metaphase plate)"
        } else if p < 0.80 {
            "后期 (anaphase)：姐妹染色单体 (sister chromatid) 分开移向两极"
        } else {
            "末期 (telophase) / 胞质分裂 (cytokinesis)：缢裂成两个细胞"
        }
    }

    fn record_history(&mut self, dt: f64) {
        self.sample_timer += dt;
        while self.sample_timer >= HISTORY_SAMPLE_DT {
            self.sample_timer -= HISTORY_SAMPLE_DT;
            self.history.push_back([self.time, self.cells() as f64]);
            while self.history.len() > HISTORY_MAX_POINTS {
                self.history.pop_front();
            }
        }
    }

    fn emit_cell_layers(&self, scene: &mut Scene3D, round: usize) {
        let completed = self.round >= MAX_ROUNDS;
        let p = if completed {
            0.0
        } else {
            self.phase_progress()
        };
        let (cols, rows) = grid_dims(round);
        let radius = cell_radius(round);
        let split_along_x = round.is_multiple_of(2);
        let split_axis = if split_along_x {
            Vec3::new(1.0, 0.0, 0.0)
        } else {
            Vec3::new(0.0, 0.0, 1.0)
        };
        let plate_axis = if split_along_x {
            Vec3::new(0.0, 0.0, 1.0)
        } else {
            Vec3::new(1.0, 0.0, 0.0)
        };
        // Next round spacing gives the daughter separation along split axis.
        let daughter_offset = if round < MAX_ROUNDS {
            let (sx_next, sz_next) = grid_spacing(round + 1);
            (if split_along_x { sx_next } else { sz_next }) * 0.5
        } else {
            0.0
        };
        let new_radius = if round < MAX_ROUNDS {
            cell_radius(round + 1)
        } else {
            radius
        };
        let telophase_t = ((p - 0.80) / 0.20).clamp(0.0, 1.0);
        let tel_ease = ease(telophase_t);
        let splitting = !completed && p >= 0.80;
        let outline_segments = if radius > 4.5 {
            28
        } else if radius > 2.6 {
            20
        } else {
            14
        };
        let line_width = (radius * 0.045).clamp(0.07, 0.34);
        let accent = (radius * 0.030).clamp(0.05, 0.22);

        for iz in 0..rows {
            for ix in 0..cols {
                let (cx, cz) = cell_center(round, ix, iz);
                let daughter_shift = if splitting {
                    daughter_offset * tel_ease
                } else {
                    0.0
                };
                let lobe_radius = if splitting {
                    radius + (new_radius - radius) * tel_ease
                } else {
                    radius
                };
                // 1) Cell fill(s) and nucleus fills — emitted before outlines.
                if splitting {
                    for sign in [-1.0_f32, 1.0] {
                        let shift = sign * daughter_shift;
                        let dx = split_axis.x * shift;
                        let dz = split_axis.z * shift;
                        scene.spheres.push(Sphere {
                            center: Vec3::new(cx + dx, -0.2, cz + dz),
                            radius: lobe_radius * 0.96,
                            color: COLOR_CELL_FILL,
                        });
                    }
                } else {
                    scene.spheres.push(Sphere {
                        center: Vec3::new(cx, -0.2, cz),
                        radius: radius * 0.96,
                        color: COLOR_CELL_FILL,
                    });
                }
                let nucleus_alpha = if completed {
                    0.9
                } else if p < 0.44 {
                    1.0 - (p / 0.44).clamp(0.0, 1.0) * 0.75
                } else if p < 0.80 {
                    0.18
                } else {
                    tel_ease
                };
                let show_nucleus = !splitting && p < 0.56;
                if show_nucleus && nucleus_alpha > 0.02 {
                    let nucleus_fill = Rgba::with_alpha(
                        COLOR_NUCLEUS_FILL.r,
                        COLOR_NUCLEUS_FILL.g,
                        COLOR_NUCLEUS_FILL.b,
                        (COLOR_NUCLEUS_FILL.a as f32 * nucleus_alpha).min(90.0) as u8,
                    );
                    scene.spheres.push(Sphere {
                        center: Vec3::new(cx, -0.25, cz),
                        radius: radius * 0.58,
                        color: nucleus_fill,
                    });
                }
                if splitting && telophase_t > 0.35 {
                    let form = ease((telophase_t - 0.35) / 0.65);
                    for sign in [-1.0_f32, 1.0] {
                        let shift = sign * daughter_shift;
                        let dx = split_axis.x * shift;
                        let dz = split_axis.z * shift;
                        let n_fill = Rgba::with_alpha(
                            COLOR_NUCLEUS_FILL.r,
                            COLOR_NUCLEUS_FILL.g,
                            COLOR_NUCLEUS_FILL.b,
                            (COLOR_NUCLEUS_FILL.a as f32 * form).min(80.0) as u8,
                        );
                        scene.spheres.push(Sphere {
                            center: Vec3::new(cx + dx, -0.25, cz + dz),
                            radius: lobe_radius * 0.50,
                            color: n_fill,
                        });
                    }
                }

                // 2) Outlines (cell membrane, nuclear envelope).
                if splitting {
                    for sign in [-1.0_f32, 1.0] {
                        let shift = sign * daughter_shift;
                        let dx = split_axis.x * shift;
                        let dz = split_axis.z * shift;
                        push_ring(
                            scene,
                            cx + dx,
                            cz + dz,
                            lobe_radius,
                            COLOR_CELL_OUTLINE,
                            line_width,
                            outline_segments,
                        );
                        if telophase_t > 0.35 {
                            let form = ease((telophase_t - 0.35) / 0.65);
                            let ring_color = Rgba::with_alpha(
                                COLOR_NUCLEUS_RING.r,
                                COLOR_NUCLEUS_RING.g,
                                COLOR_NUCLEUS_RING.b,
                                (COLOR_NUCLEUS_RING.a as f32 * form) as u8,
                            );
                            push_ring(
                                scene,
                                cx + dx,
                                cz + dz,
                                lobe_radius * 0.50,
                                ring_color,
                                accent,
                                outline_segments.max(10),
                            );
                        }
                    }
                } else {
                    push_ring(
                        scene,
                        cx,
                        cz,
                        radius,
                        COLOR_CELL_OUTLINE,
                        line_width,
                        outline_segments,
                    );
                    if show_nucleus && nucleus_alpha > 0.15 {
                        let ring_color = Rgba::with_alpha(
                            COLOR_NUCLEUS_RING.r,
                            COLOR_NUCLEUS_RING.g,
                            COLOR_NUCLEUS_RING.b,
                            (COLOR_NUCLEUS_RING.a as f32 * nucleus_alpha) as u8,
                        );
                        push_ring(
                            scene,
                            cx,
                            cz,
                            radius * 0.58,
                            ring_color,
                            accent,
                            outline_segments.max(10),
                        );
                    }
                }
                if completed {
                    // Final 256-cell colony: keep simple nuclei for readability.
                    push_ring(
                        scene,
                        cx,
                        cz,
                        radius * 0.50,
                        Rgba::with_alpha(216, 180, 254, 150),
                        accent,
                        10,
                    );
                }

                // 3) Chromosomes / chromatids and spindle.
                self.emit_chromosomes(
                    scene,
                    cx,
                    cz,
                    radius,
                    p,
                    completed,
                    splitting,
                    daughter_shift,
                    split_axis,
                    plate_axis,
                    accent,
                );
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn emit_chromosomes(
        &self,
        scene: &mut Scene3D,
        cx: f32,
        cz: f32,
        radius: f32,
        p: f32,
        completed: bool,
        splitting: bool,
        daughter_shift: f32,
        split_axis: Vec3,
        plate_axis: Vec3,
        accent: f32,
    ) {
        if completed {
            return;
        }
        let condensed = if p < 0.35 {
            0.0
        } else {
            ease((p - 0.35) / 0.15)
        };
        let replicated = if p < 0.18 {
            0.0
        } else {
            ease((p - 0.18) / 0.15)
        };
        // How far the sister chromatids are pulled toward the two poles.
        let separation = if p < 0.62 {
            radius * 0.055
        } else if p < 0.80 {
            let t = ease((p - 0.62) / 0.18);
            radius * (0.055 + 0.56 * t)
        } else if splitting {
            radius * 0.615 + (daughter_shift - radius * 0.615) * ease((p - 0.80) / 0.20)
        } else {
            radius * 0.615
        };
        let spindle_visible = (0.38..0.84).contains(&p);
        let pole_distance = if p < 0.62 {
            radius * 0.84
        } else {
            separation + radius * 0.16
        };
        if spindle_visible {
            for sign in [-1.0_f32, 1.0] {
                let pole_shift = sign * pole_distance;
                let pole = Vec3::new(
                    cx + split_axis.x * pole_shift,
                    0.0,
                    cz + split_axis.z * pole_shift,
                );
                scene.spheres.push(Sphere {
                    center: pole,
                    radius: (radius * 0.075).clamp(0.08, 0.42),
                    color: COLOR_POLE,
                });
                let alpha = if p < 0.48 {
                    ((p - 0.38) / 0.10).clamp(0.0, 1.0)
                } else if p > 0.76 {
                    ((0.84 - p) / 0.08).clamp(0.0, 1.0)
                } else {
                    1.0
                };
                let fiber_color = Rgba::with_alpha(
                    COLOR_SPINDLE.r,
                    COLOR_SPINDLE.g,
                    COLOR_SPINDLE.b,
                    (COLOR_SPINDLE.a as f32 * alpha) as u8,
                );
                for j in 0..4 {
                    let slot = (j as f32 - 1.5) * 0.31 * radius;
                    let target_shift = sign * separation;
                    let target = Vec3::new(
                        cx + split_axis.x * target_shift + plate_axis.x * slot,
                        0.0,
                        cz + split_axis.z * target_shift + plate_axis.z * slot,
                    );
                    scene.lines.push(Line {
                        from: pole,
                        to: target,
                        color: fiber_color,
                        width: accent * 0.75,
                        dashed: false,
                    });
                }
            }
        }
        // During late telophase chromosomes decondense as nuclei re-form.
        let decondense = if splitting {
            ease(((p - 0.86) / 0.14).clamp(0.0, 1.0))
        } else {
            0.0
        };
        let rod_scale = 0.72 + 0.28 * condensed;
        let arm_width = accent * (0.9 + 0.9 * condensed);
        for (j, &color) in CHROMOSOME_COLORS.iter().enumerate() {
            let len = chromosome_length(j) * radius * rod_scale * (1.0 - 0.35 * decondense);
            let slot = (j as f32 - 1.5) * 0.31 * radius;
            // Interphase: chromosomes are loosely scattered inside the nucleus.
            let scatter = if p < 0.38 {
                let phase = j as f32 * 1.7;
                let scatter_axis = plate_axis * (0.16 * radius * phase.sin())
                    + split_axis * (0.12 * radius * (phase * 1.3).cos());
                (1.0 - condensed) * scatter_axis
            } else {
                Vec3::new(0.0, 0.0, 0.0)
            };
            let sisters = if replicated > 0.05 { 2 } else { 1 };
            for sign in [-1.0_f32, 1.0].into_iter().take(sisters) {
                let shift = sign * separation * replicated;
                let center = Vec3::new(
                    cx + split_axis.x * shift + plate_axis.x * slot + scatter.x,
                    0.0,
                    cz + split_axis.z * shift + plate_axis.z * slot + scatter.z,
                );
                // Tilting the two sisters in opposite directions gives a neat X
                // while they are still attached at the centromere.
                let tilt = if sisters == 2 && p < 0.62 {
                    sign * 0.42 * replicated
                } else {
                    0.0
                };
                let dir =
                    (plate_axis * tilt.cos() + split_axis * tilt.sin()).normalized_or(plate_axis);
                let half = len * 0.5;
                let alpha = if decondense > 0.5 {
                    ((1.0 - decondense) * 2.0 * 255.0) as u8
                } else {
                    255
                };
                let line_color = Rgba::with_alpha(color.r, color.g, color.b, alpha);
                scene.lines.push(Line {
                    from: center - dir * half,
                    to: center + dir * half,
                    color: line_color,
                    width: arm_width,
                    dashed: false,
                });
                if radius > 2.0 && decondense < 0.7 {
                    scene.spheres.push(Sphere {
                        center,
                        radius: (radius * 0.035).clamp(0.06, 0.22),
                        color: line_color,
                    });
                }
            }
        }
    }
    /// 复制期特写小窗：DNA 半保留复制完整演一遍。
    ///
    /// `q` 是特写故事进度（0..1 = 复制期内的 `cycle_time / INSET_STORY_SECONDS`）：
    /// 双螺旋 → 解开摊平 → 游离碱基逐个配对 → 两条新链分开 → 缩成 X 形染色体剪影。
    fn emit_replication_inset(&self, q: f32) -> InsetScene {
        let mut scene = Scene3D::default();

        let (seated0, seated1, flying) = repl_pairing(q);
        // 老链永远画满 12 位，新链只画已经配上的部分。
        let counts = [REPL_PAIRS, seated0, REPL_PAIRS, seated1];
        for (s, &count) in counts.iter().enumerate() {
            let mut prev: Option<Vec3> = None;
            for i in 0..count {
                let (bb, base) = repl_point(s, i, q);
                if let Some(p) = prev {
                    scene.lines.push(Line {
                        from: p,
                        to: bb,
                        color: COLOR_BACKBONE,
                        width: 0.3,
                        dashed: false,
                    });
                }
                prev = Some(bb);
                scene.spheres.push(Sphere {
                    center: bb,
                    radius: BACKBONE_RADIUS,
                    color: COLOR_BACKBONE,
                });
                scene.lines.push(Line {
                    from: bb,
                    to: base,
                    color: COLOR_BACKBONE,
                    width: 0.22,
                    dashed: false,
                });
                let letter = repl_letter(s, i);
                push_base(
                    &mut scene,
                    base,
                    letter,
                    base_color(letter),
                    true,
                    REPL_LETTER_SIZE,
                );
            }
        }

        // 氢键：双螺旋段连的是原来那条双链自己的两条老链（0 ↔ 2），
        // 摊平段没有氢键，配好之后连的是同一个子分子里的老链 ↔ 新链。
        if q < REPL_Q_HELIX_END {
            // 解开之前的最后一点时间里，氢键一根根断开。
            let alpha = 1.0 - ease(((q - (REPL_Q_HELIX_END - 0.05)) / 0.05).clamp(0.0, 1.0));
            for i in 0..REPL_PAIRS {
                let (_, old_base) = repl_point(REPL_STRAND_T, i, q);
                let (_, partner_base) = repl_point(REPL_STRAND_O, i, q);
                let bonds = bond_count(repl_letter(REPL_STRAND_T, i));
                draw_hydrogen_bonds(&mut scene, old_base, partner_base, bonds, alpha);
            }
        } else if q >= REPL_Q_FLAT_END {
            // 缩成 X 形时氢键淡出，让剪影看得清。
            let fade = if q >= REPL_Q_SPLIT_END {
                1.0 - ease(((q - REPL_Q_SPLIT_END) / (1.0 - REPL_Q_SPLIT_END)).clamp(0.0, 1.0))
            } else {
                1.0
            };
            for (d, seated) in [(0usize, seated0), (1usize, seated1)] {
                let old_strand = if d == 0 { REPL_STRAND_T } else { REPL_STRAND_O };
                let new_strand = if d == 0 {
                    REPL_STRAND_N1
                } else {
                    REPL_STRAND_N2
                };
                for i in 0..seated {
                    let (_, old_base) = repl_point(old_strand, i, q);
                    let (_, new_base) = repl_point(new_strand, i, q);
                    let bonds = bond_count(repl_letter(old_strand, i));
                    draw_hydrogen_bonds(&mut scene, old_base, new_base, bonds, fade);
                }
            }
        }

        // 等待行：还没配上的游离碱基在两条子分子之间的空隙里排队。
        if (REPL_Q_FLAT_END..REPL_Q_PAIR_END).contains(&q) {
            let (done, _, _) = repl_pairing(q);
            for k in 1..=3usize {
                let e = done + k;
                if e >= REPL_PAIRS * 2 {
                    break;
                }
                let (d, i) = (e % 2, e / 2);
                let s = if d == 0 {
                    REPL_STRAND_N1
                } else {
                    REPL_STRAND_N2
                };
                let letter = repl_letter(s, i);
                let pos = Vec3::new(REPL_POOL_X + (k as f32 - 1.0) * 0.9, 0.0, REPL_POOL_Z);
                scene.spheres.push(Sphere {
                    center: pos,
                    radius: BASE_RADIUS * 0.7,
                    color: Rgba::with_alpha(
                        base_color(letter).r,
                        base_color(letter).g,
                        base_color(letter).b,
                        150,
                    ),
                });
            }
        }

        // 正在飞向自己位置的碱基。
        if let Some((d, i, flight)) = flying {
            let s = if d == 0 {
                REPL_STRAND_N1
            } else {
                REPL_STRAND_N2
            };
            let (_, target) = repl_point(s, i, q);
            let start = Vec3::new(REPL_POOL_X, 0.0, REPL_POOL_Z);
            let letter = repl_letter(s, i);
            push_base(
                &mut scene,
                start + (target - start) * flight,
                letter,
                base_color(letter),
                true,
                REPL_LETTER_SIZE,
            );
        }

        // 透明锚点：框住内容并把上方的阶段标签纳入画面（分链 / X 段按实际内容取景）。
        let content_z = (q >= REPL_Q_PAIR_END).then(|| repl_content_z_bounds(&scene));
        let label_z = push_repl_anchors(&mut scene, q, content_z);

        let phase_text = repl_phase_text(q);
        scene.labels.push(Label {
            at: Vec3::new(0.0, 0.0, label_z),
            text: phase_text,
            color: Rgba::with_alpha(148, 163, 184, 235),
            size: REPL_PHASE_LABEL_SIZE,
        });

        InsetScene {
            title: "DNA 半保留复制 (semi-conservative replication)".to_owned(),
            caption: "老链做模板，A 配 T、C 配 G，一条变两条".to_owned(),
            scene,
        }
    }
}

impl Simulation for MitosisSim {
    fn metadata(&self) -> SimMetadata {
        METADATA
    }

    fn initial_view(&self) -> Option<CameraPreset> {
        Some(CameraPreset {
            yaw: 0.16,
            pitch: 0.14,
            distance: 64.0,
            target: Vec3::new(0.0, 0.0, 0.0),
        })
    }

    fn param_set(&self) -> &ParamSet {
        &self.params
    }

    fn param_set_mut(&mut self) -> &mut ParamSet {
        &mut self.params
    }

    fn reset(&mut self, seed: u64) {
        self.rng = SimRng::from_seed(seed);
        self.time = 0.0;
        self.sample_timer = 0.0;
        self.cycle_time = 0.0;
        self.round = 0;
        self.history.clear();
        self.history.push_back([0.0, 1.0]);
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
        if self.round < MAX_ROUNDS {
            self.cycle_time += dt;
            while self.cycle_time + 1e-9 >= ROUND_SECONDS && self.round < MAX_ROUNDS {
                self.cycle_time = (self.cycle_time - ROUND_SECONDS).max(0.0);
                self.round += 1;
            }
            if self.round >= MAX_ROUNDS {
                self.cycle_time = 0.0;
            }
        }
        self.record_history(dt);
    }

    fn output(&self) -> SimOutput {
        let mut scene = Scene3D::default();
        self.emit_cell_layers(&mut scene, self.round);
        let cells = self.cells();
        let stage = self.stage_label();
        let readouts = vec![
            Readout {
                label: "细胞数 (cell count)".to_owned(),
                value: format!("{cells} 个"),
            },
            Readout {
                label: "分裂轮数 (rounds)".to_owned(),
                value: format!("{} / {MAX_ROUNDS} 轮", self.round),
            },
            Readout {
                label: "当前阶段 (current stage)".to_owned(),
                value: stage.to_owned(),
            },
            Readout {
                label: "模拟时间 (simulation time)".to_owned(),
                value: format!("{:.1} s", self.time),
            },
        ];
        let chart = Chart {
            title: "细胞数量随时间变化 (cell count over time)".to_owned(),
            x_label: "时间 (s)".to_owned(),
            y_label: "细胞数".to_owned(),
            series: vec![Series {
                name: "细胞数 (cell count)".to_owned(),
                color: COLOR_CHART,
                points: self.history.iter().map(|s| [s[0], s[1]]).collect(),
                dashed: false,
            }],
            reference_lines: vec![ReferenceLine {
                y: TARGET_CELLS as f64,
                label: "目标 256 (target)".to_owned(),
                color: COLOR_TARGET_LINE,
            }],
            y_range: Some((0.0, 280.0)),
        };
        // 复制期特写小窗：DNA 半保留复制（分裂期主画面已经说清楚了）。
        // 故事时钟就是复制期内的周期时间：每轮从 q=0 完整演到 q=1，
        // 不循环、不跨轮累积；复制期结束（p=0.5，中期开始）小窗隐藏。
        let inset = if self.in_replication_stage() {
            let q = (self.cycle_time / INSET_STORY_SECONDS) as f32;
            Some(self.emit_replication_inset(q))
        } else {
            None
        };
        SimOutput {
            scene,
            inset,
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

    fn make_sim(seed: u64) -> MitosisSim {
        let mut sim = MitosisSim::new();
        sim.reset(seed);
        sim
    }

    fn run(sim: &mut MitosisSim, seconds: f64) {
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
    fn initial_state_is_one_cell_in_interphase() {
        let sim = make_sim(42);
        assert_eq!(sim.metadata().id, "mitosis");
        assert_eq!(sim.metadata().subject, Subject::Biology);
        assert_eq!(sim.metadata().branch, "细胞分裂 (Cell Division)");
        assert_eq!(sim.cells(), 1);
        assert_eq!(sim.round, 0);
        let output = sim.output();
        assert_eq!(output.readouts.len(), 4);
        assert_eq!(readout(&output, "细胞数 (cell count)"), "1 个");
        assert_eq!(readout(&output, "分裂轮数 (rounds)"), "0 / 8 轮");
        assert!(readout(&output, "当前阶段 (current stage)").contains("间期"));
        let chart = output.chart.as_ref().expect("chart");
        assert_eq!(chart.series.len(), 1);
        assert_eq!(chart.y_range, Some((0.0, 280.0)));
        assert_eq!(chart.reference_lines.len(), 1);
        assert_eq!(chart.reference_lines[0].y, 256.0);
        assert!(!output.scene.spheres.is_empty());
        assert!(!output.scene.lines.is_empty());
    }

    #[test]
    fn stages_appear_in_order_within_a_cycle() {
        let mut sim = make_sim(1);
        // 一轮两段：复制期 10 s（p = 0.5·t/10 → 0..0.5，间期 <0.35、前期 <0.50），
        // 分裂期 3.2 s（p = 0.5 + 0.5·(t−10)/3.2 → 0.5..1.0，中期 <0.62、后期 <0.80、其余是末期）。
        // 取每段相位中段对应的时刻（复制期 t = 20·p；分裂期 t = 10 + 6.4·(p−0.5)）。
        let stages = [
            (3.0_f64, "间期"), // p = 0.15
            (8.5, "前期"),     // p = 0.425
            (10.4, "中期"),    // p = 0.5625
            (11.4, "后期"),    // p = 0.71875
            (12.5, "末期"),    // p = 0.890625
        ];
        for (target, expected) in stages {
            let elapsed = sim.time;
            run(&mut sim, target - elapsed);
            let stage = readout(&sim.output(), "当前阶段 (current stage)").to_owned();
            assert!(stage.contains(expected), "at t={target}: {stage}");
        }
    }

    #[test]
    fn eight_rounds_double_cells_to_256_and_stop() {
        let mut sim = make_sim(7);
        let mut last_cells = sim.cells();
        for round in 1..=MAX_ROUNDS {
            run(&mut sim, ROUND_SECONDS);
            assert_eq!(sim.round, round);
            assert_eq!(sim.cells(), 1 << round);
            assert!(sim.cells() == last_cells * 2);
            last_cells = sim.cells();
            let output = sim.output();
            assert_eq!(
                readout(&output, "细胞数 (cell count)"),
                format!("{} 个", 1 << round)
            );
        }
        assert!((sim.time - 8.0 * ROUND_SECONDS).abs() < 1e-6);
        assert_eq!(sim.cells(), 256);
        let output = sim.output();
        assert_eq!(readout(&output, "细胞数 (cell count)"), "256 个");
        assert_eq!(readout(&output, "分裂轮数 (rounds)"), "8 / 8 轮");
        assert!(readout(&output, "当前阶段 (current stage)").contains("分裂完成"));
        // Further running keeps 256 cells and stays bounded.
        run(&mut sim, 4.0);
        assert_eq!(sim.cells(), 256);
        assert_eq!(readout(&sim.output(), "细胞数 (cell count)"), "256 个");
        assert!(sim.time.is_finite());
        assert!(output.scene.spheres.iter().all(|s| s.center.is_finite()));
        assert!(
            output
                .scene
                .lines
                .iter()
                .all(|l| l.from.is_finite() && l.to.is_finite())
        );
    }

    #[test]
    fn grid_geometry_alternates_splits_and_stays_in_field() {
        assert_eq!(grid_dims(0), (1, 1));
        assert_eq!(grid_dims(1), (2, 1));
        assert_eq!(grid_dims(2), (2, 2));
        assert_eq!(grid_dims(3), (4, 2));
        assert_eq!(grid_dims(4), (4, 4));
        assert_eq!(grid_dims(5), (8, 4));
        assert_eq!(grid_dims(6), (8, 8));
        assert_eq!(grid_dims(7), (16, 8));
        assert_eq!(grid_dims(8), (16, 16));
        for round in 0..=MAX_ROUNDS {
            let (cols, rows) = grid_dims(round);
            assert_eq!(cols * rows, 1 << round);
            let radius = cell_radius(round);
            assert!(radius > 0.8 && radius <= 9.0);
            let (sx, sz) = grid_spacing(round);
            // Neighbouring cells never overlap in the centred grid.
            assert!(2.0 * radius <= sx * 1.001 && 2.0 * radius <= sz * 1.001);
            for ix in 0..cols {
                for iz in 0..rows {
                    let (x, z) = cell_center(round, ix, iz);
                    assert!(x.abs() + radius <= FIELD_SPAN * 0.55);
                    assert!(z.abs() + radius <= FIELD_SPAN * 0.55);
                }
            }
        }
    }

    /// 线段到原点的最短距离。
    fn distance_to_origin(from: Vec3, to: Vec3) -> f32 {
        let d = to - from;
        let len2 = d.length_squared();
        if len2 <= 1e-9 {
            return from.length();
        }
        let t = (-from.dot(d) / len2).clamp(0.0, 1.0);
        (from + d * t).length()
    }

    /// 把模拟停在特写故事的进度 q（0..1）上：故事时钟就是复制期内的 cycle_time。
    fn sim_at_inset_q(seed: u64, q: f32) -> MitosisSim {
        let mut sim = make_sim(seed);
        sim.cycle_time = q as f64 * INSET_STORY_SECONDS; // 复制期：特写可见
        sim
    }

    /// 特写里唯一的多字符标签：阶段说明文字。
    fn phase_label(scene: &Scene3D) -> &Label {
        scene
            .labels
            .iter()
            .find(|l| l.text.chars().count() > 1)
            .expect("阶段标签")
    }

    /// 特写里的碱基球（半径 = BASE_RADIUS）。
    fn base_spheres(scene: &Scene3D) -> Vec<Vec3> {
        scene
            .spheres
            .iter()
            .filter(|s| s.radius > 0.9)
            .map(|s| s.center)
            .collect()
    }

    /// 特写里还在等待的游离碱基（半径 = BASE_RADIUS * 0.7）。
    fn waiting_spheres(scene: &Scene3D) -> Vec<&Sphere> {
        scene
            .spheres
            .iter()
            .filter(|s| (s.radius - BASE_RADIUS * 0.7).abs() < 1e-3)
            .collect()
    }

    /// 特写里的内容球：排除半径 0.01、alpha 0 的透明取景锚点。
    fn content_spheres(scene: &Scene3D) -> Vec<&Sphere> {
        scene
            .spheres
            .iter()
            .filter(|s| s.radius > 0.02 && s.color.a != 0)
            .collect()
    }

    /// 估算阶段标签在屏幕上的宽度（像素）。
    ///
    /// sci-sims 不依赖 egui，无法在这里量字体；按字符类别取保守上界
    /// （CJK 1.0×字号、空格 0.3×、ASCII 0.58×）。实测内置字体 8 px 时
    /// 最宽文案约 110 px，本估算约 117 px，比真实文字框更严格。
    fn label_text_width(text: &str, size: f32) -> f32 {
        text.chars()
            .map(|ch| {
                if ch as u32 > 0x2E80 {
                    size
                } else if ch == ' ' {
                    0.3 * size
                } else {
                    0.58 * size
                }
            })
            .sum()
    }

    /// 点到轴对齐矩形（中心、半宽、半高）的距离；点在矩形内时为 0。
    fn point_rect_distance(px: f32, py: f32, cx: f32, cy: f32, hw: f32, hh: f32) -> f32 {
        let dx = ((px - cx).abs() - hw).max(0.0);
        let dy = ((py - cy).abs() - hh).max(0.0);
        dx.hypot(dy)
    }

    /// 点到线段的距离。
    fn point_segment_distance(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
        let vx = bx - ax;
        let vy = by - ay;
        let len2 = vx * vx + vy * vy;
        let t = if len2 <= 1e-12 {
            0.0
        } else {
            (((px - ax) * vx + (py - ay) * vy) / len2).clamp(0.0, 1.0)
        };
        (px - (ax + vx * t)).hypot(py - (ay + vy * t))
    }

    /// 线段是否与轴对齐矩形相交（Liang–Barsky 裁剪）。
    fn segment_hits_rect(a: (f32, f32), b: (f32, f32), cx: f32, cy: f32, hw: f32, hh: f32) -> bool {
        let (xmin, xmax) = (cx - hw, cx + hw);
        let (ymin, ymax) = (cy - hh, cy + hh);
        let dx = b.0 - a.0;
        let dy = b.1 - a.1;
        let p = [-dx, dx, -dy, dy];
        let q = [a.0 - xmin, xmax - a.0, a.1 - ymin, ymax - a.1];
        let mut t0 = 0.0_f32;
        let mut t1 = 1.0_f32;
        for i in 0..4 {
            if p[i].abs() < 1e-9 {
                if q[i] < 0.0 {
                    return false;
                }
            } else {
                let r = q[i] / p[i];
                if p[i] < 0.0 {
                    if r > t1 {
                        return false;
                    }
                    if r > t0 {
                        t0 = r;
                    }
                } else {
                    if r < t0 {
                        return false;
                    }
                    if r < t1 {
                        t1 = r;
                    }
                }
            }
        }
        t0 <= t1
    }

    /// 线段（含端点）到轴对齐矩形的最小距离；相交时为 0。
    fn segment_rect_distance(
        a: (f32, f32),
        b: (f32, f32),
        cx: f32,
        cy: f32,
        hw: f32,
        hh: f32,
    ) -> f32 {
        if segment_hits_rect(a, b, cx, cy, hw, hh) {
            return 0.0;
        }
        let mut min = point_rect_distance(a.0, a.1, cx, cy, hw, hh)
            .min(point_rect_distance(b.0, b.1, cx, cy, hw, hh));
        for (px, py) in [
            (cx - hw, cy - hh),
            (cx + hw, cy - hh),
            (cx - hw, cy + hh),
            (cx + hw, cy + hh),
        ] {
            min = min.min(point_segment_distance(px, py, a.0, a.1, b.0, b.1));
        }
        min
    }

    // ---- 小窗投影模型（复刻 sci-viz 与 sci-app，用户看到的就是这个） ----

    /// 小窗窗口 → 里面 3D 场景区的像素大小。
    ///
    /// `sci-app/src/simulation.rs` 的 `inset_rect` 给出 180×120 ~ 230×190 的窗口，
    /// `sci-viz/src/inset.rs` 的 `paint_inset` 再从窗口里扣掉标题（30 px）、
    /// 说明（28 px）和左右各 10 px 的边框。
    fn inset_scene_rect(window: (f32, f32)) -> (f32, f32) {
        (window.0 - 20.0, window.1 - 58.0)
    }

    /// 场景的包围球（复刻 `sci-viz::camera::scene_bounds`）。
    fn scene_bounds(scene: &Scene3D) -> Option<(Vec3, f32)> {
        let mut min = Vec3::new(f32::INFINITY, f32::INFINITY, f32::INFINITY);
        let mut max = Vec3::new(f32::NEG_INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY);
        let mut any = false;
        let mut include = |point: Vec3, pad: f32| {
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
        };
        for sphere in &scene.spheres {
            include(sphere.center, sphere.radius.max(0.0));
        }
        for line in &scene.lines {
            include(line.from, 0.0);
            include(line.to, 0.0);
        }
        if !any {
            return None;
        }
        let center = (min + max) * 0.5;
        let mut radius = 0.5_f32;
        for sphere in &scene.spheres {
            radius = radius.max((sphere.center - center).length() + sphere.radius.max(0.0));
        }
        for line in &scene.lines {
            radius = radius
                .max((line.from - center).length())
                .max((line.to - center).length());
        }
        Some((center, radius))
    }

    /// 取景相机（复刻 `sci-viz::Camera3D::framing_scene`，用默认的 yaw/pitch/fov）。
    const CAM_YAW: f32 = 0.6;
    const CAM_PITCH: f32 = 0.22;
    const CAM_FOV_Y: f32 = 0.25 * std::f32::consts::PI;

    fn framing_camera(scene: &Scene3D) -> (Vec3, f32) {
        let (center, radius) = scene_bounds(scene).expect("特写场景应该有内容");
        let distance = radius / (CAM_FOV_Y * 0.5).sin() * 1.04;
        (center, distance)
    }

    /// 世界坐标 → 屏幕像素（复刻 `sci-viz::Camera3D::project`），返回 (x, y, 深度)。
    fn project(point: Vec3, viewport: (f32, f32), target: Vec3, distance: f32) -> (f32, f32, f32) {
        let (sin_yaw, cos_yaw) = CAM_YAW.sin_cos();
        let (sin_pitch, cos_pitch) = CAM_PITCH.sin_cos();
        let back = Vec3::new(cos_pitch * sin_yaw, -cos_pitch * cos_yaw, sin_pitch);
        let eye = target + back * distance;
        let forward = back * -1.0;
        let right = forward
            .cross(Vec3::new(0.0, 0.0, 1.0))
            .normalized_or(Vec3::new(1.0, 0.0, 0.0));
        let up = right.cross(forward).normalized_or(Vec3::new(0.0, 0.0, 1.0));
        let relative = point - eye;
        let depth = relative.dot(forward);
        let focal = (viewport.1 * 0.5) / (CAM_FOV_Y * 0.5).tan();
        (
            viewport.0 * 0.5 + focal * relative.dot(right) / depth,
            viewport.1 * 0.5 - focal * relative.dot(up) / depth,
            depth,
        )
    }

    /// 该深度上 1 Å 等于多少像素。
    fn pixels_per_world(viewport: (f32, f32), depth: f32) -> f32 {
        (viewport.1 * 0.5) / (CAM_FOV_Y * 0.5).tan() / depth
    }

    #[test]
    fn inset_present_only_during_replication_stage() {
        let mut sim = make_sim(3);
        // 复制期（t = 0.5 s，p = 0.025）：特写小窗在，标题与说明钉死。
        sim.cycle_time = 0.5;
        let output = sim.output();
        let inset = output.inset.as_ref().expect("replication-stage inset");
        assert_eq!(
            inset.title,
            "DNA 半保留复制 (semi-conservative replication)"
        );
        assert_eq!(inset.caption, "老链做模板，A 配 T、C 配 G，一条变两条");
        assert!(!inset.scene.spheres.is_empty());
        assert!(!inset.scene.lines.is_empty());
        // 前期（t = 8.0 s，p = 0.40）也能看到：故事要看得完。
        sim.cycle_time = 8.0;
        assert!(sim.output().inset.is_some(), "前期也应该看得到特写");
        // t = 10.0 s（p = 0.50，中期开始）起进入分裂期，没有特写，主画面自己说清楚阶段。
        sim.cycle_time = 10.0;
        assert!(sim.output().inset.is_none());
        sim.cycle_time = 10.4;
        assert!(sim.output().inset.is_none());
        sim.cycle_time = 12.5;
        assert!(sim.output().inset.is_none());
        sim.cycle_time = 13.0;
        assert!(sim.output().inset.is_none());
    }

    #[test]
    fn replication_inset_pairs_bases_progressively() {
        // 摊平但还没配对：没有氢键线。
        let sim = sim_at_inset_q(5, 0.3);
        let flat = sim.output().inset.expect("inset").scene;
        assert_eq!(flat.lines.iter().filter(|l| l.dashed).count(), 0);
        // 配对中：氢键线变多，但还没配满。
        let sim = sim_at_inset_q(5, 0.7);
        let pairing = sim.output().inset.expect("inset").scene;
        let partial = pairing.lines.iter().filter(|l| l.dashed).count();
        // 满配：两个子分子（各 6 对）＝ 2 × (3 个 A–T × 2 + 3 个 C–G × 3) = 30 条氢键。
        let full: usize = REPL_TEMPLATE.iter().map(|b| bond_count(b)).sum::<usize>() * 2;
        assert_eq!(full, 30);
        assert!(partial > 0, "配对中应该已经有氢键：{partial}");
        assert!(partial < full, "还没配满：{partial} < {full}");
        // 配满：每对碱基的氢键都画出来了。
        let sim = sim_at_inset_q(5, 0.8);
        let done = sim.output().inset.expect("inset").scene;
        assert_eq!(done.lines.iter().filter(|l| l.dashed).count(), full);
        // 循环末端：缩成 X 形染色体剪影——四条臂在中心交叉，四个尖端落在四个对角。
        let sim = sim_at_inset_q(5, 0.999);
        let x_scene = sim.output().inset.expect("inset").scene;
        let crossing = x_scene
            .lines
            .iter()
            .filter(|l| distance_to_origin(l.from, l.to) < 2.5)
            .count();
        assert!(crossing >= 4, "X 的四条臂应该在中心交叉：{crossing}");
        let mut quadrants = std::collections::HashSet::new();
        for sphere in &x_scene.spheres {
            if sphere.radius < 0.2 {
                continue; // 取景锚点不算剪影的一部分
            }
            let d = sphere.center.x.hypot(sphere.center.z);
            if d > 10.5 {
                quadrants.insert((
                    sphere.center.x.signum() as i32,
                    sphere.center.z.signum() as i32,
                ));
            }
        }
        assert_eq!(
            quadrants.len(),
            4,
            "X 的四个尖端应落在四个对角：{quadrants:?}"
        );
    }

    #[test]
    fn replication_inset_helix_draws_one_duplex_with_two_separate_strands() {
        // 双螺旋段：只有原来那一条双链（两条老链），12 个碱基球各占各的位置。
        let sim = sim_at_inset_q(5, 0.1);
        let scene = sim.output().inset.expect("inset").scene;
        let bases = base_spheres(&scene);
        assert_eq!(bases.len(), 12, "双螺旋段应该是 6 对 × 2 条链");
        for i in 0..bases.len() {
            for j in i + 1..bases.len() {
                let d = (bases[i] - bases[j]).length();
                assert!(
                    d > 1.0,
                    "两个碱基球画在了同一个位置：{i} vs {j}（距离 {d}）"
                );
            }
        }
        // 字母也各占各的位置（不会两个不同的字母叠在一起）。
        let letters: Vec<&Label> = scene
            .labels
            .iter()
            .filter(|l| l.text.chars().count() == 1)
            .collect();
        assert_eq!(letters.len(), 12);
        for i in 0..letters.len() {
            for j in i + 1..letters.len() {
                let d = (letters[i].at - letters[j].at).length();
                assert!(
                    d > 1.0,
                    "两个碱基字母叠在了一起：{} vs {}",
                    letters[i].text,
                    letters[j].text
                );
            }
        }
        // 两条老链分居螺旋的两个相对角位置（不是同一个点）。
        let (_, base_t) = repl_point(REPL_STRAND_T, 0, 0.1);
        let (_, base_o) = repl_point(REPL_STRAND_O, 0, 0.1);
        assert!((base_t - base_o).length() > 2.0);
    }

    #[test]
    fn replication_inset_daughters_never_coincide() {
        // 配对/分开阶段：两个子分子离得很远。
        for &q in &[0.4_f32, 0.6, 0.7, 0.85] {
            let (_, t) = repl_point(REPL_STRAND_T, 0, q);
            let (_, o) = repl_point(REPL_STRAND_O, 0, q);
            assert!((t - o).length() > 10.0, "q={q}: 两个子分子离得太近");
        }
        // X 形阶段：两条姐妹染色单体交叉但不重合，同一条染色单体里的两条链也不重合。
        for &q in &[0.9_f32, 0.95, 0.999] {
            let (_, t) = repl_point(REPL_STRAND_T, 0, q);
            let (_, o) = repl_point(REPL_STRAND_O, 0, q);
            let (_, n1) = repl_point(REPL_STRAND_N1, 0, q);
            assert!((t - o).length() > 1.0, "q={q}: 两条姐妹染色单体重合了");
            assert!((t - n1).length() > 1.0, "q={q}: 染色单体里的两条链重合了");
        }
    }

    #[test]
    fn replication_inset_hydrogen_bonds_stay_inside_one_duplex() {
        // 双螺旋段：氢键连的是原来那条双链自己的两条老链，键长正常（不是 0）。
        let sim = sim_at_inset_q(5, 0.1);
        let scene = sim.output().inset.expect("inset").scene;
        let dashes: Vec<&Line> = scene.lines.iter().filter(|l| l.dashed).collect();
        assert_eq!(dashes.len(), 15, "双螺旋段应该画满 6 对的 15 条氢键");
        for l in &dashes {
            let len = (l.from - l.to).length();
            assert!(len > 0.9 && len < 1.4, "氢键长度不对：{len}");
        }
        // 每条氢键的两端分别落在两条老链上（同一个双螺旋分子里）。
        for i in 0..REPL_PAIRS {
            let (_, t) = repl_point(REPL_STRAND_T, i, 0.1);
            let (_, o) = repl_point(REPL_STRAND_O, i, 0.1);
            let on_t = dashes
                .iter()
                .filter(|l| (l.from - t).length() < 1.0 || (l.to - t).length() < 1.0)
                .count();
            let on_o = dashes
                .iter()
                .filter(|l| (l.from - o).length() < 1.0 || (l.to - o).length() < 1.0)
                .count();
            assert!(on_t > 0 && on_o > 0, "槽位 {i} 的氢键没有连在两条老链之间");
        }
        // 摊平段没有氢键。
        let sim = sim_at_inset_q(5, 0.25);
        let flat = sim.output().inset.expect("inset").scene;
        assert_eq!(
            flat.lines.iter().filter(|l| l.dashed).count(),
            0,
            "摊平段不应该有氢键"
        );
        // 配对段：氢键只连同一个子分子里的老链 ↔ 新链。
        let sim = sim_at_inset_q(5, 0.7);
        let pairing = sim.output().inset.expect("inset").scene;
        let mut count = 0;
        for l in pairing.lines.iter().filter(|l| l.dashed) {
            count += 1;
            let len = (l.from - l.to).length();
            assert!((len - 1.08).abs() < 0.06, "配对段氢键长度不对：{len}");
            let same_band =
                (l.from.z > -10.0 && l.to.z > -10.0) || (l.from.z < -10.0 && l.to.z < -10.0);
            assert!(
                same_band,
                "氢键连到了另一个子分子上：{} {}",
                l.from.z, l.to.z
            );
        }
        assert!(count > 0, "配对中应该已经有氢键");
    }

    #[test]
    fn replication_inset_story_runs_on_its_own_clock() {
        // 五段故事在复制期的 10 秒内走完：阶段标签随 cycle_time 推进。
        for (t, expected) in [
            (1.0_f64, "双螺旋"),
            (3.0, "解旋"),
            (6.0, "配对中"),
            (8.4, "一条变两条"),
            (9.6, "X 形染色体"),
        ] {
            let mut sim = make_sim(9);
            sim.cycle_time = t;
            let inset = sim.output().inset.expect("inset");
            let label = phase_label(&inset.scene);
            assert!(label.text.contains(expected), "t={t}: {}", label.text);
        }
        // 复制期结束（10 s，p = 0.5）故事演完、小窗消失；下一轮从 q=0 重新开始。
        let mut complete = make_sim(9);
        complete.cycle_time = INSET_STORY_SECONDS;
        assert!(complete.output().inset.is_none());
        let mut next = make_sim(9);
        run(&mut next, ROUND_SECONDS);
        assert_eq!(next.round, 1);
        let fresh = make_sim(9);
        assert_eq!(
            next.output().inset,
            fresh.output().inset,
            "下一轮复制期应该从 q=0 重新演一遍"
        );
    }

    #[test]
    fn replication_inset_story_clock_advances_only_while_the_inset_is_visible() {
        // 故事时钟就是复制期内的周期时间：每轮从 q=0 演到 q=1，
        // 分裂期小窗隐藏，下一轮重新从 q=0 开始（不接着上轮讲）。
        let mut sim = make_sim(17);
        let mut last_round = sim.round;
        let mut last_q: Option<f32> = None;
        let mut rounds_seen = 0;
        let mut replication_steps = 0usize;
        let mut division_steps = 0usize;
        let steps = ((3.0 * ROUND_SECONDS) / 0.05).ceil() as usize;
        for _ in 0..steps {
            sim.step(0.05);
            if sim.round != last_round {
                assert_eq!(sim.round, last_round + 1);
                last_q = None; // 跨轮：故事从 q=0 重新开始
                last_round = sim.round;
                rounds_seen += 1;
            }
            let q = (sim.cycle_time / INSET_STORY_SECONDS) as f32;
            let output = sim.output();
            if sim.cycle_time < INSET_STORY_SECONDS && sim.round < MAX_ROUNDS {
                replication_steps += 1;
                let inset = output.inset.as_ref().expect("复制期特写在场");
                let shown = phase_label(&inset.scene);
                // 画面上显示的阶段必须就是复制期时间走到的那一段。
                assert!(
                    shown.text.contains(repl_phase_text(q)),
                    "复制期 {:.2} s（q={q:.4}）时画面显示的是「{}」，应该是「{}」",
                    sim.cycle_time,
                    shown.text,
                    repl_phase_text(q)
                );
                if let Some(prev) = last_q {
                    assert!(q >= prev, "同一轮复制期内故事相位倒退了：{prev} → {q}");
                }
                // 故事在复制期内单调走向 q=1（不会像旧版那样 10 s 就循环）。
                assert!(q < 1.0, "复制期内故事还没走完：q={q}");
                last_q = Some(q);
            } else {
                division_steps += 1;
                assert!(
                    output.inset.is_none(),
                    "分裂期不应该有特写：cycle_time={}",
                    sim.cycle_time
                );
            }
        }
        assert!(rounds_seen >= 2, "应该跨过两轮边界：{rounds_seen}");
        assert!(replication_steps > 0 && division_steps > 0);

        // 复制期最后一刻 q 接近 1；故事完整演完的边界就是 p=0.5（中期开始）。
        let mut edge = make_sim(17);
        edge.cycle_time = INSET_STORY_SECONDS - 1e-6;
        assert!(edge.output().inset.is_some());
        assert!((edge.phase_progress() - 0.5).abs() < 1e-6);
        assert!(edge.phase_progress() < 0.5);
        edge.cycle_time = INSET_STORY_SECONDS;
        assert!(edge.output().inset.is_none());
        assert!((edge.phase_progress() - 0.5).abs() < 1e-6);
    }

    #[test]
    fn anaphase_starts_only_after_replication_story_completes() {
        // 用户需求：主画面要等子窗口里 DNA 复制演完，才有丝拉开姐妹染色单体。
        // 一轮 = 复制期 10 s（子窗口从头演完故事）+ 分裂期 3.2 s；后期（p≥0.62）只能发生在
        // 复制期结束后，且那时特写已经隐藏。
        const REPLICATION_SECONDS: f64 = 10.0;
        const ROUND: f64 = 13.2;

        // 1) 逐 0.05 s 走两轮多一点，跨过轮次边界；任何时刻都检查门控。
        let mut sim = make_sim(29);
        let mut last_round = sim.round;
        let mut boundaries = 0usize;
        let mut anaphase_rounds = std::collections::HashSet::new();
        let steps = ((2.0 * ROUND + 1.0) / 0.05).ceil() as usize;
        for _ in 0..steps {
            sim.step(0.05);
            if sim.round != last_round {
                assert_eq!(sim.round, last_round + 1, "一轮只应该推进一轮");
                assert!(
                    sim.cycle_time <= 0.05 + 1e-9,
                    "跨轮后新一轮应该从复制期开头重新开始：cycle_time={}",
                    sim.cycle_time
                );
                boundaries += 1;
                last_round = sim.round;
            }
            let p = sim.phase_progress();
            let output = sim.output();
            if p >= 0.62 {
                // 后期（p≥0.62）：复制期 10 s 已经走完，特写隐藏。
                assert!(
                    sim.cycle_time >= REPLICATION_SECONDS,
                    "后期开始时复制期还没结束：round={} cycle_time={} p={}",
                    sim.round,
                    sim.cycle_time,
                    p
                );
                assert!(
                    output.inset.is_none(),
                    "后期不应该再显示 DNA 复制特写：round={} cycle_time={}",
                    sim.round,
                    sim.cycle_time
                );
                anaphase_rounds.insert(sim.round);
            }
            if sim.cycle_time < REPLICATION_SECONDS && sim.round < MAX_ROUNDS {
                // 复制期：特写在场，故事 q = cycle_time / 10 < 1，主画面还没到 p=0.5。
                let inset = output.inset.as_ref().expect("复制期内特写必须在场");
                let q = (sim.cycle_time / INSET_STORY_SECONDS) as f32;
                assert!(q < 1.0, "复制期内故事还没演完：q={q}");
                assert!(
                    (p - 0.5 * q).abs() < 1e-6,
                    "复制期相位映射不对：p={p} q={q}"
                );
                let shown = phase_label(&inset.scene);
                assert!(
                    shown.text.contains(repl_phase_text(q)),
                    "cycle_time={} 时画面显示「{}」，应该是「{}」",
                    sim.cycle_time,
                    shown.text,
                    repl_phase_text(q)
                );
                assert!(p < 0.62, "复制期内不可能到后期：p={p}");
            } else if sim.round < MAX_ROUNDS {
                // 分裂期：特写隐藏，p≥0.5。
                assert!(output.inset.is_none(), "分裂期不应该有特写");
                assert!(
                    (0.5 - 1e-6..=1.0).contains(&p),
                    "分裂期相位应该在 0.5..1：p={p}"
                );
            }
        }
        assert!(boundaries >= 2, "应该跨过至少两个轮次边界：{boundaries}");
        assert!(
            anaphase_rounds.len() >= 2,
            "两轮里都应该出现过后期的时刻：{anaphase_rounds:?}"
        );

        // 2) 复制期刚结束前（cycle_time 略小于 10 s）：p<0.5、特写仍在、q<1 且已接近 1。
        let mut edge = make_sim(29);
        edge.cycle_time = REPLICATION_SECONDS - 1e-3;
        let p = edge.phase_progress();
        let output = edge.output();
        assert!(p < 0.5, "复制期末尾主画面还没到中期：p={p}");
        let inset = output.inset.as_ref().expect("复制期刚结束前特写还在");
        let q = (edge.cycle_time / INSET_STORY_SECONDS) as f32;
        assert!(
            q < 1.0 && q > 0.999,
            "复制期刚结束前故事应接近但未走完：q={q}"
        );
        let shown = phase_label(&inset.scene);
        assert!(
            shown.text.contains("X 形染色体"),
            "故事末尾应该已经缩成 X 形染色体：{}",
            shown.text
        );
        assert!(repl_phase_text(q).contains("X 形染色体"));

        // 3) 轮次边界正好在 13.2 s：263 步（13.15 s）仍在第 0 轮分裂期末，下一秒跨入第 1 轮。
        let mut boundary = make_sim(29);
        for _ in 0..263 {
            boundary.step(0.05);
        }
        assert_eq!(boundary.round, 0, "13.15 s 还没到一轮边界");
        assert!(boundary.cycle_time >= REPLICATION_SECONDS);
        assert!(boundary.output().inset.is_none());
        boundary.step(0.05);
        assert_eq!(boundary.round, 1, "13.2 s 应该跨入下一轮");
        assert!(
            boundary.cycle_time < 0.05 + 1e-9,
            "新一轮从 t=0 重新计时：{}",
            boundary.cycle_time
        );

        // 4) 8 轮在 105.6 s 完成（每轮 13.2 s）。
        let mut full = make_sim(29);
        let mut elapsed = 0.0_f64;
        for round in 1..=MAX_ROUNDS {
            for _ in 0..264 {
                full.step(0.05);
            }
            elapsed += 0.05 * 264.0;
            assert_eq!(
                full.round,
                round,
                "第 {round} 轮应该在 {} s 结束",
                13.2 * round as f64
            );
            assert_eq!(full.cells(), 1 << round);
        }
        assert_eq!(full.cells(), 256);
        assert!((elapsed - 105.6).abs() < 1e-9);
        assert!(
            (full.time - 105.6).abs() < 1e-6,
            "8 轮总时长应为 105.6 s：{}",
            full.time
        );
    }

    #[test]
    fn mitosis_pace_is_slowed_down() {
        // 一轮 13.2 秒 = 复制期 10 秒（子窗口完整演一遍 DNA 复制）+ 分裂期 3.2 秒。
        assert_eq!(INSET_STORY_SECONDS, 10.0);
        assert_eq!(DIVISION_SECONDS, 3.2);
        assert_eq!(ROUND_SECONDS, 13.2);
        assert_eq!(ROUND_SECONDS, INSET_STORY_SECONDS + DIVISION_SECONDS);
        let mut sim = make_sim(23);
        sim.step(0.05);
        assert!(
            (sim.cycle_time - 0.05).abs() < 1e-9,
            "周期时间应该按 ROUND_SECONDS 走：{}",
            sim.cycle_time
        );
        // 复制期内 p = 0.5 · t / 10。
        let expected = 0.5 * 0.05 / INSET_STORY_SECONDS;
        assert!((sim.phase_progress() - expected as f32).abs() < 1e-6);
        // 走完一整轮周期才进到下一轮。
        run(&mut sim, ROUND_SECONDS);
        assert_eq!(sim.round, 1);
    }

    /// 某个进度 q 上，一对碱基的两个字母在屏幕上的最小间距（像素）。
    ///
    /// 双螺旋段看同一条双链的两条老链（0↔2）；配对段与 X 段看每个子分子里
    /// 老链 ↔ 新链（0↔1、2↔3）。
    fn pair_pixel_gap(q: f32, window: (f32, f32)) -> f32 {
        let sim = sim_at_inset_q(5, q);
        let scene = sim.output().inset.expect("inset").scene;
        let (target, distance) = framing_camera(&scene);
        let viewport = inset_scene_rect(window);
        let pairs: &[(usize, usize)] = if q < REPL_Q_HELIX_END {
            &[(REPL_STRAND_T, REPL_STRAND_O)]
        } else {
            &[
                (REPL_STRAND_T, REPL_STRAND_N1),
                (REPL_STRAND_O, REPL_STRAND_N2),
            ]
        };
        let mut min = f32::INFINITY;
        for &(old, new) in pairs {
            for i in 0..REPL_PAIRS {
                let (_, a) = repl_point(old, i, q);
                let (_, b) = repl_point(new, i, q);
                let pa = project(a, viewport, target, distance);
                let pb = project(b, viewport, target, distance);
                min = min.min((pa.0 - pb.0).hypot(pa.1 - pb.1));
            }
        }
        min
    }

    #[test]
    fn replication_inset_letters_of_a_base_pair_are_separated_on_screen() {
        // 一对碱基的两个字母在屏幕上必须分得开（间距不小于字高），否则小窗里
        // 就是一团两色的球、两个字母叠在一起。三档小窗都要成立：
        // 参考窗 230×190 与默认应用窗口约 199×157 要 ≥1.2×字号；
        // 最小窗 180×120 余量小一些，但也不能叠字（≥1.0×字号）。
        let windows = [
            (230.0_f32, 190.0_f32, 1.2_f32),
            (199.0, 157.0, 1.2),
            (180.0, 120.0, 1.0),
        ];
        // 双螺旋段和配对段整个相位里都可能转到/排到最难的姿态：逐点扫一遍。
        let helix: Vec<f32> = (0..20).map(|k| 0.01 + 0.18 * k as f32 / 19.0).collect();
        let pairing: Vec<f32> = (0..20).map(|k| 0.40 + 0.39 * k as f32 / 19.0).collect();
        // X 形剪影在相位末尾定型。
        let x: Vec<f32> = vec![0.98, 0.99, 0.999];
        for (phase, probes) in [
            ("双螺旋 (helix)", helix),
            ("配对 (pairing)", pairing),
            ("X 形 (chromosome)", x),
        ] {
            for &(w, h, scale) in &windows {
                let threshold = scale * REPL_LETTER_SIZE;
                for &q in &probes {
                    let gap = pair_pixel_gap(q, (w, h));
                    assert!(
                        gap >= threshold,
                        "{phase} q={q:.3} 在 {w}×{h} 小窗里两个字母只隔 {gap:.2} px，\
                         需要 ≥{threshold:.2} px（{scale}×字号 {} px）",
                        REPL_LETTER_SIZE
                    );
                }
            }
        }
    }

    #[test]
    fn replication_inset_phase_label_clears_the_waiting_row() {
        // 阶段标签在最小的小窗里也不能压住等待行，而且不能掉出画面。
        let sim = sim_at_inset_q(5, 0.6);
        let scene = sim.output().inset.expect("inset").scene;
        let label = phase_label(&scene);
        let waiting = waiting_spheres(&scene);
        assert!(!waiting.is_empty(), "配对阶段应该有等待行");
        for window in [(230.0, 190.0), (180.0, 120.0)] {
            let viewport = inset_scene_rect(window);
            let (target, distance) = framing_camera(&scene);
            let lp = project(label.at, viewport, target, distance);
            assert!(
                lp.1 + label.size * 0.5 <= viewport.1,
                "{window:?}: 阶段标签掉出画面（文字下沿 {}，场景高 {}）",
                lp.1 + label.size * 0.5,
                viewport.1
            );
            let mut min = f32::INFINITY;
            for sphere in &waiting {
                let sp = project(sphere.center, viewport, target, distance);
                let radius_px = sphere.radius * pixels_per_world(viewport, sp.2);
                min = min.min((lp.0 - sp.0).hypot(lp.1 - sp.1) - radius_px);
            }
            assert!(
                min >= label.size * 0.5,
                "{window:?}: 阶段标签压住了等待行（只隔 {min} px，字高一半 {} px）",
                label.size * 0.5
            );
        }
    }

    #[test]
    fn replication_inset_phase_label_never_touches_molecules() {
        // 阶段标签必须始终落在分子投影之外（三档窗口、整段故事 q∈[0,1)，
        // 含 helix→摊平、摊平→配对、配对→分链、分链→X 的过渡时刻），
        // 并在画面内留出余量。比标签更靠近相机的球/线按深度会排在标签之后
        // 绘制，所以它们也必须和文字框保持间隙，不能盖住文字。
        let windows = [(230.0_f32, 190.0_f32), (199.0, 157.0), (180.0, 120.0)];
        const MIN_CLEARANCE: f32 = 1.5;
        const MIN_NEAR_CLEARANCE: f32 = 2.0;
        const MIN_FRAME_MARGIN: f32 = 2.0;
        // 全故事按 0.0025 步长扫一遍，再补上 round-3 复审点名的重叠时点与相位边界。
        let mut probes: Vec<f32> = (0..=400).map(|k| (k as f32 * 0.0025).min(0.9999)).collect();
        probes.extend([
            0.059, 0.065, 0.199, 0.1999, 0.335, 0.346, 0.382, 0.399, 0.3999, 0.524, 0.591, 0.6,
            0.799, 0.7999, 0.817, 0.826, 0.85, 0.8999, 0.9, 0.92, 0.93, 0.95, 0.999, 0.9999,
        ]);
        probes.sort_by(|a, b| a.total_cmp(b));
        probes.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
        for &q in &probes {
            let sim = sim_at_inset_q(5, q);
            let scene = sim.output().inset.expect("interphase inset").scene;
            let label = phase_label(&scene);
            let half_w = label_text_width(label.text, label.size) * 0.5;
            let half_h = label.size * 0.5;
            let content = content_spheres(&scene);
            let (target, distance) = framing_camera(&scene);
            for &(w, h) in &windows {
                let viewport = inset_scene_rect((w, h));
                let lp = project(label.at, viewport, target, distance);
                assert!(
                    lp.0 - half_w >= MIN_FRAME_MARGIN
                        && lp.0 + half_w <= viewport.0 - MIN_FRAME_MARGIN
                        && lp.1 - half_h >= MIN_FRAME_MARGIN
                        && lp.1 + half_h <= viewport.1 - MIN_FRAME_MARGIN,
                    "{w}×{h} q={q:.4}: 阶段标签出框或贴边（中心 ({:.2}, {:.2})，宽 {:.1}，半高 {half_h:.1}，场景 {:.0}×{:.0}）",
                    lp.0,
                    lp.1,
                    half_w * 2.0,
                    viewport.0,
                    viewport.1
                );
                for sphere in &content {
                    let sp = project(sphere.center, viewport, target, distance);
                    let radius_px =
                        (sphere.radius * pixels_per_world(viewport, sp.2)).clamp(0.05, 400.0);
                    let dx = ((sp.0 - lp.0).abs() - half_w).max(0.0);
                    let dy = ((sp.1 - lp.1).abs() - half_h).max(0.0);
                    let gap = dx.hypot(dy) - radius_px;
                    assert!(
                        gap >= MIN_CLEARANCE,
                        "{w}×{h} q={q:.4}: 阶段标签压住/贴近内容球（间隙 {gap:.2} px，需 ≥{MIN_CLEARANCE}；球心 ({:.2}, {:.2}) r={radius_px:.2}，深度 {:.1} vs 标签 {:.1}）",
                        sp.0,
                        sp.1,
                        sp.2,
                        lp.2
                    );
                    if sp.2 <= lp.2 {
                        assert!(
                            gap >= MIN_NEAR_CLEARANCE,
                            "{w}×{h} q={q:.4}: 比标签更近的球会按深度盖住文字（间隙 {gap:.2} px，需 ≥{MIN_NEAR_CLEARANCE}）"
                        );
                    }
                }
                for line in &scene.lines {
                    let a = project(line.from, viewport, target, distance);
                    let b = project(line.to, viewport, target, distance);
                    let scale =
                        (pixels_per_world(viewport, a.2) + pixels_per_world(viewport, b.2)) * 0.5;
                    let width_px = (line.width.clamp(0.005, 4.0) * scale).clamp(0.5, 24.0);
                    let gap =
                        segment_rect_distance((a.0, a.1), (b.0, b.1), lp.0, lp.1, half_w, half_h)
                            - width_px * 0.5;
                    assert!(
                        gap >= MIN_CLEARANCE,
                        "{w}×{h} q={q:.4}: 阶段标签压住/贴近内容线（间隙 {gap:.2} px，需 ≥{MIN_CLEARANCE}；深度 {:.1} vs 标签 {:.1}）",
                        (a.2 + b.2) * 0.5,
                        lp.2
                    );
                    if (a.2 + b.2) * 0.5 <= lp.2 {
                        assert!(
                            gap >= MIN_NEAR_CLEARANCE,
                            "{w}×{h} q={q:.4}: 比标签更近的线会按深度盖住文字（间隙 {gap:.2} px，需 ≥{MIN_NEAR_CLEARANCE}）"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn replication_inset_is_deterministic() {
        // 两个独立的模拟实例走一样的步数 → 输出（包含特写小窗）完全一致。
        let mut a = make_sim(11);
        let mut b = make_sim(11);
        for _ in 0..20 {
            a.step(0.05);
            b.step(0.05);
        }
        let out_a = a.output();
        let out_b = b.output();
        assert!(out_a.inset.is_some(), "这段时间里特写应该在场");
        assert_eq!(out_a, out_b);
        assert_eq!(out_a.inset, out_b.inset);
        assert_eq!(
            out_a.inset.as_ref().expect("inset").scene.spheres.len(),
            out_b.inset.as_ref().expect("inset").scene.spheres.len()
        );
    }

    #[test]
    fn reset_restores_one_cell_and_simulation_is_deterministic() {
        let mut a = make_sim(1234);
        let mut b = make_sim(1234);
        // 跑够两轮周期（时间按 ROUND_SECONDS 换算，节奏放慢不用改这里）。
        run(&mut a, 2.0 * ROUND_SECONDS);
        run(&mut b, 2.0 * ROUND_SECONDS);
        assert_eq!(a.output(), b.output());
        assert!(a.cells() >= 4);
        a.reset(1234);
        let fresh = make_sim(1234);
        assert_eq!(a.output(), fresh.output());
        assert_eq!(a.cells(), 1);
        assert_eq!(a.round, 0);
        assert_eq!(a.cycle_time, 0.0);
        // Non-finite dt is ignored.
        let before = a.time;
        a.step(f64::NAN);
        a.step(f64::INFINITY);
        a.step(-1.0);
        assert_eq!(a.time, before);
    }
}
