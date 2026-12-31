//! Wind-tunnel test bodies: the 17 test shapes (7 solids from the shape-net
//! geometry, 9 vehicles/aircraft — F1 car, van, airliner, F-16, J-20, Baidi
//! sci-fi concept, Super Sylph, Mave (fictional) and rocket — plus a
//! streamlined airfoil), their drag coefficients, and the signed-distance
//! helpers used to deflect the 3D airflow around them.
//!
//! Complex shapes render as fine 3D polygons (lofted variable-radius hulls,
//! NACA airfoil wings and small detail patches) while their airflow collision
//! uses a few convex blocks ([`BodyProfile::parts`]) — the union's SDF is the
//! minimum of the blocks' SDFs. Adding a new body only needs a new entry in
//! [`profiles`]: face polygons (or a ball radius), a base drag coefficient and
//! an optional "nose angle" for pointed bodies.

use crate::geometry::solids;
use sci_core::{Rgba, Vec3};

/// 所有试验件统一放大倍数（只放大已算好的几何，绕流物理公式不变）。
pub const BODY_SCALE: f32 = 1.35;

/// 试验件姿态：偏航 yaw（绕竖直轴 z）+ 俯仰 tilt（绕深度轴 y）。
/// 世界姿态 = 先俯仰再偏航。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    pub yaw: f64,
    pub tilt: f64,
}

impl Pose {
    pub fn new(yaw: f64, tilt: f64) -> Self {
        Self { yaw, tilt }
    }
}

/// 试验件表面材质：车体主色由 `BodyProfile::color` 决定，其余为固定配色。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BodyMaterial {
    Body,
    Glass,
    Tire,
    Light,
    Engine,
    Dark,
    StripeBlue,
    StripeRed,
    /// 第二机身色：近白（Mave 白色机头段）。
    White,
    /// 第三机身色：灰绿腹部（超极希露芙双面涂装的腹面）。
    Belly,
}

/// 材质固定色；`Body` 由调用方用 `BodyProfile::color`，这里返回黑色占位。
pub fn material_color(m: BodyMaterial) -> Rgba {
    match m {
        BodyMaterial::Body => Rgba::rgb(0, 0, 0),
        BodyMaterial::Glass => Rgba::rgb(30, 58, 95),
        BodyMaterial::Tire => Rgba::rgb(26, 26, 30),
        BodyMaterial::Light => Rgba::rgb(253, 224, 71),
        BodyMaterial::Engine => Rgba::rgb(100, 116, 139),
        BodyMaterial::Dark => Rgba::rgb(45, 55, 72),
        BodyMaterial::StripeBlue => Rgba::rgb(59, 130, 246),
        BodyMaterial::StripeRed => Rgba::rgb(239, 68, 68),
        BodyMaterial::White => Rgba::rgb(238, 242, 246),
        BodyMaterial::Belly => Rgba::rgb(150, 158, 146),
    }
}

/// One wind-tunnel test body: a 3D convex solid.
pub struct BodyProfile {
    /// Stable id (same as the geometry simulation ids).
    pub id: &'static str,
    /// Display name with English gloss.
    pub name: &'static str,
    /// Fill color of the body.
    pub color: Rgba,
    /// Base drag coefficient (kid-approximate, reference orientation).
    pub cd_base: f64,
    /// 3D faces of the convex body (centered on the origin). The rotation
    /// parameter spins the whole solid about the vertical z axis.
    pub faces: Vec<Vec<Vec3>>,
    /// 逐面材质（与 `faces` 一一对应）；`None` 时全部使用 `color`。
    pub face_materials: Option<Vec<BodyMaterial>>,
    /// 球体：用精确的球 SDF（faces 仍提供经纬网格用于绘制）。
    pub ball_radius: Option<f32>,
    /// 旋转到这个角度时尖端正好迎风（流线型朝上风向）；无尖端为 None。
    pub nose_angle: Option<f64>,
    /// 流线型程度 0..=1：0 = 钝体（照常脱落卡门涡街），越大尾流越干净、涡旋越少越弱。
    /// 有 `nose_angle` 的物体只有尖头/圆头迎风时才按此值减弱脱涡，反过来（钝端迎风）按钝体算。
    pub streamline: f64,
    /// 凸包面平面（外法线, 偏移），由 faces 一次性算出（单个凸体用）。
    pub planes: Vec<(Vec3, f32)>,
    /// 复合体（赛车、飞机、火箭等）：由多个凸块拼成，每块保存自己的外法线平面。
    /// 非空时 SDF 取各块 SDF 的最小值（并集）；为空时按单个凸体的 `planes` 处理。
    pub parts: Vec<Vec<(Vec3, f32)>>,
}

const TEAL: Rgba = Rgba::rgb(45, 212, 191);
const ORANGE: Rgba = Rgba::rgb(251, 146, 60);
const PURPLE: Rgba = Rgba::rgb(167, 139, 250);
const AMBER: Rgba = Rgba::rgb(250, 204, 21);
const BLUE: Rgba = Rgba::rgb(96, 165, 250);
const RED: Rgba = Rgba::rgb(248, 113, 113);
const GREEN: Rgba = Rgba::rgb(74, 222, 128);
const PINK: Rgba = Rgba::rgb(244, 114, 182);
const STEEL: Rgba = Rgba::rgb(148, 163, 184);

/// 由凸体的面片计算外法线平面（法线方向 = 面心指向体外的方向）。
fn planes_from_faces(faces: &[Vec<Vec3>]) -> Vec<(Vec3, f32)> {
    let body_center = faces.iter().flatten().fold(Vec3::ZERO, |acc, p| acc + *p)
        * (1.0 / faces.iter().map(|f| f.len()).sum::<usize>() as f32);
    faces
        .iter()
        .map(|face| {
            let c = face.iter().fold(Vec3::ZERO, |acc, p| acc + *p) * (1.0 / face.len() as f32);
            let dir = (c - body_center).normalized_or(Vec3::new(0.0, 0.0, 1.0));
            (dir, dir.dot(c))
        })
        .collect()
}

/// 凸块的真实面平面：用 Newell 法线，并按「面心指向体外」统一定向。
/// 对锥体、楔形等前后不对称的凸块也准确（区别于按面心方向近似的 `planes_from_faces`）。
fn convex_planes_from_faces(faces: &[Vec<Vec3>]) -> Vec<(Vec3, f32)> {
    let total: usize = faces.iter().map(|f| f.len()).sum();
    let center =
        faces.iter().flatten().fold(Vec3::ZERO, |acc, p| acc + *p) * (1.0 / total.max(1) as f32);
    faces
        .iter()
        .map(|face| {
            let mut normal = Vec3::ZERO;
            for (i, a) in face.iter().enumerate() {
                let b = face[(i + 1) % face.len()];
                normal.x += (a.y - b.y) * (a.z + b.z);
                normal.y += (a.z - b.z) * (a.x + b.x);
                normal.z += (a.x - b.x) * (a.y + b.y);
            }
            let c =
                face.iter().fold(Vec3::ZERO, |acc, p| acc + *p) * (1.0 / face.len().max(1) as f32);
            let outward = (c - center).normalized_or(Vec3::new(0.0, 0.0, 1.0));
            let mut n = normal.normalized_or(outward);
            if n.dot(c - center) < 0.0 {
                n = -n;
            }
            (n, n.dot(c))
        })
        .collect()
}

/// 把 x–z 平面内的凸多边形沿 y（深度）挤出成棱柱：用于车身侧面轮廓、尾翼片、垂尾。
fn extrude_xz(poly: &[(f32, f32)], half_y: f32, y_center: f32) -> Vec<Vec<Vec3>> {
    let y0 = y_center - half_y;
    let y1 = y_center + half_y;
    let front: Vec<Vec3> = poly.iter().map(|&(x, z)| Vec3::new(x, y0, z)).collect();
    let back: Vec<Vec3> = poly.iter().map(|&(x, z)| Vec3::new(x, y1, z)).collect();
    let mut faces = Vec::new();
    faces.push(front.clone());
    faces.push(back.clone());
    for i in 0..poly.len() {
        let j = (i + 1) % poly.len();
        faces.push(vec![front[i], front[j], back[j], back[i]]);
    }
    faces
}

/// 把 x–y 平面内的凸多边形沿 z（竖直）挤出成平板：用于机翼、水平尾翼、火箭尾翼。
fn extrude_xy(poly: &[(f32, f32)], z0: f32, z1: f32) -> Vec<Vec<Vec3>> {
    let bottom: Vec<Vec3> = poly.iter().map(|&(x, y)| Vec3::new(x, y, z0)).collect();
    let top: Vec<Vec3> = poly.iter().map(|&(x, y)| Vec3::new(x, y, z1)).collect();
    let mut faces = Vec::new();
    faces.push(bottom.clone());
    faces.push(top.clone());
    for i in 0..poly.len() {
        let j = (i + 1) % poly.len();
        faces.push(vec![bottom[i], bottom[j], top[j], top[i]]);
    }
    faces
}

/// 把 (x, y) 多边形关于 x 轴镜像（y -> -y），用于左右对称的机翼/尾翼。
fn mirror_y(poly: &[(f32, f32)]) -> Vec<(f32, f32)> {
    poly.iter().map(|&(x, y)| (x, -y)).collect()
}

/// 把沿 y 挤出的垂尾绕 x 轴外倾（cant_deg > 0 时 +y 侧垂尾顶端朝 +y 倾斜；左侧传负角度）。
fn canted_fin_xz(poly: &[(f32, f32)], y0: f32, half_thick: f32, cant_deg: f32) -> PartFaces {
    let base = extrude_xz(poly, half_thick, y0);
    let ang = cant_deg.to_radians();
    let (s, c) = (ang.sin(), ang.cos());
    let pivot_z = 0.3;
    base.into_iter()
        .map(|face| {
            face.into_iter()
                .map(|p| {
                    let dz = p.z - pivot_z;
                    let dy = p.y - y0;
                    Vec3::new(p.x, y0 + dy * c + dz * s, pivot_z - dy * s + dz * c)
                })
                .collect()
        })
        .collect()
}

/// 沿 x 方向（风向）的圆柱：机身、火箭箭体、发动机短舱。
fn cylinder_x_at(
    radius: f32,
    x0: f32,
    x1: f32,
    segments: usize,
    cy: f32,
    cz: f32,
) -> Vec<Vec<Vec3>> {
    let ring = |x: f32| -> Vec<Vec3> {
        (0..segments)
            .map(|i| {
                let phi = i as f32 / segments as f32 * std::f32::consts::TAU;
                Vec3::new(x, cy + radius * phi.cos(), cz + radius * phi.sin())
            })
            .collect()
    };
    let a = ring(x0);
    let b = ring(x1);
    let mut faces = Vec::new();
    for i in 0..segments {
        let j = (i + 1) % segments;
        faces.push(vec![a[i], a[j], b[j], b[i]]);
    }
    faces.push(a.iter().rev().copied().collect());
    faces.push(b);
    faces
}

/// 沿 y 方向（车轮轴）的圆柱：外露轮胎，轮心在 (cx, cz)。
fn cylinder_y_at(
    radius: f32,
    y0: f32,
    y1: f32,
    segments: usize,
    cx: f32,
    cz: f32,
) -> Vec<Vec<Vec3>> {
    let ring = |y: f32| -> Vec<Vec3> {
        (0..segments)
            .map(|i| {
                let phi = i as f32 / segments as f32 * std::f32::consts::TAU;
                Vec3::new(cx + radius * phi.cos(), y, cz + radius * phi.sin())
            })
            .collect()
    };
    let a = ring(y0);
    let b = ring(y1);
    let mut faces = Vec::new();
    for i in 0..segments {
        let j = (i + 1) % segments;
        faces.push(vec![a[i], a[j], b[j], b[i]]);
    }
    faces.push(a.iter().rev().copied().collect());
    faces.push(b);
    faces
}

/// 一个凸块的面片集合。
type PartFaces = Vec<Vec<Vec3>>;
/// 一个凸块的外法线平面集合。
type PartPlanes = Vec<(Vec3, f32)>;

/// 把若干凸块合成一个复合体：返回（全部绘制面片，每块的外法线平面）。
fn compound_parts(parts: Vec<PartFaces>) -> (Vec<Vec<Vec3>>, Vec<PartPlanes>) {
    compound_with_physics(parts.clone(), parts)
}

/// 复合体的绘制面片与物理凸块解耦：`faces` 来自 `render_parts`，SDF 平面来自
/// `physics_blocks`（物理上只需少量粗略凸块，绘制可用更细的放样/翼型网格）。
fn compound_with_physics(
    render_parts: Vec<PartFaces>,
    physics_blocks: Vec<PartFaces>,
) -> (Vec<Vec<Vec3>>, Vec<PartPlanes>) {
    let faces = render_parts.into_iter().flatten().collect();
    let planes = physics_blocks
        .iter()
        .map(|block| convex_planes_from_faces(block))
        .collect();
    (faces, planes)
}

/// 给每个渲染块统一指定材质：展开成（渲染块列表, 逐面材质列），
/// 面顺序与 `compound_with_physics` 展平后的 `faces` 一一对应。
fn materialized_parts(
    parts: Vec<(PartFaces, BodyMaterial)>,
) -> (Vec<PartFaces>, Vec<BodyMaterial>) {
    let mut render_parts = Vec::with_capacity(parts.len());
    let mut materials = Vec::new();
    for (faces, material) in parts {
        for _ in 0..faces.len() {
            materials.push(material);
        }
        render_parts.push(faces);
    }
    (render_parts, materials)
}

/// 放样椭圆环的周向分段数。
const LOFT_SEGMENTS: usize = 16;

/// 沿 x 轴放样的一个（超）椭圆截面；`loft_x` 用普通椭圆（指数 2）。
#[derive(Debug, Clone, Copy)]
pub(crate) struct LoftSection {
    pub x: f32,
    pub half_w: f32,
    pub half_h: f32,
    pub z_center: f32,
}

/// 超椭圆截面上的一个点：`|y/half_w|^n + |z/half_h|^n = 1`（`exponent = 2` 即普通椭圆；
/// 越大越方）。角度 `phi` 为参数化角；`lift > 1` 沿截面径向略外扩（贴片用）。
fn loft_point(section: &LoftSection, phi: f32, exponent: f32, lift: f32) -> Vec3 {
    let (c, s) = (phi.cos(), phi.sin());
    let (ny, nz) = if exponent == 2.0 {
        (c, s)
    } else {
        let k = 2.0 / exponent;
        (c.signum() * c.abs().powf(k), s.signum() * s.abs().powf(k))
    };
    Vec3::new(
        section.x,
        section.half_w * lift * ny,
        section.z_center + section.half_h * lift * nz,
    )
}

fn loft_ring_n(section: &LoftSection, segments: usize, exponent: f32) -> Vec<Vec3> {
    (0..segments)
        .map(|i| {
            let phi = i as f32 / segments as f32 * std::f32::consts::TAU;
            loft_point(section, phi, exponent, 1.0)
        })
        .collect()
}

/// 四边是否共面：第四个顶点到前三点平面的距离 < 1e-4（前三点退化按不共面处理）。
fn quad_is_coplanar(a: Vec3, b: Vec3, c: Vec3, d: Vec3) -> bool {
    let n = (b - a).cross(c - a);
    let len = n.length();
    if len < 1e-6 {
        return false;
    }
    let n = n * (1.0 / len);
    let off = n.dot(a);
    (n.dot(d) - off).abs() < 1e-4
}

/// 椭圆截面环沿 x 放样：相邻环四边若共面（< 1e-4）用四边形，否则拆成两个三角形；
/// 首尾用椭圆环多边形封口。
fn loft_x(sections: &[LoftSection]) -> PartFaces {
    loft_x_super(sections, LOFT_SEGMENTS, 2.0)
}

/// 同 `loft_x`，但周向分段数可调（短舱等细长小件用 12 段省面）。
fn loft_x_segments(sections: &[LoftSection], segments: usize) -> PartFaces {
    loft_x_super(sections, segments, 2.0)
}

/// 超椭圆截面放样：`exponent = 2` 与 `loft_x` 逐点一致；`exponent > 2` 侧壁更直、车顶更平，
/// 用于方厢车身（`loft_point` 的 `|cos|^(2/n), |sin|^(2/n)` 映射）。
fn loft_x_super(sections: &[LoftSection], segments: usize, exponent: f32) -> PartFaces {
    let mut faces = Vec::new();
    if sections.is_empty() {
        return faces;
    }
    let rings: Vec<Vec<Vec3>> = sections
        .iter()
        .map(|s| loft_ring_n(s, segments, exponent))
        .collect();
    for pair in rings.windows(2) {
        let (a, b) = (&pair[0], &pair[1]);
        for i in 0..segments {
            let j = (i + 1) % segments;
            if quad_is_coplanar(a[i], a[j], b[j], b[i]) {
                faces.push(vec![a[i], a[j], b[j], b[i]]);
            } else {
                faces.push(vec![a[i], a[j], b[j]]);
                faces.push(vec![a[i], b[j], b[i]]);
            }
        }
    }
    let first = &rings[0];
    let last = &rings[rings.len() - 1];
    faces.push(first.iter().rev().copied().collect());
    faces.push(last.clone());
    faces
}

/// 两个放样截面之间线性插值（`t = 0` 取 `a`，`t = 1` 取 `b`）。
fn lerp_loft_section(a: &LoftSection, b: &LoftSection, t: f32) -> LoftSection {
    LoftSection {
        x: a.x + (b.x - a.x) * t,
        half_w: a.half_w + (b.half_w - a.half_w) * t,
        half_h: a.half_h + (b.half_h - a.half_h) * t,
        z_center: a.z_center + (b.z_center - a.z_center) * t,
    }
}

/// 在放样体表面贴一层略外扩 `lift` 倍的薄片（车窗、饰条）：沿 x 从截面 `a` 到 `b`，
/// 周向取 `phis`（弧度）各列；四边形不共面时拆成三角形。
fn loft_patch(a: &LoftSection, b: &LoftSection, phis: &[f32], lift: f32) -> PartFaces {
    loft_patch_super(a, b, phis, lift, 2.0)
}

/// 同 `loft_patch`，但截面形状与 `loft_x_super` 使用同一超椭圆指数（贴片贴合方厢车身）。
fn loft_patch_super(
    a: &LoftSection,
    b: &LoftSection,
    phis: &[f32],
    lift: f32,
    exponent: f32,
) -> PartFaces {
    let ring = |s: &LoftSection| -> Vec<Vec3> {
        phis.iter()
            .map(|&phi| loft_point(s, phi, exponent, lift))
            .collect()
    };
    let r = ring(a);
    let t = ring(b);
    let mut faces = Vec::new();
    for i in 0..phis.len().saturating_sub(1) {
        let (a0, a1, b0, b1) = (r[i], r[i + 1], t[i], t[i + 1]);
        if quad_is_coplanar(a0, a1, b1, b0) {
            faces.push(vec![a0, a1, b1, b0]);
        } else {
            faces.push(vec![a0, a1, b1]);
            faces.push(vec![a0, b1, b0]);
        }
    }
    faces
}

/// 把一组面片整体平移（把在原点放样的短舱挪到翼下）。
fn translated(mut faces: PartFaces, offset: Vec3) -> PartFaces {
    for face in &mut faces {
        for p in face {
            *p = *p + offset;
        }
    }
    faces
}

/// 按面心谓词把一组面片一分为二 `(其余, 满足谓词的)`：用于双面配色
/// （例如放样机身面心低于截面中心线 -> 腹面；翼型机翼按环序号分上下表面）。
fn split_faces_by_center(faces: PartFaces, pred: impl Fn(Vec3) -> bool) -> (PartFaces, PartFaces) {
    let mut yes = Vec::new();
    let mut no = Vec::new();
    for face in faces {
        let c = face.iter().fold(Vec3::ZERO, |acc, p| acc + *p) * (1.0 / face.len() as f32);
        if pred(c) {
            yes.push(face);
        } else {
            no.push(face);
        }
    }
    (no, yes)
}

/// 把 `wing_from_airfoil` 的输出拆成 (上表面, 下表面)（两端封口归上表面）：
/// 翼型环从尾缘经上表面到前缘再经下表面回到尾缘，环长 m = 2n，前 m 个蒙皮面（每段 2 个三角形）
/// 中段号 i < n 为上表面、i ≥ n 为下表面，最后 2 个面是翼根/翼尖封口。
fn wing_upper_lower(faces: PartFaces) -> (PartFaces, PartFaces) {
    let m = faces.len().saturating_sub(2);
    let n = m / 4;
    let mut upper = Vec::new();
    let mut lower = Vec::new();
    for (i, face) in faces.into_iter().enumerate() {
        if i >= m || i / 2 < n {
            upper.push(face);
        } else {
            lower.push(face);
        }
    }
    (upper, lower)
}

/// NACA 四位翼型的闭合环：x in [0,1] 为弦向、y 为厚度（已按弦长归一化）。
/// `n` 为每表面分段数（闭合环共 2n 个点）；从尾缘出发经上表面到前缘，再经下表面
/// 回到尾缘附近，首尾在尾缘相接（尾缘点只出现一次）。
fn naca4_loop(thickness: f32, camber: f32, camber_pos: f32, n: usize) -> Vec<(f32, f32)> {
    let n = n.max(2);
    let mut upper = Vec::with_capacity(n + 1);
    let mut lower = Vec::with_capacity(n + 1);
    for i in 0..=n {
        let beta = std::f32::consts::PI * i as f32 / n as f32;
        let x = 0.5 * (1.0 - beta.cos());
        let yt = 5.0
            * thickness
            * (0.2969 * x.sqrt() - 0.1260 * x - 0.3516 * x * x + 0.2843 * x * x * x
                - 0.1036 * x * x * x * x);
        let yc = if camber == 0.0 || camber_pos <= 0.0 || camber_pos >= 1.0 {
            0.0
        } else if x < camber_pos {
            camber / (camber_pos * camber_pos) * (2.0 * camber_pos * x - x * x)
        } else {
            camber / ((1.0 - camber_pos) * (1.0 - camber_pos))
                * ((1.0 - 2.0 * camber_pos) + 2.0 * camber_pos * x - x * x)
        };
        upper.push((x, yc + yt));
        lower.push((x, yc - yt));
    }
    let mut loop_ = Vec::with_capacity(2 * n);
    loop_.push(upper[n]);
    loop_.extend(upper[1..n].iter().rev().copied());
    loop_.push(upper[0]);
    loop_.extend(lower[1..n].iter().copied());
    loop_
}

/// 机翼展向站位：前缘坐标 (x_le, y, z) 与弦长。
#[derive(Debug, Clone, Copy)]
pub(crate) struct AirfoilStation {
    pub x_le: f32,
    pub y: f32,
    pub z: f32,
    pub chord: f32,
}

/// 用归一化翼型环放样出一片机翼：每环点对应 root->tip 的蒙皮拆成三角形，
/// 两端面用翼型环多边形封口。翼型厚度方向垂直于展向（水平机翼朝 +z，左右翼一致）。
fn wing_from_airfoil(loop_: &[(f32, f32)], root: AirfoilStation, tip: AirfoilStation) -> PartFaces {
    let dy = tip.y - root.y;
    let dz = tip.z - root.z;
    let span = (dy * dy + dz * dz).sqrt();
    let (mut ty, mut tz) = if span > 1e-6 {
        (-dz / span, dy / span)
    } else {
        (0.0, 1.0)
    };
    if tz < 0.0 {
        ty = -ty;
        tz = -tz;
    }
    let ring = |s: &AirfoilStation| -> Vec<Vec3> {
        loop_
            .iter()
            .map(|&(ax, ay)| {
                Vec3::new(
                    s.x_le + ax * s.chord,
                    s.y + ay * s.chord * ty,
                    s.z + ay * s.chord * tz,
                )
            })
            .collect()
    };
    let r = ring(&root);
    let t = ring(&tip);
    let m = loop_.len();
    let mut faces = Vec::with_capacity(m * 2 + 2);
    for i in 0..m {
        let j = (i + 1) % m;
        faces.push(vec![r[i], t[i], t[j]]);
        faces.push(vec![r[i], t[j], r[j]]);
    }
    faces.push(r);
    faces.push(t.iter().rev().copied().collect());
    faces
}

/// 圆柱棱柱面：轴沿 y（深度方向），旋转 90° 后轴顺风向。
fn prism_faces(radius: f32, half_len: f32, segments: usize) -> Vec<Vec<Vec3>> {
    let ring = |y: f32| -> Vec<Vec3> {
        (0..segments)
            .map(|i| {
                let phi = i as f32 / segments as f32 * std::f32::consts::TAU;
                Vec3::new(radius * phi.cos(), y, radius * phi.sin())
            })
            .collect()
    };
    let y0 = ring(-half_len);
    let y1 = ring(half_len);
    let mut faces = Vec::new();
    for i in 0..segments {
        let j = (i + 1) % segments;
        faces.push(vec![y0[i], y0[j], y1[j], y1[i]]);
    }
    faces.push((0..segments).rev().map(|i| y1[i]).collect());
    faces.push((0..segments).map(|i| y0[i]).collect());
    faces
}

/// 圆锥面：尖朝 -x（初始即尖端迎风），底面在 +x 侧的 y–z 平面内。
fn cone_faces(apex_x: f32, base_x: f32, radius: f32, segments: usize) -> Vec<Vec<Vec3>> {
    let apex = Vec3::new(apex_x, 0.0, 0.0);
    let ring: Vec<Vec3> = (0..segments)
        .map(|i| {
            let phi = i as f32 / segments as f32 * std::f32::consts::TAU;
            Vec3::new(base_x, radius * phi.sin(), radius * phi.cos())
        })
        .collect();
    let mut faces = Vec::new();
    for i in 0..segments {
        let j = (i + 1) % segments;
        faces.push(vec![apex, ring[i], ring[j]]);
    }
    faces.push(ring);
    faces
}

/// 球面经纬网格（只用于绘制；碰撞用精确球 SDF）。
fn sphere_mesh(radius: f32, lons: usize, lats: usize) -> Vec<Vec<Vec3>> {
    let at = |j: usize, i: usize| -> Vec3 {
        let t = -std::f32::consts::FRAC_PI_2 + std::f32::consts::PI * j as f32 / lats as f32;
        let p = (i % lons) as f32 / lons as f32 * std::f32::consts::TAU;
        Vec3::new(
            radius * t.cos() * p.cos(),
            radius * t.sin(),
            radius * t.cos() * p.sin(),
        )
    };
    let mut faces = Vec::new();
    // 中间纬圈（j = 1..lats-1）之间的四边形带。
    for j in 1..lats.saturating_sub(1) {
        for i in 0..lons {
            faces.push(vec![at(j, i), at(j, i + 1), at(j + 1, i + 1), at(j + 1, i)]);
        }
    }
    // 两极：单一极点顶点 + 环上相邻两点组成三角形（不再拼重复顶点多边形）。
    let south = Vec3::new(0.0, -radius, 0.0);
    let north = Vec3::new(0.0, radius, 0.0);
    for i in 0..lons {
        faces.push(vec![south, at(1, i + 1), at(1, i)]);
        faces.push(vec![north, at(lats - 1, i), at(lats - 1, i + 1)]);
    }
    faces
}

/// 把已算好的几何整体放大 `s` 倍：每个面顶点、球半径、平面偏移都乘 `s`（法线方向不变）。
fn scale_profile(profile: &mut BodyProfile, s: f32) {
    for face in &mut profile.faces {
        for p in face {
            *p = *p * s;
        }
    }
    if let Some(r) = &mut profile.ball_radius {
        *r *= s;
    }
    for (_, off) in &mut profile.planes {
        *off *= s;
    }
    for planes in &mut profile.parts {
        for (_, off) in planes {
            *off *= s;
        }
    }
}

