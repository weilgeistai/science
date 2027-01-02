//! Main 3D scene of the metals & rusting simulation.
//!
//! [`add_scene`] is a pure function of the model state: it draws the lattice
//! as atom spheres (rust = recolored iron, stainless passivation film = teal
//! surface), the faint unit-cell wireframes, the six-atom legend, the O₂/H₂O
//! molecules drifting towards the nearest surface point and, during an acid
//! window, three falling citric-acid droplets. Everything is driven
//! deterministically by `sim.time` — no random number generator.

use crate::metals::{
    AtomKind, BLOCK_BASE_Z, LatticeAtom, Material, MetalRustSim, PASSIVATION_SECS, cell_dims,
    is_surface,
};
use sci_core::{Label, Line, Rgba, Scene3D, Shadow, Sphere, Vec3};

// ---- 钉死配色（plan Task 2 Interfaces） ----
/// 铁原子（未锈）：灰黑金属色。
pub const COLOR_FE: Rgba = Rgba::rgb(70, 72, 80);
/// 铁锈（Fe₂O₃）：红棕色。
pub const COLOR_FE_RUST: Rgba = Rgba::rgb(178, 74, 58);
/// 碳素钢的间隙碳：深灰。
pub const COLOR_C: Rgba = Rgba::rgb(33, 37, 41);
/// 不锈钢的铬：蓝。
pub const COLOR_CR: Rgba = Rgba::rgb(120, 170, 220);
/// 不锈钢的镍：银白。
pub const COLOR_NI: Rgba = Rgba::rgb(205, 210, 218);
/// 氧（漂浮分子与图例）：蓝（与水的三态一致）。
pub const COLOR_O: Rgba = Rgba::rgb(96, 165, 250);
/// 氢（漂浮分子与图例）：白。
pub const COLOR_H: Rgba = Rgba::rgb(241, 245, 249);
/// 氯（盐酸 HCl、FeCl₃ 里的 Cl）：绿。
pub const COLOR_CL: Rgba = Rgba::rgb(34, 197, 94);
/// FeCl₃（氯化铁，黄褐色溶液）里的 Fe。
pub const COLOR_FECL3: Rgba = Rgba::rgb(202, 138, 4);
/// 不锈钢钝化膜（Cr₂O₃）：淡蓝绿。
pub const COLOR_FILM: Rgba = Rgba::rgb(110, 190, 180);
/// 晶胞线框：很淡的石板灰（alpha 30，不喧宾夺主）。
pub const COLOR_LATTICE_LINE: Rgba = Rgba::with_alpha(100, 116, 139, 30);
/// 图例文字。
pub const COLOR_LABEL: Rgba = Rgba::rgb(30, 41, 59);
/// 主画面里 HCl 分子球的半径与 H–Cl 键长。
const ACID_CL_RADIUS: f32 = 0.42;
const ACID_H_RADIUS: f32 = 0.26;
const ACID_HCL_BOND: f32 = 0.72;
const ACID_HCL_BOND_WIDTH: f32 = 0.09;
const COLOR_ACID_HCL_BOND: Rgba = Rgba::rgb(148, 163, 184);

// ---- 钉死尺寸 ----
/// 金属原子（Fe/Cr/Ni，锈也只变色不改半径）。
pub const RADIUS_ATOM: f32 = 0.55;
/// 间隙碳原子。
pub const RADIUS_CARBON: f32 = 0.28;
/// 漂浮分子里的氧。
pub const RADIUS_O: f32 = 0.30;
/// 漂浮分子里的氢。
pub const RADIUS_H: f32 = 0.18;
/// 盐酸 / FeCl₃ 里的氯。
pub const RADIUS_CL: f32 = 0.30;
/// 表面生成的 Fe₂O₃ 分子里的氧原子半径（与漂浮 O₂/H₂O 的 O 区分）。
pub const RADIUS_RUST_O: f32 = 0.24;
/// Fe₂O₃ 分子中 Fe–O 键的线宽与颜色。
const RUST_BOND_WIDTH: f32 = 0.05;
pub const COLOR_RUST_BOND: Rgba = Rgba::rgb(150, 78, 62);
/// 每对锈色 Fe 周围 3 个 O 相对两 Fe 中点的偏移。
const RUST_O_OFFSETS: [(f32, f32, f32); 3] =
    [(0.0, 0.0, 1.05), (-0.85, 0.0, 0.05), (0.85, 0.0, 0.05)];
/// 晶胞线框线宽。
pub const WIRE_WIDTH: f32 = 0.06;
/// 图例小球。
pub const RADIUS_LEGEND: f32 = 0.40;
/// 图例球所在 x（球与文字分开 4.0）。
pub const LEGEND_BALL_X: f32 = -28.0;
/// 图例文字锚点 x。
pub const LEGEND_LABEL_X: f32 = -24.0;
/// 图例文字字号。
pub const LEGEND_SIZE: f32 = 13.0;
/// 图例六行（颜色、钉死文案、钉死 z 行高）；按 plan 不画分隔线。
const LEGEND_ROWS: [(Rgba, &str, f32); 7] = [
    (COLOR_FE, "Fe 铁", 24.0),
    (COLOR_C, "C 碳", 21.8),
    (COLOR_CR, "Cr 铬", 19.6),
    (COLOR_NI, "Ni 镍", 17.4),
    (COLOR_O, "O 氧", 15.2),
    (COLOR_H, "H 氢", 13.0),
    (COLOR_CL, "Cl 氯", 10.8),
];

// ---- 漂浮分子 ----
/// 漂浮的 O₂ 分子数。
const DRIFT_O2_COUNT: usize = 6;
/// 漂浮的 H₂O 分子数。
const DRIFT_WATER_COUNT: usize = 4;
const DRIFT_COUNT: usize = DRIFT_O2_COUNT + DRIFT_WATER_COUNT;
/// 漂向表面的匀速（u/s）。
const DRIFT_SPEED: f64 = 1.5;
/// 出生点 x/y 范围（块上方 ±6）。
const SPAWN_XY: f64 = 6.0;
/// 出生点 z 范围。
const SPAWN_Z_MIN: f64 = 9.0;
const SPAWN_Z_MAX: f64 = 13.0;
/// 进入表面 0.4 内淡出并重生。
const DRIFT_STOP: f64 = 0.4;
/// 淡出时长。
const FADE_SECS: f64 = 0.5;
/// O₂ 两球中心距。
const O2_SPACING: f32 = 0.6;
/// H₂O 两个氢相对 O 的横向偏移（球心距要够大，白氢才看得见）。
const WATER_H_X: f32 = 0.30;
/// H₂O 两个氢相对 O 的竖向偏移（与 [`WATER_H_X`] 合起来球心距 ≈ 0.34）。
const WATER_H_Z: f32 = 0.16;
/// 不锈钢成膜后分子停在膜上方的高度。
const FILM_HOVER: f64 = 0.6;
/// 悬停盘旋半径。
const HOVER_ORBIT: f32 = 0.35;
/// 悬停盘旋角速度（rad/s，轻微）。
const HOVER_RATE: f64 = 1.2;
/// 盘旋半径的渐入时长（s；从 0 长到满，避免出现单帧跳变）。
const ORBIT_RAMP: f64 = 0.6;

