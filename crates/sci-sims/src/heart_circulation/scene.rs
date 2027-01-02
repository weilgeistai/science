//! Main 3D schematic of the heart circulation simulation.
//!
//! [`add_heart_scene`] is a pure function of the model state. It draws the
//! four heart chambers (anatomical right on the viewer's left: right atrium
//! and right ventricle sit on the `x < HEART_CENTER.x` side, left atrium and
//! left ventricle on the viewer's right), the lungs (top right), the body
//! tissues (bottom left), the closed loop of red/blue vessels, the flowing
//! blood particles, the four heart valves, and the name labels. In pulmonary
//! or systemic mode the highlighted route is drawn thicker and slightly
//! brighter while the rest is dimmed (lower alpha); blood particles on the
//! dimmed routes are dimmed too.

use crate::heart_circulation::{
    BLOOD_PARTICLE_COUNT, BLOOD_PARTICLE_RADIUS, Circuit, HeartCirculationSim, LABEL_DIASTOLE,
    LABEL_SYSTOLE, LOOP, Mode, Route, atrium_scale, blood_color, is_systole,
    particle_loop_fraction, valve_open_amount, ventricle_scale,
};
use sci_core::{Label, Line, Rgba, Scene3D, Sphere, Vec3};

// ---- 配色 ----
/// 右心房（缺氧侧，蓝紫）。
pub(crate) const COLOR_RIGHT_ATRIUM: Rgba = Rgba::rgb(129, 140, 248);
/// 右心室（缺氧侧，蓝紫，略深）。
pub(crate) const COLOR_RIGHT_VENTRICLE: Rgba = Rgba::rgb(99, 102, 241);
/// 左心房（富氧侧，偏红）。
pub(crate) const COLOR_LEFT_ATRIUM: Rgba = Rgba::rgb(248, 113, 113);
/// 左心室（富氧侧，红色）。
pub(crate) const COLOR_LEFT_VENTRICLE: Rgba = Rgba::rgb(239, 68, 68);
/// 心肌 / 间隔中性色（半透明背衬球）。
pub(crate) const COLOR_MYOCARDIUM_SPHERE: Rgba = Rgba::with_alpha(203, 213, 225, 30);
/// 心肌间隔线（中性色）。
pub(crate) const COLOR_MYOCARDIUM: Rgba = Rgba::with_alpha(148, 163, 184, 180);
/// 肺叶（粉红）。
pub(crate) const COLOR_LUNG: Rgba = Rgba::rgb(244, 114, 182);
/// 肺叶亮部（浅粉）。
pub(crate) const COLOR_LUNG_LIGHT: Rgba = Rgba::rgb(251, 146, 168);
/// 全身组织细胞（绿色）。
pub(crate) const COLOR_BODY_GREEN: Rgba = Rgba::rgb(74, 222, 128);
/// 全身组织细胞（肤色）。
pub(crate) const COLOR_BODY_SKIN: Rgba = Rgba::rgb(251, 191, 146);
/// 瓣膜（黄色）。
pub(crate) const COLOR_VALVE: Rgba = Rgba::rgb(250, 204, 21);
/// 名称标签（浅色，深色画布上可读）。
pub(crate) const COLOR_LABEL: Rgba = Rgba::rgb(241, 245, 249);
/// 模式高亮标签（亮黄）。
pub(crate) const COLOR_MODE_LABEL: Rgba = Rgba::rgb(253, 224, 71);
/// 相位标签（浅青）。
pub(crate) const COLOR_PHASE_LABEL: Rgba = Rgba::rgb(165, 243, 252);

// ---- 钉死尺寸 ----
/// 心脏中心（四腔围绕它分布）。
pub(crate) const HEART_CENTER: Vec3 = Vec3::new(-2.0, 0.0, 0.0);
/// 肺中心。
pub(crate) const LUNG_CENTER: Vec3 = Vec3::new(11.0, 0.0, 5.0);
/// 全身组织中心。
pub(crate) const BODY_CENTER: Vec3 = Vec3::new(-11.0, 0.0, -4.0);
/// 血管粗线宽度。
pub(crate) const VESSEL_WIDTH: f32 = 0.35;
/// 高亮路径的血管宽度。
pub(crate) const VESSEL_HIGHLIGHT_WIDTH: f32 = 0.5;
/// 变暗路径的 alpha。
pub(crate) const VESSEL_DIM_ALPHA: u8 = 80;
/// 变暗路径上血细胞粒子的 alpha。
pub(crate) const PARTICLE_DIM_ALPHA: u8 = 100;
/// 高亮路径提亮比例。
pub(crate) const VESSEL_HIGHLIGHT_LIGHTEN: f32 = 0.15;
/// 主场景名称标签字号。
const MAIN_LABEL_SIZE: f32 = 8.0;
/// 模式提示标签字号。
const MODE_LABEL_SIZE: f32 = 10.0;
/// 相位标签字号。
const PHASE_LABEL_SIZE: f32 = 9.0;

/// 瓣膜两片瓣叶锚点离中心的距离（心脏局部坐标）。
const VALVE_SPAN: f32 = 0.42;
/// 瓣膜打开时瓣叶尖端沿血流方向伸出的距离。
const VALVE_OPEN_REACH: f32 = 0.42;
/// 瓣膜打开时瓣叶尖端偏离管壁的距离。
const VALVE_OPEN_OFFSET: f32 = 0.36;
/// 瓣叶线宽。
pub(crate) const VALVE_LINE_WIDTH: f32 = 0.16;