/// All wind-tunnel test bodies, in menu order (matches the geometry sim).
pub fn profiles() -> Vec<BodyProfile> {
    let net_faces = |build: fn() -> solids::PolyNet| -> Vec<Vec<Vec3>> {
        let faces: Vec<Vec<Vec3>> = build().faces.into_iter().map(|f| f.folded).collect();
        // 展开图模拟的立体「坐在地面」上；风洞的试验件要居中在原点。
        let total: usize = faces.iter().map(|f| f.len()).sum();
        let center =
            faces.iter().flatten().fold(Vec3::ZERO, |acc, p| acc + *p) * (1.0 / total as f32);
        faces
            .into_iter()
            .map(|face| face.iter().map(|p| *p - center).collect())
            .collect()
    };
    let mut out = vec![
        BodyProfile {
            id: "cube",
            name: "立方体 (cube)",
            color: TEAL,
            cd_base: 1.05,
            faces: net_faces(solids::cube_net),
            ball_radius: None,
            nose_angle: None,
            streamline: 0.0,
            face_materials: None,
            planes: Vec::new(),
            parts: Vec::new(),
        },
        BodyProfile {
            id: "tetrahedron",
            name: "正四面体 (tetrahedron)",
            color: ORANGE,
            cd_base: 0.85,
            faces: net_faces(solids::tetrahedron_net),
            ball_radius: None,
            nose_angle: None,
            streamline: 0.05,
            face_materials: None,
            planes: Vec::new(),
            parts: Vec::new(),
        },
        BodyProfile {
            id: "octahedron",
            name: "正八面体 (octahedron)",
            color: PURPLE,
            cd_base: 0.9,
            faces: net_faces(solids::octahedron_net),
            ball_radius: None,
            nose_angle: None,
            streamline: 0.05,
            face_materials: None,
            planes: Vec::new(),
            parts: Vec::new(),
        },
        BodyProfile {
            id: "pyramid",
            name: "四棱锥 (pyramid)",
            color: AMBER,
            cd_base: 1.1,
            faces: net_faces(solids::pyramid_net),
            ball_radius: None,
            nose_angle: None,
            streamline: 0.05,
            face_materials: None,
            planes: Vec::new(),
            parts: Vec::new(),
        },
        BodyProfile {
            id: "cylinder",
            name: "圆柱 (cylinder)",
            color: BLUE,
            cd_base: 1.0,
            faces: prism_faces(3.0, 4.0, 24),
            ball_radius: None,
            nose_angle: None,
            streamline: 0.0,
            face_materials: None,
            planes: Vec::new(),
            parts: Vec::new(),
        },
        BodyProfile {
            id: "cone",
            name: "圆锥 (cone)",
            color: RED,
            cd_base: 0.75,
            faces: cone_faces(-4.5, 3.0, 3.0, 24),
            ball_radius: None,
            nose_angle: Some(0.0),
            streamline: 0.55,
            face_materials: None,
            planes: Vec::new(),
            parts: Vec::new(),
        },
        BodyProfile {
            id: "sphere",
            name: "球体 (sphere)",
            color: GREEN,
            cd_base: 0.47,
            faces: sphere_mesh(3.0, 24, 10),
            ball_radius: Some(3.0),
            nose_angle: None,
            streamline: 0.0,
            face_materials: None,
            planes: Vec::new(),
            parts: Vec::new(),
        },
    ];

    // ---- 交通工具（复合凸块拼成，机头/车头朝上游 -x） ----
    // F1 赛车：放样车身 + 前翼（两片翼面 + 端板）+ 大尾翼（翼面 + 端板 + 鹅颈支柱）
    // + 4 个外露轮胎 + 座舱/头盔/halo + 侧箱进气口 + 底板/扩散器 + 前后灯。
    // 扁圆截面放样：6 段同长宽比（1.44 宽 × 0.9 高），鼻锥细 -> 座舱宽 -> 引擎盖收窄 -> 尾段。
    let f1_body = loft_x(&[
        LoftSection {
            x: -5.0,
            half_w: 0.03,
            half_h: 0.01875,
            z_center: 0.10,
        },
        LoftSection {
            x: -3.8,
            half_w: 0.18,
            half_h: 0.1125,
            z_center: 0.14,
        },
        LoftSection {
            x: -2.4,
            half_w: 0.42,
            half_h: 0.2625,
            z_center: 0.18,
        },
        LoftSection {
            x: -0.4,
            half_w: 0.72,
            half_h: 0.45,
            z_center: 0.20,
        },
        LoftSection {
            x: 2.0,
            half_w: 0.62,
            half_h: 0.3875,
            z_center: 0.20,
        },
        LoftSection {
            x: 4.4,
            half_w: 0.32,
            half_h: 0.20,
            z_center: 0.16,
        },
    ]);
    let f1_wing_foil = naca4_loop(0.10, 0.0, 0.4, 6);
    let f1_front_wing_main = wing_from_airfoil(
        &f1_wing_foil,
        AirfoilStation {
            x_le: -4.60,
            y: -2.11,
            z: 0.03,
            chord: 0.55,
        },
        AirfoilStation {
            x_le: -4.60,
            y: 2.11,
            z: 0.03,
            chord: 0.55,
        },
    );
    let f1_front_wing_flap = wing_from_airfoil(
        &f1_wing_foil,
        AirfoilStation {
            x_le: -4.15,
            y: -2.10,
            z: 0.14,
            chord: 0.45,
        },
        AirfoilStation {
            x_le: -4.15,
            y: 2.10,
            z: 0.14,
            chord: 0.45,
        },
    );
    let f1_front_endplate_poly = [
        (-4.60, -0.04),
        (-3.68, -0.04),
        (-3.68, 0.18),
        (-4.45, 0.26),
        (-4.60, 0.18),
    ];
    let f1_front_endplate_r = extrude_xz(&f1_front_endplate_poly, 0.05, 2.14);
    let f1_front_endplate_l = extrude_xz(&f1_front_endplate_poly, 0.05, -2.14);
    let f1_rear_foil = naca4_loop(0.14, 0.02, 0.4, 6);
    let f1_rear_wing = wing_from_airfoil(
        &f1_rear_foil,
        AirfoilStation {
            x_le: 3.48,
            y: -1.93,
            z: 2.06,
            chord: 1.0,
        },
        AirfoilStation {
            x_le: 3.48,
            y: 1.93,
            z: 2.06,
            chord: 1.0,
        },
    );
    let f1_rear_endplate_poly = [(3.38, 1.80), (4.60, 1.80), (4.60, 2.24), (3.48, 2.24)];
    let f1_rear_endplate_r = extrude_xz(&f1_rear_endplate_poly, 0.05, 1.95);
    let f1_rear_endplate_l = extrude_xz(&f1_rear_endplate_poly, 0.05, -1.95);
    let f1_pillar_poly = [(3.55, 0.28), (3.95, 0.28), (4.55, 2.08), (4.15, 2.08)];
    let f1_pillar_r = extrude_xz(&f1_pillar_poly, 0.05, 0.32);
    let f1_pillar_l = extrude_xz(&f1_pillar_poly, 0.05, -0.32);
    // 轮胎：沿 y 轴的 16 段圆柱，半径 0.75；后轮更宽；两端封口作为轮毂盖（Engine）。
    let wheel = |cx: f32, y_center: f32, half_len: f32| -> (PartFaces, PartFaces) {
        let mut faces = cylinder_y_at(0.75, y_center - half_len, y_center + half_len, 16, cx, 0.0);
        let caps = faces.split_off(16);
        (faces, caps)
    };
    let (f1_wheel_fl, f1_hub_fl) = wheel(-2.5, -1.65, 0.32);
    let (f1_wheel_fr, f1_hub_fr) = wheel(-2.5, 1.65, 0.32);
    let (f1_wheel_rl, f1_hub_rl) = wheel(2.4, -1.65, 0.45);
    let (f1_wheel_rr, f1_hub_rr) = wheel(2.4, 1.65, 0.45);
    // 悬挂摆臂：每个车轮上下两根细扁叉臂，内端埋进车体、外端穿入轮胎内缘。
    let f1_front_arm_poly = [(-2.75, 0.30), (-2.45, 0.30), (-2.35, 1.44), (-2.65, 1.44)];
    let f1_rear_arm_poly = [(2.20, 0.42), (2.55, 0.42), (2.65, 1.32), (2.30, 1.32)];
    let f1_wishbones = [
        (
            extrude_xy(&f1_front_arm_poly, 0.16, 0.24),
            BodyMaterial::Engine,
        ),
        (
            extrude_xy(&f1_front_arm_poly, -0.06, 0.02),
            BodyMaterial::Engine,
        ),
        (
            extrude_xy(&mirror_y(&f1_front_arm_poly), 0.16, 0.24),
            BodyMaterial::Engine,
        ),
        (
            extrude_xy(&mirror_y(&f1_front_arm_poly), -0.06, 0.02),
            BodyMaterial::Engine,
        ),
        (
            extrude_xy(&f1_rear_arm_poly, 0.16, 0.24),
            BodyMaterial::Engine,
        ),
        (
            extrude_xy(&f1_rear_arm_poly, -0.06, 0.02),
            BodyMaterial::Engine,
        ),
        (
            extrude_xy(&mirror_y(&f1_rear_arm_poly), 0.16, 0.24),
            BodyMaterial::Engine,
        ),
        (
            extrude_xy(&mirror_y(&f1_rear_arm_poly), -0.06, 0.02),
            BodyMaterial::Engine,
        ),
    ];
    // 座舱开口：车身上方的深色四边形面。
    let f1_cockpit = vec![vec![
        Vec3::new(-1.5, -0.28, 0.54),
        Vec3::new(-1.5, 0.28, 0.54),
        Vec3::new(-0.3, 0.30, 0.68),
        Vec3::new(-0.3, -0.30, 0.68),
    ]];
    let mut f1_helmet = extrude_xz(
        &[
            (-1.0, 0.68),
            (-0.40, 0.68),
            (-0.40, 0.84),
            (-0.56, 0.98),
            (-0.84, 0.98),
            (-1.0, 0.84),
        ],
        0.13,
        0.0,
    );
    // 头盔正面（边 5->0 的侧面四边形，索引 2+5）作为面罩（Glass）。
    let f1_visor = vec![f1_helmet.remove(7)];
    // halo 保护架 3 段：前部斜立柱落在座舱前缘车身上，两片侧臂从车身上沿
    // 向上前伸到立柱顶部，三段互相搭接、两端都嵌进车身。
    let f1_halo_front = extrude_xz(
        &[(-1.50, 0.40), (-1.36, 0.40), (-1.10, 1.04), (-1.24, 1.04)],
        0.38,
        0.0,
    );
    let f1_halo_arm_poly = [(-1.28, 1.04), (-1.10, 1.04), (-0.22, 0.56), (-0.36, 0.56)];
    let f1_halo_arm_r = extrude_xz(&f1_halo_arm_poly, 0.04, 0.34);
    let f1_halo_arm_l = extrude_xz(&f1_halo_arm_poly, 0.04, -0.34);
    let mut f1_sidepod_r = extrude_xz(
        &[(-0.9, -0.15), (1.5, -0.15), (1.5, 0.35), (-0.9, 0.35)],
        0.175,
        0.725,
    );
    let mut f1_sidepod_l = extrude_xz(
        &[(-0.9, -0.15), (1.5, -0.15), (1.5, 0.35), (-0.9, 0.35)],
        0.175,
        -0.725,
    );
    // 侧箱前端（边 3->0 的侧面四边形，索引 2+3）是进气口（Dark）。
    let f1_inlet_r = vec![f1_sidepod_r.remove(5)];
    let f1_inlet_l = vec![f1_sidepod_l.remove(5)];
    // 底板、扩散器、前后灯面都是单张四边形面。
    let f1_floor = vec![vec![
        Vec3::new(-3.0, -0.85, -0.26),
        Vec3::new(3.0, -0.85, -0.26),
        Vec3::new(3.0, 0.85, -0.26),
        Vec3::new(-3.0, 0.85, -0.26),
    ]];
    let f1_diffuser = vec![vec![
        Vec3::new(2.4, -0.8, -0.26),
        Vec3::new(4.5, -0.8, -0.08),
        Vec3::new(4.5, 0.8, -0.08),
        Vec3::new(2.4, 0.8, -0.26),
    ]];
    let f1_front_light = vec![vec![
        Vec3::new(-5.002, -0.045, 0.075),
        Vec3::new(-5.002, -0.045, 0.125),
        Vec3::new(-5.002, 0.045, 0.125),
        Vec3::new(-5.002, 0.045, 0.075),
    ]];
    let f1_rear_light = vec![vec![
        Vec3::new(4.402, -0.08, 0.10),
        Vec3::new(4.402, -0.08, 0.22),
        Vec3::new(4.402, 0.08, 0.22),
        Vec3::new(4.402, 0.08, 0.10),
    ]];
    let mut f1_spec = vec![
        (f1_body, BodyMaterial::Body),
        (f1_front_wing_main, BodyMaterial::Body),
        (f1_front_wing_flap, BodyMaterial::Body),
        (f1_front_endplate_r, BodyMaterial::Body),
        (f1_front_endplate_l, BodyMaterial::Body),
        (f1_rear_wing, BodyMaterial::Body),
        (f1_rear_endplate_r, BodyMaterial::Body),
        (f1_rear_endplate_l, BodyMaterial::Body),
        (f1_pillar_r, BodyMaterial::Engine),
        (f1_pillar_l, BodyMaterial::Engine),
        (f1_wheel_fl, BodyMaterial::Tire),
        (f1_wheel_fr, BodyMaterial::Tire),
        (f1_wheel_rl, BodyMaterial::Tire),
        (f1_wheel_rr, BodyMaterial::Tire),
        (f1_hub_fl, BodyMaterial::Engine),
        (f1_hub_fr, BodyMaterial::Engine),
        (f1_hub_rl, BodyMaterial::Engine),
        (f1_hub_rr, BodyMaterial::Engine),
        (f1_cockpit, BodyMaterial::Dark),
        (f1_helmet, BodyMaterial::StripeRed),
        (f1_visor, BodyMaterial::Glass),
        (f1_halo_front, BodyMaterial::Engine),
        (f1_halo_arm_r, BodyMaterial::Engine),
        (f1_halo_arm_l, BodyMaterial::Engine),
        (f1_sidepod_r, BodyMaterial::Body),
        (f1_sidepod_l, BodyMaterial::Body),
        (f1_inlet_r, BodyMaterial::Dark),
        (f1_inlet_l, BodyMaterial::Dark),
        (f1_floor, BodyMaterial::Dark),
        (f1_diffuser, BodyMaterial::Engine),
        (f1_front_light, BodyMaterial::Light),
        (f1_rear_light, BodyMaterial::Light),
    ];
    f1_spec.extend(f1_wishbones);
    let (f1_render_parts, f1_materials) = materialized_parts(f1_spec);
    // 物理凸块（独立于渲染）：主体棱柱 / 鼻锥楔 / 前翼薄板 / 尾翼薄板。
    let f1_physics = vec![
        extrude_xz(
            &[
                (-4.0, -0.22),
                (4.4, -0.22),
                (4.4, 0.42),
                (-0.4, 0.62),
                (-4.0, 0.26),
            ],
            0.7,
            0.0,
        ),
        extrude_xz(&[(-5.0, 0.10), (-4.0, -0.18), (-4.0, 0.30)], 0.12, 0.0),
        extrude_xy(
            &[(-4.6, -2.15), (-3.7, -2.15), (-3.7, 2.15), (-4.6, 2.15)],
            -0.03,
            0.17,
        ),
        extrude_xy(
            &[(3.4, -1.98), (4.6, -1.98), (4.6, 1.98), (3.4, 1.98)],
            1.82,
            2.22,
        ),
    ];
    let (f1_faces, f1_parts) = compound_with_physics(f1_render_parts, f1_physics);
    out.push(BodyProfile {
        id: "race_car",
        name: "F1 赛车 (F1 car)",
        color: RED,
        cd_base: 0.7,
        faces: f1_faces,
        ball_radius: None,
        nose_angle: None,
        streamline: 0.35,
        face_materials: Some(f1_materials),
        planes: Vec::new(),
        parts: f1_parts,
    });

    // 面包车：6 截面超椭圆（n=5）放样方厢车身（前保险杠 -> 短引擎盖 -> 斜挡风玻璃 ->
    // 近竖直侧壁 / 较平车顶的直立车厢 -> 收圆尾门），四个 16 段轮胎 + 轮毂、轮拱、
    // 挡风/侧窗/后窗玻璃、格栅/保险杠、灯与侧滑门细缝。
    let van_exponent = 5.0_f32;
    let van_sections = [
        LoftSection {
            x: -4.45,
            half_w: 1.36,
            half_h: 0.58,
            z_center: -0.67,
        },
        LoftSection {
            x: -4.18,
            half_w: 1.54,
            half_h: 0.64,
            z_center: -0.60,
        },
        LoftSection {
            x: -3.60,
            half_w: 1.62,
            half_h: 0.86,
            z_center: -0.46,
        },
        LoftSection {
            x: -2.35,
            half_w: 1.64,
            half_h: 1.425,
            z_center: 0.075,
        },
        LoftSection {
            x: 3.85,
            half_w: 1.64,
            half_h: 1.425,
            z_center: 0.075,
        },
        LoftSection {
            x: 4.45,
            half_w: 1.56,
            half_h: 1.26,
            z_center: 0.06,
        },
    ];
    let van_body = loft_x_super(&van_sections, LOFT_SEGMENTS, van_exponent);
    // 车轮：半径 0.61、16 段圆柱沿 y 轴；前轴 x=-2.75、后轴 x=2.55，轮心高 z=-0.94。
    // 胎面与两端封口都是 Tire（侧视是黑色胎侧），外侧中心再贴一块 16 边形 Engine 轮毂盖。
    let van_wheel = |cx: f32, y_center: f32| -> PartFaces {
        cylinder_y_at(0.61, y_center - 0.14, y_center + 0.14, 16, cx, -0.94)
    };
    let van_hub = |cx: f32, y: f32| -> PartFaces {
        let r = 0.32;
        vec![
            (0..16)
                .map(|i| {
                    let phi = i as f32 / 16.0 * std::f32::consts::TAU;
                    Vec3::new(cx + r * phi.cos(), y, -0.94 + r * phi.sin())
                })
                .collect(),
        ]
    };
    // 轮拱：每个车轮上方一块深色梯形翼子板眉，内半嵌进车身、外缘略盖过轮胎。
    let van_arch = |cx: f32, y_center: f32| -> PartFaces {
        extrude_xz(
            &[
                (cx - 0.76, -0.42),
                (cx - 0.58, -0.20),
                (cx + 0.58, -0.20),
                (cx + 0.76, -0.42),
            ],
            0.08,
            y_center,
        )
    };
    // 尾门玻璃：贴在平直尾端面（x=4.45）上的大后窗；其余车尾饰件同理贴齐端面。
    let van_rear_window = vec![vec![
        Vec3::new(4.454, -0.88, 0.38),
        Vec3::new(4.454, 0.88, 0.38),
        Vec3::new(4.454, 0.88, 1.05),
        Vec3::new(4.454, -0.88, 1.05),
    ]];
    // 玻璃贴片：沿与车身相同的超椭圆表面略外扩贴紧（角度对齐截面环顶点）。
    // 侧窗取车厢侧壁那一格（φ=0..22.5°，近竖直的一整块玻璃，不再切成水平条带）。
    let van_cabin = &van_sections[3];
    let van_win_angles = [0.0_f32, 22.5];
    let van_window = |side: f32, x0: f32, x1: f32| -> PartFaces {
        let phis: Vec<f32> = if side > 0.0 {
            van_win_angles.iter().map(|d| d.to_radians()).collect()
        } else {
            van_win_angles
                .iter()
                .rev()
                .map(|d| (180.0 - d).to_radians())
                .collect()
        };
        let end = |x: f32| LoftSection {
            x,
            half_w: van_cabin.half_w,
            half_h: van_cabin.half_h,
            z_center: van_cabin.z_center,
        };
        loft_patch_super(&end(x0), &end(x1), &phis, 1.007, van_exponent)
    };
    let van_windshield = loft_patch_super(
        &lerp_loft_section(&van_sections[2], &van_sections[3], 0.15),
        &lerp_loft_section(&van_sections[2], &van_sections[3], 0.90),
        &[45.0_f32, 67.5, 90.0, 112.5, 135.0]
            .iter()
            .map(|d| d.to_radians())
            .collect::<Vec<_>>(),
        1.014,
        van_exponent,
    );
    // 右侧滑门：前后两条竖向细门缝（从门槛附近一直到窗上沿）+ 门把手。
    let van_seam = |x: f32| -> PartFaces {
        let phis: Vec<f32> = [-45.0_f32, -22.5, 0.0, 22.5, 45.0]
            .iter()
            .map(|d| d.to_radians())
            .collect();
        let end = |xx: f32| LoftSection {
            x: xx,
            half_w: van_cabin.half_w,
            half_h: van_cabin.half_h,
            z_center: van_cabin.z_center,
        };
        loft_patch_super(&end(x - 0.02), &end(x + 0.02), &phis, 1.007, van_exponent)
    };
    let van_handle = vec![vec![
        Vec3::new(0.0, 1.648, 0.06),
        Vec3::new(0.42, 1.648, 0.06),
        Vec3::new(0.42, 1.648, 0.17),
        Vec3::new(0.0, 1.648, 0.17),
    ]];
    // 车头/车尾的格栅、保险杠与灯面（贴在前端面 x=-4.45 / 尾端面 x=4.45 外 0.004）。
    let van_grille = vec![vec![
        Vec3::new(-4.454, -0.52, -0.44),
        Vec3::new(-4.454, 0.52, -0.44),
        Vec3::new(-4.454, 0.52, -0.18),
        Vec3::new(-4.454, -0.52, -0.18),
    ]];
    let van_bumper_front = vec![vec![
        Vec3::new(-4.454, -0.95, -0.98),
        Vec3::new(-4.454, 0.95, -0.98),
        Vec3::new(-4.454, 0.95, -0.72),
        Vec3::new(-4.454, -0.95, -0.72),
    ]];
    let van_bumper_rear = vec![vec![
        Vec3::new(4.454, -0.75, -1.04),
        Vec3::new(4.454, 0.75, -1.04),
        Vec3::new(4.454, 0.75, -0.85),
        Vec3::new(4.454, -0.75, -0.85),
    ]];
    let van_headlamp = |y_sign: f32| -> PartFaces {
        vec![vec![
            Vec3::new(-4.454, y_sign * 0.52, -0.34),
            Vec3::new(-4.454, y_sign * 0.84, -0.34),
            Vec3::new(-4.454, y_sign * 0.84, -0.22),
            Vec3::new(-4.454, y_sign * 0.52, -0.22),
        ]]
    };
    let van_taillamp = |y_sign: f32| -> PartFaces {
        vec![vec![
            Vec3::new(4.454, y_sign * 1.05, -0.28),
            Vec3::new(4.454, y_sign * 1.42, -0.28),
            Vec3::new(4.454, y_sign * 1.42, 0.35),
            Vec3::new(4.454, y_sign * 1.05, 0.35),
        ]]
    };
    let van_spec = vec![
        (van_body, BodyMaterial::Body),
        (van_wheel(-2.75, -1.50), BodyMaterial::Tire),
        (van_wheel(-2.75, 1.50), BodyMaterial::Tire),
        (van_wheel(2.55, -1.50), BodyMaterial::Tire),
        (van_wheel(2.55, 1.50), BodyMaterial::Tire),
        (van_hub(-2.75, 1.644), BodyMaterial::Engine),
        (van_hub(-2.75, -1.644), BodyMaterial::Engine),
        (van_hub(2.55, 1.644), BodyMaterial::Engine),
        (van_hub(2.55, -1.644), BodyMaterial::Engine),
        (van_arch(-2.75, -1.67), BodyMaterial::Dark),
        (van_arch(-2.75, 1.67), BodyMaterial::Dark),
        (van_arch(2.55, -1.67), BodyMaterial::Dark),
        (van_arch(2.55, 1.67), BodyMaterial::Dark),
        (van_window(1.0, -2.05, -0.55), BodyMaterial::Glass),
        (van_window(1.0, -0.25, 1.65), BodyMaterial::Glass),
        (van_window(1.0, 1.85, 3.45), BodyMaterial::Glass),
        (van_window(-1.0, -2.05, -0.55), BodyMaterial::Glass),
        (van_window(-1.0, -0.25, 1.65), BodyMaterial::Glass),
        (van_window(-1.0, 1.85, 3.45), BodyMaterial::Glass),
        (van_windshield, BodyMaterial::Glass),
        (van_rear_window, BodyMaterial::Glass),
        (van_seam(-0.40), BodyMaterial::Dark),
        (van_seam(1.75), BodyMaterial::Dark),
        (van_handle, BodyMaterial::Dark),
        (van_grille, BodyMaterial::Dark),
        (van_bumper_front, BodyMaterial::Dark),
        (van_bumper_rear, BodyMaterial::Dark),
        (van_headlamp(1.0), BodyMaterial::Light),
        (van_headlamp(-1.0), BodyMaterial::Light),
        (van_taillamp(1.0), BodyMaterial::Light),
        (van_taillamp(-1.0), BodyMaterial::Light),
    ];
    // 物理凸块（独立于渲染，3 个粗略凸块）：车厢盒 / 车头楔（保险杠+引擎盖+挡风斜面）/ 底盘。
    let van_physics = vec![
        extrude_xz(
            &[(-2.4, -0.78), (4.0, -0.78), (4.0, 0.94), (-2.4, 0.94)],
            1.45,
            0.0,
        ),
        extrude_xz(
            &[
                (-4.45, -0.85),
                (-2.35, -0.75),
                (-2.35, 1.40),
                (-4.45, -0.15),
            ],
            1.55,
            0.0,
        ),
        extrude_xz(
            &[(-4.0, -1.36), (4.2, -1.36), (4.2, -0.55), (-4.0, -0.55)],
            1.50,
            0.0,
        ),
    ];
    let (van_render_parts, van_materials) = materialized_parts(van_spec);
    let (van_faces, van_parts) = compound_with_physics(van_render_parts, van_physics);
    out.push(BodyProfile {
        id: "van",
        name: "面包车 (van)",
        color: AMBER,
        cd_base: 0.7,
        faces: van_faces,
        ball_radius: None,
        nose_angle: None,
        streamline: 0.0,
        face_materials: Some(van_materials),
        planes: Vec::new(),
        parts: van_parts,
    });

    // 民航客机：8 截面放样旋转机身（圆机头 -> 等径客舱 -> 收细上翘尾锥）+
    // NACA 翼型后掠机翼（小上反、翼梢小翼）+ 平尾 + 垂尾条纹 +
    // 两台翼下短舱（放样圆柱 + 进气唇口 + 深色内壁）挂翼下，比例贴近窄体客机。
    let air_sections = [
        LoftSection {
            x: -5.20,
            half_w: 0.08,
            half_h: 0.08,
            z_center: 0.10,
        },
        LoftSection {
            x: -5.02,
            half_w: 0.24,
            half_h: 0.24,
            z_center: 0.10,
        },
        LoftSection {
            x: -4.78,
            half_w: 0.40,
            half_h: 0.40,
            z_center: 0.10,
        },
        LoftSection {
            x: -4.45,
            half_w: 0.53,
            half_h: 0.53,
            z_center: 0.10,
        },
        LoftSection {
            x: -4.00,
            half_w: 0.58,
            half_h: 0.58,
            z_center: 0.10,
        },
        LoftSection {
            x: 0.90,
            half_w: 0.58,
            half_h: 0.58,
            z_center: 0.10,
        },
        LoftSection {
            x: 2.70,
            half_w: 0.46,
            half_h: 0.46,
            z_center: 0.24,
        },
        LoftSection {
            x: 4.80,
            half_w: 0.05,
            half_h: 0.05,
            z_center: 0.62,
        },
    ];
    let air_fuselage = loft_x_segments(&air_sections, 12);
    // 驾驶舱窗带：机头上部左右两块风挡，中间留一道机身色中柱。
    let air_cockpit_span = (
        lerp_loft_section(&air_sections[3], &air_sections[4], 0.15),
        lerp_loft_section(&air_sections[3], &air_sections[4], 0.85),
    );
    let air_cockpit_r = loft_patch(
        &air_cockpit_span.0,
        &air_cockpit_span.1,
        &[48.0_f32, 67.5, 85.0]
            .iter()
            .map(|d| d.to_radians())
            .collect::<Vec<_>>(),
        1.035,
    );
    let air_cockpit_l = loft_patch(
        &air_cockpit_span.0,
        &air_cockpit_span.1,
        &[95.0_f32, 112.5, 132.0]
            .iter()
            .map(|d| d.to_radians())
            .collect::<Vec<_>>(),
        1.035,
    );
    // 客舱两侧的窗带（前后两段，中间留舱门间隔）。
    let air_window = |phi_center_deg: f32, x0: f32, x1: f32| -> PartFaces {
        let c = phi_center_deg.to_radians();
        let d = 11.25_f32.to_radians();
        let end = |x: f32| LoftSection {
            x,
            half_w: 0.58,
            half_h: 0.58,
            z_center: 0.10,
        };
        loft_patch(&end(x0), &end(x1), &[c - d, c + d], 1.04)
    };
    // 机翼：NACA 2412（12% 厚、2% 弯度）翼型蒙皮，后掠约 24°，翼尖上反 0.26。
    let air_wing_foil = naca4_loop(0.12, 0.02, 0.4, 8);
    let air_wing_r = wing_from_airfoil(
        &air_wing_foil,
        AirfoilStation {
            x_le: -0.85,
            y: 0.40,
            z: -0.20,
            chord: 2.0,
        },
        AirfoilStation {
            x_le: 1.04,
            y: 4.55,
            z: 0.06,
            chord: 0.55,
        },
    );
    let air_wing_l = wing_from_airfoil(
        &air_wing_foil,
        AirfoilStation {
            x_le: -0.85,
            y: -0.40,
            z: -0.20,
            chord: 2.0,
        },
        AirfoilStation {
            x_le: 1.04,
            y: -4.55,
            z: 0.06,
            chord: 0.55,
        },
    );
    // 翼梢小翼：翼尖处后掠的薄竖片。
    let air_winglet_poly = [(1.05, 0.03), (1.58, 0.03), (1.62, 0.64), (1.30, 0.64)];
    let air_winglet_r = extrude_xz(&air_winglet_poly, 0.035, 4.55);
    let air_winglet_l = extrude_xz(&air_winglet_poly, 0.035, -4.55);
    // 水平尾翼：小型对称翼型（NACA 0010），后掠，带上反角。
    let air_stab_foil = naca4_loop(0.10, 0.0, 0.4, 4);
    let air_stab_r = wing_from_airfoil(
        &air_stab_foil,
        AirfoilStation {
            x_le: 3.35,
            y: 0.16,
            z: 0.50,
            chord: 0.75,
        },
        AirfoilStation {
            x_le: 4.05,
            y: 1.85,
            z: 0.66,
            chord: 0.36,
        },
    );
    let air_stab_l = wing_from_airfoil(
        &air_stab_foil,
        AirfoilStation {
            x_le: 3.35,
            y: -0.16,
            z: 0.50,
            chord: 0.75,
        },
        AirfoilStation {
            x_le: 4.05,
            y: -1.85,
            z: 0.66,
            chord: 0.36,
        },
    );
    // 垂尾：后掠梯形薄片，两侧上部刷 StripeBlue 条纹。
    let air_fin = extrude_xz(
        &[(2.30, 0.45), (4.15, 0.55), (4.55, 2.35), (3.65, 2.35)],
        0.07,
        0.0,
    );
    let air_fin_stripe = |y: f32| -> PartFaces {
        vec![vec![
            Vec3::new(3.22, y, 1.70),
            Vec3::new(4.36, y, 1.70),
            Vec3::new(4.50, y, 2.35),
            Vec3::new(3.70, y, 2.35),
        ]]
    };
    // 发动机短舱：10 段放样圆柱（进气唇口 -> 最大直径 -> 尾喷口收细），挂在左右翼下
    // y=±1.90、z=-0.46；去掉实心前盖，换成收进的深色进气内壁与压气机盘，尾喷口也涂深色。
    let air_nacelle = |y_center: f32| -> (PartFaces, PartFaces) {
        let segs = 10;
        let mut outer = loft_x_segments(
            &[
                LoftSection {
                    x: 0.00,
                    half_w: 0.31,
                    half_h: 0.31,
                    z_center: 0.0,
                },
                LoftSection {
                    x: 0.22,
                    half_w: 0.35,
                    half_h: 0.35,
                    z_center: 0.0,
                },
                LoftSection {
                    x: 1.45,
                    half_w: 0.35,
                    half_h: 0.35,
                    z_center: 0.0,
                },
                LoftSection {
                    x: 1.85,
                    half_w: 0.24,
                    half_h: 0.24,
                    z_center: 0.0,
                },
            ],
            segs,
        );
        outer.remove(outer.len() - 2);
        let ring = |x: f32, r: f32| -> Vec<Vec3> {
            (0..segs)
                .map(|i| {
                    let phi = i as f32 / segs as f32 * std::f32::consts::TAU;
                    Vec3::new(-0.90 + x, y_center + r * phi.cos(), -0.46 + r * phi.sin())
                })
                .collect()
        };
        let lip = ring(0.0, 0.31);
        let throat = ring(0.28, 0.23);
        let mut dark = Vec::new();
        for i in 0..segs {
            let j = (i + 1) % segs;
            dark.push(vec![lip[i], lip[j], throat[j], throat[i]]);
        }
        dark.push(throat.iter().rev().copied().collect());
        if let Some(exhaust) = outer.pop() {
            dark.push(
                exhaust
                    .iter()
                    .map(|p| *p + Vec3::new(-0.90, y_center, -0.46))
                    .collect(),
            );
        }
        (translated(outer, Vec3::new(-0.90, y_center, -0.46)), dark)
    };
    let (air_nacelle_r, air_intake_r) = air_nacelle(1.90);
    let (air_nacelle_l, air_intake_l) = air_nacelle(-1.90);
    // 挂架：短舱顶到机翼下表面之间的薄楔。
    let air_pylon_poly = [(0.05, -0.20), (0.85, -0.20), (1.00, -0.06), (0.20, -0.06)];
    let air_pylon_r = extrude_xz(&air_pylon_poly, 0.045, 1.90);
    let air_pylon_l = extrude_xz(&air_pylon_poly, 0.045, -1.90);
    let air_spec = vec![
        (air_fuselage, BodyMaterial::Body),
        (air_wing_r, BodyMaterial::Body),
        (air_wing_l, BodyMaterial::Body),
        (air_winglet_r, BodyMaterial::Body),
        (air_winglet_l, BodyMaterial::Body),
        (air_stab_r, BodyMaterial::Body),
        (air_stab_l, BodyMaterial::Body),
        (air_fin, BodyMaterial::Body),
        (air_fin_stripe(0.076), BodyMaterial::StripeBlue),
        (air_fin_stripe(-0.076), BodyMaterial::StripeBlue),
        (air_pylon_r, BodyMaterial::Body),
        (air_pylon_l, BodyMaterial::Body),
        (air_nacelle_r, BodyMaterial::Engine),
        (air_intake_r, BodyMaterial::Dark),
        (air_nacelle_l, BodyMaterial::Engine),
        (air_intake_l, BodyMaterial::Dark),
        (air_cockpit_r, BodyMaterial::Glass),
        (air_cockpit_l, BodyMaterial::Glass),
        (air_window(0.0, -3.5, -1.0), BodyMaterial::Glass),
        (air_window(0.0, -0.5, 0.6), BodyMaterial::Glass),
        (air_window(180.0, -3.5, -1.0), BodyMaterial::Glass),
        (air_window(180.0, -0.5, 0.6), BodyMaterial::Glass),
    ];
    // 物理凸块（独立于渲染，4 个粗略凸块）：机身粗圆柱 / 机翼薄板 / 平尾薄板 / 垂尾薄板。
    let air_physics = vec![
        cylinder_x_at(0.58, -4.7, 3.2, 16, 0.0, 0.10),
        extrude_xy(
            &[(-0.95, -0.4), (-0.95, 0.4), (1.70, 4.6), (1.70, -4.6)],
            -0.30,
            0.12,
        ),
        extrude_xy(
            &[(3.35, -0.3), (4.55, -1.9), (4.55, 1.9), (3.35, 0.3)],
            0.40,
            0.72,
        ),
        extrude_xz(
            &[(2.5, 0.5), (4.2, 0.5), (4.55, 2.35), (3.65, 2.35)],
            0.08,
            0.0,
        ),
    ];
    let (air_render_parts, air_materials) = materialized_parts(air_spec);
    let (air_faces, air_parts) = compound_with_physics(air_render_parts, air_physics);
    out.push(BodyProfile {
        id: "airliner",
        name: "民航客机 (airliner)",
        color: BLUE,
        cd_base: 0.38,
        faces: air_faces,
        ball_radius: None,
        nose_angle: Some(0.0),
        streamline: 0.8,
        face_materials: Some(air_materials),
        planes: Vec::new(),
        parts: air_parts,
    });

    // F-16 战斗机：放样雷达罩/机身（尖锥圆滑过渡 -> 单发圆机身 -> 尾锥）+ 气泡座舱
    // （风挡 + 深色舱框 + 前段 Glass 主舱盖 + 后段机身色机背整流脊）+ 边条翼（NACA 0004）+
    // 切尖三角主翼（NACA 0006）+
    // 翼尖挂轨 + 全动平尾（NACA 0005）+ 单大垂尾（NACA 0008，StripeRed，翼尖 StripeBlue）+
    // 腹部进气道（Dark 内壁与喉道）+ 单发尾喷口（Engine 外套 + Dark 内锥）+ 空速管。
    let f16_canopy_ratio = 0.85_f32;
    let f16_sec = |x: f32, h: f32, zc: f32| -> LoftSection {
        LoftSection {
            x,
            half_w: h * f16_canopy_ratio,
            half_h: h,
            z_center: zc,
        }
    };
    let f16_fuselage = loft_x_segments(
        &[
            LoftSection {
                x: -5.00,
                half_w: 0.020,
                half_h: 0.020,
                z_center: -0.06,
            },
            LoftSection {
                x: -4.70,
                half_w: 0.120,
                half_h: 0.120,
                z_center: -0.04,
            },
            LoftSection {
                x: -4.20,
                half_w: 0.280,
                half_h: 0.280,
                z_center: -0.01,
            },
            LoftSection {
                x: -3.60,
                half_w: 0.410,
                half_h: 0.410,
                z_center: 0.02,
            },
            LoftSection {
                x: -2.40,
                half_w: 0.550,
                half_h: 0.550,
                z_center: 0.05,
            },
            LoftSection {
                x: -0.60,
                half_w: 0.640,
                half_h: 0.640,
                z_center: 0.06,
            },
            LoftSection {
                x: 1.60,
                half_w: 0.600,
                half_h: 0.600,
                z_center: 0.06,
            },
            LoftSection {
                x: 3.30,
                half_w: 0.420,
                half_h: 0.420,
                z_center: 0.04,
            },
            LoftSection {
                x: 3.85,
                half_w: 0.340,
                half_h: 0.340,
                z_center: 0.02,
            },
        ],
        12,
    );
    let f16_windshield = {
        let mut faces =
            loft_x_segments(&[f16_sec(-2.70, 0.08, 0.56), f16_sec(-2.25, 0.30, 0.72)], 8);
        faces.remove(faces.len() - 1); // 后端面藏在舱框/主舱里
        faces
    };
    let f16_canopy_frame = {
        let mut faces = loft_x_segments(
            &[
                LoftSection {
                    x: -2.25,
                    half_w: 0.255 * 1.06,
                    half_h: 0.30 * 1.06,
                    z_center: 0.72,
                },
                LoftSection {
                    x: -2.17,
                    half_w: 0.255 * 1.06,
                    half_h: 0.30 * 1.06,
                    z_center: 0.72,
                },
            ],
            8,
        );
        faces.remove(faces.len() - 1); // 后端封口
        faces.remove(faces.len() - 1); // 前端封口（风挡接缝处）
        faces
    };
    // 主舱盖只保留前段气泡（透光玻璃到 x=-0.35）；后段收细部分是机身色机背整流脊。
    let f16_canopy_bubble = {
        let mut faces = loft_x_segments(
            &[
                f16_sec(-2.17, 0.30, 0.72),
                f16_sec(-1.40, 0.50, 0.82),
                f16_sec(-0.35, 0.46, 0.80),
            ],
            8,
        );
        faces.remove(faces.len() - 1); // 后端封口（与整流脊共环相接）
        faces.remove(faces.len() - 1); // 前端封口（被风挡/舱框挡住）
        faces
    };
    let f16_canopy_spine = {
        let mut faces = loft_x_segments(
            &[
                f16_sec(-0.35, 0.46, 0.80),
                f16_sec(0.35, 0.28, 0.68),
                f16_sec(0.90, 0.10, 0.54),
            ],
            8,
        );
        faces.remove(faces.len() - 2); // 前端封口（与舱盖共环相接）
        faces
    };
    let f16_wing_foil = naca4_loop(0.06, 0.0, 0.4, 6);
    let f16_wing_r = wing_from_airfoil(
        &f16_wing_foil,
        AirfoilStation {
            x_le: -1.55,
            y: 0.50,
            z: -0.02,
            chord: 2.90,
        },
        AirfoilStation {
            x_le: 1.00,
            y: 3.15,
            z: 0.04,
            chord: 0.72,
        },
    );
    let f16_wing_l = wing_from_airfoil(
        &f16_wing_foil,
        AirfoilStation {
            x_le: -1.55,
            y: -0.50,
            z: -0.02,
            chord: 2.90,
        },
        AirfoilStation {
            x_le: 1.00,
            y: -3.15,
            z: 0.04,
            chord: 0.72,
        },
    );
    // 翼尖挂轨（AIM-9 发射轨）：细长圆柱顺风向。
    let f16_rail_r = cylinder_x_at(0.055, 0.70, 2.30, 8, 3.22, 0.045);
    let f16_rail_l = cylinder_x_at(0.055, 0.70, 2.30, 8, -3.22, 0.045);
    // 边条翼（LERX）：从机头两侧延伸到主翼根的薄翼型三角条。
    let f16_lerx_foil = naca4_loop(0.04, 0.0, 0.4, 3);
    let f16_lerx_r = wing_from_airfoil(
        &f16_lerx_foil,
        AirfoilStation {
            x_le: -3.05,
            y: 0.42,
            z: 0.04,
            chord: 2.35,
        },
        AirfoilStation {
            x_le: -1.45,
            y: 1.05,
            z: 0.06,
            chord: 1.55,
        },
    );
    let f16_lerx_l = wing_from_airfoil(
        &f16_lerx_foil,
        AirfoilStation {
            x_le: -3.05,
            y: -0.42,
            z: 0.04,
            chord: 2.35,
        },
        AirfoilStation {
            x_le: -1.45,
            y: -1.05,
            z: 0.06,
            chord: 1.55,
        },
    );
    // 全动水平尾翼：后掠切尖三角，薄翼型。
    let f16_stab_foil = naca4_loop(0.05, 0.0, 0.4, 4);
    let f16_stab_r = wing_from_airfoil(
        &f16_stab_foil,
        AirfoilStation {
            x_le: 1.95,
            y: 0.42,
            z: 0.10,
            chord: 1.80,
        },
        AirfoilStation {
            x_le: 3.15,
            y: 2.35,
            z: 0.02,
            chord: 0.75,
        },
    );
    let f16_stab_l = wing_from_airfoil(
        &f16_stab_foil,
        AirfoilStation {
            x_le: 1.95,
            y: -0.42,
            z: 0.10,
            chord: 1.80,
        },
        AirfoilStation {
            x_le: 3.15,
            y: -2.35,
            z: 0.02,
            chord: 0.75,
        },
    );
    // 单大垂尾：NACA 0008 翼型竖立在中线，根部埋入尾段机身。
    let f16_fin_foil = naca4_loop(0.08, 0.0, 0.4, 6);
    let f16_fin = wing_from_airfoil(
        &f16_fin_foil,
        AirfoilStation {
            x_le: 1.05,
            y: 0.0,
            z: 0.35,
            chord: 2.55,
        },
        AirfoilStation {
            x_le: 2.85,
            y: 0.0,
            z: 2.45,
            chord: 0.85,
        },
    );
    // 垂尾翼尖的 StripeBlue 条纹：略厚于垂尾的同翼型短翼段，包住翼尖。
    let f16_fin_tip_foil = naca4_loop(0.10, 0.0, 0.4, 3);
    let f16_fin_tip = wing_from_airfoil(
        &f16_fin_tip_foil,
        AirfoilStation {
            x_le: 2.507,
            y: 0.0,
            z: 2.05,
            chord: 1.174,
        },
        AirfoilStation {
            x_le: 2.85,
            y: 0.0,
            z: 2.45,
            chord: 0.85,
        },
    );
    // 腹部进气道：超椭圆放样（前盖打开）+ 收进的 Dark 内壁与喉道。
    let f16_intake_outer = {
        let mut faces = loft_x_super(
            &[
                LoftSection {
                    x: -2.95,
                    half_w: 0.272,
                    half_h: 0.200,
                    z_center: -0.44,
                },
                LoftSection {
                    x: -2.55,
                    half_w: 0.340,
                    half_h: 0.250,
                    z_center: -0.48,
                },
                LoftSection {
                    x: 1.10,
                    half_w: 0.340,
                    half_h: 0.250,
                    z_center: -0.48,
                },
            ],
            10,
            4.0,
        );
        faces.remove(faces.len() - 2); // 打开前端进气口
        faces
    };
    let f16_intake_inner = {
        let lip = LoftSection {
            x: -2.93,
            half_w: 0.272 * 0.96,
            half_h: 0.200 * 0.96,
            z_center: -0.44,
        };
        let throat = LoftSection {
            x: -2.35,
            half_w: 0.200,
            half_h: 0.147,
            z_center: -0.46,
        };
        let phis: Vec<f32> = (0..=10)
            .map(|i| i as f32 / 10.0 * std::f32::consts::TAU)
            .collect();
        let mut faces = loft_patch_super(&lip, &throat, &phis, 1.0, 4.0);
        faces.push(loft_ring_n(&throat, 10, 4.0));
        faces
    };
    // 单发尾喷口：Engine 外套筒（两端开口）+ 收进的 Dark 内锥与喉道盖。
    let f16_nozzle = {
        let mut faces = loft_x_segments(
            &[
                LoftSection {
                    x: 3.65,
                    half_w: 0.37,
                    half_h: 0.37,
                    z_center: 0.02,
                },
                LoftSection {
                    x: 4.58,
                    half_w: 0.46,
                    half_h: 0.46,
                    z_center: 0.02,
                },
            ],
            12,
        );
        faces.remove(faces.len() - 1);
        faces.remove(faces.len() - 1);
        faces
    };
    let f16_nozzle_inner = {
        let mut faces = loft_x_segments(
            &[
                LoftSection {
                    x: 3.95,
                    half_w: 0.20,
                    half_h: 0.20,
                    z_center: 0.02,
                },
                LoftSection {
                    x: 4.56,
                    half_w: 0.44,
                    half_h: 0.44,
                    z_center: 0.02,
                },
            ],
            12,
        );
        faces.remove(faces.len() - 1); // 尾端开口，露出深色内壁与喉道
        faces
    };
    let f16_pitot = cylinder_x_at(0.022, -5.38, -4.96, 6, 0.0, -0.06);
    let f16_spec = vec![
        (f16_fuselage, BodyMaterial::Body),
        (f16_windshield, BodyMaterial::Glass),
        (f16_canopy_frame, BodyMaterial::Dark),
        (f16_canopy_bubble, BodyMaterial::Glass),
        (f16_canopy_spine, BodyMaterial::Body),
        (f16_wing_r, BodyMaterial::Body),
        (f16_wing_l, BodyMaterial::Body),
        (f16_rail_r, BodyMaterial::Body),
        (f16_rail_l, BodyMaterial::Body),
        (f16_lerx_r, BodyMaterial::Body),
        (f16_lerx_l, BodyMaterial::Body),
        (f16_stab_r, BodyMaterial::Body),
        (f16_stab_l, BodyMaterial::Body),
        (f16_fin, BodyMaterial::StripeRed),
        (f16_fin_tip, BodyMaterial::StripeBlue),
        (f16_intake_outer, BodyMaterial::Body),
        (f16_intake_inner, BodyMaterial::Dark),
        (f16_nozzle, BodyMaterial::Engine),
        (f16_nozzle_inner, BodyMaterial::Dark),
        (f16_pitot, BodyMaterial::Dark),
    ];
    // 物理凸块（独立于渲染，3 个）：机身粗圆柱 / 机翼薄板 / 垂尾薄板。
    let f16_physics = vec![
        cylinder_x_at(0.58, -3.40, 3.85, 12, 0.0, 0.05),
        extrude_xy(
            &[(-1.55, -0.50), (-1.55, 0.50), (1.72, 3.20), (1.72, -3.20)],
            -0.06,
            0.10,
        ),
        extrude_xz(
            &[(1.05, 0.35), (3.60, 0.35), (3.70, 2.45), (2.85, 2.45)],
            0.10,
            0.0,
        ),
    ];
    let (f16_render_parts, f16_materials) = materialized_parts(f16_spec);
    let (f16_faces, f16_parts) = compound_with_physics(f16_render_parts, f16_physics);
    out.push(BodyProfile {
        id: "f16",
        name: "F-16 战斗机 (F-16 fighter)",
        color: STEEL,
        cd_base: 0.45,
        faces: f16_faces,
        ball_radius: None,
        nose_angle: Some(0.0),
        streamline: 0.62,
        face_materials: Some(f16_materials),
        planes: Vec::new(),
        parts: f16_parts,
    });

    // 歼-20 战斗机：修长机头与宽扁超椭圆隐身机身共用一条 n=3 放样（无台阶）+ Glass 座舱 + 薄翼型鸭翼 +
    // 大后掠 NACA 三角翼 + 外倾双垂尾（NACA 0006，由翼型放样沿外倾轴竖起）+ 腹鳍 +
    // 两侧 DSI 进气道（Dark 内壁）+ 双发尾喷口（Engine 外套 + Dark 内锥）+ 尾刺 + 低可视涂装。
    // 比例按 wiki（长 21.2 / 翼展 13.01 / 高 4.69）：span/L 0.61、H/L 0.22——机身比旧版更扁、垂尾更矮。
    let j20_loft = |x: f32, half_w: f32, half_h: f32, z_center: f32| LoftSection {
        x,
        half_w,
        half_h,
        z_center,
    };
    let j20_nose_sections = [
        j20_loft(-5.30, 0.028, 0.016, 0.00),
        j20_loft(-4.85, 0.210, 0.120, 0.00),
        j20_loft(-4.05, 0.476, 0.272, 0.010),
    ];
    // 各截面宽高比恒为 1.75（宽扁隐身机身）：相邻环四边共面，放样不拆三角形（守面预算）。
    let j20_body_sections = [
        j20_loft(-2.80, 0.560, 0.320, 0.02),
        j20_loft(-1.20, 0.728, 0.416, 0.03),
        j20_loft(1.20, 0.784, 0.448, 0.03),
        j20_loft(2.90, 0.756, 0.432, 0.02),
        j20_loft(4.30, 0.476, 0.272, 0.01),
    ];
    // 机头与机身合成一条连续超椭圆（n=3）放样：x=-2.80 处两段共用同一截面，过渡齐平。
    let j20_fuselage_sections: Vec<LoftSection> = j20_nose_sections
        .iter()
        .chain(j20_body_sections.iter())
        .map(|s| j20_loft(s.x, s.half_w, s.half_h, s.z_center))
        .collect();
    let j20_fuselage = loft_x_super(&j20_fuselage_sections, 12, 3.0);
    let j20_canopy_ratio = 0.72_f32;
    let j20_sec = |x: f32, h: f32, zc: f32| -> LoftSection {
        LoftSection {
            x,
            half_w: h * j20_canopy_ratio,
            half_h: h,
            z_center: zc,
        }
    };
    let j20_canopy = loft_x_segments(
        &[
            j20_sec(-3.95, 0.07, 0.26),
            j20_sec(-3.45, 0.22, 0.39),
            j20_sec(-2.55, 0.36, 0.46),
            j20_sec(-1.45, 0.27, 0.42),
            j20_sec(-0.70, 0.08, 0.33),
        ],
        8,
    );
    // 鸭翼：薄翼型（NACA 0005），位于座舱后两侧。
    let j20_canard_foil = naca4_loop(0.05, 0.0, 0.4, 4);
    let j20_canard_r = wing_from_airfoil(
        &j20_canard_foil,
        AirfoilStation {
            x_le: -2.75,
            y: 0.45,
            z: 0.18,
            chord: 1.35,
        },
        AirfoilStation {
            x_le: -1.75,
            y: 1.60,
            z: 0.12,
            chord: 0.55,
        },
    );
    let j20_canard_l = wing_from_airfoil(
        &j20_canard_foil,
        AirfoilStation {
            x_le: -2.75,
            y: -0.45,
            z: 0.18,
            chord: 1.35,
        },
        AirfoilStation {
            x_le: -1.75,
            y: -1.60,
            z: 0.12,
            chord: 0.55,
        },
    );
    // 大后掠三角主翼：NACA 0006 薄翼，翼尖略下反。
    let j20_wing_foil = naca4_loop(0.06, 0.0, 0.4, 8);
    let j20_wing_r = wing_from_airfoil(
        &j20_wing_foil,
        AirfoilStation {
            x_le: -1.20,
            y: 0.55,
            z: 0.02,
            chord: 3.60,
        },
        AirfoilStation {
            x_le: 2.05,
            y: 3.25,
            z: -0.02,
            chord: 0.85,
        },
    );
    let j20_wing_l = wing_from_airfoil(
        &j20_wing_foil,
        AirfoilStation {
            x_le: -1.20,
            y: -0.55,
            z: 0.02,
            chord: 3.60,
        },
        AirfoilStation {
            x_le: 2.05,
            y: -3.25,
            z: -0.02,
            chord: 0.85,
        },
    );
    // 外倾双垂尾：NACA 0006 翼型沿外倾轴（约 28°）放样，前后缘随翼型厚度收尖；顶端 z 1.72（H/L 0.22）。
    let j20_fin_foil = naca4_loop(0.06, 0.0, 0.4, 4);
    let j20_fin_r = wing_from_airfoil(
        &j20_fin_foil,
        AirfoilStation {
            x_le: 2.10,
            y: 0.52,
            z: 0.26,
            chord: 1.65,
        },
        AirfoilStation {
            x_le: 3.05,
            y: 1.30,
            z: 1.72,
            chord: 0.72,
        },
    );
    let j20_fin_l = wing_from_airfoil(
        &j20_fin_foil,
        AirfoilStation {
            x_le: 2.10,
            y: -0.52,
            z: 0.26,
            chord: 1.65,
        },
        AirfoilStation {
            x_le: 3.05,
            y: -1.30,
            z: 1.72,
            chord: 0.72,
        },
    );
    // 腹鳍：尾段机身下方的一对小型翼型薄片。
    let j20_ventral_foil = naca4_loop(0.05, 0.0, 0.4, 3);
    let j20_ventral_r = wing_from_airfoil(
        &j20_ventral_foil,
        AirfoilStation {
            x_le: 2.35,
            y: 0.42,
            z: -0.26,
            chord: 1.10,
        },
        AirfoilStation {
            x_le: 3.15,
            y: 0.66,
            z: -0.56,
            chord: 0.50,
        },
    );
    let j20_ventral_l = wing_from_airfoil(
        &j20_ventral_foil,
        AirfoilStation {
            x_le: 2.35,
            y: -0.42,
            z: -0.26,
            chord: 1.10,
        },
        AirfoilStation {
            x_le: 3.15,
            y: -0.66,
            z: -0.56,
            chord: 0.50,
        },
    );
    // 两侧 DSI 进气道：超椭圆放样短舱（前盖打开）+ 收进的 Dark 内壁与喉道。
    let j20_inlet = |y_center: f32| -> (PartFaces, PartFaces) {
        // 外壳各截面宽高比恒为 1/1.12（四边共面不拆三角形）。
        let mut outer = loft_x_super(
            &[
                LoftSection {
                    x: -2.35,
                    half_w: 0.160,
                    half_h: 0.160 * 1.12,
                    z_center: -0.13,
                },
                LoftSection {
                    x: -1.95,
                    half_w: 0.250,
                    half_h: 0.250 * 1.12,
                    z_center: -0.17,
                },
                LoftSection {
                    x: 0.90,
                    half_w: 0.270,
                    half_h: 0.270 * 1.12,
                    z_center: -0.18,
                },
            ],
            8,
            3.0,
        );
        outer.remove(outer.len() - 2); // 打开前端进气口
        let lip = LoftSection {
            x: -2.33,
            half_w: 0.160 * 0.94,
            half_h: 0.160 * 1.12 * 0.94,
            z_center: -0.13,
        };
        let throat = LoftSection {
            x: -1.85,
            half_w: 0.160 * 1.06,
            half_h: 0.160 * 1.12 * 1.06,
            z_center: -0.17,
        };
        let phis: Vec<f32> = (0..=8)
            .map(|i| i as f32 / 8.0 * std::f32::consts::TAU)
            .collect();
        let mut inner = loft_patch_super(&lip, &throat, &phis, 1.0, 3.0);
        inner.push(loft_ring_n(&throat, 8, 3.0));
        let offset = Vec3::new(0.0, y_center, 0.0);
        (translated(outer, offset), translated(inner, offset))
    };
    let (j20_inlet_r, j20_inlet_inner_r) = j20_inlet(0.54);
    let (j20_inlet_l, j20_inlet_inner_l) = j20_inlet(-0.54);
    // 双发尾喷口：Engine 外套筒 + Dark 内锥与喉道。
    let j20_nozzle = |y_center: f32| -> (PartFaces, PartFaces) {
        let mut outer = loft_x_segments(
            &[
                LoftSection {
                    x: 3.65,
                    half_w: 0.29,
                    half_h: 0.29,
                    z_center: 0.0,
                },
                LoftSection {
                    x: 4.85,
                    half_w: 0.34,
                    half_h: 0.34,
                    z_center: 0.0,
                },
            ],
            10,
        );
        outer.remove(outer.len() - 1);
        outer.remove(outer.len() - 1);
        let mut inner = loft_x_segments(
            &[
                LoftSection {
                    x: 3.95,
                    half_w: 0.15,
                    half_h: 0.15,
                    z_center: 0.0,
                },
                LoftSection {
                    x: 4.83,
                    half_w: 0.32,
                    half_h: 0.32,
                    z_center: 0.0,
                },
            ],
            10,
        );
        inner.remove(inner.len() - 1); // 尾端开口，露出深色内壁与喉道
        let offset = Vec3::new(0.0, y_center, 0.0);
        (translated(outer, offset), translated(inner, offset))
    };
    let (j20_nozzle_r, j20_nozzle_inner_r) = j20_nozzle(0.42);
    let (j20_nozzle_l, j20_nozzle_inner_l) = j20_nozzle(-0.42);
    // 尾刺：两喷口之间的细长尾锥。
    let j20_sting = {
        let mut faces = loft_x_segments(
            &[
                LoftSection {
                    x: 4.30,
                    half_w: 0.060,
                    half_h: 0.050,
                    z_center: 0.03,
                },
                LoftSection {
                    x: 5.10,
                    half_w: 0.024,
                    half_h: 0.020,
                    z_center: 0.07,
                },
            ],
            8,
        );
        faces.remove(faces.len() - 2);
        faces
    };
    // 低可视涂装：机身两侧上肩各一块 StripeRed 标识与 StripeBlue 条纹。
    let j20_red_r = loft_patch_super(
        &lerp_loft_section(&j20_body_sections[1], &j20_body_sections[2], 0.08),
        &lerp_loft_section(&j20_body_sections[1], &j20_body_sections[2], 0.30),
        &[0.45, 0.70],
        1.02,
        3.0,
    );
    let j20_red_l = loft_patch_super(
        &lerp_loft_section(&j20_body_sections[1], &j20_body_sections[2], 0.08),
        &lerp_loft_section(&j20_body_sections[1], &j20_body_sections[2], 0.30),
        &[std::f32::consts::PI - 0.70, std::f32::consts::PI - 0.45],
        1.02,
        3.0,
    );
    let j20_blue_r = loft_patch_super(
        &lerp_loft_section(&j20_body_sections[2], &j20_body_sections[3], 0.15),
        &lerp_loft_section(&j20_body_sections[2], &j20_body_sections[3], 0.75),
        &[0.08, 0.30],
        1.02,
        3.0,
    );
    let j20_blue_l = loft_patch_super(
        &lerp_loft_section(&j20_body_sections[2], &j20_body_sections[3], 0.15),
        &lerp_loft_section(&j20_body_sections[2], &j20_body_sections[3], 0.75),
        &[std::f32::consts::PI - 0.30, std::f32::consts::PI - 0.08],
        1.02,
        3.0,
    );
    let j20_spec = vec![
        (j20_fuselage, BodyMaterial::Body),
        (j20_canopy, BodyMaterial::Glass),
        (j20_canard_r, BodyMaterial::Body),
        (j20_canard_l, BodyMaterial::Body),
        (j20_wing_r, BodyMaterial::Body),
        (j20_wing_l, BodyMaterial::Body),
        (j20_fin_r, BodyMaterial::Body),
        (j20_fin_l, BodyMaterial::Body),
        (j20_ventral_r, BodyMaterial::Body),
        (j20_ventral_l, BodyMaterial::Body),
        (j20_inlet_r, BodyMaterial::Body),
        (j20_inlet_inner_r, BodyMaterial::Dark),
        (j20_inlet_l, BodyMaterial::Body),
        (j20_inlet_inner_l, BodyMaterial::Dark),
        (j20_nozzle_r, BodyMaterial::Engine),
        (j20_nozzle_inner_r, BodyMaterial::Dark),
        (j20_nozzle_l, BodyMaterial::Engine),
        (j20_nozzle_inner_l, BodyMaterial::Dark),
        (j20_sting, BodyMaterial::Body),
        (j20_red_r, BodyMaterial::StripeRed),
        (j20_red_l, BodyMaterial::StripeRed),
        (j20_blue_r, BodyMaterial::StripeBlue),
        (j20_blue_l, BodyMaterial::StripeBlue),
    ];
    // 物理凸块（独立于渲染，4 个）：机身粗圆柱 / 机翼薄板 / 左右外倾垂尾薄板。
    let j20_fin_block = [(2.10, 0.26), (3.75, 0.26), (3.77, 1.72), (3.05, 1.72)];
    let j20_physics = vec![
        cylinder_x_at(0.50, -3.00, 4.40, 12, 0.0, 0.03),
        extrude_xy(
            &[(-1.20, -0.55), (-1.20, 0.55), (2.90, 3.25), (2.90, -3.25)],
            -0.04,
            0.08,
        ),
        canted_fin_xz(&j20_fin_block, 0.52, 0.09, 28.0),
        canted_fin_xz(&j20_fin_block, -0.52, 0.09, -28.0),
    ];
    let (j20_render_parts, j20_materials) = materialized_parts(j20_spec);
    let (j20_faces, j20_parts) = compound_with_physics(j20_render_parts, j20_physics);
    out.push(BodyProfile {
        id: "j20",
        name: "歼-20 战斗机 (J-20 fighter)",
        color: STEEL,
        cd_base: 0.42,
        faces: j20_faces,
        ball_radius: None,
        nose_angle: Some(0.0),
        streamline: 0.75,
        face_materials: Some(j20_materials),
        planes: Vec::new(),
        parts: j20_parts,
    });

    // 白帝空天战机（南天门计划科幻 IP 概念机，非真实装备；按 2024 珠海 1:1 概念机 + 展机参考图重修）：
    // 「鸭嘴型」扁宽机头（n=4 超椭圆，宽高比 2:1、下缘横平，细长前伸 x=-6.5..-4.95）+ 宽扁升力体机身（w/h 2.0->1.9）+
    // 前段隆起脊背上的分块 Glass 气泡座舱（Dark 舱框，位于机头后 x=-4.7..-1.9）+ 宽大梯形主翼（NACA 0007，中等后掠、
    // 轻微下反角，可变后掠翼固定展示位）+ 20° 外倾双垂尾（深色，NACA 0006）+ 双发二维扁喷口
    // （Engine 外套 + Dark 内腔）+ 半埋式两侧进气道（Dark 内壁）+ 机头 Dark 传感器窗 + StripeRed 标识。
    // 无鸭翼（参考图无鸭翼，旧版误加）。
    // `ratio` 为该截面宽高比；同组截面用同一 ratio 计算 half_w/ratio，保证相邻环四边严格共面。
    let baidi_sec = |x: f32, half_w: f32, ratio: f32, z_center: f32| LoftSection {
        x,
        half_w,
        half_h: half_w / ratio,
        z_center,
    };
    // 机头段 + 前机身宽高比 2.0（鸭嘴扁宽喙，n=4 下缘横平），中后段 1.9（仍为宽扁升力体）；
    // 只有比例变化的一环拆三角形（守面预算）。
    let baidi_nose_sections = [
        baidi_sec(-6.50, 0.025, 2.0, 0.00),
        baidi_sec(-5.95, 0.170, 2.0, 0.00),
        baidi_sec(-4.95, 0.440, 2.0, 0.01),
    ];
    let baidi_body_sections = [
        baidi_sec(-3.30, 0.680, 2.0, 0.03),
        baidi_sec(-1.60, 0.820, 2.0, 0.05),
        baidi_sec(0.80, 0.860, 1.9, 0.05),
        baidi_sec(2.70, 0.800, 1.9, 0.04),
        baidi_sec(4.20, 0.500, 1.9, 0.02),
    ];
    let baidi_fuselage_sections: Vec<LoftSection> = baidi_nose_sections
        .iter()
        .chain(baidi_body_sections.iter())
        .copied()
        .collect();
    let baidi_fuselage = loft_x_super(&baidi_fuselage_sections, 12, 4.0);
    // 机头两侧 Dark 光电传感器窗（贴片略外扩，贴合超椭圆机身）。
    let baidi_sensor_r = loft_patch_super(
        &lerp_loft_section(&baidi_nose_sections[1], &baidi_nose_sections[2], 0.10),
        &lerp_loft_section(&baidi_nose_sections[1], &baidi_nose_sections[2], 0.55),
        &[0.10, 0.34],
        1.015,
        4.0,
    );
    let baidi_sensor_l = loft_patch_super(
        &lerp_loft_section(&baidi_nose_sections[1], &baidi_nose_sections[2], 0.10),
        &lerp_loft_section(&baidi_nose_sections[1], &baidi_nose_sections[2], 0.55),
        &[std::f32::consts::PI - 0.34, std::f32::consts::PI - 0.10],
        1.015,
        4.0,
    );
    // 分块座舱盖：风挡 Glass（去两端封口）+ Dark 舱框环 + 主气泡 Glass（去前端封口），
    // 坐在前段隆起脊背（机身顶面 x≈-4.0..-1.5 处）上。
    let baidi_canopy_sec = |x: f32, h: f32, zc: f32| LoftSection {
        x,
        half_w: h * 0.75,
        half_h: h,
        z_center: zc,
    };
    let mut baidi_windshield = loft_x_segments(
        &[
            baidi_canopy_sec(-4.70, 0.060, 0.17),
            baidi_canopy_sec(-4.30, 0.200, 0.31),
        ],
        8,
    );
    baidi_windshield.remove(baidi_windshield.len() - 1);
    baidi_windshield.remove(baidi_windshield.len() - 1);
    let mut baidi_canopy_frame = loft_x_segments(
        &[
            LoftSection {
                x: -4.30,
                half_w: 0.160,
                half_h: 0.213,
                z_center: 0.31,
            },
            LoftSection {
                x: -4.23,
                half_w: 0.163,
                half_h: 0.217,
                z_center: 0.32,
            },
        ],
        8,
    );
    baidi_canopy_frame.remove(baidi_canopy_frame.len() - 1);
    baidi_canopy_frame.remove(baidi_canopy_frame.len() - 1);
    let mut baidi_bubble = loft_x_segments(
        &[
            baidi_canopy_sec(-4.23, 0.217, 0.32),
            baidi_canopy_sec(-3.10, 0.400, 0.46),
            baidi_canopy_sec(-1.90, 0.110, 0.36),
        ],
        8,
    );
    baidi_bubble.remove(baidi_bubble.len() - 2); // 打开前端，与舱框衔接
    // 宽大梯形主翼（可变后掠翼固定展示位）：NACA 0007 薄翼型，翼根弦长、翼尖弦宽；
    // 轻微下反角（翼尖低于翼根 0.35，参考 cri3 两侧下反轮廓）。
    let baidi_wing_foil = naca4_loop(0.07, 0.0, 0.4, 6);
    let baidi_wing_r = wing_from_airfoil(
        &baidi_wing_foil,
        AirfoilStation {
            x_le: -1.70,
            y: 0.80,
            z: 0.00,
            chord: 3.90,
        },
        AirfoilStation {
            x_le: 1.05,
            y: 4.80,
            z: -0.35,
            chord: 1.35,
        },
    );
    let baidi_wing_l = wing_from_airfoil(
        &baidi_wing_foil,
        AirfoilStation {
            x_le: -1.70,
            y: -0.80,
            z: 0.00,
            chord: 3.90,
        },
        AirfoilStation {
            x_le: 1.05,
            y: -4.80,
            z: -0.35,
            chord: 1.35,
        },
    );
    // 外倾双垂尾：NACA 0006 翼型沿外倾轴（20°）放样；深色（参考 tp6 / cri3 尾部深色双垂尾）。
    let baidi_fin_foil = naca4_loop(0.06, 0.0, 0.4, 4);
    let baidi_fin_r = wing_from_airfoil(
        &baidi_fin_foil,
        AirfoilStation {
            x_le: 1.95,
            y: 0.54,
            z: 0.28,
            chord: 1.40,
        },
        AirfoilStation {
            x_le: 3.05,
            y: 1.275,
            z: 2.30,
            chord: 0.72,
        },
    );
    let baidi_fin_l = wing_from_airfoil(
        &baidi_fin_foil,
        AirfoilStation {
            x_le: 1.95,
            y: -0.54,
            z: 0.28,
            chord: 1.40,
        },
        AirfoilStation {
            x_le: 3.05,
            y: -1.275,
            z: 2.30,
            chord: 0.72,
        },
    );
    // 双发二维扁喷口：超椭圆 n=4 宽扁盒（Engine 外套）+ Dark 内腔与喉道。
    let baidi_nozzle = |y_center: f32| -> (PartFaces, PartFaces) {
        let mut outer = loft_x_super(
            &[
                LoftSection {
                    x: 3.55,
                    half_w: 0.28,
                    half_h: 0.14,
                    z_center: 0.12,
                },
                LoftSection {
                    x: 4.65,
                    half_w: 0.36,
                    half_h: 0.18,
                    z_center: 0.12,
                },
            ],
            8,
            4.0,
        );
        outer.remove(outer.len() - 1); // 打开尾喷口
        outer.remove(outer.len() - 1); // 打开前端（埋进机身）
        let mut inner = loft_x_super(
            &[
                LoftSection {
                    x: 3.85,
                    half_w: 0.20,
                    half_h: 0.10,
                    z_center: 0.12,
                },
                LoftSection {
                    x: 4.63,
                    half_w: 0.31,
                    half_h: 0.155,
                    z_center: 0.12,
                },
            ],
            8,
            4.0,
        );
        inner.remove(inner.len() - 1); // 尾端开口，露出深色内壁与喉道
        let offset = Vec3::new(0.0, y_center, 0.0);
        (translated(outer, offset), translated(inner, offset))
    };
    let (baidi_nozzle_r, baidi_nozzle_inner_r) = baidi_nozzle(0.42);
    let (baidi_nozzle_l, baidi_nozzle_inner_l) = baidi_nozzle(-0.42);
    // 半埋式两侧进气道：超椭圆外壳（打开前端）+ 收进的 Dark 内壁与喉道（座舱下方两侧）。
    let baidi_intake = |y_center: f32| -> (PartFaces, PartFaces) {
        let mut outer = loft_x_super(
            &[
                LoftSection {
                    x: -2.60,
                    half_w: 0.140,
                    half_h: 0.140 / 1.35,
                    z_center: -0.18,
                },
                LoftSection {
                    x: -1.95,
                    half_w: 0.240,
                    half_h: 0.240 / 1.35,
                    z_center: -0.22,
                },
            ],
            6,
            3.0,
        );
        outer.remove(outer.len() - 2); // 打开前端进气口
        let mut inner = loft_x_super(
            &[
                LoftSection {
                    x: -2.58,
                    half_w: 0.128,
                    half_h: 0.128 / 1.35,
                    z_center: -0.18,
                },
                LoftSection {
                    x: -2.10,
                    half_w: 0.170,
                    half_h: 0.170 / 1.35,
                    z_center: -0.208,
                },
            ],
            6,
            3.0,
        );
        inner.remove(inner.len() - 2); // 打开前端，保留喉道封口
        let offset = Vec3::new(0.0, y_center, 0.0);
        (translated(outer, offset), translated(inner, offset))
    };
    let (baidi_intake_r, baidi_intake_inner_r) = baidi_intake(0.56);
    let (baidi_intake_l, baidi_intake_inner_l) = baidi_intake(-0.56);
    // 机背整流脊：座舱后方到垂尾前的低矮放样脊线。
    let mut baidi_spine = loft_x_segments(
        &[
            LoftSection {
                x: -1.45,
                half_w: 0.168,
                half_h: 0.07,
                z_center: 0.50,
            },
            LoftSection {
                x: 2.30,
                half_w: 0.144,
                half_h: 0.06,
                z_center: 0.46,
            },
        ],
        6,
    );
    baidi_spine.remove(baidi_spine.len() - 2); // 前端埋进座舱后方机身
    // StripeRed 标识：机身前段两肩上各一块、中后段两肩上各一块。
    let baidi_red_r = loft_patch_super(
        &lerp_loft_section(&baidi_body_sections[1], &baidi_body_sections[2], 0.18),
        &lerp_loft_section(&baidi_body_sections[1], &baidi_body_sections[2], 0.68),
        &[0.50, 0.84],
        1.015,
        4.0,
    );
    let baidi_red_l = loft_patch_super(
        &lerp_loft_section(&baidi_body_sections[1], &baidi_body_sections[2], 0.18),
        &lerp_loft_section(&baidi_body_sections[1], &baidi_body_sections[2], 0.68),
        &[std::f32::consts::PI - 0.84, std::f32::consts::PI - 0.50],
        1.015,
        4.0,
    );
    let baidi_red_rear_r = loft_patch_super(
        &lerp_loft_section(&baidi_body_sections[2], &baidi_body_sections[3], 0.12),
        &lerp_loft_section(&baidi_body_sections[2], &baidi_body_sections[3], 0.55),
        &[0.42, 0.74],
        1.015,
        4.0,
    );
    let baidi_red_rear_l = loft_patch_super(
        &lerp_loft_section(&baidi_body_sections[2], &baidi_body_sections[3], 0.12),
        &lerp_loft_section(&baidi_body_sections[2], &baidi_body_sections[3], 0.55),
        &[std::f32::consts::PI - 0.74, std::f32::consts::PI - 0.42],
        1.015,
        4.0,
    );
    let baidi_spec = vec![
        (baidi_fuselage, BodyMaterial::Body),
        (baidi_windshield, BodyMaterial::Glass),
        (baidi_canopy_frame, BodyMaterial::Dark),
        (baidi_bubble, BodyMaterial::Glass),
        (baidi_wing_r, BodyMaterial::Body),
        (baidi_wing_l, BodyMaterial::Body),
        (baidi_fin_r, BodyMaterial::Dark),
        (baidi_fin_l, BodyMaterial::Dark),
        (baidi_nozzle_r, BodyMaterial::Engine),
        (baidi_nozzle_inner_r, BodyMaterial::Dark),
        (baidi_nozzle_l, BodyMaterial::Engine),
        (baidi_nozzle_inner_l, BodyMaterial::Dark),
        (baidi_intake_r, BodyMaterial::Body),
        (baidi_intake_inner_r, BodyMaterial::Dark),
        (baidi_intake_l, BodyMaterial::Body),
        (baidi_intake_inner_l, BodyMaterial::Dark),
        (baidi_spine, BodyMaterial::Body),
        (baidi_sensor_r, BodyMaterial::Dark),
        (baidi_sensor_l, BodyMaterial::Dark),
        (baidi_red_r, BodyMaterial::StripeRed),
        (baidi_red_l, BodyMaterial::StripeRed),
        (baidi_red_rear_r, BodyMaterial::StripeRed),
        (baidi_red_rear_l, BodyMaterial::StripeRed),
    ];
    // 物理凸块（独立于渲染，4 个）：机身粗圆柱 / 主翼薄板（含下反）/ 左右外倾垂尾薄板。
    let baidi_fin_block = [(1.95, 0.28), (3.35, 0.28), (3.77, 2.30), (3.05, 2.30)];
    let baidi_physics = vec![
        cylinder_x_at(0.62, -3.00, 4.20, 12, 0.0, 0.04),
        extrude_xy(
            &[(-1.70, -0.80), (-1.70, 0.80), (2.40, 4.80), (2.40, -4.80)],
            -0.22,
            0.10,
        ),
        canted_fin_xz(&baidi_fin_block, 0.54, 0.08, 20.0),
        canted_fin_xz(&baidi_fin_block, -0.54, 0.08, -20.0),
    ];
    let (baidi_render_parts, baidi_materials) = materialized_parts(baidi_spec);
    let (baidi_faces, baidi_parts) = compound_with_physics(baidi_render_parts, baidi_physics);
    out.push(BodyProfile {
        id: "baidi",
        name: "白帝空天战机 (Baidi space fighter · 科幻概念)",
        color: Rgba::rgb(203, 213, 225),
        cd_base: 0.40,
        faces: baidi_faces,
        ball_radius: None,
        nose_angle: Some(0.0),
        streamline: 0.8,
        face_materials: Some(baidi_materials),
        planes: Vec::new(),
        parts: baidi_parts,
    });

    // 超极希露芙 FFR-31MR/D（动画《战斗妖精雪风》虚构战机，雪风前代；按官方线稿 02 顶视/03 腹视/04 侧视重修）：
    // 修长放样机身（n=2，全长 13.4 基准 ≈ 世界 18.1，length/span ≈ 1.55；wiki 22 m / 13.2 m）+
    // 微下垂细长尖机头（前 30% 为炭黑雷达罩）+ 串联双座舱（前小后大两个 Glass 气泡，Dark 舱框，
    // 坐在前段隆起脊背上）+ W 形主翼（内段后掠 NACA 0007 + 外段前掠 18°，宽切尖）+ 翼尖弹轨示意 +
    // 双外倾垂尾（~28° 外倾、后掠、无平尾）+ 扁宽双发后机身 + 两片并排矩形 2D 喷口（Engine/Dark）+
    // 侧面矩形进气道（座舱下方两侧，Dark 内壁）+ 腹部弹舱门示意（Dark 贴片）+ 近尾小腹鳍 + StripeRed 细节。
    // 配色：背视炭黑（主色 (64,72,66)）/ 腹视灰绿（Belly (150,158,146)），逐面按上/下区分。
    // `ratio` 为该截面宽高比；同组截面用同一 ratio 计算 half_w/ratio，保证相邻环四边严格共面。
    let sylph_loft = |x: f32, half_w: f32, ratio: f32, z_center: f32| LoftSection {
        x,
        half_w,
        half_h: half_w / ratio,
        z_center,
    };
    // 前段（机头->座舱后）宽高比 1.35；后机身（发动机舱）宽高比 2.2 扁宽。
    let sylph_body_sections = [
        sylph_loft(-7.00, 0.020, 1.35, -0.10),
        sylph_loft(-5.40, 0.260, 1.35, -0.04),
        sylph_loft(-4.30, 0.400, 1.35, 0.00),
        sylph_loft(-3.00, 0.520, 1.35, 0.04),
        sylph_loft(-1.40, 0.620, 1.35, 0.06),
        sylph_loft(0.60, 0.860, 2.20, 0.04),
        sylph_loft(3.20, 1.100, 2.20, 0.02),
        sylph_loft(6.40, 0.880, 2.20, 0.00),
    ];
    let sylph_fuselage = loft_x_segments(&sylph_body_sections, 12);
    // 机身放样截面中心线 z 随 x 的线性插值（双面配色：面心低于中心线为腹面）。
    let sylph_zc_at = |x: f32| -> f32 {
        let s = &sylph_body_sections;
        let i = s
            .windows(2)
            .position(|w| x >= w[0].x && x <= w[1].x)
            .unwrap_or(if x < s[0].x { 0 } else { s.len() - 2 });
        let t = ((x - s[i].x) / (s[i + 1].x - s[i].x)).clamp(0.0, 1.0);
        s[i].z_center + (s[i + 1].z_center - s[i].z_center) * t
    };
    let (sylph_fuselage_upper, sylph_fuselage_belly) =
        split_faces_by_center(sylph_fuselage, |c| c.z < sylph_zc_at(c.x) - 0.01);
    // 串联双座舱：风挡/前气泡 Glass（小）+ Dark 舱框环 + 后气泡 Glass（大），位于隆起脊背上。
    let sylph_canopy_sec = |x: f32, h: f32, zc: f32| LoftSection {
        x,
        half_w: h * 0.75,
        half_h: h,
        z_center: zc,
    };
    let mut sylph_bubble_front = loft_x_segments(
        &[
            sylph_canopy_sec(-3.70, 0.040, 0.40),
            sylph_canopy_sec(-3.40, 0.140, 0.46),
            sylph_canopy_sec(-2.90, 0.140, 0.46),
        ],
        8,
    );
    sylph_bubble_front.remove(sylph_bubble_front.len() - 1); // 后端藏在舱框/后气泡里
    let mut sylph_canopy_frame = loft_x_segments(
        &[
            sylph_canopy_sec(-2.90, 0.150, 0.47),
            sylph_canopy_sec(-2.83, 0.150, 0.47),
        ],
        8,
    );
    sylph_canopy_frame.remove(sylph_canopy_frame.len() - 1);
    sylph_canopy_frame.remove(sylph_canopy_frame.len() - 1);
    let mut sylph_bubble_rear = loft_x_segments(
        &[
            sylph_canopy_sec(-2.83, 0.150, 0.47),
            sylph_canopy_sec(-2.25, 0.280, 0.56),
            sylph_canopy_sec(-1.45, 0.070, 0.50),
        ],
        8,
    );
    sylph_bubble_rear.remove(sylph_bubble_rear.len() - 2); // 打开前端，与舱框衔接
    // W 形主翼：内段后掠（翼根 x=-1.40 -> 折点 y=±2.30）+ 外段前掠 18°（折点 -> 翼梢 y=±4.30，宽切尖）。
    let sylph_inner_foil = naca4_loop(0.07, 0.0, 0.4, 4);
    let sylph_outer_foil = naca4_loop(0.07, 0.0, 0.4, 3);
    let sylph_fold = AirfoilStation {
        x_le: 0.90,
        y: 2.30,
        z: 0.02,
        chord: 2.60,
    };
    let sylph_inner_r = wing_from_airfoil(
        &sylph_inner_foil,
        AirfoilStation {
            x_le: -1.40,
            y: 0.55,
            z: 0.00,
            chord: 4.20,
        },
        sylph_fold,
    );
    let sylph_inner_l = wing_from_airfoil(
        &sylph_inner_foil,
        AirfoilStation {
            x_le: -1.40,
            y: -0.55,
            z: 0.00,
            chord: 4.20,
        },
        AirfoilStation {
            y: -2.30,
            ..sylph_fold
        },
    );
    let sylph_outer_r = wing_from_airfoil(
        &sylph_outer_foil,
        sylph_fold,
        AirfoilStation {
            x_le: 0.25,
            y: 4.30,
            z: 0.10,
            chord: 1.30,
        },
    );
    let sylph_outer_l = wing_from_airfoil(
        &sylph_outer_foil,
        AirfoilStation {
            y: -2.30,
            ..sylph_fold
        },
        AirfoilStation {
            x_le: 0.25,
            y: -4.30,
            z: 0.10,
            chord: 1.30,
        },
    );
    // 机翼双面配色：上表面炭黑（Body）、下表面灰绿（Belly）。
    let (sylph_inner_r_up, sylph_inner_r_lo) = wing_upper_lower(sylph_inner_r);
    let (sylph_inner_l_up, sylph_inner_l_lo) = wing_upper_lower(sylph_inner_l);
    let (sylph_outer_r_up, sylph_outer_r_lo) = wing_upper_lower(sylph_outer_r);
    let (sylph_outer_l_up, sylph_outer_l_lo) = wing_upper_lower(sylph_outer_l);
    // 翼尖弹轨示意：翼尖前伸的细长圆柱（每侧 4 段）。
    let sylph_rail_r = cylinder_x_at(0.045, -0.60, 1.60, 4, 4.35, 0.11);
    let sylph_rail_l = cylinder_x_at(0.045, -0.60, 1.60, 4, -4.35, 0.11);
    // 双外倾垂尾（~28° 外倾、后掠前缘，无平尾）：NACA 0006 翼型放样。
    let sylph_fin_foil = naca4_loop(0.06, 0.0, 0.4, 4);
    let sylph_fin_r = wing_from_airfoil(
        &sylph_fin_foil,
        AirfoilStation {
            x_le: 2.90,
            y: 0.90,
            z: 0.35,
            chord: 1.90,
        },
        AirfoilStation {
            x_le: 3.90,
            y: 1.80,
            z: 1.95,
            chord: 0.85,
        },
    );
    let sylph_fin_l = wing_from_airfoil(
        &sylph_fin_foil,
        AirfoilStation {
            x_le: 2.90,
            y: -0.90,
            z: 0.35,
            chord: 1.90,
        },
        AirfoilStation {
            x_le: 3.90,
            y: -1.80,
            z: 1.95,
            chord: 0.85,
        },
    );
    // StripeRed 细节：垂尾外侧根部一块红色标识面。
    let sylph_fin_red = |sign: f32| -> PartFaces {
        vec![vec![
            Vec3::new(3.05, sign * 1.02, 0.60),
            Vec3::new(3.95, sign * 1.02, 0.60),
            Vec3::new(4.20, sign * 1.20, 0.95),
            Vec3::new(3.55, sign * 1.20, 0.95),
        ]]
    };
    // 近尾小腹鳍（楔形薄片）。
    let sylph_ventral_poly = [(4.60, -0.30), (5.50, -0.30), (5.50, -0.70), (5.05, -0.75)];
    let sylph_ventral_r = extrude_xz(&sylph_ventral_poly, 0.03, 0.72);
    let sylph_ventral_l = extrude_xz(&sylph_ventral_poly, 0.03, -0.72);
    // 两片并排矩形 2D 喷口：超椭圆 n=4 宽扁盒（Engine 外套）+ Dark 内腔与喉道。
    let sylph_nozzle = |y_center: f32| -> (PartFaces, PartFaces) {
        let mut outer = loft_x_super(
            &[
                LoftSection {
                    x: 5.40,
                    half_w: 0.36,
                    half_h: 0.12,
                    z_center: 0.00,
                },
                LoftSection {
                    x: 6.55,
                    half_w: 0.36,
                    half_h: 0.12,
                    z_center: 0.00,
                },
            ],
            8,
            4.0,
        );
        outer.remove(outer.len() - 1); // 打开尾喷口
        outer.remove(outer.len() - 1); // 打开前端（埋进机身）
        let mut inner = loft_x_super(
            &[
                LoftSection {
                    x: 5.90,
                    half_w: 0.27,
                    half_h: 0.09,
                    z_center: 0.00,
                },
                LoftSection {
                    x: 6.53,
                    half_w: 0.30,
                    half_h: 0.10,
                    z_center: 0.00,
                },
            ],
            8,
            4.0,
        );
        inner.remove(inner.len() - 1); // 尾端开口，露出深色内壁与喉道
        let offset = Vec3::new(0.0, y_center, 0.0);
        (translated(outer, offset), translated(inner, offset))
    };
    let (sylph_nozzle_r, sylph_nozzle_inner_r) = sylph_nozzle(0.42);
    let (sylph_nozzle_l, sylph_nozzle_inner_l) = sylph_nozzle(-0.42);
    // 侧面矩形进气道（座舱下方两侧）：n=4 超椭圆外壳（打开前端）+ 收进的 Dark 内壁与喉道。
    let sylph_intake = |y_center: f32| -> (PartFaces, PartFaces) {
        let mut outer = loft_x_super(
            &[
                LoftSection {
                    x: -3.30,
                    half_w: 0.200,
                    half_h: 0.170,
                    z_center: -0.10,
                },
                LoftSection {
                    x: -1.70,
                    half_w: 0.240,
                    half_h: 0.200,
                    z_center: -0.08,
                },
            ],
            6,
            4.0,
        );
        outer.remove(outer.len() - 2); // 打开前端进气口
        let mut inner = loft_x_super(
            &[
                LoftSection {
                    x: -3.28,
                    half_w: 0.180,
                    half_h: 0.153,
                    z_center: -0.10,
                },
                LoftSection {
                    x: -2.70,
                    half_w: 0.200,
                    half_h: 0.168,
                    z_center: -0.09,
                },
            ],
            6,
            4.0,
        );
        inner.remove(inner.len() - 2); // 打开前端，保留喉道封口
        let offset = Vec3::new(0.0, y_center, 0.0);
        (translated(outer, offset), translated(inner, offset))
    };
    let (sylph_intake_r, sylph_intake_inner_r) = sylph_intake(0.62);
    let (sylph_intake_l, sylph_intake_inner_l) = sylph_intake(-0.62);
    // 腹部弹舱门示意：机腹中部一块 Dark 贴片（参考 03 腹视中部弹舱位置）。
    let sylph_bay = loft_patch(
        &lerp_loft_section(&sylph_body_sections[5], &sylph_body_sections[6], 0.15),
        &lerp_loft_section(&sylph_body_sections[5], &sylph_body_sections[6], 0.70),
        &[248.0_f32, 270.0, 292.0]
            .iter()
            .map(|d| d.to_radians())
            .collect::<Vec<_>>(),
        1.012,
    );
    let sylph_spec = vec![
        (sylph_fuselage_upper, BodyMaterial::Body),
        (sylph_fuselage_belly, BodyMaterial::Belly),
        (sylph_bubble_front, BodyMaterial::Glass),
        (sylph_canopy_frame, BodyMaterial::Dark),
        (sylph_bubble_rear, BodyMaterial::Glass),
        (sylph_inner_r_up, BodyMaterial::Body),
        (sylph_inner_l_up, BodyMaterial::Body),
        (sylph_outer_r_up, BodyMaterial::Body),
        (sylph_outer_l_up, BodyMaterial::Body),
        (sylph_inner_r_lo, BodyMaterial::Belly),
        (sylph_inner_l_lo, BodyMaterial::Belly),
        (sylph_outer_r_lo, BodyMaterial::Belly),
        (sylph_outer_l_lo, BodyMaterial::Belly),
        (sylph_rail_r, BodyMaterial::Dark),
        (sylph_rail_l, BodyMaterial::Dark),
        (sylph_fin_r, BodyMaterial::Body),
        (sylph_fin_l, BodyMaterial::Body),
        (sylph_fin_red(1.0), BodyMaterial::StripeRed),
        (sylph_fin_red(-1.0), BodyMaterial::StripeRed),
        (sylph_ventral_r, BodyMaterial::Body),
        (sylph_ventral_l, BodyMaterial::Body),
        (sylph_nozzle_r, BodyMaterial::Engine),
        (sylph_nozzle_inner_r, BodyMaterial::Dark),
        (sylph_nozzle_l, BodyMaterial::Engine),
        (sylph_nozzle_inner_l, BodyMaterial::Dark),
        (sylph_intake_r, BodyMaterial::Body),
        (sylph_intake_inner_r, BodyMaterial::Dark),
        (sylph_intake_l, BodyMaterial::Body),
        (sylph_intake_inner_l, BodyMaterial::Dark),
        (sylph_bay, BodyMaterial::Dark),
    ];
    // 物理凸块（独立于渲染，5 个）：机身粗圆柱 / 扁宽后机身块 / W 翼凸包薄板（8 顶点）/ 左右外倾垂尾薄板。
    let sylph_fin_block = [(2.90, 0.35), (4.80, 0.35), (4.75, 2.15), (3.90, 2.15)];
    let sylph_physics = vec![
        cylinder_x_at(0.46, -4.20, 2.40, 10, 0.0, 0.04),
        extrude_xz(
            &[(2.20, -0.44), (6.20, -0.36), (6.20, 0.42), (2.20, 0.50)],
            0.95,
            0.0,
        ),
        extrude_xy(
            &[
                (-1.40, 0.55),
                (0.25, 4.30),
                (1.55, 4.30),
                (3.50, 2.30),
                (3.50, -2.30),
                (1.55, -4.30),
                (0.25, -4.30),
                (-1.40, -0.55),
            ],
            -0.06,
            0.12,
        ),
        canted_fin_xz(&sylph_fin_block, 0.90, 0.08, 28.0),
        canted_fin_xz(&sylph_fin_block, -0.90, 0.08, -28.0),
    ];
    let (sylph_render_parts, sylph_materials) = materialized_parts(sylph_spec);
    let (sylph_faces, sylph_parts) = compound_with_physics(sylph_render_parts, sylph_physics);
    out.push(BodyProfile {
        id: "super_sylph",
        name: "超极希露芙 FFR-31MR/D (Super Sylph · 雪风前代 · 虚构)",
        color: Rgba::rgb(64, 72, 66),
        cd_base: 0.42,
        faces: sylph_faces,
        ball_radius: None,
        nose_angle: Some(0.0),
        streamline: 0.68,
        face_materials: Some(sylph_materials),
        planes: Vec::new(),
        parts: sylph_parts,
    });

    // 雪风 FFR-41MR Mave（动画《战斗妖精雪风》虚构战机，雪风后继；按 Platz 完成品 02/04/05 参考图重修）：
    // 修长放样机身（放样 13.3 基准、含空速管 14.05 基准 ×0.95 ≈ 世界 18.0；length/span ≈ 1.53；wiki 22.2 m / 14.63 m）+
    // 细长尖机鼻（微下垂）+ 空速管 + 单座气泡座舱（Glass，Dark 舱框）+ 前掠主翼（NACA 0006，前掠 ≈ 25°、
    // 轻微上反、翼尖宽弦切角）+ 两片大外倾垂尾（~30° 外倾、后掠前缘，翼尖 StripeRed 红饰）+
    // 扁宽双发后机身 + 两片并排 2D 扁喷口（Engine/Dark）+ 侧面矩形进气道（Dark 内壁）+ StripeRed 饰带。
    // 配色：炭黑主色 (38,42,48) + 白色机头段（White，参考 platz_04 白鼻尖）。
    // `ratio` 为该截面宽高比；同组截面用同一 ratio 计算 half_w/ratio，保证相邻环四边严格共面。
    let mave_loft = |x: f32, half_w: f32, ratio: f32, z_center: f32| LoftSection {
        x,
        half_w,
        half_h: half_w / ratio,
        z_center,
    };
    // 前段宽高比 1.35（细长圆机身），后机身（发动机舱）宽高比 1.75 扁宽。
    let mave_body_sections = [
        mave_loft(-7.20, 0.020, 1.35, -0.08),
        mave_loft(-5.30, 0.300, 1.35, -0.01),
        mave_loft(-4.00, 0.460, 1.35, 0.03),
        mave_loft(-2.40, 0.600, 1.35, 0.06),
        mave_loft(-0.40, 0.740, 1.35, 0.06),
        mave_loft(2.20, 0.900, 1.75, 0.04),
        mave_loft(6.10, 0.620, 1.75, 0.00),
    ];
    let mave_fuselage = loft_x_segments(&mave_body_sections, 12);
    // 白色机头段：x < -5.90 的放样面用 White（其余炭黑 Body）。
    let (mave_fuselage_body, mave_fuselage_white) =
        split_faces_by_center(mave_fuselage, |c| c.x < -5.90);
    // 座舱盖：风挡 Glass + Dark 舱框环 + 气泡 Glass（单座）。
    let mave_canopy_sec = |x: f32, h: f32, zc: f32| LoftSection {
        x,
        half_w: h * 0.75,
        half_h: h,
        z_center: zc,
    };
    let mut mave_windshield = loft_x_segments(
        &[
            mave_canopy_sec(-4.90, 0.050, 0.30),
            mave_canopy_sec(-4.50, 0.170, 0.40),
        ],
        8,
    );
    mave_windshield.remove(mave_windshield.len() - 1);
    mave_windshield.remove(mave_windshield.len() - 1);
    let mut mave_canopy_frame = loft_x_segments(
        &[
            mave_canopy_sec(-4.50, 0.180, 0.41),
            mave_canopy_sec(-4.43, 0.180, 0.41),
        ],
        8,
    );
    mave_canopy_frame.remove(mave_canopy_frame.len() - 1);
    mave_canopy_frame.remove(mave_canopy_frame.len() - 1);
    let mut mave_bubble = loft_x_segments(
        &[
            mave_canopy_sec(-4.43, 0.180, 0.41),
            mave_canopy_sec(-3.50, 0.330, 0.50),
            mave_canopy_sec(-2.45, 0.090, 0.42),
        ],
        8,
    );
    mave_bubble.remove(mave_bubble.len() - 2); // 打开前端，与舱框衔接
    // 前掠主翼：NACA 0006 薄翼型，翼尖前缘明显比翼根靠前（前掠 ≈ 25°）+ 轻微上反，翼尖宽弦切角。
    let mave_wing_foil = naca4_loop(0.06, 0.0, 0.4, 5);
    let mave_wing_r = wing_from_airfoil(
        &mave_wing_foil,
        AirfoilStation {
            x_le: -1.30,
            y: 0.62,
            z: 0.02,
            chord: 3.60,
        },
        AirfoilStation {
            x_le: -3.00,
            y: 4.60,
            z: 0.26,
            chord: 1.40,
        },
    );
    let mave_wing_l = wing_from_airfoil(
        &mave_wing_foil,
        AirfoilStation {
            x_le: -1.30,
            y: -0.62,
            z: 0.02,
            chord: 3.60,
        },
        AirfoilStation {
            x_le: -3.00,
            y: -4.60,
            z: 0.26,
            chord: 1.40,
        },
    );
    // 两片大外倾垂尾（~30° 外倾、后掠前缘）：NACA 0006 翼型放样；翼尖段用略厚同翼型短段包住（StripeRed 红饰）。
    let mave_fin_foil = naca4_loop(0.06, 0.0, 0.4, 3);
    let mave_fin_root = AirfoilStation {
        x_le: 2.60,
        y: 0.70,
        z: 0.40,
        chord: 2.30,
    };
    let mave_fin_tip = AirfoilStation {
        x_le: 3.75,
        y: 1.70,
        z: 2.10,
        chord: 1.00,
    };
    let mave_fin_r = wing_from_airfoil(&mave_fin_foil, mave_fin_root, mave_fin_tip);
    let mave_fin_l = wing_from_airfoil(
        &mave_fin_foil,
        AirfoilStation {
            y: -0.70,
            ..mave_fin_root
        },
        AirfoilStation {
            y: -1.70,
            ..mave_fin_tip
        },
    );
    let mave_fin_red_foil = naca4_loop(0.085, 0.0, 0.4, 2);
    let mave_fin_red_station = |tip: AirfoilStation| -> AirfoilStation {
        let t = 0.55;
        AirfoilStation {
            x_le: tip.x_le - 1.15 * t,
            y: tip.y - 1.00 * t,
            z: tip.z - 1.70 * t,
            chord: tip.chord + 1.30 * t,
        }
    };
    let mave_fin_red_r = wing_from_airfoil(
        &mave_fin_red_foil,
        mave_fin_red_station(mave_fin_tip),
        mave_fin_tip,
    );
    let mave_fin_red_l = wing_from_airfoil(
        &mave_fin_red_foil,
        mave_fin_red_station(AirfoilStation {
            y: -1.70,
            ..mave_fin_tip
        }),
        AirfoilStation {
            y: -1.70,
            ..mave_fin_tip
        },
    );
    // 机身左右两侧半埋式矩形进气道：Body 外壳 + Dark 内壁/喉道。
    let mave_side_intake = |y_center: f32| -> (PartFaces, PartFaces) {
        let mut outer = loft_x_super(
            &[
                LoftSection {
                    x: -2.65,
                    half_w: 0.140,
                    half_h: 0.140 / 1.30,
                    z_center: -0.04,
                },
                LoftSection {
                    x: -1.95,
                    half_w: 0.260,
                    half_h: 0.200,
                    z_center: -0.06,
                },
            ],
            6,
            3.0,
        );
        outer.remove(outer.len() - 2); // 打开前端进气口
        let mut inner = loft_x_super(
            &[
                LoftSection {
                    x: -2.63,
                    half_w: 0.128,
                    half_h: 0.128 / 1.30,
                    z_center: -0.04,
                },
                LoftSection {
                    x: -2.15,
                    half_w: 0.185,
                    half_h: 0.185 / 1.30,
                    z_center: -0.056,
                },
            ],
            6,
            3.0,
        );
        inner.remove(inner.len() - 2); // 打开前端，保留喉道封口
        let offset = Vec3::new(0.0, y_center, 0.0);
        (translated(outer, offset), translated(inner, offset))
    };
    let (mave_intake_r, mave_intake_inner_r) = mave_side_intake(0.52);
    let (mave_intake_l, mave_intake_inner_l) = mave_side_intake(-0.52);
    // 双发二维扁平矢量喷口：超椭圆 n=4 宽扁盒（Engine 外套 + Dark 内腔/喉道）。
    let mave_nozzle = |y_center: f32| -> (PartFaces, PartFaces) {
        let mut outer = loft_x_super(
            &[
                LoftSection {
                    x: 5.30,
                    half_w: 0.240,
                    half_h: 0.120,
                    z_center: 0.00,
                },
                LoftSection {
                    x: 6.45,
                    half_w: 0.290,
                    half_h: 0.145,
                    z_center: 0.00,
                },
            ],
            8,
            4.0,
        );
        outer.remove(outer.len() - 1);
        outer.remove(outer.len() - 1);
        let mut inner = loft_x_super(
            &[
                LoftSection {
                    x: 5.55,
                    half_w: 0.180,
                    half_h: 0.090,
                    z_center: 0.00,
                },
                LoftSection {
                    x: 6.43,
                    half_w: 0.250,
                    half_h: 0.125,
                    z_center: 0.00,
                },
            ],
            8,
            4.0,
        );
        inner.remove(inner.len() - 1); // 尾端开口露 Dark 内壁，保留喉道封口
        let offset = Vec3::new(0.0, y_center, 0.0);
        (translated(outer, offset), translated(inner, offset))
    };
    let (mave_nozzle_r, mave_nozzle_inner_r) = mave_nozzle(0.36);
    let (mave_nozzle_l, mave_nozzle_inner_l) = mave_nozzle(-0.36);
    // StripeRed 饰带：机身后段两肩各一块（垂尾前方）。
    let mave_stripe_rear_r = loft_patch(
        &lerp_loft_section(&mave_body_sections[5], &mave_body_sections[6], 0.15),
        &lerp_loft_section(&mave_body_sections[5], &mave_body_sections[6], 0.55),
        &[0.45, 0.80],
        1.015,
    );
    let mave_stripe_rear_l = loft_patch(
        &lerp_loft_section(&mave_body_sections[5], &mave_body_sections[6], 0.15),
        &lerp_loft_section(&mave_body_sections[5], &mave_body_sections[6], 0.55),
        &[std::f32::consts::PI - 0.80, std::f32::consts::PI - 0.45],
        1.015,
    );
    // 空速管：机鼻前伸的细长圆柱。
    let mave_pitot = cylinder_x_at(0.020, -7.60, -7.15, 6, 0.0, -0.09);
    let mave_spec = vec![
        (mave_fuselage_body, BodyMaterial::Body),
        (mave_fuselage_white, BodyMaterial::White),
        (mave_windshield, BodyMaterial::Glass),
        (mave_canopy_frame, BodyMaterial::Dark),
        (mave_bubble, BodyMaterial::Glass),
        (mave_wing_r, BodyMaterial::Body),
        (mave_wing_l, BodyMaterial::Body),
        (mave_fin_r, BodyMaterial::Body),
        (mave_fin_l, BodyMaterial::Body),
        (mave_fin_red_r, BodyMaterial::StripeRed),
        (mave_fin_red_l, BodyMaterial::StripeRed),
        (mave_intake_r, BodyMaterial::Body),
        (mave_intake_inner_r, BodyMaterial::Dark),
        (mave_intake_l, BodyMaterial::Body),
        (mave_intake_inner_l, BodyMaterial::Dark),
        (mave_nozzle_r, BodyMaterial::Engine),
        (mave_nozzle_inner_r, BodyMaterial::Dark),
        (mave_nozzle_l, BodyMaterial::Engine),
        (mave_nozzle_inner_l, BodyMaterial::Dark),
        (mave_stripe_rear_r, BodyMaterial::StripeRed),
        (mave_stripe_rear_l, BodyMaterial::StripeRed),
        (mave_pitot, BodyMaterial::Dark),
    ];
    // 物理凸块（独立于渲染，5 个）：机身粗圆柱 / 扁宽后机身块 / 前掠翼凸包薄板 / 左右外倾垂尾薄板。
    let mave_fin_block = [(2.60, 0.40), (4.90, 0.40), (4.85, 2.40), (3.75, 2.40)];
    let mave_physics = vec![
        cylinder_x_at(0.46, -4.00, 2.50, 10, 0.0, 0.05),
        extrude_xz(
            &[(2.00, -0.46), (5.80, -0.36), (5.80, 0.40), (2.00, 0.48)],
            0.90,
            0.0,
        ),
        extrude_xy(
            &[
                (-3.00, -4.60),
                (-1.60, -4.60),
                (2.30, -0.62),
                (2.30, 0.62),
                (-1.60, 4.60),
                (-3.00, 4.60),
            ],
            -0.10,
            0.16,
        ),
        canted_fin_xz(&mave_fin_block, 0.70, 0.08, 30.0),
        canted_fin_xz(&mave_fin_block, -0.70, 0.08, -30.0),
    ];
    let (mave_render_parts, mave_materials) = materialized_parts(mave_spec);
    let (mave_faces, mave_parts) = compound_with_physics(mave_render_parts, mave_physics);
    // 全长（含空速管 14.05 基准）略超既有 0°/90° 入洞测试的 |x| < 10 世界（14.05×1.35 = 18.97 > 20/2），
    // 整机等比缩 0.95（length/span 比值不变 1.53；鼻尖 −9.23、空速管尖 −9.74 世界，余量 0.26）。
    let mut mave_profile = BodyProfile {
        id: "mave",
        name: "雪风 FFR-41MR Mave (Mave · 雪风后继 · 虚构)",
        color: Rgba::rgb(38, 42, 48),
        cd_base: 0.38,
        faces: mave_faces,
        ball_radius: None,
        nose_angle: Some(0.0),
        streamline: 0.82,
        face_materials: Some(mave_materials),
        planes: Vec::new(),
        parts: mave_parts,
    };
    scale_profile(&mut mave_profile, 0.95);
    out.push(mave_profile);

    // 火箭：多级箭体（整流罩 -> 上面级 -> 级间深色段 -> 芯级 -> 尾裙）用 loft_x 变径放样，
    // 分段刷成 Body / StripeRed / Engine；4 片薄楔尾翼 + 内凹扩张喷管（Engine 外套 + Dark 内壁）。
    let rocket_body_sections = [
        LoftSection {
            x: -6.00,
            half_w: 0.02,
            half_h: 0.02,
            z_center: 0.0,
        },
        LoftSection {
            x: -5.45,
            half_w: 0.24,
            half_h: 0.24,
            z_center: 0.0,
        },
        LoftSection {
            x: -4.60,
            half_w: 0.58,
            half_h: 0.58,
            z_center: 0.0,
        },
        LoftSection {
            x: -3.70,
            half_w: 0.80,
            half_h: 0.80,
            z_center: 0.0,
        },
        LoftSection {
            x: -2.45,
            half_w: 0.80,
            half_h: 0.80,
            z_center: 0.0,
        },
        LoftSection {
            x: -1.75,
            half_w: 0.80,
            half_h: 0.80,
            z_center: 0.0,
        },
        LoftSection {
            x: -1.65,
            half_w: 1.02,
            half_h: 1.02,
            z_center: 0.0,
        },
        LoftSection {
            x: 0.55,
            half_w: 1.02,
            half_h: 1.02,
            z_center: 0.0,
        },
        LoftSection {
            x: 1.25,
            half_w: 1.02,
            half_h: 1.02,
            z_center: 0.0,
        },
        LoftSection {
            x: 2.80,
            half_w: 1.02,
            half_h: 1.02,
            z_center: 0.0,
        },
        LoftSection {
            x: 3.35,
            half_w: 1.14,
            half_h: 1.14,
            z_center: 0.0,
        },
    ];
    let rocket_body = loft_x_segments(&rocket_body_sections, 12);
    let (rocket_rest, rocket_skirt) = split_faces_by_center(rocket_body, |c| c.x > 3.0);
    let (rocket_rest, rocket_red_band) =
        split_faces_by_center(rocket_rest, |c| c.x > 0.55 && c.x < 1.25);
    let (rocket_rest, rocket_nose_band) = split_faces_by_center(rocket_rest, |c| c.x < -5.3);
    let (rocket_core, rocket_interstage) =
        split_faces_by_center(rocket_rest, |c| c.x > -2.3 && c.x < -1.8);
    // 尾部四片薄楔尾翼（上下左右），根部嵌入芯级箭体、外伸到半径 2.45。
    let rocket_fin_poly = [(0.10, 0.92), (2.85, 0.92), (3.45, 2.45), (2.30, 2.45)];
    let rocket_fin_top = extrude_xz(&rocket_fin_poly, 0.055, 0.0);
    let rocket_fin_bottom = extrude_xz(&rocket_fin_poly.map(|(x, z)| (x, -z)), 0.055, 0.0);
    let rocket_fin_right = extrude_xy(&rocket_fin_poly, -0.055, 0.055);
    let rocket_fin_left = extrude_xy(&mirror_y(&rocket_fin_poly), -0.055, 0.055);
    // 内凹喷管：Engine 外套沿 +x 扩张（前后开口），Dark 内壁收在外套里面（尾部开口、保留喉道封口）。
    let rocket_nozzle_outer = {
        let mut faces = loft_x_segments(
            &[
                LoftSection {
                    x: 3.15,
                    half_w: 0.58,
                    half_h: 0.58,
                    z_center: 0.0,
                },
                LoftSection {
                    x: 3.95,
                    half_w: 0.90,
                    half_h: 0.90,
                    z_center: 0.0,
                },
                LoftSection {
                    x: 4.50,
                    half_w: 1.04,
                    half_h: 1.04,
                    z_center: 0.0,
                },
            ],
            12,
        );
        faces.remove(faces.len() - 1); // 尾端开口
        faces.remove(faces.len() - 1); // 前端开口（套在尾裙内）
        faces
    };
    let rocket_nozzle_inner = {
        let mut faces = loft_x_segments(
            &[
                LoftSection {
                    x: 3.35,
                    half_w: 0.40,
                    half_h: 0.40,
                    z_center: 0.0,
                },
                LoftSection {
                    x: 4.48,
                    half_w: 0.98,
                    half_h: 0.98,
                    z_center: 0.0,
                },
            ],
            12,
        );
        faces.remove(faces.len() - 1); // 尾端开口，露出 Dark 内壁与喉道封口
        faces
    };
    let rocket_spec = vec![
        (rocket_core, BodyMaterial::Body),
        (rocket_nose_band, BodyMaterial::StripeRed),
        (rocket_interstage, BodyMaterial::Dark),
        (rocket_red_band, BodyMaterial::StripeRed),
        (rocket_skirt, BodyMaterial::Engine),
        (rocket_fin_top, BodyMaterial::Body),
        (rocket_fin_bottom, BodyMaterial::Body),
        (rocket_fin_right, BodyMaterial::Body),
        (rocket_fin_left, BodyMaterial::Body),
        (rocket_nozzle_outer, BodyMaterial::Engine),
        (rocket_nozzle_inner, BodyMaterial::Dark),
    ];
    // 物理凸块（独立于渲染，5 个）：芯级圆柱近似 + 4 片尾翼盒（根部贴芯级表面、互不重叠）。
    let rocket_fin_block = [(0.15, 1.02), (2.85, 1.02), (3.40, 2.45), (2.35, 2.45)];
    let rocket_physics = vec![
        cylinder_x_at(1.02, -3.70, 3.35, 12, 0.0, 0.0),
        extrude_xz(&rocket_fin_block, 0.06, 0.0),
        extrude_xz(&rocket_fin_block.map(|(x, z)| (x, -z)), 0.06, 0.0),
        extrude_xy(&rocket_fin_block, -0.06, 0.06),
        extrude_xy(&mirror_y(&rocket_fin_block), -0.06, 0.06),
    ];
    let (rocket_render_parts, rocket_materials) = materialized_parts(rocket_spec);
    let (rocket_faces, rocket_parts) = compound_with_physics(rocket_render_parts, rocket_physics);
    out.push(BodyProfile {
        id: "rocket",
        name: "火箭 (rocket)",
        color: GREEN,
        cd_base: 0.55,
        faces: rocket_faces,
        ball_radius: None,
        nose_angle: Some(0.0),
        streamline: 0.6,
        face_materials: Some(rocket_materials),
        planes: Vec::new(),
        parts: rocket_parts,
    });

    // 流线型翼型：圆头尖尾的机翼截面，沿深度方向拉伸成一段机翼（对比同方向的圆柱）。
    let airfoil_poly = [
        (-4.2, 0.0),
        (-4.0, 0.45),
        (-3.5, 0.78),
        (-2.6, 1.02),
        (-1.4, 1.15),
        (0.0, 1.12),
        (1.6, 0.92),
        (2.9, 0.58),
        (3.8, 0.24),
        (4.2, 0.0),
        (3.8, -0.24),
        (2.9, -0.58),
        (1.6, -0.92),
        (0.0, -1.12),
        (-1.4, -1.15),
        (-2.6, -1.02),
        (-3.5, -0.78),
        (-4.0, -0.45),
    ];
    let (airfoil_faces, airfoil_parts) = compound_parts(vec![extrude_xz(&airfoil_poly, 2.6, 0.0)]);
    out.push(BodyProfile {
        id: "airfoil",
        name: "翼型 (airfoil)",
        color: PINK,
        cd_base: 0.22,
        faces: airfoil_faces,
        ball_radius: None,
        nose_angle: Some(0.0),
        streamline: 0.92,
        face_materials: None,
        planes: Vec::new(),
        parts: airfoil_parts,
    });

    for profile in &mut out {
        if profile.parts.is_empty() {
            profile.planes = planes_from_faces(&profile.faces);
        }
        scale_profile(profile, BODY_SCALE);
    }
    out
}