// ---- 酸滴 ----
/// 酸窗口内的酸滴数。
const ACID_DROPLET_COUNT: usize = 3;
/// z 随 (time·3.0 + i) 循环。
const ACID_FALL_RATE: f64 = 3.0;
/// 一次下落的行程。
const ACID_FALL_RANGE: f64 = 4.0;
/// 起落点在块顶上方的高度。
const ACID_TOP_GAP: f64 = 4.3;
/// 酸滴半径。
/// 三颗酸滴的横向间距。
const ACID_X_SPACING: f64 = 2.5;

/// f64 场景坐标收进 f32 向量。
fn vec3(x: f64, y: f64, z: f64) -> Vec3 {
    Vec3::new(x as f32, y as f32, z as f32)
}

/// 块的 (半宽 x, 半宽 y, 顶面 z)。
fn block_bounds(material: Material) -> (f32, f32, f32) {
    let (a, [nx, ny, nz]) = cell_dims(material);
    (
        (nx as f64 * a / 2.0) as f32,
        (ny as f64 * a / 2.0) as f32,
        (BLOCK_BASE_Z + nz as f64 * a) as f32,
    )
}

/// 块表面上离 `pos` 最近的点（分子都从块顶上方出生：取顶面投影）。
fn nearest_surface(material: Material, pos: Vec3) -> Vec3 {
    let (hx, hy, top) = block_bounds(material);
    Vec3::new(pos.x.clamp(-hx, hx), pos.y.clamp(-hy, hy), top)
}

/// 一个晶格原子的球半径（只有间隙碳更小）。
fn radius_of(kind: AtomKind) -> f32 {
    if kind == AtomKind::Carbon {
        RADIUS_CARBON
    } else {
        RADIUS_ATOM
    }
}

/// 一个晶格原子的显示颜色：生锈 = 变红棕（原子守恒，只变色）；
/// 不锈钢成膜后表面原子被钝化膜整体染色（膜上不出现锈色）。
fn atom_color(sim: &MetalRustSim, atom: &LatticeAtom) -> Rgba {
    if sim.material == Material::Stainless
        && sim.film_progress >= PASSIVATION_SECS
        && is_surface(sim.material, atom)
    {
        return COLOR_FILM;
    }
    if atom.oxidized {
        return COLOR_FE_RUST;
    }
    match atom.kind {
        AtomKind::Iron => COLOR_FE,
        AtomKind::Carbon => COLOR_C,
        AtomKind::Chromium => COLOR_CR,
        AtomKind::Nickel => COLOR_NI,
    }
}

/// 每个晶格原子一个球。
fn push_lattice(sim: &MetalRustSim, scene: &mut Scene3D) {
    for atom in &sim.atoms {
        scene.spheres.push(Sphere {
            center: atom.pos,
            radius: radius_of(atom.kind),
            color: atom_color(sim, atom),
        });
    }
}

/// 每两个已氧化的表面 Fe 原子组成一个 Fe₂O₃ 分子：在它们周围画出 3 个蓝 O
/// 原子与 Fe–O 键（Fe 原子本身已是红棕色锈球），直观展示「铁 + 氧气 + 水
/// -> 三氧化二铁」的分子产物，而不只是把一个铁原子染红。
fn push_fe2o3_products(sim: &MetalRustSim, scene: &mut Scene3D) {
    let oxidized: Vec<Vec3> = sim
        .surface_order
        .iter()
        .filter_map(|&index| sim.atoms.get(index))
        .filter(|atom| atom.oxidized)
        .map(|atom| atom.pos)
        .collect();
    for (pair_index, pair) in oxidized.as_chunks::<2>().0.iter().enumerate() {
        let a = pair[0];
        let b = pair[1];
        let center = (a + b) * 0.5;
        // 轻微旋转让相邻的 Fe₂O₃ 分子姿态不同。
        let turn = pair_index as f32 * 0.55;
        let (sin_t, cos_t) = turn.sin_cos();
        for (ox, oy, oz) in RUST_O_OFFSETS {
            let offset = Vec3::new(ox * cos_t - oz * sin_t, oy, ox * sin_t + oz * cos_t);
            let oxygen = center + offset;
            scene.spheres.push(Sphere {
                center: oxygen,
                radius: RADIUS_RUST_O,
                color: COLOR_O,
            });
            let near_fe = if (oxygen - a).length() <= (oxygen - b).length() {
                a
            } else {
                b
            };
            scene.lines.push(Line {
                from: near_fe,
                to: oxygen,
                color: COLOR_RUST_BOND,
                width: RUST_BOND_WIDTH,
                dashed: false,
            });
        }
    }
}

/// 晶胞线框：只画**唯一**边（相邻胞共享的边只画一次）。
///
/// 逐胞画 12 条边会让内部格线叠 4 层（有效 alpha 4×30），内部明显比外框实。
/// 改成在角点网格上每条唯一边画一次：铁/钢 348 条、不锈钢 235 条。
fn push_cell_wireframes(sim: &MetalRustSim, scene: &mut Scene3D) {
    let (a, [nx, ny, nz]) = cell_dims(sim.material);
    let hx = nx as f64 * a / 2.0;
    let hy = ny as f64 * a / 2.0;
    let node = |i: usize, j: usize, k: usize| {
        vec3(
            i as f64 * a - hx,
            j as f64 * a - hy,
            k as f64 * a + BLOCK_BASE_Z,
        )
    };
    for i in 0..=nx {
        for j in 0..=ny {
            for k in 0..=nz {
                // 只画 +x / +y / +z 三个方向的边：每条唯一边恰好被画一次
                for (di, dj, dk) in [(1, 0, 0), (0, 1, 0), (0, 0, 1)] {
                    if i + di > nx || j + dj > ny || k + dk > nz {
                        continue;
                    }
                    scene.lines.push(Line {
                        from: node(i, j, k),
                        to: node(i + di, j + dj, k + dk),
                        color: COLOR_LATTICE_LINE,
                        width: WIRE_WIDTH,
                        dashed: false,
                    });
                }
            }
        }
    }
}

/// 左侧七原子图例（球与文字分开 4.0；按 plan 不画分隔线）。
fn push_legend(scene: &mut Scene3D) {
    for (color, text, z) in LEGEND_ROWS {
        scene.spheres.push(Sphere {
            center: Vec3::new(LEGEND_BALL_X, 0.0, z),
            radius: RADIUS_LEGEND,
            color,
        });
        scene.labels.push(Label {
            at: Vec3::new(LEGEND_LABEL_X, 0.0, z),
            text,
            color: COLOR_LABEL,
            size: LEGEND_SIZE,
        });
    }
}

