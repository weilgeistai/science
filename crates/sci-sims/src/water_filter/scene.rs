//! Main 3D scene of the water filter simulation.
//!
//! A vertical transparent filter column (radius 3.2, z from −5.6 to 12.0) with
//! four packed layers from top to bottom — gravel, quartz sand, activated
//! carbon and an ultrafiltration membrane plate — sits above a clean beaker.
//! Dirty water is poured in at the top, the 21 contaminant particles fall and
//! stick in their layer, clean water droplets run down the front of the column
//! and drip from the outlet into the beaker.
//!
//! [`add_filter_scene`] is a pure function of the model state (time, selection).
//! The selected layer is passed a pulsing highlight (radii/line widths ×
//! `1 + 0.10 sin(7 t)`, colours mixed 30 % toward white) plus two halo rings
//! around the column and a highlighted name label; everything else follows the
//! deterministic batch timeline in `batch.rs`.

use crate::water_filter::batch::{
    ADSORBATE_COLORS, BEAKER_BOTTOM_Z, BEAKER_RADIUS, BEAKER_TOP_Z, CARBON_BAND,
    CLEAN_DROPLET_RADIUS, COLUMN_BOTTOM_Z, COLUMN_RADIUS, COLUMN_TOP_Z, Contaminant,
    ContaminantShape, DEBRIS_COLORS, DIRTY_POUR_SECS, GERM_COLORS, Layout, MEMBRANE_RADIUS,
    MEMBRANE_Z, NOZZLE_RADIUS, NOZZLE_Z, SAND_BAND, SILT_COLORS, beaker_fill, beaker_water_level,
    clean_droplet_position, clean_droplet_progress, contaminant_position, cycle_time,
    dirty_pool_alpha, layer_band, layer_center_z, layout,
};
use crate::water_filter::{Layer, WaterFilterSim};
use sci_core::{Label, Line, Polygon, Rgba, Scene3D, Sphere, Vec3};

// ---- 配色 ----
/// 标签文字（浅色，深色画布上可读）。
pub(crate) const COLOR_LABEL: Rgba = Rgba::rgb(241, 245, 249);
/// 滤柱开口环 / 出口（半透明浅蓝）。
pub(crate) const COLOR_SHELL_RING: Rgba = Rgba::with_alpha(125, 211, 252, 170);
/// 滤柱层间分界环（更淡）。
pub(crate) const COLOR_SHELL_BAND: Rgba = Rgba::with_alpha(125, 211, 252, 95);
/// 滤柱竖直轮廓线（很淡）。
pub(crate) const COLOR_SHELL_LINE: Rgba = Rgba::with_alpha(125, 211, 252, 70);
/// 烧杯玻璃（淡灰蓝）。
pub(crate) const COLOR_BEAKER_GLASS: Rgba = Rgba::with_alpha(226, 232, 240, 140);
/// 烧杯底部半透明玻璃。
pub(crate) const COLOR_BEAKER_BOTTOM: Rgba = Rgba::with_alpha(226, 232, 240, 36);
/// 烧杯里的净水侧面（半透明浅蓝）。
pub(crate) const COLOR_CLEAN_WATER: Rgba = Rgba::with_alpha(125, 211, 252, 95);
/// 烧杯里的净水表面（更亮一点）。
pub(crate) const COLOR_CLEAN_WATER_TOP: Rgba = Rgba::with_alpha(125, 211, 252, 165);
/// 净水液面环线。
pub(crate) const COLOR_CLEAN_WATER_RING: Rgba = Rgba::with_alpha(186, 230, 253, 210);
/// 干净水滴（浅蓝白）。
pub(crate) const COLOR_CLEAN_DROPLET: Rgba = Rgba::rgb(186, 230, 253);
/// 脏水水面（半透明棕）。
pub(crate) const COLOR_DIRTY_POOL: Rgba = Rgba::with_alpha(146, 109, 66, 100);
/// 脏水滴（半透明棕）。
pub(crate) const COLOR_DIRTY_DROPLET: Rgba = Rgba::with_alpha(146, 109, 66, 170);
/// 超滤膜上表面（半透明淡白蓝）。
pub(crate) const COLOR_MEMBRANE_TOP: Rgba = Rgba::with_alpha(224, 242, 254, 170);
/// 超滤膜下表面（半透明浅蓝）。
pub(crate) const COLOR_MEMBRANE_BOTTOM: Rgba = Rgba::with_alpha(147, 197, 253, 140);
/// 超滤膜边缘环。
pub(crate) const COLOR_MEMBRANE_RING: Rgba = Rgba::with_alpha(125, 211, 252, 210);
/// 超滤膜 / 蓬松棉纤维线。
pub(crate) const COLOR_MEMBRANE_FIBER: Rgba = Rgba::with_alpha(255, 255, 255, 180);

// ---- 标签（钉死文案） ----
pub(crate) const LABEL_TITLE: &str = "滤水器 (water filter)";
pub(crate) const LABEL_SUBTITLE: &str = "每层挡住什么 → 看读数";
pub(crate) const LABEL_DIRTY: &str = "脏水 (dirty water)";
pub(crate) const LABEL_CLEAN: &str = "净水 (clean water)";
/// 图例标题与各行说明（主场景右侧常驻，标明彩色小球代表的杂质）。
pub(crate) const LEGEND_TITLE: &str = "图例：彩色小球 = 什么杂质 (legend)";
pub(crate) const LEGEND_LABELS: [&str; 5] = [
    "绿=树叶 · 深棕=树枝 · 褐=大颗粒泥沙",
    "棕色小点 = 细小泥沙 / 悬浮颗粒",
    "品红/黄/青小点 = 色素、异味、余氯",
    "亮绿双球 = 细菌 / 微生物",
    "浅蓝白 = 干净水滴（净水）",
];
/// 图例行 z 坐标（标题 + 5 行）。
pub(crate) const LEGEND_ZS: [f32; 6] = [6.35, 5.25, 4.15, 3.05, 1.95, 0.85];
/// 图例色球 x 起点与间距、半径。
pub(crate) const LEGEND_SWATCH_X: f32 = 4.75;
pub(crate) const LEGEND_SWATCH_GAP: f32 = 0.68;
pub(crate) const LEGEND_SWATCH_RADIUS: f32 = 0.24;
/// 图例文字中心 x（在色球右侧）。
pub(crate) const LEGEND_LABEL_X: f32 = 8.85;
pub(crate) const LEGEND_TITLE_SIZE: f32 = 9.5;
pub(crate) const LEGEND_LABEL_SIZE: f32 = 8.2;
/// 图例色球：`(行 z, 第几个色球, 颜色)`，与真实污染物颜色一致。
pub(crate) const LEGEND_SWATCHES: [(usize, usize, Rgba); 9] = [
    (1, 0, DEBRIS_COLORS[0]),
    (1, 1, DEBRIS_COLORS[1]),
    (1, 2, DEBRIS_COLORS[2]),
    (2, 0, SILT_COLORS[0]),
    (3, 0, ADSORBATE_COLORS[0]),
    (3, 1, ADSORBATE_COLORS[1]),
    (3, 2, ADSORBATE_COLORS[2]),
    (4, 0, GERM_COLORS[1]),
    (5, 0, COLOR_CLEAN_DROPLET),
];

pub(crate) const TITLE_POS: Vec3 = Vec3::new(0.0, 0.0, 14.5);
const SUBTITLE_POS: Vec3 = Vec3::new(0.0, 0.0, 13.5);
const DIRTY_LABEL_POS: Vec3 = Vec3::new(3.9, 0.0, 12.8);
const CLEAN_LABEL_POS: Vec3 = Vec3::new(0.0, 0.0, -11.35);
/// 过滤层名称标签的 x 坐标（滤柱左侧）。
pub(crate) const LAYER_LABEL_X: f32 = -5.6;

pub(crate) const TITLE_SIZE: f32 = 11.0;
pub(crate) const SUBTITLE_SIZE: f32 = 8.0;
pub(crate) const LAYER_LABEL_SIZE: f32 = 8.5;
pub(crate) const SELECTED_LABEL_SIZE: f32 = 9.5;
pub(crate) const SMALL_LABEL_SIZE: f32 = 8.5;

// ---- 脉冲与放大 ----
/// 选中层的脉冲频率（rad/s）。
pub(crate) const PULSE_RATE: f64 = 7.0;
/// 选中层的脉冲幅度。
pub(crate) const PULSE_AMPLITUDE: f32 = 0.10;
/// 选中层高亮时向白色提亮的比例。
pub(crate) const HIGHLIGHT_LIGHTEN: f32 = 0.30;
/// 特写小窗的放大倍数。
pub(crate) const INSET_SCALE: f32 = 2.0;