fn rotate_z(p: Vec3, cos: f32, sin: f32) -> Vec3 {
    Vec3::new(p.x * cos - p.y * sin, p.x * sin + p.y * cos, p.z)
}

/// 绕深度轴（y）俯仰：把 x–z 平面内的形状立起来/压下去。
fn rotate_y(p: Vec3, cos: f32, sin: f32) -> Vec3 {
    Vec3::new(p.x * cos + p.z * sin, p.y, -p.x * sin + p.z * cos)
}

/// 世界姿态 = 先绕 y 轴俯仰（tilt），再绕 z 轴偏航（yaw）。
fn oriented(p: Vec3, yaw_deg: f64, tilt_deg: f64) -> Vec3 {
    let t = tilt_deg.to_radians() as f32;
    let q = rotate_y(p, t.cos(), t.sin());
    let y = yaw_deg.to_radians() as f32;
    rotate_z(q, y.cos(), y.sin())
}

/// Signed distance to the 3D body (positive outside, negative inside) and the
/// outward normal at the nearest face. Spheres use the exact ball SDF; other
/// convex bodies use their face planes (evaluated in the rotated frame).
pub fn body_sdf(p: Vec3, profile: &BodyProfile, yaw_deg: f64, tilt_deg: f64) -> (f32, Vec3) {
    if let Some(r) = profile.ball_radius {
        let len = p.length().max(1e-6);
        return (p.length() - r, p * (1.0 / len));
    }
    // 世界 -> 体坐标：先转回偏航，再转回俯仰。
    let y = -yaw_deg.to_radians() as f32;
    let t = -tilt_deg.to_radians() as f32;
    let pl = rotate_y(rotate_z(p, y.cos(), y.sin()), t.cos(), t.sin());
    let mut best = f32::MAX;
    let mut normal = Vec3::new(-1.0, 0.0, 0.0);
    if profile.parts.is_empty() {
        best = f32::MIN;
        for (n, off) in &profile.planes {
            let d = pl.dot(*n) - off;
            if d > best {
                best = d;
                normal = *n;
            }
        }
    } else {
        // 复合体：先求每个凸块的有向距离（其平面最大值），再取最小（并集）。
        for planes in &profile.parts {
            let mut part_best = f32::MIN;
            let mut part_normal = Vec3::new(-1.0, 0.0, 0.0);
            for (n, off) in planes {
                let d = pl.dot(*n) - off;
                if d > part_best {
                    part_best = d;
                    part_normal = *n;
                }
            }
            if part_best < best {
                best = part_best;
                normal = part_normal;
            }
        }
    }
    // 把法线转回世界坐标（先俯仰再偏航）。
    let world = oriented(normal, yaw_deg, tilt_deg);
    (best, world)
}