/// 确定性 0..1 分数（黄金比例乘数拆散相近种子；无 rng）。
fn hash01(seed: u64) -> f64 {
    let mixed = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    (mixed >> 11) as f64 / (1u64 << 53) as f64
}

/// 第 `slot` 个分子第 `cycle` 次重生的出生点：块顶上方 x/y  in  ±6、z  in  [9, 13]。
fn drift_spawn(slot: usize, cycle: u64) -> Vec3 {
    let base = (slot as u64)
        .wrapping_mul(7)
        .wrapping_add(cycle.wrapping_mul(131));
    let x = (hash01(base.wrapping_add(1)) * 2.0 - 1.0) * SPAWN_XY;
    let y = (hash01(base.wrapping_add(2)) * 2.0 - 1.0) * SPAWN_XY;
    let z = SPAWN_Z_MIN + hash01(base.wrapping_add(3)) * (SPAWN_Z_MAX - SPAWN_Z_MIN);
    vec3(x, y, z)
}

/// 漂浮分子第 `slot` 个的（位置，半径缩放）——纯 `sim` 状态的确定性函数。
///
/// 铁单质 / 碳素钢：从块顶上方出生，以 [`DRIFT_SPEED`] 匀速飘向最近的表面点，
/// 进入表面 [`DRIFT_STOP`] 内原位淡出、下一周期在顶部重生（周期由出生位置
/// 决定，无 rng）。不锈钢：成膜前同样正常下漂，成膜后转为在膜面上方悬停
/// （见 [`film_drift`]）。
fn drift_molecule(sim: &MetalRustSim, slot: usize) -> (Vec3, f32) {
    if sim.material == Material::Stainless {
        return film_drift(sim, slot);
    }
    generic_drift(sim, slot, sim.time)
}

/// 通用下漂轨迹（时刻 `t` 处的位置与半径缩放）。
///
/// 从出生点以 [`DRIFT_SPEED`] 匀速飘向最近的表面点，进入表面 [`DRIFT_STOP`]
/// 内原位淡出到半径 0（完全看不见），下一周期在顶部从半径 0 淡入——重生
/// 两侧都不可见，所以瞬移不露痕迹。首周期（`cycle == 0`）在 t = 0 直接满
/// 尺寸出现。`t` 是绝对时刻（成膜后要从成膜瞬间的位置接着走，故把时刻做
/// 成参数）。
fn generic_drift(sim: &MetalRustSim, slot: usize, t: f64) -> (Vec3, f32) {
    let mut start = 0.0_f64;
    let mut cycle = 0_u64;
    let (spawn, surface, fly) = loop {
        let spawn = drift_spawn(slot, cycle);
        let surface = nearest_surface(sim.material, spawn);
        let fly = ((surface - spawn).length() as f64 - DRIFT_STOP).max(0.0) / DRIFT_SPEED;
        if t < start + fly + FADE_SECS {
            break (spawn, surface, fly);
        }
        start += fly + FADE_SECS;
        cycle += 1;
    };
    let t_in = t - start;
    let d0 = (surface - spawn).length() as f64;
    let fade_in = if cycle == 0 {
        1.0
    } else {
        (t_in / FADE_SECS).clamp(0.0, 1.0)
    };
    let fade_out = 1.0 - ((t_in - fly) / FADE_SECS).clamp(0.0, 1.0);
    let scale = fade_in.min(fade_out) as f32;
    if t_in <= fly {
        // 匀速漂向最近的表面点
        let pos = spawn + (surface - spawn) * ((DRIFT_SPEED * t_in / d0) as f32);
        (pos, scale)
    } else {
        // 进入表面 0.4 内：原位淡出到 0
        let stop = spawn + (surface - spawn) * ((fly * DRIFT_SPEED / d0) as f32);
        (stop, scale)
    }
}

/// 不锈钢分子：成膜前与其它材料一样正常下漂（到表面淡出重生）；成膜后
/// 从**成膜瞬间的位置**出发，以 [`DRIFT_SPEED`] 飘到膜面上方 [`FILM_HOVER`]
/// 处停住并轻微盘旋（不再淡出消失）。
///
/// 成膜后的轨迹以 `sim.time - PASSIVATION_SECS` 为基准，且起点就是成膜瞬间
/// 的位置 -> 成膜那一帧不会跳变（旧实现用绝对 `sim.time` 判「是否已过成膜
/// 时刻」，切到悬停分支时分子会跳 0.4–1.6 u）。
fn film_drift(sim: &MetalRustSim, slot: usize) -> (Vec3, f32) {
    let t_rel = sim.time - PASSIVATION_SECS;
    if t_rel < 0.0 {
        // 成膜前：正常下漂
        return generic_drift(sim, slot, sim.time);
    }
    let (at_film, film_scale) = generic_drift(sim, slot, PASSIVATION_SECS);
    let surface = nearest_surface(sim.material, at_film);
    let center = surface + Vec3::new(0.0, 0.0, FILM_HOVER as f32);
    let d = (center - at_film).length() as f64;
    let travel = d / DRIFT_SPEED;
    // 半径缩放从成膜瞬间的值渐入 1.0（淡出中的分子不会突然变大；
    // 到位分支也要继续沿用，否则 travel < FADE_SECS 时半径会跳到 1.0）
    let grow = (t_rel / FADE_SECS).clamp(0.0, 1.0) as f32;
    let scale = film_scale + (1.0 - film_scale) * grow;
    if t_rel < travel {
        // 匀速飘向膜面上方（从成膜瞬间的位置出发 -> 位置连续）
        let f = (DRIFT_SPEED * t_rel / d.max(1e-6)) as f32;
        let pos = at_film + (center - at_film) * f;
        (pos, scale)
    } else {
        // 已到位：轻微盘旋（盘旋半径从 0 渐入 -> 到位那一帧位置也不跳变）
        let ramp = ((t_rel - travel) / ORBIT_RAMP).clamp(0.0, 1.0) as f32;
        let theta = ((t_rel - travel) * HOVER_RATE + slot as f64 * 1.3) as f32;
        let offset = Vec3::new(
            theta.cos() * HOVER_ORBIT * ramp,
            theta.sin() * HOVER_ORBIT * ramp,
            0.0,
        );
        (center + offset, scale)
    }
}

