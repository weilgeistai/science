//! Inset close-up of the metals & rusting simulation.
//!
//! Three looping close-ups, selected by the model state and all driven by the
//! inset time `t_inset` (one cycle = [`INSET_CYCLE_SECS`], the loop = 3
//! cycles = [`INSET_LOOP_SECS`]):
//!
//! * **rusting** (iron / carbon steel): two Fe atoms + one O₂ + one H₂O drift
//!   in from the right; on contact they rearrange into an Fe₂O₃ molecule
//!   (2 rust-coloured Fe + 3 blue O) while the two H leave as an H₂ molecule.
//! * **passivation** (stainless steel): two Cr + three O form a Cr₂O₃ cluster
//!   against the surface; a later O₂ hits it and bounces away.
//! * **derusting** (iron / steel during the acid window): a Fe₂O₃ cluster
//!   (2 rust-coloured Fe + 3 blue O) + 6 HCl molecules (white H + green Cl)
//!   come in from the right; on contact the reaction Fe₂O₃ + 6HCl →
//!   2 FeCl₃ + 3 H₂O forms 3 water molecules and 2 FeCl₃ clusters
//!   (amber Fe + 3 green Cl each) that flow away.
//!
//! Transparent anchor spheres (radius 0.01, alpha 0) pin the framing bounds
//! for every phase, following the `reaction/molecules.rs` inset technique.

use crate::metals::scene::{
    COLOR_CL, COLOR_CR, COLOR_FE, COLOR_FE_RUST, COLOR_FECL3, COLOR_H, COLOR_O, RADIUS_ATOM,
    RADIUS_CL, RADIUS_H, RADIUS_O,
};
use crate::metals::{Material, MetalRustSim};
use sci_core::{Rgba, Scene3D, Sphere, Vec3};

/// Length of one inset cycle (one full reaction animation).
pub(crate) const INSET_CYCLE_SECS: f64 = 2.4;
/// Length of one full inset loop (three cycles = 7.2 s).
pub(crate) const INSET_LOOP_SECS: f64 = 7.2;

/// Pinned inset titles (byte-exact).
pub(crate) const INSET_TITLE_RUSTING: &str = "生锈特写：2Fe + O₂ + H₂O -> Fe₂O₃ + H₂";
pub(crate) const INSET_TITLE_PASSIVATION: &str = "钝化特写：铬 + 氧气 -> Cr₂O₃ 保护膜";
pub(crate) const INSET_TITLE_DERUSTING: &str = "除锈特写：Fe₂O₃ + 6HCl -> 2FeCl₃ + 3H₂O";

/// One-line captions under the inset scene.
const INSET_CAPTION_RUSTING: &str =
    "2 个 Fe + O₂ + H₂O -> Fe₂O₃（红棕色铁锈）+ H₂：水和氧气一起构成铁锈";
const INSET_CAPTION_PASSIVATION: &str = "Cr 与 O 在表面长成 Cr₂O₃ 薄膜，挡住后来的 O₂";
const INSET_CAPTION_DERUSTING: &str =
    "盐酸 (HCl)：H+ 和 O 变成 3 个 H₂O，Cl- 和 Fe 变成 2 个 FeCl₃，都随溶液流走";

/// Transparent framing anchors at (±4.0, 0, ±2.0) — every visual atom stays
/// inside so the inset bounding box never changes across phases.
const ANCHOR_X: f32 = 4.0;
const ANCHOR_Z: f32 = 2.0;
const ANCHOR_RADIUS: f32 = 0.01;
const ANCHOR_COLOR: Rgba = Rgba::with_alpha(0, 0, 0, 0);

/// O₂ two-sphere center distance (matches the main scene).
const O2_SPACING: f32 = 0.6;
/// H₂O hydrogen offsets (match the main scene's visible white hydrogens).
const WATER_H_X: f32 = 0.30;
const WATER_H_Z: f32 = 0.16;

/// 生锈循环：2 个 Fe 在左，O₂ / H₂O 从右侧漂来；p = [`RUST_CONTACT_P`] 接触后
/// 重排成 Fe₂O₃（2 个锈色 Fe + 3 个蓝 O）并放出 H₂（两个白 H 飘走）。
const RUST_FE_A: Vec3 = Vec3::new(-2.15, 0.0, -0.35);
const RUST_FE_B: Vec3 = Vec3::new(-2.15, 0.0, 0.55);
const RUST_O_FINAL: [Vec3; 3] = [
    Vec3::new(-1.40, 0.0, -0.70),
    Vec3::new(-1.40, 0.0, 0.85),
    Vec3::new(-2.90, 0.0, 0.10),
];
const RUST_CONTACT_P: f32 = 0.55;
const RUST_O2_FROM: (f32, f32) = (3.0, 0.35);
const RUST_O2_TO: (f32, f32) = (-1.40, 0.05);
const RUST_H2O_FROM: (f32, f32) = (3.05, -0.85);
const RUST_H2O_TO: (f32, f32) = (-1.55, -0.95);
/// H₂ 分子的两个白 H（接触后从水分子飘到右下方）。
const RUST_H2_END: [Vec3; 2] = [Vec3::new(1.20, 0.0, -1.30), Vec3::new(1.55, 0.0, -1.30)];