/// 旋转后的三维面片（用于绘制试验件）：先俯仰再偏航。
pub fn rotated_faces(profile: &BodyProfile, yaw_deg: f64, tilt_deg: f64) -> Vec<Vec<Vec3>> {
    profile
        .faces
        .iter()
        .map(|face| {
            face.iter()
                .map(|p| oriented(*p, yaw_deg, tilt_deg))
                .collect()
        })
        .collect()
}

/// 迎风宽度（y 方向投影宽）。
pub fn frontal_width(profile: &BodyProfile, yaw_deg: f64, tilt_deg: f64) -> f64 {
    if let Some(r) = profile.ball_radius {
        // 球旋转不变，直接用直径（也避免经纬网格采样的微小差异）。
        return 2.0 * r as f64;
    }
    let corners = rotated_faces(profile, yaw_deg, tilt_deg);
    let max_y = corners
        .iter()
        .flatten()
        .map(|p| p.y)
        .fold(f32::MIN, f32::max);
    let min_y = corners
        .iter()
        .flatten()
        .map(|p| p.y)
        .fold(f32::MAX, f32::min);
    (max_y - min_y) as f64
}

/// 迎风高度（z 方向投影宽）：俯仰会改变它（例如圆锥立起来时更高）。
pub fn frontal_height(profile: &BodyProfile, yaw_deg: f64, tilt_deg: f64) -> f64 {
    if let Some(r) = profile.ball_radius {
        return 2.0 * r as f64;
    }
    let corners = rotated_faces(profile, yaw_deg, tilt_deg);
    let max_z = corners
        .iter()
        .flatten()
        .map(|p| p.z)
        .fold(f32::MIN, f32::max);
    let min_z = corners
        .iter()
        .flatten()
        .map(|p| p.z)
        .fold(f32::MAX, f32::min);
    (max_z - min_z) as f64
}