/// 6 个 O₂（双蓝球距 0.6）+ 4 个 H₂O（一蓝两白）。
fn push_drift_molecules(sim: &MetalRustSim, scene: &mut Scene3D) {
    for slot in 0..DRIFT_COUNT {
        let (pos, scale) = drift_molecule(sim, slot);
        if slot < DRIFT_O2_COUNT {
            for sign in [-1.0_f32, 1.0] {
                scene.spheres.push(Sphere {
                    center: pos + Vec3::new(O2_SPACING / 2.0 * sign, 0.0, 0.0),
                    radius: RADIUS_O * scale,
                    color: COLOR_O,
                });
            }
        } else {
            scene.spheres.push(Sphere {
                center: pos,
                radius: RADIUS_O * scale,
                color: COLOR_O,
            });
            for sign in [-1.0_f32, 1.0] {
                scene.spheres.push(Sphere {
                    center: pos + Vec3::new(WATER_H_X * sign, 0.0, WATER_H_Z),
                    radius: RADIUS_H * scale,
                    color: COLOR_H,
                });
            }
        }
    }
}

/// 酸窗口内：3 个 HCl 分子（绿 Cl + 白 H + H–Cl 键）从块顶上方循环落下
/// （z 随 time·3.0 + i 循环）——盐酸的分子结构在主画面里也能看见。
fn push_acid_droplets(sim: &MetalRustSim, scene: &mut Scene3D) {
    let (_, _, top) = block_bounds(sim.material);
    for i in 0..ACID_DROPLET_COUNT {
        let phase = (sim.time * ACID_FALL_RATE + i as f64) % ACID_FALL_RANGE;
        let center = vec3(
            (i as f64 - 1.0) * ACID_X_SPACING,
            0.0,
            top as f64 + ACID_TOP_GAP - phase,
        );
        let h_offset = if i % 2 == 0 {
            Vec3::new(ACID_HCL_BOND, 0.0, 0.28)
        } else {
            Vec3::new(-ACID_HCL_BOND, 0.0, 0.28)
        };
        let hydrogen = center + h_offset;
        scene.spheres.push(Sphere {
            center,
            radius: ACID_CL_RADIUS,
            color: COLOR_CL,
        });
        scene.spheres.push(Sphere {
            center: hydrogen,
            radius: ACID_H_RADIUS,
            color: COLOR_H,
        });
        scene.lines.push(Line {
            from: center,
            to: hydrogen,
            color: COLOR_ACID_HCL_BOND,
            width: ACID_HCL_BOND_WIDTH,
            dashed: false,
        });
    }
}