/// 钝化循环：2 Cr + 3 O 在 [0, [`PASS_FORM_P`]] 成团贴到表面；O₂ 在
/// [`PASS_HIT_P`] 撞上小团后弹向右上。
const PASS_FE: Vec3 = Vec3::new(-2.75, 0.0, 0.00);
const PASS_CR_A: Vec3 = Vec3::new(-1.30, 0.0, -0.45);
const PASS_CR_B: Vec3 = Vec3::new(-1.30, 0.0, 0.45);
const PASS_O_A: Vec3 = Vec3::new(-0.55, 0.0, -0.75);
const PASS_O_B: Vec3 = Vec3::new(-0.55, 0.0, 0.75);
const PASS_O_C: Vec3 = Vec3::new(-2.00, 0.0, 0.00);
const PASS_FORM_P: f32 = 0.40;
const PASS_HIT_P: f32 = 0.62;
const PASS_O2_FROM: (f32, f32) = (3.30, 0.20);
const PASS_O2_HIT: (f32, f32) = (-0.15, 0.20);
const PASS_O2_TO: (f32, f32) = (3.25, 1.15);
const PASS_CR_STARTS: [((f32, f32), Vec3); 2] =
    [((3.05, 0.35), PASS_CR_A), ((3.15, -0.55), PASS_CR_B)];
const PASS_O_STARTS: [((f32, f32), Vec3); 3] = [
    ((2.85, 1.15), PASS_O_A),
    ((3.25, -0.05), PASS_O_B),
    ((2.75, -1.15), PASS_O_C),
];

/// 除锈循环：Fe₂O₃ 小团在左；6 个 HCl 分子从右侧飞近，接触时
/// （[`ACID_CONTACT_P`]）按 Fe₂O₃ + 6HCl -> 2FeCl₃ + 3H₂O 重排：
/// 3 个 O + 6 个 H 变成 3 个水分子散开，2 个 Fe + 6 个 Cl 变成 2 个
/// FeCl₃（黄褐色 Fe + 3 个绿色 Cl）向右流走。
const ACID_FE_A: Vec3 = Vec3::new(-2.15, 0.0, -0.35);
const ACID_FE_B: Vec3 = Vec3::new(-2.15, 0.0, 0.55);
const ACID_FECL3_FE_ENDS: [Vec3; 2] = [Vec3::new(2.45, 0.0, -1.15), Vec3::new(2.45, 0.0, 1.05)];
const ACID_O_A: Vec3 = Vec3::new(-1.40, 0.0, -0.70);
const ACID_O_B: Vec3 = Vec3::new(-1.40, 0.0, 0.85);
const ACID_O_C: Vec3 = Vec3::new(-2.90, 0.0, 0.10);
const ACID_CONTACT_P: f32 = 0.45;
const ACID_SCATTER_END_P: f32 = 0.85;
const ACID_O_STARTS: [Vec3; 3] = [ACID_O_A, ACID_O_B, ACID_O_C];
const ACID_WATER_ENDS: [(f32, f32); 3] = [(-1.95, -1.25), (-1.75, 1.10), (-0.20, -0.15)];
/// 6 个 HCl 分子（白色 H + 绿色 Cl）的出发点与接触点（分子中心）。
const HCL_STARTS: [(f32, f32); 6] = [
    (3.15, -1.35),
    (3.25, -0.81),
    (3.05, -0.27),
    (3.20, 0.27),
    (3.10, 0.81),
    (3.25, 1.35),
];
const HCL_CONTACTS: [(f32, f32); 6] = [
    (0.75, -1.20),
    (0.90, -0.72),
    (0.65, -0.24),
    (0.80, 0.24),
    (0.70, 0.72),
    (0.85, 1.20),
];
/// FeCl₃ 里 3 个 Cl 相对中心 Fe 的偏移。
const FECL3_CL_OFFSETS: [(f32, f32); 3] = [(-0.45, 0.55), (-0.45, -0.55), (0.55, 0.0)];
/// HCl 分子里 H/Cl 相对分子中心沿 x 的偏移。
const HCL_HALF_GAP: f32 = 0.21;

/// 当前状态下小窗显示哪一个循环。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum InsetLoop {
    Rusting,
    Passivation,
    Derusting,
}

/// 循环选择：铁/碳素钢在酸窗口内 -> 除锈；不锈钢 -> 钝化；否则 -> 生锈。
fn select_loop(sim: &MetalRustSim) -> InsetLoop {
    if sim.material != Material::Stainless && sim.acid_left > 0.0 {
        InsetLoop::Derusting
    } else if sim.material == Material::Stainless {
        InsetLoop::Passivation
    } else {
        InsetLoop::Rusting
    }
}

/// 小窗标题（当前循环对应的钉死文案）。
pub(crate) fn inset_title(sim: &MetalRustSim) -> &'static str {
    match select_loop(sim) {
        InsetLoop::Rusting => INSET_TITLE_RUSTING,
        InsetLoop::Passivation => INSET_TITLE_PASSIVATION,
        InsetLoop::Derusting => INSET_TITLE_DERUSTING,
    }
}