/// 环线分段数。
pub(crate) const RING_SEGMENTS: usize = 24;
/// 滤柱竖直轮廓线条数。
const SHELL_VERTICALS: usize = 8;
/// 烧杯竖直轮廓线条数。
const BEAKER_VERTICALS: usize = 8;
/// 顶部脏水滴数量。
const DIRTY_DROPLETS: usize = 5;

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

/// 主场景 / 特写共用的坐标与尺寸变换。
///
/// `map(p) = origin + (p - center) * position_scale`：主场景传
/// `origin = center = 0, position_scale = 1`，即原样输出；特写传
/// `origin = 0, center = (0, 0, layer_center_z)` 并把坐标放大 `INSET_SCALE`。
#[derive(Debug, Clone, Copy)]
pub(crate) struct LayerView {
    /// 层的中心映射到的世界坐标。
    pub origin: Vec3,
    /// 缩放前减去的参考点（主场景为原点，特写为层中心）。
    pub center: Vec3,
    /// 位置缩放。
    pub position_scale: f32,
    /// 半径 / 线宽缩放（已包含脉冲）。
    pub size_scale: f32,
    /// 颜色提亮比例（0..=1）。
    pub lighten: f32,
}

impl LayerView {
    /// 主场景里未选中层的原样视图。
    pub(crate) const IDENTITY: Self = Self {
        origin: Vec3::ZERO,
        center: Vec3::ZERO,
        position_scale: 1.0,
        size_scale: 1.0,
        lighten: 0.0,
    };

    fn map(&self, point: Vec3) -> Vec3 {
        self.origin + (point - self.center) * self.position_scale
    }

    fn size(&self, value: f32) -> f32 {
        value * self.size_scale
    }