/// 填充金属与生锈的主 3D 场景（纯读 `sim`，不修改模型状态）。
pub(crate) fn add_scene(sim: &MetalRustSim, scene: &mut Scene3D) {
    // Contact shadow under the crystal block resting on the ground plane.
    let (hx, hy, _top) = block_bounds(sim.material);
    scene.shadows.push(Shadow {
        center: Vec3::new(0.0, 0.0, 0.0),
        radius_x: hx * 1.05,
        radius_y: hy * 1.05,
        alpha: 90,
    });
    push_lattice(sim, scene);
    push_fe2o3_products(sim, scene);
    push_cell_wireframes(sim, scene);
    push_legend(scene);
    push_drift_molecules(sim, scene);
    if sim.acid_left > 0.0 {
        push_acid_droplets(sim, scene);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sci_core::Simulation;
    use std::collections::HashSet;

    /// 线框边的唯一键（端点量化到 1e-3 后排序，两端互换视为同一条边）。
    type EdgeKey = ([i64; 3], [i64; 3]);

    fn quantize(x: f64, y: f64, z: f64) -> [i64; 3] {
        [
            (x * 1000.0).round() as i64,
            (y * 1000.0).round() as i64,
            (z * 1000.0).round() as i64,
        ]
    }

    /// 无向边的唯一键。
    fn edge_key(from: Vec3, to: Vec3) -> EdgeKey {
        let (a, b) = (
            quantize(f64::from(from.x), f64::from(from.y), f64::from(from.z)),
            quantize(f64::from(to.x), f64::from(to.y), f64::from(to.z)),
        );
        if a <= b { (a, b) } else { (b, a) }
    }

    /// 晶胞 (i,j,k) 的 12 条边（独立于实现重算）。
    fn cell_edges(a: f64, hx: f64, hy: f64, i: usize, j: usize, k: usize) -> Vec<EdgeKey> {
        let x0 = i as f64 * a - hx;
        let y0 = j as f64 * a - hy;
        let z0 = k as f64 * a + BLOCK_BASE_Z;
        let mut edges = Vec::new();
        for (u, v) in [(0.0, 0.0), (0.0, a), (a, 0.0), (a, a)] {
            edges.push(edge_key(
                vec3(x0, y0 + u, z0 + v),
                vec3(x0 + a, y0 + u, z0 + v),
            ));
            edges.push(edge_key(
                vec3(x0 + u, y0, z0 + v),
                vec3(x0 + u, y0 + a, z0 + v),
            ));
            edges.push(edge_key(
                vec3(x0 + u, y0 + v, z0),
                vec3(x0 + u, y0 + v, z0 + a),
            ));
        }
        edges
    }

    /// 指定材料的模拟（走公开的材料切换路径）。
    fn sim_of(material: Material) -> MetalRustSim {
        let mut sim = MetalRustSim::new();
        sim.trigger_action(material.action_id()).expect("switch");
        sim
    }

    /// 以 0.05 s 步长推进 `step_count` 步。
    fn steps(sim: &mut MetalRustSim, step_count: usize) {
        for _ in 0..step_count {
            sim.step(0.05);
        }
    }

    /// 当前模型状态的场景快照。
    fn scene_of(sim: &MetalRustSim) -> Scene3D {
        let mut scene = Scene3D::default();
        add_scene(sim, &mut scene);
        scene
    }

    fn count_color_radius(scene: &Scene3D, color: Rgba, radius: f32) -> usize {
        scene
            .spheres
            .iter()
            .filter(|s| s.color == color && s.radius == radius)
            .count()
    }

    fn count_radius(scene: &Scene3D, radius: f32) -> usize {
        scene.spheres.iter().filter(|s| s.radius == radius).count()
    }

    /// 块顶面 z（测试里按 plan 规则独立重算，不依赖实现 helper）。
    fn block_top(material: Material) -> f32 {
        let (a, [_, _, nz]) = cell_dims(material);
        (BLOCK_BASE_Z + nz as f64 * a) as f32
    }

    /// 漂浮分子的蓝球中心（图例球在 x = -28，用 x > -10 排除）。
    fn drift_red_centers(scene: &Scene3D) -> Vec<Vec3> {
        let mut centers: Vec<Vec3> = scene
            .spheres
            .iter()
            .filter(|s| s.color == COLOR_O && s.radius == RADIUS_O && s.center.x > -10.0)
            .map(|s| s.center)
            .collect();
        centers.sort_by(|a, b| {
            a.x.total_cmp(&b.x)
                .then(a.y.total_cmp(&b.y))
                .then(a.z.total_cmp(&b.z))
        });
        centers
    }

    #[test]
    fn lattice_spheres_pinned_counts_and_colors() {
        let iron = scene_of(&sim_of(Material::Iron));
        assert_eq!(count_radius(&iron, RADIUS_ATOM), 219);
        assert_eq!(count_color_radius(&iron, COLOR_FE, RADIUS_ATOM), 219);
        assert_eq!(count_color_radius(&iron, COLOR_FE_RUST, RADIUS_ATOM), 0);

        let steel = scene_of(&sim_of(Material::CarbonSteel));
        assert_eq!(count_color_radius(&steel, COLOR_FE, RADIUS_ATOM), 219);
        assert_eq!(count_color_radius(&steel, COLOR_C, RADIUS_CARBON), 12);

        let stainless = scene_of(&sim_of(Material::Stainless));
        assert_eq!(count_radius(&stainless, RADIUS_ATOM), 284);
        assert_eq!(count_color_radius(&stainless, COLOR_CR, RADIUS_ATOM), 36);
        assert_eq!(count_color_radius(&stainless, COLOR_NI, RADIUS_ATOM), 17);
        assert_eq!(count_color_radius(&stainless, COLOR_FE, RADIUS_ATOM), 231);
    }

    #[test]
    fn oxidized_atoms_turn_rust_color() {
        let mut sim = sim_of(Material::CarbonSteel);
        let mut guard = 0;
        while sim.rusted as usize != 20 {
            sim.step(0.05);
            guard += 1;
            assert!(guard < 500, "生锈没到 20 个原子");
        }
        let scene = scene_of(&sim);
        let rust: Vec<&Sphere> = scene
            .spheres
            .iter()
            .filter(|s| s.color == COLOR_FE_RUST && s.radius == RADIUS_ATOM)
            .collect();
        assert_eq!(rust.len(), 20, "恰 20 个锈色原子球");
        let oxidized: Vec<&LatticeAtom> = sim.atoms.iter().filter(|a| a.oxidized).collect();
        assert_eq!(oxidized.len(), 20);
        for atom in &oxidized {
            assert!(is_surface(sim.material, atom), "锈原子都是表面原子");
            assert!(
                rust.iter().any(|s| s.center == atom.pos),
                "锈球画在氧化原子位置 {atom:?}"
            );
        }
    }

    #[test]
    fn passivation_film_colors_surface_when_done() {
        let mut sim = sim_of(Material::Stainless);
        steps(&mut sim, 120); // 6 s：钝化膜完成
        assert!(sim.film_progress >= PASSIVATION_SECS);
        let scene = scene_of(&sim);
        // 场景原子球（半径 0.55）的 (位置, 颜色) 与期望一一对应：
        // 表面原子全部膜色（含极少量已氧化者——膜上不能出现锈色），内部保持金属色。
        let kind_color = |kind: AtomKind| match kind {
            AtomKind::Iron => COLOR_FE,
            AtomKind::Carbon => COLOR_C,
            AtomKind::Chromium => COLOR_CR,
            AtomKind::Nickel => COLOR_NI,
        };
        let mut drawn: Vec<(f32, f32, f32, Rgba)> = scene
            .spheres
            .iter()
            .filter(|s| s.radius == RADIUS_ATOM)
            .map(|s| (s.center.x, s.center.y, s.center.z, s.color))
            .collect();
        drawn.sort_unstable_by(|a, b| {
            a.0.total_cmp(&b.0)
                .then(a.1.total_cmp(&b.1))
                .then(a.2.total_cmp(&b.2))
        });
        let mut expected: Vec<(f32, f32, f32, Rgba)> = sim
            .atoms
            .iter()
            .map(|atom| {
                let color = if is_surface(sim.material, atom) {
                    COLOR_FILM
                } else {
                    kind_color(atom.kind)
                };
                (atom.pos.x, atom.pos.y, atom.pos.z, color)
            })
            .collect();
        expected.sort_unstable_by(|a, b| {
            a.0.total_cmp(&b.0)
                .then(a.1.total_cmp(&b.1))
                .then(a.2.total_cmp(&b.2))
        });
        assert_eq!(drawn, expected, "表面全膜色、内部保持金属色");
        assert_eq!(
            count_color_radius(&scene, COLOR_FE_RUST, RADIUS_ATOM),
            0,
            "膜上不出现锈色"
        );
        assert!(
            count_color_radius(&scene, COLOR_FE, RADIUS_ATOM) > 0,
            "内部 Fe 仍金属色"
        );
        assert!(
            count_color_radius(&scene, COLOR_CR, RADIUS_ATOM) > 0,
            "内部 Cr 仍金属色"
        );
    }

    #[test]
    fn cell_wireframes_faint_and_complete() {
        // 只画**唯一**边（相邻胞共享的边只画一次）：铁/钢 348 条、不锈钢 235 条
        for (material, lines) in [
            (Material::Iron, 348usize),
            (Material::CarbonSteel, 348),
            (Material::Stainless, 235),
        ] {
            let sim = sim_of(material);
            let scene = scene_of(&sim);
            let (a, [nx, ny, nz]) = cell_dims(material);
            assert_eq!(scene.lines.len(), lines, "{material:?} 唯一边数");
            // 没有重复边（内部格线不再叠 4 层）
            let unique: HashSet<EdgeKey> = scene
                .lines
                .iter()
                .map(|line| edge_key(line.from, line.to))
                .collect();
            assert_eq!(unique.len(), lines, "{material:?} 存在重复边");
            // 唯一边集合覆盖每个晶胞的全部 12 条边
            let (hx, hy) = (nx as f64 * a / 2.0, ny as f64 * a / 2.0);
            for i in 0..nx {
                for j in 0..ny {
                    for k in 0..nz {
                        for edge in cell_edges(a, hx, hy, i, j, k) {
                            assert!(
                                unique.contains(&edge),
                                "{material:?} 晶胞 ({i},{j},{k}) 缺一条边：{edge:?}"
                            );
                        }
                    }
                }
            }
            // 颜色 alpha 30、宽 0.06、非虚线
            for line in &scene.lines {
                assert_eq!(line.color, COLOR_LATTICE_LINE, "{material:?} 线框颜色");
                assert_eq!(line.color.a, 30);
                assert!((line.width - WIRE_WIDTH).abs() < 1e-6);
                assert!(!line.dashed);
            }
            // 线长都等于晶胞边长，且端点都落在晶胞角点网格上
            let on_grid = |v: f64, lo: f64, steps: usize| {
                let rel = v - lo;
                let k = (rel / a).round();
                (rel - k * a).abs() < 1e-3 && k >= 0.0 && k <= steps as f64
            };
            for line in &scene.lines {
                let len = (line.to - line.from).length();
                assert!((len - a as f32).abs() < 1e-3, "{material:?} 线长 {len}");
                for point in [line.from, line.to] {
                    let (x, y, z) = (f64::from(point.x), f64::from(point.y), f64::from(point.z));
                    assert!(
                        on_grid(x, -hx, nx) && on_grid(y, -hy, ny) && on_grid(z, BLOCK_BASE_Z, nz),
                        "{material:?} 端点不在角点网格上：({x}, {y}, {z})"
                    );
                }
            }
        }
    }

    #[test]
    fn legend_six_atoms_and_labels_separated() {
        let scene = scene_of(&sim_of(Material::Iron));
        let balls: Vec<&Sphere> = scene
            .spheres
            .iter()
            .filter(|s| s.radius == RADIUS_LEGEND)
            .collect();
        assert_eq!(balls.len(), 7, "七个图例球");
        let labels: Vec<&Label> = scene
            .labels
            .iter()
            .filter(|l| (l.size - LEGEND_SIZE).abs() < 1e-6)
            .collect();
        assert_eq!(labels.len(), 7, "七条图例标签");
        assert_eq!(scene.labels.len(), 7, "场景只有图例标签");
        for (color, text, z) in LEGEND_ROWS {
            let ball = balls
                .iter()
                .copied()
                .find(|s| (s.center.z - z).abs() < 1e-6)
                .unwrap_or_else(|| panic!("z = {z} 处缺图例球"));
            assert_eq!(ball.color, color, "{text} 的球色");
            assert!((ball.center.x - LEGEND_BALL_X).abs() < 1e-6);
            let label = labels
                .iter()
                .copied()
                .find(|l| (l.at.z - z).abs() < 1e-6)
                .unwrap_or_else(|| panic!("z = {z} 处缺图例标签"));
            assert_eq!(label.text, text, "图例文案逐字");
            assert_eq!(label.color, COLOR_LABEL);
            // 球与文字分开：间距 4.0
            assert!((label.at.x - ball.center.x - 4.0).abs() < 1e-6);
        }
    }

    #[test]
    fn drift_molecules_exist_and_move() {
        let fresh = sim_of(Material::Iron);
        let start = scene_of(&fresh);
        // 6 个 O₂（各两球距 0.6）+ 4 个 H₂O（一蓝两白）：t = 0 全部满半径、在出生区
        let reds: Vec<&Sphere> = start
            .spheres
            .iter()
            .filter(|s| s.color == COLOR_O && s.radius == RADIUS_O && s.center.x > -10.0)
            .collect();
        let whites: Vec<&Sphere> = start
            .spheres
            .iter()
            .filter(|s| s.color == COLOR_H && s.center.x > -10.0)
            .collect();
        assert_eq!(reds.len(), DRIFT_O2_COUNT * 2 + DRIFT_WATER_COUNT);
        assert_eq!(whites.len(), DRIFT_WATER_COUNT * 2);
        for sphere in reds.iter().chain(whites.iter()) {
            assert!(sphere.center.is_finite());
        }
        assert!(reds.iter().all(|s| s.radius == RADIUS_O));
        assert!(whites.iter().all(|s| s.radius == RADIUS_H));
        // 出生点在块顶上方：x/y  in  ±6、z  in  [9, 13]
        for sphere in reds.iter().chain(whites.iter()) {
            assert!(sphere.center.x.abs() <= 6.3, "出生 x {}", sphere.center.x);
            assert!(sphere.center.y.abs() <= 6.3, "出生 y {}", sphere.center.y);
            assert!(
                (SPAWN_Z_MIN - 0.35..=(SPAWN_Z_MAX + 0.35)).contains(&f64::from(sphere.center.z)),
                "出生 z {}",
                sphere.center.z
            );
        }
        // 恰 6 对相距 0.6 的蓝球（O₂）；配不到对的 4 个蓝球就是水分子 O
        let centers: Vec<Vec3> = reds.iter().map(|s| s.center).collect();
        let (o2_midpoints, water_o) = split_o2_and_water(&centers);
        assert_eq!(o2_midpoints.len(), DRIFT_O2_COUNT, "六个 O₂");
        assert_eq!(water_o.len(), DRIFT_WATER_COUNT, "四个水分子 O");
        // 0.5 s 内每个分子的位置都移动了（1.5 u/s -> 约 0.75 u）
        let mut later = sim_of(Material::Iron);
        steps(&mut later, 10); // 0.5 s
        let moved = scene_of(&later);
        let moved_reds: Vec<Vec3> = moved
            .spheres
            .iter()
            .filter(|s| s.color == COLOR_O && s.radius == RADIUS_O && s.center.x > -10.0)
            .map(|s| s.center)
            .collect();
        let (moved_o2, moved_water) = split_o2_and_water(&moved_reds);
        assert_eq!(moved_o2.len(), o2_midpoints.len());
        nearest_moved(&o2_midpoints, &moved_o2, "O₂");
        nearest_moved(&water_o, &moved_water, "水分子");
        let moved_whites: Vec<Vec3> = moved
            .spheres
            .iter()
            .filter(|s| s.color == COLOR_H && s.center.x > -10.0)
            .map(|s| s.center)
            .collect();
        let white_centers: Vec<Vec3> = whites.iter().map(|s| s.center).collect();
        nearest_moved(&white_centers, &moved_whites, "水分子 H");
    }

    /// 把蓝球分成 O₂ 中点（两球恰差 (0.6, 0, 0)）与剩下的水分子 O。
    fn split_o2_and_water(centers: &[Vec3]) -> (Vec<Vec3>, Vec<Vec3>) {
        let mut paired = vec![false; centers.len()];
        let mut midpoints = Vec::new();
        for (i, a) in centers.iter().enumerate() {
            for (j, b) in centers.iter().enumerate().skip(i + 1) {
                let delta = *b - *a;
                if (delta.x - O2_SPACING).abs() < 1e-4
                    && delta.y.abs() < 1e-4
                    && delta.z.abs() < 1e-4
                {
                    assert!(!paired[i] && !paired[j], "每个蓝球只属一对");
                    paired[i] = true;
                    paired[j] = true;
                    midpoints.push((*a + *b) * 0.5);
                }
            }
        }
        let water: Vec<Vec3> = centers
            .iter()
            .enumerate()
            .filter(|(i, _)| !paired[*i])
            .map(|(_, c)| *c)
            .collect();
        (midpoints, water)
    }

    /// 每个「之前的位置」都能在「现在的位置」里找到距离 > 1e-3 的最近者。
    fn nearest_moved(before: &[Vec3], after: &[Vec3], what: &str) {
        assert_eq!(before.len(), after.len(), "{what} 数量前后一致");
        for from in before {
            let best = after
                .iter()
                .map(|to| (*to - *from).length())
                .fold(f32::INFINITY, f32::min);
            assert!(best > 1e-3, "{what} 0.5 s 内没动：{from:?}（最近 {best}）");
        }
    }

    #[test]
    fn drift_stops_at_film_on_stainless() {
        let mut sim = sim_of(Material::Stainless);
        steps(&mut sim, 120); // 6 s：钝化膜完成
        let top = block_top(Material::Stainless);
        let first = drift_red_centers(&scene_of(&sim));
        assert_eq!(first.len(), DRIFT_O2_COUNT * 2 + DRIFT_WATER_COUNT);
        for center in &first {
            assert!(
                center.z >= top + 0.5,
                "分子 z {} 低于膜面 + 0.5（膜顶 {top}）",
                center.z
            );
        }
        steps(&mut sim, 30); // 再 1.5 s：悬停不下降
        let second = drift_red_centers(&scene_of(&sim));
        for (a, b) in first.iter().zip(second.iter()) {
            assert!(
                (a.z - b.z).abs() < 1e-4,
                "成膜后分子不再下降：{} -> {}",
                a.z,
                b.z
            );
        }
    }

    #[test]
    fn drift_speed_is_pinned_at_1_5_units_per_second() {
        // (1) 常规下漂：铁，0.2 s -> 0.4 s（既不悬停也不淡出）
        // 铁的分子到达表面至少要 1.2 s，淡出更在其后 -> 这一段是纯匀速下漂。
        let mut early = sim_of(Material::Iron);
        steps(&mut early, 4); // 0.2 s
        let before = drift_red_centers(&scene_of(&early));
        let mut late = sim_of(Material::Iron);
        steps(&mut late, 8); // 0.4 s
        let after = drift_red_centers(&scene_of(&late));
        assert_eq!(before.len(), after.len());
        for speed in drift_speeds(&before, &after, 0.2) {
            assert!(
                (speed - DRIFT_SPEED).abs() <= 0.15 * DRIFT_SPEED,
                "漂移速度 {speed:.3} u/s，应 ≈ {DRIFT_SPEED} u/s"
            );
        }

        // (2) 跨成膜时刻：不锈钢，2.95 s -> 3.05 s，速度仍是 ≈ 1.5 u/s
        // （旧实现在这里会把分子甩到悬停点，一帧跳 0.4–1.6 u -> 速度变成 4–16 u/s）
        let mut pre = sim_of(Material::Stainless);
        steps(&mut pre, 59); // 2.95 s
        let before = drift_red_centers(&scene_of(&pre));
        let mut post = sim_of(Material::Stainless);
        steps(&mut post, 61); // 3.05 s
        let after = drift_red_centers(&scene_of(&post));
        assert_eq!(before.len(), after.len());
        let speeds = drift_speeds(&before, &after, 0.1);
        let conforming = speeds
            .iter()
            .filter(|s| (**s - DRIFT_SPEED).abs() <= 0.15 * DRIFT_SPEED)
            .count();
        assert!(
            conforming * 2 >= speeds.len(),
            "成膜前后只有 {conforming}/{} 个分子保持 1.5 u/s（速度 {speeds:?}）",
            speeds.len()
        );
    }

    /// 两帧之间每个分子的漂移速度（按最近邻配对）。
    fn drift_speeds(before: &[Vec3], after: &[Vec3], dt: f64) -> Vec<f64> {
        before
            .iter()
            .map(|from| {
                let moved = after
                    .iter()
                    .map(|to| (*to - *from).length())
                    .fold(f32::INFINITY, f32::min);
                f64::from(moved) / dt
            })
            .collect()
    }

    #[test]
    fn water_hydrogens_are_visible_around_oxygen() {
        let scene = scene_of(&sim_of(Material::Iron));
        let reds: Vec<Vec3> = scene
            .spheres
            .iter()
            .filter(|s| s.color == COLOR_O && s.radius == RADIUS_O && s.center.x > -10.0)
            .map(|s| s.center)
            .collect();
        let whites: Vec<Vec3> = scene
            .spheres
            .iter()
            .filter(|s| s.color == COLOR_H && s.center.x > -10.0)
            .map(|s| s.center)
            .collect();
        assert_eq!(whites.len(), DRIFT_WATER_COUNT * 2);
        let (_o2, water_o) = split_o2_and_water(&reds);
        assert_eq!(water_o.len(), DRIFT_WATER_COUNT);
        for o in &water_o {
            for sign in [-1.0_f32, 1.0] {
                let expected = *o + Vec3::new(WATER_H_X * sign, 0.0, WATER_H_Z);
                let h = whites
                    .iter()
                    .find(|w| (**w - expected).length() < 1e-3)
                    .unwrap_or_else(|| panic!("水的 O {o:?} 缺少偏移 {sign} 的白氢"));
                let d = (*h - *o).length();
                assert!(
                    (d - 0.34).abs() < 0.01,
                    "H 球心距 {d}，应 ≈ 0.34（否则白氢全被氧球包住）"
                );
                // 露出部分 = 球心距 + H 半径 - O 半径 ≈ 0.22 u（≈ 2.8 px）
                let visible = d + RADIUS_H - RADIUS_O;
                assert!(visible > 0.20, "白氢只露出 {visible} u，看不见");
            }
        }
    }

    #[test]
    fn film_drift_radius_is_continuous_at_arrival() {
        let mut sim = sim_of(Material::Stainless);
        let mut checked = 0;
        for slot in 0..DRIFT_COUNT {
            let (at_film, film_scale) = generic_drift(&sim, slot, PASSIVATION_SECS);
            let surface = nearest_surface(Material::Stainless, at_film);
            let center = surface + Vec3::new(0.0, 0.0, FILM_HOVER as f32);
            let travel = (center - at_film).length() as f64 / DRIFT_SPEED;
            if film_scale >= 1.0 || travel >= FADE_SECS {
                continue;
            }
            checked += 1;
            let eps = 1e-6;
            sim.time = PASSIVATION_SECS + travel - eps;
            let (pos_before, scale_before) = film_drift(&sim, slot);
            sim.time = PASSIVATION_SECS + travel + eps;
            let (pos_after, scale_after) = film_drift(&sim, slot);
            assert!(
                (pos_after - pos_before).length() < 1e-3,
                "slot {slot} 到位位置跳变"
            );
            assert!(
                (scale_after - scale_before).abs() < 1e-3,
                "slot {slot} 到位半径缩放 {} -> {} 跳变（到位分支绕过了 grow）",
                scale_before,
                scale_after
            );
        }
        assert!(checked >= 1, "应覆盖成膜瞬间半径 < 1 的分子");
    }

    #[test]
    fn no_jump_when_passivation_film_forms() {
        let mut sim = sim_of(Material::Stainless);
        let before_steps = (PASSIVATION_SECS / 0.05) as usize - 1; // 2.95 s
        steps(&mut sim, before_steps);
        let before = drift_red_centers(&scene_of(&sim));
        steps(&mut sim, 2); // 3.05 s：跨过成膜时刻
        let after = drift_red_centers(&scene_of(&sim));
        assert_eq!(before.len(), after.len());
        for from in &before {
            let moved = after
                .iter()
                .map(|to| (*to - *from).length())
                .fold(f32::INFINITY, f32::min);
            assert!(moved < 0.35, "成膜瞬间分子跳了 {moved} u");
        }
    }

    #[test]
    fn drift_respawn_fades_to_zero_on_both_sides() {
        let sim = sim_of(Material::Iron);
        for slot in 0..DRIFT_COUNT {
            let (_, initial) = generic_drift(&sim, slot, 0.0);
            assert!((initial - 1.0).abs() < 1e-6, "slot {slot} 初始满尺寸");
            let mut t_start = 0.0_f64;
            for cycle in 0..3_u64 {
                let spawn = drift_spawn(slot, cycle);
                let surface = nearest_surface(sim.material, spawn);
                let fly = ((surface - spawn).length() as f64 - DRIFT_STOP).max(0.0) / DRIFT_SPEED;
                let t_end = t_start + fly + FADE_SECS;
                // 淡出末端：贴到表面时半径缩放已降到 0（完全看不见）
                let (stop_before, before) = generic_drift(&sim, slot, t_end - 1e-6);
                assert!(
                    before.abs() < 1e-4,
                    "slot {slot} cycle {cycle} 重生前仍可见：{before}"
                );
                // 重生瞬间：新出生点从半径 0 淡入
                let (spawned, after) = generic_drift(&sim, slot, t_end + 1e-6);
                assert!(
                    after.abs() < 1e-4,
                    "slot {slot} cycle {cycle} 重生未从 0 淡入：{after}"
                );
                // 位置确实瞬移了，但两侧都不可见 -> 无可见跳变
                assert!(
                    (spawned - stop_before).length() > 0.5,
                    "slot {slot} cycle {cycle} 应发生重生瞬移"
                );
                // 顶部淡入中途 ≈ 一半；淡入结束回到满尺寸
                let (_, half) = generic_drift(&sim, slot, t_end + FADE_SECS / 2.0);
                assert!((half - 0.5).abs() < 1e-3, "slot {slot} 淡入中途 {half}");
                let (_, full) = generic_drift(&sim, slot, t_end + FADE_SECS);
                assert!((full - 1.0).abs() < 1e-3, "slot {slot} 淡入结束 {full}");
                t_start = t_end;
            }
        }
    }

    #[test]
    fn acid_droplets_appear_in_window() {
        let mut sim = sim_of(Material::CarbonSteel);
        // 倒酸（pour_acid）-> 恰 3 个 HCl 分子（绿 Cl + 白 H + 键），都落在块顶上方
        sim.trigger_action("pour_acid").expect("pour");
        let scene = scene_of(&sim);
        let tops = block_top(Material::CarbonSteel);
        let acid_cl: Vec<&Sphere> = scene
            .spheres
            .iter()
            .filter(|s| s.color == COLOR_CL && (s.radius - ACID_CL_RADIUS).abs() < 1e-6)
            .collect();
        let acid_h: Vec<&Sphere> = scene
            .spheres
            .iter()
            .filter(|s| s.color == COLOR_H && (s.radius - ACID_H_RADIUS).abs() < 1e-6)
            .collect();
        assert_eq!(acid_cl.len(), ACID_DROPLET_COUNT, "3 个 HCl 的 Cl");
        assert_eq!(acid_h.len(), ACID_DROPLET_COUNT, "3 个 HCl 的 H");
        let bonds: Vec<&Line> = scene
            .lines
            .iter()
            .filter(|l| {
                l.color == COLOR_ACID_HCL_BOND && (l.width - ACID_HCL_BOND_WIDTH).abs() < 1e-6
            })
            .collect();
        assert_eq!(bonds.len(), ACID_DROPLET_COUNT, "每个 HCl 一条 H–Cl 键");
        for cl in &acid_cl {
            assert!(cl.center.z > tops, "酸分子在块顶上方：{}", cl.center.z);
            assert!(
                acid_h
                    .iter()
                    .any(|h| (h.center - cl.center).length() < ACID_HCL_BOND + 0.3),
                "每个 Cl 旁边都有一个 H 组成 HCl"
            );
        }
        // 窗口（8 s）结束 -> 酸分子消失（场景里不再有图例之外的 Cl / H）
        steps(&mut sim, 170); // 8.5 s
        assert_eq!(sim.acid_left, 0.0);
        let scene = scene_of(&sim);
        assert_eq!(
            scene
                .spheres
                .iter()
                .filter(|s| s.color == COLOR_CL && s.radius == ACID_CL_RADIUS)
                .count(),
            0
        );
        assert_eq!(
            scene
                .spheres
                .iter()
                .filter(|s| s.color == COLOR_H && s.radius == ACID_H_RADIUS)
                .count(),
            0
        );
    }

    #[test]
    fn oxidized_iron_pairs_form_fe2o3_molecules() {
        let mut sim = sim_of(Material::CarbonSteel);
        let mut guard = 0;
        while sim.rusted as usize != 20 {
            sim.step(0.05);
            guard += 1;
            assert!(guard < 500, "生锈没到 20 个原子");
        }
        let scene = scene_of(&sim);
        // 20 个锈色 Fe -> 10 对 -> 10 个 Fe₂O₃ 分子的 30 个蓝 O 球和 30 条 Fe–O 键。
        assert_eq!(
            count_color_radius(&scene, COLOR_O, RADIUS_RUST_O),
            30,
            "every pair of rusted Fe carries three O atoms (Fe₂O₃)"
        );
        let bonds = scene
            .lines
            .iter()
            .filter(|l| l.color == COLOR_RUST_BOND && (l.width - RUST_BOND_WIDTH).abs() < 1e-6)
            .count();
        assert_eq!(bonds, 30, "Fe–O bonds of the Fe₂O₃ molecules");
        // Odd number of rusted atoms: only complete pairs have a product.
        let mut odd = sim_of(Material::CarbonSteel);
        while odd.rusted as usize != 19 {
            odd.step(0.05);
        }
        let scene = scene_of(&odd);
        assert_eq!(count_color_radius(&scene, COLOR_O, RADIUS_RUST_O), 27);
        // No product at all before anything rusts.
        let fresh = scene_of(&sim_of(Material::CarbonSteel));
        assert_eq!(count_color_radius(&fresh, COLOR_O, RADIUS_RUST_O), 0);
    }

    #[test]
    fn block_has_ground_contact_shadow_matching_footprint() {
        for material in [Material::Iron, Material::CarbonSteel, Material::Stainless] {
            let scene = scene_of(&sim_of(material));
            assert_eq!(scene.shadows.len(), 1, "{material:?}");
            let shadow = scene.shadows[0];
            let (hx, hy, _) = block_bounds(material);
            assert_eq!(shadow.center, Vec3::new(0.0, 0.0, 0.0));
            assert!((shadow.radius_x - hx * 1.05).abs() < 1e-4);
            assert!((shadow.radius_y - hy * 1.05).abs() < 1e-4);
            assert_eq!(shadow.alpha, 90);
        }
    }
}