/// 小窗下方的一行说明。
pub(crate) fn inset_caption(sim: &MetalRustSim) -> &'static str {
    match select_loop(sim) {
        InsetLoop::Rusting => INSET_CAPTION_RUSTING,
        InsetLoop::Passivation => INSET_CAPTION_PASSIVATION,
        InsetLoop::Derusting => INSET_CAPTION_DERUSTING,
    }
}

/// 循环相位 `p = (t_inset mod 2.4) / 2.4`（先在 [`INSET_LOOP_SECS`] 里取模）。
fn inset_phase(t_inset: f64) -> f32 {
    if !t_inset.is_finite() {
        return 0.0;
    }
    let loop_phase = t_inset.rem_euclid(INSET_LOOP_SECS);
    let cycle = loop_phase % INSET_CYCLE_SECS;
    (cycle / INSET_CYCLE_SECS) as f32
}

fn push_sphere(scene: &mut Scene3D, center: Vec3, radius: f32, color: Rgba) {
    scene.spheres.push(Sphere {
        center,
        radius,
        color,
    });
}

/// 透明锚点固定取景包围盒（每个循环 / 每个相位都一样）。
fn push_anchors(scene: &mut Scene3D) {
    for x in [-ANCHOR_X, ANCHOR_X] {
        for z in [-ANCHOR_Z, ANCHOR_Z] {
            push_sphere(scene, Vec3::new(x, 0.0, z), ANCHOR_RADIUS, ANCHOR_COLOR);
        }
    }
}

/// 3D 线性插值（`t` 截断到 0..1）。
fn lerp(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    a + (b - a) * t.clamp(0.0, 1.0)
}

/// XZ 平面内从 `(a_x, a_z)` 到 `(b_x, b_z)` 的线性插值（y = 0）。
fn lerp_xz(a: (f32, f32), b: (f32, f32), t: f32) -> Vec3 {
    let t = t.clamp(0.0, 1.0);
    Vec3::new(a.0 + (b.0 - a.0) * t, 0.0, a.1 + (b.1 - a.1) * t)
}

/// 水分子两个 H 相对 O 的偏移（`sign` = ±1）。
fn water_h(o: Vec3, sign: f32) -> Vec3 {
    o + Vec3::new(WATER_H_X * sign, 0.0, WATER_H_Z)
}

/// O₂：两个蓝球沿 x 轴相距 [`O2_SPACING`]。
fn push_o2(scene: &mut Scene3D, center: Vec3) {
    for sign in [-1.0_f32, 1.0] {
        push_sphere(
            scene,
            center + Vec3::new(O2_SPACING / 2.0 * sign, 0.0, 0.0),
            RADIUS_O,
            COLOR_O,
        );
    }
}

/// H₂O：一红两白（白氢与主场景同布局）。
fn push_water(scene: &mut Scene3D, oxygen: Vec3, h_radius: f32) {
    push_sphere(scene, oxygen, RADIUS_O, COLOR_O);
    for sign in [-1.0_f32, 1.0] {
        push_sphere(scene, water_h(oxygen, sign), h_radius, COLOR_H);
    }
}

/// 生锈循环：2Fe + O₂ + H₂O -> Fe₂O₃ + H₂。
fn build_rusting(scene: &mut Scene3D, p: f32) {
    let contact = p / RUST_CONTACT_P;
    let contacted = p >= RUST_CONTACT_P;
    let reaction = ((p - RUST_CONTACT_P) / (1.0 - RUST_CONTACT_P)).clamp(0.0, 1.0);
    let fe_color = if contacted { COLOR_FE_RUST } else { COLOR_FE };
    push_sphere(scene, RUST_FE_A, RADIUS_ATOM, fe_color);
    push_sphere(scene, RUST_FE_B, RADIUS_ATOM, fe_color);
    if !contacted {
        let t = contact.clamp(0.0, 1.0);
        push_o2(scene, lerp_xz(RUST_O2_FROM, RUST_O2_TO, t));
        let water = lerp_xz(RUST_H2O_FROM, RUST_H2O_TO, t);
        push_water(scene, water, RADIUS_H);
    } else {
        // The three O atoms leave the O₂ / H₂O and take their places in Fe₂O₃.
        let o2 = lerp_xz(RUST_O2_FROM, RUST_O2_TO, 1.0);
        let water = lerp_xz(RUST_H2O_FROM, RUST_H2O_TO, 1.0);
        let o_starts = [
            o2 + Vec3::new(-O2_SPACING / 2.0, 0.0, 0.0),
            o2 + Vec3::new(O2_SPACING / 2.0, 0.0, 0.0),
            water,
        ];
        for (start, end) in o_starts.iter().zip(RUST_O_FINAL) {
            push_sphere(scene, lerp(*start, end, reaction), RADIUS_O, COLOR_O);
        }
        // The two H atoms of water pair up into H₂ and float away.
        let h_starts = [water_h(water, -1.0), water_h(water, 1.0)];
        for (start, end) in h_starts.iter().zip(RUST_H2_END) {
            push_sphere(scene, lerp(*start, end, reaction), RADIUS_H, COLOR_H);
        }
    }
}