/// 当前姿态下的阻力系数：基础值 × 迎风宽度比 × 尖端因子。
pub fn drag_coefficient(profile: &BodyProfile, yaw_deg: f64, tilt_deg: f64) -> f64 {
    let w = frontal_width(profile, yaw_deg, tilt_deg);
    let w_max = frontal_width(profile, 45.0, 0.0)
        .max(frontal_width(profile, 0.0, 0.0))
        .max(frontal_width(profile, 0.0, 90.0));
    let mut cd = profile.cd_base * (0.55 + 0.45 * w / w_max);
    if let Some(nose) = profile.nose_angle {
        // 尖端迎风时更流线（×0.72），钝端迎风阻力明显更高（×1.0）。
        // 俯仰会偏离尖端迎风角，因此按 (偏航, 俯仰) 到尖端角的偏离综合计算。
        let delta_yaw = (yaw_deg - nose).rem_euclid(360.0);
        let sin_t = tilt_deg.to_radians().sin().abs();
        let planar = (1.0 - sin_t) * (0.5 + 0.5 * (delta_yaw.to_radians()).cos());
        cd *= 1.0 - 0.28 * planar;
    }
    cd
}

/// 风洞阻力：F = ½·ρ·U²·Cd·A，A = 迎风宽度 × 迎风高度（米²）。
pub fn drag_force(profile: &BodyProfile, yaw_deg: f64, tilt_deg: f64, wind_speed: f64) -> f64 {
    0.5 * 1.2
        * wind_speed
        * wind_speed
        * drag_coefficient(profile, yaw_deg, tilt_deg)
        * frontal_width(profile, yaw_deg, tilt_deg)
        * frontal_height(profile, yaw_deg, tilt_deg)
}

