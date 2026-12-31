//! Shared DNA semi-conservative replication inset.
//!
//! Used by both the mitosis simulation (interphase inset) and the DNA base
//! pairing simulation's "play replication" button. One 10-second story runs
//! through the five stages: double helix -> unzipping into a flat ladder ->
//! free bases pairing one by one -> one duplex becomes two -> X-shaped
//! chromosome silhouette (the two daughter DNAs sit on opposite sides of the
//! X and never cross each other).

use sci_core::{InsetScene, Label, Line, Rgba, Scene3D, Sphere, Vec3};

use super::basepair::{
    BACKBONE_RADIUS, BASE_INNER_Z, BASE_RADIUS, COLOR_BACKBONE, HELIX_BASE_RADIUS, HELIX_RADIUS,
    OLD_SLIDE, TWIST, base_color, bond_count, complement_letter, draw_hydrogen_bonds, push_base,
};

/// 五段故事走一遍的时长（秒）。
pub(crate) const REPLICATION_STORY_SECONDS: f64 = 10.0;
/// 特写里的碱基对数。
///
/// 小窗只有 180–230 px 宽，对数太多的话一对碱基的两个字母会糊成一个球；
/// 6 对（3 个 A–T + 3 个 C–G）刚好排得开，氢键化学仍然等比例。
pub(crate) const REPLICATION_PAIRS: usize = 6;
/// 缺省模板序列（输入为空或没有合法碱基时使用）。
pub(crate) const REPLICATION_DEFAULT_SEQ: &str = "ATGCAT";

/// 特写里的四条链：0 = 老链 T、1 = 新链 N1（子分子 1）；2 = 老链 O、3 = 新链 N2（子分子 2）。
///
/// 复制前那条双螺旋 = 两条老链（0 与 2）；复制后两个子分子 = (老链 0, 新链 N1) 与 (老链 O, 新链 N2)。
pub(crate) const REPL_STRAND_T: usize = 0;
pub(crate) const REPL_STRAND_N1: usize = 1;
pub(crate) const REPL_STRAND_O: usize = 2;
pub(crate) const REPL_STRAND_N2: usize = 3;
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
const REPL_X_STRAND_OFFSET: f32 = 2.0;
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
pub(crate) const REPL_LETTER_SIZE: f32 = 4.0;
/// 特写循环里五个阶段的分界（q 进度）。
pub(crate) const REPL_Q_HELIX_END: f32 = 0.2;
const REPL_Q_FLAT_END: f32 = 0.4;
const REPL_Q_PAIR_END: f32 = 0.8;
const REPL_Q_SPLIT_END: f32 = 0.9;
/// 每格配对时间里，飞行的比例（剩下的时间用来「坐稳」生成氢键）。
const REPL_SEAT_FRAC: f32 = 0.7;

/// 把任意输入规范成特写模板：取合法碱基字母 A/T/C/G 的前 6 个，
/// 不足 6 个循环补齐；空或全非法时回退到缺省序列。
pub(crate) fn replication_sequence(sequence: &str) -> String {
    let valid: Vec<char> = sequence
        .chars()
        .filter(|&ch| matches!(ch, 'A' | 'T' | 'C' | 'G'))
        .take(REPLICATION_PAIRS)
        .collect();
    if valid.is_empty() {
        return REPLICATION_DEFAULT_SEQ.to_owned();
    }
    (0..REPLICATION_PAIRS)
        .map(|i| valid[i % valid.len()])
        .collect()
}