    fn shade(&self, color: Rgba) -> Rgba {
        lighten(color, self.lighten)
    }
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

fn push_label(scene: &mut Scene3D, at: Vec3, text: &'static str, color: Rgba, size: f32) {
    scene.labels.push(Label {
        at,
        text,
        color,
        size,
    });
}

/// 水平圆环（`center.z` 为环所在高度）。
fn push_ring(
    scene: &mut Scene3D,
    center: Vec3,
    radius: f32,
    segments: usize,
    color: Rgba,
    width: f32,
) {
    let mut prev: Option<Vec3> = None;
    for i in 0..=segments {
        let angle = std::f32::consts::TAU * i as f32 / segments as f32;
        let point = center + Vec3::new(radius * angle.cos(), radius * angle.sin(), 0.0);
        if let Some(from) = prev {
            push_line(scene, from, point, color, width);
        }
        prev = Some(point);
    }
}

/// 水平圆盘多边形（xz 平面内不共面，这里平铺在 xy 平面上）。
fn push_disc_polygon(scene: &mut Scene3D, center: Vec3, radius: f32, segments: usize, color: Rgba) {
    let mut corners = Vec::with_capacity(segments);
    for i in 0..segments {
        let angle = std::f32::consts::TAU * i as f32 / segments as f32;
        corners.push(center + Vec3::new(radius * angle.cos(), radius * angle.sin(), 0.0));
    }
    scene.polygons.push(Polygon { corners, color });
}

/// 超滤膜圆片：上下两片半透明圆盘 + 边缘环 + 白色纤维细线。
fn push_membrane_plate(scene: &mut Scene3D, view: LayerView) {
    let center = view.map(Vec3::new(0.0, 0.0, MEMBRANE_Z));
    let radius = view.size(MEMBRANE_RADIUS);
    let half_thickness = view.size(0.12);
    let top = center.z + half_thickness;
    let bottom = center.z - half_thickness;
    push_disc_polygon(
        scene,
        Vec3::new(center.x, center.y, top),
        radius,
        20,
        view.shade(COLOR_MEMBRANE_TOP),
    );
    push_disc_polygon(
        scene,
        Vec3::new(center.x, center.y, bottom),
        radius,
        20,
        view.shade(COLOR_MEMBRANE_BOTTOM),
    );
    push_ring(
        scene,
        Vec3::new(center.x, center.y, top),
        radius,
        RING_SEGMENTS,
        view.shade(COLOR_MEMBRANE_RING),
        view.size(0.08),
    );
    const FIBERS: usize = 8;
    for k in 0..FIBERS {
        let t = k as f32 / (FIBERS - 1) as f32;
        let y = radius * (-0.85 + 1.7 * t);
        let half = (radius * radius - y * y).max(0.0).sqrt() * 0.92;
        let z = top + view.size(0.05);
        push_line(
            scene,
            Vec3::new(center.x - half, center.y + y, z),
            Vec3::new(center.x + half, center.y + y, z),
            view.shade(COLOR_MEMBRANE_FIBER),
            view.size(0.06),
        );
    }
}

/// 画一层的填充介质（主场景与特写小窗共用，不含污染物与标签）。
pub(crate) fn push_layer_media(
    scene: &mut Scene3D,
    layer: Layer,
    layout: &Layout,
    view: LayerView,
) {
    for particle in layout.media(layer) {
        scene.spheres.push(Sphere {
            center: view.map(particle.center),
            radius: view.size(particle.radius),
            color: view.shade(particle.color),
        });
    }
    if layer == Layer::Membrane {
        push_membrane_plate(scene, view);
    }
}

/// 画一个污染物粒子（`pos` 为主场景坐标：下落中或已截留在 `capture`）。
///
/// 细菌画成两个重叠小球组成的胶囊；树叶 / 树枝带一小段茎 / 枝条线。
pub(crate) fn push_contaminant(scene: &mut Scene3D, c: &Contaminant, pos: Vec3, view: LayerView) {
    let color = view.shade(c.color);
    let radius = view.size(c.radius);
    let tangent = Vec3::new(c.phase.cos(), c.phase.sin(), 0.0) * (c.radius * 0.9);
    if c.shape == ContaminantShape::Germ {
        for sign in [-1.0_f32, 1.0] {
            push_sphere(scene, view.map(pos + tangent * sign), radius, color);
        }
        return;
    }
    let center = view.map(pos);
    push_sphere(scene, center, radius, color);
    let dir = Vec3::new(c.phase.cos(), c.phase.sin(), 0.4);
    match c.shape {
        ContaminantShape::Leaf => {
            let tip = view.map(pos + dir * (c.radius * 1.8));
            push_line(scene, center, tip, color, view.size(0.07));
        }
        ContaminantShape::Twig => {
            let from = view.map(pos - dir * (c.radius * 1.5));
            let to = view.map(pos + dir * (c.radius * 1.5));
            push_line(scene, from, to, color, view.size(0.07));
        }
        ContaminantShape::Chunk
        | ContaminantShape::Silt
        | ContaminantShape::Dot
        | ContaminantShape::Germ => {}
    }
}

/// 透明滤柱：一圈圈浅蓝环线 + 竖直轮廓线 + 底部收口喷嘴。
fn push_column_shell(scene: &mut Scene3D) {
    for i in 0..SHELL_VERTICALS {
        let angle = std::f32::consts::TAU * i as f32 / SHELL_VERTICALS as f32;
        let (x, y) = (COLUMN_RADIUS * angle.cos(), COLUMN_RADIUS * angle.sin());
        push_line(
            scene,
            Vec3::new(x, y, COLUMN_BOTTOM_Z),
            Vec3::new(x, y, COLUMN_TOP_Z),
            COLOR_SHELL_LINE,
            0.05,
        );
    }
    for z in [COLUMN_TOP_Z, COLUMN_BOTTOM_Z] {
        push_ring(
            scene,
            Vec3::new(0.0, 0.0, z),
            COLUMN_RADIUS,
            RING_SEGMENTS,
            COLOR_SHELL_RING,
            0.09,
        );
    }
    for z in [SAND_BAND.1, CARBON_BAND.1, CARBON_BAND.0] {
        push_ring(
            scene,
            Vec3::new(0.0, 0.0, z),
            COLUMN_RADIUS,
            RING_SEGMENTS,
            COLOR_SHELL_BAND,
            0.06,
        );
    }
    // 底部收口：柱底边缘收到喷嘴口。
    for i in 0..SHELL_VERTICALS {
        let angle = std::f32::consts::TAU * i as f32 / SHELL_VERTICALS as f32;
        let (cx, cy) = (angle.cos(), angle.sin());
        push_line(
            scene,
            Vec3::new(COLUMN_RADIUS * cx, COLUMN_RADIUS * cy, COLUMN_BOTTOM_Z),
            Vec3::new(NOZZLE_RADIUS * cx, NOZZLE_RADIUS * cy, NOZZLE_Z),
            COLOR_SHELL_RING,
            0.06,
        );
    }
    push_ring(
        scene,
        Vec3::new(0.0, 0.0, NOZZLE_Z),
        NOZZLE_RADIUS,
        16,
        COLOR_SHELL_RING,
        0.09,
    );
}

/// 透明烧杯 + 随过滤进度上升的清澈净水。
fn push_beaker(scene: &mut Scene3D, t: f64) {
    push_ring(
        scene,
        Vec3::new(0.0, 0.0, BEAKER_TOP_Z),
        BEAKER_RADIUS,
        RING_SEGMENTS,
        COLOR_BEAKER_GLASS,
        0.08,
    );
    push_ring(
        scene,
        Vec3::new(0.0, 0.0, BEAKER_BOTTOM_Z),
        BEAKER_RADIUS,
        RING_SEGMENTS,
        COLOR_BEAKER_GLASS,
        0.08,
    );
    for i in 0..BEAKER_VERTICALS {
        let angle = std::f32::consts::TAU * i as f32 / BEAKER_VERTICALS as f32;
        let (x, y) = (BEAKER_RADIUS * angle.cos(), BEAKER_RADIUS * angle.sin());
        push_line(
            scene,
            Vec3::new(x, y, BEAKER_BOTTOM_Z),
            Vec3::new(x, y, BEAKER_TOP_Z),
            COLOR_BEAKER_GLASS,
            0.05,
        );
    }
    push_disc_polygon(
        scene,
        Vec3::new(0.0, 0.0, BEAKER_BOTTOM_Z),
        BEAKER_RADIUS,
        20,
        COLOR_BEAKER_BOTTOM,
    );
    if beaker_fill(t) <= 0.0 {
        return;
    }
    let level = beaker_water_level(t);
    let bottom = BEAKER_BOTTOM_Z + 0.22;
    let water_radius = BEAKER_RADIUS - 0.18;
    push_disc_polygon(
        scene,
        Vec3::new(0.0, 0.0, level),
        water_radius,
        20,
        COLOR_CLEAN_WATER_TOP,
    );
    push_ring(
        scene,
        Vec3::new(0.0, 0.0, level),
        water_radius,
        RING_SEGMENTS,
        COLOR_CLEAN_WATER_RING,
        0.06,
    );
    const SIDES: usize = 12;
    for k in 0..SIDES {
        let a0 = std::f32::consts::TAU * k as f32 / SIDES as f32;
        let a1 = std::f32::consts::TAU * (k + 1) as f32 / SIDES as f32;
        let p0 = Vec3::new(water_radius * a0.cos(), water_radius * a0.sin(), bottom);
        let p1 = Vec3::new(water_radius * a1.cos(), water_radius * a1.sin(), bottom);
        let p2 = Vec3::new(water_radius * a1.cos(), water_radius * a1.sin(), level);
        let p3 = Vec3::new(water_radius * a0.cos(), water_radius * a0.sin(), level);
        scene.polygons.push(Polygon {
            corners: vec![p0, p1, p2, p3],
            color: COLOR_CLEAN_WATER,
        });
    }
}

/// 顶部倒下来的脏水：水洼圆盘（5 s 后淡出）+ 5 颗下落脏水滴。
fn push_dirty_inlet(scene: &mut Scene3D, t: f64) {
    let alpha = dirty_pool_alpha(t);
    if alpha > 0 {
        let pool_z = 11.9;
        let pool = Rgba::with_alpha(
            COLOR_DIRTY_POOL.r,
            COLOR_DIRTY_POOL.g,
            COLOR_DIRTY_POOL.b,
            alpha,
        );
        push_disc_polygon(scene, Vec3::new(0.0, 0.0, pool_z), 2.85, 20, pool);
        push_ring(
            scene,
            Vec3::new(0.0, 0.0, pool_z),
            2.85,
            RING_SEGMENTS,
            Rgba::with_alpha(190, 150, 100, alpha),
            0.06,
        );
    }
    if t >= DIRTY_POUR_SECS + 0.2 {
        return;
    }
    for i in 0..DIRTY_DROPLETS {
        let phase = (t * 1.5 + i as f64 * 0.2).rem_euclid(1.0) as f32;
        let z = 13.35 - 1.55 * phase;
        let wave = std::f32::consts::TAU * phase + i as f32;
        let x = -0.8 + 0.4 * i as f32 + 0.12 * wave.sin();
        let y = -0.45 + 0.22 * i as f32 - 0.18 * wave.cos();
        let a = (180.0 * (1.0 - 0.5 * phase)).round().clamp(0.0, 255.0) as u8;
        push_sphere(
            scene,
            Vec3::new(x, y, z),
            0.2,
            Rgba::with_alpha(
                COLOR_DIRTY_DROPLET.r,
                COLOR_DIRTY_DROPLET.g,
                COLOR_DIRTY_DROPLET.b,
                a,
            ),
        );
    }
}

/// 穿过整个滤柱并滴进烧杯的干净水滴（约 8～22 s）。
fn push_clean_droplets(scene: &mut Scene3D, layout: &Layout, t: f64) {
    for droplet in &layout.clean_droplets {
        if let Some(p) = clean_droplet_progress(droplet, t) {
            push_sphere(
                scene,
                clean_droplet_position(droplet, p),
                CLEAN_DROPLET_RADIUS,
                COLOR_CLEAN_DROPLET,
            );
        }
    }
}

/// 选中层的两条高亮环线（贴在滤柱外侧，随脉冲变粗）。
fn push_layer_halo(scene: &mut Scene3D, layer: Layer, pulse: f32) {
    let (lo, hi) = layer_band(layer);
    let color = lighten(layer.color(), 0.15);
    let radius = COLUMN_RADIUS + 0.22;
    let width = 0.10 * pulse;
    for z in [lo, hi] {
        push_ring(
            scene,
            Vec3::new(0.0, 0.0, z),
            radius,
            RING_SEGMENTS,
            color,
            width,
        );
    }
}

fn push_labels(sim: &WaterFilterSim, scene: &mut Scene3D) {
    push_label(scene, TITLE_POS, LABEL_TITLE, COLOR_LABEL, TITLE_SIZE);
    push_label(
        scene,
        SUBTITLE_POS,
        LABEL_SUBTITLE,
        COLOR_LABEL,
        SUBTITLE_SIZE,
    );
    push_label(
        scene,
        DIRTY_LABEL_POS,
        LABEL_DIRTY,
        COLOR_LABEL,
        SMALL_LABEL_SIZE,
    );
    push_label(
        scene,
        CLEAN_LABEL_POS,
        LABEL_CLEAN,
        COLOR_LABEL,
        SMALL_LABEL_SIZE,
    );
    for layer in Layer::ALL {
        let (color, size) = if sim.selected == Some(layer) {
            (lighten(layer.color(), 0.25), SELECTED_LABEL_SIZE)
        } else {
            (COLOR_LABEL, LAYER_LABEL_SIZE)
        };
        push_label(
            scene,
            Vec3::new(LAYER_LABEL_X, 0.0, layer_center_z(layer)),
            layer.scene_label(),
            color,
            size,
        );
    }
    // Right-hand colour legend: swatches sit left of each label row.
    push_label(
        scene,
        Vec3::new(LEGEND_LABEL_X, 0.0, LEGEND_ZS[0]),
        LEGEND_TITLE,
        COLOR_LABEL,
        LEGEND_TITLE_SIZE,
    );
    for (index, text) in LEGEND_LABELS.into_iter().enumerate() {
        push_label(
            scene,
            Vec3::new(LEGEND_LABEL_X, 0.0, LEGEND_ZS[index + 1]),
            text,
            COLOR_LABEL,
            LEGEND_LABEL_SIZE,
        );
    }
}

/// 主场景右侧的常驻图例色球（标明每种颜色小球是什么杂质）。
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

/// 填充滤水器的主 3D 场景（纯读 `sim`，不修改模型状态）。
pub(crate) fn add_filter_scene(sim: &WaterFilterSim, scene: &mut Scene3D) {
    let layout = layout();
    let t = cycle_time(sim.time);
    let pulse = highlight_pulse(sim.time);
    push_column_shell(scene);
    push_beaker(scene, t);
    for layer in Layer::ALL {
        let active = sim.selected == Some(layer);
        let view = if active {
            LayerView {
                size_scale: pulse,
                lighten: HIGHLIGHT_LIGHTEN,
                ..LayerView::IDENTITY
            }
        } else {
            LayerView::IDENTITY
        };
        push_layer_media(scene, layer, layout, view);
        if active {
            push_layer_halo(scene, layer, pulse);
        }
        for contaminant in layout.contaminants_of(layer) {
            if let Some(pos) = contaminant_position(contaminant, t) {
                push_contaminant(scene, contaminant, pos, view);
            }
        }
    }
    push_dirty_inlet(scene, t);
    push_clean_droplets(scene, layout, t);
    push_legend_swatches(scene);
    push_labels(sim, scene);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::water_filter::batch::{
        ADSORBATE_COLORS, BEAKER_WATER_MAX_Z, CARBON_COLORS, CARBON_MEDIA_COUNT, CLEAN_TRAVEL_SECS,
        DEBRIS_COLORS, DIRTY_POUR_SECS, GERM_COLORS, GRAVEL_BAND, GRAVEL_COLORS,
        GRAVEL_MEDIA_COUNT, INLET_Z, MEMBRANE_BAND, MEMBRANE_BEAD_COLORS, MEMBRANE_BEAD_COUNT,
        SAND_COLORS, SAND_MEDIA_COUNT, SILT_COLORS, capture_z, clean_droplet_progress, layer_band,
        layer_center_z, layout,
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

    fn make_sim() -> WaterFilterSim {
        let mut sim = WaterFilterSim::new();
        sim.reset(1);
        sim
    }

    fn scene_of(sim: &WaterFilterSim) -> Scene3D {
        let mut scene = Scene3D::default();
        add_filter_scene(sim, &mut scene);
        scene
    }

    /// Legend swatches reuse real impurity colours; tests of the live scene
    /// ignore these fixed right-hand legend spheres.
    fn is_legend_swatch(s: &Sphere) -> bool {
        s.center.y == 0.0
            && (s.radius - LEGEND_SWATCH_RADIUS).abs() < 1e-6
            && s.center.x >= LEGEND_SWATCH_X - 1e-4
            && s.center.x <= LEGEND_SWATCH_X + 2.0 * LEGEND_SWATCH_GAP + 1e-4
            && LEGEND_ZS.iter().any(|z| (s.center.z - *z).abs() < 1e-4)
    }

    fn scene_at(time: f64, selected: Option<Layer>) -> Scene3D {
        let mut sim = make_sim();
        sim.time = time;
        sim.selected = selected;
        scene_of(&sim)
    }

    fn palette_spheres<'a>(scene: &'a Scene3D, palette: &[Rgba]) -> Vec<&'a Sphere> {
        scene
            .spheres
            .iter()
            .filter(|s| palette.contains(&s.color))
            .collect()
    }