/// 尾流脱涡因子（1 = 钝体照常脱涡；越小 = 尾流越干净、涡旋越少越弱）。
/// 流线型物体（翼型、尖头迎风的圆锥/客机/火箭等）边界层更晚分离，尾流窄，几乎不脱落卡门涡街；
/// 把尖头转过去让钝端迎风，又会重新强烈脱涡。
pub fn wake_factor(profile: &BodyProfile, yaw_deg: f64, tilt_deg: f64) -> f64 {
    let streamline = profile.streamline.clamp(0.0, 1.0);
    let align = if let Some(nose) = profile.nose_angle {
        let delta = (yaw_deg - nose).rem_euclid(360.0);
        let sin_t = tilt_deg.to_radians().sin().abs();
        ((1.0 - sin_t) * (0.5 + 0.5 * delta.to_radians().cos())).clamp(0.0, 1.0)
    } else {
        1.0
    };
    1.0 - 0.93 * streamline * align
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-3
    }

    fn by_id(id: &str) -> BodyProfile {
        profiles()
            .into_iter()
            .find(|p| p.id == id)
            .unwrap_or_else(|| panic!("missing profile {id}"))
    }

    /// 平面 y = `y_target` 与所有面边的交点中最小 x（检查翼面前缘随展向的前/后掠）。
    fn min_x_at_y(p: &BodyProfile, y_target: f32) -> f32 {
        let mut min_x = f32::MAX;
        for face in &p.faces {
            for i in 0..face.len() {
                let a = face[i];
                let b = face[(i + 1) % face.len()];
                if (a.y - y_target) * (b.y - y_target) <= 0.0 && (a.y - b.y).abs() > 1e-6 {
                    let t = (y_target - a.y) / (b.y - a.y);
                    if (0.0..=1.0).contains(&t) {
                        min_x = min_x.min(a.x + (b.x - a.x) * t);
                    }
                }
            }
        }
        min_x
    }

    /// 左右两侧 |y| = `y_target` 截面上的最小 x。
    fn min_x_at_abs_y(p: &BodyProfile, y_target: f32) -> f32 {
        min_x_at_y(p, y_target).min(min_x_at_y(p, -y_target))
    }

    /// 放大后（世界单位）的外接尺寸：(x 长, y 翼展, z 高)。
    fn extents(p: &BodyProfile) -> (f32, f32, f32) {
        let lo = |axis: fn(Vec3) -> f32| {
            p.faces
                .iter()
                .flatten()
                .map(|v| axis(*v))
                .fold(f32::MAX, f32::min)
        };
        let hi = |axis: fn(Vec3) -> f32| {
            p.faces
                .iter()
                .flatten()
                .map(|v| axis(*v))
                .fold(f32::MIN, f32::max)
        };
        let x = |v: Vec3| v.x;
        let y = |v: Vec3| v.y;
        let z = |v: Vec3| v.z;
        (hi(x) - lo(x), hi(y) - lo(y), hi(z) - lo(z))
    }

    /// 45° 偏航/俯仰四组合下放大后顶点的最大 |y| 与最大 |z|（入洞余量用）。
    fn tunnel_reach(p: &BodyProfile) -> (f32, f32) {
        let mut max_y = 0.0_f32;
        let mut max_z = 0.0_f32;
        for yaw in [-45.0_f64, 45.0] {
            for tilt in [-45.0_f64, 45.0] {
                for face in rotated_faces(p, yaw, tilt) {
                    for v in face {
                        max_y = max_y.max(v.y.abs());
                        max_z = max_z.max(v.z.abs());
                    }
                }
            }
        }
        (max_y, max_z)
    }

    /// 按共享顶点把渲染面分成连通簇（同一簇的面共享顶点，顶点按 1e-3 量化）：
    /// 放样机身 / 翼型机翼 / 单片贴图各成一簇，用来判定「独立的翼面簇」。
    fn face_clusters(p: &BodyProfile) -> Vec<usize> {
        fn find(parents: &[usize], mut i: usize) -> usize {
            while parents[i] != i {
                i = parents[i];
            }
            i
        }
        let mut vertex_cluster: std::collections::HashMap<[i32; 3], usize> =
            std::collections::HashMap::new();
        let mut parents: Vec<usize> = Vec::new();
        let mut out = vec![0usize; p.faces.len()];
        for (fi, face) in p.faces.iter().enumerate() {
            let mut roots: Vec<usize> = Vec::new();
            for v in face {
                let k = [
                    (v.x * 1000.0).round() as i32,
                    (v.y * 1000.0).round() as i32,
                    (v.z * 1000.0).round() as i32,
                ];
                let id = *vertex_cluster.entry(k).or_insert_with(|| {
                    parents.push(parents.len());
                    parents.len() - 1
                });
                roots.push(find(&parents, id));
            }
            let root = roots[0];
            for r in roots {
                let r = find(&parents, r);
                if r != root {
                    parents[r] = root;
                }
            }
            out[fi] = root;
        }
        out.iter().map(|&c| find(&parents, c)).collect()
    }

    /// 面数最多的连通簇 id（机身放样永远是试验件里最大的簇；空速管/贴片等小簇不会误判）。
    fn largest_cluster(clusters: &[usize]) -> usize {
        let mut best = usize::MAX;
        let mut best_count = 0usize;
        for &c in clusters {
            let count = clusters.iter().filter(|&&x| x == c).count();
            if count > best_count {
                best_count = count;
                best = c;
            }
        }
        assert!(best != usize::MAX, "no faces to cluster");
        best
    }

    #[test]
    fn material_colors_are_distinct() {
        let materials = [
            BodyMaterial::Glass,
            BodyMaterial::Tire,
            BodyMaterial::Light,
            BodyMaterial::Engine,
            BodyMaterial::Dark,
            BodyMaterial::StripeBlue,
            BodyMaterial::StripeRed,
            BodyMaterial::White,
            BodyMaterial::Belly,
        ];
        let colors: Vec<Rgba> = materials.iter().map(|&m| material_color(m)).collect();
        for i in 0..colors.len() {
            for j in (i + 1)..colors.len() {
                assert_ne!(colors[i], colors[j], "materials {i} and {j} share a color");
            }
        }
        let vehicle_colors: Vec<Rgba> = profiles()
            .into_iter()
            .filter(|p| !p.parts.is_empty())
            .map(|p| p.color)
            .collect();
        assert!(!vehicle_colors.is_empty());
        for (m, c) in materials.iter().zip(&colors) {
            assert!(
                !vehicle_colors.contains(c),
                "{m:?} color {c:?} matches a vehicle body color"
            );
        }
    }

    #[test]
    fn materialized_profiles_align_with_faces() {
        for p in profiles() {
            if let Some(materials) = &p.face_materials {
                assert_eq!(
                    materials.len(),
                    p.faces.len(),
                    "{} face_materials length mismatch",
                    p.id
                );
            }
        }
    }

    #[test]
    fn profiles_cover_solids_and_vehicles() {
        let profiles = profiles();
        assert_eq!(profiles.len(), 17);
        let ids: Vec<&str> = profiles.iter().map(|p| p.id).collect();
        assert_eq!(
            ids,
            vec![
                "cube",
                "tetrahedron",
                "octahedron",
                "pyramid",
                "cylinder",
                "cone",
                "sphere",
                "race_car",
                "van",
                "airliner",
                "f16",
                "j20",
                "baidi",
                "super_sylph",
                "mave",
                "rocket",
                "airfoil"
            ]
        );
        for p in &profiles {
            assert!(p.cd_base > 0.2 && p.cd_base < 1.5, "{} cd", p.id);
            assert!(!p.faces.is_empty(), "{} faces", p.id);
            assert!(
                !p.planes.is_empty() || !p.parts.is_empty(),
                "{} planes",
                p.id
            );
        }
    }

    #[test]
    fn vehicle_profiles_are_built_from_convex_planar_blocks() {
        for id in [
            "race_car",
            "van",
            "airliner",
            "f16",
            "j20",
            "baidi",
            "super_sylph",
            "mave",
            "rocket",
            "airfoil",
        ] {
            let p = by_id(id);
            assert!(!p.parts.is_empty(), "{id} should use convex part planes");
            assert!(p.planes.is_empty());
            assert!(p.ball_radius.is_none());
            // 每张面都必须是平面（渲染器按凸多边形填充）。
            for face in &p.faces {
                assert!(face.len() >= 3, "{id} face too small");
                let mut n = Vec3::ZERO;
                for (i, a) in face.iter().enumerate() {
                    let b = face[(i + 1) % face.len()];
                    n.x += (a.y - b.y) * (a.z + b.z);
                    n.y += (a.z - b.z) * (a.x + b.x);
                    n.z += (a.x - b.x) * (a.y + b.y);
                }
                let n = n.normalized_or(Vec3::new(0.0, 0.0, 1.0));
                let off = n.dot(face[0]);
                for v in face {
                    assert!((n.dot(*v) - off).abs() < 0.05, "{id} has a non-planar face");
                }
            }
            // 中心在体内、远处在体外，法线有限。
            let (d_in, _) = body_sdf(Vec3::ZERO, &p, 0.0, 0.0);
            assert!(d_in < 0.0, "{id} center should be inside: {d_in}");
            let (d_out, n_out) = body_sdf(Vec3::new(25.0, 0.0, 0.0), &p, 0.0, 0.0);
            assert!(d_out > 0.0 && n_out.is_finite(), "{id} far: {d_out}");
            // 迎风尺寸与阻力为正且有限。
            let w = frontal_width(&p, 0.0, 0.0);
            let h = frontal_height(&p, 0.0, 0.0);
            assert!(w > 1.0 && h > 0.5, "{id} size {w} x {h}");
            let drag = drag_force(&p, 0.0, 0.0, 25.0);
            assert!(drag.is_finite() && drag > 0.0, "{id} drag {drag}");
            // 复合体绕竖直轴转动时 SDF 与绘制面片同步旋转。
            let rotated = rotated_faces(&p, 90.0, 0.0);
            assert_eq!(rotated.len(), p.faces.len());
            let (d_rot, _) = body_sdf(Vec3::new(0.0, 25.0, 0.0), &p, 90.0, 0.0);
            assert!(d_rot > 0.0, "{id} rotated far point: {d_rot}");
        }
    }

    #[test]
    fn f1_car_has_wheels_wings_and_materials() {
        let car = by_id("race_car");
        let materials = car
            .face_materials
            .as_ref()
            .expect("race_car should carry per-face materials");
        assert_eq!(materials.len(), car.faces.len());
        // 渲染面预算：单个车辆 ≤ 420。
        assert!(
            car.faces.len() <= 420,
            "F1 car render faces {} exceed the 420 budget",
            car.faces.len()
        );
        // 每张渲染面都必须是平面凸多边形或三角形。
        for face in &car.faces {
            assert_planar_convex(face);
        }
        // 外露轮胎：Tire 面 ≥ 4，左右（y 正负）与前后轴（x 正负）都要有 Tire 面。
        let tire_faces: Vec<&Vec<Vec3>> = car
            .faces
            .iter()
            .zip(materials)
            .filter(|(_, m)| **m == BodyMaterial::Tire)
            .map(|(f, _)| f)
            .collect();
        assert!(tire_faces.len() >= 4, "Tire faces: {}", tire_faces.len());
        assert!(
            tire_faces.iter().copied().flatten().any(|p| p.y > 0.0)
                && tire_faces.iter().copied().flatten().any(|p| p.y < 0.0),
            "tires should appear on both sides"
        );
        let center_x = |face: &Vec<Vec3>| face.iter().map(|p| p.x).sum::<f32>() / face.len() as f32;
        assert!(
            tire_faces.iter().any(|f| center_x(f) < 0.0),
            "front axle should have Tire faces"
        );
        assert!(
            tire_faces.iter().any(|f| center_x(f) > 0.0),
            "rear axle should have Tire faces"
        );
        let engine_faces: Vec<&Vec<Vec3>> = car
            .faces
            .iter()
            .zip(materials)
            .filter(|(_, m)| **m == BodyMaterial::Engine)
            .map(|(f, _)| f)
            .collect();
        // 每个轮胎都必须经由悬挂摆臂接到车身（旧的无连接件版本会红）。
        for (label, x_sign, y_sign) in [
            ("front-right", -1.0_f32, 1.0_f32),
            ("front-left", -1.0, -1.0),
            ("rear-right", 1.0, 1.0),
            ("rear-left", 1.0, -1.0),
        ] {
            let mut tlo = [f32::MAX; 3];
            let mut thi = [f32::MIN; 3];
            let mut count = 0usize;
            for (f, m) in car.faces.iter().zip(materials) {
                if *m != BodyMaterial::Tire {
                    continue;
                }
                let cx = f.iter().map(|p| p.x).sum::<f32>() / f.len() as f32;
                let cy = f.iter().map(|p| p.y).sum::<f32>() / f.len() as f32;
                if cx.signum() != x_sign || cy.signum() != y_sign {
                    continue;
                }
                count += 1;
                for p in f {
                    for (i, v) in [p.x, p.y, p.z].into_iter().enumerate() {
                        tlo[i] = tlo[i].min(v);
                        thi[i] = thi[i].max(v);
                    }
                }
            }
            assert!(count > 0, "{label}: no Tire faces");
            let connected = engine_faces.iter().any(|f| {
                let rooted = f.iter().any(|p| body_sdf(*p, &car, 0.0, 0.0).0 < 0.0);
                let mut lo = [f32::MAX; 3];
                let mut hi = [f32::MIN; 3];
                for p in f.iter() {
                    for (i, v) in [p.x, p.y, p.z].into_iter().enumerate() {
                        lo[i] = lo[i].min(v);
                        hi[i] = hi[i].max(v);
                    }
                }
                rooted
                    && hi[1].min(thi[1]) - lo[1].max(tlo[1]) > 0.05
                    && hi[0].min(thi[0]) - lo[0].max(tlo[0]) > 0.0
                    && hi[2].min(thi[2]) - lo[2].max(tlo[2]) > 0.0
            });
            assert!(
                connected,
                "{label}: tire is not connected to the body by an axle/suspension arm"
            );
        }
        // halo 保护架 3 段都必须有支点嵌进车身/座舱边缘（旧的全悬空版本会红）。
        let halo_faces: Vec<&Vec<Vec3>> = engine_faces
            .iter()
            .copied()
            .filter(|f| {
                f.iter().all(|p| p.x < 0.0 && p.y.abs() < 1.0) && f.iter().any(|p| p.z > 0.5)
            })
            .collect();
        assert_eq!(halo_faces.len(), 18, "halo should be 3 thin segments");
        assert!(
            halo_faces
                .iter()
                .any(|f| f.iter().any(|p| body_sdf(*p, &car, 0.0, 0.0).0 < 0.0)),
            "halo should be anchored to the chassis/cockpit rim"
        );
        // 大尾翼：全部面的最高点明显高于车身（> 1.8 基准 × BODY_SCALE）。
        let max_z = car
            .faces
            .iter()
            .flatten()
            .map(|p| p.z)
            .fold(f32::MIN, f32::max);
        assert!(
            max_z > 1.8 * BODY_SCALE,
            "rear wing top {max_z} should exceed {}",
            1.8 * BODY_SCALE
        );
        // 主色 Body 之外至少用到 5 种材质。
        let mut non_body: Vec<BodyMaterial> = Vec::new();
        for m in materials {
            if *m != BodyMaterial::Body && !non_body.contains(m) {
                non_body.push(*m);
            }
        }
        assert!(
            non_body.len() >= 5,
            "expected at least 5 non-Body materials, got {non_body:?}"
        );
        assert!(
            materials.contains(&BodyMaterial::Body),
            "F1 car should use the Body main color"
        );
        // 物理凸块 3–5 个（主体棱柱 / 鼻锥楔 / 前翼薄板 / 尾翼薄板）。
        assert!(
            (3..=5).contains(&car.parts.len()),
            "F1 physics parts: {}",
            car.parts.len()
        );
        // 45° 偏航/俯仰时放大后的顶点仍落在固定风洞（半宽/半高 10）内。
        for yaw in [-45.0_f64, 45.0] {
            for tilt in [-45.0_f64, 45.0] {
                for face in rotated_faces(&car, yaw, tilt) {
                    for v in face {
                        assert!(
                            v.y.abs() < 10.0 && v.z.abs() < 10.0,
                            "F1 vertex ({}, {}) escapes tunnel at yaw {yaw}, tilt {tilt}",
                            v.y,
                            v.z
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn van_has_glass_wheels_and_loft_body() {
        let van = by_id("van");
        let materials = van
            .face_materials
            .as_ref()
            .expect("van should carry per-face materials");
        assert_eq!(materials.len(), van.faces.len());
        // 渲染面预算：单个车辆 ≤ 420。
        assert!(
            van.faces.len() <= 420,
            "van render faces {} exceed the 420 budget",
            van.faces.len()
        );
        for face in &van.faces {
            assert_planar_convex(face);
        }
        let count = |m: BodyMaterial| materials.iter().filter(|&&x| x == m).count();
        assert!(
            count(BodyMaterial::Glass) >= 2,
            "Glass faces: {}",
            count(BodyMaterial::Glass)
        );
        assert!(
            count(BodyMaterial::Tire) >= 4,
            "Tire faces: {}",
            count(BodyMaterial::Tire)
        );
        assert!(
            count(BodyMaterial::Dark) >= 3,
            "Dark faces: {}",
            count(BodyMaterial::Dark)
        );
        // 面包车六种材质都要用到：主色 / 玻璃 / 轮胎 / 深色饰件 / 车灯 / 轮毂。
        for m in [
            BodyMaterial::Body,
            BodyMaterial::Glass,
            BodyMaterial::Tire,
            BodyMaterial::Dark,
            BodyMaterial::Light,
            BodyMaterial::Engine,
        ] {
            assert!(materials.contains(&m), "van missing material {m:?}");
        }
        // 放样车身：截面变化处拆成三角形（旧的单一棱柱车身只有四边形）。
        let body_triangles = van
            .faces
            .iter()
            .zip(materials)
            .filter(|(f, m)| **m == BodyMaterial::Body && f.len() == 3)
            .count();
        assert!(
            body_triangles >= 32,
            "lofted body should have triangle bands: {body_triangles}"
        );
        // 玻璃：前部中央的挡风玻璃 + 左右两侧的侧窗带。
        let glass: Vec<&Vec<Vec3>> = van
            .faces
            .iter()
            .zip(materials)
            .filter(|(_, m)| **m == BodyMaterial::Glass)
            .map(|(f, _)| f)
            .collect();
        let centroid = |f: &Vec<Vec3>| -> Vec3 {
            f.iter().fold(Vec3::ZERO, |acc, p| acc + *p) * (1.0 / f.len() as f32)
        };
        assert!(
            glass.iter().any(|f| {
                let c = centroid(f);
                c.x < -2.0 * BODY_SCALE && c.y.abs() < 0.6 * BODY_SCALE
            }),
            "missing front windshield glass"
        );
        assert!(
            glass
                .iter()
                .any(|f| f.iter().all(|p| p.y > 0.5 * BODY_SCALE)),
            "missing right side window band"
        );
        assert!(
            glass
                .iter()
                .any(|f| f.iter().all(|p| p.y < -0.5 * BODY_SCALE)),
            "missing left side window band"
        );
        // 方厢：车身在「车身高 90%」处的水平截面宽度 ≥ 最大宽度的 85%
        //（普通椭圆截面只有约 60%，穹顶胶囊车会红）。
        let body_faces: Vec<&Vec<Vec3>> = van
            .faces
            .iter()
            .zip(materials)
            .filter(|(_, m)| **m == BodyMaterial::Body)
            .map(|(f, _)| f)
            .collect();
        let (z_lo, z_hi) = body_faces
            .iter()
            .copied()
            .flatten()
            .fold((f32::MAX, f32::MIN), |(lo, hi), p| {
                (lo.min(p.z), hi.max(p.z))
            });
        let z90 = z_lo + 0.9 * (z_hi - z_lo);
        let mut slice: Vec<f32> = Vec::new();
        for face in &body_faces {
            for i in 0..face.len() {
                let (a, b) = (face[i], face[(i + 1) % face.len()]);
                if (a.z - z90) * (b.z - z90) <= 0.0 && (a.z - b.z).abs() > 1e-6 {
                    let t = (z90 - a.z) / (b.z - a.z);
                    if (0.0..=1.0).contains(&t) {
                        slice.push(a.y + (b.y - a.y) * t);
                    }
                }
            }
        }
        assert!(!slice.is_empty(), "body slice at 90% height is empty");
        let width90 = slice.iter().copied().fold(f32::MIN, f32::max)
            - slice.iter().copied().fold(f32::MAX, f32::min);
        let full_width = body_faces
            .iter()
            .copied()
            .flatten()
            .map(|p| p.y)
            .fold(f32::MIN, f32::max)
            - body_faces
                .iter()
                .copied()
                .flatten()
                .map(|p| p.y)
                .fold(f32::MAX, f32::min);
        assert!(
            width90 / full_width >= 0.85,
            "cabin should be boxy: width at 90% of body height is {:.1}% of full width",
            100.0 * width90 / full_width
        );
        // 四个轮胎：左右两侧、前后两轴都有 Tire 面。
        let tire: Vec<&Vec<Vec3>> = van
            .faces
            .iter()
            .zip(materials)
            .filter(|(_, m)| **m == BodyMaterial::Tire)
            .map(|(f, _)| f)
            .collect();
        assert!(
            tire.iter().any(|f| f.iter().all(|p| p.y > 0.0))
                && tire.iter().any(|f| f.iter().all(|p| p.y < 0.0)),
            "tires should appear on both sides"
        );
        assert!(
            tire.iter().any(|f| centroid(f).x < 0.0),
            "front axle should have Tire faces"
        );
        assert!(
            tire.iter().any(|f| centroid(f).x > 0.0),
            "rear axle should have Tire faces"
        );
        // 物理块：3–5 个粗略凸块（车头楔 + 车厢盒 + 底盘）。
        assert!(
            (3..=5).contains(&van.parts.len()),
            "van physics parts: {}",
            van.parts.len()
        );
        // 45° 偏航/俯仰时放大后的顶点仍落在固定风洞（半宽/半高 10）内。
        for yaw in [-45.0_f64, 45.0] {
            for tilt in [-45.0_f64, 45.0] {
                for face in rotated_faces(&van, yaw, tilt) {
                    for v in face {
                        assert!(
                            v.y.abs() < 10.0 && v.z.abs() < 10.0,
                            "van vertex ({}, {}) escapes tunnel at yaw {yaw}, tilt {tilt}",
                            v.y,
                            v.z
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn airliner_uses_airfoil_wings_and_nacelles() {
        let air = by_id("airliner");
        let materials = air
            .face_materials
            .as_ref()
            .expect("airliner should carry per-face materials");
        assert_eq!(materials.len(), air.faces.len());
        // 渲染面预算：单个车辆 ≤ 420。
        assert!(
            air.faces.len() <= 420,
            "airliner render faces {} exceed the 420 budget",
            air.faces.len()
        );
        for face in &air.faces {
            assert_planar_convex(face);
        }
        // 机翼用 NACA 翼型蒙皮：大面积三角形面片，左右翼都要有（旧版平板机翼只有四边形）。
        let wing_triangles: Vec<&Vec<Vec3>> = air
            .faces
            .iter()
            .zip(materials)
            .filter(|(f, m)| **m == BodyMaterial::Body && f.len() == 3)
            .filter(|(f, _)| f.iter().map(|p| p.y.abs()).fold(0.0_f32, f32::max) > 5.0)
            .map(|(f, _)| f)
            .collect();
        assert!(
            wing_triangles.len() >= 40,
            "airfoil wing triangles: {}",
            wing_triangles.len()
        );
        assert!(
            wing_triangles.iter().any(|f| f.iter().all(|p| p.y > 0.0)),
            "right wing triangles missing"
        );
        assert!(
            wing_triangles.iter().any(|f| f.iter().all(|p| p.y < 0.0)),
            "left wing triangles missing"
        );
        // 材质：主色 Body + Glass 窗带 + Dark 短舱内壁 + StripeBlue 尾翼条纹 + Engine 短舱。
        for m in [
            BodyMaterial::Body,
            BodyMaterial::Glass,
            BodyMaterial::Dark,
            BodyMaterial::StripeBlue,
            BodyMaterial::Engine,
        ] {
            assert!(materials.contains(&m), "airliner missing material {m:?}");
        }
        // 驾驶舱窗带在机头上部；客舱窗带在机身侧面。
        let glass: Vec<&Vec<Vec3>> = air
            .faces
            .iter()
            .zip(materials)
            .filter(|(_, m)| **m == BodyMaterial::Glass)
            .map(|(f, _)| f)
            .collect();
        assert!(
            glass.iter().any(|f| {
                f.iter().map(|p| p.x).sum::<f32>() / (f.len() as f32) < -4.0 * BODY_SCALE
            }),
            "missing cockpit window band on the nose"
        );
        assert!(
            glass
                .iter()
                .any(|f| f.iter().all(|p| p.y > 0.5 * BODY_SCALE))
                && glass
                    .iter()
                    .any(|f| f.iter().all(|p| p.y < -0.5 * BODY_SCALE)),
            "missing cabin window bands on both sides"
        );
        // 垂尾条纹在尾部上方。
        assert!(
            air.faces
                .iter()
                .zip(materials)
                .any(|(f, m)| *m == BodyMaterial::StripeBlue
                    && f.iter().map(|p| p.x).sum::<f32>() / f.len() as f32 > 3.0 * BODY_SCALE),
            "missing StripeBlue tail stripe"
        );
        // 两台发动机短舱挂在左右翼下：Engine 面左右都有，深色进气内壁也左右都有。
        for (m, label) in [
            (BodyMaterial::Engine, "engine nacelle"),
            (BodyMaterial::Dark, "dark intake"),
        ] {
            let faces: Vec<&Vec<Vec3>> = air
                .faces
                .iter()
                .zip(materials)
                .filter(|(_, mm)| **mm == m)
                .map(|(f, _)| f)
                .collect();
            assert!(
                faces.iter().any(|f| f.iter().all(|p| p.y > 0.0)),
                "{label} missing on right side"
            );
            assert!(
                faces.iter().any(|f| f.iter().all(|p| p.y < 0.0)),
                "{label} missing on left side"
            );
        }
        // 中心在体内。
        let (d_in, _) = body_sdf(Vec3::ZERO, &air, 0.0, 0.0);
        assert!(d_in < 0.0, "airliner center should be inside: {d_in}");
        // 翼展：1.35 × 约 4.6 × 2 ≥ 6.4。
        let span = frontal_width(&air, 0.0, 0.0);
        assert!(span >= 6.4, "airliner wingspan shrunk: {span}");
        // 45° 偏航/俯仰时放大后的顶点仍落在固定风洞（半宽/半高 10）内。
        for yaw in [-45.0_f64, 45.0] {
            for tilt in [-45.0_f64, 45.0] {
                for face in rotated_faces(&air, yaw, tilt) {
                    for v in face {
                        assert!(
                            v.y.abs() < 10.0 && v.z.abs() < 10.0,
                            "airliner vertex ({}, {}) escapes tunnel at yaw {yaw}, tilt {tilt}",
                            v.y,
                            v.z
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn f16_and_j20_are_refined_with_distinct_materials() {
        let scale = BODY_SCALE;
        for id in ["f16", "j20"] {
            let plane = by_id(id);
            let materials = plane
                .face_materials
                .as_ref()
                .unwrap_or_else(|| panic!("{id} should carry per-face materials"));
            assert_eq!(
                materials.len(),
                plane.faces.len(),
                "{id} face_materials mismatch"
            );
            let mut distinct = materials.clone();
            distinct.sort_by_key(|m| format!("{m:?}"));
            distinct.dedup();
            assert!(
                distinct.len() >= 4,
                "{id} should use at least 4 materials, got {}",
                distinct.len()
            );
            assert!(
                plane.faces.len() <= 420,
                "{id} render faces {} exceed the 420 budget",
                plane.faces.len()
            );
            for face in &plane.faces {
                assert_planar_convex(face);
            }
            for m in [
                BodyMaterial::Body,
                BodyMaterial::Glass,
                BodyMaterial::Dark,
                BodyMaterial::Engine,
            ] {
                assert!(materials.contains(&m), "{id} missing material {m:?}");
            }
            // 主翼是 NACA 翼型蒙皮：翼尖大 |y| 处有左右两侧 Body 三角面（旧平板翼是四边形），
            // 且翼尖剖面有可见厚度（非零厚度平板）。
            let wing_triangles: Vec<&Vec<Vec3>> = plane
                .faces
                .iter()
                .zip(materials)
                .filter(|(f, m)| **m == BodyMaterial::Body && f.len() == 3)
                .filter(|(f, _)| f.iter().map(|p| p.y.abs()).fold(0.0_f32, f32::max) > 2.4 * scale)
                .map(|(f, _)| f)
                .collect();
            assert!(
                wing_triangles.len() >= 20,
                "{id} airfoil wing triangles: {}",
                wing_triangles.len()
            );
            assert!(
                wing_triangles.iter().any(|f| f.iter().all(|p| p.y > 0.0)),
                "{id} right wing triangles missing"
            );
            assert!(
                wing_triangles.iter().any(|f| f.iter().all(|p| p.y < 0.0)),
                "{id} left wing triangles missing"
            );
            let tip_zs: Vec<f32> = wing_triangles
                .iter()
                .flat_map(|f| f.iter())
                .filter(|p| p.y.abs() > 2.9 * scale)
                .map(|p| p.z)
                .collect();
            assert!(!tip_zs.is_empty(), "{id} wingtip vertices missing");
            let thickness = tip_zs.iter().copied().fold(f32::MIN, f32::max)
                - tip_zs.iter().copied().fold(f32::MAX, f32::min);
            assert!(
                thickness > 0.03,
                "{id} airfoil wing should have visible thickness, got {thickness}"
            );
            let (d_in, _) = body_sdf(Vec3::ZERO, &plane, 0.0, 0.0);
            assert!(d_in < 0.0, "{id} center should be inside: {d_in}");
            // 45° 偏航/俯仰时放大后的顶点仍落在固定风洞（半宽/半高 10）内。
            for yaw in [-45.0_f64, 45.0] {
                for tilt in [-45.0_f64, 45.0] {
                    for face in rotated_faces(&plane, yaw, tilt) {
                        for v in face {
                            assert!(
                                v.y.abs() < 10.0 && v.z.abs() < 10.0,
                                "{id} vertex ({}, {}) escapes tunnel at yaw {yaw}, tilt {tilt}",
                                v.y,
                                v.z
                            );
                        }
                    }
                }
            }
        }
        // F-16：只有 1 个垂直尾翼（高 z 顶点 y 全在中线 ±0.4·scale 内），垂尾涂 StripeRed。
        let f16 = by_id("f16");
        let f16_high: Vec<Vec3> = f16
            .faces
            .iter()
            .flatten()
            .copied()
            .filter(|p| p.z > 1.9 * scale)
            .collect();
        assert!(
            !f16_high.is_empty(),
            "F-16 vertical fin should reach above 1.9*scale"
        );
        for v in &f16_high {
            assert!(
                v.y.abs() <= 0.4 * scale,
                "F-16 high-z vertex y={} outside single-fin centreline",
                v.y
            );
        }
        let f16_materials = f16.face_materials.as_ref().expect("F-16 materials");
        assert!(
            f16.faces
                .iter()
                .zip(f16_materials)
                .any(|(f, m)| *m == BodyMaterial::StripeRed
                    && f.iter().map(|p| p.z).fold(f32::MIN, f32::max) > 1.9 * scale),
            "F-16 fin should carry StripeRed"
        );
        assert!(
            f16_materials.contains(&BodyMaterial::StripeBlue),
            "F-16 should carry a StripeBlue livery accent"
        );
        // J-20：外倾双垂尾——高 z 顶点 y 有正有负且 |y| > 0.9·scale。
        // 垂尾按 wiki 高/长 0.22 压矮（顶端 1.72 基准），阈值随之从 1.9·scale 改为 1.3·scale。
        let j20 = by_id("j20");
        let j20_high: Vec<Vec3> = j20
            .faces
            .iter()
            .flatten()
            .copied()
            .filter(|p| p.z > 1.3 * scale)
            .collect();
        assert!(
            !j20_high.is_empty(),
            "J-20 canted fins should reach above 1.3*scale"
        );
        for v in &j20_high {
            assert!(
                v.y.abs() > 0.9 * scale,
                "J-20 high-z vertex y={} is too close to the centreline (fin should be canted)",
                v.y
            );
        }
        assert!(
            j20_high.iter().any(|p| p.y > 0.0),
            "J-20 right canted fin missing"
        );
        assert!(
            j20_high.iter().any(|p| p.y < 0.0),
            "J-20 left canted fin missing"
        );
    }

    /// 按参考图（wiki：长 21.2 m / 翼展 13.01 m / 高 4.69 m）核对 J-20 比例：
    /// 旧几何高/长 0.289（+32%，垂尾与机身都偏深）必红。
    #[test]
    fn j20_proportions_match_reference() {
        let j20 = by_id("j20");
        let (length, span, height) = extents(&j20);
        let span_over_l = span / length;
        let h_over_l = height / length;
        assert!(
            (0.56..=0.66).contains(&span_over_l),
            "J-20 span/L {span_over_l:.3} should be 0.61±0.05 (wiki 13.01/21.2)"
        );
        assert!(
            (0.19..=0.25).contains(&h_over_l),
            "J-20 H/L {h_over_l:.3} should be 0.22±0.03 (wiki 4.69/21.2); old geometry was 0.289"
        );
        // 宽扁隐身机身：机身簇（含机头尖点的连通簇）中离 x=0 最近的一圈截面宽 > 高的 1.6 倍。
        let clusters = face_clusters(&j20);
        let fuselage_cluster = largest_cluster(&clusters);
        let fus: Vec<Vec3> = j20
            .faces
            .iter()
            .zip(&clusters)
            .filter(|(_, c)| **c == fuselage_cluster)
            .flat_map(|(f, _)| f.iter().copied())
            .collect();
        let ring_x = fus.iter().map(|v| v.x.abs()).fold(f32::MAX, f32::min);
        let mid: Vec<Vec3> = fus
            .into_iter()
            .filter(|v| v.x.abs() - ring_x < 1e-3)
            .collect();
        let width = mid.iter().map(|v| v.y).fold(f32::MIN, f32::max)
            - mid.iter().map(|v| v.y).fold(f32::MAX, f32::min);
        let height = mid.iter().map(|v| v.z).fold(f32::MIN, f32::max)
            - mid.iter().map(|v| v.z).fold(f32::MAX, f32::min);
        assert!(
            width / height > 1.6,
            "J-20 mid-fuselage should be wide and flat (w/h {:.2} < 1.6)",
            width / height
        );
        // 鸭翼保留且在主翼前缘之前：x < -1.6·scale 处仍有 |y| > 1.4·scale 的翼面顶点。
        let canard: Vec<Vec3> = j20
            .faces
            .iter()
            .flatten()
            .copied()
            .filter(|v| v.x < -1.6 * BODY_SCALE && v.y.abs() > 1.4 * BODY_SCALE)
            .collect();
        assert!(
            !canard.is_empty(),
            "J-20 canards ahead of the main wing should remain (reference photos)"
        );
    }

    #[test]
    fn baidi_is_fictional_stealth_fighter_with_swept_wings() {
        let scale = BODY_SCALE;
        let profiles = profiles();
        let ids: Vec<&str> = profiles.iter().map(|p| p.id).collect();
        let j20_i = ids.iter().position(|&id| id == "j20").expect("j20");
        let baidi_i = ids.iter().position(|&id| id == "baidi").expect("baidi");
        let rocket_i = ids.iter().position(|&id| id == "rocket").expect("rocket");
        assert!(
            j20_i < baidi_i && baidi_i < rocket_i,
            "baidi should sit between j20 and rocket: {ids:?}"
        );
        let p = by_id("baidi");
        assert!(
            p.name.contains("白帝") && p.name.contains("科幻"),
            "baidi name should mark 白帝 and 科幻: {}",
            p.name
        );
        // 动作按钮说明必须注明这是科幻/虚构机体。
        let action = crate::flow::ACTIONS
            .iter()
            .find(|a| a.id == "baidi")
            .expect("baidi action");
        assert!(action.label.contains("白帝"), "label: {}", action.label);
        assert!(
            action.label.contains("科幻")
                || action.label.contains("虚构")
                || action.description.contains("科幻")
                || action.description.contains("虚构"),
            "baidi action should say 科幻/虚构: {} / {}",
            action.label,
            action.description
        );
        let materials = p.face_materials.as_ref().expect("baidi materials");
        assert_eq!(materials.len(), p.faces.len());
        let mut distinct = materials.clone();
        distinct.sort_by_key(|m| format!("{m:?}"));
        distinct.dedup();
        assert!(
            distinct.len() >= 4,
            "baidi should use at least 4 materials, got {}",
            distinct.len()
        );
        assert!(
            p.faces.len() <= 420,
            "baidi render faces {} exceed the 420 budget",
            p.faces.len()
        );
        for face in &p.faces {
            assert_planar_convex(face);
        }
        // 翼展：放大后迎风宽度 > 8.0 × 1.35。
        let width = frontal_width(&p, 0.0, 0.0);
        assert!(
            width > 8.0 * scale as f64,
            "baidi wingspan should exceed 8.0*scale, got {width}"
        );
        // 外倾双垂尾：z > 1.5·scale 的顶点 y 有正有负，且 |y| > 0.9·scale。
        let high: Vec<Vec3> = p
            .faces
            .iter()
            .flatten()
            .copied()
            .filter(|v| v.z > 1.5 * scale)
            .collect();
        assert!(
            !high.is_empty(),
            "baidi canted fins should reach above 1.5*scale"
        );
        assert!(high.iter().any(|v| v.y > 0.0), "baidi right fin missing");
        assert!(high.iter().any(|v| v.y < 0.0), "baidi left fin missing");
        for v in &high {
            assert!(
                v.y.abs() > 0.9 * scale,
                "baidi high-z vertex y={} is too close to the centreline (fin should be canted)",
                v.y
            );
        }
        // 参考图（tp6 / cri3）：双垂尾是深色，与白色机身对比；高 z 面应为 Dark 而非机身色。
        let high_dark = p
            .faces
            .iter()
            .zip(materials)
            .filter(|(f, _)| f.iter().all(|v| v.z > 1.5 * scale))
            .map(|(_, m)| *m)
            .collect::<Vec<_>>();
        assert!(
            !high_dark.is_empty() && high_dark.iter().all(|m| *m == BodyMaterial::Dark),
            "baidi canted fins should be Dark (reference mockup), got {high_dark:?}"
        );
        let (d_in, _) = body_sdf(Vec3::ZERO, &p, 0.0, 0.0);
        assert!(d_in < 0.0, "baidi center should be inside: {d_in}");
        // 45° 偏航/俯仰时放大后的顶点仍落在固定风洞（半宽/半高 10）内。
        for yaw in [-45.0_f64, 45.0] {
            for tilt in [-45.0_f64, 45.0] {
                for face in rotated_faces(&p, yaw, tilt) {
                    for v in face {
                        assert!(
                            v.y.abs() < 10.0 && v.z.abs() < 10.0,
                            "baidi vertex ({}, {}) escapes tunnel at yaw {yaw}, tilt {tilt}",
                            v.y,
                            v.z
                        );
                    }
                }
            }
        }
        // 全试验件渲染面合计预算 ≤ 3200。
        let total: usize = profiles.iter().map(|p| p.faces.len()).sum();
        assert!(total <= 3200, "total render faces {total} exceed 3200");
    }

    /// 按参考图（2024 珠海 1:1 概念机 + 展机）：白帝无鸭翼，机头是「鸭嘴型」扁宽喙。
    /// 旧几何（对称尖针头 + 鸭翼）必红。
    #[test]
    fn baidi_has_no_canards_and_duckbill_nose() {
        let scale = BODY_SCALE;
        let p = by_id("baidi");
        let clusters = face_clusters(&p);
        // 机身簇 = 面数最多的连通簇。
        let fuselage = largest_cluster(&clusters);
        let fuselage_pts: Vec<Vec3> = p
            .faces
            .iter()
            .zip(&clusters)
            .filter(|(_, c)| **c == fuselage)
            .flat_map(|(f, _)| f.iter().copied())
            .collect();
        // 主翼前缘根部的 x：机身簇之外、|y| 最大的簇（主翼）的最小 x。
        let wing_cluster = p
            .faces
            .iter()
            .zip(&clusters)
            .filter(|(_, c)| **c != fuselage)
            .max_by(|a, b| {
                let wa = a.0.iter().map(|v| v.y.abs()).fold(0.0_f32, f32::max);
                let wb = b.0.iter().map(|v| v.y.abs()).fold(0.0_f32, f32::max);
                wa.partial_cmp(&wb).unwrap()
            })
            .map(|(_, c)| *c)
            .expect("baidi main wing cluster");
        let wing_pts: Vec<Vec3> = p
            .faces
            .iter()
            .zip(&clusters)
            .filter(|(_, c)| **c == wing_cluster)
            .flat_map(|(f, _)| f.iter().copied())
            .collect();
        let wing_le_root = wing_pts
            .iter()
            .filter(|v| v.y.abs() < 0.9 * scale)
            .map(|v| v.x)
            .fold(f32::MAX, f32::min);
        // 鸭嘴型扁宽机头：机身簇最前 30% 长度内，宽/高 ≥ 1.8（旧尖针头 1.62 必红）。
        let nose_x = fuselage_pts.iter().map(|v| v.x).fold(f32::MAX, f32::min);
        let tail_x = fuselage_pts.iter().map(|v| v.x).fold(f32::MIN, f32::max);
        let nose_cut = nose_x + 0.30 * (tail_x - nose_x);
        let nose: Vec<Vec3> = fuselage_pts
            .iter()
            .copied()
            .filter(|v| v.x < nose_cut)
            .collect();
        let width = nose.iter().map(|v| v.y).fold(f32::MIN, f32::max)
            - nose.iter().map(|v| v.y).fold(f32::MAX, f32::min);
        let height = nose.iter().map(|v| v.z).fold(f32::MIN, f32::max)
            - nose.iter().map(|v| v.z).fold(f32::MAX, f32::min);
        assert!(
            width / height >= 1.8,
            "baidi duckbill nose w/h {:.2} should be ≥ 1.8 (2024 mockup: wide flat beak)",
            width / height
        );
        // 无鸭翼：主翼前缘之前不存在伸出机身侧面的独立翼面簇（座舱/贴片贴合机身不算）。
        // 旧几何鸭翼尖 |y| 1.60·scale 对应处机身半宽 ≈ 0.64·scale（比值 ≈ 2.5）必红。
        let mut cluster_ids: Vec<usize> = clusters.clone();
        cluster_ids.sort_unstable();
        cluster_ids.dedup();
        for c in cluster_ids {
            if c == fuselage {
                continue;
            }
            let pts: Vec<Vec3> = p
                .faces
                .iter()
                .zip(&clusters)
                .filter(|(_, cc)| **cc == c)
                .flat_map(|(f, _)| f.iter().copied())
                .collect();
            let max_x = pts.iter().map(|v| v.x).fold(f32::MIN, f32::max);
            if max_x >= wing_le_root {
                continue; // 不在主翼前缘之前
            }
            let min_x_c = pts.iter().map(|v| v.x).fold(f32::MAX, f32::min);
            // 局部机身半宽：该簇 x 范围上下各放宽 1.0·scale 内的机身顶点最大 |y|（放样环间距较疏）。
            let local_body_half_w = fuselage_pts
                .iter()
                .filter(|v| v.x >= min_x_c - 1.0 * scale && v.x <= max_x + 1.0 * scale)
                .map(|v| v.y.abs())
                .fold(0.0_f32, f32::max);
            let reach = pts.iter().map(|v| v.y.abs()).fold(0.0_f32, f32::max);
            assert!(
                reach <= 1.3 * local_body_half_w.max(0.1),
                "baidi has an independent surface cluster ahead of the main wing (canard?): reaches |y| {reach:.2} vs fuselage half width {local_body_half_w:.2}"
            );
        }
        // 主翼轻微下反：翼尖（|y| > 3.6·scale）最低点低于翼根（|y| ≈ 1.0·scale）平均高度。
        let root_z = {
            let zs: Vec<f32> = wing_pts
                .iter()
                .filter(|v| (v.y.abs() - 1.0 * scale).abs() < 0.15 * scale)
                .map(|v| v.z)
                .collect();
            zs.iter().sum::<f32>() / zs.len().max(1) as f32
        };
        let tip_z = wing_pts
            .iter()
            .filter(|v| v.y.abs() > 3.6 * scale)
            .map(|v| v.z)
            .fold(f32::MAX, f32::min);
        assert!(
            tip_z < root_z - 0.2 * scale,
            "baidi wing should have slight anhedral (tip min z {tip_z:.2} vs root mean z {root_z:.2})"
        );
    }

    /// 改写自 `super_sylph_has_w_wing_and_raised_nacelles`：参考官方线稿（gs_sup-sylph-02/03/04）
    /// 发动机在扁宽后机身内、无翼上短舱；串联双座舱；W 形翼保留；炭黑背 / 灰绿腹双面配色。
    #[test]
    fn super_sylph_has_w_wing_and_tandem_canopy() {
        let scale = BODY_SCALE;
        let profiles = profiles();
        let ids: Vec<&str> = profiles.iter().map(|p| p.id).collect();
        let baidi_i = ids.iter().position(|&id| id == "baidi").expect("baidi");
        let super_sylph_i = ids
            .iter()
            .position(|&id| id == "super_sylph")
            .expect("super_sylph");
        let mave_i = ids.iter().position(|&id| id == "mave").expect("mave");
        let rocket_i = ids.iter().position(|&id| id == "rocket").expect("rocket");
        assert!(
            baidi_i < super_sylph_i && super_sylph_i < mave_i && mave_i < rocket_i,
            "super_sylph and mave should sit between baidi and rocket: {ids:?}"
        );
        let p = by_id("super_sylph");
        assert!(
            p.name.contains("超极希露芙"),
            "super_sylph name should contain 超极希露芙: {}",
            p.name
        );
        let action = crate::flow::ACTIONS
            .iter()
            .find(|a| a.id == "super_sylph")
            .expect("super_sylph action");
        assert!(
            action.label.contains("超极希露芙"),
            "label: {}",
            action.label
        );
        assert!(
            action.description.contains("虚构"),
            "description should say 虚构: {}",
            action.description
        );
        // 说明不再写「翼面上方的发动机短舱」（参考图发动机在机身内）。
        assert!(
            !action.description.contains("短舱"),
            "description should not claim wing-mounted nacelles: {}",
            action.description
        );
        let materials = p.face_materials.as_ref().expect("super_sylph materials");
        assert_eq!(materials.len(), p.faces.len());
        let mut distinct = materials.clone();
        distinct.sort_by_key(|m| format!("{m:?}"));
        distinct.dedup();
        assert!(
            distinct.len() >= 5,
            "super_sylph should use at least 5 materials (two-tone + canopy/nozzles/red), got {}",
            distinct.len()
        );
        assert!(
            p.faces.len() <= 420,
            "super_sylph render faces {} exceed the 420 budget",
            p.faces.len()
        );
        for face in &p.faces {
            assert_planar_convex(face);
        }
        // 配色：主色炭黑偏绿（参考 02 顶视），腹部 Belly 灰绿（参考 03 腹视）；旧浅银白 (203,213,225) 必红。
        assert!(
            p.color.r < 110 && p.color.g < 110 && p.color.b < 110,
            "super_sylph main color should be charcoal (reference top view), got {:?}",
            p.color
        );
        assert!(
            materials.contains(&BodyMaterial::Belly),
            "super_sylph should carry Belly (gray-green underside) faces"
        );
        let belly_z: Vec<f32> = p
            .faces
            .iter()
            .zip(materials)
            .filter(|(_, m)| **m == BodyMaterial::Belly)
            .flat_map(|(f, _)| f.iter())
            .map(|v| v.z)
            .collect();
        let top_z: Vec<f32> = p
            .faces
            .iter()
            .zip(materials)
            .filter(|(_, m)| **m == BodyMaterial::Body)
            .flat_map(|(f, _)| f.iter())
            .map(|v| v.z)
            .collect();
        let belly_mean = belly_z.iter().sum::<f32>() / belly_z.len().max(1) as f32;
        let top_mean = top_z.iter().sum::<f32>() / top_z.len().max(1) as f32;
        assert!(
            belly_mean < top_mean,
            "Belly faces (mean z {belly_mean:.2}) should sit lower than charcoal Body faces ({top_mean:.2})"
        );
        // W 形翼：内段后掠（y≈1.8·scale 处前缘比翼根靠后），外段前掠（y≈3.8·scale 前缘比折点 y≈2.3·scale 靠前）。
        let min_x_root = min_x_at_abs_y(&p, 0.8 * scale);
        let min_x_inner = min_x_at_abs_y(&p, 1.8 * scale);
        let min_x_fold = min_x_at_abs_y(&p, 2.3 * scale);
        let min_x_tip = min_x_at_abs_y(&p, 3.8 * scale);
        assert!(
            min_x_inner > min_x_root + 0.6 * scale,
            "inner wing should be swept back: y≈1.8·scale min x={min_x_inner} vs root {min_x_root}"
        );
        assert!(
            min_x_fold > min_x_inner,
            "inner wing should keep sweeping back to the fold: fold min x={min_x_fold} vs y≈1.8·scale {min_x_inner}"
        );
        assert!(
            min_x_tip < min_x_fold - 0.4 * scale,
            "outer wing should be forward-swept: y≈3.8·scale min x={min_x_tip} vs fold (y≈2.3·scale) {min_x_fold}"
        );
        // 串联双座舱：Glass 面沿 x 分成两个气泡（前小后大），中间由 Dark 舱框隔开。
        let glass_x: Vec<f32> = p
            .faces
            .iter()
            .zip(materials)
            .filter(|(_, m)| **m == BodyMaterial::Glass)
            .flat_map(|(f, _)| f.iter())
            .map(|v| v.x)
            .collect();
        let (g_lo, g_hi) = (
            glass_x.iter().copied().fold(f32::MAX, f32::min),
            glass_x.iter().copied().fold(f32::MIN, f32::max),
        );
        // 串联判定：Glass 的 x 范围内部夹着一圈窄的 Dark 舱框（x 宽 < 0.15·scale、位于机身中心线以上），
        // 且舱框之后的主气泡顶点比之前的前气泡更高（前小后大）。单气泡座舱（无舱框 / 后段不隆起）必红。
        let frame_x: Vec<f32> = p
            .faces
            .iter()
            .zip(materials)
            .filter(|(f, m)| {
                **m == BodyMaterial::Dark
                    && f.iter()
                        .all(|v| v.x > g_lo && v.x < g_hi && v.z > 0.2 * scale)
            })
            .flat_map(|(f, _)| f.iter())
            .map(|v| v.x)
            .collect();
        assert!(
            !frame_x.is_empty(),
            "super_sylph tandem canopy needs a Dark frame ring inside the glass span x {g_lo:.2}..{g_hi:.2}"
        );
        let (frame_lo, frame_hi) = (
            frame_x.iter().copied().fold(f32::MAX, f32::min),
            frame_x.iter().copied().fold(f32::MIN, f32::max),
        );
        assert!(
            frame_hi - frame_lo < 0.15 * scale,
            "canopy frame should be a narrow ring, got x width {:.2}",
            frame_hi - frame_lo
        );
        let glass_pts: Vec<Vec3> = p
            .faces
            .iter()
            .zip(materials)
            .filter(|(_, m)| **m == BodyMaterial::Glass)
            .flat_map(|(f, _)| f.iter().copied())
            .collect();
        let front_top = glass_pts
            .iter()
            .filter(|v| v.x < frame_lo - 0.05 * scale)
            .map(|v| v.z)
            .fold(f32::MIN, f32::max);
        let rear_top = glass_pts
            .iter()
            .filter(|v| v.x > frame_hi + 0.05 * scale)
            .map(|v| v.z)
            .fold(f32::MIN, f32::max);
        assert!(
            rear_top > front_top + 0.15 * scale,
            "rear bubble should be taller than the front bubble (tandem, 前小后大): front top z {front_top:.2}, rear top z {rear_top:.2}"
        );
        // 扁宽后机身 + 两片并排矩形 2D 喷口：机尾 x 最大处有两个 Engine 面簇，中心 y 对称分开。
        let tail_x = p
            .faces
            .iter()
            .flatten()
            .map(|v| v.x)
            .fold(f32::MIN, f32::max);
        let nozzle_y: Vec<f32> = p
            .faces
            .iter()
            .zip(materials)
            .filter(|(f, m)| {
                **m == BodyMaterial::Engine && f.iter().all(|v| v.x > tail_x - 1.6 * scale)
            })
            .flat_map(|(f, _)| f.iter())
            .map(|v| v.y)
            .collect();
        assert!(
            nozzle_y.iter().any(|&y| y > 0.3 * scale) && nozzle_y.iter().any(|&y| y < -0.3 * scale),
            "super_sylph should have two side-by-side 2D nozzles"
        );
        let (d_in, _) = body_sdf(Vec3::ZERO, &p, 0.0, 0.0);
        assert!(d_in < 0.0, "super_sylph center should be inside: {d_in}");
        let (reach_y, reach_z) = tunnel_reach(&p);
        assert!(
            reach_y < 10.0 && reach_z < 10.0,
            "super_sylph escapes tunnel at 45°: |y| {reach_y}, |z| {reach_z}"
        );
        let total: usize = profiles.iter().map(|p| p.faces.len()).sum();
        assert!(total <= 3200, "total render faces {total} exceed 3200");
    }

    /// 参考数据：FFR-31MR/D 全长 22 m / 全幅 13.2 m（0.60），FFR-41MR Mave 22.2 / 14.63（0.66）；
    /// 旧几何两机 length/span ≈ 1.04–1.14（太墩）必红。
    #[test]
    fn super_sylph_and_mave_have_long_proportions() {
        for id in ["super_sylph", "mave"] {
            let p = by_id(id);
            let (length, span, _) = extents(&p);
            let ratio = length / span;
            assert!(
                (1.40..=1.70).contains(&ratio),
                "{id} length/span {ratio:.3} should be 1.45–1.60 (wiki 22/13.2 = 1.67, 22.2/14.63 = 1.52)"
            );
            // 细长尖机头：机身最前 25% 长度内的最大截面半宽 < 机身后段最大半宽的 60%。
            // 机身簇 = 面数最多的连通簇（Mave 空速管是最靠前的独立簇，不能当机身）。
            let clusters = face_clusters(&p);
            let fuselage = largest_cluster(&clusters);
            let fus: Vec<Vec3> = p
                .faces
                .iter()
                .zip(&clusters)
                .filter(|(_, c)| **c == fuselage)
                .flat_map(|(f, _)| f.iter().copied())
                .collect();
            let tail_x = fus.iter().map(|v| v.x).fold(f32::MIN, f32::max);
            let nose_x = fus.iter().map(|v| v.x).fold(f32::MAX, f32::min);
            let nose_cut = nose_x + 0.25 * (tail_x - nose_x);
            let nose_hw = fus
                .iter()
                .filter(|v| v.x < nose_cut)
                .map(|v| v.y.abs())
                .fold(0.0_f32, f32::max);
            let max_hw = fus.iter().map(|v| v.y.abs()).fold(0.0_f32, f32::max);
            assert!(
                nose_hw < 0.6 * max_hw,
                "{id} nose should be slender: front-25% max half width {nose_hw:.2} vs fuselage max {max_hw:.2}"
            );
        }
    }

    /// 替换 `mave_is_tailless_forward_swept`：参考 Platz 完成品（platz_02/04/05）Mave 有两片
    /// 大外倾垂尾（红白尾饰），炭黑机身 + 白色机头段；旧无垂尾浅灰白几何必红。
    #[test]
    fn mave_has_canted_twin_tails_and_forward_swept_wings() {
        let scale = BODY_SCALE;
        let p = by_id("mave");
        assert!(
            p.name.contains("Mave"),
            "mave name should contain Mave: {}",
            p.name
        );
        let action = crate::flow::ACTIONS
            .iter()
            .find(|a| a.id == "mave")
            .expect("mave action");
        assert!(action.label.contains("Mave"), "label: {}", action.label);
        assert!(
            action.description.contains("虚构"),
            "description should say 虚构: {}",
            action.description
        );
        // 说明不再写「无垂尾」（参考图证明 Mave 有双外倾垂尾）。
        assert!(
            !action.description.contains("无垂尾"),
            "description should not claim Mave is tailless: {}",
            action.description
        );
        assert!(
            p.faces.len() <= 420,
            "mave render faces {} exceed the 420 budget",
            p.faces.len()
        );
        for face in &p.faces {
            assert_planar_convex(face);
        }
        // 前掠翼：翼梢（|y| > 3.6·scale）前缘比 y≈1.0·scale 处更靠前（x 更小）。
        let min_x_root = min_x_at_abs_y(&p, 1.0 * scale);
        let min_x_tip = min_x_at_abs_y(&p, 3.6 * scale);
        assert!(
            min_x_tip < min_x_root - 0.8 * scale,
            "mave wing should be forward-swept: tip min x={min_x_tip}, y≈1.0·scale min x={min_x_root}"
        );
        // 双外倾垂尾：z > 1.2·scale 的顶点恰好聚成 2 个按 y 分开的簇，簇顶端 |y| 均值 > 簇底端 |y| 均值。
        let tall: Vec<Vec3> = p
            .faces
            .iter()
            .flatten()
            .copied()
            .filter(|v| v.z > 1.2 * scale)
            .collect();
        assert!(
            !tall.is_empty(),
            "mave should have tall vertical-tail vertices above 1.2*scale (reference: twin canted fins)"
        );
        let right = tall.iter().filter(|v| v.y > 0.0).count();
        let left = tall.iter().filter(|v| v.y < 0.0).count();
        assert!(
            right > 0 && left > 0,
            "mave tall vertices should split into right/left tail clusters: {right}/{left}"
        );
        assert!(
            tall.iter().all(|v| v.y.abs() > 0.3 * scale),
            "mave should have no tall centreline vertices (two separate tails, not one fin)"
        );
        // 按 y 聚类：右侧簇按 y 排序后应连续（无第二片右垂尾）；用 y 符号分簇后再按 |y| 的间隔检查只有 1 个簇/侧。
        for sign in [1.0_f32, -1.0] {
            let mut ys: Vec<f32> = tall
                .iter()
                .filter(|v| v.y.signum() == sign)
                .map(|v| v.y.abs())
                .collect();
            ys.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let mut clusters = 1;
            for w in ys.windows(2) {
                if w[1] - w[0] > 0.8 * scale {
                    clusters += 1;
                }
            }
            assert_eq!(clusters, 1, "mave should have exactly one tail per side");
        }
        // 外倾：取含高顶点的垂尾面（含翼根环）的全部顶点，比较最高 30% 与最低 30% 高度带的 |y| 均值。
        let tail_pts: Vec<Vec3> = p
            .faces
            .iter()
            .filter(|f| f.iter().any(|v| v.z > 1.2 * scale))
            .flat_map(|f| f.iter().copied())
            .collect();
        let z_top = tail_pts.iter().map(|v| v.z).fold(f32::MIN, f32::max);
        let z_bottom = tail_pts.iter().map(|v| v.z).fold(f32::MAX, f32::min);
        let mean_abs_y = |lo: f32, hi: f32| -> f32 {
            let sel: Vec<f32> = tail_pts
                .iter()
                .filter(|v| v.z >= lo && v.z <= hi)
                .map(|v| v.y.abs())
                .collect();
            sel.iter().sum::<f32>() / sel.len().max(1) as f32
        };
        let top_mean = mean_abs_y(z_top - 0.3 * (z_top - z_bottom), z_top);
        let bottom_mean = mean_abs_y(z_bottom, z_bottom + 0.3 * (z_top - z_bottom));
        assert!(
            top_mean > bottom_mean + 0.2 * scale,
            "mave tails should cant outward: top mean |y| {top_mean:.2} vs bottom {bottom_mean:.2}"
        );
        let materials = p.face_materials.as_ref().expect("mave materials");
        assert_eq!(materials.len(), p.faces.len());
        assert!(
            materials.contains(&BodyMaterial::Dark),
            "mave should have Dark faces (intakes / nozzles)"
        );
        assert!(
            materials.contains(&BodyMaterial::StripeRed),
            "mave should have StripeRed stripe faces"
        );
        // 配色：炭黑主色（参考 platz_04 近黑涂装；旧浅灰白 (226,232,240) 必红）+ 白色机头段。
        assert!(
            p.color.r < 70 && p.color.g < 70 && p.color.b < 70,
            "mave main color should be near-black charcoal, got {:?}",
            p.color
        );
        assert!(
            materials.contains(&BodyMaterial::White),
            "mave should carry White nose-section faces (reference platz_04 white nose)"
        );
        let white_min_x = p
            .faces
            .iter()
            .zip(materials)
            .filter(|(_, m)| **m == BodyMaterial::White)
            .flat_map(|(f, _)| f.iter())
            .map(|v| v.x)
            .fold(f32::MAX, f32::min);
        let body_min_x = p
            .faces
            .iter()
            .zip(materials)
            .filter(|(_, m)| **m == BodyMaterial::Body)
            .flat_map(|(f, _)| f.iter())
            .map(|v| v.x)
            .fold(f32::MAX, f32::min);
        assert!(
            white_min_x < body_min_x + 0.1,
            "mave white section should reach the nose tip (white min x {white_min_x:.2} vs body {body_min_x:.2})"
        );
        let (d_in, _) = body_sdf(Vec3::ZERO, &p, 0.0, 0.0);
        assert!(d_in < 0.0, "mave center should be inside: {d_in}");
        let (reach_y, reach_z) = tunnel_reach(&p);
        assert!(
            reach_y < 10.0 && reach_z < 10.0,
            "mave escapes tunnel at 45°: |y| {reach_y}, |z| {reach_z}"
        );
    }

    #[test]
    fn rocket_has_nozzle_skirt_and_banded_body() {
        let scale = BODY_SCALE;
        let rocket = by_id("rocket");
        let materials = rocket
            .face_materials
            .as_ref()
            .expect("rocket should carry per-face materials");
        assert_eq!(materials.len(), rocket.faces.len());
        assert!(
            rocket.faces.len() <= 420,
            "rocket render faces {} exceed the 420 budget",
            rocket.faces.len()
        );
        for face in &rocket.faces {
            assert_planar_convex(face);
        }
        let count = |m: BodyMaterial| materials.iter().filter(|&&x| x == m).count();
        assert!(count(BodyMaterial::Dark) >= 1, "rocket missing Dark faces");
        assert!(
            count(BodyMaterial::Engine) >= 1,
            "rocket missing Engine faces"
        );
        assert!(
            count(BodyMaterial::StripeRed) >= 1,
            "rocket missing StripeRed band faces"
        );
        // 机身分段色带：鼻尖与芯级都刷了 StripeRed，级间段为 Dark。
        let stripe_faces: Vec<&Vec<Vec3>> = rocket
            .faces
            .iter()
            .zip(materials)
            .filter(|(_, m)| **m == BodyMaterial::StripeRed)
            .map(|(f, _)| f)
            .collect();
        assert!(
            stripe_faces
                .iter()
                .flat_map(|f| f.iter())
                .any(|v| v.x < -5.0 * scale),
            "rocket nose band should be StripeRed"
        );
        assert!(
            stripe_faces.iter().any(|f| {
                let cx = f.iter().map(|v| v.x).sum::<f32>() / f.len() as f32;
                cx > 0.45 * scale && cx < 1.35 * scale
            }),
            "rocket core stage should carry a StripeRed band"
        );
        assert!(
            rocket
                .faces
                .iter()
                .zip(materials)
                .any(|(f, m)| *m == BodyMaterial::Dark
                    && f.iter().all(|v| v.x > -2.5 * scale && v.x < -1.6 * scale)),
            "rocket should have a Dark interstage band"
        );
        // 尾裙扩张：尾裙处半径大于上面级半径。
        let radial = |v: &Vec3| (v.y * v.y + v.z * v.z).sqrt();
        let band_radius = |x0: f32, x1: f32| -> f32 {
            rocket
                .faces
                .iter()
                .filter(|f| {
                    let cx = f.iter().map(|v| v.x).sum::<f32>() / f.len() as f32;
                    cx > x0 * scale && cx < x1 * scale
                })
                .flat_map(|f| f.iter())
                .map(radial)
                .fold(0.0_f32, f32::max)
        };
        let upper_radius = band_radius(-3.4, -2.6);
        let skirt_radius = band_radius(2.85, 3.3);
        assert!(
            upper_radius > 0.5 * scale && skirt_radius > upper_radius + 0.08 * scale,
            "rocket tail skirt should flare wider than the upper stage: skirt {skirt_radius} vs upper {upper_radius}"
        );
        // 内凹喷管：尾部 Engine 外套 + Dark 内壁，外套沿 +x 扩张，内壁收在外套里面。
        let tail_faces = |m: BodyMaterial| -> Vec<&Vec<Vec3>> {
            rocket
                .faces
                .iter()
                .zip(materials)
                .filter(|(f, mm)| **mm == m && f.iter().all(|v| v.x >= 3.0 * scale))
                .map(|(f, _)| f)
                .collect()
        };
        let nozzle_outer = tail_faces(BodyMaterial::Engine);
        let nozzle_inner = tail_faces(BodyMaterial::Dark);
        assert!(!nozzle_outer.is_empty(), "rocket nozzle outer missing");
        assert!(!nozzle_inner.is_empty(), "rocket nozzle inner wall missing");
        let outer_x = |scale_v: &[&Vec<Vec3>]| {
            scale_v
                .iter()
                .flat_map(|f| f.iter())
                .map(|v| v.x)
                .fold((f32::MAX, f32::MIN), |(lo, hi), x| (lo.min(x), hi.max(x)))
        };
        let outer_max_r = nozzle_outer
            .iter()
            .flat_map(|f| f.iter())
            .filter(|v| v.x > outer_x(&nozzle_outer).1 - 0.05 * scale)
            .map(radial)
            .fold(0.0_f32, f32::max);
        let outer_min_r = nozzle_outer
            .iter()
            .flat_map(|f| f.iter())
            .filter(|v| v.x < outer_x(&nozzle_outer).0 + 0.05 * scale)
            .map(radial)
            .fold(0.0_f32, f32::max);
        assert!(
            outer_max_r > outer_min_r + 0.2 * scale,
            "rocket nozzle should expand toward the exit: exit r {outer_max_r} vs throat {outer_min_r}"
        );
        let inner_max_r = nozzle_inner
            .iter()
            .flat_map(|f| f.iter())
            .map(radial)
            .fold(0.0_f32, f32::max);
        assert!(
            inner_max_r < outer_max_r,
            "rocket nozzle inner wall should sit inside the outer bell: inner {inner_max_r} vs outer {outer_max_r}"
        );
        assert!(
            outer_x(&nozzle_inner).1 < outer_x(&nozzle_outer).1 + 0.05 * scale,
            "rocket nozzle inner wall should stop at/inside the outer exit"
        );
        // 物理块 ≤ 6，原点在体内，45° 姿态不出固定风洞。
        assert!(!rocket.parts.is_empty(), "rocket needs physics blocks");
        assert!(
            rocket.parts.len() <= 6,
            "rocket physics blocks {} exceed 6",
            rocket.parts.len()
        );
        let (d_in, _) = body_sdf(Vec3::ZERO, &rocket, 0.0, 0.0);
        assert!(d_in < 0.0, "rocket origin should be inside: {d_in}");
        let (reach_y, reach_z) = tunnel_reach(&rocket);
        assert!(
            reach_y < 10.0 && reach_z < 10.0,
            "rocket escapes tunnel at 45°: |y| {reach_y}, |z| {reach_z}"
        );
    }

    #[test]
    fn all_vehicles_stay_within_face_budget_and_have_materials() {
        let profiles = profiles();
        let mut total = 0usize;
        for p in &profiles {
            total += p.faces.len();
        }
        assert!(total <= 3200, "total render faces {total} exceed 3200");
        for id in [
            "race_car",
            "van",
            "airliner",
            "f16",
            "j20",
            "baidi",
            "super_sylph",
            "mave",
            "rocket",
        ] {
            let p = profiles
                .iter()
                .find(|p| p.id == id)
                .unwrap_or_else(|| panic!("missing vehicle profile {id}"));
            let materials = p
                .face_materials
                .as_ref()
                .unwrap_or_else(|| panic!("{id} should carry per-face materials"));
            assert_eq!(
                materials.len(),
                p.faces.len(),
                "{id} face_materials length mismatch"
            );
            let mut non_body: Vec<BodyMaterial> = materials
                .iter()
                .copied()
                .filter(|m| *m != BodyMaterial::Body)
                .collect();
            non_body.sort_by_key(|m| format!("{m:?}"));
            non_body.dedup();
            assert!(
                non_body.len() >= 3,
                "{id} should use at least 3 non-Body materials, got {:?}",
                non_body
            );
            assert!(
                p.faces.len() <= 420,
                "{id} render faces {} exceed the 420 budget",
                p.faces.len()
            );
            assert!(!p.parts.is_empty(), "{id} needs physics blocks");
            let (d_in, _) = body_sdf(Vec3::ZERO, p, 0.0, 0.0);
            assert!(d_in < 0.0, "{id} origin should be inside: {d_in}");
        }
    }

    #[test]
    fn sdf_is_negative_inside_and_positive_outside() {
        let cube = by_id("cube");
        let (d_in, _) = body_sdf(Vec3::ZERO, &cube, 0.0, 0.0);
        assert!((d_in + 5.4).abs() < 0.2, "cube center: {d_in}");
        let (d_out, n_out) = body_sdf(Vec3::new(8.1, 0.0, 0.0), &cube, 0.0, 0.0);
        assert!(
            approx(d_out as f64, 2.7),
            "right of cube face at x=5.4: {d_out}"
        );
        assert!(approx(n_out.x as f64, 1.0) && n_out.y.abs() < 1e-5 && n_out.z.abs() < 1e-5);
        // 偏航后 SDF 跟着旋转：转到 45° 后对角方向变成面。
        let (d45, _) = body_sdf(Vec3::new(8.1, 0.0, 0.0), &cube, 45.0, 0.0);
        assert!(
            (d45 as f64 - (8.1 - 5.4 * std::f64::consts::SQRT_2)).abs() < 0.2,
            "yawed cube sdf: {d45}"
        );
        // 俯仰后 SDF 同样跟着旋转：立方体立起来 90° 后，原来的顶面转到了 +x 方向。
        let (d_tilt, n_tilt) = body_sdf(Vec3::new(8.1, 0.0, 0.0), &cube, 0.0, 90.0);
        assert!(approx(d_tilt as f64, 2.7), "tilted cube sdf: {d_tilt}");
        assert!(
            approx(n_tilt.x as f64, 1.0),
            "the original top face now faces +x: {n_tilt:?}"
        );
        // 立起来的立方体：正上方 (0,0,8.1) 是原来的 +x 侧面，法线朝上。
        let (d_up, n_up) = body_sdf(Vec3::new(0.0, 0.0, 8.1), &cube, 0.0, 90.0);
        assert!(approx(d_up as f64, 2.7), "above the standing cube: {d_up}");
        assert!(
            approx(n_up.z as f64, 1.0),
            "normal points up at the standing face: {n_up:?}"
        );
        // 球体：精确球 SDF（半径 3×1.35 = 4.05）。
        let sphere = by_id("sphere");
        let (d, n) = body_sdf(Vec3::new(6.75, 0.0, 0.0), &sphere, 0.0, 0.0);
        assert!(approx(d as f64, 2.7));
        assert!(approx(n.x as f64, 1.0));
        let (d0, _) = body_sdf(Vec3::ZERO, &sphere, 45.0, 30.0);
        assert!(approx(d0 as f64, -4.05));
    }

    #[test]
    fn drag_grows_with_wind_squared_and_changes_with_rotation() {
        let cube = by_id("cube");
        let f1 = drag_force(&cube, 0.0, 0.0, 20.0);
        let f2 = drag_force(&cube, 0.0, 0.0, 40.0);
        assert!(approx(f2 / f1, 4.0), "drag 正比于 U²: {f1} vs {f2}");
        assert!(drag_force(&cube, 45.0, 0.0, 25.0) > drag_force(&cube, 0.0, 0.0, 25.0));
        // 球是旋转对称的，阻力不随角度变化。
        let sphere = by_id("sphere");
        assert!(approx(
            drag_force(&sphere, 0.0, 25.0, 25.0),
            drag_force(&sphere, 137.0, 40.0, 25.0)
        ));
    }

    #[test]
    fn pointed_nose_into_wind_feels_less_drag_than_blunt_end() {
        let cone = by_id("cone");
        assert!(
            drag_force(&cone, 0.0, 0.0, 25.0) < drag_force(&cone, 180.0, 0.0, 25.0),
            "尖朝风阻力更小：{} vs {}",
            drag_force(&cone, 0.0, 0.0, 25.0),
            drag_force(&cone, 180.0, 0.0, 25.0)
        );
    }

    #[test]
    fn tilt_can_stand_the_cone_axis_up_against_the_horizon() {
        let cone = by_id("cone");
        // 俯仰 0°：轴线水平，迎风高度只有直径约 6×1.35 = 8.1。
        let h0 = frontal_height(&cone, 0.0, 0.0);
        assert!(approx(h0, 8.1), "horizontal cone height {h0}");
        // 俯仰 90°：轴线竖直，迎风高度变成整个锥长 ≈ 7.5×1.35 = 10.125，宽度变直径 8.1。
        let h90 = frontal_height(&cone, 0.0, 90.0);
        let w90 = frontal_width(&cone, 0.0, 90.0);
        assert!(approx(h90, 10.125), "standing cone height {h90}");
        assert!(h90 > h0 + 1.0, "standing cone is taller: {h90} vs {h0}");
        assert!(approx(w90, 8.1), "standing cone width {w90}");
        // 中间角度：轴线与水平线成 45°，高度介于两者之间。
        let h45 = frontal_height(&cone, 0.0, 45.0);
        assert!(h45 > h0 && h45 < h90, "45° tilt height between: {h45}");
        // 圆柱的轴沿深度方向，绕深度轴俯仰不改变它（对称轴与转轴重合）。
        let cyl = by_id("cylinder");
        assert!(approx(
            frontal_height(&cyl, 0.0, 90.0),
            frontal_height(&cyl, 0.0, 0.0)
        ));
    }

    #[test]
    fn frontal_width_matches_geometry() {
        let cube = by_id("cube");
        assert!(approx(frontal_width(&cube, 0.0, 0.0), 10.8));
        assert!(approx(
            frontal_width(&cube, 45.0, 0.0),
            10.8 * std::f64::consts::SQRT_2
        ));
        let sphere = by_id("sphere");
        assert!(approx(frontal_width(&sphere, 30.0, 20.0), 8.1));
        // 圆柱轴沿 y：偏航 0° 时深度方向是轴长 8×1.35=10.8，偏航 90° 后轴顺风向、深度变直径 6×1.35=8.1。
        let cyl = by_id("cylinder");
        assert!(approx(frontal_width(&cyl, 0.0, 0.0), 10.8));
        assert!(approx(frontal_width(&cyl, 90.0, 0.0), 8.1));
    }

    #[test]
    fn body_scale_makes_every_body_larger_and_fits_tunnel() {
        // 立方体边长 8 -> 8×1.35 = 10.8。
        let cube = by_id("cube");
        let w = frontal_width(&cube, 0.0, 0.0);
        assert!((w - 8.0 * 1.35).abs() < 0.01, "cube width {w}");
        // 球半径 3 -> 3×1.35 = 4.05，精确球 SDF 在 (5,0,0) 处为 5 − 4.05。
        let sphere = by_id("sphere");
        let r = sphere.ball_radius.expect("sphere radius");
        assert!((r - 3.0 * 1.35).abs() < 0.01, "sphere radius {r}");
        let (d, _) = body_sdf(Vec3::new(5.0, 0.0, 0.0), &sphere, 0.0, 0.0);
        assert!(
            (d - (5.0 - 3.0 * 1.35)).abs() < 1e-3,
            "sphere sdf at (5,0,0): {d}"
        );
        // 放大后每个试验件旋转 0°/90° 的所有顶点都落在固定风洞（半宽/半高 10）内。
        for p in profiles() {
            for yaw in [0.0_f64, 90.0] {
                for face in rotated_faces(&p, yaw, 0.0) {
                    for v in face {
                        assert!(
                            v.y.abs() < 10.0,
                            "{} yaw {yaw}: vertex y={} escapes tunnel",
                            p.id,
                            v.y
                        );
                        assert!(
                            v.z.abs() < 10.0,
                            "{} yaw {yaw}: vertex z={} escapes tunnel",
                            p.id,
                            v.z
                        );
                    }
                }
            }
        }
        // 非立方体车辆抽测：客机翼展放大后仍足够大（4.8×2×1.35 = 12.96 ≥ 6.4）。
        let airliner = by_id("airliner");
        let span = frontal_width(&airliner, 0.0, 0.0);
        assert!(span >= 6.4, "airliner wingspan shrunk: {span}");
    }

    #[test]
    fn streamlined_shapes_reduce_vortex_shedding() {
        let airfoil = by_id("airfoil");
        let aligned = wake_factor(&airfoil, 0.0, 0.0);
        let reversed = wake_factor(&airfoil, 180.0, 0.0);
        assert!(aligned < 0.25, "airfoil aligned wake: {aligned}");
        assert!(reversed > 0.9, "airfoil reversed wake: {reversed}");
        let cube = by_id("cube");
        assert!((wake_factor(&cube, 0.0, 0.0) - 1.0).abs() < 1e-6);
        let cone = by_id("cone");
        assert!(wake_factor(&cone, 0.0, 0.0) < wake_factor(&cone, 180.0, 0.0));
        let airliner = by_id("airliner");
        assert!(wake_factor(&airliner, 0.0, 0.0) < wake_factor(&airliner, 180.0, 0.0));
        let f16 = by_id("f16");
        let j20 = by_id("j20");
        assert!(wake_factor(&f16, 0.0, 0.0) < wake_factor(&f16, 180.0, 0.0));
        assert!(wake_factor(&j20, 0.0, 0.0) < wake_factor(&j20, 180.0, 0.0));
        // 两种战斗机外形不同（歼-20 有鸭翼 + 双垂尾，面片/部件更多）。
        assert!(j20.parts.len() > f16.parts.len());
        // 俯仰起把尖头转偏也会减弱流线效果（不再正对来流）。
        let tilted = wake_factor(&airfoil, 0.0, 60.0);
        assert!(tilted > aligned && tilted < reversed);
    }

    fn newell(face: &[Vec3]) -> Vec3 {
        let mut n = Vec3::ZERO;
        for (i, a) in face.iter().enumerate() {
            let b = face[(i + 1) % face.len()];
            n.x += (a.y - b.y) * (a.z + b.z);
            n.y += (a.z - b.z) * (a.x + b.x);
            n.z += (a.x - b.x) * (a.y + b.y);
        }
        n
    }

    fn assert_planar_convex(face: &[Vec3]) {
        assert!(face.len() >= 3, "face has fewer than 3 vertices");
        let normal = newell(face);
        let len = normal.length();
        assert!(len > 1e-6, "degenerate face (Newell normal {len})");
        let n = normal * (1.0 / len);
        let off = n.dot(face[0]);
        for v in face {
            let d = (n.dot(*v) - off).abs();
            assert!(d < 0.05, "non-planar face: vertex is {d} off its plane");
        }
        if face.len() == 3 {
            return;
        }
        // 投影到法线平面（丢掉法线分量最大的坐标轴），再检查 2D 叉积同号。
        let drop = if n.x.abs() >= n.y.abs() && n.x.abs() >= n.z.abs() {
            0
        } else if n.y.abs() >= n.z.abs() {
            1
        } else {
            2
        };
        let pts: Vec<(f32, f32)> = face
            .iter()
            .map(|p| match drop {
                0 => (p.y, p.z),
                1 => (p.x, p.z),
                _ => (p.x, p.y),
            })
            .collect();
        let mut sign = 0.0_f32;
        for i in 0..pts.len() {
            let a = pts[i];
            let b = pts[(i + 1) % pts.len()];
            let c = pts[(i + 2) % pts.len()];
            let cross = (b.0 - a.0) * (c.1 - b.1) - (b.1 - a.1) * (c.0 - b.0);
            if cross.abs() < 1e-6 {
                continue;
            }
            if sign == 0.0 {
                sign = cross.signum();
            } else {
                assert!(
                    cross.signum() == sign,
                    "non-convex face: cross products change sign"
                );
            }
        }
        assert_ne!(sign, 0.0, "face has no area after projection");
    }

    #[test]
    fn loft_faces_are_planar_and_convex() {
        let sections = [
            LoftSection {
                x: -4.0,
                half_w: 0.6,
                half_h: 0.4,
                z_center: 0.0,
            },
            LoftSection {
                x: 0.0,
                half_w: 1.2,
                half_h: 0.8,
                z_center: 0.1,
            },
            LoftSection {
                x: 4.0,
                half_w: 0.7,
                half_h: 0.3,
                z_center: 0.0,
            },
        ];
        let faces = loft_x(&sections);
        assert!(!faces.is_empty());
        assert!(
            faces.iter().any(|f| f.len() == 4),
            "coplanar bands should stay quads"
        );
        assert!(
            faces.iter().any(|f| f.len() == 3),
            "twisted bands should split into triangles"
        );
        for face in &faces {
            assert_planar_convex(face);
        }
        // `loft_x` 仍是普通椭圆（指数 2），与超椭圆接口 n=2 的结果逐点一致。
        assert_eq!(faces, loft_x_super(&sections, LOFT_SEGMENTS, 2.0));
        // 超椭圆 n=5：同样逐面平面凸，且侧壁近竖直、车顶较平（方厢截面）。
        let boxy = loft_x_super(&sections, LOFT_SEGMENTS, 5.0);
        for face in &boxy {
            assert_planar_convex(face);
        }
        let cabin = [
            LoftSection {
                x: -2.0,
                half_w: 1.64,
                half_h: 1.425,
                z_center: 0.075,
            },
            LoftSection {
                x: 2.0,
                half_w: 1.64,
                half_h: 1.425,
                z_center: 0.075,
            },
        ];
        let width_at = |faces: &[Vec<Vec3>], z: f32| -> f32 {
            let mut ys = Vec::new();
            for face in faces {
                for i in 0..face.len() {
                    let (a, b) = (face[i], face[(i + 1) % face.len()]);
                    if (a.z - z) * (b.z - z) <= 0.0 && (a.z - b.z).abs() > 1e-6 {
                        let t = (z - a.z) / (b.z - a.z);
                        if (0.0..=1.0).contains(&t) {
                            ys.push(a.y + (b.y - a.y) * t);
                        }
                    }
                }
            }
            ys.iter().copied().fold(f32::MIN, f32::max)
                - ys.iter().copied().fold(f32::MAX, f32::min)
        };
        let z90 = 0.075 - 1.425 + 0.9 * 2.0 * 1.425;
        let full_width = 2.0 * 1.64;
        let ellipse_ratio = width_at(&loft_x(&cabin), z90) / full_width;
        let super_ratio = width_at(&loft_x_super(&cabin, LOFT_SEGMENTS, 5.0), z90) / full_width;
        assert!(
            ellipse_ratio < 0.65,
            "n=2 ellipse cross-section should stay round: {ellipse_ratio}"
        );
        assert!(
            super_ratio > 0.85,
            "n=5 superellipse cross-section should be boxy: {super_ratio}"
        );
    }

    #[test]
    fn naca4_loop_matches_thickness_and_is_closed() {
        let loop_ = naca4_loop(0.12, 0.0, 0.4, 12);
        assert_eq!(loop_.len(), 24);
        let max_abs_y = loop_.iter().map(|p| p.1.abs()).fold(0.0_f32, f32::max);
        assert!((max_abs_y - 0.06).abs() <= 0.005, "max |y| = {max_abs_y}");
        let max_x = loop_.iter().map(|p| p.0).fold(f32::MIN, f32::max);
        let min_x = loop_.iter().map(|p| p.0).fold(f32::MAX, f32::min);
        assert!((max_x - 1.0).abs() < 1e-3, "max x = {max_x}");
        assert!(min_x.abs() < 1e-3, "min x = {min_x}");
        for i in 0..loop_.len() {
            let a = loop_[i];
            let b = loop_[(i + 1) % loop_.len()];
            let d = ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt();
            assert!(d > 1e-4, "adjacent duplicate points at {i}: {a:?} / {b:?}");
        }
        // 闭合环从尾缘出发，首尾在尾缘相接（尾缘点只出现一次）。
        assert!(
            (loop_[0].0 - 1.0).abs() < 1e-3 && loop_[0].1.abs() < 1e-3,
            "loop should start at the trailing edge: {:?}",
            loop_[0]
        );
    }

    #[test]
    fn wing_from_airfoil_has_planar_triangles_and_taper() {
        let loop_ = naca4_loop(0.12, 0.0, 0.4, 12);
        let root = AirfoilStation {
            x_le: -1.0,
            y: 0.0,
            z: 0.0,
            chord: 2.0,
        };
        let tip = AirfoilStation {
            x_le: 0.5,
            y: 4.0,
            z: 0.0,
            chord: 1.0,
        };
        let faces = wing_from_airfoil(&loop_, root, tip);
        assert!(!faces.is_empty());
        assert!(
            faces.iter().any(|f| f.len() == 3),
            "skin should be split into triangles"
        );
        for face in &faces {
            assert_planar_convex(face);
        }
        let max_y = faces.iter().flatten().map(|p| p.y).fold(f32::MIN, f32::max);
        let min_y = faces.iter().flatten().map(|p| p.y).fold(f32::MAX, f32::min);
        assert!((max_y - 4.0).abs() < 1e-4, "tip y = {max_y}");
        assert!(min_y.abs() < 1e-4, "root y = {min_y}");
        let chord_span_at = |y: f32| -> f32 {
            let xs: Vec<f32> = faces
                .iter()
                .flatten()
                .filter(|p| (p.y - y).abs() < 1e-4)
                .map(|p| p.x)
                .collect();
            assert!(!xs.is_empty(), "no vertices at y = {y}");
            xs.iter().copied().fold(f32::MIN, f32::max)
                - xs.iter().copied().fold(f32::MAX, f32::min)
        };
        let root_span = chord_span_at(0.0);
        let tip_span = chord_span_at(4.0);
        assert!(
            (root_span - 2.0).abs() < 0.05,
            "root chord span = {root_span}"
        );
        let ratio = tip_span / root_span;
        assert!(
            (ratio - 0.5).abs() < 0.05,
            "tip/root chord ratio = {ratio} (tip {tip_span}, root {root_span})"
        );
    }

    #[test]
    fn compound_with_physics_ignores_render_faces_for_sdf() {
        let render = extrude_xz(
            &[(8.0, -1.0), (9.0, -1.0), (9.0, 1.0), (8.0, 1.0)],
            1.0,
            0.0,
        );
        let physics = extrude_xz(
            &[(-2.0, -1.0), (2.0, -1.0), (2.0, 1.0), (-2.0, 1.0)],
            1.0,
            0.0,
        );
        let (faces, parts) = compound_with_physics(vec![render.clone()], vec![physics]);
        assert_eq!(faces, render);
        assert_eq!(parts.len(), 1);
        let profile = BodyProfile {
            id: "compound_test",
            name: "compound test",
            color: RED,
            cd_base: 0.5,
            faces,
            face_materials: None,
            ball_radius: None,
            nose_angle: None,
            streamline: 0.0,
            planes: Vec::new(),
            parts,
        };
        let (far, _) = body_sdf(Vec3::new(6.0, 0.0, 0.0), &profile, 0.0, 0.0);
        assert!(
            (far - 4.0).abs() < 0.05,
            "physics block SDF at (6,0,0) should be 4, got {far}"
        );
        let (inside, _) = body_sdf(Vec3::ZERO, &profile, 0.0, 0.0);
        assert!(inside < 0.0, "origin should be inside: {inside}");
    }

    #[test]
    fn sphere_mesh_polar_caps_have_no_degenerate_faces() {
        let faces = sphere_mesh(3.0, 24, 10);
        assert!(!faces.is_empty());
        for face in &faces {
            assert!(face.len() >= 3, "sphere face too small");
            let normal = newell(face);
            assert!(
                normal.length() > 1e-4,
                "degenerate sphere face: Newell normal {}",
                normal.length()
            );
            for i in 0..face.len() {
                for j in (i + 1)..face.len() {
                    let d = (face[i] - face[j]).length();
                    assert!(d > 1e-4, "sphere face has duplicate vertices: {face:?}");
                }
            }
        }
    }
}