/// 一个心腔的固定摆放。
#[derive(Debug, Clone, Copy)]
pub(crate) struct ChamberDef {
    pub name: &'static str,
    pub center: Vec3,
    pub radius: f32,
    pub color: Rgba,
    /// true = 心房（与心室反相脉动），false = 心室。
    pub atrium: bool,
    /// 主场景里的名称标签锚点。
    pub main_label_at: Vec3,
}

/// 四个心腔：右心房 / 右心室在画面左侧，左心房 / 左心室在画面右侧。
pub(crate) const CHAMBERS: [ChamberDef; 4] = [
    ChamberDef {
        name: "右心房 (right atrium)",
        center: Vec3::new(-2.95, 0.0, 0.95),
        radius: 0.9,
        color: COLOR_RIGHT_ATRIUM,
        atrium: true,
        main_label_at: Vec3::new(-3.75, -1.0, 1.85),
    },
    ChamberDef {
        name: "右心室 (right ventricle)",
        center: Vec3::new(-2.85, 0.0, -0.85),
        radius: 1.3,
        color: COLOR_RIGHT_VENTRICLE,
        atrium: false,
        main_label_at: Vec3::new(-4.95, -1.0, -1.60),
    },
    ChamberDef {
        name: "左心房 (left atrium)",
        center: Vec3::new(-1.05, 0.0, 0.95),
        radius: 0.9,
        color: COLOR_LEFT_ATRIUM,
        atrium: true,
        main_label_at: Vec3::new(-0.35, -1.0, 1.85),
    },
    ChamberDef {
        name: "左心室 (left ventricle)",
        center: Vec3::new(-1.15, 0.0, -0.85),
        radius: 1.35,
        color: COLOR_LEFT_VENTRICLE,
        atrium: false,
        main_label_at: Vec3::new(1.10, -1.0, -1.70),
    },
];

/// 一扇瓣膜：中心、血流方向轴、垂直管壁方向。
#[derive(Debug, Clone, Copy)]
pub(crate) struct ValveDef {
    pub center: Vec3,
    pub axis: Vec3,
    pub perp: Vec3,
    /// true = 房室瓣（舒张期开），false = 动脉瓣（收缩期开）。
    pub av: bool,
}

/// 四扇瓣膜：三尖瓣、二尖瓣（房室瓣），肺动脉瓣、主动脉瓣（动脉瓣）。
/// 中心略偏向镜头（y = -0.55），保证瓣叶画在心腔球前面。
pub(crate) const VALVES: [ValveDef; 4] = [
    ValveDef {
        center: Vec3::new(-2.90, -0.55, 0.05),
        axis: Vec3::new(0.0, 0.0, -1.0),
        perp: Vec3::new(1.0, 0.0, 0.0),
        av: true,
    },
    ValveDef {
        center: Vec3::new(-1.10, -0.55, 0.05),
        axis: Vec3::new(0.0, 0.0, -1.0),
        perp: Vec3::new(1.0, 0.0, 0.0),
        av: true,
    },
    ValveDef {
        center: Vec3::new(-3.75, -0.55, 0.10),
        axis: Vec3::new(-0.6, 0.0, 0.8),
        perp: Vec3::new(0.8, 0.0, 0.6),
        av: false,
    },
    ValveDef {
        center: Vec3::new(-0.45, -0.55, 0.25),
        axis: Vec3::new(0.3, 0.0, 0.954),
        perp: Vec3::new(0.954, 0.0, -0.3),
        av: false,
    },
];

/// 肺叶的 6 个粉红球（左右两片肺叶，各 3 个重叠球）。
const LUNG_SPHERES: [(Vec3, f32, Rgba); 6] = [
    (Vec3::new(9.80, 0.10, 4.75), 1.30, COLOR_LUNG),
    (Vec3::new(10.40, 0.10, 5.20), 1.10, COLOR_LUNG),
    (Vec3::new(9.60, 0.10, 5.60), 0.90, COLOR_LUNG_LIGHT),
    (Vec3::new(12.20, -0.10, 4.85), 1.30, COLOR_LUNG),
    (Vec3::new(12.80, -0.10, 5.25), 1.10, COLOR_LUNG),
    (Vec3::new(11.90, -0.10, 5.60), 0.90, COLOR_LUNG_LIGHT),
];

/// 全身组织的 5 个细胞球（绿色 / 肤色交替）。
const BODY_CELLS: [(Vec3, f32, Rgba); 5] = [
    (Vec3::new(-12.10, 0.0, -3.40), 0.85, COLOR_BODY_GREEN),
    (Vec3::new(-10.50, 0.0, -3.20), 0.80, COLOR_BODY_SKIN),
    (Vec3::new(-11.35, 0.0, -4.45), 0.95, COLOR_BODY_GREEN),
    (Vec3::new(-12.35, 0.0, -4.90), 0.80, COLOR_BODY_SKIN),
    (Vec3::new(-10.15, 0.0, -4.85), 0.85, COLOR_BODY_GREEN),
];