    fn z_min(spheres: &[&Sphere]) -> f32 {
        spheres
            .iter()
            .map(|s| s.center.z)
            .fold(f32::INFINITY, f32::min)
    }

    fn z_max(spheres: &[&Sphere]) -> f32 {
        spheres
            .iter()
            .map(|s| s.center.z)
            .fold(f32::NEG_INFINITY, f32::max)
    }

    fn axis_extent(spheres: &[&Sphere], axis: usize) -> (f32, f32) {
        let mut lo = f32::INFINITY;
        let mut hi = f32::NEG_INFINITY;
        for s in spheres {
            let v = match axis {
                0 => s.center.x,
                _ => s.center.y,
            };
            lo = lo.min(v);
            hi = hi.max(v);
        }
        (lo, hi)
    }

    fn sphere_at(scene: &Scene3D, center: Vec3) -> Option<&Sphere> {
        scene
            .spheres
            .iter()
            .find(|s| (s.center - center).length() < 1e-4)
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
            assert!(
                sphere.color.a > 0 || sphere.radius <= 0.02,
                "{context}: 意外透明的球 {:?}",
                sphere.color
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
        assert!(
            scene.spheres.len() < 450,
            "{context}: 球数过多 {}",
            scene.spheres.len()
        );
    }

    fn is_dirty_color(color: Rgba) -> bool {
        color.r == 146 && color.g == 109 && color.b == 66
    }

    #[test]
    fn media_forms_four_layers_in_z_order_with_3d_distribution() {
        let scene = scene_at(0.0, None);
        // 每个调色板只属于一层。
        for (i, palette) in MEDIA_PALETTES.iter().enumerate() {
            for (j, other) in MEDIA_PALETTES.iter().enumerate().skip(i + 1) {
                for color in palette.iter() {
                    assert!(
                        !other.contains(color),
                        "介质调色板 {i} 与 {j} 共用颜色 {color:?}"
                    );
                }
            }
        }
        let gravel = palette_spheres(&scene, &GRAVEL_COLORS);
        let sand = palette_spheres(&scene, &SAND_COLORS);
        let carbon = palette_spheres(&scene, &CARBON_COLORS);
        let beads = palette_spheres(&scene, &MEMBRANE_BEAD_COLORS);
        assert_eq!(gravel.len(), GRAVEL_MEDIA_COUNT);
        assert_eq!(sand.len(), SAND_MEDIA_COUNT);
        assert_eq!(carbon.len(), CARBON_MEDIA_COUNT);
        assert_eq!(beads.len(), MEMBRANE_BEAD_COUNT);
        assert_eq!(layout().media(Layer::Gravel).len(), GRAVEL_MEDIA_COUNT);
        assert_eq!(layout().media(Layer::Sand).len(), SAND_MEDIA_COUNT);
        assert_eq!(layout().media(Layer::Carbon).len(), CARBON_MEDIA_COUNT);
        assert_eq!(layout().media(Layer::Membrane).len(), MEMBRANE_BEAD_COUNT);

        // 中心都落在各自的 z 区间里，且四层从高到低互不重叠。
        for (spheres, layer) in [
            (&gravel, Layer::Gravel),
            (&sand, Layer::Sand),
            (&carbon, Layer::Carbon),
            (&beads, Layer::Membrane),
        ] {
            let (lo, hi) = layer_band(layer);
            assert!(z_min(spheres) >= lo && z_max(spheres) <= hi);
            for s in spheres {
                assert!(s.center.is_finite());
                assert!(s.radius > 0.0);
            }
        }
        assert!(z_min(&gravel) > z_max(&sand), "砾石应在石英砂上方");
        assert!(z_min(&sand) > z_max(&carbon), "石英砂应在活性炭上方");
        assert!(z_min(&carbon) > z_max(&beads), "活性炭应在超滤膜上方");
        // 层间留出清晰间隔。
        assert!(z_min(&gravel) - z_max(&sand) > 0.5);
        assert!(z_min(&sand) - z_max(&carbon) > 0.5);
        assert!(z_min(&carbon) - z_max(&beads) > 0.5);
        // 介质半径：砾石大、砂粒小、炭粒中等、纤维珠更小。
        let radius_range = |spheres: &[&Sphere]| {
            let lo = spheres
                .iter()
                .map(|s| s.radius)
                .fold(f32::INFINITY, f32::min);
            let hi = spheres.iter().map(|s| s.radius).fold(0.0_f32, f32::max);
            (lo, hi)
        };
        let (g_lo, g_hi) = radius_range(&gravel);
        let (s_lo, s_hi) = radius_range(&sand);
        let (c_lo, c_hi) = radius_range(&carbon);
        assert!(g_lo >= 0.5 && g_hi <= 0.7, "砾石半径 {g_lo}..{g_hi}");
        assert!(s_lo >= 0.2 && s_hi <= 0.3, "石英砂半径 {s_lo}..{s_hi}");
        assert!(c_lo >= 0.2 && c_hi <= 0.4, "活性炭半径 {c_lo}..{c_hi}");
        assert!(g_lo > c_hi && s_hi < g_lo);

        // 3D 分布：每层的介质在 x、y 两个方向都铺开（不是一条线）。
        for (spheres, label) in [
            (&gravel, "gravel"),
            (&sand, "sand"),
            (&carbon, "carbon"),
            (&beads, "beads"),
        ] {
            let (x_lo, x_hi) = axis_extent(spheres, 0);
            let (y_lo, y_hi) = axis_extent(spheres, 1);
            assert!(x_lo < -1.0 && x_hi > 1.0, "{label} x 分布 {x_lo}..{x_hi}");
            assert!(y_lo < -1.0 && y_hi > 1.0, "{label} y 分布 {y_lo}..{y_hi}");
        }

        // 球数控制在合理范围。
        let busy = scene_at(12.0, None);
        assert!(busy.spheres.len() < 450, "球数 {}", busy.spheres.len());
    }

    #[test]
    fn legend_lists_every_impurity_colour_with_matching_swatches() {
        let scene = scene_at(0.0, None);
        let texts: Vec<&str> = scene.labels.iter().map(|l| l.text).collect();
        assert!(texts.contains(&LEGEND_TITLE));
        for line in LEGEND_LABELS {
            let l = scene
                .labels
                .iter()
                .find(|l| l.text == line)
                .unwrap_or_else(|| panic!("缺少图例 {line}"));
            assert_eq!(l.color, COLOR_LABEL);
            assert_eq!(l.size, LEGEND_LABEL_SIZE);
            assert!(l.at.x > COLUMN_RADIUS, "图例应在滤柱右侧: {:?}", l.at);
        }
        // Every legend swatch matches the real impurity colour and sits at its row.
        for &(row, column, color) in &LEGEND_SWATCHES {
            let x = LEGEND_SWATCH_X + LEGEND_SWATCH_GAP * column as f32;
            assert!(
                scene.spheres.iter().any(|s| s.color == color
                    && s.center == Vec3::new(x, 0.0, LEGEND_ZS[row])
                    && (s.radius - LEGEND_SWATCH_RADIUS).abs() < 1e-6),
                "缺少图例色球 row={row} col={column} color={color:?}"
            );
        }
        // Swatches cover the real contaminant palettes: leaf/twig/chunk,
        // silt brown, magenta/yellow/cyan adsorbate, germ and clean droplet.
        for color in [
            DEBRIS_COLORS[0],
            DEBRIS_COLORS[1],
            DEBRIS_COLORS[2],
            SILT_COLORS[0],
            ADSORBATE_COLORS[0],
            ADSORBATE_COLORS[1],
            ADSORBATE_COLORS[2],
            GERM_COLORS[1],
            COLOR_CLEAN_DROPLET,
        ] {
            assert!(
                LEGEND_SWATCHES.iter().any(|(_, _, c)| *c == color),
                "图例缺少颜色 {color:?}"
            );
        }
        // Legend rows stack top-to-bottom and stay right of the filter column.
        for pair in LEGEND_ZS.windows(2) {
            assert!(pair[0] > pair[1]);
        }
        const {
            assert!(LEGEND_SWATCH_X - LEGEND_SWATCH_RADIUS > COLUMN_RADIUS);
        }
    }

    #[test]
    fn scene_has_column_beaker_membrane_and_pinned_labels() {
        let scene = scene_at(0.0, None);
        // 标签：标题 + 副标题 + 脏水 + 净水 + 四个层名。
        let mut texts: Vec<&str> = scene.labels.iter().map(|l| l.text).collect();
        texts.sort_unstable();
        let mut expected = vec![
            LABEL_TITLE,
            LABEL_SUBTITLE,
            LABEL_DIRTY,
            LABEL_CLEAN,
            LEGEND_TITLE,
            "砾石 · 粗滤 (gravel)",
            "石英砂 · 细滤 (sand)",
            "活性炭 · 吸附 (carbon)",
            "超滤膜 · 精滤 (membrane)",
        ];
        expected.extend(LEGEND_LABELS);
        expected.sort_unstable();
        assert_eq!(texts, expected);
        let label = |text: &str| {
            scene
                .labels
                .iter()
                .find(|l| l.text == text)
                .unwrap_or_else(|| panic!("缺少标签 {text}"))
        };
        assert_eq!(LABEL_TITLE, "滤水器 (water filter)");
        assert_eq!(LABEL_DIRTY, "脏水 (dirty water)");
        assert_eq!(LABEL_CLEAN, "净水 (clean water)");
        assert_eq!(LABEL_SUBTITLE, "每层挡住什么 → 看读数");
        let title = label(LABEL_TITLE);
        assert_eq!(title.at, TITLE_POS);
        assert_eq!(title.size, TITLE_SIZE);
        assert_eq!(title.color, COLOR_LABEL);
        assert!(title.at.z > 14.0);
        let subtitle = label(LABEL_SUBTITLE);
        assert!(subtitle.at.z < title.at.z);
        assert!(subtitle.at.z > COLUMN_TOP_Z);
        assert!(label(LABEL_DIRTY).at.z > COLUMN_TOP_Z - 0.5);
        assert!(label(LABEL_CLEAN).at.z < BEAKER_BOTTOM_Z);
        for layer in Layer::ALL {
            let l = label(layer.scene_label());
            assert_eq!(l.at, Vec3::new(LAYER_LABEL_X, 0.0, layer_center_z(layer)));
            assert_eq!(l.size, LAYER_LABEL_SIZE);
            assert_eq!(l.color, COLOR_LABEL);
            assert!(l.at.x < -COLUMN_RADIUS);
        }

        // 滤柱壳：顶 / 底开口环 + 层间分界环 + 8 条竖线 + 收口喷嘴。
        let shell_ring: Vec<&Line> = scene
            .lines
            .iter()
            .filter(|l| l.color == COLOR_SHELL_RING)
            .collect();
        assert_eq!(
            shell_ring.len(),
            RING_SEGMENTS * 2 + SHELL_VERTICALS + 16,
            "顶环 + 底环 + 8 条收口线 + 16 段喷嘴环"
        );
        let shell_band: Vec<&Line> = scene
            .lines
            .iter()
            .filter(|l| l.color == COLOR_SHELL_BAND)
            .collect();
        assert_eq!(shell_band.len(), RING_SEGMENTS * 3);
        let shell_lines: Vec<&Line> = scene
            .lines
            .iter()
            .filter(|l| l.color == COLOR_SHELL_LINE)
            .collect();
        assert_eq!(shell_lines.len(), SHELL_VERTICALS);
        for line in &shell_lines {
            assert!((line.from.z - COLUMN_BOTTOM_Z).abs() < 1e-5);
            assert!((line.to.z - COLUMN_TOP_Z).abs() < 1e-5);
            assert!((line.from.x.hypot(line.from.y) - COLUMN_RADIUS).abs() < 1e-4);
        }
        // 顶环在 z = COLUMN_TOP_Z，半径 COLUMN_RADIUS。
        assert!(shell_ring.iter().any(|l| {
            (l.from.z - COLUMN_TOP_Z).abs() < 1e-5
                && (l.to.z - COLUMN_TOP_Z).abs() < 1e-5
                && (l.from.x.hypot(l.from.y) - COLUMN_RADIUS).abs() < 1e-4
        }));
        // 喷嘴口：z = NOZZLE_Z，半径 NOZZLE_RADIUS。
        assert!(shell_ring.iter().any(|l| {
            (l.from.z - NOZZLE_Z).abs() < 1e-5
                && (l.from.x.hypot(l.from.y) - NOZZLE_RADIUS).abs() < 1e-4
        }));

        // 烧杯玻璃：上下两圈 + 8 条竖线 + 底圆盘。
        let glass: Vec<&Line> = scene
            .lines
            .iter()
            .filter(|l| l.color == COLOR_BEAKER_GLASS)
            .collect();
        assert_eq!(glass.len(), RING_SEGMENTS * 2 + BEAKER_VERTICALS);
        assert!(glass.iter().any(|l| (l.from.z - BEAKER_TOP_Z).abs() < 1e-5));
        assert!(
            glass
                .iter()
                .any(|l| (l.from.z - BEAKER_BOTTOM_Z).abs() < 1e-5)
        );

        // 超滤膜：上下两片半透明圆盘 + 边缘环 + 8 条纤维线。
        let tops: Vec<&Polygon> = scene
            .polygons
            .iter()
            .filter(|p| p.color == COLOR_MEMBRANE_TOP)
            .collect();
        let bottoms: Vec<&Polygon> = scene
            .polygons
            .iter()
            .filter(|p| p.color == COLOR_MEMBRANE_BOTTOM)
            .collect();
        assert_eq!(tops.len(), 1);
        assert_eq!(bottoms.len(), 1);
        assert_eq!(tops[0].corners.len(), 20);
        for corner in &tops[0].corners {
            assert!((corner.z - (MEMBRANE_Z + 0.12)).abs() < 1e-4);
            assert!((corner.x.hypot(corner.y) - MEMBRANE_RADIUS).abs() < 1e-4);
        }
        for corner in &bottoms[0].corners {
            assert!((corner.z - (MEMBRANE_Z - 0.12)).abs() < 1e-4);
        }
        let fibers: Vec<&Line> = scene
            .lines
            .iter()
            .filter(|l| l.color == COLOR_MEMBRANE_FIBER)
            .collect();
        assert_eq!(fibers.len(), 8);
        let membrane_ring: Vec<&Line> = scene
            .lines
            .iter()
            .filter(|l| l.color == COLOR_MEMBRANE_RING)
            .collect();
        assert_eq!(membrane_ring.len(), RING_SEGMENTS);
        assert!(scene.lines.iter().any(|l| l.color == COLOR_BEAKER_GLASS));

        // t=0：顶部有脏水水洼，烧杯还是空的（没有净水几何）。
        let dirty_pool: Vec<&Polygon> = scene
            .polygons
            .iter()
            .filter(|p| p.color.r == 146 && p.color.g == 109 && p.color.b == 66 && p.color.a == 100)
            .collect();
        assert_eq!(dirty_pool.len(), 1);
        assert_eq!(dirty_pool[0].corners.len(), 20);
        assert!(
            dirty_pool[0]
                .corners
                .iter()
                .all(|c| (c.z - 11.9).abs() < 1e-4)
        );
        assert_eq!(
            scene.polygons.len(),
            4,
            "t=0 只有超滤膜两片 + 烧杯底 + 脏水水洼"
        );
        assert!(
            !scene
                .polygons
                .iter()
                .any(|p| p.color == COLOR_CLEAN_WATER_TOP)
        );
        assert!(
            !scene
                .spheres
                .iter()
                .any(|s| s.color == COLOR_CLEAN_DROPLET && !is_legend_swatch(s))
        );
        // 烧杯底部圆盘。
        assert!(
            scene
                .polygons
                .iter()
                .any(|p| p.color == COLOR_BEAKER_BOTTOM)
        );
    }

    #[test]
    fn dirty_inlet_and_clean_outlet_follow_the_batch_phases() {
        let data = layout();
        // t=0：5 颗脏水滴都在柱顶上方；水洼存在；没有净水滴，也没有污染物。
        let start = scene_at(0.0, None);
        let dirty: Vec<&Sphere> = start
            .spheres
            .iter()
            .filter(|s| is_dirty_color(s.color) && s.center.z > 11.5)
            .collect();
        assert_eq!(dirty.len(), DIRTY_DROPLETS);
        for s in &dirty {
            assert!(
                s.center.z > COLUMN_TOP_Z,
                "脏水滴应在柱顶上方: {:?}",
                s.center
            );
            assert!(s.center.z < 13.6);
            assert!(s.color.a < 255, "脏水滴半透明");
        }
        for palette in [
            &GRAVEL_COLORS[..],
            &DEBRIS_COLORS[..],
            &SILT_COLORS[..],
            &ADSORBATE_COLORS[..],
            &GERM_COLORS[..],
        ] {
            if palette == &GRAVEL_COLORS[..] {
                // 砾石介质本来就在场景里。
                continue;
            }
            assert!(
                !start
                    .spheres
                    .iter()
                    .any(|s| palette.contains(&s.color) && !is_legend_swatch(s)),
                "t=0 不应出现污染物 {palette:?}"
            );
        }

        // t=7.5：脏水已经倒完（没有水滴、没有水洼），但净水滴还没出现（8 s 才开始）。
        let pouring_done = scene_at(7.5, None);
        assert!(!pouring_done.spheres.iter().any(|s| is_dirty_color(s.color)));
        assert!(
            !pouring_done
                .polygons
                .iter()
                .any(|p| { p.color.r == 146 && p.color.g == 109 && p.color.b == 66 })
        );
        assert_eq!(pouring_done.polygons.len(), 3, "只剩超滤膜两片 + 烧杯底");
        assert!(
            !pouring_done
                .spheres
                .iter()
                .any(|s| s.color == COLOR_CLEAN_DROPLET && !is_legend_swatch(s))
        );
        assert_eq!(beaker_fill(7.5), 0.0);

        // t=9：第一颗净水滴穿过砾石 / 石英砂一带，贴着滤柱前侧（y 为负）。
        let early = scene_at(9.0, None);
        let drops: Vec<&Sphere> = early
            .spheres
            .iter()
            .filter(|s| s.color == COLOR_CLEAN_DROPLET && !is_legend_swatch(s))
            .collect();
        assert_eq!(drops.len(), 1);
        let first = drops[0];
        assert_eq!(first.radius, CLEAN_DROPLET_RADIUS);
        let expected_p =
            clean_droplet_progress(&data.clean_droplets[0], 9.0).expect("progress at t=9");
        let expected = clean_droplet_position(&data.clean_droplets[0], expected_p);
        assert!((first.center - expected).length() < 1e-4);
        assert!(first.center.z > SAND_BAND.0 && first.center.z < GRAVEL_BAND.0);
        assert!(first.center.x.hypot(first.center.y) < COLUMN_RADIUS);
        assert!(first.center.y < -2.0, "净水滴应在滤柱前侧可见");

        // t=12：4 颗净水滴（8.0 / 9.25 / 10.5 / 11.75 s），最早一颗已经滴到烧杯里。
        let mid = scene_at(12.0, None);
        let drops: Vec<&Sphere> = mid
            .spheres
            .iter()
            .filter(|s| s.color == COLOR_CLEAN_DROPLET && !is_legend_swatch(s))
            .collect();
        assert_eq!(drops.len(), 4);
        let in_beaker: Vec<&&Sphere> = drops
            .iter()
            .filter(|s| s.center.z < COLUMN_BOTTOM_Z)
            .collect();
        assert_eq!(in_beaker.len(), 1, "应有一颗净水滴已经离开出口");
        let dropped = in_beaker[0];
        assert!(dropped.center.z < NOZZLE_Z);
        assert!(dropped.center.z > BEAKER_BOTTOM_Z);
        assert!(dropped.center.x.hypot(dropped.center.y) < BEAKER_RADIUS);
        assert!(
            dropped.center.x.abs() < 0.6 && dropped.center.y.abs() < 0.6,
            "滴落时应靠近出口中心: {:?}",
            dropped.center
        );
        assert!(
            mid.spheres.iter().any(|s| {
                s.color == COLOR_CLEAN_DROPLET
                    && s.center.z > GRAVEL_BAND.0
                    && s.center.z < GRAVEL_BAND.1
                    && s.center.x.hypot(s.center.y) < COLUMN_RADIUS
                    && s.center.y < -2.0
            }),
            "刚进入的新水滴在砾石层前侧可见"
        );

        // t=15：烧杯已装到一半，出现净水多边形与液面环线。
        let half = scene_at(15.0, None);
        let level = beaker_water_level(15.0);
        assert!((beaker_fill(15.0) - 0.5).abs() < 1e-6);
        let water_top: Vec<&Polygon> = half
            .polygons
            .iter()
            .filter(|p| p.color == COLOR_CLEAN_WATER_TOP)
            .collect();
        assert_eq!(water_top.len(), 1);
        assert!(
            water_top[0]
                .corners
                .iter()
                .all(|c| (c.z - level).abs() < 1e-4)
        );
        let side_polys = half
            .polygons
            .iter()
            .filter(|p| p.color == COLOR_CLEAN_WATER)
            .count();
        assert_eq!(side_polys, 12);
        assert!(
            half.polygons
                .iter()
                .any(|p| p.corners.iter().all(|c| c.z <= level + 1e-4))
        );
        let surface_ring: Vec<&Line> = half
            .lines
            .iter()
            .filter(|l| l.color == COLOR_CLEAN_WATER_RING)
            .collect();
        assert_eq!(surface_ring.len(), RING_SEGMENTS);
        assert!(surface_ring.iter().all(|l| (l.from.z - level).abs() < 1e-4));
        let expected_last = data.clean_droplets[9].spawn_time + CLEAN_TRAVEL_SECS;
        assert!(expected_last <= DIRTY_POUR_SECS * 3.0 + 3.0);

        // t=22：烧杯装满（水位最高），之后保持到周期结束。
        let full = scene_at(22.0, None);
        let water_top = full
            .polygons
            .iter()
            .find(|p| p.color == COLOR_CLEAN_WATER_TOP)
            .expect("water surface");
        assert!(
            water_top
                .corners
                .iter()
                .all(|c| (c.z - BEAKER_WATER_MAX_Z).abs() < 1e-4)
        );
        // t=23.9：所有净水滴都已经滴完，烧杯仍满。
        let late = scene_at(23.9, None);
        assert!(
            !late
                .spheres
                .iter()
                .any(|s| s.color == COLOR_CLEAN_DROPLET && !is_legend_swatch(s))
        );
        assert!(
            late.polygons
                .iter()
                .any(|p| p.color == COLOR_CLEAN_WATER_TOP)
        );
        // 过 24 s 回到周期起点：烧杯清空，重新开始倒脏水。
        let wrapped = scene_at(24.0, None);
        assert!(
            !wrapped
                .polygons
                .iter()
                .any(|p| p.color == COLOR_CLEAN_WATER_TOP || p.color == COLOR_CLEAN_WATER)
        );
        assert!(wrapped.polygons.iter().any(|p| {
            p.color.r == 146 && p.color.g == 109 && p.color.b == 66 && p.color.a == 100
        }));
        let wrapped_spheres: Vec<&Sphere> = wrapped
            .spheres
            .iter()
            .filter(|s| is_dirty_color(s.color))
            .collect();
        assert_eq!(wrapped_spheres.len(), DIRTY_DROPLETS);
    }

    #[test]
    fn contaminants_fall_and_are_trapped_in_the_right_layers() {
        let data = layout();
        for t in [0.0, 0.5, 1.2, 2.0, 3.0, 5.0, 7.0, 7.5, 12.0, 23.0] {
            let scene = scene_at(t, None);
            for c in &data.contaminants {
                let pos = contaminant_position(c, t);
                let spheres_of_color: Vec<&Sphere> = scene
                    .spheres
                    .iter()
                    .filter(|s| s.color == c.color && !is_legend_swatch(s))
                    .collect();
                match pos {
                    None => {
                        // 还没出现：它该在的位置只有入口，不应有它的球。
                        assert!(
                            !spheres_of_color
                                .iter()
                                .any(|s| (s.center - c.start).length() < 0.45),
                            "t={t} 未出现的污染物不应有几何"
                        );
                    }
                    Some(pos) => {
                        let near: Vec<&&Sphere> = spheres_of_color
                            .iter()
                            .filter(|s| (s.center - pos).length() < 0.45)
                            .collect();
                        if c.shape == ContaminantShape::Germ {
                            assert_eq!(near.len(), 2, "t={t} 细菌应由 2 个球组成");
                            for s in &near {
                                assert!((s.radius - c.radius).abs() < 1e-4, "t={t} 细菌半径");
                            }
                        } else {
                            assert_eq!(near.len(), 1, "t={t} 污染物应恰好一个球");
                            let s = near[0];
                            assert!((s.center - pos).length() < 1e-4, "t={t} 位置应精确");
                            assert!((s.radius - c.radius).abs() < 1e-4);
                        }
                        if t >= c.capture_time {
                            assert_eq!(pos, c.capture, "t={t} 截留后固定在 capture");
                            let (lo, hi) = layer_band(c.layer);
                            assert!(
                                pos.z >= lo && pos.z <= hi,
                                "t={t} {} 应截留在 [{lo}, {hi}]，实际 {}",
                                c.layer.name(),
                                pos.z
                            );
                        } else {
                            assert!(pos.z > capture_z(c.layer) && pos.z <= INLET_Z);
                        }
                    }
                }
                // 未截留时，其截留位置不应出现该颜色的球。
                if t < c.capture_time {
                    assert!(
                        !spheres_of_color
                            .iter()
                            .any(|s| (s.center - c.capture).length() < 0.05),
                        "t={t} 还没截留就不该出现在 capture: layer={:?} capture={:?} nearest={:?}",
                        c.layer,
                        c.capture,
                        spheres_of_color
                            .iter()
                            .map(|s| (s.center - c.capture).length())
                            .fold(f32::INFINITY, f32::min)
                    );
                }
            }
        }

        // t=3：砾石 3/3、石英砂 2/8、活性炭 0/6、超滤膜 0/4。
        let early = scene_at(3.0, None);
        for (layer, expected) in [
            (Layer::Gravel, 3usize),
            (Layer::Sand, 2),
            (Layer::Carbon, 0),
            (Layer::Membrane, 0),
        ] {
            assert_eq!(data.captured_count(layer, 3.0), expected);
            let trapped = data
                .contaminants_of(layer)
                .filter(|c| 3.0 >= c.capture_time)
                .count();
            assert_eq!(trapped, expected);
        }
        let gravel_debris: Vec<&Sphere> = early
            .spheres
            .iter()
            .filter(|s| DEBRIS_COLORS.contains(&s.color) && !is_legend_swatch(s))
            .collect();
        assert_eq!(gravel_debris.len(), 3);
        for s in &gravel_debris {
            assert!((s.center.z - capture_z(Layer::Gravel)).abs() < 1e-4);
            assert!(layer_band(Layer::Gravel).0 <= s.center.z);
            assert!(s.center.z <= layer_band(Layer::Gravel).1);
        }

        // t=12：全部 21 个污染物都截留，球数 3 + 8 + 6 + 4×2 = 25。
        let full = scene_at(12.0, None);
        let count = |palette: &[Rgba]| -> Vec<&Sphere> {
            full.spheres
                .iter()
                .filter(|s| palette.contains(&s.color) && !is_legend_swatch(s))
                .collect()
        };
        let debris = count(&DEBRIS_COLORS);
        let silt = count(&SILT_COLORS);
        let dots = count(&ADSORBATE_COLORS);
        let germs = count(&GERM_COLORS);
        assert_eq!(debris.len(), 3);
        assert_eq!(silt.len(), 8);
        assert_eq!(dots.len(), 6);
        assert_eq!(germs.len(), 8, "4 个细菌 × 2 球");
        for s in &debris {
            assert!((s.center.z - capture_z(Layer::Gravel)).abs() < 1e-4);
        }
        for s in &silt {
            assert!((s.center.z - capture_z(Layer::Sand)).abs() < 1e-4);
        }
        for s in &dots {
            assert!((s.center.z - capture_z(Layer::Carbon)).abs() < 1e-4);
        }
        for s in &germs {
            assert!((s.center.z - capture_z(Layer::Membrane)).abs() < 1e-4);
            assert!(MEMBRANE_BAND.0 <= s.center.z && s.center.z <= MEMBRANE_BAND.1);
        }
        // 截留高度顺序：砾石 > 石英砂 > 活性炭 > 超滤膜。
        assert!(capture_z(Layer::Gravel) > capture_z(Layer::Sand));
        assert!(capture_z(Layer::Sand) > capture_z(Layer::Carbon));
        assert!(capture_z(Layer::Carbon) > capture_z(Layer::Membrane));
        // 树叶 + 树枝各带一条装饰线。
        let debris_lines: Vec<&Line> = full
            .lines
            .iter()
            .filter(|l| l.color == DEBRIS_COLORS[0] || l.color == DEBRIS_COLORS[1])
            .collect();
        assert_eq!(debris_lines.len(), 2);
        for line in &debris_lines {
            assert!(line.width > 0.0);
            assert!(line.from.is_finite() && line.to.is_finite());
        }
        // 砾石杂物位于砾石顶部、超滤膜细菌贴着膜片上方。
        assert!(capture_z(Layer::Gravel) > GRAVEL_BAND.0);
        assert!(capture_z(Layer::Membrane) > MEMBRANE_Z);
    }

    #[test]
    fn selected_layer_pulses_highlights_and_label() {
        // 未选中：所有介质球在脉冲峰 / 谷完全一致（只有动态水滴在动）。
        let media_at = |scene: &Scene3D| -> Vec<Sphere> {
            scene
                .spheres
                .iter()
                .filter(|s| MEDIA_PALETTES.iter().any(|p| p.contains(&s.color)))
                .copied()
                .collect()
        };
        let idle_peak = scene_at(TIME_PEAK, None);
        let idle_trough = scene_at(TIME_TROUGH, None);
        assert_eq!(media_at(&idle_peak), media_at(&idle_trough));
        assert_eq!(media_at(&idle_peak).len(), 244);

        // 选中活性炭层：峰值 / 谷值的半径、颜色、光环和标签。
        let carbon = Layer::Carbon;
        let pick_carbon = |time: f64| -> Scene3D { scene_at(time, Some(carbon)) };
        let peak = pick_carbon(TIME_PEAK);
        let trough = pick_carbon(TIME_TROUGH);
        let data = layout();
        let lit = |color: Rgba| lighten(color, HIGHLIGHT_LIGHTEN);
        for (scene, factor) in [(&peak, 1.1_f32), (&trough, 0.9_f32)] {
            for particle in &data.carbon {
                let s = sphere_at(scene, particle.center).expect("碳粒位置不变");
                assert_eq!(s.color, lit(particle.color));
                assert!(
                    (s.radius - particle.radius * factor).abs() < 1e-4,
                    "碳粒半径 {} 应为 {}",
                    s.radius,
                    particle.radius * factor
                );
            }
            // 未选中的层不变。
            for particle in &data.gravel {
                let s = sphere_at(scene, particle.center).expect("砾石位置不变");
                assert_eq!(s.color, particle.color);
                assert!((s.radius - particle.radius).abs() < 1e-5);
            }
            // 高亮环：两条，颜色提亮 15%，线宽 0.10 × 脉冲。
            let halo_color = lighten(carbon.color(), 0.15);
            let halo: Vec<&Line> = scene
                .lines
                .iter()
                .filter(|l| l.color == halo_color)
                .collect();
            assert_eq!(halo.len(), RING_SEGMENTS * 2);
            for line in &halo {
                assert!((line.width - 0.10 * factor).abs() < 1e-4);
                assert!((line.from.x.hypot(line.from.y) - (COLUMN_RADIUS + 0.22)).abs() < 1e-4);
                let z = line.from.z;
                assert!(
                    (z - CARBON_BAND.0).abs() < 1e-4 || (z - CARBON_BAND.1).abs() < 1e-4,
                    "光环应在活性炭层上下边界: {z}"
                );
            }
        }
        // 标签高亮。
        let selected_label = peak
            .labels
            .iter()
            .find(|l| l.text == "活性炭 · 吸附 (carbon)")
            .expect("活性炭标签");
        assert_eq!(selected_label.color, lighten(carbon.color(), 0.25));
        assert_eq!(selected_label.size, SELECTED_LABEL_SIZE);
        assert_eq!(selected_label.at.x, LAYER_LABEL_X);
        for layer in [Layer::Gravel, Layer::Sand, Layer::Membrane] {
            let l = peak
                .labels
                .iter()
                .find(|l| l.text == layer.scene_label())
                .expect("层标签");
            assert_eq!(l.color, COLOR_LABEL);
            assert_eq!(l.size, LAYER_LABEL_SIZE);
        }
        // 峰值半径大于谷值。
        let first = data.carbon[0];
        let peak_sphere = sphere_at(&peak, first.center).expect("碳粒");
        let trough_sphere = sphere_at(&trough, first.center).expect("碳粒");
        assert!(peak_sphere.radius > trough_sphere.radius);

        // 切换到超滤膜层：活性炭恢复原色，膜片和细菌脉冲，光环移到膜层。
        let membrane = scene_at(TIME_PEAK, Some(Layer::Membrane));
        for particle in &data.carbon {
            let s = sphere_at(&membrane, particle.center).expect("碳粒");
            assert_eq!(s.color, particle.color);
            assert!((s.radius - particle.radius).abs() < 1e-5);
        }
        assert!(
            !membrane
                .lines
                .iter()
                .any(|l| l.color == lighten(carbon.color(), 0.15))
        );
        let top_plate = membrane
            .polygons
            .iter()
            .find(|p| p.color == lighten(COLOR_MEMBRANE_TOP, HIGHLIGHT_LIGHTEN))
            .expect("高亮膜片");
        let expected_radius = MEMBRANE_RADIUS * 1.1;
        for corner in &top_plate.corners {
            assert!(
                (corner.x.hypot(corner.y) - expected_radius).abs() < 1e-3,
                "膜片半径 {} 应为 {expected_radius}",
                corner.x.hypot(corner.y)
            );
        }
        for particle in &data.membrane_beads {
            let s = sphere_at(&membrane, particle.center).expect("纤维珠");
            assert_eq!(s.color, lit(particle.color));
            assert!((s.radius - particle.radius * 1.1).abs() < 1e-4);
        }
        // 被膜拦住的细菌（t=peak 时 6.2 s，已截留 0 个；换 t=12 检查）。
        let membrane_t12 = scene_at(12.0, Some(Layer::Membrane));
        let pulse12 = highlight_pulse(12.0);
        for c in data.contaminants_of(Layer::Membrane) {
            let near: Vec<&Sphere> = membrane_t12
                .spheres
                .iter()
                .filter(|s| {
                    s.color == lighten(c.color, HIGHLIGHT_LIGHTEN)
                        && (s.center - c.capture).length() < 0.5
                })
                .collect();
            assert_eq!(near.len(), 2);
            for s in near {
                assert!((s.radius - c.radius * pulse12).abs() < 1e-4);
            }
        }
        let mem_halo: Vec<&Line> = membrane
            .lines
            .iter()
            .filter(|l| l.color == lighten(Layer::Membrane.color(), 0.15))
            .collect();
        assert_eq!(mem_halo.len(), RING_SEGMENTS * 2);
        let mem_label = membrane
            .labels
            .iter()
            .find(|l| l.text == "超滤膜 · 精滤 (membrane)")
            .expect("膜标签");
        assert_eq!(mem_label.color, lighten(Layer::Membrane.color(), 0.25));
        assert_eq!(mem_label.size, SELECTED_LABEL_SIZE);

        // 取消选中：所有介质恢复原样、光环消失、标签恢复。
        let off = scene_at(TIME_PEAK, None);
        assert_eq!(media_at(&off).len(), 244);
        assert!(
            !off.lines
                .iter()
                .any(|l| l.color == lighten(Layer::Membrane.color(), 0.15))
        );
        for particle in &data.membrane_beads {
            let s = sphere_at(&off, particle.center).expect("纤维珠");
            assert_eq!(s.color, particle.color);
            assert!((s.radius - particle.radius).abs() < 1e-5);
        }
        assert!(highlight_pulse(0.0) == 1.0);
        assert_eq!(highlight_pulse(f64::NAN), 1.0);
    }

    #[test]
    fn all_primitives_are_finite_across_times_selections_and_non_finite_time() {
        let times = [
            0.0, 0.05, 0.37, 1.2, 2.2, 3.4, 5.0, 6.5, 7.0, 7.5, 8.2, 9.5, 12.0, 15.0, 20.0, 22.0,
            23.9, 24.0, 24.5, 100.0,
        ];
        let selections = std::iter::once(None).chain(Layer::ALL.into_iter().map(Some));
        for selection in selections {
            for time in times {
                let context = format!("t={time} sel={selection:?}");
                assert_scene_finite(&scene_at(time, selection), &context);
            }
        }
        // 非有限时间也要产生有限图元。
        for selected in [None, Some(Layer::Gravel), Some(Layer::Membrane)] {
            for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                let context = format!("bad={bad} sel={selected:?}");
                assert_scene_finite(&scene_at(bad, selected), &context);
            }
        }
    }