/// 钝化循环。
fn build_passivation(scene: &mut Scene3D, p: f32) {
    push_sphere(scene, PASS_FE, RADIUS_ATOM, COLOR_FE);
    // 2 Cr + 3 O 从右侧靠近并成团贴在表面
    let form = p / PASS_FORM_P;
    for (from, to) in PASS_CR_STARTS {
        let pos = lerp_xz(from, (to.x, to.z), form);
        push_sphere(scene, pos, RADIUS_ATOM, COLOR_CR);
    }
    for (from, to) in PASS_O_STARTS {
        let pos = lerp_xz(from, (to.x, to.z), form);
        push_sphere(scene, pos, RADIUS_O, COLOR_O);
    }
    // O₂ 从右侧撞上小团再弹开
    let o2 = if p < PASS_HIT_P {
        lerp_xz(PASS_O2_FROM, PASS_O2_HIT, p / PASS_HIT_P)
    } else {
        lerp_xz(
            PASS_O2_HIT,
            PASS_O2_TO,
            (p - PASS_HIT_P) / (1.0 - PASS_HIT_P),
        )
    };
    push_o2(scene, o2);
}

/// 除锈循环：Fe₂O₃ + 6HCl -> 2FeCl₃ + 3H₂O（生成水和 FeCl₃ 流走）。
fn build_derusting(scene: &mut Scene3D, p: f32) {
    let contacted = p >= ACID_CONTACT_P;
    let reaction = ((p - ACID_CONTACT_P) / (ACID_SCATTER_END_P - ACID_CONTACT_P)).clamp(0.0, 1.0);
    if !contacted {
        // 接触前：Fe₂O₃ 小团在左，6 个 HCl 分子从右侧飞近。
        push_sphere(scene, ACID_FE_A, RADIUS_ATOM, COLOR_FE_RUST);
        push_sphere(scene, ACID_FE_B, RADIUS_ATOM, COLOR_FE_RUST);
        for o in ACID_O_STARTS {
            push_sphere(scene, o, RADIUS_O, COLOR_O);
        }
        let t = (p / ACID_CONTACT_P).clamp(0.0, 1.0);
        for i in 0..6 {
            let center = lerp_xz(HCL_STARTS[i], HCL_CONTACTS[i], t);
            push_sphere(
                scene,
                center + Vec3::new(-HCL_HALF_GAP, 0.0, 0.0),
                RADIUS_H,
                COLOR_H,
            );
            push_sphere(
                scene,
                center + Vec3::new(HCL_HALF_GAP, 0.0, 0.0),
                RADIUS_CL,
                COLOR_CL,
            );
        }
        return;
    }

    // 接触后：Fe + 6Cl 变成 2 个 FeCl₃ 向右流走。
    let fe_end = |idx: usize, start: Vec3| lerp(start, ACID_FECL3_FE_ENDS[idx], reaction);
    let fe_positions = [fe_end(0, ACID_FE_A), fe_end(1, ACID_FE_B)];
    for fe in fe_positions {
        push_sphere(scene, fe, RADIUS_ATOM, COLOR_FECL3);
    }
    for (i, contact) in HCL_CONTACTS.iter().enumerate() {
        let cl_start = lerp_xz(*contact, *contact, 0.0) + Vec3::new(HCL_HALF_GAP, 0.0, 0.0);
        let fe_idx = i / 3;
        let cl_offset = FECL3_CL_OFFSETS[i % 3];
        let cl_end = fe_positions[fe_idx] + Vec3::new(cl_offset.0, 0.0, cl_offset.1);
        push_sphere(scene, lerp(cl_start, cl_end, reaction), RADIUS_CL, COLOR_CL);
    }

    // 3 O + 6 H 变成 3 个水分子（一红两白）散开。
    for (i, o_start) in ACID_O_STARTS.iter().enumerate() {
        let oxygen = lerp_xz((o_start.x, o_start.z), ACID_WATER_ENDS[i], reaction);
        push_sphere(scene, oxygen, RADIUS_O, COLOR_O);
        for (k, sign) in [-1.0_f32, 1.0].into_iter().enumerate() {
            let h_idx = i * 2 + k;
            let contact = HCL_CONTACTS[h_idx];
            let h_start = Vec3::new(contact.0 - HCL_HALF_GAP, 0.0, contact.1);
            let h_end = water_h(oxygen, sign);
            push_sphere(scene, lerp(h_start, h_end, reaction), RADIUS_H, COLOR_H);
        }
    }
}