// ---- 主场景标签锚点 ----
const HEART_LABEL_AT: Vec3 = Vec3::new(-2.0, -1.0, 2.95);
const PHASE_LABEL_AT: Vec3 = Vec3::new(-2.0, -1.0, -3.25);
const MODE_LABEL_AT: Vec3 = Vec3::new(-2.0, -1.0, 8.65);
/// 肺名标签相对肺中心的偏移。
const LUNG_LABEL_OFFSET: Vec3 = Vec3::new(0.0, -1.0, 2.75);
/// 肺气体交换标签相对肺中心的偏移。
const LUNG_EXCHANGE_OFFSET: Vec3 = Vec3::new(0.0, -1.0, -2.25);
/// 全身组织名标签相对组织中心的偏移。
const BODY_LABEL_OFFSET: Vec3 = Vec3::new(0.0, -1.0, -2.85);
/// 全身组织气体交换标签相对组织中心的偏移。
const BODY_EXCHANGE_OFFSET: Vec3 = Vec3::new(0.0, -1.0, -3.75);
const PULMONARY_ARTERY_LABEL_AT: Vec3 = Vec3::new(3.0, -1.0, 7.75);
const PULMONARY_VEIN_LABEL_AT: Vec3 = Vec3::new(4.8, -1.0, 1.45);
const AORTA_LABEL_AT: Vec3 = Vec3::new(-6.9, -1.0, 6.85);
const VENA_CAVA_LABEL_AT: Vec3 = Vec3::new(-6.6, -1.0, -5.95);

// ---- 钉死标签文案 ----
pub(crate) const LABEL_HEART: &str = "心脏 (heart)";
pub(crate) const LABEL_LUNGS: &str = "肺 (lungs)";
pub(crate) const LABEL_LUNG_EXCHANGE: &str = "气体交换：蓝 → 红";
pub(crate) const LABEL_BODY: &str = "全身组织 (body tissues)";
pub(crate) const LABEL_BODY_EXCHANGE: &str = "气体交换：红 → 蓝";
pub(crate) const LABEL_PULMONARY_ARTERY: &str = "肺动脉 (pulmonary artery)";
pub(crate) const LABEL_PULMONARY_VEIN: &str = "肺静脉 (pulmonary vein)";
pub(crate) const LABEL_AORTA: &str = "主动脉 (aorta)";
pub(crate) const LABEL_VENA_CAVA: &str = "上下腔静脉 (vena cava)";

/// 路径段的绘制样式（线宽、alpha、提亮比例）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct RouteStyle {
    pub width: f32,
    pub alpha: u8,
    pub lighten: f32,
}

/// 按当前模式返回某路径段的样式。
pub(crate) fn route_style(mode: Mode, route: Route) -> RouteStyle {
    if !mode.is_highlight_mode() {
        RouteStyle {
            width: VESSEL_WIDTH,
            alpha: 255,
            lighten: 0.0,
        }
    } else if mode.highlights(route) {
        RouteStyle {
            width: VESSEL_HIGHLIGHT_WIDTH,
            alpha: 255,
            lighten: VESSEL_HIGHLIGHT_LIGHTEN,
        }
    } else {
        RouteStyle {
            width: VESSEL_WIDTH,
            alpha: VESSEL_DIM_ALPHA,
            lighten: 0.0,
        }
    }
}