    #[test]
    fn scene_is_deterministic_and_reacts_to_time_and_selection() {
        let a = scene_at(4.2, None);
        let b = scene_at(4.2, None);
        assert_eq!(a, b);
        let c = scene_at(4.3, None);
        assert_ne!(a, c);
        // 未选中时，场景只依赖周期相位：4.2 s 与 24 + 4.2 s 完全相同。
        let wrapped = scene_at(24.0 + 4.2, None);
        assert_eq!(a, wrapped);
        // 选中层会改变主场景（高亮 / 脉冲）。
        let selected = scene_at(TIME_PEAK, Some(Layer::Gravel));
        assert_ne!(selected, scene_at(TIME_PEAK, None));
        assert_eq!(selected, scene_at(TIME_PEAK, Some(Layer::Gravel)));
        assert_ne!(selected, scene_at(TIME_PEAK, Some(Layer::Sand)));
        // 通过 Simulation 接口步进后与直接设时间一致。
        let mut stepped = make_sim();
        for _ in 0..84 {
            stepped.step(0.05);
        }
        assert_eq!(stepped.output().scene, scene_at(4.2, None));
        // 时间与选择由 output 完整反映。
        let output = make_sim().output();
        let mut expected = Scene3D::default();
        add_filter_scene(&make_sim(), &mut expected);
        assert_eq!(output.scene, expected);
        assert_eq!(
            output.inset,
            Some(crate::water_filter::inset::build_inset(&make_sim()))
        );
    }
}