/// 复制特写场景。`visible_time` 是已累积的可见时间（秒），每 10 s 循环一圈。
pub(crate) fn build_replication_inset(visible_time: f64, sequence: &str) -> InsetScene {
    let q = (visible_time / REPLICATION_STORY_SECONDS).rem_euclid(1.0) as f32;
    let seq = replication_sequence(sequence);
    let template: [&'static str; REPLICATION_PAIRS] =
        std::array::from_fn(|i| match seq.as_bytes()[i] {
            b'A' => "A",
            b'T' => "T",
            b'C' => "C",
            _ => "G",
        });
    emit_replication_inset(q, &template)
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// 特写里第 i 个碱基对的 x 坐标。
fn repl_slot_x(i: usize) -> f32 {
    (i as f32 - (REPLICATION_PAIRS as f32 - 1.0) * 0.5) * REPL_SLOT_SPACING
}

/// 链 `s` 在第 `i` 位的碱基字母（老链是模板，新链是互补链）。
fn repl_letter(template: &[&'static str; REPLICATION_PAIRS], s: usize, i: usize) -> &'static str {
    let base = template[i];
    match s {
        REPL_STRAND_T | REPL_STRAND_N2 => base,
        _ => complement_letter(base),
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
/// 两条子代 DNA 各占 X 的一侧（左：左上+左下两条臂；右：右上+右下两条臂），
/// 在中心附近留出空隙——两条新的 DNA 不会互相交叉。
/// 同一个子分子的两条链横向错开一点，读起来才是一条双链的染色单体。
fn repl_x_target(d: usize, s: usize, i: usize) -> Vec3 {
    let (tip_a, tip_b) = if d == 0 {
        (
            Vec3::new(-REPL_X_ARM, 0.0, REPL_X_ARM),
            Vec3::new(-REPL_X_ARM, 0.0, -REPL_X_ARM),
        )
    } else {
        (
            Vec3::new(REPL_X_ARM, 0.0, REPL_X_ARM),
            Vec3::new(REPL_X_ARM, 0.0, -REPL_X_ARM),
        )
    };
    let half = REPLICATION_PAIRS / 2;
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
pub(crate) fn repl_point(s: usize, i: usize, q: f32) -> (Vec3, Vec3) {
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
pub(crate) fn repl_phase_text(q: f32) -> &'static str {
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
    let events = REPLICATION_PAIRS * 2;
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

/// 复制期特写小窗：DNA 半保留复制完整演一遍。
///
/// `q` 是特写故事进度（0..1）：双螺旋 -> 解开摊平 -> 游离碱基逐个配对 ->
/// 两条新链分开 -> 缩成 X 形染色体剪影。
fn emit_replication_inset(q: f32, template: &[&'static str; REPLICATION_PAIRS]) -> InsetScene {
    let mut scene = Scene3D::default();

    let (seated0, seated1, flying) = repl_pairing(q);
    // 老链永远画满 12 位，新链只画已经配上的部分。
    let counts = [REPLICATION_PAIRS, seated0, REPLICATION_PAIRS, seated1];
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
            let letter = repl_letter(template, s, i);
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
        for i in 0..REPLICATION_PAIRS {
            let (_, old_base) = repl_point(REPL_STRAND_T, i, q);
            let (_, partner_base) = repl_point(REPL_STRAND_O, i, q);
            let bonds = bond_count(repl_letter(template, REPL_STRAND_T, i));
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
                let bonds = bond_count(repl_letter(template, old_strand, i));
                draw_hydrogen_bonds(&mut scene, old_base, new_base, bonds, fade);
            }
        }
    }

    // 等待行：还没配上的游离碱基在两条子分子之间的空隙里排队。
    if (REPL_Q_FLAT_END..REPL_Q_PAIR_END).contains(&q) {
        let (done, _, _) = repl_pairing(q);
        for k in 1..=3usize {
            let e = done + k;
            if e >= REPLICATION_PAIRS * 2 {
                break;
            }
            let (d, i) = (e % 2, e / 2);
            let s = if d == 0 {
                REPL_STRAND_N1
            } else {
                REPL_STRAND_N2
            };
            let letter = repl_letter(template, s, i);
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
        let letter = repl_letter(template, s, i);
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

#[cfg(test)]
mod tests {
    use super::*;

    fn phase_label(scene: &Scene3D) -> &Label {
        scene
            .labels
            .iter()
            .find(|l| l.text.chars().count() > 1)
            .expect("阶段标签")
    }

    fn scene_bounds(scene: &Scene3D) -> Option<(Vec3, f32)> {
        let mut min = Vec3::new(f32::INFINITY, f32::INFINITY, f32::INFINITY);
        let mut max = Vec3::new(f32::NEG_INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY);
        let mut any = false;
        let mut include = |point: Vec3, pad: f32| {
            if point.is_finite() && pad.is_finite() && pad >= 0.0 {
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
            }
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

    #[test]
    fn replication_sequence_takes_first_six_pairs_and_pads() {
        assert_eq!(replication_sequence("ATGCATGG"), "ATGCAT");
        assert_eq!(replication_sequence("ATG"), "ATGATG");
        assert_eq!(replication_sequence(""), "ATGCAT");
        assert_eq!(replication_sequence("xyz"), "ATGCAT");
        assert_eq!(replication_sequence("AT?GC"), "ATGCAT");
        assert_eq!(replication_sequence("CCCCCC"), "CCCCCC");
    }

    #[test]
    fn replication_inset_has_stable_bounds_across_phases() {
        // 五段相位各取一个代表点：包围球必须存在、有限，取景半径在合理范围内，
        // 而且只由几何决定、与模板字母无关（换一段序列取景不变）。
        for q in [0.1_f64, 0.3, 0.6, 0.85, 0.95] {
            let inset = build_replication_inset(q * REPLICATION_STORY_SECONDS, "ATGCAT");
            let (center, radius) = scene_bounds(&inset.scene).expect("特写场景应该有内容");
            assert!(center.x.is_finite() && center.y.is_finite() && center.z.is_finite());
            assert!(
                radius.is_finite() && (5.0..25.0).contains(&radius),
                "q={q}: {radius}"
            );
            let other = build_replication_inset(q * REPLICATION_STORY_SECONDS, "GGGGGG");
            let (other_center, other_radius) =
                scene_bounds(&other.scene).expect("特写场景应该有内容");
            assert!(
                (center - other_center).length() < 1e-4,
                "q={q}: 序列改变了取景中心"
            );
            assert!(
                (radius - other_radius).abs() < 1e-4,
                "q={q}: 序列改变了取景半径：{radius} vs {other_radius}"
            );
        }
        // 配对段用固定包络：游离碱基逐个出现、坐稳、氢键渐增时，取景完全不变。
        let (first_center, first_radius) = {
            let inset = build_replication_inset(0.40 * REPLICATION_STORY_SECONDS, "ATGCAT");
            scene_bounds(&inset.scene).expect("配对段应该有内容")
        };
        for k in 1..=19 {
            let q = 0.40 + 0.38 * k as f64 / 19.0;
            let inset = build_replication_inset(q * REPLICATION_STORY_SECONDS, "ATGCAT");
            let (center, radius) = scene_bounds(&inset.scene).expect("配对段应该有内容");
            assert!(
                (center - first_center).length() < 1e-3,
                "q={q}: 配对段取景中心抖动"
            );
            assert!(
                (radius - first_radius).abs() < 1e-3,
                "q={q}: 配对段取景半径抖动：{first_radius} vs {radius}"
            );
        }
        // 双螺旋段：取景中心稳定，半径只随螺旋缓慢转动小幅变化。
        let (helix_center, helix_radius) = {
            let inset = build_replication_inset(0.05 * REPLICATION_STORY_SECONDS, "ATGCAT");
            scene_bounds(&inset.scene).expect("双螺旋段应该有内容")
        };
        for q in [0.01_f64, 0.10, 0.18] {
            let inset = build_replication_inset(q * REPLICATION_STORY_SECONDS, "ATGCAT");
            let (center, radius) = scene_bounds(&inset.scene).expect("双螺旋段应该有内容");
            assert!(
                (center - helix_center).length() < 1e-3,
                "q={q}: 双螺旋取景中心漂移"
            );
            assert!(
                (radius - helix_radius).abs() < 0.5,
                "q={q}: 双螺旋取景半径跳变：{helix_radius} vs {radius}"
            );
        }
    }

    #[test]
    fn replication_story_phase_advances_with_visible_time() {
        for (t, expected) in [
            (0.0_f64, "双螺旋"),
            (2.5, "解旋"),
            (5.0, "配对中"),
            (8.5, "一条变两条"),
            (9.5, "X 形染色体"),
            (10.0, "双螺旋"),
            (15.0, "配对中"),
        ] {
            let inset = build_replication_inset(t, "ATGCAT");
            let label = phase_label(&inset.scene);
            assert!(label.text.contains(expected), "t={t}: {}", label.text);
        }
        assert_eq!(
            build_replication_inset(10.0, "ATGCAT"),
            build_replication_inset(0.0, "ATGCAT")
        );
        assert_eq!(
            build_replication_inset(15.0, "ATGCAT"),
            build_replication_inset(5.0, "ATGCAT")
        );
    }
}