/// 某路径段上血细胞粒子的 alpha。
pub(crate) fn particle_alpha(mode: Mode, route: Route) -> u8 {
    if !mode.is_highlight_mode() || mode.highlights(route) {
        255
    } else {
        PARTICLE_DIM_ALPHA
    }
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

/// 带 alpha 的同色。
pub(crate) fn with_alpha(color: Rgba, alpha: u8) -> Rgba {
    Rgba::with_alpha(color.r, color.g, color.b, alpha)
}

/// 心脏局部坐标到目标坐标的缩放平移：以 `pivot` 为原点放大 `scale` 倍
/// （`pivot` 映射到世界原点）。主场景 pivot 为原点，特写 pivot 为心脏中心。
pub(crate) fn transform(point: Vec3, pivot: Vec3, scale: f32) -> Vec3 {
    (point - pivot) * scale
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

/// 把四个心腔画成圆润的腔室球（半径随收缩期/舒张期脉动）。
///
/// 主场景传 `origin = Vec3::ZERO, scale = 1.0`；特写小窗传心脏中心与放大倍数。
pub(crate) fn push_chambers(scene: &mut Scene3D, beat: f64, scale: f32, origin: Vec3) {
    let scale = if scale.is_finite() && scale > 0.0 {
        scale
    } else {
        1.0
    };
    for chamber in CHAMBERS {
        let pulse = if chamber.atrium {
            atrium_scale(beat)
        } else {
            ventricle_scale(beat)
        };
        push_sphere(
            scene,
            transform(chamber.center, origin, scale),
            chamber.radius * scale * pulse,
            chamber.color,
        );
    }
}

/// 画两片瓣叶：关闭时两片瓣叶在管中心汇合，打开时瓣叶被血流推向远端、
/// 让出中间通道。`open` 取 0（关闭）或 1（打开）。
pub(crate) fn push_valve(
    scene: &mut Scene3D,
    valve: &ValveDef,
    open: f32,
    scale: f32,
    origin: Vec3,
) {
    let scale = if scale.is_finite() && scale > 0.0 {
        scale
    } else {
        1.0
    };
    let open = if open.is_finite() {
        open.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let axis = valve.axis.normalized_or(Vec3::new(0.0, 0.0, -1.0));
    let perp = valve.perp.normalized_or(Vec3::new(1.0, 0.0, 0.0));
    for side in [-1.0_f32, 1.0] {
        let anchor_local = valve.center + perp * (side * VALVE_SPAN);
        let tip_local = valve.center
            + axis * (VALVE_OPEN_REACH * open)
            + perp * (side * VALVE_OPEN_OFFSET * open);
        push_line(
            scene,
            transform(anchor_local, origin, scale),
            transform(tip_local, origin, scale),
            COLOR_VALVE,
            VALVE_LINE_WIDTH * scale,
        );
    }
}

/// 画四扇瓣膜（房室瓣舒张期开、动脉瓣收缩期开）。
pub(crate) fn push_valves(scene: &mut Scene3D, beat: f64, scale: f32, origin: Vec3) {
    for valve in VALVES {
        let open = valve_open_amount(beat, valve.av);
        push_valve(scene, &valve, open, scale, origin);
    }
}

/// 画闭合回路的所有血管段，按氧合度取蓝/红/渐变颜色，按模式高亮或变暗。
fn push_vessels(mode: Mode, scene: &mut Scene3D) {
    for pair in LOOP.windows(2) {
        let (Some(from), Some(to)) = (pair.first(), pair.get(1)) else {
            continue;
        };
        let style = route_style(mode, from.route);
        let oxygen_mid = (from.oxygen + to.oxygen) * 0.5;
        let base = blood_color(oxygen_mid);
        let color = with_alpha(lighten(base, style.lighten), style.alpha);
        push_line(scene, from.pos, to.pos, color, style.width);
    }
}

/// 血细胞粒子：48 颗球沿回路均匀分布，位置来自 `flow_time` 的模运算相位。
fn push_particles(sim: &HeartCirculationSim, circuit: &Circuit, flow: f64, scene: &mut Scene3D) {
    for index in 0..BLOOD_PARTICLE_COUNT {
        let s = particle_loop_fraction(index, flow);
        let position = circuit.point_at(s);
        let base = blood_color(circuit.oxygen_at(s));
        let alpha = particle_alpha(sim.mode, circuit.route_at(s));
        push_sphere(
            scene,
            position,
            BLOOD_PARTICLE_RADIUS,
            with_alpha(base, alpha),
        );
    }
}

fn push_myocardium(scene: &mut Scene3D) {
    // 中性色半透明背衬球（心肌）在腔室后面（y 正向），加一条间隔线。
    push_sphere(
        scene,
        Vec3::new(-2.0, 0.5, 0.85),
        1.75,
        COLOR_MYOCARDIUM_SPHERE,
    );
    push_sphere(
        scene,
        Vec3::new(-2.0, 0.5, -0.85),
        2.35,
        COLOR_MYOCARDIUM_SPHERE,
    );
    push_line(
        scene,
        Vec3::new(-2.0, -0.30, 1.55),
        Vec3::new(-2.0, -0.30, -1.90),
        COLOR_MYOCARDIUM,
        0.16,
    );
}

fn push_lungs(scene: &mut Scene3D) {
    for (center, radius, color) in LUNG_SPHERES {
        push_sphere(scene, center, radius, color);
    }
}

fn push_body(scene: &mut Scene3D) {
    for (center, radius, color) in BODY_CELLS {
        push_sphere(scene, center, radius, color);
    }
}

fn push_labels(sim: &HeartCirculationSim, beat: f64, scene: &mut Scene3D) {
    for chamber in CHAMBERS {
        push_label(
            scene,
            chamber.main_label_at,
            chamber.name,
            COLOR_LABEL,
            MAIN_LABEL_SIZE,
        );
    }
    push_label(
        scene,
        HEART_LABEL_AT,
        LABEL_HEART,
        COLOR_LABEL,
        MAIN_LABEL_SIZE,
    );
    push_label(
        scene,
        LUNG_CENTER + LUNG_LABEL_OFFSET,
        LABEL_LUNGS,
        COLOR_LABEL,
        MAIN_LABEL_SIZE,
    );
    push_label(
        scene,
        LUNG_CENTER + LUNG_EXCHANGE_OFFSET,
        LABEL_LUNG_EXCHANGE,
        COLOR_LUNG_LIGHT,
        MAIN_LABEL_SIZE,
    );
    push_label(
        scene,
        BODY_CENTER + BODY_LABEL_OFFSET,
        LABEL_BODY,
        COLOR_LABEL,
        MAIN_LABEL_SIZE,
    );
    push_label(
        scene,
        BODY_CENTER + BODY_EXCHANGE_OFFSET,
        LABEL_BODY_EXCHANGE,
        COLOR_BODY_GREEN,
        MAIN_LABEL_SIZE,
    );
    push_label(
        scene,
        PULMONARY_ARTERY_LABEL_AT,
        LABEL_PULMONARY_ARTERY,
        COLOR_LABEL,
        MAIN_LABEL_SIZE,
    );
    push_label(
        scene,
        PULMONARY_VEIN_LABEL_AT,
        LABEL_PULMONARY_VEIN,
        COLOR_LABEL,
        MAIN_LABEL_SIZE,
    );
    push_label(
        scene,
        AORTA_LABEL_AT,
        LABEL_AORTA,
        COLOR_LABEL,
        MAIN_LABEL_SIZE,
    );
    push_label(
        scene,
        VENA_CAVA_LABEL_AT,
        LABEL_VENA_CAVA,
        COLOR_LABEL,
        MAIN_LABEL_SIZE,
    );
    let phase_text = if is_systole(beat) {
        LABEL_SYSTOLE
    } else {
        LABEL_DIASTOLE
    };
    push_label(
        scene,
        PHASE_LABEL_AT,
        phase_text,
        COLOR_PHASE_LABEL,
        PHASE_LABEL_SIZE,
    );
    if let Some(mode_text) = sim.mode.highlight_label() {
        push_label(
            scene,
            MODE_LABEL_AT,
            mode_text,
            COLOR_MODE_LABEL,
            MODE_LABEL_SIZE,
        );
    }
}

/// 填充心脏与血液循环的主 3D 场景（纯读 `sim`，不修改模型状态）。
pub(crate) fn add_heart_scene(sim: &HeartCirculationSim, scene: &mut Scene3D) {
    let circuit = Circuit::new();
    let beat = sim.beat();
    let flow = sim.flow();
    push_myocardium(scene);
    push_vessels(sim.mode, scene);
    push_chambers(scene, beat, 1.0, Vec3::ZERO);
    push_lungs(scene);
    push_body(scene);
    push_valves(scene, beat, 1.0, Vec3::ZERO);
    push_particles(sim, &circuit, flow, scene);
    push_labels(sim, beat, scene);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::heart_circulation::{
        BLOOD_PARTICLE_COUNT, BLOOD_PARTICLE_RADIUS, COLOR_BLOOD_BLUE, COLOR_BLOOD_RED,
        HeartCirculationSim, LABEL_DIASTOLE, LABEL_PULMONARY_MODE, LABEL_SYSTEMIC_MODE,
        LABEL_SYSTOLE, Simulation, blood_color,
    };
    use sci_core::{Rgba, Scene3D};

    fn make_sim() -> HeartCirculationSim {
        let mut sim = HeartCirculationSim::new();
        sim.reset(5);
        sim
    }

    fn scene_of(sim: &HeartCirculationSim) -> Scene3D {
        let mut scene = Scene3D::default();
        add_heart_scene(sim, &mut scene);
        scene
    }

    fn set_beat(sim: &mut HeartCirculationSim, beat: f64) {
        sim.flow_time = beat * 60.0 / sim.heart_rate();
    }

    fn has_label(scene: &Scene3D, text: &str) -> bool {
        scene.labels.iter().any(|label| label.text == text)
    }

    fn particle_spheres(scene: &Scene3D) -> Vec<&Sphere> {
        scene
            .spheres
            .iter()
            .filter(|s| (s.radius - BLOOD_PARTICLE_RADIUS).abs() < 1e-5)
            .collect()
    }

    fn vessel_lines(scene: &Scene3D) -> Vec<&Line> {
        scene
            .lines
            .iter()
            .filter(|l| l.color != COLOR_VALVE && l.color != COLOR_MYOCARDIUM)
            .collect()
    }

    fn chamber_sphere(scene: &Scene3D, color: Rgba) -> &Sphere {
        scene
            .spheres
            .iter()
            .find(|s| s.color == color)
            .expect("chamber sphere")
    }

    /// 场景里的 8 根瓣叶线，按 `VALVES` 顺序每 2 根一组（`push_valves` 依次追加）。
    fn valve_leaflet_pairs(scene: &Scene3D) -> Vec<Vec<&Line>> {
        let lines: Vec<&Line> = scene
            .lines
            .iter()
            .filter(|l| l.color == COLOR_VALVE)
            .collect();
        lines.chunks(2).map(|chunk| chunk.to_vec()).collect()
    }

    /// 第 `valve_index` 扇瓣膜的瓣叶端点离瓣膜中心的最小距离：
    /// 关闭时瓣叶尖端正好在中心（≈0），打开时最近的端点是贴壁锚点（≈0.42）。
    fn nearest_valve_endpoint(scene: &Scene3D, valve_index: usize) -> f32 {
        let pairs = valve_leaflet_pairs(scene);
        let center = VALVES[valve_index].center;
        let leaflet = pairs.get(valve_index).expect("valve leaflets");
        assert_eq!(leaflet.len(), 2, "每扇瓣膜 2 片瓣叶");
        leaflet
            .iter()
            .flat_map(|l| [l.from, l.to])
            .map(|point| (point - center).length())
            .fold(f32::INFINITY, f32::min)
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
    }

    #[test]
    fn main_scene_has_four_chambers_organs_and_vessel_labels() {
        let sim = make_sim();
        let scene = scene_of(&sim);
        // 默认完整循环、收缩期起点：14 个标签，没有模式提示标签。
        assert_eq!(scene.labels.len(), 14);
        for text in [
            "右心房 (right atrium)",
            "右心室 (right ventricle)",
            "左心房 (left atrium)",
            "左心室 (left ventricle)",
            LABEL_HEART,
            LABEL_PULMONARY_ARTERY,
            LABEL_PULMONARY_VEIN,
            LABEL_AORTA,
            LABEL_VENA_CAVA,
            LABEL_LUNGS,
            LABEL_LUNG_EXCHANGE,
            LABEL_BODY,
            LABEL_BODY_EXCHANGE,
            LABEL_SYSTOLE,
        ] {
            assert!(has_label(&scene, text), "缺少标签 {text}");
        }
        assert!(!has_label(&scene, LABEL_DIASTOLE));
        assert!(!has_label(&scene, LABEL_PULMONARY_MODE));
        assert!(!has_label(&scene, LABEL_SYSTEMIC_MODE));

        // 解剖学左右：右心在画面左侧，左心在画面右侧。
        let ra = chamber_sphere(&scene, COLOR_RIGHT_ATRIUM);
        let rv = chamber_sphere(&scene, COLOR_RIGHT_VENTRICLE);
        let la = chamber_sphere(&scene, COLOR_LEFT_ATRIUM);
        let lv = chamber_sphere(&scene, COLOR_LEFT_VENTRICLE);
        assert!(ra.center.x < HEART_CENTER.x, "右心房在画面左侧");
        assert!(rv.center.x < HEART_CENTER.x, "右心室在画面左侧");
        assert!(la.center.x > HEART_CENTER.x, "左心房在画面右侧");
        assert!(lv.center.x > HEART_CENTER.x, "左心室在画面右侧");
        assert!(ra.center.z > rv.center.z, "心房在上、心室在下");
        assert!(la.center.z > lv.center.z, "心房在上、心室在下");
        // 缺氧侧偏蓝紫、富氧侧偏红（颜色钉死）
        assert_eq!(COLOR_RIGHT_ATRIUM, Rgba::rgb(129, 140, 248));
        assert_eq!(COLOR_RIGHT_VENTRICLE, Rgba::rgb(99, 102, 241));
        assert_eq!(COLOR_LEFT_ATRIUM, Rgba::rgb(248, 113, 113));
        assert_eq!(COLOR_LEFT_VENTRICLE, Rgba::rgb(239, 68, 68));
        // beat = 0（收缩期起点）：心室 ×0.92、心房 ×1.08
        assert!((ra.radius - 0.9 * 1.08).abs() < 1e-4);
        assert!((rv.radius - 1.3 * 0.92).abs() < 1e-4);
        assert!((la.radius - 0.9 * 1.08).abs() < 1e-4);
        assert!((lv.radius - 1.35 * 0.92).abs() < 1e-4);
        // 心肌背衬 2 球
        assert_eq!(
            scene
                .spheres
                .iter()
                .filter(|s| s.color == COLOR_MYOCARDIUM_SPHERE)
                .count(),
            2
        );
        // 肺 6 球（粉红）在右上方，全身组织 5 球在左下方
        let lung_spheres: Vec<&Sphere> = scene
            .spheres
            .iter()
            .filter(|s| s.color == COLOR_LUNG || s.color == COLOR_LUNG_LIGHT)
            .collect();
        assert_eq!(lung_spheres.len(), 6);
        for sphere in lung_spheres {
            assert!(
                sphere.center.x > 5.0 && sphere.center.z > 2.0,
                "肺叶在右上方"
            );
            assert!((sphere.center - LUNG_CENTER).length() < 4.0);
        }
        let body_spheres: Vec<&Sphere> = scene
            .spheres
            .iter()
            .filter(|s| s.color == COLOR_BODY_GREEN || s.color == COLOR_BODY_SKIN)
            .collect();
        assert_eq!(body_spheres.len(), 5);
        for sphere in body_spheres {
            assert!(
                sphere.center.x < -5.0 && sphere.center.z < -1.0,
                "全身组织在左下方"
            );
            assert!((sphere.center - BODY_CENTER).length() < 4.0);
        }
        // 血管 44 段：默认全亮、宽 0.35，18 段纯蓝 + 18 段纯红 + 8 段渐变
        let vessels = vessel_lines(&scene);
        assert_eq!(vessels.len(), 44);
        assert!(
            vessels
                .iter()
                .all(|l| (l.width - VESSEL_WIDTH).abs() < 1e-5)
        );
        assert!(vessels.iter().all(|l| l.color.a == 255));
        assert_eq!(
            vessels
                .iter()
                .filter(|l| l.color == COLOR_BLOOD_BLUE)
                .count(),
            18
        );
        assert_eq!(
            vessels
                .iter()
                .filter(|l| l.color == COLOR_BLOOD_RED)
                .count(),
            18
        );
        assert_eq!(vessels.len() - 18 - 18, 8, "肺与全身组织各有 4 段渐变血管");
        assert_eq!(particle_spheres(&scene).len(), BLOOD_PARTICLE_COUNT);
    }

    #[test]
    fn mode_highlight_changes_vessels_particles_and_labels() {
        let mut sim = make_sim();
        let all_scene = scene_of(&sim);
        assert_eq!(vessel_lines(&all_scene).len(), 44);
        assert!(
            particle_spheres(&all_scene)
                .iter()
                .all(|s| s.color.a == 255)
        );

        sim.trigger_action("pulmonary").expect("pulmonary");
        let pulmonary = scene_of(&sim);
        assert!(has_label(&pulmonary, LABEL_PULMONARY_MODE));
        assert!(!has_label(&pulmonary, LABEL_SYSTEMIC_MODE));
        assert_eq!(pulmonary.labels.len(), 15);
        let vessels = vessel_lines(&pulmonary);
        assert_eq!(vessels.len(), 44);
        let highlighted: Vec<&&Line> = vessels
            .iter()
            .filter(|l| (l.width - VESSEL_HIGHLIGHT_WIDTH).abs() < 1e-5)
            .collect();
        let dimmed: Vec<&&Line> = vessels
            .iter()
            .filter(|l| (l.width - VESSEL_WIDTH).abs() < 1e-5)
            .collect();
        assert_eq!(highlighted.len(), 19, "肺循环 19 段高亮");
        assert_eq!(dimmed.len(), 25, "其余 25 段变暗");
        assert!(highlighted.iter().all(|l| l.color.a == 255));
        assert!(dimmed.iter().all(|l| l.color.a == VESSEL_DIM_ALPHA));
        // 高亮段提亮 15%：肺动脉蓝段与肺静脉红段
        assert_eq!(
            highlighted
                .iter()
                .filter(|l| l.color == lighten(COLOR_BLOOD_BLUE, VESSEL_HIGHLIGHT_LIGHTEN))
                .count(),
            9
        );
        assert_eq!(
            highlighted
                .iter()
                .filter(|l| l.color == lighten(COLOR_BLOOD_RED, VESSEL_HIGHLIGHT_LIGHTEN))
                .count(),
            6
        );
        // 粒子：肺循环段亮，其余变暗
        let particles = particle_spheres(&pulmonary);
        assert_eq!(particles.len(), BLOOD_PARTICLE_COUNT);
        let bright = particles.iter().filter(|s| s.color.a == 255).count();
        let dim = particles
            .iter()
            .filter(|s| s.color.a == PARTICLE_DIM_ALPHA)
            .count();
        assert!(bright > 0 && dim > 0 && bright + dim == BLOOD_PARTICLE_COUNT);

        sim.trigger_action("systemic").expect("systemic");
        let systemic = scene_of(&sim);
        assert!(has_label(&systemic, LABEL_SYSTEMIC_MODE));
        assert!(!has_label(&systemic, LABEL_PULMONARY_MODE));
        assert_eq!(systemic.labels.len(), 15);
        let vessels = vessel_lines(&systemic);
        let highlighted: Vec<&&Line> = vessels
            .iter()
            .filter(|l| (l.width - VESSEL_HIGHLIGHT_WIDTH).abs() < 1e-5)
            .collect();
        let dimmed: Vec<&&Line> = vessels
            .iter()
            .filter(|l| (l.width - VESSEL_WIDTH).abs() < 1e-5)
            .collect();
        assert_eq!(highlighted.len(), 21, "体循环 21 段高亮");
        assert_eq!(dimmed.len(), 23, "其余 23 段变暗");
        assert!(dimmed.iter().all(|l| l.color.a == VESSEL_DIM_ALPHA));
        assert_eq!(
            highlighted
                .iter()
                .filter(|l| l.color == lighten(COLOR_BLOOD_RED, VESSEL_HIGHLIGHT_LIGHTEN))
                .count(),
            10
        );
        assert_eq!(
            highlighted
                .iter()
                .filter(|l| l.color == lighten(COLOR_BLOOD_BLUE, VESSEL_HIGHLIGHT_LIGHTEN))
                .count(),
            7
        );
        let particles = particle_spheres(&systemic);
        assert!(particles.iter().any(|s| s.color.a == 255));
        assert!(particles.iter().any(|s| s.color.a == PARTICLE_DIM_ALPHA));

        // 三种模式场景互不相同，标签位置有限
        assert_ne!(all_scene, pulmonary);
        assert_ne!(all_scene, systemic);
        assert_ne!(pulmonary, systemic);
        for scene in [&all_scene, &pulmonary, &systemic] {
            assert_scene_finite(scene, "mode scene");
        }
        sim.trigger_action("cycle_all").expect("all");
        assert_eq!(scene_of(&sim), all_scene, "切回完整循环与原场景一致");
    }

    #[test]
    fn beat_changes_pump_geometry_valves_and_phase_label() {
        let mut sim = make_sim();
        // 收缩期（beat 0.2）
        set_beat(&mut sim, 0.2);
        let systole = scene_of(&sim);
        assert!(has_label(&systole, LABEL_SYSTOLE));
        assert!(!has_label(&systole, LABEL_DIASTOLE));
        let vent_sys = ventricle_scale(0.2);
        let atri_sys = atrium_scale(0.2);
        assert!(
            (chamber_sphere(&systole, COLOR_RIGHT_VENTRICLE).radius - 1.3 * vent_sys).abs() < 1e-4
        );
        assert!(
            (chamber_sphere(&systole, COLOR_LEFT_VENTRICLE).radius - 1.35 * vent_sys).abs() < 1e-4
        );
        assert!(
            (chamber_sphere(&systole, COLOR_RIGHT_ATRIUM).radius - 0.9 * atri_sys).abs() < 1e-4
        );
        assert!((chamber_sphere(&systole, COLOR_LEFT_ATRIUM).radius - 0.9 * atri_sys).abs() < 1e-4);
        // 收缩期：房室瓣关闭（瓣叶尖端在中心），动脉瓣打开（尖端离开中心）
        assert_eq!(valve_leaflet_pairs(&systole).len(), 4);
        for (index, valve) in VALVES.iter().enumerate() {
            let nearest = nearest_valve_endpoint(&systole, index);
            if valve.av {
                assert!(nearest < 1e-4, "收缩期房室瓣应关闭（nearest {nearest}）");
            } else {
                assert!(nearest > 0.3, "收缩期动脉瓣应打开（nearest {nearest}）");
            }
        }

        // 舒张期（beat 0.7）
        set_beat(&mut sim, 0.7);
        let diastole = scene_of(&sim);
        assert!(has_label(&diastole, LABEL_DIASTOLE));
        assert!(!has_label(&diastole, LABEL_SYSTOLE));
        let vent_dia = ventricle_scale(0.7);
        let atri_dia = atrium_scale(0.7);
        let rv_dia = chamber_sphere(&diastole, COLOR_RIGHT_VENTRICLE);
        let lv_dia = chamber_sphere(&diastole, COLOR_LEFT_VENTRICLE);
        let ra_dia = chamber_sphere(&diastole, COLOR_RIGHT_ATRIUM);
        assert!(rv_dia.radius > chamber_sphere(&systole, COLOR_RIGHT_VENTRICLE).radius);
        assert!(lv_dia.radius > chamber_sphere(&systole, COLOR_LEFT_VENTRICLE).radius);
        assert!(ra_dia.radius < chamber_sphere(&systole, COLOR_RIGHT_ATRIUM).radius);
        assert!((rv_dia.radius - 1.3 * vent_dia).abs() < 1e-4);
        assert!((lv_dia.radius - 1.35 * vent_dia).abs() < 1e-4);
        assert!((ra_dia.radius - 0.9 * atri_dia).abs() < 1e-4);
        // 舒张期：房室瓣打开，动脉瓣关闭
        for (index, valve) in VALVES.iter().enumerate() {
            let nearest = nearest_valve_endpoint(&diastole, index);
            if valve.av {
                assert!(nearest > 0.3, "舒张期房室瓣应打开（nearest {nearest}）");
            } else {
                assert!(nearest < 1e-4, "舒张期动脉瓣应关闭（nearest {nearest}）");
            }
        }
        assert_ne!(systole, diastole);
        // 瓣膜线宽 0.16
        for line in diastole.lines.iter().filter(|l| l.color == COLOR_VALVE) {
            assert!((line.width - VALVE_LINE_WIDTH).abs() < 1e-5);
        }
    }

    #[test]
    fn blood_particles_follow_the_loop_with_matching_positions_and_colors() {
        let mut sim = make_sim();
        sim.flow_time = 0.37;
        assert!((sim.heart_rate() - 75.0).abs() < 1e-12);
        let flow = sim.flow();
        let circuit = Circuit::new();
        let scene = scene_of(&sim);
        let particles = particle_spheres(&scene);
        assert_eq!(particles.len(), BLOOD_PARTICLE_COUNT);
        let mut expected = Vec::new();
        for index in 0..BLOOD_PARTICLE_COUNT {
            let s = particle_loop_fraction(index, flow);
            expected.push((
                circuit.point_at(s),
                blood_color(circuit.oxygen_at(s)),
                circuit.route_at(s),
            ));
        }
        for (position, color, _route) in &expected {
            let found = particles.iter().any(|sphere| {
                (sphere.center - *position).length() < 1e-5
                    && sphere.color == with_alpha(*color, 255)
            });
            assert!(found, "缺少粒子 {position:?} {color:?}");
        }
        // 同时存在纯蓝（肺动脉/腔静脉段）、纯红（肺静脉/主动脉段）和渐变中间色
        assert!(particles.iter().any(|s| s.color == COLOR_BLOOD_BLUE));
        assert!(particles.iter().any(|s| s.color == COLOR_BLOOD_RED));
        assert!(particles.iter().any(|s| {
            s.color != COLOR_BLOOD_BLUE && s.color != COLOR_BLOOD_RED && s.color.a == 255
        }));

        // 确定性：同一状态两次输出完全一致
        assert_eq!(sim.output().scene, scene);
        // 推进一个 step 后所有粒子都换到新位置（沿回路前进）
        let before: Vec<Vec3> = particles.iter().map(|s| s.center).collect();
        sim.step(0.05);
        let after_scene = scene_of(&sim);
        let after: Vec<Vec3> = particle_spheres(&after_scene)
            .iter()
            .map(|s| s.center)
            .collect();
        assert_eq!(after.len(), BLOOD_PARTICLE_COUNT);
        for (old, new) in before.iter().zip(&after) {
            assert!((*new - *old).length() > 1e-4, "粒子应流动");
        }
        // 巨大/非有限时间不产生非有限粒子
        for bad in [f64::NAN, f64::INFINITY, 1e12] {
            sim.flow_time = bad;
            let scene = scene_of(&sim);
            assert_scene_finite(&scene, "bad flow_time");
            assert_eq!(particle_spheres(&scene).len(), BLOOD_PARTICLE_COUNT);
        }
    }

    #[test]
    fn all_scene_primitives_are_finite_across_modes_phases_and_times() {
        let mut sim = make_sim();
        let times = [0.0, 0.05, 0.13, 0.21, 0.33, 0.57, 0.83, 1.7, 9.9];
        for mode_id in ["cycle_all", "pulmonary", "systemic"] {
            sim.trigger_action(mode_id).expect("mode");
            for time in times {
                sim.flow_time = time;
                let scene = scene_of(&sim);
                assert_scene_finite(&scene, &format!("{mode_id} t={time}"));
                assert_eq!(particle_spheres(&scene).len(), BLOOD_PARTICLE_COUNT);
                assert!(
                    (VESSEL_WIDTH * 0.9..=VESSEL_HIGHLIGHT_WIDTH + 1e-5)
                        .contains(&scene.lines.iter().map(|l| l.width).fold(0.0_f32, f32::max))
                );
            }
        }
        // 暂停心跳时场景冻结
        let mut paused = make_sim();
        paused.flow_time = 0.3;
        paused.trigger_action("beat").expect("pause");
        let frozen = scene_of(&paused);
        paused.step(0.05);
        paused.step(0.05);
        paused.time = 42.0;
        assert_eq!(scene_of(&paused), frozen);
        // 非有限 flow_time 等于 0 相位（beat 0、flow 0）的场景
        let mut nan_sim = make_sim();
        nan_sim.flow_time = f64::NAN;
        let nan_scene = scene_of(&nan_sim);
        assert_scene_finite(&nan_scene, "NaN flow_time");
        assert_eq!(nan_scene, scene_of(&make_sim()));
        nan_sim.flow_time = f64::NEG_INFINITY;
        assert_scene_finite(&scene_of(&nan_sim), "-inf flow_time");
    }
}