/// 构建金属与生锈的特写小窗场景（纯函数：`sim` 只用于选择循环）。
pub(crate) fn build_inset_scene(sim: &MetalRustSim, t_inset: f64) -> Scene3D {
    let mut scene = Scene3D::default();
    push_anchors(&mut scene);
    let p = inset_phase(t_inset);
    match select_loop(sim) {
        InsetLoop::Rusting => build_rusting(&mut scene, p),
        InsetLoop::Passivation => build_passivation(&mut scene, p),
        InsetLoop::Derusting => build_derusting(&mut scene, p),
    }
    scene
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::metals::Material;
    use crate::metals::scene::{
        COLOR_CR, COLOR_FE, COLOR_FE_RUST, COLOR_H, COLOR_O, RADIUS_ATOM, RADIUS_H, RADIUS_O,
    };
    use sci_core::{Simulation, Sphere, Vec3};

    fn sim_of(material: Material) -> MetalRustSim {
        let mut sim = MetalRustSim::new();
        sim.trigger_action(material.action_id()).expect("switch");
        sim
    }

    /// 碳素钢 + 倒酸（酸窗口激活）。
    fn derust_sim() -> MetalRustSim {
        let mut sim = sim_of(Material::CarbonSteel);
        sim.trigger_action("pour_acid").expect("pour");
        sim
    }

    /// 相位 `p`（0..1）对应的特写时刻。
    fn scene_at(sim: &MetalRustSim, p: f64) -> Scene3D {
        build_inset_scene(sim, p * INSET_CYCLE_SECS)
    }

    fn positions(scene: &Scene3D, color: Rgba, radius: f32) -> Vec<Vec3> {
        scene
            .spheres
            .iter()
            .filter(|s| s.color == color && (s.radius - radius).abs() < 1e-4)
            .map(|s| s.center)
            .collect()
    }

    fn count(scene: &Scene3D, color: Rgba, radius: f32) -> usize {
        positions(scene, color, radius).len()
    }

    /// 生锈循环里的 2 个 Fe 原子球（Fe₂O₃ 需要 2 个 Fe）。
    fn rusting_fe(scene: &Scene3D) -> Vec<&Sphere> {
        let fe: Vec<&Sphere> = scene
            .spheres
            .iter()
            .filter(|s| {
                (s.radius - RADIUS_ATOM).abs() < 1e-4
                    && (s.color == COLOR_FE || s.color == COLOR_FE_RUST)
            })
            .collect();
        assert_eq!(fe.len(), 2, "生锈特写里恰有 2 个 Fe 原子");
        fe
    }

    /// 一对相距 0.6 的蓝球（O₂）的中点。
    fn o2_midpoint(scene: &Scene3D) -> Option<Vec3> {
        let oxygens = positions(scene, COLOR_O, RADIUS_O);
        for (i, a) in oxygens.iter().enumerate() {
            for b in oxygens.iter().skip(i + 1) {
                let d = *b - *a;
                if (d.x.abs() - O2_SPACING).abs() < 1e-3 && d.y.abs() < 1e-4 && d.z.abs() < 1e-4 {
                    return Some((*a + *b) * 0.5);
                }
            }
        }
        None
    }

    /// 所有「一红两白」水分子（O 在 `o`，H 在 `o ± (0.30, 0, 0.16)`）的 O 位置。
    fn waters(scene: &Scene3D) -> Vec<Vec3> {
        let oxygens = positions(scene, COLOR_O, RADIUS_O);
        let hydrogens = positions(scene, COLOR_H, RADIUS_H);
        oxygens
            .into_iter()
            .filter(|o| {
                [-1.0_f32, 1.0].iter().all(|&sign| {
                    let want = *o + Vec3::new(WATER_H_X * sign, 0.0, WATER_H_Z);
                    hydrogens.iter().any(|h| (*h - want).length() < 1e-3)
                })
            })
            .collect()
    }

    /// 场景球体包围盒 `(min x, max x, min z, max z)`（含透明锚点）。
    fn bounds(scene: &Scene3D) -> (f32, f32, f32, f32) {
        let mut min_x = f32::INFINITY;
        let mut max_x = f32::NEG_INFINITY;
        let mut min_z = f32::INFINITY;
        let mut max_z = f32::NEG_INFINITY;
        for sphere in &scene.spheres {
            min_x = min_x.min(sphere.center.x - sphere.radius);
            max_x = max_x.max(sphere.center.x + sphere.radius);
            min_z = min_z.min(sphere.center.z - sphere.radius);
            max_z = max_z.max(sphere.center.z + sphere.radius);
        }
        (min_x, max_x, min_z, max_z)
    }

    #[test]
    fn inset_cycle_selection_follows_state() {
        // 铁单质 / 碳素钢（无酸）-> 生锈循环：2 个 Fe、没有 Cr
        let iron = sim_of(Material::Iron);
        assert_eq!(inset_title(&iron), "生锈特写：2Fe + O₂ + H₂O -> Fe₂O₃ + H₂");
        let rusting = scene_at(&iron, 0.1);
        assert_eq!(count(&rusting, COLOR_FE, RADIUS_ATOM), 2);
        assert_eq!(count(&rusting, COLOR_CR, RADIUS_ATOM), 0);
        let steel = sim_of(Material::CarbonSteel);
        assert_eq!(
            inset_title(&steel),
            "生锈特写：2Fe + O₂ + H₂O -> Fe₂O₃ + H₂"
        );
        assert_eq!(scene_at(&steel, 0.1), rusting, "相同状态产出一致");

        // 不锈钢 -> 钝化循环：2 个 Cr
        let stainless = sim_of(Material::Stainless);
        assert_eq!(
            inset_title(&stainless),
            "钝化特写：铬 + 氧气 -> Cr₂O₃ 保护膜"
        );
        let passivation = scene_at(&stainless, 0.1);
        assert_eq!(count(&passivation, COLOR_CR, RADIUS_ATOM), 2);

        // 不锈钢倒酸没有酸窗口 -> 仍是钝化循环
        let mut stainless_acid = sim_of(Material::Stainless);
        stainless_acid.trigger_action("pour_acid").expect("pour");
        assert_eq!(stainless_acid.acid_left, 0.0);
        assert_eq!(
            inset_title(&stainless_acid),
            "钝化特写：铬 + 氧气 -> Cr₂O₃ 保护膜"
        );
        assert_eq!(scene_at(&stainless_acid, 0.1), passivation);

        // 铁 / 碳素钢在酸窗口内 -> 除锈循环：2 个锈色 Fe + 3 个 O + 6 个 HCl
        let derust = derust_sim();
        assert!(derust.acid_left > 0.0);
        assert_eq!(
            inset_title(&derust),
            "除锈特写：Fe₂O₃ + 6HCl -> 2FeCl₃ + 3H₂O"
        );
        let derusting = scene_at(&derust, 0.1);
        assert_eq!(count(&derusting, COLOR_FE_RUST, RADIUS_ATOM), 2);
        assert_eq!(count(&derusting, COLOR_O, RADIUS_O), 3);
        assert_eq!(count(&derusting, COLOR_H, RADIUS_H), 6);
        assert_eq!(count(&derusting, COLOR_CL, RADIUS_CL), 6);

        // 相同态确定性：两个独立实例走同样步骤 -> 完整 output（含 inset）相等
        let mut a = derust_sim();
        let mut b = derust_sim();
        a.step(0.05);
        b.step(0.05);
        assert_eq!(a.output(), b.output());
    }

    #[test]
    fn rusting_cycle_shows_iron_oxidizing() {
        let sim = sim_of(Material::Iron);
        // p = 0.1：2 个 Fe 还是灰黑金属色，O₂ 与 H₂O 从右侧漂近
        let early = scene_at(&sim, 0.1);
        let fe = rusting_fe(&early);
        assert!(fe.iter().all(|s| s.color == COLOR_FE));
        assert_eq!(count(&early, COLOR_FE_RUST, RADIUS_ATOM), 0);
        assert_eq!(
            count(&early, COLOR_O, RADIUS_O),
            3,
            "O₂ 两个 O + H₂O 一个 O"
        );
        assert_eq!(count(&early, COLOR_H, RADIUS_H), 2);
        let o2_early = o2_midpoint(&early).expect("早期有 O₂");
        let water_early = waters(&early);
        assert_eq!(water_early.len(), 1, "早期有 1 个 H₂O");
        assert!(o2_early.x > 1.0, "O₂ 从右侧进入：{o2_early:?}");
        assert!(
            water_early[0].x > 1.0,
            "H₂O 从右侧进入：{:?}",
            water_early[0]
        );

        // p = 0.9：接触之后 2 个 Fe 变成锈色，3 个 O 组成 Fe₂O₃ 小团，
        // 2 个 H 合成 H₂ 飘走。
        let late = scene_at(&sim, 0.9);
        let fe = rusting_fe(&late);
        assert!(fe.iter().all(|s| s.color == COLOR_FE_RUST));
        assert_eq!(count(&late, COLOR_FE, RADIUS_ATOM), 0);
        assert_eq!(count(&late, COLOR_O, RADIUS_O), 3);
        assert_eq!(count(&late, COLOR_H, RADIUS_H), 2);
        let midpoint = (fe[0].center + fe[1].center) * 0.5;
        let oxygens = positions(&late, COLOR_O, RADIUS_O);
        for oxygen in &oxygens {
            assert!(
                (*oxygen - midpoint).length() < 2.0,
                "O 留在 Fe 身边组成 Fe₂O₃：{oxygen:?}"
            );
        }
        let hydrogens = positions(&late, COLOR_H, RADIUS_H);
        assert!(
            hydrogens
                .iter()
                .all(|h| h.x > 0.5 && (*h - midpoint).length() > 1.5),
            "2 个 H 合成 H₂ 向右飘走：{hydrogens:?}"
        );
        assert!(o2_midpoint(&late).is_none(), "接触后不再有 O₂ 分子");
        assert!(waters(&late).is_empty(), "接触后不再有 H₂O 分子");

        // p = 0.99：O 到达 Fe₂O₃ 的最终位置（2 个锈色 Fe + 3 个蓝 O）。
        let done = scene_at(&sim, 0.99);
        let oxygens = positions(&done, COLOR_O, RADIUS_O);
        for target in RUST_O_FINAL {
            assert!(
                oxygens.iter().any(|o| (*o - target).length() < 0.15),
                "final Fe₂O₃ oxygen positions: {oxygens:?}"
            );
        }
        let hydrogens = positions(&done, COLOR_H, RADIUS_H);
        for target in RUST_H2_END {
            assert!(
                hydrogens.iter().any(|h| (*h - target).length() < 0.15),
                "H₂ floats away to {target:?}: {hydrogens:?}"
            );
        }
    }

    #[test]
    fn passivation_cycle_shows_film_and_bounce() {
        let sim = sim_of(Material::Stainless);
        // p = 0.1：Cr 与 O 还在右侧往表面靠近
        let early = scene_at(&sim, 0.1);
        let cr_early = positions(&early, COLOR_CR, RADIUS_ATOM);
        assert_eq!(cr_early.len(), 2);
        assert!(
            cr_early.iter().all(|c| c.x > 1.0),
            "Cr 从右侧进入：{cr_early:?}"
        );
        assert_eq!(
            count(&early, COLOR_O, RADIUS_O),
            5,
            "成膜的 3 O + O₂ 的 2 O"
        );

        // p = 0.9：2 Cr + 3 O 成团贴在表面，O₂ 撞上后弹开
        let late = scene_at(&sim, 0.9);
        let cr = positions(&late, COLOR_CR, RADIUS_ATOM);
        assert_eq!(cr.len(), 2);
        assert!((cr[0] - cr[1]).length() < 1.0, "2 个 Cr 成团：{cr:?}");
        let oxygens = positions(&late, COLOR_O, RADIUS_O);
        assert_eq!(oxygens.len(), 5);
        let cluster_o: Vec<Vec3> = oxygens.iter().copied().filter(|o| o.x < 0.0).collect();
        let o2_o: Vec<Vec3> = oxygens.iter().copied().filter(|o| o.x > 1.0).collect();
        assert_eq!(cluster_o.len(), 3, "3 个 O 与 Cr 成团");
        assert_eq!(o2_o.len(), 2, "O₂ 的两个 O 已经弹开");
        for o in &cluster_o {
            assert!(
                cr.iter().any(|c| (*o - *c).length() < 1.0),
                "O {o:?} 没有贴着 Cr"
            );
        }
        let mut cluster = cr.clone();
        cluster.extend(cluster_o.iter().copied());
        let center =
            cluster.iter().fold(Vec3::ZERO, |acc, v| acc + *v) * (1.0 / cluster.len() as f32);
        for atom in &cluster {
            assert!(
                (*atom - center).length() < 1.8,
                "Cr₂O₃ 小团松散：{atom:?} 离团心 {}",
                (*atom - center).length()
            );
        }
        // O₂ 两个 O 仍相距 0.6，整体弹到右上方远离小团
        assert!((((o2_o[0] - o2_o[1]).length()) - O2_SPACING).abs() < 1e-3);
        let o2_mid = (o2_o[0] + o2_o[1]) * 0.5;
        let nearest = cluster
            .iter()
            .map(|atom| (*atom - o2_mid).length())
            .fold(f32::INFINITY, f32::min);
        assert!(nearest > 2.0, "O₂ 离 Cr₂O₃ 小团只有 {nearest}，应已被弹开");
        assert!(o2_mid.x > 2.0 && o2_mid.z > 0.5, "O₂ 弹向右上：{o2_mid:?}");
        // 表面基底是金属 Fe，膜上不出现锈色
        assert_eq!(count(&late, COLOR_FE, RADIUS_ATOM), 1);
        assert_eq!(count(&late, COLOR_FE_RUST, RADIUS_ATOM), 0);
    }

    #[test]
    fn acid_cycle_shows_hcl_dissolving_rust_into_water_and_fecl3() {
        let sim = derust_sim();
        // p = 0.1：Fe₂O₃（2 锈色 Fe + 3 蓝 O）在左，6 个 HCl（白 H + 绿 Cl）从右侧进入
        let early = scene_at(&sim, 0.1);
        assert_eq!(count(&early, COLOR_FE_RUST, RADIUS_ATOM), 2);
        assert_eq!(count(&early, COLOR_FE, RADIUS_ATOM), 0);
        assert_eq!(count(&early, COLOR_O, RADIUS_O), 3);
        assert_eq!(count(&early, COLOR_H, RADIUS_H), 6);
        assert_eq!(count(&early, COLOR_CL, RADIUS_CL), 6);
        let hs = positions(&early, COLOR_H, RADIUS_H);
        let cls = positions(&early, COLOR_CL, RADIUS_CL);
        assert!(hs.iter().all(|h| h.x > 0.5), "HCl 从右侧进入（H）：{hs:?}");
        assert!(
            cls.iter().all(|c| c.x > 0.5),
            "HCl 从右侧进入（Cl）：{cls:?}"
        );
        // 每个 HCl 是一白一绿紧挨着的一对
        for h in &hs {
            assert!(
                cls.iter().any(|c| (*c - *h).length() < 0.6),
                "H 与 Cl 成对组成 HCl：{h:?}"
            );
        }

        // p = 0.9：3 个水分子散开，2 个 FeCl₃ 小团（黄褐色 Fe + 3 个绿 Cl）向右流走
        let late = scene_at(&sim, 0.9);
        assert_eq!(count(&late, COLOR_FE_RUST, RADIUS_ATOM), 0);
        assert_eq!(count(&late, COLOR_FE, RADIUS_ATOM), 0);
        let fe = positions(&late, COLOR_FECL3, RADIUS_ATOM);
        assert_eq!(fe.len(), 2, "2 个 FeCl₃ 的 Fe");
        let cls = positions(&late, COLOR_CL, RADIUS_CL);
        assert_eq!(cls.len(), 6, "6 个 Cl");
        for f in &fe {
            assert!(f.x > 1.5, "FeCl₃ 向右流走：{f:?}");
            let attached = cls.iter().filter(|c| (**c - *f).length() < 1.0).count();
            assert_eq!(attached, 3, "每个 FeCl₃ 带 3 个 Cl：{f:?}");
        }
        let water = waters(&late);
        assert_eq!(water.len(), 3, "3 个水分子（一红两白）");
        assert_eq!(count(&late, COLOR_O, RADIUS_O), 3);
        assert_eq!(count(&late, COLOR_H, RADIUS_H), 6);
        for (i, a) in water.iter().enumerate() {
            for b in water.iter().skip(i + 1) {
                assert!((*a - *b).length() > 1.5, "水分子没有散开：{a:?} 与 {b:?}");
            }
        }

        // 产物随溶液流走：FeCl₃ 的 Fe 随时间继续向右移动
        let mid = scene_at(&sim, 0.6);
        let mid_x: f32 = positions(&mid, COLOR_FECL3, RADIUS_ATOM)
            .iter()
            .map(|p| p.x)
            .sum();
        let end = scene_at(&sim, 0.99);
        let end_x: f32 = positions(&end, COLOR_FECL3, RADIUS_ATOM)
            .iter()
            .map(|p| p.x)
            .sum();
        assert!(
            end_x > mid_x + 0.5,
            "FeCl₃ 继续向右流走：{mid_x} -> {end_x}"
        );
    }

    #[test]
    fn inset_bounds_are_stable_across_phases() {
        let states = [
            ("rusting", sim_of(Material::Iron)),
            ("passivation", sim_of(Material::Stainless)),
            ("derusting", derust_sim()),
        ];
        let times = [0.0, 0.3, 0.6, 0.9, 1.2, 1.5, 1.8, 2.1];
        for (name, sim) in &states {
            let mut reference = None;
            for &t in &times {
                let scene = build_inset_scene(sim, t);
                let b = bounds(&scene);
                match reference {
                    None => reference = Some(b),
                    Some(r) => {
                        for (got, want) in
                            [b.0, b.1, b.2, b.3].iter().zip([r.0, r.1, r.2, r.3].iter())
                        {
                            assert!(
                                (got - want).abs() < 1e-4,
                                "{name} t={t} 包围盒漂移：{b:?} vs {r:?}"
                            );
                        }
                    }
                }
            }
            let (min_x, max_x, min_z, max_z) = reference.expect("bounds");
            assert!((min_x + 4.01).abs() < 1e-4, "{name} x 下界 {min_x}");
            assert!((max_x - 4.01).abs() < 1e-4, "{name} x 上界 {max_x}");
            assert!((min_z + 2.01).abs() < 1e-4, "{name} z 下界 {min_z}");
            assert!((max_z - 2.01).abs() < 1e-4, "{name} z 上界 {max_z}");
            // 循环长度 7.2 s = 3 × 2.4 s：t = INSET_LOOP_SECS 与 t = 0 画面一致
            assert_eq!(
                build_inset_scene(sim, 0.0),
                build_inset_scene(sim, INSET_LOOP_SECS)
            );
        }
    }

    #[test]
    fn inset_titles_are_pinned() {
        let iron = sim_of(Material::Iron);
        let inset = iron.output().inset.expect("iron inset");
        assert_eq!(inset.title, "生锈特写：2Fe + O₂ + H₂O -> Fe₂O₃ + H₂");
        assert!(!inset.caption.is_empty());

        let stainless = sim_of(Material::Stainless);
        let inset = stainless.output().inset.expect("stainless inset");
        assert_eq!(inset.title, "钝化特写：铬 + 氧气 -> Cr₂O₃ 保护膜");

        let derust = derust_sim();
        let inset = derust.output().inset.expect("derust inset");
        assert_eq!(inset.title, "除锈特写：Fe₂O₃ + 6HCl -> 2FeCl₃ + 3H₂O");
        assert!(!inset.caption.is_empty());
        // 输出里的 inset 场景就是 build_inset_scene(sim, sim.time)（自走时钟）
        assert_eq!(inset.scene, build_inset_scene(&derust, derust.time));

        // 时钟随 step 前进：同一模拟在 0 s 与 2 s 的画面不同（不是钉死的一帧）
        let mut later = derust_sim();
        for _ in 0..40 {
            later.step(0.05);
        }
        assert_ne!(later.output().inset.expect("inset").scene, inset.scene);
    }
}
